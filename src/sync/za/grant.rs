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
//! What it answers is `{ "payload": "<base64url>", "clientId": … }`: HPKE base
//! mode to `zk_pub`, with info `"pinal-za/v1 grant"` and AAD
//! `"grant:<client id>"`, over JSON the browser signed (`grant` in Pinal
//! Accounts' `src/lib/za/vault.svelte.js`):
//!
//! ```json
//! { "v": 1, "user": "<sub>", "identity": "<Ed25519 public key>",
//!   "client": "<client id>", "issued": "…", "device": "…",
//!   "services": { "mail": { "mode": "private", "version": 2, "rotating": false, "keys": [
//!       { "version": 2, "pub": "<X25519>", "priv": "<X25519>",
//!         "record": { "v": 1, "user": "<sub>", "service": "mail", "version": 2,
//!                     "publicKey": "<X25519>", "created": "…", "sig": "<Ed25519>" } } ] } },
//!   "sig": "<Ed25519>" }
//! ```
//!
//! - Each `sig` signs the canonical JSON of the object it is in, without
//!   itself, with the account's identity key (base64url throughout). So a
//!   grant the server sealed to `zk_pub` itself is refused.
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

/// za.js's `confirmationCode` of the public key.
pub fn code(public: &[u8; 32]) -> String {
    let d = Sha256::digest(public);
    let n = u32::from_be_bytes([0, d[0], d[1], d[2]]) % 1_000_000;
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

/// Checks the `sig` in `record`, which signs the rest of it.
fn verify_record(identity: &VerifyingKey, record: &Value) -> Result<()> {
    let mut body = record.clone();
    let sig = body
        .as_object_mut()
        .and_then(|o| o.remove("sig"))
        .and_then(|s| unb64(s.as_str()?).ok())
        .ok_or_else(bad_signature)?;
    let sig = Signature::from_slice(&sig).map_err(|_| bad_signature())?;
    identity
        .verify_strict(canonical(&body)?.as_bytes(), &sig)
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

/// Opens and checks a grant fetched for `key`: sealed to this key for the
/// app `client_id`, of this account (`user_id`, the ID token's `sub`, when
/// known), signed by the account's identity key (the one pinned, if any),
/// each service key signed too and opening to its published public half.
/// None when the grant doesn't cover mail (its services aren't
/// zero-access).
pub fn verify(
    answer: &Value,
    key: &SignInKey,
    client_id: &str,
    user_id: &str,
    pinned: Option<&[u8; 32]>,
) -> Result<Option<Grant>> {
    verify_for(MAIL, answer, key, client_id, user_id, pinned)
}

fn verify_for(
    service: &str,
    answer: &Value,
    key: &SignInKey,
    client_id: &str,
    user_id: &str,
    pinned: Option<&[u8; 32]>,
) -> Result<Option<Grant>> {
    let opened = crypto::open(
        &key.private,
        &unb64(text(answer, "payload")?)?,
        "pinal-za/v1 grant",
        &format!("grant:{client_id}"),
    )
    .map_err(|e| e.context(t!("zero-access-grant-for-another-sign-in")))?;
    // Not `serde_json`'s error, which can quote what it read.
    let grant: Value = serde_json::from_slice(&opened)
        .map_err(|_| anyhow!(t!("zero-access-grant-malformed", field = "payload")))?;
    ensure!(
        grant["v"].as_u64() == Some(1),
        t!("zero-access-grant-unsupported")
    );
    ensure!(
        text(&grant, "client")? == client_id,
        t!("zero-access-grant-for-another-sign-in")
    );
    let owner = text(&grant, "user")?;
    ensure!(
        user_id.is_empty() || owner == user_id,
        t!("zero-access-grant-for-another-account")
    );
    let identity_bytes = key32(text(&grant, "identity")?)?;
    if let Some(pinned) = pinned {
        ensure!(
            *pinned == identity_bytes,
            t!("zero-access-identity-key-changed")
        );
    }
    let identity = VerifyingKey::from_bytes(&identity_bytes).map_err(|_| bad_signature())?;
    verify_record(&identity, &grant)?;
    let Some(granted) = grant["services"].get(service).filter(|m| !m.is_null()) else {
        return Ok(None);
    };
    let mode = match text(granted, "mode")? {
        "private" => Mode::Private,
        "open" => Mode::Open,
        other => bail!(t!("zero-access-grant-unknown-mode", mode = other)),
    };
    let version = granted["version"]
        .as_u64()
        .filter(|v| (1..=u64::from(u32::MAX)).contains(v))
        .with_context(|| t!("zero-access-grant-malformed", field = "version"))?;
    let keys = granted["keys"]
        .as_array()
        .with_context(|| t!("zero-access-grant-malformed", field = "keys"))?;
    ensure!(
        !keys.is_empty() && keys.len() <= MOST_VERSIONS,
        t!("zero-access-grant-malformed", field = "keys")
    );
    let mut ring = KeyRing::default();
    for entry in keys {
        let v = entry["version"]
            .as_u64()
            .filter(|v| (1..=version).contains(v))
            .with_context(|| t!("zero-access-grant-malformed", field = "keys"))?;
        let published = text(entry, "pub")?;
        let record = &entry["record"];
        verify_record(&identity, record)?;
        // The record is this key's: a server can't hand this device a key
        // of its own making, nor one of another service or version.
        ensure!(
            record["user"] == owner
                && record["service"] == service
                && record["version"] == v
                && record["publicKey"] == published,
            t!("zero-access-grant-key-mismatch")
        );
        let private = Zeroizing::new(key32(text(entry, "priv")?)?);
        ensure!(
            crypto::public_of(&private)? == key32(published)?,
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
        .user_agent(crate::sync::USER_AGENT)
        .build()?)
}

/// Fetches and checks the grant made to `key` at Pinal Accounts (`origin`)
/// during the sign-in whose access token is `token`. None when there is
/// none (no zero-access service covered).
pub fn fetch(
    origin: &str,
    key: &SignInKey,
    client_id: &str,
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
                let answer: Value = serde_json::from_str(&text)?;
                return verify(&answer, key, client_id, user_id, pinned);
            }
            404 if attempt < 2 => crate::sys::thread::sleep(Duration::from_millis(500)),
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

/// Has Pinal Accounts delete the mail keys older than `below`: nothing is
/// sealed to them any more. It takes this from an app holding the mail keys
/// whose token also reaches calendars and contacts, sealed to them too.
pub fn retire(origin: &str, token: &str, below: u64) -> Result<()> {
    let response = client(origin)?
        .post(format!("{origin}/api/keys/services/{MAIL}/retire"))
        .bearer_auth(token)
        .json(&serde_json::json!({ "below": below }))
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

    const CLIENT: &str = "picacho";

    fn signed(identity: &SigningKey, mut record: Value) -> Value {
        let sig = identity.sign(canonical(&record).unwrap().as_bytes());
        record["sig"] = b64(&sig.to_bytes()).into();
        record
    }

    fn sealed(key: &SignInKey, grant: &Value) -> Value {
        let payload = crypto::seal(
            &key.public,
            grant.to_string().as_bytes(),
            "pinal-za/v1 grant",
            &format!("grant:{CLIENT}"),
        )
        .unwrap();
        serde_json::json!({"payload": b64(&payload), "clientId": CLIENT})
    }

    /// What Pinal Accounts' consent screen signs: `versions`, each an X25519
    /// private key, of user-1's mail.
    fn made(identity: &SigningKey, versions: &[(u64, [u8; 32])], mode: &str) -> Value {
        let keys: Vec<Value> = versions
            .iter()
            .map(|(v, private)| {
                let public = b64(&crypto::public_of(private).unwrap());
                let record = signed(
                    identity,
                    serde_json::json!({"v": 1, "user": "user-1", "service": MAIL, "version": v,
                        "publicKey": public, "created": "2026-11-30T00:00:00.000Z"}),
                );
                serde_json::json!({"version": v, "pub": public, "priv": b64(private), "record": record})
            })
            .collect();
        serde_json::json!({
            "v": 1, "user": "user-1", "identity": b64(identity.verifying_key().as_bytes()),
            "client": CLIENT, "issued": "2026-11-30T00:00:00.000Z", "device": "d",
            "services": {"mail": {"mode": mode, "version": versions.iter().map(|v| v.0).max(),
                "rotating": false, "keys": keys}},
        })
    }

    fn identity() -> SigningKey {
        SigningKey::from_bytes(&[3u8; 32])
    }

    /// `tests/fixtures/za-js-vectors.json` is made by Pinal's own za.js
    /// (Pinal-Zero-Access, `test/make-vectors.js`), not by this code.
    #[test]
    fn opens_what_za_js_seals() {
        let v: Value =
            serde_json::from_str(include_str!("../../../tests/fixtures/za-js-vectors.json"))
                .unwrap();
        let private = Zeroizing::new(key32(text(&v["device"], "priv").unwrap()).unwrap());
        let key = SignInKey {
            public: crypto::public_of(&private).unwrap(),
            private,
        };
        assert_eq!(key.zk_pub(), text(&v["device"], "pub").unwrap());
        let answer = |name: &str| serde_json::json!({ "payload": v[name] });
        let open = |service: &str, name: &str, client: &str| {
            verify_for(service, &answer(name), &key, client, "user-1", None)
        };
        let g = open("photos", "grant", "test-client").unwrap().unwrap();
        assert_eq!(g.version, 2);
        assert!(g.ring.private(2).is_ok());
        // Mail wasn't granted there: not zero-access, not an error.
        assert!(open(MAIL, "grant", "test-client").unwrap().is_none());
        assert!(open("photos", "grant", "other-client").is_err());
        assert!(open("photos", "forged_grant", "test-client").is_err());
    }

    #[test]
    fn a_grant_opens_into_the_keys_it_carries() {
        let key = SignInKey::new();
        let (k1, _) = crypto::keypair();
        let (k2, _) = crypto::keypair();
        let grant = signed(
            &identity(),
            made(&identity(), &[(1, *k1), (2, *k2)], "open"),
        );
        let answer = sealed(&key, &grant);
        let g = verify(&answer, &key, CLIENT, "user-1", None)
            .unwrap()
            .unwrap();
        assert_eq!(g.mode, Mode::Open);
        assert_eq!(g.version, 2);
        assert_eq!(g.ring.versions().collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(g.ring.private(1).unwrap(), &*k1);
        assert_eq!(g.identity, *identity().verifying_key().as_bytes());
        // Pinned: the same identity passes, another doesn't.
        assert!(verify(&answer, &key, CLIENT, "user-1", Some(&g.identity)).is_ok());
        assert!(verify(&answer, &key, CLIENT, "user-1", Some(&[9u8; 32])).is_err());
        // For another account or another sign-in: refused.
        assert!(verify(&answer, &key, CLIENT, "user-2", None).is_err());
        assert!(verify(&answer, &SignInKey::new(), CLIENT, "user-1", None).is_err());
    }

    #[test]
    fn tampering_is_found() {
        let key = SignInKey::new();
        let (k1, _) = crypto::keypair();
        let refused = |grant: &Value| verify(&sealed(&key, grant), &key, CLIENT, "", None).is_err();
        let body = made(&identity(), &[(1, *k1)], "private");
        let grant = signed(&identity(), body.clone());
        assert!(!refused(&grant));
        // The mode changed after signing.
        let mut changed = grant.clone();
        changed["services"]["mail"]["mode"] = "open".into();
        assert!(refused(&changed));
        assert!(refused(&body), "unsigned");
        // A key of the server's own making, signed by another identity.
        let other = SigningKey::from_bytes(&[4u8; 32]);
        let (evil, evil_pub) = crypto::keypair();
        let forged = signed(&other, made(&other, &[(1, *evil)], "private"));
        let pinned = identity();
        assert!(
            verify(
                &sealed(&key, &forged),
                &key,
                CLIENT,
                "",
                Some(pinned.verifying_key().as_bytes())
            )
            .is_err()
        );
        // Signed as a whole, but holding a key its record isn't for, or
        // whose private half is another's.
        for (field, value) in [("pub", b64(&evil_pub)), ("priv", b64(&*evil))] {
            let mut swapped = body.clone();
            swapped["services"]["mail"]["keys"][0][field] = value.into();
            assert!(refused(&signed(&identity(), swapped)), "{field}");
        }
        // No mail in it: nothing to use, and not an error.
        let mut none = body;
        none["services"] = serde_json::json!({});
        let none = sealed(&key, &signed(&identity(), none));
        assert!(
            verify(&none, &key, CLIENT, "user-1", None)
                .unwrap()
                .is_none()
        );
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
