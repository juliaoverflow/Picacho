//! The phone's search on Android: AppSearch (Android 12 and later), through
//! the app's Java side (android/app/src/main/java/.../AppSearch.java).
//!
//! Each message is a document in Picacho's own AppSearch database, in a
//! namespace named by its account, with an id made from its
//! `picacho://widget/message` link (`name`), so it is the same document
//! however often it is given again, and another one once it moves to
//! another account. The schema type is one the system's search surfaces
//! may show; choosing a result starts Picacho with an intent carrying the
//! link and this install's search key, which `AppSearch.resultOf` checks
//! before handing it on (`Native.launch`).
//!
//! AppSearch keeps a limited number of documents per app. Where it has no
//! more room, older messages make way for newer ones (`AppSearch.evict`):
//! those taken out are forgotten here too (`take_evicted`), and the ones
//! that still don't fit are counted for Settings (`warning`). Should the
//! system empty Picacho's database (or its types change), `prepare` says so
//! (`take_lost`), and everything that was listed is given again.
//!
//! Requests and answers are JSON, at most `MAX_REQUEST` bytes of documents
//! per call into Java.
// Built on the host for its tests, where `platform` is another.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]
use super::Change;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// The most of a message's text given to AppSearch, in characters: enough
/// for its words to be found, without filling the phone's index.
const TEXT: usize = 16 * 1024;
/// Words of a message's text shown as its preview.
const PREVIEW_WORDS: usize = 60;
/// The most people of each kind given (senders, recipients).
const PEOPLE: usize = 50;
/// The most bytes of documents in one call into Java.
const MAX_REQUEST: usize = 1024 * 1024;
/// The longest answer read from Java: answers name documents, never text.
const MAX_ANSWER: usize = 1024 * 1024;

#[derive(Serialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Request<'a> {
    /// Makes sure Picacho's types are there.
    Prepare,
    /// Removes `remove`, then puts `put`.
    Apply {
        remove: Vec<DocRef>,
        put: Vec<Document<'a>>,
    },
    /// Takes everything out.
    Clear,
    /// How many documents Picacho has there.
    Count,
}

/// A document: its namespace (the account) and id (`name`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
struct DocRef {
    namespace: String,
    id: String,
}

/// A message as AppSearch is given it.
#[derive(Serialize)]
struct Document<'a> {
    namespace: &'a str,
    id: String,
    /// Its `picacho:` link, which choosing it opens.
    link: &'a str,
    /// Its subject.
    name: &'a str,
    /// The start of its text.
    description: String,
    text: &'a str,
    /// Its sender's names and addresses.
    from: Vec<String>,
    /// Its recipients' names and addresses.
    to: Vec<String>,
    /// When it was sent, in milliseconds since 1970.
    date: i64,
}

impl Document<'_> {
    /// How many bytes it takes as JSON (escapes included), and a comma.
    fn size(&self) -> usize {
        /// Counts what is written, keeping none of it.
        struct Count(usize);
        impl std::io::Write for Count {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0 += bytes.len();
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut count = Count(1);
        match serde_json::to_writer(&mut count, self) {
            Ok(()) => count.0,
            // Can't happen (strings and numbers); never under-counted.
            Err(_) => MAX_REQUEST,
        }
    }
}

#[derive(Deserialize, Default, Debug)]
#[serde(default)]
struct Answer {
    /// Why the request failed.
    error: Option<String>,
    /// Picacho's types had to be set: nothing given before is there.
    lost: bool,
    /// Documents that couldn't be put.
    refused: Vec<DocRef>,
    /// Older documents taken out to make room.
    evicted: Vec<DocRef>,
    /// How many documents there are (`Count`).
    count: u64,
}

/// What putting a batch came to.
#[derive(Debug, Default, PartialEq, Eq)]
struct Applied {
    /// The name each change's message now has there, in their order.
    names: Vec<Option<String>>,
    /// Documents taken out to make room that weren't in the batch:
    /// `(account, name)`.
    evicted: Vec<(String, String)>,
    /// Messages that didn't fit.
    refused: usize,
    /// Picacho's database had been emptied.
    lost: bool,
}

/// Asks the Java side, through `call`.
fn ask(call: &dyn Fn(&str) -> Option<String>, request: &Request<'_>) -> Result<Answer> {
    let json = serde_json::to_string(request)?;
    let answer = call(&json)
        .ok_or_else(|| anyhow::anyhow!(t!("manage-system-search-android-didnt-answer")))?;
    if answer.len() > MAX_ANSWER {
        anyhow::bail!(t!("manage-system-search-android-didnt-answer"));
    }
    let answer: Answer = serde_json::from_str(&answer)
        .map_err(|_| anyhow::anyhow!(t!("manage-system-search-android-didnt-answer")))?;
    if let Some(e) = answer.error {
        let e: String = e.chars().take(500).collect();
        anyhow::bail!(t!("manage-system-search-android-said", e = e));
    }
    Ok(answer)
}

/// The id a message's document has: a digest of its link (which names its
/// account and id), short and the same each time.
fn name(link: &str) -> String {
    use sha2::Digest as _;
    let digest = sha2::Sha256::digest(link.as_bytes());
    digest[..16].iter().map(|b| format!("{b:02x}")).collect()
}

/// At most `max` characters of `text`.
fn clip(text: &str, max: usize) -> &str {
    match text.char_indices().nth(max) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

/// Names first, then addresses, at most `PEOPLE` of them.
fn names_and_addresses(header: &str) -> Vec<String> {
    let (names, addresses) = super::people(header);
    names
        .into_iter()
        .chain(addresses)
        .filter(|p| !p.is_empty())
        .take(PEOPLE)
        .collect()
}

fn document(entry: &super::Entry) -> Document<'_> {
    let m = &entry.message;
    let text = clip(&m.text, TEXT);
    let description = text
        .split_whitespace()
        .take(PREVIEW_WORDS)
        .collect::<Vec<_>>()
        .join(" ");
    let subject = m.subject.trim();
    let name_shown = if subject.is_empty() {
        t!("manage-system-search-no-subject")
    } else {
        subject
    };
    Document {
        namespace: &m.account,
        id: name(&entry.link),
        link: &entry.link,
        name: name_shown,
        description,
        text,
        from: names_and_addresses(&super::person(&m.sender, &m.from)),
        to: names_and_addresses(&[m.to.as_str(), m.cc.as_str()].join(", ")),
        date: m.date.max(0).saturating_mul(1000),
    }
}

/// Gives AppSearch what `changes` call for, through `call`: removes what
/// went (or was renamed), puts the rest, `MAX_REQUEST` bytes at a time.
fn apply_with(changes: &[Change], call: &dyn Fn(&str) -> Option<String>) -> Result<Applied> {
    let mut remove = Vec::new();
    let mut puts: Vec<(usize, Document<'_>)> = Vec::new();
    for (i, change) in changes.iter().enumerate() {
        let document = change.entry.as_ref().map(document);
        if let Some((account, old)) = &change.listed {
            let same = document
                .as_ref()
                .is_some_and(|d| d.namespace == account && d.id == *old);
            if !same {
                remove.push(DocRef {
                    namespace: account.clone(),
                    id: old.clone(),
                });
            }
        }
        if let Some(document) = document {
            puts.push((i, document));
        }
    }
    let mut refused: HashSet<DocRef> = HashSet::new();
    let mut evicted: Vec<DocRef> = Vec::new();
    let mut lost = false;
    let mut send = |remove: Vec<DocRef>, put: Vec<Document<'_>>| -> Result<()> {
        if remove.is_empty() && put.is_empty() {
            return Ok(());
        }
        let answer = ask(call, &Request::Apply { remove, put })?;
        lost |= answer.lost;
        refused.extend(answer.refused);
        evicted.extend(answer.evicted);
        Ok(())
    };
    let mut part = Vec::new();
    // Removals go with the first part.
    let mut size = serde_json::to_string(&remove).map_or(0, |r| r.len());
    let mut removing = remove;
    let mut put_ids: Vec<(usize, DocRef)> = Vec::with_capacity(puts.len());
    for (i, document) in puts {
        put_ids.push((
            i,
            DocRef {
                namespace: document.namespace.to_owned(),
                id: document.id.clone(),
            },
        ));
        let cost = document.size();
        if !part.is_empty() && size + cost > MAX_REQUEST {
            send(std::mem::take(&mut removing), std::mem::take(&mut part))?;
            size = 0;
        }
        size += cost;
        part.push(document);
    }
    send(removing, part)?;
    let evicted_here: HashSet<&DocRef> = evicted.iter().collect();
    let mut names = vec![None; changes.len()];
    let mut in_batch: HashSet<&DocRef> = HashSet::new();
    let mut not_listed = 0;
    for (i, doc) in &put_ids {
        in_batch.insert(doc);
        if refused.contains(doc) {
            not_listed += 1;
        } else if !evicted_here.contains(doc) {
            names[*i] = Some(doc.id.clone());
        }
    }
    let others = evicted
        .iter()
        .filter(|d| !in_batch.contains(d))
        .map(|d| (d.namespace.clone(), d.id.clone()))
        .collect();
    Ok(Applied {
        names,
        evicted: others,
        refused: not_listed,
        lost,
    })
}

/// The Java side, on the phone.
#[cfg(target_os = "android")]
fn java(request: &str) -> Option<String> {
    crate::android::app_search_request(request)
}
#[cfg(not(target_os = "android"))]
fn java(_request: &str) -> Option<String> {
    None
}

/// Whether this phone has AppSearch (Android 12 and later), asked once
/// the Java side can answer.
pub fn available() -> bool {
    static AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if let Some(known) = AVAILABLE.get() {
        return *known;
    }
    #[cfg(target_os = "android")]
    let answer = crate::android::app_search_available();
    #[cfg(not(target_os = "android"))]
    let answer: Option<bool> = Some(false);
    match answer {
        Some(known) => *AVAILABLE.get_or_init(|| known),
        None => false,
    }
}

/// Set when Picacho's database was found emptied, until `take_lost`.
static LOST: AtomicBool = AtomicBool::new(false);
/// Messages taken out to make room, until `take_evicted`.
static EVICTED: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
/// Messages that didn't fit, since it was last emptied.
static REFUSED: AtomicUsize = AtomicUsize::new(0);
/// Whether `has_leftovers` has looked, in this process.
static LOOKED: AtomicBool = AtomicBool::new(false);
/// The most documents taken out to make room kept for `take_evicted`.
const MAX_EVICTED: usize = 10_000;

/// Makes sure Picacho's database has its types.
pub fn prepare() -> Result<()> {
    let answer = ask(&java, &Request::Prepare)?;
    if answer.lost {
        LOST.store(true, Ordering::SeqCst);
        REFUSED.store(0, Ordering::SeqCst);
    }
    Ok(())
}

/// Gives AppSearch the messages `changes` call for, and takes the others
/// out. Returns the name (document id) each message now has there.
pub fn apply(changes: &[Change]) -> Result<Vec<Option<String>>> {
    let applied = apply_with(changes, &java)?;
    if applied.lost {
        LOST.store(true, Ordering::SeqCst);
    }
    REFUSED.fetch_add(applied.refused, Ordering::SeqCst);
    if !applied.evicted.is_empty() {
        let mut evicted = EVICTED.lock().unwrap_or_else(|e| e.into_inner());
        let room = MAX_EVICTED.saturating_sub(evicted.len());
        evicted.extend(applied.evicted.into_iter().take(room));
    }
    Ok(applied.names)
}

/// Takes all of Picacho's mail out of AppSearch (and makes a new search
/// key, so results seen before open nothing).
pub fn clear() -> Result<()> {
    ask(&java, &Request::Clear)?;
    REFUSED.store(0, Ordering::SeqCst);
    LOST.store(false, Ordering::SeqCst);
    EVICTED.lock().unwrap_or_else(|e| e.into_inner()).clear();
    Ok(())
}

/// Whether AppSearch has documents of Picacho's though nothing is listed
/// (a database restored without them): asked once per process.
pub fn has_leftovers() -> bool {
    if LOOKED.swap(true, Ordering::SeqCst) || !available() {
        return false;
    }
    ask(&java, &Request::Count).is_ok_and(|a| a.count > 0)
}

/// Says how many messages didn't fit, if any.
pub fn warning() -> Option<String> {
    let refused = REFUSED.load(Ordering::SeqCst);
    (refused > 0).then(|| t!("manage-system-search-android-full", count = refused))
}

/// Whether Picacho's database was found emptied since last asked.
pub fn take_lost() -> bool {
    LOST.swap(false, Ordering::SeqCst)
}

/// Messages taken out to make room since last asked: `(account, name)`.
pub fn take_evicted() -> Vec<(String, String)> {
    std::mem::take(&mut *EVICTED.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::store::SystemSearchMessage;
    use crate::manage::system_search::{Entry, link};
    use std::cell::RefCell;

    fn entry(account: &str, id: &str, subject: &str) -> Entry {
        Entry {
            link: link(account, id),
            id: id.into(),
            message: SystemSearchMessage {
                account: account.into(),
                mailbox: "inbox".into(),
                date: 1_700_000_000,
                subject: subject.into(),
                from: "ana@example.org".into(),
                sender: "Ana Núñez".into(),
                to: "\"Bo\" <bo@example.org>, cy@example.org".into(),
                cc: String::new(),
                text: "Lunch on Friday?\nSee you.".into(),
                message_id: "<m1@example.org>".into(),
            },
        }
    }

    fn change(entry: Option<Entry>, listed: Option<(&str, &str)>) -> Change {
        Change {
            id: entry.as_ref().map(|e| e.id.clone()).unwrap_or_default(),
            queued: 1,
            entry,
            listed: listed.map(|(a, n)| (a.to_owned(), n.to_owned())),
        }
    }

    #[test]
    fn documents_carry_the_message_and_its_link() {
        let e = entry("acct-1", "acct-1:INBOX:7", "  ");
        let d = document(&e);
        assert_eq!(d.namespace, "acct-1");
        assert_eq!(d.id, name(&e.link));
        assert_eq!(d.id.len(), 32);
        assert_eq!(d.name, t!("manage-system-search-no-subject"));
        assert_eq!(d.description, "Lunch on Friday? See you.");
        assert_eq!(d.from, ["Ana Núñez", "ana@example.org"]);
        assert_eq!(d.to, ["Bo", "bo@example.org", "cy@example.org"]);
        assert_eq!(d.date, 1_700_000_000_000);
        assert!(d.link.starts_with("picacho://widget/message?"));
        // Long text is cut between characters.
        let mut long = e;
        long.message.text = "é".repeat(TEXT + 10);
        assert_eq!(document(&long).text.chars().count(), TEXT);
        // A date before 1970 isn't given as one.
        long.message.date = -5;
        assert_eq!(document(&long).date, 0);
    }

    #[test]
    fn requests_and_answers_read_as_the_java_side_has_them() {
        let e = entry("a", "a:INBOX:1", "Hi");
        let json = serde_json::to_value(Request::Apply {
            remove: vec![DocRef {
                namespace: "a".into(),
                id: "old".into(),
            }],
            put: vec![document(&e)],
        })
        .unwrap();
        assert_eq!(json["op"], "apply");
        assert_eq!(json["remove"][0]["namespace"], "a");
        assert_eq!(json["put"][0]["name"], "Hi");
        assert_eq!(json["put"][0]["link"], e.link.as_str());
        assert_eq!(
            serde_json::to_value(Request::Prepare).unwrap(),
            serde_json::json!({"op": "prepare"})
        );
        // Failures and unreadable answers are errors; unknown fields aren't.
        let said = ask(&|_| Some(r#"{"error":"boom"}"#.into()), &Request::Count).unwrap_err();
        assert!(said.to_string().contains("boom"), "{said}");
        assert!(ask(&|_| None, &Request::Count).is_err());
        assert!(ask(&|_| Some("not json".into()), &Request::Count).is_err());
        assert!(ask(&|_| Some("x".repeat(MAX_ANSWER + 1)), &Request::Count).is_err());
        let a = ask(
            &|_| Some(r#"{"count":3,"later":1}"#.into()),
            &Request::Count,
        )
        .unwrap();
        assert_eq!(a.count, 3);
    }

    #[test]
    fn changes_become_removals_and_puts() {
        let sent = RefCell::new(Vec::new());
        let call = |r: &str| {
            sent.borrow_mut()
                .push(serde_json::from_str::<serde_json::Value>(r).unwrap());
            Some("{}".to_owned())
        };
        let moved = entry("b", "b:INBOX:2", "Moved");
        let same = entry("a", "a:INBOX:3", "Same");
        let same_name = name(&same.link);
        let changes = [
            // New.
            change(Some(entry("a", "a:INBOX:1", "New")), None),
            // Moved to another account: the old document goes.
            change(Some(moved), Some(("a", "oldname"))),
            // Changed in place: put again, nothing removed.
            change(Some(same), Some(("a", &same_name))),
            // Gone.
            change(None, Some(("a", "gone"))),
            // Gone, never listed: nothing.
            change(None, None),
        ];
        let applied = apply_with(&changes, &call).unwrap();
        assert_eq!(applied.names.len(), 5);
        assert!(applied.names[0].is_some() && applied.names[1].is_some());
        assert_eq!(applied.names[2].as_deref(), Some(same_name.as_str()));
        assert_eq!(applied.names[3], None);
        assert_eq!(applied.names[4], None);
        let sent = sent.into_inner();
        assert_eq!(sent.len(), 1);
        let removed: Vec<&str> = sent[0]["remove"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap())
            .collect();
        assert_eq!(removed, ["oldname", "gone"]);
        assert_eq!(sent[0]["put"].as_array().unwrap().len(), 3);
        // Nothing to do: Java isn't asked.
        let asked = RefCell::new(0);
        let applied = apply_with(&[change(None, None)], &|_| {
            *asked.borrow_mut() += 1;
            Some("{}".into())
        })
        .unwrap();
        assert_eq!(applied.names, [None]);
        assert_eq!(*asked.borrow(), 0);
    }

    #[test]
    fn large_batches_go_in_parts() {
        let sizes = RefCell::new(Vec::new());
        let call = |r: &str| {
            // The documents, and the request around them.
            assert!(r.len() <= MAX_REQUEST + 256, "{}", r.len());
            sizes.borrow_mut().push(r.len());
            Some("{}".to_owned())
        };
        let changes: Vec<Change> = (0..100)
            .map(|i| {
                let mut e = entry("a", &format!("a:INBOX:{i}"), "Big");
                // Escaped six times over in JSON.
                e.message.text = "\u{1}".repeat(TEXT);
                change(Some(e), None)
            })
            .collect();
        let applied = apply_with(&changes, &call).unwrap();
        assert!(applied.names.iter().all(Option::is_some));
        assert!(sizes.borrow().len() > 1);
    }

    #[test]
    fn what_doesnt_fit_isnt_listed_and_what_made_room_is_forgotten() {
        let new = entry("a", "a:INBOX:1", "New");
        let full = entry("a", "a:INBOX:2", "Full");
        let room = entry("a", "a:INBOX:3", "Made room");
        let (new_name, full_name, room_name) =
            (name(&new.link), name(&full.link), name(&room.link));
        let answer = serde_json::json!({
            "refused": [{"namespace": "a", "id": full_name}],
            "evicted": [
                {"namespace": "a", "id": room_name},
                {"namespace": "a", "id": "older"},
            ],
            "lost": true,
        })
        .to_string();
        let changes = [
            change(Some(new), None),
            change(Some(full), None),
            change(Some(room), None),
        ];
        let applied = apply_with(&changes, &|_| Some(answer.clone())).unwrap();
        assert_eq!(
            applied,
            Applied {
                names: vec![Some(new_name), None, None],
                evicted: vec![("a".into(), "older".into())],
                refused: 1,
                lost: true,
            }
        );
        // A failure fails the whole batch, to be tried again.
        assert!(apply_with(&changes, &|_| Some(r#"{"error":"I/O"}"#.into())).is_err());
    }
}
