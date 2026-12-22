//! Memos (RFC 9979 §5): notes-to-self another mail app keeps as messages
//! (`$memo`), written as replies to the message they annotate, which
//! carries `$hasmemo`. They are never listed as mail (`Store`'s lists
//! leave them out, and the Memos mailbox isn't a folder here); the newest
//! memo on a message is its note when it has none of Picacho's own
//! (`message_note`). Editing that note replaces the memo (`set_memo`): a
//! new one is written and the old ones removed, and removing the note
//! removes them and `$hasmemo` with them.
//!
//! Over IMAP the memo is looked for in the mailbox marked `\Memos` (§8.3),
//! else beside the message, by its In-Reply-To or References; over JMAP
//! in the message's thread.
use super::*;
use crate::manage::keywords::{Keywords, attributes};

/// The most of a memo's source read: a note, not a mailing.
const MAX_MEMO_SOURCE: usize = 256 * 1024;
/// The most of a memo's text shown, in octets.
pub(super) const MAX_MEMO_TEXT: usize = 64 * 1024;

impl Backend {
    /// The text of the newest memo on `m`, where it carries `$hasmemo` and
    /// one is found. `None` on a server that can't be reached.
    pub(super) fn memo_of(&self, a: &Account, m: &Mail) -> Option<String> {
        if !m.keywords().contains(Keywords::HAS_MEMO) {
            return None;
        }
        let id = m.message_id.trim();
        if id.is_empty() {
            return None;
        }
        let found = if a.provider == Provider::Jmap {
            self.jmap_memo(a, m)
        } else if a.imap() {
            self.imap_memo(a, m, id)
        } else {
            Ok(None)
        };
        match found {
            Ok(text) => text.map(|t| memo_text(&t)).filter(|t| !t.is_empty()),
            Err(e) => {
                eprintln!("Picacho: a memo couldn't be read: {e:#}");
                None
            }
        }
    }

    /// Replaces the memo on `m` (which carries `$hasmemo`) with `text`, or
    /// removes it with `None`, `$hasmemo` following. Returns whether it was
    /// done: `false` where the memo can't be kept as one (a mailbox that
    /// takes no new keywords, an account of another kind), for the caller
    /// to keep a note of Picacho's own instead.
    pub(super) fn set_memo(&self, a: &Account, m: &Mail, text: Option<&str>) -> Result<bool> {
        let id = m.message_id.trim();
        if id.is_empty() {
            return Ok(false);
        }
        let written = if a.provider == Provider::Jmap {
            self.jmap_set_memo(a, m, id, text)?
        } else if a.imap() {
            self.imap_set_memo(a, m, id, text)?
        } else {
            false
        };
        if written && text.is_none() {
            self.change_many(
                a,
                std::slice::from_ref(m),
                Change::Keywords {
                    add: Keywords::NONE,
                    remove: Keywords::HAS_MEMO,
                },
            )?;
        }
        Ok(written)
    }

    fn imap_set_memo(&self, a: &Account, m: &Mail, id: &str, text: Option<&str>) -> Result<bool> {
        let raw = text.map(|t| memo_message(a, m, t));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let target = marked_folder(c.names(false)?, attributes::MEMOS)
                .unwrap_or_else(|| m.remote_folder.to_string());
            let selected = c.select(&target)?;
            // A memo without `$memo` would be listed as mail.
            if raw.is_some() && (!selected.keeps("$memo") || selected.read_only) {
                return Ok(false);
            }
            let quoted = quote(id)?;
            let old: Vec<u32> = match c.uid_search(&format!(
                "KEYWORD $memo OR HEADER In-Reply-To {quoted} HEADER References {quoted}"
            )) {
                Ok(found) => found.into_iter().collect(),
                Err(ImapError::No(_) | ImapError::Bad(_)) => Vec::new(),
                Err(e) => return Err(e.into()),
            };
            if let Some(raw) = &raw {
                let wire = c.wire(&target);
                c.append_heard(
                    &wire,
                    raw,
                    &[
                        imap_types::flag::Flag::Seen,
                        imap_types::flag::Flag::Keyword(imap_types::core::Atom::unvalidated(
                            "$memo",
                        )),
                    ],
                )?;
            }
            if !old.is_empty() {
                c.select(&target)?;
                // Left where they can't be removed: the newest still shows.
                let _ = c.erase(&old);
            }
            Ok(true)
        })
    }

    fn jmap_set_memo(&self, a: &Account, m: &Mail, id: &str, text: Option<&str>) -> Result<bool> {
        let thread = m
            .thread_id()
            .strip_prefix("jmap:")
            .unwrap_or_default()
            .to_owned();
        let subject = memo_subject(&m.subject);
        let references: Vec<String> = m
            .references()
            .split_whitespace()
            .chain(std::iter::once(id))
            .map(|r| r.trim_matches(|c| c == '<' || c == '>').to_owned())
            .collect();
        let bare = id.trim_matches(|c| c == '<' || c == '>').to_owned();
        let text = text.map(str::to_owned);
        let email = a.email.clone();
        self.with_jmap(a, |s| {
            let account = s.account();
            let found = s.call_one(
                "Mailbox/query",
                serde_json::json!({ "accountId": account, "filter": { "role": "memos" } }),
            )?;
            let memos = found["ids"]
                .get(0)
                .and_then(|v| v.as_str())
                .map(str::to_owned);
            let filter = if thread.is_empty() {
                serde_json::json!({ "operator": "AND", "conditions": [
                    { "hasKeyword": "$memo" },
                    { "header": ["In-Reply-To", id] },
                ]})
            } else {
                serde_json::json!({ "inThread": thread, "hasKeyword": "$memo" })
            };
            let old = s.call_one(
                "Email/query",
                serde_json::json!({ "accountId": account, "filter": filter, "limit": 16 }),
            )?;
            let old: Vec<String> = old["ids"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
            let mut set = serde_json::json!({ "accountId": account, "destroy": old });
            if let Some(text) = &text {
                let mailbox = match memos {
                    Some(mailbox) => mailbox,
                    None => return Ok(false),
                };
                set["create"] = serde_json::json!({ "memo": {
                    "mailboxIds": { mailbox: true },
                    "keywords": { "$memo": true, "$seen": true },
                    "from": [{ "email": email }],
                    "to": [{ "email": email }],
                    "subject": subject,
                    "inReplyTo": [bare],
                    "references": references,
                    "bodyValues": { "1": { "value": text } },
                    "textBody": [{ "partId": "1", "type": "text/plain" }],
                }});
            }
            let done = s.call_one("Email/set", set)?;
            if text.is_some() && done["created"]["memo"].is_null() {
                anyhow::bail!(t!("manage-memos-the-server-didnt-keep-the-note"));
            }
            Ok(true)
        })
    }

    fn imap_memo(&self, a: &Account, m: &Mail, id: &str) -> Result<Option<String>> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let memos = marked_folder(c.names(false)?, attributes::MEMOS);
            match &memos {
                Some(name) => {
                    c.select(name)?;
                }
                None => {
                    c.selected(&m.remote_folder)?;
                }
            }
            let id = quote(id)?;
            let query = format!("KEYWORD $memo OR HEADER In-Reply-To {id} HEADER References {id}");
            let found = match c.uid_search(&query) {
                Ok(found) => found,
                // A server that can't search headers has none to show.
                Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(None),
                Err(e) => return Err(e.into()),
            };
            let Some(uid) = found.into_iter().max() else {
                return Ok(None);
            };
            let size = c
                .fetch_rows(&uid.to_string(), "(UID RFC822.SIZE)")?
                .into_iter()
                .find(|r| r.uid == uid)
                .and_then(|r| r.size);
            if size.is_none_or(|s| s as usize > MAX_MEMO_SOURCE) {
                return Ok(None);
            }
            let fetched = c.session.uid_fetch(uid.to_string(), "(UID BODY.PEEK[])")?;
            let Some(raw) = fetched
                .iter()
                .filter(|f| f.uid == Some(uid))
                .find_map(|f| f.body())
            else {
                return Ok(None);
            };
            let folder = memos.as_deref().unwrap_or(&m.remote_folder);
            let memo = parse_message(raw, a, "memo", Folder::Other, folder, uid)?;
            Ok(memo.body.into_option())
        })
    }

    fn jmap_memo(&self, a: &Account, m: &Mail) -> Result<Option<String>> {
        let thread = m
            .thread_id()
            .strip_prefix("jmap:")
            .unwrap_or_default()
            .to_owned();
        let id = m.message_id.trim().to_owned();
        self.with_jmap(a, |s| {
            let account = s.account();
            let filter = if thread.is_empty() {
                serde_json::json!({ "operator": "AND", "conditions": [
                    { "hasKeyword": "$memo" },
                    { "header": ["In-Reply-To", id] },
                ]})
            } else {
                serde_json::json!({ "inThread": thread, "hasKeyword": "$memo" })
            };
            let found = s.call_one(
                "Email/query",
                serde_json::json!({
                    "accountId": account,
                    "filter": filter,
                    "sort": [{ "property": "receivedAt", "isAscending": false }],
                    "limit": 1,
                }),
            )?;
            let Some(memo) = found["ids"].get(0).and_then(|v| v.as_str()) else {
                return Ok(None);
            };
            let got = s.call_one(
                "Email/get",
                serde_json::json!({
                    "accountId": account,
                    "ids": [memo],
                    "properties": ["textBody", "bodyValues"],
                    "fetchTextBodyValues": true,
                    "maxBodyValueBytes": MAX_MEMO_TEXT,
                }),
            )?;
            let email = &got["list"][0];
            let text: Vec<&str> = email["textBody"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|part| part["partId"].as_str())
                .filter_map(|part| email["bodyValues"][part]["value"].as_str())
                .collect();
            Ok((!text.is_empty()).then(|| text.join("\n")))
        })
    }
}

/// A memo's subject (§5.2: as a reply's).
fn memo_subject(subject: &str) -> String {
    let subject = subject.trim();
    if subject
        .get(..3)
        .is_some_and(|p| p.eq_ignore_ascii_case("re:"))
    {
        subject.to_owned()
    } else {
        format!("Re: {subject}")
    }
}

/// A memo on `m`: a note-to-self from and to `a`'s address, written as a
/// reply to `m` so it joins its conversation (§5.2).
fn memo_message(a: &Account, m: &Mail, text: &str) -> Vec<u8> {
    use base64::Engine as _;
    let id = m.message_id.trim();
    let references = format!("{} {id}", m.references().trim());
    let encoded = base64::engine::general_purpose::STANDARD.encode(text.replace('\n', "\r\n"));
    let body: Vec<&str> = encoded
        .as_bytes()
        .chunks(76)
        .map(|c| std::str::from_utf8(c).unwrap_or_default())
        .collect();
    let email = a.email.trim();
    let domain = email.rsplit_once('@').map_or("picacho.invalid", |(_, d)| d);
    format!(
        "From: <{email}>\r\nTo: <{email}>\r\nSubject: {}\r\nDate: {}\r\nMessage-ID: <memo-{}@{domain}>\r\nIn-Reply-To: {id}\r\nReferences: {}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
        crate::sync::mime::encoded_words(&memo_subject(&m.subject)),
        chrono::Utc::now().to_rfc2822(),
        uuid::Uuid::new_v4(),
        references.trim(),
        body.join("\r\n"),
    )
    .into_bytes()
}

/// A memo's text as a note shows it: trimmed and bounded.
fn memo_text(text: &str) -> String {
    let text = text.trim();
    let mut end = text.len().min(MAX_MEMO_TEXT);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A memo is a reply to the message, from and to the account, in its
    /// conversation, its text kept whole.
    #[test]
    fn memos_are_written_as_replies() {
        let mut a = Account::new(Provider::Imap);
        a.email = "ana@example.org".into();
        let mut m = Mail {
            subject: "Plans".into(),
            message_id: "<p@example.org>".into(),
            ..Default::default()
        };
        m.set_references("<r@example.org>");
        let raw = memo_message(&a, &m, "Call Bo\nTuesday");
        let memo = parse_message(&raw, &a, "memo", Folder::Other, "Memos", 1).unwrap();
        assert_eq!(memo.subject, "Re: Plans");
        assert_eq!(memo.references(), "<r@example.org> <p@example.org>");
        assert_eq!(
            memo.body.as_deref().map(str::trim),
            Some("Call Bo\r\nTuesday")
        );
        assert_eq!(memo_subject("RE: Plans"), "RE: Plans");
    }

    #[test]
    fn memo_text_is_trimmed_and_bounded() {
        assert_eq!(memo_text("  Call Bo back \r\n"), "Call Bo back");
        let long = "é".repeat(MAX_MEMO_TEXT);
        let cut = memo_text(&long);
        assert!(cut.len() <= MAX_MEMO_TEXT && cut.chars().all(|c| c == 'é'));
    }
}
