//! Invitations to other people's calendars, task lists and address books,
//! and the answers to one's own, in a capability of Picacho Server's
//! (its docs/JMAP-INVITATIONS.md): `ShareInvitation` and
//! `ShareInvitationAnswer`. JMAP Sharing (RFC 9670) has neither; its
//! ShareNotification tells of rights already changed.
//!
//! Names and comments are other people's text: kept as one plain line each,
//! and bounded.
use super::*;
use crate::sync::dav::{Access, sharing::clean_within};
use serde::Serialize;

pub const SHARE_INVITATIONS: &str = "https://pinal.tech/jmap/share-invitations";
/// Its data types, as pushes name them.
const TYPES: [&str; 2] = [ShareInvitation::NAME, ShareAnswer::NAME];
/// The most invitations, and the most answers, kept at once: the newest.
pub const MAX_LISTED: usize = 100;
/// The most changes read before everything is read again instead.
const MAX_CHANGES: usize = 500;
/// The longest comment sent where the server doesn't say
/// (`maxCommentLength`), in characters.
const COMMENT_LENGTH: usize = 1000;
/// The longest comment kept, and the longest name or address, in bytes.
const MAX_COMMENT: usize = 4096;
const MAX_NAME: usize = 256;

/// What an invitation is to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shared {
    Calendar,
    TaskList,
    AddressBook,
    /// A calendar JMAP has no type for (one of notes alone).
    Untyped,
}

/// An invitation not answered yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareInvitation {
    pub id: String,
    /// When it was last made (Unix seconds).
    pub created: i64,
    pub shared: Shared,
    pub name: String,
    /// The owner's name, else their address.
    pub from: String,
    pub address: String,
    /// What accepting gives, where the server can say.
    pub access: Option<Access>,
    pub comment: String,
}

/// What someone answered to an invitation of this sign-in's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareAnswer {
    pub id: String,
    pub created: i64,
    pub shared: Shared,
    pub name: String,
    pub from: String,
    pub address: String,
    pub accepted: bool,
    pub comment: String,
}

/// One of the capability's data types.
pub trait Item: Sized + Clone {
    const NAME: &'static str;
    fn read(v: &Value) -> Option<Self>;
    fn id(&self) -> &str;
    fn created(&self) -> i64;
}

/// The items last read, newest first, and the state they were read in:
/// empty where there were more than are kept, so all are read again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed<T> {
    pub state: String,
    pub list: Vec<T>,
}
impl<T> Default for Listed<T> {
    fn default() -> Self {
        Self {
            state: String::new(),
            list: Vec::new(),
        }
    }
}

/// The id, date, kind and name both types have. `None` for one that can't
/// be shown or answered: no usable id, or of a type unknown here.
fn basics(v: &Value) -> Option<(String, i64, Shared, String)> {
    let id = v["id"]
        .as_str()
        .filter(|id| !id.is_empty() && id.len() <= 255 && !id.contains(char::is_control))?;
    let shared = match (&v["objectType"], v["objectType"].as_str()) {
        (Value::Null, _) => Shared::Untyped,
        (_, Some("Calendar")) => Shared::Calendar,
        (_, Some("TaskList")) => Shared::TaskList,
        (_, Some("AddressBook")) => Shared::AddressBook,
        _ => return None,
    };
    let created = v["created"].as_str().and_then(timestamp).unwrap_or(0);
    Some((id.to_owned(), created, shared, text(&v["name"], MAX_NAME)))
}
/// Someone's text as one plain line.
fn text(v: &Value, most: usize) -> String {
    let line: Vec<&str> = v
        .as_str()
        .unwrap_or_default()
        .split_whitespace()
        .take(most)
        .collect();
    clean_within(&line.join(" "), most)
}
/// An Entity's (RFC 9670 §3) name, else address, and its address.
fn person(v: &Value) -> (String, String) {
    let address = text(&v["email"], MAX_NAME);
    let name = Some(text(&v["name"], MAX_NAME)).filter(|n| !n.is_empty());
    (name.unwrap_or_else(|| address.clone()), address)
}

impl Item for ShareInvitation {
    const NAME: &'static str = "ShareInvitation";
    fn read(v: &Value) -> Option<Self> {
        let (id, created, shared, name) = basics(v)?;
        let (from, address) = person(&v["owner"]);
        let access = v["objectType"]
            .as_str()
            .and_then(|kind| crate::sync::jscal::access_of(kind, &v["rights"]));
        Some(Self {
            id,
            created,
            shared,
            name,
            from,
            address,
            access,
            comment: text(&v["comment"], MAX_COMMENT),
        })
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn created(&self) -> i64 {
        self.created
    }
}
impl Item for ShareAnswer {
    const NAME: &'static str = "ShareInvitationAnswer";
    fn read(v: &Value) -> Option<Self> {
        let (id, created, shared, name) = basics(v)?;
        let (from, address) = person(&v["answeredBy"]);
        Some(Self {
            id,
            created,
            shared,
            name,
            from,
            address,
            accepted: v["accepted"].as_bool()?,
            comment: text(&v["comment"], MAX_COMMENT),
        })
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn created(&self) -> i64 {
        self.created
    }
}

/// The items of a /get's `list` that can be read.
fn items<T: Item>(v: &Value, most: usize) -> Vec<T> {
    let list = v["list"].as_array().into_iter().flatten();
    list.filter_map(T::read).take(most).collect()
}
fn ids(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| i.as_str().map(str::to_owned))
        .collect()
}

/// The account a session resource's invitations come to, and the longest
/// comment it takes; `None` where it hasn't the capability.
pub(super) fn offered(v: &Value) -> Option<(String, usize)> {
    v["capabilities"].get(SHARE_INVITATIONS)?;
    let account = v["primaryAccounts"][SHARE_INVITATIONS].as_str()?;
    let own = v["accounts"][account]["accountCapabilities"].get(SHARE_INVITATIONS)?;
    let most = usize_of(&own["maxCommentLength"], COMMENT_LENGTH).min(MAX_COMMENT);
    Some((account.to_owned(), most))
}

impl Session {
    /// The longest comment an answer may have, in characters; `None` where
    /// the server has no invitations for this sign-in.
    pub fn share_comment_length(&self) -> Option<usize> {
        self.share_invitations.as_ref().map(|(_, most)| *most)
    }
    fn invitations_account(&self) -> Result<&str> {
        self.share_invitations
            .as_ref()
            .map(|(account, _)| account.as_str())
            .with_context(|| t!("share-invitations-gone"))
    }
    /// The types to ask pushes of invitations for: none where the server
    /// hasn't them, as it may refuse a type it doesn't know.
    pub fn share_invitation_types(&self) -> &'static [&'static str] {
        if self.share_invitations.is_some() {
            &TYPES
        } else {
            &[]
        }
    }
    /// The types `push` asks this server for.
    pub(super) fn push_types(&self, push: &Push) -> Vec<String> {
        let mut names = push.names();
        if push.pim && !names.iter().any(|t| t == "*") {
            names.extend(
                self.share_invitation_types()
                    .iter()
                    .map(|t| (*t).to_owned()),
            );
        }
        names
    }
    pub(super) fn hears_invitations(&self, account: &str, types: &[&str]) -> bool {
        self.invitations_account().is_ok_and(|own| own == account)
            && types.iter().any(|t| TYPES.contains(t))
    }

    /// The invitations, or answers, there are now: `known` with what
    /// changed since (/changes), or read whole where that can't be told.
    pub fn follow_shares<T: Item>(&self, known: &Listed<T>) -> Result<Listed<T>> {
        if !known.state.is_empty()
            && let Some(now) = self.shares_since(known)?
        {
            return Ok(now);
        }
        self.all_shares()
    }
    fn shares_since<T: Item>(&self, known: &Listed<T>) -> Result<Option<Listed<T>>> {
        let account = self.invitations_account()?;
        let v = match self.one(
            &format!("{}/changes", T::NAME),
            json!({ "accountId": account, "sinceState": known.state, "maxChanges": MAX_CHANGES }),
        ) {
            Ok(v) => v,
            Err(e) if must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        let state = v["newState"].as_str().unwrap_or_default();
        let changed = [ids(&v["created"]), ids(&v["updated"])].concat();
        if v["hasMoreChanges"].as_bool() == Some(true)
            || state.is_empty()
            || changed.len() > MAX_LISTED
        {
            return Ok(None);
        }
        let mut list = known.list.clone();
        let gone = ids(&v["destroyed"]);
        list.retain(|i| !gone.iter().chain(&changed).any(|id| id == i.id()));
        for some in changed.chunks(self.max_get()) {
            let v = self.one(
                &format!("{}/get", T::NAME),
                json!({ "accountId": account, "ids": some }),
            )?;
            list.extend(items::<T>(&v, some.len()));
        }
        list.sort_by_key(|i| std::cmp::Reverse(i.created()));
        let whole = list.len() <= MAX_LISTED;
        list.truncate(MAX_LISTED);
        Ok(Some(Listed {
            state: if whole {
                state.to_owned()
            } else {
                String::new()
            },
            list,
        }))
    }
    fn all_shares<T: Item>(&self) -> Result<Listed<T>> {
        let account = self.invitations_account()?;
        let (get, query) = (format!("{}/get", T::NAME), format!("{}/query", T::NAME));
        let most = MAX_LISTED.min(self.max_get());
        // The state first: what changes while the rest is read is then told
        // again by the next /changes rather than missed.
        let mut answers = self
            .call(&[
                (&get, json!({ "accountId": account, "ids": [] })),
                (
                    &query,
                    json!({
                        "accountId": account,
                        "sort": [{ "property": "created", "isAscending": false }],
                        "limit": most,
                    }),
                ),
                (
                    &get,
                    json!({
                        "accountId": account,
                        "#ids": { "resultOf": "c1", "name": query, "path": "/ids" },
                    }),
                ),
            ])?
            .into_iter();
        let mut next = || {
            answers
                .next()
                .with_context(|| t!("sync-jmap-the-jmap-server-didnt-answer", name = T::NAME))?
                .into_value()
        };
        let (state, queried, found) = (next()?, next()?, next()?);
        let whole = ids(&queried["ids"]).len() < most;
        Ok(Listed {
            state: state["state"]
                .as_str()
                .filter(|_| whole)
                .unwrap_or_default()
                .to_owned(),
            list: items(&found, most),
        })
    }

    /// Accepts or declines invitation `id`, with a comment for its owner
    /// (none if empty). `false`: it was answered elsewhere or taken back.
    pub fn answer_share_invitation(&self, id: &str, accept: bool, comment: &str) -> Result<bool> {
        let account = self.invitations_account()?;
        let mut response = json!({ "accept": accept });
        if !comment.is_empty() {
            response["comment"] = json!(comment);
        }
        let v = self.one(
            "ShareInvitation/respond",
            json!({ "accountId": account, "responses": { id: response } }),
        )?;
        if let Some(e) = v["notResponded"].get(id) {
            ensure!(
                e["type"] == "notFound",
                t!(
                    "share-invitations-refused",
                    error = crate::sync::jscal::refusal(e)
                )
            );
            return Ok(false);
        }
        let given = v["responded"].get(id).with_context(|| {
            t!(
                "sync-jmap-the-jmap-server-didnt-answer",
                name = "ShareInvitation/respond"
            )
        })?;
        if accept {
            // Its account may be new to the session.
            self.stale.store(true, std::sync::atomic::Ordering::Relaxed);
            let _ = self.forget_share_notice(given);
        }
        Ok(true)
    }
    /// Removes the ShareNotification a yes just made for `object`: it would
    /// tell of the same share again.
    fn forget_share_notice(&self, object: &Value) -> Result<()> {
        let (Some(account), Some(id)) = (
            self.principals_account(),
            object["objectId"].as_str().filter(|id| !id.is_empty()),
        ) else {
            return Ok(());
        };
        let v = self.one(
            "ShareNotification/get",
            json!({ "accountId": account, "ids": null }),
        )?;
        let told: Vec<&str> = v["list"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|n| {
                n["objectId"] == id
                    && n["objectAccountId"] == object["objectAccountId"]
                    && !n["newRights"].is_null()
            })
            .filter_map(|n| n["id"].as_str())
            .take(self.max_set())
            .collect();
        if !told.is_empty() {
            self.one(
                "ShareNotification/set",
                json!({ "accountId": account, "destroy": told }),
            )?;
        }
        Ok(())
    }
    /// Removes an answer once read. One already gone is no error.
    pub fn dismiss_share_answer(&self, id: &str) -> Result<()> {
        let account = self.invitations_account()?;
        let v = self.one(
            "ShareInvitationAnswer/set",
            json!({ "accountId": account, "destroy": [id] }),
        )?;
        match v["notDestroyed"].get(id) {
            Some(e) if e["type"] != "notFound" => {
                bail!(t!(
                    "share-invitations-refused",
                    error = crate::sync::jscal::refusal(e)
                ))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "invitations_tests.rs"]
mod tests;
