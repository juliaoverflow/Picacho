//! What zero-access accounts let each other and their server know of
//! their calendars and address books (Picacho Server's
//! `src/jmap/za_dav.rs`): collections shared by sealing their folder key to
//! another account's service key, busy times published for free/busy
//! lookups, and names and colours kept sealed.
//!
//! Another account's key comes from the server (`key_of`), which nothing
//! vouches for: its `fingerprint` is shown so the two people can compare.
use crate::sync::za::api::{Api, valid_id};
use crate::sync::za::crypto::{self, KeyRef, KeyRing, MOST_VERSION, Unopenable, b64, unb64};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use zeroize::Zeroizing;

/// HPKE `info` of a folder private key sealed to someone it's shared with.
const SHARE_INFO: &str = "pinal-za/v1 folder-share";
/// The most folder key versions one request shares (the server's limit).
pub const MOST_KEYS: usize = 64;
/// The most busy periods published (the server's limit).
pub const MOST_PERIODS: usize = 10_000;
/// The most bytes of an answer about sharing or busy times.
const MOST_ANSWER: u64 = 4 * 1024 * 1024;
/// The most bytes of a sealed name, colour or description.
const MOST_PROP: usize = 64 * 1024;

/// Another zero-access account and its service public key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub account: i64,
    pub address: String,
    /// Its service key's version, and public half.
    pub version: u64,
    pub public: [u8; 32],
}

/// What two people compare to know a key is the other's: the first 16
/// bytes of its SHA-256, in groups of four.
pub fn fingerprint(public: &[u8; 32]) -> String {
    use sha2::Digest as _;
    let hash = crypto::hex(&sha2::Sha256::digest(public)[..16]);
    hash.as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A folder key as shared with someone: which version, and the version of
/// their service key it's sealed to.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SharedKey {
    pub version: u64,
    pub fv: u64,
    #[serde(default)]
    pub sealed: String,
}

/// Someone a collection is shared with, as its owner sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sharee {
    pub account: i64,
    pub address: String,
    pub writes: bool,
    pub keys: Vec<SharedKey>,
}

/// Binds a shared folder key to who shares it, which key it is, with whom
/// and to which of their keys.
fn share_label(owner: i64, folder: &str, version: u64, sharee: i64, sharee_version: u64) -> String {
    format!("folder-share:{owner}:{folder}:{version}:{sharee}:{sharee_version}")
}

/// Seals folder key `folder`.`version` of account `owner` to `to`.
pub fn seal_key(
    private: &[u8; 32],
    owner: i64,
    folder: &str,
    version: u64,
    to: &Person,
) -> Result<Vec<u8>> {
    crypto::seal(
        &to.public,
        private,
        SHARE_INFO,
        &share_label(owner, folder, version, to.account, to.version),
    )
}

/// Opens a folder key account `owner` shared with `me`.
pub fn open_key(
    ring: &KeyRing,
    owner: i64,
    folder: &str,
    me: i64,
    key: &SharedKey,
) -> Result<Zeroizing<[u8; 32]>> {
    ensure!(
        (1..=MOST_VERSION).contains(&key.version) && key.sealed.len() <= 1024,
        t!("zero-access-unexpected-answer")
    );
    let opened = crypto::open(
        ring.private_for(&KeyRef::Service(key.fv))?,
        &unb64(&key.sealed)?,
        SHARE_INFO,
        &share_label(owner, folder, key.version, me, key.fv),
    )?;
    let private: [u8; 32] = opened
        .as_slice()
        .try_into()
        .map_err(|_| anyhow::anyhow!(Unopenable))?;
    Ok(Zeroizing::new(private))
}

/// A busy period, in Unix seconds.
pub type Period = (i64, i64);

fn account_id(id: &str) -> Result<i64> {
    crate::sync::za::api::account_number(id)
}

impl Api {
    /// The zero-access account with `address` on this server, to share
    /// with; none where there's no such account.
    pub fn key_of(&self, address: &str) -> Result<Option<Person>> {
        #[derive(Deserialize)]
        struct Answer {
            #[serde(rename = "accountId")]
            account: String,
            #[serde(default)]
            address: String,
            fv: u64,
            #[serde(rename = "publicKey")]
            public: String,
        }
        let path = format!("/v1/dav/za/keys/{}", crate::sync::rest::escape(address));
        let answer: Answer = match self.get(&path, MOST_ANSWER) {
            Ok(v) => serde_json::from_value(v)?,
            Err(e) if crate::sync::rest::not_found(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        ensure!(
            (1..=MOST_VERSION).contains(&answer.fv),
            t!("zero-access-unexpected-answer")
        );
        Ok(Some(Person {
            account: account_id(&answer.account)?,
            address: if answer.address.is_empty() {
                address.to_owned()
            } else {
                answer.address
            },
            version: answer.fv,
            public: unb64(&answer.public)?
                .try_into()
                .ok()
                .with_context(|| t!("zero-access-unexpected-answer"))?,
        }))
    }

    /// Who collection `id` (the account's own) is shared with.
    pub fn shares(&self, id: &str) -> Result<Vec<Sharee>> {
        #[derive(Deserialize)]
        struct Listed {
            sharee: String,
            #[serde(default)]
            address: String,
            #[serde(default)]
            rights: String,
            #[serde(default)]
            keys: Vec<SharedKey>,
        }
        #[derive(Deserialize)]
        struct Answer {
            shares: Vec<Listed>,
        }
        ensure!(valid_id(id, 'c'), t!("zero-access-unexpected-answer"));
        let answer: Answer = serde_json::from_value(
            self.get(&format!("/v1/dav/za/collections/{id}/shares"), MOST_ANSWER)?,
        )?;
        answer
            .shares
            .into_iter()
            .map(|s| {
                Ok(Sharee {
                    account: account_id(&s.sharee)?,
                    address: s.address,
                    writes: s.rights == "write",
                    keys: s.keys,
                })
            })
            .collect()
    }

    /// Shares collection `id` with account `sharee`, or changes what they
    /// may do; `keys` are the folder keys sealed to them now: (version, the
    /// version of their key, sealed), at most `MOST_KEYS`.
    pub fn put_share(
        &self,
        id: &str,
        sharee: i64,
        writes: bool,
        keys: &[(u64, u64, Vec<u8>)],
    ) -> Result<()> {
        ensure!(valid_id(id, 'c'), t!("zero-access-unexpected-answer"));
        let keys: Vec<Value> = keys
            .iter()
            .map(|(version, fv, sealed)| json!({"version": version, "fv": fv, "sealed": b64(sealed)}))
            .collect();
        self.with_body(
            reqwest::Method::PUT,
            &format!("/v1/dav/za/collections/{id}/shares/a{sharee}"),
            &json!({"rights": if writes { "write" } else { "read" }, "keys": keys}),
        )?;
        Ok(())
    }

    /// Stops sharing collection `id` with `sharee`: its owner taking them
    /// off, or they themselves leaving.
    pub fn delete_share(&self, id: &str, sharee: i64) -> Result<()> {
        ensure!(valid_id(id, 'c'), t!("zero-access-unexpected-answer"));
        match self.send(self.request(
            reqwest::Method::DELETE,
            &format!("/v1/dav/za/collections/{id}/shares/a{sharee}"),
        )?) {
            Ok(_) => Ok(()),
            Err(e) if crate::sync::rest::not_found(&e) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Publishes when the account is busy between `from` and `to`, in
    /// place of what was published: times alone.
    pub fn publish_busy(&self, from: i64, to: i64, busy: &[Period]) -> Result<()> {
        ensure!(
            busy.len() <= MOST_PERIODS,
            t!("zero-access-unexpected-answer")
        );
        let at = |t: i64| {
            chrono::DateTime::from_timestamp(t, 0)
                .unwrap_or_default()
                .to_rfc3339()
        };
        self.with_body(
            reqwest::Method::PUT,
            "/v1/dav/za/freebusy",
            &json!({"start": at(from), "end": at(to),
                "busy": busy.iter().map(|(s, e)| json!({"start": at(*s), "end": at(*e)})).collect::<Vec<_>>()}),
        )?;
        Ok(())
    }
    pub fn withdraw_busy(&self) -> Result<()> {
        self.send(self.request(reqwest::Method::DELETE, "/v1/dav/za/freebusy")?)?;
        Ok(())
    }

    /// Whether names and colours written in the clear are sealed as they
    /// arrive.
    pub fn seals_props(&self) -> Result<bool> {
        let answer = self.get("/v1/dav/za/settings", MOST_ANSWER)?;
        Ok(answer["sealProps"].as_bool().unwrap_or(false))
    }
    pub fn set_seals_props(&self, on: bool) -> Result<()> {
        self.with_body(
            reqwest::Method::PATCH,
            "/v1/dav/za/settings",
            &json!({"sealProps": on}),
        )?;
        Ok(())
    }
    /// Stores properties of collection `id` sealed here (`name`, `color`…).
    pub fn put_sealed_props(&self, id: &str, props: &BTreeMap<String, Vec<u8>>) -> Result<()> {
        ensure!(valid_id(id, 'c'), t!("zero-access-unexpected-answer"));
        self.with_body(
            reqwest::Method::PATCH,
            &format!("/v1/dav/za/collections/{id}"),
            &json!({"sealedProps": sealed_json(props)}),
        )?;
        Ok(())
    }
}

/// Sealed properties as the server takes them.
pub fn sealed_json(props: &BTreeMap<String, Vec<u8>>) -> Value {
    props
        .iter()
        .map(|(k, v)| (k.clone(), Value::String(b64(v))))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// A listed sealed property's bytes, bounded.
pub fn sealed_prop(text: &str) -> Result<Vec<u8>> {
    ensure!(
        text.len() <= MOST_PROP * 4 / 3 + 4,
        t!("zero-access-answer-too-large")
    );
    unb64(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_key_opens_only_for_whom_it_was_shared_with() {
        let (service, public) = crypto::keypair();
        let (folder, _) = crypto::keypair();
        let mut ring = KeyRing::default();
        ring.insert(3, service);
        let bo = Person {
            account: 9,
            address: "bo@example.org".into(),
            version: 3,
            public,
        };
        let sealed = seal_key(&folder, 5, "c12", 2, &bo).unwrap();
        let key = SharedKey {
            version: 2,
            fv: 3,
            sealed: b64(&sealed),
        };
        assert_eq!(*open_key(&ring, 5, "c12", 9, &key).unwrap(), *folder);
        // Another owner, collection, person or version: not what was sealed.
        assert!(open_key(&ring, 6, "c12", 9, &key).is_err());
        assert!(open_key(&ring, 5, "c13", 9, &key).is_err());
        assert!(open_key(&ring, 5, "c12", 8, &key).is_err());
        let other = SharedKey { version: 1, ..key };
        assert!(open_key(&ring, 5, "c12", 9, &other).is_err());
    }

    #[test]
    fn labels_are_the_servers() {
        // `za_collections::share_label` in Picacho Server.
        assert_eq!(share_label(5, "c12", 2, 9, 3), "folder-share:5:c12:2:9:3");
        assert_eq!(SHARE_INFO, "pinal-za/v1 folder-share");
        let shown = fingerprint(&[7; 32]);
        assert_eq!(shown.len(), 39);
        assert_eq!(shown.split(' ').count(), 8);
    }
}
