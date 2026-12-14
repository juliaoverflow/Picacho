//! Sharing a mailbox with people in the server's directory: its
//! `shareWith` (RFC 9670 §3), each principal's MailboxRights (RFC 8621 §2).
//! RFC 8621 §2 says which of IMAP's ACL letters (RFC 4314) each right
//! stands for, so the rights read and written here are those letters, and
//! the window shares JMAP mailboxes with the dialog IMAP's use.
//!
//! A change is one principal's entry (a patch of `shareWith/<id>`, or the
//! whole map where it was null), written only while the mailboxes are as
//! just read (`ifInState`), so a change made meanwhile elsewhere isn't
//! overwritten: it is read again and the change made over it.
use super::*;

/// The most people one mailbox is shown shared with.
pub const MAX_MAILBOX_SHARES: usize = 1_000;
/// The most times a change is read and made again, where the mailboxes
/// changed between reading and writing.
const MAX_SHARE_TRIES: usize = 3;

/// Each MailboxRights right and the RFC 4314 letters it stands for (RFC
/// 8621 §2). A right is given where all its letters are; `p` (posting)
/// has no right of its own and goes with adding mail. The sharing right
/// is the server's (`mayShare`, or `mayAdmin`: `share_right`).
const RIGHTS: [(&str, &str); 8] = [
    ("mayReadItems", "lr"),
    ("maySetSeen", "s"),
    ("maySetKeywords", "w"),
    ("mayAddItems", "ip"),
    ("mayRemoveItems", "te"),
    ("mayCreateChild", "k"),
    ("mayRename", "x"),
    ("mayDelete", "x"),
];
/// RFC 4314's standard rights in its order (§2.1).
const LETTERS: [char; 11] = ['l', 'r', 's', 'w', 'i', 'p', 'k', 'x', 't', 'e', 'a'];
/// The rights given or taken together, as the dialog offers them.
pub const GROUPS: [&str; 8] = ["lr", "s", "w", "ip", "te", "k", "x", "a"];

/// A mailbox's sharing as the sign-in sees it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MailboxShares {
    /// The sign-in's own rights there, as letters, where the server says.
    pub mine: Option<String>,
    /// Whether the sign-in may share it (`mayShare`; assumed where the
    /// server doesn't say).
    pub may_share: bool,
    /// Who it's shared with: principal id and rights as letters, at most
    /// `MAX_MAILBOX_SHARES`.
    pub with: Vec<(String, String)>,
    pub truncated: bool,
}

/// A mailbox's `myRights`, its `shareWith` (`None`: null), and the
/// Mailbox state they were read in.
type Read = (Value, Option<Map<String, Value>>, String);

/// The name of the right to share on in `mine` (a MailboxRights object):
/// `mayAdmin` where the server says so, else `mayShare` (RFC 9670 §3).
fn share_right(mine: &Value) -> &'static str {
    if mine.get("mayAdmin").is_some() && mine.get("mayShare").is_none() {
        "mayAdmin"
    } else {
        "mayShare"
    }
}

/// MailboxRights as RFC 4314 letters, in the order RFC 4314 lists them.
pub fn letters_of(rights: &Value) -> String {
    let has = |k: &str| rights[k].as_bool() == Some(true);
    let mut out = String::new();
    for (right, letters) in RIGHTS {
        if has(right) {
            for c in letters.chars() {
                if !out.contains(c) {
                    out.push(c);
                }
            }
        }
    }
    if has("mayShare") || has("mayAdmin") {
        out.push('a');
    }
    LETTERS.iter().filter(|c| out.contains(**c)).collect()
}

/// RFC 4314 letters as MailboxRights over `kept` (the rights they have
/// now, whose rights without letters, `maySubmit`, stay as they are),
/// sharing on named `share` (`share_right`).
pub fn rights_of(letters: &str, share: &str, kept: Option<&Value>) -> Value {
    let mut rights: Map<String, Value> = kept
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(_, v)| v.is_boolean())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let given = |needed: &str| {
        // Posting comes with adding: `i` alone gives it.
        needed
            .chars()
            .filter(|c| *c != 'p')
            .all(|c| letters.contains(c))
    };
    for (right, needed) in RIGHTS {
        rights.insert(right.to_owned(), Value::Bool(given(needed)));
    }
    rights.insert(share.to_owned(), Value::Bool(letters.contains('a')));
    rights.entry("maySubmit").or_insert(Value::Bool(false));
    Value::Object(rights)
}

/// An id a server gave, fit to be sent back and put in a patch path.
fn fit_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 255 && !id.chars().any(char::is_control)
}

/// `key` as one part of a patch's JSON Pointer (RFC 6901 §3).
fn pointer_part(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

impl Session {
    /// Mailbox `id`'s `myRights` and `shareWith` as they are now, and the
    /// Mailbox state they were read in.
    fn read_mailbox_sharing(&self, id: &str) -> Result<Read> {
        let v = self.one(
            "Mailbox/get",
            json!({ "accountId": self.account_id, "ids": [id], "properties": ["id", "myRights", "shareWith"] }),
        )?;
        let found = v["list"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|m| m["id"] == id)
            .with_context(|| t!("sync-jmap-this-folder-is-no-longer-on"))?;
        Ok((
            found["myRights"].clone(),
            found["shareWith"].as_object().cloned(),
            v["state"].as_str().unwrap_or_default().to_owned(),
        ))
    }
    /// Who mailbox `id` is shared with, and what the sign-in may do there.
    /// The sign-in itself, and the owner of another's account it's in
    /// (RFC 9670 §1.5.2), aren't listed.
    pub fn mailbox_shares(&self, id: &str) -> Result<MailboxShares> {
        ensure!(fit_id(id), t!("sync-jscal-not-an-id-the-server-gave"));
        let (mine, with, _) = self.read_mailbox_sharing(id)?;
        let me = self.current_principal();
        let owner = self.owner_of(&self.account_id).map(|(_, p)| p);
        let mut out = MailboxShares {
            mine: mine.is_object().then(|| letters_of(&mine)),
            may_share: !mine.is_object()
                || mine["mayShare"].as_bool() == Some(true)
                || mine["mayAdmin"].as_bool() == Some(true),
            ..Default::default()
        };
        for (principal, rights) in with.iter().flatten() {
            if Some(principal.as_str()) == me || Some(principal.as_str()) == owner {
                continue;
            }
            if !fit_id(principal) {
                continue;
            }
            let letters = letters_of(rights);
            if letters.is_empty() {
                continue;
            }
            if out.with.len() == MAX_MAILBOX_SHARES {
                out.truncated = true;
                break;
            }
            out.with.push((principal.clone(), letters));
        }
        Ok(out)
    }
    /// Gives `principal` the rights `letters` (RFC 4314's) in mailbox `id`,
    /// or (`None`) stops sharing it with them. Only their entry changes,
    /// over the rights they had; written while the mailboxes are as just
    /// read (`ifInState`), read again where they changed meanwhile.
    pub fn share_mailbox(&self, id: &str, principal: &str, letters: Option<&str>) -> Result<()> {
        ensure!(
            fit_id(id) && fit_id(principal),
            t!("sync-jscal-not-an-id-the-server-gave")
        );
        ensure!(
            self.principals_account().is_some(),
            t!("sync-jmap-this-jmap-server-doesnt-share-folders")
        );
        ensure!(
            self.current_principal() != Some(principal),
            t!("sync-jscal-its-yours-already")
        );
        for _ in 0..MAX_SHARE_TRIES {
            let (mine, with, state) = self.read_mailbox_sharing(id)?;
            let share = share_right(&mine);
            let mut patch = Map::new();
            match (with, letters) {
                (None, None) => return Ok(()),
                (Some(with), None) if !with.contains_key(principal) => return Ok(()),
                // Shared with no one: a patch inside shareWith would be
                // refused (RFC 8620 §5.3), so the whole of it.
                (None, Some(l)) => {
                    let mut with = Map::new();
                    with.insert(principal.to_owned(), rights_of(l, share, None));
                    patch.insert("shareWith".into(), Value::Object(with));
                }
                (Some(_), None) => {
                    patch.insert(
                        format!("shareWith/{}", pointer_part(principal)),
                        Value::Null,
                    );
                }
                (Some(with), Some(l)) => {
                    patch.insert(
                        format!("shareWith/{}", pointer_part(principal)),
                        rights_of(l, share, with.get(principal)),
                    );
                }
            }
            let mut args = json!({ "accountId": self.account_id, "update": { id: patch } });
            if !state.is_empty() {
                args["ifInState"] = json!(state);
            }
            let v = match self.one("Mailbox/set", args) {
                Ok(v) => v,
                Err(e) if states::state_mismatch(&e) => continue,
                Err(e) => return Err(e),
            };
            if let Some(e) = v["notUpdated"].get(id) {
                bail!(t!(
                    "sync-jmap-the-server-didnt-share-the-folder",
                    error = set_error(e)
                ));
            }
            return Ok(());
        }
        bail!(states::StateConflict)
    }
}

#[cfg(test)]
#[path = "mail_sharing_tests.rs"]
mod tests;
