//! Pinal Mail's ciphertext REST routes, which a zero-access account reads
//! and writes in place of IMAP, SMTP, CalDAV and CardDAV (Picacho Server's
//! `src/jmap/za_rest.rs` and `src/jmap/za_dav.rs`): sealed indexes and
//! messages, readable flags, mailboxes and mod-sequences; sealed calendar
//! objects and cards; and plaintext handed over only to be sent.
//!
//! Everything the server sends is bounded before it is read, and every id
//! it gives is checked before it goes into a path.
use crate::manage::status::AccessFailure;
use crate::sync::rest::Rest;
use crate::sync::za::crypto::KeyRef;
use anyhow::{Context, Result, anyhow, ensure};
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

/// Pinal Mail's API when nothing else is set.
pub const DEFAULT_BASE: &str = "https://mail.sonoran.exchange";
/// The most bytes of one listing read into memory.
const MOST_PAGE: u64 = 32 * 1024 * 1024;
/// The most bytes of one stored message: the largest source Picacho keeps,
/// sealed (a tag per 64 KiB, a header and a sealed key on top).
pub const MOST_MESSAGE: u64 =
    crate::manage::store::MAX_SOURCE + crate::manage::store::MAX_SOURCE / 2048 + 64 * 1024;
/// The most bytes of one sealed calendar object or card.
pub const MOST_OBJECT: u64 = 8 * 1024 * 1024;
/// Messages per page of a listing.
pub const PAGE: usize = 500;
/// The most folder key records an account holds (the server's limit).
pub const MOST_FOLDER_RECORDS: usize = 4096;
/// The most bytes of one folder key record (the server's limit).
const MOST_RECORD: usize = 16 * 1024;

/// Where Pinal Mail's API is: Settings → Developer's value, else Pinal's.
pub fn base() -> String {
    crate::sync::app_config::get("PICACHO_PINAL_MAIL_API")
        .filter(|b| !b.trim().is_empty())
        .map(|b| b.trim().trim_end_matches('/').to_owned())
        .unwrap_or_else(|| DEFAULT_BASE.to_owned())
}

/// The account isn't zero-access (any more): its mail is read over IMAP.
#[derive(Debug)]
pub struct NotZeroAccess;
impl std::fmt::Display for NotZeroAccess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("zero-access-not-zero-access"))
    }
}
impl std::error::Error for NotZeroAccess {}

/// A change token the server no longer knows: list again from the start.
#[derive(Debug)]
pub struct StartOver;
impl std::fmt::Display for StartOver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("zero-access-start-over"))
    }
}
impl std::error::Error for StartOver {}

/// Written meanwhile elsewhere (`ifMatch` didn't match), or taken.
#[derive(Debug)]
pub struct Changed;
impl std::fmt::Display for Changed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("zero-access-changed-elsewhere"))
    }
}
impl std::error::Error for Changed {}

/// Stored before the account became zero-access, and not sealed yet.
#[derive(Debug)]
pub struct NotSealedYet;
impl std::fmt::Display for NotSealedYet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("zero-access-not-sealed-yet"))
    }
}
impl std::error::Error for NotSealedYet {}

/// Whether `p` looks like a Pinal app password, as the Privacy tab makes
/// them: four groups of eight lowercase letters and digits 2 to 9.
pub fn looks_like_app_password(p: &str) -> bool {
    let parts: Vec<&str> = p.split('-').collect();
    parts.len() == 4
        && parts.iter().all(|s| {
            s.len() == 8
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || (b'2'..=b'9').contains(&b))
        })
}

/// `a<number>`, the server's account number (the AAD of content keys).
pub fn account_number(id: &str) -> Result<i64> {
    id.strip_prefix('a')
        .and_then(|n| n.parse::<i64>().ok())
        .filter(|n| *n > 0)
        .with_context(|| t!("zero-access-unexpected-answer"))
}

/// Whether `id` is one of the server's ids with `prefix` (`m12`, `e3`, `c7`).
pub fn valid_id(id: &str, prefix: char) -> bool {
    id.strip_prefix(prefix)
        .is_some_and(|n| !n.is_empty() && n.len() <= 19 && n.bytes().all(|b| b.is_ascii_digit()))
}
fn checked_id(id: &str, prefix: char) -> Result<&str> {
    ensure!(valid_id(id, prefix), t!("zero-access-unexpected-answer"));
    Ok(id)
}
/// Whether `id` is a blob id (32 lowercase hex digits).
pub fn valid_blob_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}
/// Whether `name` is an object name the server takes: a safe file name.
pub fn valid_object_name(name: &str, extension: &str) -> bool {
    (5..=255).contains(&name.len())
        && name.ends_with(extension)
        && name
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'@'))
}

/// The key a mailbox's or collection's new content is sealed to, as the
/// server says (`sealTo`): the service key (`fv`), or a folder key.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SealTo {
    pub fv: u64,
    #[serde(default)]
    pub folder: Option<String>,
}
impl SealTo {
    pub fn key(&self) -> Result<KeyRef> {
        KeyRef::from_parts(self.fv, self.folder.as_deref())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct RemoteMailbox {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub role: String,
    #[serde(rename = "uidValidity", default)]
    pub uid_validity: i64,
    #[serde(rename = "uidNext", default)]
    pub uid_next: i64,
    #[serde(default)]
    pub modseq: i64,
    /// How many messages it holds, and how many unread.
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub unread: i64,
    /// The key its new mail is sealed to (servers with folder keys say).
    #[serde(rename = "sealTo", default)]
    pub seal_to: Option<SealTo>,
}

#[derive(Deserialize)]
struct Mailboxes {
    #[serde(rename = "accountId")]
    account_id: String,
    mailboxes: Vec<RemoteMailbox>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    version: Option<u64>,
}

/// The account's mailboxes, and what the server says of its keys.
#[derive(Clone, Debug)]
pub struct MailboxList {
    /// The account's number at the server (the AAD of content keys).
    pub account: i64,
    pub boxes: Vec<RemoteMailbox>,
    /// Mail's mode at Pinal Accounts now, where the server said.
    pub mode: Option<crate::sync::za::grant::Mode>,
    /// The mail service key's current version, where the server said.
    pub version: Option<u64>,
}

/// A listed message: its readable metadata and sealed parts.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    pub uid: i64,
    #[serde(default)]
    pub size: i64,
    #[serde(rename = "receivedAt", default)]
    pub received_at: String,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub modseq: i64,
    #[serde(rename = "threadId", default)]
    pub thread_id: String,
    #[serde(rename = "blobId", default)]
    pub blob_id: String,
    #[serde(default)]
    pub sealed: bool,
    #[serde(default)]
    pub fv: Option<u64>,
    /// The folder key its content key is sealed to; none for the service key.
    #[serde(default)]
    pub folder: Option<String>,
    #[serde(default)]
    pub ek: Option<String>,
    #[serde(default)]
    pub idx: Option<String>,
}
impl Listed {
    /// The key its content key is sealed to, where it says (and that's a
    /// key name).
    pub fn key(&self) -> Option<KeyRef> {
        KeyRef::from_parts(self.fv?, self.folder.as_deref()).ok()
    }
    /// When it arrived, in seconds; 0 where the server didn't say.
    pub fn received(&self) -> i64 {
        chrono::DateTime::parse_from_rfc3339(&self.received_at)
            .map(|d| d.timestamp())
            .unwrap_or(0)
    }
}

/// One page of a mailbox's listing.
#[derive(Clone, Debug, Deserialize)]
pub struct Page {
    #[serde(rename = "accountId")]
    pub account_id: String,
    #[serde(rename = "uidValidity", default)]
    pub uid_validity: i64,
    #[serde(default)]
    pub modseq: i64,
    #[serde(default)]
    pub messages: Vec<Listed>,
    #[serde(default)]
    pub vanished: Vec<i64>,
    /// More by mod-sequence: the next page's cursor.
    #[serde(default)]
    pub cursor: Option<String>,
    /// More newest first: the next page's `before`.
    #[serde(default)]
    pub before: Option<i64>,
}

/// A message sealed here, to store (`POST /v1/mail/za/messages`).
pub struct Append<'a> {
    pub mailbox: &'a str,
    pub blob_id: &'a str,
    /// The key `ek` is sealed to.
    pub key: &'a KeyRef,
    pub ek: &'a [u8],
    pub idx: &'a [u8],
    pub file: &'a [u8],
    pub flags: &'a [String],
    pub received_at: i64,
    pub message_id_hash: &'a str,
    pub reference_hashes: &'a [String],
}

#[derive(Clone, Debug, Deserialize)]
pub struct Appended {
    pub id: String,
}

/// A calendar or address book.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Collection {
    pub id: String,
    /// `calendar` or `addressbook`.
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub components: String,
    #[serde(rename = "syncToken", default)]
    pub sync_token: i64,
    /// The key its objects are sealed to (servers with folder keys say).
    #[serde(rename = "sealTo", default)]
    pub seal_to: Option<SealTo>,
    /// Its name, colour and the like, where they're kept sealed (each a
    /// sealed object, base64url); the readable ones are then empty.
    #[serde(rename = "sealedProps", default)]
    pub sealed_props: std::collections::BTreeMap<String, String>,
    /// For one shared with the account: whose it is, what the account may
    /// do (`read`, `write`) and the folder keys sealed to it.
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(rename = "ownerAddress", default)]
    pub owner_address: String,
    #[serde(rename = "myRights", default)]
    pub my_rights: String,
    #[serde(default)]
    pub keys: Vec<crate::sync::za::share::SharedKey>,
}
impl Collection {
    /// The number of the account it's shared by; none for one's own.
    pub fn owner_number(&self) -> Option<i64> {
        account_number(self.owner.as_deref()?).ok()
    }
    /// Whether the account may change what's in it.
    pub fn writable(&self) -> bool {
        self.owner.is_none() || self.my_rights == "write"
    }
}

#[derive(Deserialize)]
struct Collections {
    #[serde(rename = "accountId")]
    account_id: String,
    collections: Vec<Collection>,
    #[serde(default)]
    shared: Vec<Collection>,
}

/// The account's calendars and address books, and those shared with it.
#[derive(Clone, Debug)]
pub struct CollectionList {
    /// The account's number at the server.
    pub account: i64,
    pub own: Vec<Collection>,
    pub shared: Vec<Collection>,
}

/// A listed calendar object or card.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Object {
    pub name: String,
    #[serde(default)]
    pub etag: String,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub sealed: Option<bool>,
    /// Inline when small (base64); else fetched alone.
    #[serde(default)]
    pub data: Option<String>,
    #[serde(default)]
    pub inline: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ObjectPage {
    #[serde(rename = "syncToken", default)]
    pub sync_token: i64,
    #[serde(default)]
    pub objects: Vec<Object>,
    #[serde(default)]
    pub deleted: Vec<String>,
    /// More: the next page's `after`.
    #[serde(default)]
    pub after: Option<String>,
}

/// What a move answered: whether the message's content key should be
/// sealed again, and to which key (its new mailbox's).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Patched {
    #[serde(default)]
    pub rekey: bool,
    #[serde(rename = "sealTo", default)]
    pub seal_to: Option<SealTo>,
}

/// Which routes a folder key record belongs to: mail's (`m<id>`, and any
/// name but a collection's) or calendars' and contacts' (`c<id>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folders {
    Mail,
    Dav,
}
impl Folders {
    /// Which routes `folder`'s record is at.
    pub fn of(folder: &str) -> Self {
        if valid_id(folder, 'c') {
            Folders::Dav
        } else {
            Folders::Mail
        }
    }
    fn prefix(self) -> &'static str {
        match self {
            Folders::Mail => "/v1/mail/za/folders",
            Folders::Dav => "/v1/dav/za/folders",
        }
    }
}

/// What the server does with a folder key record.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct FolderState {
    pub folder: String,
    pub version: u64,
    /// Registered with a proof of the service key.
    #[serde(default)]
    pub verified: bool,
    /// The service key version it was proven under.
    #[serde(rename = "serviceVersion", default)]
    pub service_version: Option<u64>,
    /// New content is sealed to it.
    #[serde(default)]
    pub sealing: bool,
    /// Refused for good (its `pub` or MAC was wrong).
    #[serde(default)]
    pub refused: bool,
}

/// An account's folder key records (as the apps wrote them) and what the
/// server does with each.
#[derive(Clone, Debug, Default)]
pub struct FolderList {
    pub records: Vec<Value>,
    pub states: Vec<FolderState>,
}

/// A folder key registration challenge.
#[derive(Clone, Debug)]
pub struct Challenge {
    pub sealed: Vec<u8>,
    /// The service key version it's sealed to.
    pub service_version: u64,
    pub expires: i64,
}

/// Pinal Mail's API, signed in with the account's access token.
pub struct Api {
    rest: Rest,
}

fn read_limited(response: reqwest::blocking::Response, most: u64) -> Result<Vec<u8>> {
    use std::io::Read as _;
    let mut out = Vec::new();
    response.take(most + 1).read_to_end(&mut out)?;
    ensure!(out.len() as u64 <= most, t!("zero-access-answer-too-large"));
    Ok(out)
}

impl Api {
    pub fn new(base: &str, token: &str, tls: native_tls::TlsConnector) -> Result<Self> {
        Ok(Self {
            rest: Rest::new(base, token, "Pinal Mail", tls)?,
        })
    }

    pub(super) fn request(
        &self,
        method: reqwest::Method,
        path: &str,
    ) -> Result<reqwest::blocking::RequestBuilder> {
        self.rest.request(method, path)
    }

    /// Sends a request; the response when it succeeded, else what the
    /// refusal means.
    pub(super) fn send(
        &self,
        builder: reqwest::blocking::RequestBuilder,
    ) -> Result<reqwest::blocking::Response> {
        let response = builder
            .send()
            .with_context(|| t!("zero-access-couldnt-reach-pinal-mail"))?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        if let Some(e) = self.rest.step_up(&response) {
            return Err(e);
        }
        let retry = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let body = String::from_utf8_lossy(&read_limited(response, 64 * 1024).unwrap_or_default())
            .into_owned();
        let code = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|v| v["error"].as_str().map(str::to_owned))
            .unwrap_or_default();
        Err(match (status.as_u16(), code.as_str()) {
            (409, "not_zero_access") => anyhow!(NotZeroAccess),
            (409, "not_sealed") => anyhow!(NotSealedYet),
            (410, _) => anyhow!(StartOver),
            (412, _) | (409, "exists" | "refused") => anyhow!(Changed),
            (403, "insufficient_scope") => anyhow::Error::new(AccessFailure::Authentication)
                .context(t!("zero-access-sign-in-again-for-access")),
            _ => self.rest.problem(status, &body, retry.as_deref()),
        })
    }
    fn json(&self, response: reqwest::blocking::Response, most: u64) -> Result<Value> {
        let bytes = read_limited(response, most)?;
        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Ok(Value::Null);
        }
        Ok(serde_json::from_slice(&bytes)?)
    }
    pub(super) fn get(&self, path: &str, most: u64) -> Result<Value> {
        let r = self.send(self.rest.request(reqwest::Method::GET, path)?)?;
        self.json(r, most)
    }
    pub(super) fn with_body(
        &self,
        method: reqwest::Method,
        path: &str,
        body: &Value,
    ) -> Result<Value> {
        let r = self.send(
            self.rest
                .request(method, path)?
                .json(body)
                .timeout(Duration::from_secs(600)),
        )?;
        self.json(r, 1024 * 1024)
    }

    // Mail.

    /// The account's number at the server, its mailboxes, and Mail's mode
    /// and key version.
    pub fn mailboxes(&self) -> Result<MailboxList> {
        use crate::sync::za::grant::Mode;
        let answer: Mailboxes =
            serde_json::from_value(self.get("/v1/mail/za/mailboxes", MOST_PAGE)?)?;
        let mut boxes = answer.mailboxes;
        boxes.retain(|m| valid_id(&m.id, 'm') && !m.name.is_empty() && m.name.len() <= 1024);
        Ok(MailboxList {
            account: account_number(&answer.account_id)?,
            boxes,
            // An unknown mode isn't taken for either.
            mode: match answer.mode.as_deref() {
                Some("private") => Some(Mode::Private),
                Some("open") => Some(Mode::Open),
                _ => None,
            },
            version: answer
                .version
                .filter(|v| (1..=u64::from(u32::MAX)).contains(v)),
        })
    }
    /// Changes in a mailbox since mod-sequence `since` (0: everything),
    /// one page from `cursor`.
    pub fn changes(&self, mailbox: &str, since: i64, cursor: Option<&str>) -> Result<Page> {
        let mailbox = checked_id(mailbox, 'm')?;
        let mut path = format!(
            "/v1/mail/za/mailboxes/{mailbox}/messages?since={}&limit={PAGE}",
            since.max(0)
        );
        if let Some(c) = cursor {
            ensure!(
                c.len() <= 48 && c.bytes().all(|b| b.is_ascii_digit() || b == b'.'),
                t!("zero-access-unexpected-answer")
            );
            path.push_str(&format!("&cursor={c}"));
        }
        self.page(&path)
    }
    /// A mailbox's messages newest first, below UID `before`.
    pub fn newest(&self, mailbox: &str, before: i64, limit: usize) -> Result<Page> {
        let mailbox = checked_id(mailbox, 'm')?;
        self.page(&format!(
            "/v1/mail/za/mailboxes/{mailbox}/messages?before={before}&limit={}",
            limit.clamp(1, PAGE)
        ))
    }
    fn page(&self, path: &str) -> Result<Page> {
        let mut page: Page = serde_json::from_value(self.get(path, MOST_PAGE)?)?;
        page.messages
            .retain(|m| valid_id(&m.id, 'e') && m.uid > 0 && m.uid <= i64::from(u32::MAX));
        Ok(page)
    }
    /// A stored message (`PZM1`).
    pub fn blob(&self, id: &str) -> Result<Vec<u8>> {
        let id = checked_id(id, 'e')?;
        let r = self.send(
            self.rest
                .request(
                    reqwest::Method::GET,
                    &format!("/v1/mail/za/messages/{id}/blob"),
                )?
                .timeout(Duration::from_secs(600)),
        )?;
        read_limited(r, MOST_MESSAGE)
    }
    /// The first `len` bytes of a stored message, and its whole size: a
    /// byte range (RFC 9110 §14). A server that sends it whole instead is
    /// read whole.
    pub fn blob_prefix(&self, id: &str, len: u64) -> Result<(Vec<u8>, u64)> {
        let id = checked_id(id, 'e')?;
        ensure!(len > 0, t!("zero-access-unexpected-answer"));
        let r = self.send(
            self.rest
                .request(
                    reqwest::Method::GET,
                    &format!("/v1/mail/za/messages/{id}/blob"),
                )?
                .header(reqwest::header::RANGE, format!("bytes=0-{}", len - 1))
                .timeout(Duration::from_secs(600)),
        )?;
        if r.status() != reqwest::StatusCode::PARTIAL_CONTENT {
            let whole = read_limited(r, MOST_MESSAGE)?;
            let total = whole.len() as u64;
            return Ok((whole, total));
        }
        // `bytes 0-<end>/<total>`: only the range asked for, from its start.
        let range = r
            .headers()
            .get(reqwest::header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("bytes 0-"))
            .and_then(|v| v.split_once('/'))
            .and_then(|(end, total)| Some((end.parse::<u64>().ok()?, total.parse::<u64>().ok()?)))
            .filter(|(end, total)| end < total && *end < len && *total <= MOST_MESSAGE)
            .with_context(|| t!("zero-access-unexpected-answer"))?;
        let part = read_limited(r, range.0 + 1)?;
        ensure!(
            part.len() as u64 == range.0 + 1,
            t!("zero-access-unexpected-answer")
        );
        Ok((part, range.1))
    }
    /// Stores a message sealed here.
    pub fn append(&self, a: &Append<'_>) -> Result<Appended> {
        checked_id(a.mailbox, 'm')?;
        ensure!(
            valid_blob_id(a.blob_id),
            t!("zero-access-unexpected-answer")
        );
        let b64 = crate::sync::za::crypto::b64;
        let mut body = json!({
            "mailboxId": a.mailbox,
            "blobId": a.blob_id,
            "fv": a.key.version(),
            "ek": b64(a.ek),
            "idx": b64(a.idx),
            "message": base64::engine::general_purpose::STANDARD.encode(a.file),
            "flags": a.flags,
            "receivedAt": chrono::DateTime::from_timestamp(a.received_at, 0).unwrap_or_default().to_rfc3339(),
        });
        if let Some(f) = a.key.folder() {
            body["folder"] = json!(f);
        }
        if !a.message_id_hash.is_empty() {
            body["messageIdHash"] = json!(a.message_id_hash);
        }
        if !a.reference_hashes.is_empty() {
            body["referenceHashes"] = json!(a.reference_hashes);
        }
        let answer: Appended = serde_json::from_value(self.with_body(
            reqwest::Method::POST,
            "/v1/mail/za/messages",
            &body,
        )?)?;
        checked_id(&answer.id, 'e')?;
        Ok(answer)
    }
    /// Sets a message's flags (all of them) and/or moves it; a move says
    /// whether its content key should be sealed again, and to which key.
    pub fn patch(
        &self,
        id: &str,
        flags: Option<&[String]>,
        mailbox: Option<&str>,
    ) -> Result<Patched> {
        let id = checked_id(id, 'e')?;
        let mut body = json!({});
        if let Some(flags) = flags {
            body["flags"] = json!(flags);
        }
        if let Some(m) = mailbox {
            body["mailboxId"] = json!(checked_id(m, 'm')?);
        }
        let answer = self.with_body(
            reqwest::Method::PATCH,
            &format!("/v1/mail/za/messages/{id}"),
            &body,
        )?;
        Ok(serde_json::from_value(answer).unwrap_or_default())
    }
    pub fn delete(&self, id: &str) -> Result<()> {
        let id = checked_id(id, 'e')?;
        match self.send(self.rest.request(
            reqwest::Method::DELETE,
            &format!("/v1/mail/za/messages/{id}"),
        )?) {
            Ok(_) => Ok(()),
            // Gone already.
            Err(e) if crate::sync::rest::not_found(&e) => Ok(()),
            Err(e) => Err(e),
        }
    }
    /// Its content key sealed again, to `key` (a move, a key rotation).
    pub fn rekey(&self, id: &str, key: &KeyRef, ek: &[u8]) -> Result<()> {
        let id = checked_id(id, 'e')?;
        let mut body = json!({"fv": key.version(), "ek": crate::sync::za::crypto::b64(ek)});
        if let Some(f) = key.folder() {
            body["folder"] = json!(f);
        }
        self.with_body(
            reqwest::Method::POST,
            &format!("/v1/mail/za/messages/{id}/key"),
            &body,
        )?;
        Ok(())
    }

    // Folder keys.

    /// The account's folder key records at `which` routes. Records too
    /// large, not objects, or past `MOST_FOLDER_RECORDS` are left out.
    pub fn folders(&self, which: Folders) -> Result<FolderList> {
        let answer = self.get(which.prefix(), MOST_PAGE)?;
        let records: Vec<Value> = answer["folders"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| r.is_object() && r.to_string().len() <= MOST_RECORD)
            .take(MOST_FOLDER_RECORDS)
            .cloned()
            .collect();
        let states: Vec<FolderState> = answer["keys"]
            .as_array()
            .into_iter()
            .flatten()
            .take(MOST_FOLDER_RECORDS)
            .filter_map(|k| serde_json::from_value(k.clone()).ok())
            .collect();
        Ok(FolderList { records, states })
    }
    /// A challenge for registering folder key `folder`.`version`.
    pub fn folder_challenge(&self, folder: &str, version: u64) -> Result<Challenge> {
        ensure!(
            crate::sync::za::crypto::valid_folder(folder),
            t!("zero-access-unexpected-answer")
        );
        let answer = self.with_body(
            reqwest::Method::POST,
            &format!(
                "{}/{folder}/{version}/challenge",
                Folders::of(folder).prefix()
            ),
            &json!({}),
        )?;
        let sealed = answer["challenge"]
            .as_str()
            .and_then(|c| crate::sync::za::crypto::unb64(c).ok())
            .filter(|c| c.len() <= 256)
            .with_context(|| t!("zero-access-unexpected-answer"))?;
        Ok(Challenge {
            sealed,
            service_version: answer["serviceVersion"]
                .as_u64()
                .with_context(|| t!("zero-access-unexpected-answer"))?,
            expires: answer["expires"]
                .as_i64()
                .with_context(|| t!("zero-access-unexpected-answer"))?,
        })
    }
    /// Registers folder key record `record` (create-only) with `proof`,
    /// the answer to its challenge.
    pub fn put_folder(
        &self,
        folder: &str,
        version: u64,
        record: &Value,
        proof: &str,
    ) -> Result<()> {
        ensure!(
            crate::sync::za::crypto::valid_folder(folder),
            t!("zero-access-unexpected-answer")
        );
        self.send(
            self.rest
                .request(
                    reqwest::Method::PUT,
                    &format!("{}/{folder}/{version}", Folders::of(folder).prefix()),
                )?
                .header("ZA-Proof", proof)
                .json(record),
        )?;
        Ok(())
    }
    /// Hands a message to the server to deliver (its plaintext, over TLS,
    /// as for mail arriving); it keeps none of it once delivered.
    pub fn send_message(
        &self,
        from: &str,
        to: &[String],
        raw: &[u8],
        require_tls: bool,
        send_at: Option<i64>,
    ) -> Result<()> {
        ensure!(!to.is_empty(), t!("zero-access-add-a-recipient"));
        let mut body = json!({
            "mailFrom": from,
            "rcptTo": to,
            "message": base64::engine::general_purpose::STANDARD.encode(raw),
            "requireTls": require_tls,
        });
        if let Some(at) = send_at.and_then(|t| chrono::DateTime::from_timestamp(t, 0)) {
            body["sendAt"] = json!(at.to_rfc3339());
        }
        self.with_body(reqwest::Method::POST, "/v1/mail/za/send", &body)?;
        Ok(())
    }
    pub fn create_mailbox(&self, name: &str) -> Result<RemoteMailbox> {
        let m: RemoteMailbox = serde_json::from_value(self.with_body(
            reqwest::Method::POST,
            "/v1/mail/za/mailboxes",
            &json!({"name": name}),
        )?)?;
        checked_id(&m.id, 'm')?;
        Ok(m)
    }
    pub fn rename_mailbox(&self, id: &str, name: &str) -> Result<()> {
        let id = checked_id(id, 'm')?;
        self.with_body(
            reqwest::Method::PATCH,
            &format!("/v1/mail/za/mailboxes/{id}"),
            &json!({"name": name}),
        )?;
        Ok(())
    }
    pub fn delete_mailbox(&self, id: &str) -> Result<()> {
        let id = checked_id(id, 'm')?;
        self.send(self.rest.request(
            reqwest::Method::DELETE,
            &format!("/v1/mail/za/mailboxes/{id}"),
        )?)?;
        Ok(())
    }

    // Calendars and contacts.

    pub fn collections(&self) -> Result<CollectionList> {
        let answer: Collections =
            serde_json::from_value(self.get("/v1/dav/za/collections", MOST_PAGE)?)?;
        let known = |c: &Collection| {
            valid_id(&c.id, 'c') && matches!(c.kind.as_str(), "calendar" | "addressbook")
        };
        let mut own = answer.collections;
        own.retain(known);
        // One of the account's own is never taken for another's.
        let mut shared = answer.shared;
        shared.retain(|c| known(c) && c.owner.is_some() && !own.iter().any(|o| o.id == c.id));
        Ok(CollectionList {
            account: account_number(&answer.account_id)?,
            own,
            shared,
        })
    }
    /// Makes a calendar (`kind` "calendar") or address book
    /// ("addressbook"). `components` lists what a calendar takes
    /// (`VEVENT,VTODO`, `VJOURNAL` for notes alone); empty: the server's
    /// default, events and tasks. `sealed`: the name and colour sealed here,
    /// sent in their place.
    pub fn create_collection(
        &self,
        kind: &str,
        name: &str,
        color: &str,
        components: &str,
        sealed: Option<&std::collections::BTreeMap<String, Vec<u8>>>,
    ) -> Result<Collection> {
        let mut body = json!({"kind": kind});
        if let Some(sealed) = sealed {
            body["sealedProps"] = crate::sync::za::share::sealed_json(sealed);
        } else {
            body["name"] = json!(name);
            if !color.is_empty() {
                body["color"] = json!(color);
            }
        }
        if !components.is_empty() {
            body["components"] = json!(components);
        }
        let c: Collection = serde_json::from_value(self.with_body(
            reqwest::Method::POST,
            "/v1/dav/za/collections",
            &body,
        )?)?;
        checked_id(&c.id, 'c')?;
        Ok(c)
    }
    pub fn update_collection(
        &self,
        id: &str,
        name: Option<&str>,
        color: Option<&str>,
    ) -> Result<()> {
        let id = checked_id(id, 'c')?;
        let mut body = json!({});
        if let Some(n) = name {
            body["name"] = json!(n);
        }
        if let Some(c) = color {
            body["color"] = json!(c);
        }
        self.with_body(
            reqwest::Method::PATCH,
            &format!("/v1/dav/za/collections/{id}"),
            &body,
        )?;
        Ok(())
    }
    pub fn delete_collection(&self, id: &str) -> Result<()> {
        let id = checked_id(id, 'c')?;
        self.send(self.rest.request(
            reqwest::Method::DELETE,
            &format!("/v1/dav/za/collections/{id}"),
        )?)?;
        Ok(())
    }
    /// One page of a collection's objects: all of them (`since` 0) or
    /// those changed since `since`, after object `after`.
    pub fn objects(&self, collection: &str, since: i64, after: Option<&str>) -> Result<ObjectPage> {
        let collection = checked_id(collection, 'c')?;
        let mut path = format!(
            "/v1/dav/za/collections/{collection}/objects?since={}&limit=200",
            since.max(0)
        );
        if let Some(a) = after {
            path.push_str(&format!("&after={}", crate::sync::rest::escape(a)));
        }
        let page: ObjectPage = serde_json::from_value(self.get(&path, MOST_PAGE)?)?;
        Ok(page)
    }
    /// A sealed object, fetched alone.
    pub fn object(&self, collection: &str, name: &str) -> Result<Vec<u8>> {
        let collection = checked_id(collection, 'c')?;
        let r = self.send(self.rest.request(
            reqwest::Method::GET,
            &format!(
                "/v1/dav/za/collections/{collection}/objects/{}",
                crate::sync::rest::escape(name)
            ),
        )?)?;
        read_limited(r, MOST_OBJECT)
    }
    /// Stores a sealed object; its new ETag. `if_match`: the ETag it had
    /// when read (None for a new one, which mustn't exist yet).
    pub fn put_object(
        &self,
        collection: &str,
        name: &str,
        sealed: &[u8],
        uid_hash: &str,
        comp: &str,
        if_match: Option<&str>,
    ) -> Result<String> {
        let collection = checked_id(collection, 'c')?;
        let mut body = json!({
            "data": base64::engine::general_purpose::STANDARD.encode(sealed),
            "uidHash": uid_hash,
            "comp": comp,
        });
        match if_match.filter(|m| !m.is_empty()) {
            Some(m) => body["ifMatch"] = json!(m),
            None => body["ifNoneMatch"] = json!("*"),
        }
        let answer = self.with_body(
            reqwest::Method::PUT,
            &format!(
                "/v1/dav/za/collections/{collection}/objects/{}",
                crate::sync::rest::escape(name)
            ),
            &body,
        )?;
        Ok(answer["etag"].as_str().unwrap_or_default().to_owned())
    }
    pub fn delete_object(
        &self,
        collection: &str,
        name: &str,
        if_match: Option<&str>,
    ) -> Result<()> {
        let collection = checked_id(collection, 'c')?;
        let mut request = self.rest.request(
            reqwest::Method::DELETE,
            &format!(
                "/v1/dav/za/collections/{collection}/objects/{}",
                crate::sync::rest::escape(name)
            ),
        )?;
        if let Some(m) = if_match.filter(|m| !m.is_empty()) {
            request = request.header(reqwest::header::IF_MATCH, m);
        }
        match self.send(request) {
            Ok(_) => Ok(()),
            Err(e) if crate::sync::rest::not_found(&e) => Ok(()),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::rest::test_server::{json as answer, start};

    fn tls() -> native_tls::TlsConnector {
        native_tls::TlsConnector::new().unwrap()
    }

    #[test]
    fn ids_and_names_are_checked_before_they_go_into_paths() {
        assert!(valid_id("m12", 'm'));
        assert!(!valid_id("m", 'm'));
        assert!(!valid_id("m1/../x", 'm'));
        assert!(!valid_id("e12", 'm'));
        assert!(valid_blob_id("00112233445566778899aabbccddeeff"));
        assert!(!valid_blob_id("00112233445566778899AABBCCDDEEFF"));
        assert!(valid_object_name("e1.ics", ".ics"));
        assert!(!valid_object_name("../e.ics", ".ics"));
        assert!(!valid_object_name("e1.vcf", ".ics"));
        assert_eq!(account_number("a42").unwrap(), 42);
        assert!(looks_like_app_password(
            "9d2udtfz-kmvcmrvx-wgdfx779-m9k65kui"
        ));
        assert!(!looks_like_app_password("hunter2"));
        assert!(!looks_like_app_password(
            "9D2UDTFZ-KMVCMRVX-WGDFX779-M9K65KUI"
        ));
        assert!(account_number("42").is_err());
        assert!(account_number("a-1").is_err());
    }

    #[test]
    fn refusals_are_typed() {
        let server = start(|r| match r.path.as_str() {
            "/v1/mail/za/mailboxes" => answer(
                409,
                serde_json::json!({"error": "not_zero_access", "error_description": "x"}),
            ),
            p if p.starts_with("/v1/dav/za/collections/c1/objects?since=9") => {
                answer(410, serde_json::json!({"error": "invalid_sync_token"}))
            }
            p if p.starts_with("/v1/dav/za/collections/c1/objects/") => {
                answer(412, serde_json::json!({"error": "changed"}))
            }
            "/v1/mail/za/messages/e5/blob" => {
                (200, "application/octet-stream".into(), b"PZM1....".to_vec())
            }
            _ => answer(404, serde_json::json!({"error": "not_found"})),
        });
        let api = Api::new(&server.base, "token", tls()).unwrap();
        assert!(
            api.mailboxes()
                .unwrap_err()
                .downcast_ref::<NotZeroAccess>()
                .is_some()
        );
        assert!(
            api.objects("c1", 9, None)
                .unwrap_err()
                .downcast_ref::<StartOver>()
                .is_some()
        );
        assert!(
            api.put_object("c1", "a.ics", b"x", "z:0", "VEVENT", Some("\"e\""))
                .unwrap_err()
                .downcast_ref::<Changed>()
                .is_some()
        );
        assert_eq!(api.blob("e5").unwrap(), b"PZM1....");
        assert!(api.blob("e5/../x").is_err());
        // Deleting what's gone already is done.
        assert!(api.delete("e9").is_ok());
        let bad = Api::new(&server.base, "other", tls()).unwrap();
        assert!(
            bad.blob("e5")
                .unwrap_err()
                .downcast_ref::<AccessFailure>()
                .is_some()
        );
    }
}
