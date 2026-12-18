//! Exchange ActiveSync (MS-ASHTTP, MS-ASCMD, MS-ASPROV), for Exchange
//! servers that offer ActiveSync but not EWS: WBXML commands (`wbxml.rs`)
//! POSTed to the server's `/Microsoft-Server-ActiveSync`, signed in as EWS
//! is (`send_as`: NTLMv2 bound to the TLS channel, Kerberos, Basic over TLS
//! where the account chose it, or an organization's token).
//!
//! ActiveSync is a device's protocol: the server knows this computer by a
//! device id of its own (`State::device_id`), may ask it to accept a policy
//! first (Provision), and hands out changes against sync keys, one per
//! folder and one for the folder list. Picacho accepts a policy only for
//! what it does: one asking for a device password or encryption is
//! acknowledged as partly applied (which the organization may refuse), and
//! a request to wipe the device is never carried out.
//!
//! Mail is listed by Sync (its headers, flags and categories, and the
//! start of its text), read whole as MIME through ItemOperations, moved
//! with MoveItems and sent as MIME with SendMail, which keeps the copy in
//! Sent Items. The keys are `State`, which Manage keeps (`manage/activesync.rs`).
use super::{Auth, Binding, Reach};
use crate::sync::apart::Parts;
use anyhow::{Context, Result, bail, ensure};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use wbxml::{
    Element as E, airsync, base, compose, email, email2, estimate, folders, items, mv, ping,
    provision, settings,
};

#[cfg(test)]
pub(crate) mod tests;
pub mod wbxml;

/// Where ActiveSync is on a server.
pub const PATH: &str = "/Microsoft-Server-ActiveSync";
/// How this computer calls itself to the server (Settings → Mobile devices
/// in Outlook on the web lists it so).
const DEVICE_TYPE: &str = "Picacho";
const POLICY_TYPE: &str = "MS-EAS-Provisioning-WBXML";
const WBXML: &str = "application/vnd.ms-sync.wbxml";
/// The protocol versions Picacho speaks, the one preferred first: 14.1
/// (Exchange 2010 SP1 and later) has everything mail needs and is what
/// most servers speak best.
const VERSIONS: &[&str] = &["14.1", "16.1", "16.0", "14.0", "12.1"];
/// The most folders a FolderSync may give.
const MAX_FOLDERS: usize = 10_000;
/// The most categories kept per message.
const MAX_CATEGORIES: usize = 64;
/// The most messages one Sync answer is asked for.
pub const WINDOW: usize = 100;
/// How much of a message's text Sync gives, for its preview.
const PREVIEW_BYTES: usize = 256;
/// How long a Ping waits for news, in seconds (Exchange takes 60 to 3540).
pub const HEARTBEAT: u64 = 480;
/// The largest message read whole: what an answer may hold, less the
/// WBXML around it.
pub const WHOLE_MOST: usize = (super::MOST as usize) - 64 * 1024;

/// Whether `url` is ActiveSync's address rather than EWS's.
pub fn is_url(url: &str) -> bool {
    url::Url::parse(url.trim())
        .is_ok_and(|u| u.path().trim_end_matches('/').eq_ignore_ascii_case(PATH))
}

/// ActiveSync's address on the server whose EWS address is `ews`.
pub fn url_beside(ews: &str) -> Option<String> {
    let mut u = url::Url::parse(ews.trim()).ok()?;
    u.set_path(PATH);
    u.set_query(None);
    u.set_fragment(None);
    Some(u.to_string())
}

/// What the server and this computer keep between sessions: the device's
/// id, the policy accepted, and the sync keys. Kept by Manage after every
/// command that changes it (`Session::open`'s `keep`).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct State {
    pub device_id: String,
    #[serde(default)]
    pub policy_key: String,
    /// The folder list's sync key ("" or "0": none yet).
    #[serde(default)]
    pub folder_key: String,
    #[serde(default)]
    pub folders: Vec<Folder>,
    /// Each folder's sync key, by its id.
    #[serde(default)]
    pub keys: BTreeMap<String, String>,
    /// Folders being listed again from the start, whose messages not
    /// listed again are gone once it ends.
    #[serde(default)]
    pub resyncing: BTreeSet<String>,
}
impl State {
    pub fn new() -> Self {
        Self {
            device_id: uuid::Uuid::new_v4().simple().to_string().to_uppercase(),
            ..Default::default()
        }
    }
}

/// A folder as FolderSync lists it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Folder {
    pub id: String,
    /// "0" at the top.
    pub parent: String,
    pub name: String,
    /// ActiveSync's folder type: 2 Inbox, 3 Drafts, 4 Deleted Items, 5 Sent
    /// Items, 6 Outbox, 1 and 12 other mail folders; the rest aren't mail.
    pub kind: u8,
}
impl Folder {
    pub fn holds_mail(&self) -> bool {
        matches!(self.kind, 1..=5 | 12)
    }
    /// Its path from the top, its ancestors' names before its own.
    pub fn path(&self, all: &[Folder]) -> String {
        let mut names = vec![self.name.as_str()];
        let mut parent = self.parent.as_str();
        for _ in 0..32 {
            let Some(p) = all.iter().find(|f| f.id == parent) else {
                break;
            };
            names.push(p.name.as_str());
            parent = p.parent.as_str();
        }
        names.reverse();
        names.join("/")
    }
}

/// A message at the server: its folder's id and its own.
pub type ItemRef = (String, String);

/// A message as Sync lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub subject: String,
    /// `"Name" <address>`, as the server writes it.
    pub from: String,
    pub to: String,
    pub cc: String,
    pub display_to: String,
    /// Unix seconds.
    pub received: i64,
    pub read: bool,
    pub flagged: bool,
    pub categories: Vec<String>,
    /// 0 low, 1 normal, 2 high.
    pub importance: Option<u8>,
    pub class: String,
    /// Hex.
    pub conversation: String,
    /// 1 replied, 2 replied to all, 3 forwarded.
    pub verb: Option<u8>,
    pub attachments: bool,
    /// About how large it is: its text and its files, as the server
    /// estimates them.
    pub size: u64,
    pub preview: String,
}

/// What changed of a message listed before.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    pub id: String,
    pub read: Option<bool>,
    pub flagged: Option<bool>,
    pub categories: Option<Vec<String>>,
    pub verb: Option<u8>,
}

/// One Sync answer for a folder.
#[derive(Debug, Default)]
pub struct Delta {
    pub added: Vec<Item>,
    pub changed: Vec<Changed>,
    pub deleted: Vec<String>,
    /// More changes wait: ask again.
    pub more: bool,
    /// The folder was listed again from the start and that is done: every
    /// message it holds, by id; those kept here and not among them are gone.
    pub relisted: Option<HashSet<String>>,
}

/// A change made to messages of one folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Read(bool),
    Flag(bool),
    Categories(Vec<String>),
}

/// The folder list changed at the server, or a folder asked about is gone:
/// FolderSync, then ask again.
#[derive(Debug)]
pub struct FoldersChanged;
impl std::fmt::Display for FoldersChanged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("sync-activesync-folders-changed"))
    }
}
impl std::error::Error for FoldersChanged {}

/// The error for a status code the server answered with.
fn refusal(code: u64) -> anyhow::Error {
    match code {
        // Blocked, quarantined, denied, or too many devices.
        126 | 129 | 130 | 177 => anyhow::anyhow!(t!("sync-activesync-device-not-allowed")),
        140 => anyhow::anyhow!(t!("sync-activesync-wipe-requested")),
        141 | 145 => anyhow::anyhow!(t!("sync-activesync-policy-refused")),
        // Server errors and "try again".
        110 | 111 | 16 => anyhow::anyhow!(
            "[THROTTLED] {}",
            t!("sync-activesync-answered", status = code)
        ),
        _ => anyhow::anyhow!(t!("sync-activesync-answered", status = code)),
    }
}

/// The status a command's answer carries at its top, where it does.
fn status_of(root: &E) -> Option<u64> {
    let tag = match root.tag {
        t if t == airsync::SYNC => airsync::STATUS,
        t if t.0 == 7 => folders::STATUS,
        t if t == provision::PROVISION => provision::STATUS,
        t if t == items::ITEM_OPERATIONS => items::STATUS,
        t if t == ping::PING => ping::STATUS,
        t if t == compose::SEND_MAIL => compose::STATUS,
        t if t == estimate::GET_ITEM_ESTIMATE => estimate::STATUS,
        _ => return None,
    };
    root.number_of(tag)
}

fn time(text: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(text.trim())
        .map(|t| t.timestamp())
        .unwrap_or_default()
}

fn flag_of(data: &E) -> Option<bool> {
    data.child(email::FLAG)
        .map(|f| f.number_of(email::FLAG_STATUS) == Some(2))
}

fn categories_of(data: &E) -> Option<Vec<String>> {
    data.child(email::CATEGORIES).map(|c| {
        c.children(email::CATEGORY)
            .map(E::string)
            .filter(|s| !s.trim().is_empty())
            .take(MAX_CATEGORIES)
            .collect()
    })
}

fn item_of(id: String, data: &E) -> Item {
    let body = data.child(base::BODY);
    let attachments: Vec<&E> = data
        .child(base::ATTACHMENTS)
        .map(|a| a.children(base::ATTACHMENT).collect())
        .unwrap_or_default();
    let body_size = body
        .and_then(|b| b.number_of(base::ESTIMATED_DATA_SIZE))
        .unwrap_or_default();
    // Files go as base64 in the message: a third larger.
    let files_size: u64 = attachments
        .iter()
        .filter_map(|a| a.number_of(base::ESTIMATED_DATA_SIZE))
        .map(|s| s.saturating_mul(4) / 3)
        .sum();
    let preview: String = body
        .map(|b| b.text_of(base::DATA))
        .unwrap_or_default()
        .chars()
        .take(PREVIEW_BYTES)
        .collect();
    Item {
        id,
        subject: data.text_of(email::SUBJECT),
        from: data.text_of(email::FROM),
        to: data.text_of(email::TO),
        cc: data.text_of(email::CC),
        display_to: data.text_of(email::DISPLAY_TO),
        received: time(&data.text_of(email::DATE_RECEIVED)),
        read: data.number_of(email::READ) == Some(1),
        flagged: flag_of(data).unwrap_or(false),
        categories: categories_of(data).unwrap_or_default(),
        importance: data.number_of(email::IMPORTANCE).map(|i| i.min(2) as u8),
        class: data.text_of(email::MESSAGE_CLASS),
        conversation: data
            .child(email2::CONVERSATION_ID)
            .map(|c| c.data.iter().map(|b| format!("{b:02x}")).collect())
            .unwrap_or_default(),
        verb: data
            .number_of(email2::LAST_VERB_EXECUTED)
            .filter(|v| (1..=3).contains(v))
            .map(|v| v as u8),
        attachments: !attachments.is_empty(),
        size: body_size.saturating_add(files_size),
        preview,
    }
}

/// A signed-in ActiveSync connection, holding the device's `State`.
pub struct Session {
    http: reqwest::blocking::Client,
    url: Mutex<String>,
    auth: Auth,
    /// The sign-in name, as the server is told in each request.
    user: String,
    binding: Binding,
    /// As EWS's (`Session::one_at_a_time`): NTLM signs in the connection.
    one_at_a_time: Mutex<()>,
    ntlm_kept: AtomicBool,
    tls: crate::sync::trust::Tls,
    /// The protocol version spoken, once the server said which it has.
    version: Mutex<Option<&'static str>>,
    state: Mutex<State>,
    /// Held while a command reads and advances sync keys, so two never use
    /// the same key.
    keys: Mutex<()>,
    /// Keeps the state wherever it changed.
    keep: Box<dyn Fn(&State) + Send + Sync>,
    /// The messages listed so far in each folder being listed again.
    relisting: Mutex<HashMap<String, HashSet<String>>>,
}

impl Session {
    pub fn open(
        url: &str,
        user: &str,
        auth: Auth,
        tls: crate::sync::trust::Tls,
        state: State,
        keep: impl Fn(&State) + Send + Sync + 'static,
    ) -> Result<Self> {
        Ok(Self {
            http: super::client_timing(tls.clone(), super::TRANSFER_TIMEOUT)?,
            url: Mutex::new(url.trim().to_owned()),
            auth,
            user: user.to_owned(),
            binding: Binding::default(),
            one_at_a_time: Mutex::new(()),
            ntlm_kept: AtomicBool::new(false),
            tls,
            version: Mutex::new(None),
            state: Mutex::new(state),
            keys: Mutex::new(()),
            keep: Box::new(keep),
            relisting: Mutex::new(HashMap::new()),
        })
    }

    fn change_state(&self, change: impl FnOnce(&mut State)) {
        let mut state = self.state.lock().unwrap();
        change(&mut state);
        (self.keep)(&state);
    }

    fn url(&self) -> String {
        self.url.lock().unwrap().clone()
    }

    fn query(&self, cmd: &str) -> String {
        let device = self.state.lock().unwrap().device_id.clone();
        let user: String = url::form_urlencoded::byte_serialize(self.user.as_bytes()).collect();
        format!(
            "{}?Cmd={cmd}&User={user}&DeviceId={device}&DeviceType={DEVICE_TYPE}",
            self.url()
        )
    }

    /// The protocol version to speak: the best of what the server offers
    /// (OPTIONS), asked once a session.
    pub fn version(&self) -> Result<&'static str> {
        if let Some(v) = *self.version.lock().unwrap() {
            return Ok(v);
        }
        let response = {
            let _one = matches!(self.auth, Auth::Ntlm(_))
                .then(|| self.one_at_a_time.lock().unwrap_or_else(|e| e.into_inner()));
            super::send_as(
                reqwest::Method::OPTIONS,
                &self.http,
                &self.url(),
                &self.auth,
                "",
                &[],
                Vec::new(),
                &self.binding,
                Reach::Server,
                Some(super::REQUEST_TIMEOUT),
                Some(&self.ntlm_kept),
            )?
        };
        let status = response.status().as_u16();
        let offered = response
            .headers()
            .get("ms-asprotocolversions")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let _ = super::read(response);
        if status == 403 {
            bail!(t!("sync-activesync-device-not-allowed"));
        }
        ensure!(
            (200..300).contains(&status) && !offered.is_empty(),
            t!("sync-activesync-not-offered")
        );
        let offered: Vec<&str> = offered.split(',').map(str::trim).collect();
        let version = VERSIONS
            .iter()
            .copied()
            .find(|v| offered.contains(v))
            .with_context(|| t!("sync-activesync-not-offered"))?;
        *self.version.lock().unwrap() = Some(version);
        if let Ok(url) = url::Url::parse(&self.url()) {
            crate::sync::health::note_server(
                crate::sync::health::Server::new(
                    crate::sync::health::Protocol::Ews,
                    url.host_str().unwrap_or_default(),
                    url.port_or_known_default().unwrap_or(443),
                    offered.iter().map(|v| format!("ActiveSync {v}")),
                    std::iter::empty::<&str>(),
                )
                .detail("ActiveSync version", version),
            );
        }
        Ok(version)
    }
    fn modern(&self) -> Result<bool> {
        Ok(self.version()? != "12.1")
    }

    /// POSTs `body` as command `cmd`: the answer's status, headers and bytes.
    fn post(
        &self,
        cmd: &str,
        body: Vec<u8>,
        content_type: &str,
        query: &str,
    ) -> Result<(u16, reqwest::header::HeaderMap, Vec<u8>)> {
        let version = self.version()?;
        let policy = self.state.lock().unwrap().policy_key.clone();
        let mut headers = vec![("MS-ASProtocolVersion", version.to_owned())];
        if !policy.is_empty() {
            headers.push(("X-MS-PolicyKey", policy));
        }
        let url = format!("{}{query}", self.query(cmd));
        let response = {
            let _one = matches!(self.auth, Auth::Ntlm(_))
                .then(|| self.one_at_a_time.lock().unwrap_or_else(|e| e.into_inner()));
            super::send_as(
                reqwest::Method::POST,
                &self.http,
                &url,
                &self.auth,
                content_type,
                &headers,
                body,
                &self.binding,
                Reach::Server,
                Some(super::TRANSFER_TIMEOUT),
                Some(&self.ntlm_kept),
            )?
        };
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let (_, bytes) = super::read(response)?;
        Ok((status, headers, bytes))
    }

    /// Sends a command; the answer, or `None` where it was empty. Asked to
    /// accept the policy first, or sent to another server, it does and asks
    /// again (once).
    fn command(&self, cmd: &str, request: &E) -> Result<Option<E>> {
        self.command_with(cmd, wbxml::encode(request), WBXML, "")
    }
    fn command_with(
        &self,
        cmd: &str,
        body: Vec<u8>,
        content_type: &str,
        query: &str,
    ) -> Result<Option<E>> {
        for attempt in 0..2 {
            let again = attempt == 0;
            let (status, headers, bytes) = self.post(cmd, body.clone(), content_type, query)?;
            match status {
                449 if again => {
                    self.provision()?;
                    continue;
                }
                451 if again => {
                    let to = headers
                        .get("x-ms-location")
                        .and_then(|v| v.to_str().ok())
                        .filter(|to| is_url(to))
                        .filter(|to| to.starts_with("https://") || cfg!(test))
                        .with_context(|| t!("sync-activesync-answered", status = status))?;
                    *self.url.lock().unwrap() = to.trim().to_owned();
                    continue;
                }
                403 => bail!(t!("sync-activesync-device-not-allowed")),
                404 => bail!(t!("sync-activesync-not-offered")),
                429 | 503 => bail!(
                    "[THROTTLED] {}",
                    t!(
                        "sync-rest-is-limiting-requests",
                        service = "Exchange",
                        status = status
                    )
                ),
                s if !(200..300).contains(&s) => {
                    bail!(t!("sync-activesync-answered", status = s))
                }
                _ => {}
            }
            if bytes.is_empty() {
                return Ok(None);
            }
            let answer = wbxml::decode(&bytes)?;
            match status_of(&answer) {
                Some(142..=144) if again => {
                    self.provision()?;
                    continue;
                }
                Some(code) if code >= 100 => return Err(refusal(code)),
                _ => return Ok(Some(answer)),
            }
        }
        bail!(t!("sync-activesync-policy-refused"))
    }

    /// Accepts the organization's policy for this device (MS-ASPROV): asks
    /// for it, then acknowledges it, keeping the key the server gives.
    fn provision(&self) -> Result<()> {
        self.change_state(|s| s.policy_key = "0".into());
        let mut first = E::new(provision::PROVISION);
        if matches!(self.version()?, "14.1" | "16.0" | "16.1") {
            first = first.with(
                E::new(settings::DEVICE_INFORMATION).with(
                    E::new(settings::SET)
                        .with(E::text(settings::MODEL, DEVICE_TYPE))
                        .with(E::text(settings::FRIENDLY_NAME, DEVICE_TYPE))
                        .with(E::text(settings::OS, std::env::consts::OS))
                        .with(E::text(settings::USER_AGENT, crate::sync::USER_AGENT)),
                ),
            );
        }
        let policy = |key: Option<&str>, status: Option<&str>| {
            let mut p =
                E::new(provision::POLICY).with(E::text(provision::POLICY_TYPE, POLICY_TYPE));
            if let Some(key) = key {
                p = p.with(E::text(provision::POLICY_KEY, key));
            }
            if let Some(status) = status {
                p = p.with(E::text(provision::STATUS, status));
            }
            E::new(provision::POLICIES).with(p)
        };
        let ask = |request: E| -> Result<E> {
            let (status, _, bytes) = self.post("Provision", wbxml::encode(&request), WBXML, "")?;
            if status == 403 {
                bail!(t!("sync-activesync-device-not-allowed"));
            }
            ensure!(
                (200..300).contains(&status) && !bytes.is_empty(),
                t!("sync-activesync-answered", status = status)
            );
            let answer = wbxml::decode(&bytes)?;
            if answer.child(provision::REMOTE_WIPE).is_some() {
                bail!(t!("sync-activesync-wipe-requested"));
            }
            match answer.number_of(provision::STATUS) {
                Some(1) => Ok(answer),
                Some(code) => Err(refusal(code)),
                None => bail!(t!("sync-activesync-answered", status = status)),
            }
        };
        let answer = ask(first.with(policy(None, None)))?;
        let offered = answer
            .at(&[provision::POLICIES, provision::POLICY])
            .with_context(|| t!("sync-activesync-policy-refused"))?;
        match offered.number_of(provision::STATUS) {
            Some(1) => {}
            // No policy for this device: nothing to accept.
            Some(2) => return Ok(()),
            _ => bail!(t!("sync-activesync-policy-refused")),
        }
        let temporary = offered.text_of(provision::POLICY_KEY);
        // Only what Picacho does is said to be applied: a device password
        // or encryption it doesn't enforce, so those are partly applied.
        let demands = offered
            .at(&[provision::DATA, provision::EAS_PROVISION_DOC])
            .is_some_and(|doc| {
                [
                    provision::DEVICE_PASSWORD_ENABLED,
                    provision::REQUIRE_DEVICE_ENCRYPTION,
                    provision::REQUIRE_STORAGE_CARD_ENCRYPTION,
                ]
                .iter()
                .any(|t| doc.number_of(*t) == Some(1))
            });
        self.change_state(|s| s.policy_key = temporary.clone());
        let applied = if demands { "2" } else { "1" };
        let answer =
            ask(E::new(provision::PROVISION).with(policy(Some(&temporary), Some(applied))))?;
        let accepted = answer
            .at(&[provision::POLICIES, provision::POLICY])
            .filter(|p| p.number_of(provision::STATUS) == Some(1))
            .map(|p| p.text_of(provision::POLICY_KEY))
            .filter(|k| !k.is_empty())
            .with_context(|| t!("sync-activesync-policy-refused"))?;
        self.change_state(|s| s.policy_key = accepted);
        Ok(())
    }

    // Folders.

    /// The folders as last listed.
    pub fn folders(&self) -> Vec<Folder> {
        self.state.lock().unwrap().folders.clone()
    }

    /// Lists the folders' changes since the last time (FolderSync). A key
    /// the server no longer knows starts the list over, and every folder's
    /// messages with it.
    pub fn folder_sync(&self) -> Result<Vec<Folder>> {
        let _keys = self.keys.lock().unwrap_or_else(|e| e.into_inner());
        for attempt in 0..2 {
            let key = match self.state.lock().unwrap().folder_key.as_str() {
                "" => "0".to_owned(),
                k => k.to_owned(),
            };
            let request = E::new(folders::FOLDER_SYNC).with(E::text(folders::SYNC_KEY, &key));
            let answer = self
                .command("FolderSync", &request)?
                .with_context(|| t!("sync-activesync-answered", status = 0))?;
            match answer.number_of(folders::STATUS) {
                Some(1) => {}
                // The key is gone: everything over again.
                Some(9) if attempt == 0 => {
                    self.start_over();
                    continue;
                }
                Some(code) => return Err(refusal(code)),
                None => bail!(t!("sync-activesync-answered", status = 0)),
            }
            let new_key = answer.text_of(folders::SYNC_KEY);
            let changes = answer.child(folders::CHANGES);
            let mut list = if key == "0" {
                Vec::new()
            } else {
                self.folders()
            };
            for change in changes.iter().flat_map(|c| c.children.iter()) {
                let id = change.text_of(folders::SERVER_ID);
                if change.tag == folders::DELETE {
                    list.retain(|f| f.id != id);
                    continue;
                }
                if change.tag != folders::ADD && change.tag != folders::UPDATE {
                    continue;
                }
                let folder = Folder {
                    id: id.clone(),
                    parent: change.text_of(folders::PARENT_ID),
                    name: change.text_of(folders::DISPLAY_NAME),
                    kind: change
                        .number_of(folders::TYPE)
                        .and_then(|t| u8::try_from(t).ok())
                        .or_else(|| list.iter().find(|f| f.id == id).map(|f| f.kind))
                        .unwrap_or(1),
                };
                if let Some(f) = list.iter_mut().find(|f| f.id == id) {
                    *f = folder;
                } else if list.len() < MAX_FOLDERS {
                    list.push(folder);
                }
            }
            let ids: HashSet<&str> = list.iter().map(|f| f.id.as_str()).collect();
            self.change_state(|s| {
                if !new_key.is_empty() {
                    s.folder_key = new_key.clone();
                }
                s.keys.retain(|id, _| ids.contains(id.as_str()));
                s.resyncing.retain(|id| ids.contains(id.as_str()));
                s.folders = list.clone();
            });
            return Ok(list);
        }
        bail!(t!("sync-activesync-folders-changed"))
    }

    /// Forgets every key: the folders and their messages are listed again.
    fn start_over(&self) {
        self.relisting.lock().unwrap().clear();
        self.change_state(|s| {
            s.folder_key = "0".into();
            s.folders.clear();
            s.keys.clear();
            s.resyncing.clear();
        });
    }

    /// Runs a folder command (FolderCreate, FolderUpdate, FolderDelete),
    /// which carries the folder list's key and gives a new one.
    fn folder_command(&self, cmd: &str, request: impl Fn(&str) -> E) -> Result<E> {
        for attempt in 0..2 {
            let key = {
                let state = self.state.lock().unwrap();
                state.folder_key.clone()
            };
            if key.is_empty() || key == "0" {
                self.folder_sync()?;
                continue;
            }
            let answer = {
                let _keys = self.keys.lock().unwrap_or_else(|e| e.into_inner());
                self.command(cmd, &request(&key))?
                    .with_context(|| t!("sync-activesync-answered", status = 0))?
            };
            match answer.number_of(folders::STATUS) {
                Some(1) => {
                    let new_key = answer.text_of(folders::SYNC_KEY);
                    if !new_key.is_empty() {
                        self.change_state(|s| s.folder_key = new_key);
                    }
                    return Ok(answer);
                }
                Some(9) if attempt == 0 => {
                    self.folder_sync()?;
                }
                Some(2) => bail!(t!("sync-imap-a-folder-with-that-name-already")),
                Some(4) => return Err(anyhow::Error::new(crate::sync::rest::NotFound)),
                Some(code) => return Err(refusal(code)),
                None => bail!(t!("sync-activesync-answered", status = 0)),
            }
        }
        bail!(t!("sync-activesync-folders-changed"))
    }

    /// Makes a mail folder in `parent` ("0": at the top): its id.
    pub fn create_folder(&self, parent: &str, name: &str) -> Result<String> {
        let answer = self.folder_command("FolderCreate", |key| {
            E::new(folders::FOLDER_CREATE)
                .with(E::text(folders::SYNC_KEY, key))
                .with(E::text(folders::PARENT_ID, parent))
                .with(E::text(folders::DISPLAY_NAME, name))
                .with(E::text(folders::TYPE, "12"))
        })?;
        let id = answer.text_of(folders::SERVER_ID);
        ensure!(!id.is_empty(), t!("sync-activesync-answered", status = 0));
        self.change_state(|s| {
            s.folders.push(Folder {
                id: id.clone(),
                parent: parent.to_owned(),
                name: name.to_owned(),
                kind: 12,
            })
        });
        Ok(id)
    }
    /// Renames folder `id`, where it is.
    pub fn rename_folder(&self, id: &str, name: &str) -> Result<()> {
        let parent = self
            .folders()
            .into_iter()
            .find(|f| f.id == id)
            .map(|f| f.parent)
            .unwrap_or_else(|| "0".into());
        self.folder_command("FolderUpdate", |key| {
            E::new(folders::FOLDER_UPDATE)
                .with(E::text(folders::SYNC_KEY, key))
                .with(E::text(folders::SERVER_ID, id))
                .with(E::text(folders::PARENT_ID, &parent))
                .with(E::text(folders::DISPLAY_NAME, name))
        })?;
        self.change_state(|s| {
            if let Some(f) = s.folders.iter_mut().find(|f| f.id == id) {
                f.name = name.to_owned();
            }
        });
        Ok(())
    }
    pub fn delete_folder(&self, id: &str) -> Result<()> {
        self.folder_command("FolderDelete", |key| {
            E::new(folders::FOLDER_DELETE)
                .with(E::text(folders::SYNC_KEY, key))
                .with(E::text(folders::SERVER_ID, id))
        })?;
        // Its folders inside go with it.
        let mut gone: HashSet<String> = HashSet::from([id.to_owned()]);
        let all = self.folders();
        loop {
            let more: Vec<String> = all
                .iter()
                .filter(|f| gone.contains(&f.parent) && !gone.contains(&f.id))
                .map(|f| f.id.clone())
                .collect();
            if more.is_empty() {
                break;
            }
            gone.extend(more);
        }
        self.change_state(|s| {
            s.folders.retain(|f| !gone.contains(&f.id));
            s.keys.retain(|k, _| !gone.contains(k));
            s.resyncing.retain(|k| !gone.contains(k));
        });
        Ok(())
    }

    // Messages.

    fn options(&self, filter: u8) -> Result<E> {
        let mut options =
            E::new(airsync::OPTIONS).with(E::text(airsync::FILTER_TYPE, filter.to_string()));
        if !self.modern()? {
            options = options.with(E::text(airsync::MIME_SUPPORT, "0"));
        }
        Ok(options.with(
            E::new(base::BODY_PREFERENCE)
                .with(E::text(base::TYPE, "1"))
                .with(E::text(base::TRUNCATION_SIZE, PREVIEW_BYTES.to_string())),
        ))
    }

    /// The Sync request for `collection` with `key`: its changes asked for
    /// (`get_changes`) and `commands` sent.
    fn sync_request(
        &self,
        collection: &str,
        key: &str,
        get_changes: bool,
        options: Option<E>,
        commands: Option<(E, bool)>,
    ) -> Result<E> {
        let mut c = E::new(airsync::COLLECTION);
        if !self.modern()? {
            c = c.with(E::text(airsync::CLASS, "Email"));
        }
        c = c
            .with(E::text(airsync::SYNC_KEY, key))
            .with(E::text(airsync::COLLECTION_ID, collection));
        if key != "0" {
            if let Some((_, to_trash)) = &commands {
                c = c.with(E::text(
                    airsync::DELETES_AS_MOVES,
                    if *to_trash { "1" } else { "0" },
                ));
            }
            c = c.with(E::text(
                airsync::GET_CHANGES,
                if get_changes { "1" } else { "0" },
            ));
            if get_changes {
                c = c.with(E::text(airsync::WINDOW_SIZE, WINDOW.to_string()));
            }
        }
        if let Some(options) = options {
            c = c.with(options);
        }
        if key != "0"
            && let Some((commands, _)) = commands
        {
            c = c.with(commands);
        }
        Ok(E::new(airsync::SYNC).with(E::new(airsync::COLLECTIONS).with(c)))
    }

    /// The collection in a Sync answer, its status checked: a key the
    /// server no longer knows is `Ok(None)`.
    fn sync_answer(answer: &E, collection: &str) -> Result<Option<E>> {
        if let Some(code) = answer.number_of(airsync::STATUS) {
            return match code {
                12 => Err(anyhow::Error::new(FoldersChanged)),
                3 => Ok(None),
                code => Err(refusal(code)),
            };
        }
        let c = answer
            .at(&[airsync::COLLECTIONS])
            .into_iter()
            .flat_map(|c| c.children(airsync::COLLECTION))
            .find(|c| {
                let id = c.text_of(airsync::COLLECTION_ID);
                id.is_empty() || id == collection
            })
            .with_context(|| t!("sync-activesync-answered", status = 0))?;
        match c.number_of(airsync::STATUS) {
            Some(1) | None => Ok(Some(c.clone())),
            Some(3) => Ok(None),
            Some(8 | 12) => Err(anyhow::Error::new(FoldersChanged)),
            Some(code) => Err(refusal(code)),
        }
    }

    fn key_of(&self, collection: &str) -> String {
        let state = self.state.lock().unwrap();
        let relisting = self.relisting.lock().unwrap();
        // Listed again from the start before this session: that listing
        // can't be finished, so it starts again.
        if state.resyncing.contains(collection) && !relisting.contains_key(collection) {
            return "0".into();
        }
        state
            .keys
            .get(collection)
            .cloned()
            .filter(|k| !k.is_empty())
            .unwrap_or_else(|| "0".into())
    }
    fn set_key(&self, collection: &str, key: &str) {
        self.change_state(|s| {
            s.keys.insert(collection.to_owned(), key.to_owned());
        });
    }
    fn forget_key(&self, collection: &str) {
        self.change_state(|s| {
            s.keys.remove(collection);
        });
    }

    /// Gets a first key for `collection`, which starts listing it again.
    fn prime(&self, collection: &str, filter: u8) -> Result<String> {
        let request =
            self.sync_request(collection, "0", false, Some(self.options(filter)?), None)?;
        let answer = self
            .command("Sync", &request)?
            .with_context(|| t!("sync-activesync-answered", status = 0))?;
        let c = Self::sync_answer(&answer, collection)?
            .with_context(|| t!("sync-activesync-answered", status = 3))?;
        let key = c.text_of(airsync::SYNC_KEY);
        ensure!(!key.is_empty(), t!("sync-activesync-answered", status = 0));
        self.relisting
            .lock()
            .unwrap()
            .insert(collection.to_owned(), HashSet::new());
        self.change_state(|s| {
            s.keys.insert(collection.to_owned(), key.clone());
            s.resyncing.insert(collection.to_owned());
        });
        Ok(key)
    }

    /// The next changes of `collection`: at most `WINDOW` messages, listed
    /// from `filter` (ActiveSync's FilterType: 0 all, 1 a day, 2 three
    /// days, 3 a week, 4 two weeks, 5 a month).
    pub fn sync(&self, collection: &str, filter: u8) -> Result<Delta> {
        let _keys = self.keys.lock().unwrap_or_else(|e| e.into_inner());
        for _ in 0..2 {
            let mut key = self.key_of(collection);
            if key == "0" {
                key = self.prime(collection, filter)?;
            }
            let request =
                self.sync_request(collection, &key, true, Some(self.options(filter)?), None)?;
            let Some(answer) = self.command("Sync", &request)? else {
                // Nothing changed.
                return Ok(self.relisted(collection, Delta::default()));
            };
            let Some(c) = Self::sync_answer(&answer, collection)? else {
                self.forget_key(collection);
                continue;
            };
            let mut delta = Delta {
                more: c.child(airsync::MORE_AVAILABLE).is_some(),
                ..Default::default()
            };
            for command in c
                .child(airsync::COMMANDS)
                .into_iter()
                .flat_map(|c| c.children.iter())
            {
                let id = command.text_of(airsync::SERVER_ID);
                if id.is_empty() {
                    continue;
                }
                let data = command.child(airsync::APPLICATION_DATA);
                match command.tag {
                    t if t == airsync::ADD => {
                        if let Some(data) = data {
                            delta.added.push(item_of(id, data));
                        }
                    }
                    t if t == airsync::CHANGE => match data {
                        // Some servers send a changed message whole.
                        Some(data) if data.child(email::DATE_RECEIVED).is_some() => {
                            delta.added.push(item_of(id, data));
                        }
                        Some(data) => delta.changed.push(Changed {
                            id,
                            read: data.number_of(email::READ).map(|r| r == 1),
                            flagged: flag_of(data),
                            categories: categories_of(data),
                            verb: data
                                .number_of(email2::LAST_VERB_EXECUTED)
                                .filter(|v| (1..=3).contains(v))
                                .map(|v| v as u8),
                        }),
                        None => {}
                    },
                    t if t == airsync::DELETE || t == airsync::SOFT_DELETE => {
                        delta.deleted.push(id)
                    }
                    _ => {}
                }
            }
            let new_key = c.text_of(airsync::SYNC_KEY);
            if !new_key.is_empty() {
                self.set_key(collection, &new_key);
            }
            return Ok(self.relisted(collection, delta));
        }
        bail!(t!("sync-activesync-answered", status = 3))
    }

    /// Notes what a folder being listed again gave, and once it is all
    /// listed, says so with every message it holds.
    fn relisted(&self, collection: &str, mut delta: Delta) -> Delta {
        let mut relisting = self.relisting.lock().unwrap();
        let Some(seen) = relisting.get_mut(collection) else {
            return delta;
        };
        seen.extend(delta.added.iter().map(|i| i.id.clone()));
        for id in &delta.deleted {
            seen.remove(id);
        }
        if !delta.more {
            delta.relisted = relisting.remove(collection);
            drop(relisting);
            self.change_state(|s| {
                s.resyncing.remove(collection);
            });
        }
        delta
    }

    /// Sends `commands` for messages of `collection`, asking for none of
    /// its changes (they wait for the next `sync`). Messages gone already
    /// are passed over.
    fn send_commands(&self, collection: &str, commands: E, to_trash: bool) -> Result<()> {
        let _keys = self.keys.lock().unwrap_or_else(|e| e.into_inner());
        let mut key = self.key_of(collection);
        if key == "0" {
            // A folder never listed: its first key, then its messages are
            // listed from the start next time (as `prime` makes them).
            key = self.prime(collection, 0)?;
        }
        let request =
            self.sync_request(collection, &key, false, None, Some((commands, to_trash)))?;
        let Some(answer) = self.command("Sync", &request)? else {
            return Ok(());
        };
        let Some(c) = Self::sync_answer(&answer, collection)? else {
            self.forget_key(collection);
            bail!(t!("sync-activesync-answered", status = 3));
        };
        let new_key = c.text_of(airsync::SYNC_KEY);
        if !new_key.is_empty() {
            self.set_key(collection, &new_key);
        }
        for r in c
            .child(airsync::RESPONSES)
            .into_iter()
            .flat_map(|r| r.children.iter())
        {
            match r.number_of(airsync::STATUS) {
                // Done, or gone already.
                Some(1 | 8) | None => {}
                Some(code) => return Err(refusal(code)),
            }
        }
        Ok(())
    }

    /// Changes messages `ids` of `collection`.
    pub fn edit(&self, collection: &str, ids: &[String], edit: &Edit) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        let data = match edit {
            Edit::Read(read) => E::text(email::READ, if *read { "1" } else { "0" }),
            Edit::Flag(true) => E::new(email::FLAG)
                .with(E::text(email::FLAG_STATUS, "2"))
                .with(E::text(email::FLAG_TYPE, "Flag for follow up")),
            Edit::Flag(false) => E::new(email::FLAG),
            Edit::Categories(names) => {
                // Categories are read-only before 14.0.
                if !self.modern()? {
                    return Ok(());
                }
                E::new(email::CATEGORIES).with_all(
                    names
                        .iter()
                        .take(MAX_CATEGORIES)
                        .map(|n| E::text(email::CATEGORY, n)),
                )
            }
        };
        for chunk in ids.chunks(WINDOW) {
            let commands = E::new(airsync::COMMANDS).with_all(chunk.iter().map(|id| {
                E::new(airsync::CHANGE)
                    .with(E::text(airsync::SERVER_ID, id))
                    .with(E::new(airsync::APPLICATION_DATA).with(data.clone()))
            }));
            self.send_commands(collection, commands, false)?;
        }
        Ok(())
    }

    /// Deletes messages `ids` of `collection`: into Deleted Items
    /// (`to_trash`), or for good.
    pub fn delete(&self, collection: &str, ids: &[String], to_trash: bool) -> Result<()> {
        for chunk in ids.chunks(WINDOW) {
            let commands = E::new(airsync::COMMANDS).with_all(
                chunk
                    .iter()
                    .map(|id| E::new(airsync::DELETE).with(E::text(airsync::SERVER_ID, id))),
            );
            self.send_commands(collection, commands, to_trash)?;
        }
        Ok(())
    }

    /// Moves messages (each its folder and id) into folder `to`: each one's
    /// new id, or "" where it couldn't be moved.
    pub fn move_items(&self, moving: &[ItemRef], to: &str) -> Result<Vec<String>> {
        let mut out = Vec::with_capacity(moving.len());
        for chunk in moving.chunks(WINDOW) {
            let request = E::new(mv::MOVE_ITEMS).with_all(chunk.iter().map(|(folder, id)| {
                E::new(mv::MOVE)
                    .with(E::text(mv::SRC_MSG_ID, id))
                    .with(E::text(mv::SRC_FLD_ID, folder))
                    .with(E::text(mv::DST_FLD_ID, to))
            }));
            let answer = self
                .command("MoveItems", &request)?
                .with_context(|| t!("sync-activesync-answered", status = 0))?;
            let responses: Vec<&E> = answer.children(mv::RESPONSE).collect();
            for (_, id) in chunk {
                let response = responses.iter().find(|r| r.text_of(mv::SRC_MSG_ID) == *id);
                match response.and_then(|r| r.number_of(mv::STATUS)) {
                    Some(3) => out.push(
                        response
                            .map(|r| r.text_of(mv::DST_MSG_ID))
                            .unwrap_or_default(),
                    ),
                    // Gone already: nothing to move.
                    Some(1) => out.push(String::new()),
                    Some(2) => return Err(anyhow::Error::new(FoldersChanged)),
                    Some(code @ (5 | 7)) => {
                        return Err(anyhow::anyhow!(
                            "[THROTTLED] {}",
                            t!("sync-activesync-answered", status = code)
                        ));
                    }
                    Some(code) => return Err(refusal(code)),
                    None => out.push(String::new()),
                }
            }
        }
        Ok(out)
    }

    fn fetch(store_item: E) -> E {
        E::new(items::FETCH)
            .with(E::text(items::STORE, "Mailbox"))
            .with(store_item)
    }
    fn fetched(answer: &E) -> Result<Vec<&E>> {
        match answer.number_of(items::STATUS) {
            Some(1) | None => {}
            Some(code) => return Err(refusal(code)),
        }
        Ok(answer
            .child(items::RESPONSE)
            .into_iter()
            .flat_map(|r| r.children(items::FETCH))
            .collect())
    }

    /// Messages' sources, each by its folder and id: those the server
    /// still has, by the same.
    pub fn mimes(&self, wanted: &[ItemRef]) -> Result<Vec<(ItemRef, Vec<u8>)>> {
        let mut out = Vec::new();
        for chunk in wanted.chunks(20) {
            let options = E::new(items::OPTIONS)
                .with(E::text(airsync::MIME_SUPPORT, "2"))
                .with(E::new(base::BODY_PREFERENCE).with(E::text(base::TYPE, "4")));
            let request =
                E::new(items::ITEM_OPERATIONS).with_all(chunk.iter().map(|(folder, id)| {
                    E::new(items::FETCH)
                        .with(E::text(items::STORE, "Mailbox"))
                        .with(E::text(airsync::COLLECTION_ID, folder))
                        .with(E::text(airsync::SERVER_ID, id))
                        .with(options.clone())
                }));
            let answer = self
                .command("ItemOperations", &request)?
                .with_context(|| t!("sync-activesync-answered", status = 0))?;
            for f in Self::fetched(&answer)? {
                if f.number_of(items::STATUS) != Some(1) {
                    continue;
                }
                let id = f.text_of(airsync::SERVER_ID);
                let Some(wanted) = chunk.iter().find(|(_, i)| *i == id) else {
                    continue;
                };
                let Some(body) = f.at(&[items::PROPERTIES, base::BODY]) else {
                    continue;
                };
                // A source cut short isn't the message.
                if body.number_of(base::TRUNCATED) == Some(1) {
                    continue;
                }
                if let Some(data) = body.child(base::DATA) {
                    out.push((wanted.clone(), data.data.clone()));
                }
            }
        }
        Ok(out)
    }

    /// One message's source; `NotFound` where it is gone.
    pub fn mime(&self, folder: &str, id: &str) -> Result<Vec<u8>> {
        self.mimes(&[(folder.to_owned(), id.to_owned())])?
            .pop()
            .map(|(_, raw)| raw)
            .ok_or_else(|| anyhow::Error::new(crate::sync::rest::NotFound))
    }

    /// A message's HTML (or text) and its files, each downloaded by
    /// `attachment` with the id given here.
    pub fn parts(&self, folder: &str, id: &str) -> Result<Parts> {
        let request = E::new(items::ITEM_OPERATIONS).with(
            E::new(items::FETCH)
                .with(E::text(items::STORE, "Mailbox"))
                .with(E::text(airsync::COLLECTION_ID, folder))
                .with(E::text(airsync::SERVER_ID, id))
                .with(
                    E::new(items::OPTIONS)
                        .with(E::new(base::BODY_PREFERENCE).with(E::text(base::TYPE, "2"))),
                ),
        );
        let answer = self
            .command("ItemOperations", &request)?
            .with_context(|| t!("sync-activesync-answered", status = 0))?;
        let fetched = Self::fetched(&answer)?;
        let f = fetched
            .into_iter()
            .find(|f| f.number_of(items::STATUS) == Some(1))
            .ok_or_else(|| anyhow::Error::new(crate::sync::rest::NotFound))?;
        let mut parts = Parts {
            complete: true,
            ..Default::default()
        };
        let Some(properties) = f.child(items::PROPERTIES) else {
            return Ok(parts);
        };
        if let Some(body) = properties.child(base::BODY) {
            if body.number_of(base::TRUNCATED) == Some(1) {
                parts.complete = false;
            }
            let html = body.number_of(base::TYPE) == Some(2);
            parts.set_text(html, body.text_of(base::DATA));
        }
        for a in properties
            .child(base::ATTACHMENTS)
            .into_iter()
            .flat_map(|a| a.children(base::ATTACHMENT))
        {
            let name = a.text_of(base::DISPLAY_NAME);
            let size = a.number_of(base::ESTIMATED_DATA_SIZE).unwrap_or_default() as usize;
            let given = a.text_of(base::CONTENT_TYPE);
            let mime = match a.number_of(base::METHOD) {
                // An attached message.
                Some(5) => "message/rfc822".to_owned(),
                _ if !given.trim().is_empty() => given,
                _ => new_mime_guess::from_path(&name)
                    .first_or_octet_stream()
                    .to_string(),
            };
            parts.add_file(&a.text_of(base::FILE_REFERENCE), &name, &mime, size);
        }
        Ok(parts)
    }

    /// A file of a message, by the id `parts` gave it.
    pub fn attachment(&self, reference: &str) -> Result<Vec<u8>> {
        let request = E::new(items::ITEM_OPERATIONS)
            .with(Self::fetch(E::text(base::FILE_REFERENCE, reference)));
        let answer = self
            .command("ItemOperations", &request)?
            .with_context(|| t!("sync-activesync-answered", status = 0))?;
        let fetched = Self::fetched(&answer)?;
        let f = fetched
            .into_iter()
            .find(|f| f.number_of(items::STATUS) == Some(1))
            .ok_or_else(|| anyhow::Error::new(crate::sync::rest::NotFound))?;
        let data = f
            .at(&[items::PROPERTIES, items::DATA])
            .ok_or_else(|| anyhow::Error::new(crate::sync::rest::NotFound))?;
        if data.opaque {
            return Ok(data.data.clone());
        }
        super::unb64(&data.string())
    }

    /// Empties folder `collection` (its folders inside stay): whether the
    /// server did. Exchange may only do it for Deleted Items.
    pub fn empty(&self, collection: &str) -> Result<bool> {
        let request = E::new(items::ITEM_OPERATIONS).with(
            E::new(items::EMPTY_FOLDER_CONTENTS).with(E::text(airsync::COLLECTION_ID, collection)),
        );
        let Some(answer) = self.command("ItemOperations", &request)? else {
            return Ok(false);
        };
        if answer.number_of(items::STATUS).is_some_and(|s| s != 1) {
            return Ok(false);
        }
        Ok(answer
            .child(items::RESPONSE)
            .and_then(|r| r.child(items::EMPTY_FOLDER_CONTENTS))
            .is_some_and(|e| e.number_of(items::STATUS) == Some(1)))
    }

    /// Sends `raw` (its Bcc header names those to send it to without
    /// saying so), keeping a copy in Sent Items.
    pub fn send(&self, raw: &[u8]) -> Result<()> {
        let answer = if self.modern()? {
            let request = E::new(compose::SEND_MAIL)
                .with(E::text(
                    compose::CLIENT_ID,
                    uuid::Uuid::new_v4().simple().to_string(),
                ))
                .with(E::new(compose::SAVE_IN_SENT_ITEMS))
                .with(E::opaque(compose::MIME, raw.to_vec()));
            self.command("SendMail", &request)?
        } else {
            self.command_with("SendMail", raw.to_vec(), "message/rfc822", "&SaveInSent=T")?
        };
        match answer.and_then(|a| a.number_of(compose::STATUS)) {
            None | Some(1) => Ok(()),
            Some(code) => Err(refusal(code)),
        }
    }

    /// How many changes wait in `collection` (GetItemEstimate); "" where
    /// it was never listed.
    pub fn estimate(&self, collection: &str, filter: u8) -> Result<String> {
        let key = self.key_of(collection);
        if key == "0" {
            return Ok(String::new());
        }
        let mut c = E::new(estimate::COLLECTION);
        if self.modern()? {
            c = c
                .with(E::text(airsync::SYNC_KEY, &key))
                .with(E::text(estimate::COLLECTION_ID, collection))
                .with(
                    E::new(airsync::OPTIONS)
                        .with(E::text(airsync::FILTER_TYPE, filter.to_string())),
                );
        } else {
            c = c
                .with(E::text(estimate::CLASS, "Email"))
                .with(E::text(airsync::SYNC_KEY, &key))
                .with(E::text(estimate::COLLECTION_ID, collection))
                .with(E::text(airsync::FILTER_TYPE, filter.to_string()));
        }
        let request =
            E::new(estimate::GET_ITEM_ESTIMATE).with(E::new(estimate::COLLECTIONS).with(c));
        let answer = self
            .command("GetItemEstimate", &request)?
            .with_context(|| t!("sync-activesync-answered", status = 0))?;
        let response = answer.child(estimate::RESPONSE);
        let count = response
            .and_then(|r| r.child(estimate::COLLECTION))
            .and_then(|c| c.number_of(estimate::ESTIMATE))
            .unwrap_or_default();
        Ok(format!("{key}:{count}"))
    }

    /// Waits up to `HEARTBEAT` seconds for news of `collection` (Ping):
    /// whether something changed there. Over a connection of its own, so
    /// other requests needn't wait for it.
    pub fn ping(&self, collection: &str, stop: &AtomicBool) -> Result<bool> {
        let mut heartbeat = HEARTBEAT;
        let http = super::client_timing(self.tls.clone(), Duration::from_secs(heartbeat + 120))?;
        let kept = AtomicBool::new(false);
        for _ in 0..3 {
            if stop.load(Ordering::Acquire) {
                return Ok(false);
            }
            let request = E::new(ping::PING)
                .with(E::text(ping::HEARTBEAT_INTERVAL, heartbeat.to_string()))
                .with(
                    E::new(ping::FOLDERS).with(
                        E::new(ping::FOLDER)
                            .with(E::text(ping::ID, collection))
                            .with(E::text(ping::CLASS, "Email")),
                    ),
                );
            let version = self.version()?;
            let policy = self.state.lock().unwrap().policy_key.clone();
            let mut headers = vec![("MS-ASProtocolVersion", version.to_owned())];
            if !policy.is_empty() {
                headers.push(("X-MS-PolicyKey", policy));
            }
            let response = super::send_as(
                reqwest::Method::POST,
                &http,
                &self.query("Ping"),
                &self.auth,
                WBXML,
                &headers,
                wbxml::encode(&request),
                &self.binding,
                Reach::Server,
                Some(Duration::from_secs(heartbeat + 120)),
                Some(&kept),
            )?;
            let status = response.status().as_u16();
            let (_, bytes) = super::read(response)?;
            ensure!(
                (200..300).contains(&status),
                t!("sync-activesync-answered", status = status)
            );
            if bytes.is_empty() {
                return Ok(false);
            }
            let answer = wbxml::decode(&bytes)?;
            match answer.number_of(ping::STATUS) {
                Some(1) => return Ok(false),
                Some(2) => return Ok(true),
                // The server takes another heartbeat: the one it says.
                Some(5) => {
                    heartbeat = answer
                        .number_of(ping::HEARTBEAT_INTERVAL)
                        .filter(|h| (60..=3540).contains(h))
                        .with_context(|| t!("sync-activesync-answered", status = 5))?;
                }
                Some(7) => return Err(anyhow::Error::new(FoldersChanged)),
                Some(code) => return Err(refusal(code)),
                None => return Ok(false),
            }
        }
        Ok(false)
    }
}
