// A zero-access Pinal Mail account against a loopback Pinal Mail: the
// production backend end to end, the fake sealing mail as Picacho Server
// does (`sync::za::crypto`, whose formats are pinned to the server's by its
// own tests) and keeping only ciphertext, flags and mailboxes.
use super::*;
use crate::sync::rest::test_server::{self, Request, json as answer};
use crate::sync::za::crypto::{self, KeyRef, KeyRing};
use crate::sync::za::index::Index;
use base64::Engine as _;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Mutex as M;

#[path = "za_share_tests.rs"]
mod sharing;

const ACCOUNT: i64 = 42;

#[derive(Clone)]
struct FakeBox {
    id: i64,
    name: String,
    role: String,
    validity: i64,
    uid_next: i64,
    modseq: i64,
}

#[derive(Clone)]
pub(super) struct FakeMessage {
    pub(super) id: i64,
    mailbox: i64,
    uid: i64,
    blob: String,
    flags: Vec<String>,
    modseq: i64,
    fv: u64,
    /// The folder key its content key is sealed to; none for the service key.
    folder: Option<String>,
    ek: Vec<u8>,
    idx: Vec<u8>,
    file: Vec<u8>,
    received: i64,
}

/// A folder key record as the server keeps it.
#[derive(Clone)]
struct FakeRecord {
    folder: String,
    version: u64,
    record: Value,
    /// Proven (registered with the answer to a challenge), and under which
    /// service key version.
    proven: Option<u64>,
    public: [u8; 32],
}

#[derive(Default)]
struct FakeCollection {
    id: i64,
    kind: String,
    name: String,
    /// What a calendar takes; empty: events and tasks.
    components: String,
    objects: BTreeMap<String, (String, Vec<u8>)>,
    /// (token, name, deleted)
    changes: Vec<(i64, String, bool)>,
    /// Properties kept sealed, as sent.
    sealed: serde_json::Map<String, Value>,
    /// Who it's shared with: their number, rights and keys, as sent.
    shares: Vec<(i64, String, Vec<Value>)>,
    /// Someone else's, shared with the account: their number, address, the
    /// account's rights and its keys.
    from: Option<(i64, String, String, Value)>,
}

#[derive(Default)]
pub(super) struct Fake {
    /// Public keys by version (the server never has a private one).
    keys: BTreeMap<u64, [u8; 32]>,
    boxes: Vec<FakeBox>,
    pub(super) messages: Vec<FakeMessage>,
    /// (mailbox, uid, modseq)
    expunged: Vec<(i64, i64, i64)>,
    sent: Vec<(String, Vec<String>, Vec<u8>)>,
    /// What Pinal Accounts was asked to retire the mail keys below.
    retired: Vec<u64>,
    /// Mail's mode and current key version, as Pinal Accounts says.
    mode: String,
    version: u64,
    /// Byte ranges asked of message blobs: (bytes asked, whole size).
    ranges: Vec<(u64, u64)>,
    collections: Vec<FakeCollection>,
    next: i64,
    token: i64,
    /// A server with folder keys: it says `sealTo`, seals to them, keeps
    /// their records and asks for reseals after moves.
    folder_keys: bool,
    records: Vec<FakeRecord>,
    /// Challenges given: (folder, version, nonce).
    challenges: Vec<(String, u64, Vec<u8>)>,
    /// Other zero-access accounts here: number, address, key version, key.
    people: Vec<(i64, String, u64, [u8; 32])>,
    /// Names written in the clear are sealed (`sealProps`).
    seal_props: bool,
    /// Busy times as published, and how often they were.
    busy: Option<Value>,
    busy_puts: usize,
    /// Has the event stream and push routes; the push subscription.
    events: bool,
    push: Option<Value>,
    push_verified: bool,
}

impl Fake {
    pub(super) fn new(public: [u8; 32]) -> Self {
        let mut f = Self {
            keys: BTreeMap::from([(1, public)]),
            mode: "private".into(),
            version: 1,
            next: 1,
            ..Default::default()
        };
        for (name, role) in [
            ("INBOX", "inbox"),
            ("Sent", "sent"),
            ("Drafts", "drafts"),
            ("Trash", "trash"),
            ("Projects", ""),
        ] {
            f.add_box(name, role);
        }
        f
    }
    fn add_box(&mut self, name: &str, role: &str) -> i64 {
        let id = self.next;
        self.next += 1;
        self.boxes.push(FakeBox {
            id,
            name: name.into(),
            role: role.into(),
            validity: 7,
            uid_next: 1,
            modseq: 1,
        });
        id
    }
    /// What new content of folder `folder` is sealed to: its newest proven
    /// folder key under the current version, else the service key.
    fn seal_to(&self, folder: &str) -> (Option<String>, u64, [u8; 32]) {
        self.records
            .iter()
            .filter(|r| r.folder == folder && r.proven == Some(self.version))
            .max_by_key(|r| r.version)
            .map(|r| (Some(r.folder.clone()), r.version, r.public))
            .unwrap_or((None, self.version, self.keys[&self.version]))
    }
    fn seal_to_json(&self, folder: &str) -> Value {
        match self.seal_to(folder) {
            (Some(f), v, _) => json!({"fv": v, "folder": f}),
            (None, v, _) => json!({"fv": v}),
        }
    }
    fn box_id(&self, name: &str) -> i64 {
        self.boxes.iter().find(|b| b.name == name).unwrap().id
    }
    fn bump(&mut self, mailbox: i64) -> (i64, i64) {
        let b = self.boxes.iter_mut().find(|b| b.id == mailbox).unwrap();
        b.modseq += 1;
        let uid = b.uid_next;
        b.uid_next += 1;
        (uid, b.modseq)
    }
    /// Mail arriving, sealed as the server seals it (to key `version`, or
    /// with folder keys to its mailbox's).
    pub(super) fn deliver(&mut self, mailbox: &str, raw: &[u8], version: u64) -> i64 {
        let mailbox = self.box_id(mailbox);
        let blob = crypto::blob_id();
        let (folder, version, public) = if self.folder_keys {
            self.seal_to(&format!("m{mailbox}"))
        } else {
            (None, version, self.keys[&version])
        };
        let sealed =
            crypto::seal_message(&public, ACCOUNT, &blob, raw, &Index::of(raw).to_json()).unwrap();
        let (uid, modseq) = self.bump(mailbox);
        let id = self.next;
        self.next += 1;
        self.messages.push(FakeMessage {
            id,
            mailbox,
            uid,
            blob,
            flags: vec![],
            modseq,
            fv: version,
            folder,
            ek: sealed.ek,
            idx: sealed.idx,
            file: sealed.file,
            received: 1_790_000_000 + id,
        });
        id
    }
    fn expunge(&mut self, id: i64) {
        let m = self.messages.iter().find(|m| m.id == id).cloned().unwrap();
        self.messages.retain(|x| x.id != id);
        let b = self.boxes.iter_mut().find(|b| b.id == m.mailbox).unwrap();
        b.modseq += 1;
        self.expunged.push((m.mailbox, m.uid, b.modseq));
    }
    fn message(&self, id: i64) -> Option<&FakeMessage> {
        self.messages.iter().find(|m| m.id == id)
    }
    fn stored(m: &FakeMessage) -> Vec<u8> {
        let mut out = if m.folder.is_some() {
            b"PZM2".to_vec()
        } else {
            b"PZM1".to_vec()
        };
        out.extend((m.fv as u32).to_be_bytes());
        if let Some(f) = &m.folder {
            out.push(f.len() as u8);
            out.extend(f.as_bytes());
        }
        out.extend((m.ek.len() as u16).to_be_bytes());
        out.extend(&m.ek);
        out.extend(&m.file);
        out
    }
    fn listed(m: &FakeMessage) -> Value {
        json!({"id": format!("e{}", m.id), "uid": m.uid, "size": m.file.len(), "flags": m.flags, "modseq": m.modseq,
            "receivedAt": chrono::DateTime::from_timestamp(m.received, 0).unwrap().to_rfc3339(),
            "threadId": format!("t{}", m.id), "blobId": m.blob, "sealed": true, "fv": m.fv, "folder": m.folder,
            "ek": crypto::b64(&m.ek), "idx": crypto::b64(&m.idx)})
    }
    fn add_collection(&mut self, kind: &str, name: &str) -> i64 {
        let id = self.next;
        self.next += 1;
        self.collections.push(FakeCollection {
            id,
            kind: kind.into(),
            name: name.into(),
            ..Default::default()
        });
        id
    }
    fn put_object(&mut self, collection: i64, name: &str, data: Vec<u8>) -> String {
        self.token += 1;
        let token = self.token;
        let etag = format!("\"{token}\"");
        let c = self
            .collections
            .iter_mut()
            .find(|c| c.id == collection)
            .unwrap();
        c.objects.insert(name.into(), (etag.clone(), data));
        c.changes.push((token, name.into(), false));
        etag
    }
}

fn query(path: &str) -> (String, BTreeMap<String, String>) {
    let (p, q) = path.split_once('?').unwrap_or((path, ""));
    let map = q
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .map(|(k, v)| {
            (
                k.to_owned(),
                percent_encoding::percent_decode_str(v)
                    .decode_utf8_lossy()
                    .into_owned(),
            )
        })
        .collect();
    (p.to_owned(), map)
}

fn respond(f: &mut Fake, r: &Request) -> test_server::Answer {
    let (path, q) = query(&r.path);
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let num = |s: &str| s[1..].parse::<i64>().unwrap_or(-1);
    let account = format!("a{ACCOUNT}");
    match (r.method.as_str(), parts.as_slice()) {
        ("GET", ["v1", "mail", "za", "mailboxes"]) => answer(
            200,
            json!({"accountId": account, "mode": f.mode, "version": f.version, "mailboxes": f.boxes.iter().map(|b| {
            let mut o = json!({
            "id": format!("m{}", b.id), "name": b.name, "role": b.role, "uidValidity": b.validity, "uidNext": b.uid_next, "modseq": b.modseq,
            "total": f.messages.iter().filter(|m| m.mailbox == b.id).count()});
            if f.folder_keys {
                o["sealTo"] = f.seal_to_json(&format!("m{}", b.id));
            }
            o}).collect::<Vec<_>>()}),
        ),
        ("GET", ["v1", which @ ("mail" | "dav"), "za", "folders"]) => {
            let dav = *which == "dav";
            let mine: Vec<&FakeRecord> = f
                .records
                .iter()
                .filter(|r| r.folder.starts_with('c') == dav)
                .collect();
            answer(
                200,
                json!({"folders": mine.iter().map(|r| r.record.clone()).collect::<Vec<_>>(),
                "keys": mine.iter().map(|r| json!({"folder": r.folder, "version": r.version, "verified": r.proven.is_some(),
                    "serviceVersion": r.proven, "sealing": f.seal_to(&r.folder).0.is_some() && f.seal_to(&r.folder).1 == r.version})).collect::<Vec<_>>(),
                "serviceVersion": f.version}),
            )
        }
        ("POST", ["v1", _, "za", "folders", folder, version, "challenge"]) => {
            let version: u64 = version.parse().unwrap();
            let nonce: [u8; 32] = rand::random();
            let expires = 1_900_000_000;
            let aad = crypto::challenge_aad(ACCOUNT, folder, version, f.version, expires);
            let sealed =
                crypto::seal(&f.keys[&f.version], &nonce, crypto::CHALLENGE_INFO, &aad).unwrap();
            f.challenges
                .push(((*folder).to_owned(), version, nonce.to_vec()));
            answer(
                200,
                json!({"challenge": crypto::b64(&sealed), "serviceVersion": f.version, "expires": expires, "aad": aad}),
            )
        }
        ("PUT", ["v1", _, "za", "folders", folder, version]) => {
            let version: u64 = version.parse().unwrap();
            let record = r.json();
            if f.records
                .iter()
                .any(|x| x.folder == *folder && x.version == version)
            {
                return answer(409, json!({"error": "exists"}));
            }
            let proven = r.za_proof.split_once('.').is_some_and(|(_, n)| {
                f.challenges.iter().any(|(cf, cv, nonce)| {
                    cf == folder
                        && *cv == version
                        && crypto::unb64(n).ok().as_deref() == Some(nonce)
                })
            });
            if !proven {
                return answer(403, json!({"error": "bad_proof"}));
            }
            let public: [u8; 32] = crypto::unb64(record["pub"].as_str().unwrap())
                .unwrap()
                .try_into()
                .unwrap();
            let version_now = f.version;
            f.records.push(FakeRecord {
                folder: (*folder).to_owned(),
                version,
                record: record.clone(),
                proven: Some(version_now),
                public,
            });
            answer(201, record)
        }
        ("POST", ["v1", "mail", "za", "mailboxes"]) => {
            let name = r.json()["name"].as_str().unwrap().to_owned();
            if let Some((parent, _)) = name.rsplit_once('/')
                && !f.boxes.iter().any(|b| b.name == parent)
            {
                f.add_box(parent, "");
            }
            let id = f.add_box(&name, "");
            answer(
                201,
                json!({"id": format!("m{id}"), "name": name, "role": "", "uidValidity": 7, "uidNext": 1, "modseq": 1}),
            )
        }
        ("PATCH", ["v1", "mail", "za", "mailboxes", id]) => {
            let name = r.json()["name"].as_str().unwrap().to_owned();
            let b = f.boxes.iter_mut().find(|b| b.id == num(id)).unwrap();
            b.name = name;
            answer(200, json!({}))
        }
        ("DELETE", ["v1", "mail", "za", "mailboxes", id]) => {
            let id = num(id);
            f.boxes.retain(|b| b.id != id);
            f.messages.retain(|m| m.mailbox != id);
            (204, "application/json".into(), vec![])
        }
        ("GET", ["v1", "mail", "za", "mailboxes", id, "messages"]) => {
            let mb = num(id);
            let b = f.boxes.iter().find(|b| b.id == mb).cloned().unwrap();
            let limit: usize = q.get("limit").and_then(|l| l.parse().ok()).unwrap_or(500);
            let mut out = json!({"accountId": account, "mailbox": format!("m{mb}"), "uidValidity": b.validity, "modseq": b.modseq, "vanished": []});
            if let Some(before) = q.get("before") {
                let before: i64 = before.parse().unwrap();
                let mut rows: Vec<&FakeMessage> = f
                    .messages
                    .iter()
                    .filter(|m| m.mailbox == mb && m.uid < before)
                    .collect();
                rows.sort_by_key(|m| std::cmp::Reverse(m.uid));
                let more = rows.len() > limit;
                rows.truncate(limit);
                out["messages"] = Value::Array(rows.iter().map(|m| Fake::listed(m)).collect());
                if more {
                    out["before"] = json!(rows.last().unwrap().uid);
                }
            } else {
                let since: i64 = q.get("since").and_then(|s| s.parse().ok()).unwrap_or(0);
                let after: (i64, i64) = q
                    .get("cursor")
                    .and_then(|c| c.split_once('.'))
                    .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))
                    .unwrap_or((since, i64::MIN));
                let mut rows: Vec<&FakeMessage> = f
                    .messages
                    .iter()
                    .filter(|m| m.mailbox == mb && m.modseq > since && (m.modseq, m.uid) > after)
                    .collect();
                rows.sort_by_key(|m| (m.modseq, m.uid));
                let more = rows.len() > limit;
                rows.truncate(limit);
                out["messages"] = Value::Array(rows.iter().map(|m| Fake::listed(m)).collect());
                if more {
                    let l = rows.last().unwrap();
                    out["cursor"] = json!(format!("{}.{}", l.modseq, l.uid));
                }
                if since > 0 && !q.contains_key("cursor") {
                    out["vanished"] = json!(
                        f.expunged
                            .iter()
                            .filter(|(b, _, s)| *b == mb && *s > since)
                            .map(|(_, u, _)| *u)
                            .collect::<Vec<_>>()
                    );
                }
            }
            answer(200, out)
        }
        ("GET", ["v1", "mail", "za", "messages", id, "blob"]) => match f.message(num(id)) {
            Some(m) => (200, "application/octet-stream".into(), Fake::stored(m)),
            None => answer(404, json!({"error": "not_found"})),
        },
        ("POST", ["v1", "mail", "za", "messages"]) => {
            let b = r.json();
            let mailbox = num(b["mailboxId"].as_str().unwrap());
            let (uid, modseq) = f.bump(mailbox);
            let id = f.next;
            f.next += 1;
            f.messages.push(FakeMessage {
                id,
                mailbox,
                uid,
                blob: b["blobId"].as_str().unwrap().into(),
                flags: serde_json::from_value(b["flags"].clone()).unwrap(),
                modseq,
                fv: b["fv"].as_u64().unwrap(),
                folder: b["folder"].as_str().map(str::to_owned),
                ek: crypto::unb64(b["ek"].as_str().unwrap()).unwrap(),
                idx: crypto::unb64(b["idx"].as_str().unwrap()).unwrap(),
                file: base64::engine::general_purpose::STANDARD
                    .decode(b["message"].as_str().unwrap())
                    .unwrap(),
                received: 1_790_000_000,
            });
            answer(201, json!({"id": format!("e{id}"), "uid": uid}))
        }
        ("PATCH", ["v1", "mail", "za", "messages", id]) => {
            let b = r.json();
            let id = num(id);
            let Some(pos) = f.messages.iter().position(|m| m.id == id) else {
                return answer(404, json!({"error": "not_found"}));
            };
            if let Some(flags) = b.get("flags") {
                let mailbox = f.messages[pos].mailbox;
                let (_, modseq) = f.bump(mailbox);
                f.messages[pos].flags = serde_json::from_value(flags.clone()).unwrap();
                f.messages[pos].modseq = modseq;
            }
            if let Some(to) = b.get("mailboxId").and_then(|v| v.as_str()) {
                let to = num(to);
                let from = f.messages[pos].mailbox;
                let old_uid = f.messages[pos].uid;
                let fb = f.boxes.iter_mut().find(|b| b.id == from).unwrap();
                fb.modseq += 1;
                let gone = fb.modseq;
                f.expunged.push((from, old_uid, gone));
                let (uid, modseq) = f.bump(to);
                let m = &mut f.messages[pos];
                m.mailbox = to;
                m.uid = uid;
                m.modseq = modseq;
                // Sealed to another key than its new mailbox's: the app reseals.
                if f.folder_keys {
                    let (folder, fv, _) = f.seal_to(&format!("m{to}"));
                    let m = &f.messages[pos];
                    if (m.folder.clone(), m.fv) != (folder, fv) {
                        return answer(
                            200,
                            json!({"id": format!("e{id}"), "rekey": true, "sealTo": f.seal_to_json(&format!("m{to}"))}),
                        );
                    }
                }
                return answer(200, json!({"id": format!("e{id}"), "rekey": false}));
            }
            answer(200, json!({"id": format!("e{id}")}))
        }
        ("DELETE", ["v1", "mail", "za", "messages", id]) => {
            if f.message(num(id)).is_none() {
                return answer(404, json!({"error": "not_found"}));
            }
            f.expunge(num(id));
            (204, "application/json".into(), vec![])
        }
        ("POST", ["v1", "mail", "za", "messages", id, "key"]) => {
            let b = r.json();
            let id = num(id);
            let m = f.messages.iter_mut().find(|m| m.id == id).unwrap();
            m.fv = b["fv"].as_u64().unwrap();
            m.folder = b["folder"].as_str().map(str::to_owned);
            m.ek = crypto::unb64(b["ek"].as_str().unwrap()).unwrap();
            answer(200, json!({"id": format!("e{id}")}))
        }
        ("POST", ["v1", "mail", "za", "send"]) => {
            let b = r.json();
            f.sent.push((
                b["mailFrom"].as_str().unwrap().into(),
                serde_json::from_value(b["rcptTo"].clone()).unwrap(),
                base64::engine::general_purpose::STANDARD
                    .decode(b["message"].as_str().unwrap())
                    .unwrap(),
            ));
            answer(202, json!({"submissionId": "s1"}))
        }
        ("GET", ["v1", "dav", "za", "collections"]) => {
            let listed = |c: &FakeCollection| {
                let plain = |k: &str, v: &str| {
                    if c.sealed.contains_key(k) {
                        String::new()
                    } else {
                        v.to_owned()
                    }
                };
                let mut o = json!({
                    "id": format!("c{}", c.id), "kind": c.kind, "name": plain("name", &c.name), "color": "",
                    "components": if c.kind != "calendar" { "" } else if c.components.is_empty() { "VEVENT,VTODO" } else { c.components.as_str() },
                    "syncToken": c.changes.last().map(|x| x.0).unwrap_or(0)});
                if !c.sealed.is_empty() {
                    o["sealedProps"] = Value::Object(c.sealed.clone());
                }
                if let Some((owner, address, rights, keys)) = &c.from {
                    o["owner"] = json!(format!("a{owner}"));
                    o["ownerAddress"] = json!(address);
                    o["myRights"] = json!(rights);
                    o["keys"] = keys.clone();
                } else if f.folder_keys {
                    o["sealTo"] = f.seal_to_json(&format!("c{}", c.id));
                }
                o
            };
            let of = |shared: bool| -> Vec<Value> {
                f.collections
                    .iter()
                    .filter(|c| c.from.is_some() == shared)
                    .map(listed)
                    .collect()
            };
            answer(
                200,
                json!({"accountId": account, "collections": of(false), "shared": of(true)}),
            )
        }
        ("POST", ["v1", "dav", "za", "collections"]) => {
            let b = r.json();
            let id = f.add_collection(
                b["kind"].as_str().unwrap(),
                b["name"].as_str().unwrap_or_default(),
            );
            let components = b["components"].as_str().unwrap_or_default().to_owned();
            let c = f.collections.iter_mut().find(|c| c.id == id).unwrap();
            c.components = components;
            c.sealed = b["sealedProps"].as_object().cloned().unwrap_or_default();
            answer(
                201,
                json!({"id": format!("c{id}"), "kind": c.kind, "name": c.name, "color": "",
                    "components": if c.components.is_empty() { "VEVENT,VTODO" } else { c.components.as_str() }, "syncToken": 0}),
            )
        }
        ("PATCH", ["v1", "dav", "za", "collections", id]) => {
            let b = r.json();
            let c = f.collections.iter_mut().find(|c| c.id == num(id)).unwrap();
            if let Some(name) = b["name"].as_str() {
                c.name = name.to_owned();
            }
            c.sealed
                .extend(b["sealedProps"].as_object().cloned().unwrap_or_default());
            answer(200, json!({}))
        }
        ("GET", ["v1", "dav", "za", "keys", address]) => {
            let address = percent_encoding::percent_decode_str(address).decode_utf8_lossy();
            match f.people.iter().find(|p| p.1 == address) {
                Some((id, address, fv, key)) => answer(
                    200,
                    json!({"accountId": format!("a{id}"), "address": address, "fv": fv, "publicKey": crypto::b64(key)}),
                ),
                None => answer(404, json!({"error": "not_found"})),
            }
        }
        ("GET", ["v1", "dav", "za", "collections", id, "shares"]) => {
            let c = f
                .collections
                .iter()
                .find(|c| c.id == num(id) && c.from.is_none())
                .unwrap();
            let list: Vec<Value> = c
                .shares
                .iter()
                .map(|(who, rights, keys)| {
                    let address = f.people.iter().find(|p| p.0 == *who).map(|p| p.1.clone()).unwrap_or_default();
                    json!({"sharee": format!("a{who}"), "address": address, "rights": rights, "keys": keys})
                })
                .collect();
            answer(200, json!({"collection": id, "shares": list}))
        }
        ("PUT", ["v1", "dav", "za", "collections", id, "shares", who]) => {
            let (b, who) = (r.json(), num(who));
            let folder = (*id).to_owned();
            let fv = f.people.iter().find(|p| p.0 == who).unwrap().2;
            let keys = b["keys"].as_array().cloned().unwrap_or_default();
            for k in &keys {
                if k["fv"].as_u64() != Some(fv) {
                    return answer(409, json!({"error": "stale_key"}));
                }
                if !f.records.iter().any(|r| {
                    r.folder == folder
                        && Some(r.version) == k["version"].as_u64()
                        && r.proven.is_some()
                }) {
                    return answer(400, json!({"error": "unknown_folder_key"}));
                }
            }
            let c = f.collections.iter_mut().find(|c| c.id == num(id)).unwrap();
            let rights = b["rights"].as_str().unwrap().to_owned();
            match c.shares.iter_mut().find(|s| s.0 == who) {
                Some(s) => {
                    s.1 = rights;
                    s.2.retain(|old| !keys.iter().any(|k| k["version"] == old["version"]));
                    s.2.extend(keys);
                }
                None => {
                    assert!(!keys.is_empty(), "a new share has a key");
                    c.shares.push((who, rights, keys));
                }
            }
            answer(200, json!({}))
        }
        ("DELETE", ["v1", "dav", "za", "collections", id, "shares", who]) => {
            let who = num(who);
            if who == ACCOUNT {
                f.collections
                    .retain(|c| c.id != num(id) || c.from.is_none());
            } else {
                let c = f.collections.iter_mut().find(|c| c.id == num(id)).unwrap();
                c.shares.retain(|s| s.0 != who);
            }
            (204, "application/json".into(), vec![])
        }
        ("GET", ["v1", "dav", "za", "settings"]) => answer(200, json!({"sealProps": f.seal_props})),
        ("PATCH", ["v1", "dav", "za", "settings"]) => {
            f.seal_props = r.json()["sealProps"].as_bool().unwrap();
            answer(200, json!({"sealProps": f.seal_props}))
        }
        ("PUT", ["v1", "dav", "za", "freebusy"]) => {
            f.busy = Some(r.json());
            f.busy_puts += 1;
            answer(200, json!({"published": true}))
        }
        ("DELETE", ["v1", "dav", "za", "freebusy"]) => {
            f.busy = None;
            (204, "application/json".into(), vec![])
        }
        // The stream says where things stand and ends: each reconnect
        // hears what changed since the state it saw.
        ("GET", ["v1", "mail", "za", "events"]) if f.events => {
            let mut changed: BTreeMap<String, i64> = f
                .boxes
                .iter()
                .map(|b| (format!("m{}", b.id), b.modseq))
                .collect();
            if q["types"].contains("calendars") {
                changed.extend(
                    f.collections
                        .iter()
                        .map(|c| (format!("c{}", c.id), c.changes.last().map_or(0, |x| x.0))),
                );
            }
            let state = crypto::hash_uid(1, &format!("{changed:?}")).replace(':', "");
            let mut body = "retry: 5000\n: picacho\n\n".to_owned();
            if r.header("last-event-id") != state {
                let first = r.header("last-event-id").is_empty();
                let data = json!({"@type": "ZaStateChange", "accountId": account, "state": state, "changed": changed,
                    "destroyed": [], "mailboxesChanged": first, "collectionsChanged": false});
                body.push_str(&format!("id: {state}\nevent: state\ndata: {data}\n\n"));
            }
            (200, "text/event-stream".into(), body.into_bytes())
        }
        ("POST", ["v1", "mail", "za", "push"]) if f.events => {
            f.push = Some(r.json());
            f.push_verified = false;
            answer(
                201,
                json!({"id": "zp4", "deviceClientId": f.push.as_ref().unwrap()["deviceClientId"],
                "expires": f.push.as_ref().unwrap()["expires"], "verified": false}),
            )
        }
        ("GET", ["v1", "mail", "za", "push"]) if f.events => {
            let kept: Vec<Value> = f.push.iter().map(|_| json!({"id": "zp4"})).collect();
            answer(200, json!({"subscriptions": kept}))
        }
        ("PATCH", ["v1", "mail", "za", "push", "zp4"]) if f.events => {
            assert_eq!(r.json()["verificationCode"], "code-1");
            f.push_verified = true;
            answer(200, json!({"id": "zp4", "verified": true}))
        }
        ("DELETE", ["v1", "mail", "za", "push", "zp4"]) if f.events => {
            f.push = None;
            (204, "application/json".into(), vec![])
        }
        ("DELETE", ["v1", "dav", "za", "collections", id]) => {
            let id = num(id);
            f.collections.retain(|c| c.id != id);
            (204, "application/json".into(), vec![])
        }
        ("GET", ["v1", "dav", "za", "collections", id, "objects"]) => {
            let c = f.collections.iter().find(|c| c.id == num(id)).unwrap();
            let since: i64 = q.get("since").and_then(|s| s.parse().ok()).unwrap_or(0);
            let token = c.changes.last().map(|x| x.0).unwrap_or(0);
            let obj = |name: &str| {
                let (etag, data) = &c.objects[name];
                json!({"name": name, "etag": etag, "size": data.len(), "sealed": true, "data": base64::engine::general_purpose::STANDARD.encode(data)})
            };
            if since == 0 {
                answer(
                    200,
                    json!({"syncToken": token, "objects": c.objects.keys().map(|n| obj(n)).collect::<Vec<_>>(), "deleted": []}),
                )
            } else {
                let mut latest: BTreeMap<&str, bool> = BTreeMap::new();
                for (t, n, d) in &c.changes {
                    if *t > since {
                        latest.insert(n, *d);
                    }
                }
                let objects: Vec<Value> = latest
                    .iter()
                    .filter(|(_, d)| !**d)
                    .map(|(n, _)| obj(n))
                    .collect();
                let deleted: Vec<&str> = latest
                    .iter()
                    .filter(|(_, d)| **d)
                    .map(|(n, _)| *n)
                    .collect();
                answer(
                    200,
                    json!({"syncToken": token, "objects": objects, "deleted": deleted}),
                )
            }
        }
        ("PUT", ["v1", "dav", "za", "collections", id, "objects", name]) => {
            let b = r.json();
            let id = num(id);
            let existing = f
                .collections
                .iter()
                .find(|c| c.id == id)
                .unwrap()
                .objects
                .get(*name)
                .map(|o| o.0.clone());
            if let Some(m) = b.get("ifMatch").and_then(|v| v.as_str())
                && existing.as_deref() != Some(m)
            {
                return answer(412, json!({"error": "changed"}));
            }
            if b.get("ifNoneMatch").is_some() && existing.is_some() {
                return answer(412, json!({"error": "exists"}));
            }
            assert!(b["uidHash"].as_str().unwrap().starts_with("z:"));
            if let Some((owner, _, rights, _)) = f
                .collections
                .iter()
                .find(|c| c.id == id)
                .and_then(|c| c.from.clone())
            {
                assert_eq!(rights, "write");
                assert_eq!(
                    b["uidHash"],
                    crypto::hash_uid(owner, "ev-shared"),
                    "by its owner's number"
                );
            }
            let data = base64::engine::general_purpose::STANDARD
                .decode(b["data"].as_str().unwrap())
                .unwrap();
            assert!(
                crypto::is_sealed_dav(&data),
                "objects are sealed on the device"
            );
            let etag = f.put_object(id, name, data);
            answer(201, json!({"name": name, "etag": etag}))
        }
        ("DELETE", ["v1", "dav", "za", "collections", id, "objects", name]) => {
            f.token += 1;
            let token = f.token;
            let c = f.collections.iter_mut().find(|c| c.id == num(id)).unwrap();
            c.objects.remove(*name);
            c.changes.push((token, (*name).into(), true));
            (204, "application/json".into(), vec![])
        }
        // Pinal Accounts, at the same address in tests.
        ("POST", ["api", "keys", "services", "mail", "retire"]) => {
            f.retired.push(r.json()["below"].as_u64().unwrap());
            answer(200, json!({"ok": true}))
        }
        _ => answer(
            404,
            json!({"error": "not_found", "error_description": r.path}),
        ),
    }
}

pub(super) fn serve(fake: Fake) -> (test_server::Server, Arc<M<Fake>>) {
    let fake = Arc::new(M::new(fake));
    let shared = fake.clone();
    let server = test_server::start_raw(move |r| {
        if r.authorization != "Bearer token" {
            let (s, k, b) = answer(401, json!({"error": "invalid_token"}));
            return (s, k, b, Vec::new());
        }
        let mut f = shared.lock().unwrap();
        // A byte range of a blob (only `bytes=0-<end>`, as Picacho asks).
        if let Some(end) = r
            .range
            .strip_prefix("bytes=0-")
            .and_then(|e| e.parse::<u64>().ok())
            && let Some(id) = r
                .path
                .strip_prefix("/v1/mail/za/messages/e")
                .and_then(|p| p.strip_suffix("/blob"))
                .and_then(|n| n.parse::<i64>().ok())
            && let Some(stored) = f.message(id).map(Fake::stored)
        {
            let total = stored.len() as u64;
            let end = end.min(total - 1);
            f.ranges.push((end + 1, total));
            return (
                206,
                "application/octet-stream".into(),
                stored[..=end as usize].to_vec(),
                vec![("Content-Range".into(), format!("bytes 0-{end}/{total}"))],
            );
        }
        let (s, k, b) = respond(&mut f, r);
        (s, k, b, Vec::new())
    });
    (server, fake)
}

pub(super) fn setup(base: &str, ring: &KeyRing) -> Result<(Backend, Account, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-za-{}", uuid::Uuid::new_v4()));
    // Keys in memory: what tests keep in the keychain (an app password's
    // hash) never reaches the person's.
    let store =
        Store::open_with_keys(&path, Arc::new(crate::manage::vault::MemoryKeys::default()))?;
    let mut b = Backend::new(Arc::new(store));
    b.test_secret = Some(Secret {
        access_token: "token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        za_keys: ring.to_json().to_string(),
        extra_scopes: "calendar.write contacts.write".into(),
        ..Default::default()
    });
    *b.test_za_base.lock().unwrap() = Some(base.to_owned());
    let mut a = crate::sync::oauth::pinal_account("bob@sonoran.exchange", "Bob");
    a.zero_access = Some(ZeroAccess {
        version: 1,
        ..Default::default()
    });
    a.validate()?;
    b.store.save_account(&a)?;
    Ok((b, a, path))
}

/// The account as saved (its server number learned on first use).
fn saved(b: &Backend, a: &Account) -> Account {
    b.store
        .accounts()
        .unwrap()
        .into_iter()
        .find(|x| x.id == a.id)
        .unwrap()
}

pub(super) fn mail(subject: &str, body: &str) -> Vec<u8> {
    format!("From: Amy <amy@example.org>\r\nTo: bob@sonoran.exchange\r\nSubject: {subject}\r\nMessage-ID: <{subject}@example.org>\r\nDate: Mon, 30 Nov 2026 10:00:00 +0000\r\n\r\n{body}\r\n").into_bytes()
}

#[test]
fn zero_access_mail_is_read_changed_and_sent_sealed() -> Result<()> {
    let (private, public) = crypto::keypair();
    let mut ring = KeyRing::default();
    ring.insert(1, private);
    let mut fake = Fake::new(public);
    let budget = fake.deliver("INBOX", &mail("Budget", "The numbers."), 1);
    let agenda = fake.deliver("INBOX", &mail("Agenda", "Items for Monday."), 1);
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(&server.base, &ring)?;
    assert!(a.zero_access() && !a.imap() && a.api_sending());

    // Listed newest first, the index opened here.
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(
        inbox.iter().map(|m| m.subject.as_str()).collect::<Vec<_>>(),
        ["Agenda", "Budget"]
    );
    assert_eq!(
        (
            inbox[0].sender.as_str(),
            inbox[0].from.as_str(),
            inbox[0].unread
        ),
        ("Amy", "amy@example.org", true)
    );
    assert_eq!(inbox[0].message_id, "<Agenda@example.org>");
    let a = saved(&b, &a);
    assert_eq!(a.zero_access.as_ref().unwrap().server_account, ACCOUNT);
    assert_eq!(
        b.store
            .folders(&a.id)
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>(),
        ["Projects"]
    );

    // Opened: the source downloads sealed and opens here.
    let read = b.read(&a, &inbox[1])?;
    assert_eq!(read.body.as_deref().map(str::trim), Some("The numbers."));

    // Marked read, starred and labelled: every flag sent as it is now.
    b.change_many(&a, &inbox[1..2], Change::Read(true))?;
    let now = b.store.message(&inbox[1].id)?.unwrap();
    b.change_many(&a, &[now], Change::Star(true))?;
    let now = b.store.message(&inbox[1].id)?.unwrap();
    b.change_many(&a, &[now], Change::Label("Finance".into(), true))?;
    assert_eq!(
        fake.lock().unwrap().message(budget).unwrap().flags,
        ["\\Seen", "\\Flagged", "Finance"]
    );
    let now = b.store.message(&inbox[1].id)?.unwrap();
    assert!(
        b.change_many(&a, &[now], Change::Label("two words".into(), true))
            .is_err()
    );

    // Moved: one row, its id kept.
    let now = b.store.message(&inbox[1].id)?.unwrap();
    b.change_many(&a, &[now], Change::MoveTo("Projects".into()))?;
    let projects = fake.lock().unwrap().box_id("Projects");
    assert_eq!(
        fake.lock().unwrap().message(budget).unwrap().mailbox,
        projects
    );
    assert_eq!(
        b.store.message(&inbox[1].id)?.unwrap().remote_folder,
        "Projects"
    );

    // What changed elsewhere: new mail, mail deleted.
    let news = fake
        .lock()
        .unwrap()
        .deliver("INBOX", &mail("News", "Fresh."), 1);
    fake.lock().unwrap().expunge(agenda);
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(
        inbox.iter().map(|m| m.subject.as_str()).collect::<Vec<_>>(),
        ["News"]
    );
    let in_projects = b.sync(&a, Mailbox::Remote("Projects".into()), 50)?;
    assert_eq!(in_projects[0].subject, "Budget");
    assert!(in_projects[0].starred && !in_projects[0].unread);

    // Deleted for good.
    b.delete_forever(&a, &inbox)?;
    assert!(fake.lock().unwrap().message(news).is_none());

    // Sent: handed over to deliver, and a sealed copy filed in Sent.
    let d = Draft {
        id: "d1".into(),
        account: a.id.clone(),
        to: "ana@example.org".into(),
        subject: "Hi there".into(),
        body: "Hello".into(),
        ..Default::default()
    };
    b.send(&a, &d)?;
    {
        let f = fake.lock().unwrap();
        let (from, to, raw) = &f.sent[0];
        assert_eq!(
            (from.as_str(), to.as_slice()),
            ("bob@sonoran.exchange", &["ana@example.org".to_owned()][..])
        );
        assert!(String::from_utf8_lossy(raw).contains("Subject: Hi there"));
        let sent_box = f.box_id("Sent");
        let copy = f.messages.iter().find(|m| m.mailbox == sent_box).unwrap();
        assert_eq!(copy.flags, ["\\Seen"]);
        // Nothing readable reached the server's storage.
        assert!(!copy.file.windows(8).any(|w| w == b"Hi there"));
        let opened = crypto::open_message(&ring, ACCOUNT, &copy.blob, &Fake::stored(copy))?;
        assert!(String::from_utf8_lossy(&opened).contains("Hello"));
        let index = Index::parse(&crypto::open_index(
            &ring,
            ACCOUNT,
            &copy.blob,
            &KeyRef::Service(copy.fv),
            &copy.ek,
            &copy.idx,
        )?)?;
        assert_eq!(index.subject, "Hi there");
        assert!(
            index.envelope.contains("Hi there"),
            "the server's own index, for Open mode"
        );
    }

    // Drafts: sealed and uploaded; discarded here, gone there.
    b.store.save_draft(&Draft {
        id: "d2".into(),
        account: a.id.clone(),
        to: "ana@example.org".into(),
        subject: "Later".into(),
        body: "Not yet".into(),
        ..Default::default()
    })?;
    b.sync_drafts(&a)?;
    let drafts_box = fake.lock().unwrap().box_id("Drafts");
    let uploaded = fake
        .lock()
        .unwrap()
        .messages
        .iter()
        .find(|m| m.mailbox == drafts_box)
        .map(|m| (m.id, m.flags.clone()));
    let (draft_id, flags) = uploaded.expect("the draft was uploaded");
    assert_eq!(flags, ["\\Draft", "\\Seen"]);
    b.discard_draft("d2")?;
    b.sync_drafts(&a)?;
    assert!(fake.lock().unwrap().message(draft_id).is_none());

    // Folders.
    b.create_remote_folder(&a, None, "Receipts")?;
    assert!(b.store.folders(&a.id).iter().any(|f| f.name == "Receipts"));
    b.rename_remote_folder(&a, "Receipts", "Bills")?;
    assert!(fake.lock().unwrap().boxes.iter().any(|f| f.name == "Bills"));
    b.delete_remote_folder(&a, "Bills")?;
    assert!(!fake.lock().unwrap().boxes.iter().any(|f| f.name == "Bills"));

    // A server search: every message's index opened and matched here.
    let found = b.search_server(&a, &Mailbox::Remote("Projects".into()), "budget", 10)?;
    assert_eq!(found.total, 1);

    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn mail_sealed_to_a_key_not_granted_asks_to_sign_in_again_and_old_keys_are_resealed() -> Result<()>
{
    let (k1, p1) = crypto::keypair();
    let (k2, p2) = crypto::keypair();
    let mut fake = Fake::new(p1);
    fake.keys.insert(2, p2);
    let old = fake.deliver("INBOX", &mail("Old", "From before."), 1);
    fake.deliver("INBOX", &mail("New", "After the rotation."), 2);
    let (server, fake) = serve(fake);
    let mut ring = KeyRing::default();
    ring.insert(1, k1);
    let (mut b, a, path) = setup(&server.base, &ring)?;
    let refused = b.sync(&a, Folder::Inbox, 50).unwrap_err();
    assert!(
        refused.downcast_ref::<AccessFailure>().is_some(),
        "{refused:#}"
    );

    // A fresh grant with both keys: everything opens, and what was sealed
    // to the old key is resealed to the new one.
    ring.insert(2, k2);
    if let Some(s) = b.test_secret.as_mut() {
        s.za_keys = ring.to_json().to_string();
    }
    let mut a = a;
    a.zero_access.as_mut().unwrap().version = 2;
    b.store.save_account(&a)?;
    // The server still seals to the old key: nothing to do yet.
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(inbox.len(), 2);
    assert_eq!(fake.lock().unwrap().message(old).unwrap().fv, 1);
    fake.lock().unwrap().version = 2;
    // A few pages each check.
    b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(fake.lock().unwrap().message(old).unwrap().fv, 2);
    // Moved here by an app without the new key, in a mailbox already done:
    // the pass that resealed isn't the last, so it's found.
    let late = fake
        .lock()
        .unwrap()
        .deliver("INBOX", &mail("Late", "Still under key 1."), 1);
    for _ in 0..8 {
        if !fake.lock().unwrap().retired.is_empty() {
            break;
        }
        b.sync(&a, Folder::Inbox, 50)?;
    }
    assert_eq!(fake.lock().unwrap().message(late).unwrap().fv, 2);
    // Pinal Accounts takes the oldest version to keep.
    assert_eq!(fake.lock().unwrap().retired, [2]);
    assert_eq!(saved(&b, &a).zero_access.unwrap().retired, [1]);
    // And it still opens with the new key alone.
    let mut new_only = KeyRing::default();
    new_only.insert(2, zeroize::Zeroizing::new(*ring.private(2)?));
    let f = fake.lock().unwrap();
    let m = f.message(old).unwrap();
    assert!(crypto::open_message(&new_only, ACCOUNT, &m.blob, &Fake::stored(m)).is_ok());
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn zero_access_calendars_and_contacts_are_sealed_here() -> Result<()> {
    let (private, public) = crypto::keypair();
    let mut ring = KeyRing::default();
    ring.insert(1, private);
    let mut fake = Fake::new(public);
    let cal = fake.add_collection("calendar", "Calendar");
    let book = fake.add_collection("addressbook", "Contacts");
    let event = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:ev1\r\nDTSTART:20270101T100000Z\r\nDTEND:20270101T110000Z\r\nSUMMARY:Planning\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    fake.put_object(
        cal,
        "ev1.ics",
        crypto::seal_dav(&public, &KeyRef::Service(1), event.as_bytes())?,
    );
    let todo = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:t1\r\nSUMMARY:Buy stamps\r\nSTATUS:NEEDS-ACTION\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    fake.put_object(
        cal,
        "t1.ics",
        crypto::seal_dav(&public, &KeyRef::Service(1), todo.as_bytes())?,
    );
    let card = "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:c1\r\nFN:Amy Adams\r\nEMAIL:amy@example.org\r\nEND:VCARD\r\n";
    fake.put_object(
        book,
        "c1.vcf",
        crypto::seal_dav(&public, &KeyRef::Service(1), card.as_bytes())?,
    );
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(&server.base, &ring)?;
    let a = {
        // Its server number, learned by listing its mail.
        b.sync(&a, Folder::Inbox, 10)?;
        saved(&b, &a)
    };

    b.connect_pinal_calendar(&a)?;
    let events = b.calendar_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.summary, "Planning");
    assert_eq!(events[0].calendar, format!("za:c{cal}"));

    // A new event: sealed here, stored under a random name.
    let mut e = crate::sync::ical::Event {
        uid: "ev2".into(),
        summary: "Lunch".into(),
        start: 1_800_000_000,
        end: 1_800_003_600,
        ..Default::default()
    };
    e.utc = true;
    let stored = b.save_event(e, None)?;
    {
        let f = fake.lock().unwrap();
        let c = f.collections.iter().find(|c| c.id == cal).unwrap();
        assert_eq!(c.objects.len(), 3);
        let (name, (_, data)) = c
            .objects
            .iter()
            .find(|(n, _)| !matches!(n.as_str(), "ev1.ics" | "t1.ics"))
            .unwrap();
        assert!(!name.contains("ev2"), "names carry nothing readable");
        assert!(!data.windows(5).any(|w| w == b"Lunch"));
        assert!(String::from_utf8_lossy(&crypto::open_dav(&ring, data)?).contains("SUMMARY:Lunch"));
    }
    assert!(stored.href.starts_with(&format!("za:c{cal}/")));
    // Changed elsewhere, then read again: only what changed.
    fake.lock().unwrap().put_object(
        cal,
        "ev1.ics",
        crypto::seal_dav(
            &public,
            &KeyRef::Service(1),
            event.replace("Planning", "Replanning").as_bytes(),
        )?,
    );
    b.sync_calendar()?;
    assert!(
        b.calendar_events()
            .iter()
            .any(|s| s.event.summary == "Replanning")
    );
    b.delete_event("ev2")?;
    assert_eq!(
        fake.lock()
            .unwrap()
            .collections
            .iter()
            .find(|c| c.id == cal)
            .unwrap()
            .objects
            .len(),
        2
    );

    // Tasks: read with the events, done and added sealed.
    assert_eq!(
        b.calendar_tasks()
            .iter()
            .map(|t| t.event.summary.as_str())
            .collect::<Vec<_>>(),
        ["Buy stamps"]
    );
    assert!(b.task_calendar().is_some(), "sealed calendars take tasks");
    b.complete_task("t1", true)?;
    {
        let f = fake.lock().unwrap();
        let c = f.collections.iter().find(|c| c.id == cal).unwrap();
        let opened = crypto::open_dav(&ring, &c.objects["t1.ics"].1)?;
        assert!(String::from_utf8_lossy(&opened).contains("STATUS:COMPLETED"));
    }
    assert_eq!(b.sync_tasks()?, 0);
    assert!(b.sync_completed_tasks()? >= 1);
    let added = b.add_task("Call Amy", 0)?;
    assert!(added.href.starts_with(&format!("za:c{cal}/")));
    assert_eq!(b.sync_tasks()?, 1);
    b.delete_task(&added.event.uid)?;
    assert_eq!(b.sync_tasks()?, 0);

    // Contacts.
    b.connect_pinal_contacts(&a)?;
    let cards = b.contacts();
    assert!(
        cards
            .iter()
            .any(|c| c.name == "Amy Adams" && c.emails == ["amy@example.org"])
    );
    let saved_card = b.save_contact(crate::sync::carddav::Card {
        uid: "c2".into(),
        name: "Cy Chan".into(),
        emails: vec!["cy@example.net".into()],
        ..Default::default()
    })?;
    assert!(saved_card.href.starts_with(&format!("za:c{book}/")));
    {
        let f = fake.lock().unwrap();
        let c = f.collections.iter().find(|c| c.id == book).unwrap();
        assert_eq!(c.objects.len(), 2);
        assert!(
            c.objects
                .values()
                .all(|(_, d)| !d.windows(7).any(|w| w == b"Cy Chan"))
        );
    }
    b.delete_contact("c2")?;
    assert_eq!(
        fake.lock()
            .unwrap()
            .collections
            .iter()
            .find(|c| c.id == book)
            .unwrap()
            .objects
            .len(),
        1
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn apps_on_this_device_read_and_write_sealed_events_over_caldav() -> Result<()> {
    use crate::manage::backend::dav_server::{Doors, Holds};
    use crate::sync::dav_server::{self as dav, http::Gate};
    let (private, public) = crypto::keypair();
    let mut ring = KeyRing::default();
    ring.insert(1, private);
    let mut fake = Fake::new(public);
    let cal = fake.add_collection("calendar", "Calendar");
    let series = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:ev1\r\nDTSTART:20270101T100000Z\r\nDTEND:20270101T110000Z\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nSUMMARY:Standup\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    fake.put_object(
        cal,
        "ev1.ics",
        crypto::seal_dav(&public, &KeyRef::Service(1), series.as_bytes())?,
    );
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(&server.base, &ring)?;
    let a = {
        b.sync(&a, Folder::Inbox, 10)?;
        saved(&b, &a)
    };
    b.connect_pinal_calendar(&a)?;
    let b = Arc::new(b);
    b.set_dav_enabled(true)?;
    let calendar = b
        .dav_offered()
        .into_iter()
        .find(|o| o.holds == Holds::Calendar)
        .expect("the sealed calendar is offered");
    assert!(calendar.sealed);
    b.set_dav_served(&calendar.id, true)?;
    let (app, password) = b.add_dav_app("Thunderbird", false, Vec::new())?;
    let doors = Doors::new(b.clone());
    let ask = |method: &str, path: &str, body: &str| {
        dav::handle(
            &*doors.open(&app.user, &password).unwrap(),
            &dav::Request {
                method: method.into(),
                path: path.into(),
                depth: Some(1),
                body: body.as_bytes().to_vec(),
                ..Default::default()
            },
        )
    };
    let base = format!("/dav/calendars/{}/", calendar.id);
    // Read as it's kept: the series, opened here.
    let query = r#"<c:calendar-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><c:calendar-data/></d:prop><c:filter><c:comp-filter name="VCALENDAR"><c:comp-filter name="VEVENT"/></c:comp-filter></c:filter></c:calendar-query>"#;
    let listed = String::from_utf8(ask("REPORT", &base, query).body).unwrap();
    assert!(listed.contains("SUMMARY:Standup") && listed.contains("RRULE:FREQ=WEEKLY"));
    // An event with a changed occurrence, written by the app: sealed here
    // before it leaves, the occurrence with it.
    let lunch = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Mozilla//EN\r\nBEGIN:VEVENT\r\nUID:tb-1\r\nDTSTART:20270105T120000Z\r\nDTEND:20270105T130000Z\r\nRRULE:FREQ=DAILY;COUNT=3\r\nSUMMARY:Lunch\r\nX-MOZ-GENERATION:1\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:tb-1\r\nRECURRENCE-ID:20270106T120000Z\r\nDTSTART:20270106T123000Z\r\nDTEND:20270106T133000Z\r\nSUMMARY:Late lunch\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let put = ask("PUT", &format!("{base}tb-1.ics"), lunch);
    assert_eq!(put.status, 201, "{}", String::from_utf8_lossy(&put.body));
    let kept = b
        .calendar_events()
        .into_iter()
        .find(|e| e.event.uid == "tb-1")
        .unwrap();
    assert_eq!(kept.overrides.len(), 1);
    assert_eq!(kept.overrides[0].summary, "Late lunch");
    {
        let f = fake.lock().unwrap();
        let c = f.collections.iter().find(|c| c.id == cal).unwrap();
        assert_eq!(c.objects.len(), 2);
        assert!(
            c.objects
                .values()
                .all(|(_, d)| !d.windows(5).any(|w| w == b"Lunch"))
        );
        let opened: Vec<String> = c
            .objects
            .values()
            .map(|(_, d)| String::from_utf8(crypto::open_dav(&ring, d).unwrap()).unwrap())
            .collect();
        assert!(
            opened
                .iter()
                .any(|t| t.contains("SUMMARY:Late lunch") && t.contains("RECURRENCE-ID"))
        );
    }
    let got = ask("GET", &format!("{base}tb-1.ics"), "");
    assert_eq!(got.status, 200);
    let text = String::from_utf8(got.body).unwrap();
    assert!(text.contains("SUMMARY:Lunch") && text.contains("SUMMARY:Late lunch"));
    // Removed by the app: removed at Pinal Mail.
    assert_eq!(ask("DELETE", &format!("{base}tb-1.ics"), "").status, 204);
    assert!(b.calendar_events().iter().all(|e| e.event.uid != "tb-1"));
    assert_eq!(
        fake.lock()
            .unwrap()
            .collections
            .iter()
            .find(|c| c.id == cal)
            .unwrap()
            .objects
            .len(),
        1
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn zero_access_notes_are_kept_sealed_once_turned_on() -> Result<()> {
    use crate::manage::backend::journal::{LOCAL_SOURCE, NoteDraft};
    let (private, public) = crypto::keypair();
    let mut ring = KeyRing::default();
    ring.insert(1, private);
    let mut fake = Fake::new(public);
    let cal = fake.add_collection("calendar", "Calendar");
    let journal = fake.add_collection("calendar", "Journal");
    fake.collections
        .iter_mut()
        .find(|c| c.id == journal)
        .unwrap()
        .components = "VJOURNAL".into();
    let entry = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Other//EN\r\nBEGIN:VJOURNAL\r\nUID:j1\r\nDTSTART;VALUE=DATE:20261201\r\nSUMMARY:Groceries\r\nDESCRIPTION:Milk\r\nX-OTHER-APP:kept\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
    fake.put_object(
        journal,
        "j1.ics",
        crypto::seal_dav(&public, &KeyRef::Service(1), entry.as_bytes())?,
    );
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(&server.base, &ring)?;
    let a = {
        b.sync(&a, Folder::Inbox, 10)?;
        saved(&b, &a)
    };
    b.connect_pinal_calendar(&a)?;
    // The notes calendar holds no events, and isn't where events go.
    assert!(b.calendar_events().is_empty());
    assert_eq!(
        b.default_calendar().map(|c| c.href),
        Some(format!("za:c{cal}"))
    );

    // Off until turned on: no notebooks there.
    assert!(!b.account_notes(""));
    assert_eq!(b.note_account_sources(), [""]);
    assert!(b.notebooks().iter().all(|nb| nb.source == LOCAL_SOURCE));
    assert!(b.create_notebook("", "Ideas").is_err());
    b.sync_notes()?;
    assert!(b.notebooks().iter().all(|nb| nb.source == LOCAL_SOURCE));

    b.set_account_notes("", true)?;
    assert!(b.account_notes(""));
    b.sync_notes()?;
    let book = format!("za:c{journal}");
    let nb = b.notebook(&book).expect("the notes calendar is a notebook");
    assert_eq!(nb.name, "Journal");
    assert!(nb.writable);
    assert!(
        b.notebook(&format!("za:c{cal}")).is_none(),
        "a calendar of events and tasks isn't a notebook"
    );
    let notes = b.user_notes(Some(&book));
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].journal.summary, "Groceries");

    // A new note: sealed here, under a random name.
    let added = b.add_user_note(&NoteDraft {
        title: "Sealed thought".into(),
        body: "secret words".into(),
        notebook: book.clone(),
        ..Default::default()
    })?;
    assert!(added.waiting);
    b.sync_notes()?;
    let added_href = {
        let f = fake.lock().unwrap();
        let c = f.collections.iter().find(|c| c.id == journal).unwrap();
        assert_eq!(c.objects.len(), 2);
        let (name, (_, data)) = c.objects.iter().find(|(n, _)| *n != "j1.ics").unwrap();
        assert!(!name.contains("picacho"), "names carry nothing readable");
        assert!(!data.windows(6).any(|w| w == b"secret"));
        let opened = String::from_utf8(crypto::open_dav(&ring, data)?)?;
        assert!(opened.contains("BEGIN:VJOURNAL") && opened.contains("SUMMARY:Sealed thought"));
        format!("za:c{journal}/{name}")
    };
    let kept = b.user_note(&book, added.uid()).unwrap();
    assert!(!kept.waiting);
    assert_eq!(kept.href, added_href);

    // Changed here and elsewhere at once: the account's stays, and the
    // change made here is kept beside it.
    fake.lock().unwrap().put_object(
        journal,
        "j1.ics",
        crypto::seal_dav(
            &public,
            &KeyRef::Service(1),
            entry.replace("Milk", "Oat milk").as_bytes(),
        )?,
    );
    b.edit_user_note(
        &book,
        "j1",
        &NoteDraft {
            title: "Groceries".into(),
            body: "Milk, eggs".into(),
            ..Default::default()
        },
    )?;
    b.sync_notes()?;
    let notes = b.user_notes(Some(&book));
    assert_eq!(notes.len(), 3);
    assert!(
        notes
            .iter()
            .any(|n| n.uid() == "j1" && n.journal.description == "Oat milk")
    );
    assert!(notes.iter().any(|n| n.journal.description == "Milk, eggs"));
    // An edit is written back with what other apps put in the entry.
    b.edit_user_note(
        &book,
        "j1",
        &NoteDraft {
            title: "Groceries".into(),
            body: "Oat milk, bread".into(),
            ..Default::default()
        },
    )?;
    b.sync_notes()?;
    {
        let f = fake.lock().unwrap();
        let c = f.collections.iter().find(|c| c.id == journal).unwrap();
        assert_eq!(c.objects.len(), 3);
        let opened = String::from_utf8(crypto::open_dav(&ring, &c.objects["j1.ics"].1)?)?;
        assert!(opened.contains("DESCRIPTION:Oat milk\\, bread"));
        assert!(opened.contains("X-OTHER-APP:kept"));
    }

    // Deleted here: deleted there.
    b.delete_user_note(&book, added.uid())?;
    b.sync_notes()?;
    assert_eq!(
        fake.lock()
            .unwrap()
            .collections
            .iter()
            .find(|c| c.id == journal)
            .unwrap()
            .objects
            .len(),
        2
    );

    // Notebooks made, renamed and deleted there, for notes alone.
    let ideas = b.create_notebook("", "Ideas")?;
    assert!(ideas.id.starts_with("za:c"));
    {
        let f = fake.lock().unwrap();
        let c = f.collections.iter().find(|c| c.name == "Ideas").unwrap();
        assert_eq!(c.components, "VJOURNAL");
    }
    b.rename_notebook(&ideas.id, "Better ideas")?;
    assert!(
        fake.lock()
            .unwrap()
            .collections
            .iter()
            .any(|c| c.name == "Better ideas")
    );
    b.sync_notes()?;
    assert_eq!(b.notebook(&ideas.id).unwrap().name, "Better ideas");
    b.delete_notebook(&ideas.id)?;
    assert!(
        !fake
            .lock()
            .unwrap()
            .collections
            .iter()
            .any(|c| c.name == "Better ideas")
    );

    // Off again: the notebooks leave this device, the account keeps them.
    b.set_account_notes("", false)?;
    assert!(!b.account_notes(""));
    assert!(b.notebooks().iter().all(|nb| nb.source == LOCAL_SOURCE));
    assert!(b.store.journal_notes_all(&book).is_empty());
    assert_eq!(
        fake.lock()
            .unwrap()
            .collections
            .iter()
            .find(|c| c.id == journal)
            .unwrap()
            .objects
            .len(),
        2
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn the_mode_and_a_newer_key_version_come_with_each_check() -> Result<()> {
    use crate::sync::za::grant::Mode;
    let (private, public) = crypto::keypair();
    let mut ring = KeyRing::default();
    ring.insert(1, private);
    let mut fake = Fake::new(public);
    fake.deliver("INBOX", &mail("Hello", "Hi."), 1);
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(&server.base, &ring)?;
    b.sync(&a, Folder::Inbox, 10)?;
    assert_eq!(saved(&b, &a).zero_access.unwrap().mode, Mode::Private);
    // Switched in the Privacy tab: the next check says so.
    fake.lock().unwrap().mode = "open".into();
    b.sync(&a, Folder::Inbox, 10)?;
    assert_eq!(saved(&b, &a).zero_access.unwrap().mode, Mode::Open);
    // A new key version this device wasn't granted: sign in again now,
    // before mail sealed to it fails to open.
    fake.lock().unwrap().version = 2;
    let refused = b.sync(&a, Folder::Inbox, 10).unwrap_err();
    assert!(
        refused.downcast_ref::<AccessFailure>().is_some(),
        "{refused:#}"
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn mail_with_attachments_reads_its_text_ahead_from_its_first_chunks() -> Result<()> {
    let (private, public) = crypto::keypair();
    let mut ring = KeyRing::default();
    ring.insert(1, private);
    let mut fake = Fake::new(public);
    let pdf: Vec<u8> = (0..700_000u32)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8)
        .collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(&pdf);
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(76)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect();
    let raw = format!(
        "From: Amy <amy@example.org>\r\nTo: bob@sonoran.exchange\r\nSubject: Minutes\r\nMessage-ID: <minutes@example.org>\r\nDate: Mon, 30 Nov 2026 10:00:00 +0000\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"b1\"\r\n\r\n--b1\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nThe minutes are attached. Caf=C3=A9 at ten.\r\n--b1\r\nContent-Type: application/pdf; name=\"minutes.pdf\"\r\nContent-Disposition: attachment; filename=\"minutes.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--b1--\r\n",
        lines.join("\r\n")
    );
    let id = fake.deliver("INBOX", raw.as_bytes(), 1);
    let (server, fake) = serve(fake);
    let (b, mut a, path) = setup(&server.base, &ring)?;
    a.sync.offline_days = 0;
    b.store.save_account(&a)?;
    let listed = b.sync(&a, Folder::Inbox, 10)?;
    assert!(listed[0].has_attachments);
    // In the background: its text alone, from the chunks it's in.
    assert_eq!(b.download_batch(&a, 10)?, 1);
    let row = b
        .store
        .message(&zero_access::row_id(&a, &format!("e{id}")))?
        .unwrap();
    assert!(row.partial);
    assert_eq!(
        row.body.as_deref().map(str::trim),
        Some("The minutes are attached. Café at ten.")
    );
    assert_eq!(row.attachments()[0].name, "minutes.pdf");
    assert!(!b.store.has_raw(&row.id)?);
    {
        let f = fake.lock().unwrap();
        let (asked, total) = f.ranges[0];
        assert!(asked < total / 4, "{asked} of {total}");
    }
    // Opened: whole, attachment and all.
    let read = b.read(&a, &row)?;
    assert!(!read.partial);
    assert!(b.store.has_raw(&row.id)?);
    assert_eq!(b.attachment(&a, &read, read.attachments()[0].part)?, pdf);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// The folder key records at the fake, opened with `ring`'s service keys:
/// (folder, version) of each that checks out (its pub and MAC).
fn checked_records(f: &Fake, ring: &KeyRing) -> Vec<(String, u64)> {
    f.records
        .iter()
        .filter(|r| {
            matches!(
                crypto::check_record(ring, &r.folder, r.version, &r.record),
                crypto::RecordCheck::Opened { verified: true, .. }
            )
        })
        .map(|r| (r.folder.clone(), r.version))
        .collect()
}

/// A folder key opened from its record at the fake (a test's view).
fn folder_private(
    f: &Fake,
    ring: &KeyRing,
    folder: &str,
    version: u64,
) -> zeroize::Zeroizing<[u8; 32]> {
    let r = f
        .records
        .iter()
        .find(|r| r.folder == folder && r.version == version)
        .unwrap();
    match crypto::check_record(ring, folder, version, &r.record) {
        crypto::RecordCheck::Opened { private, .. } => private,
        _ => panic!("{folder}.{version} doesn't open"),
    }
}

#[test]
fn folder_keys_are_made_sealed_to_opened_and_followed() -> Result<()> {
    let (private, public) = crypto::keypair();
    let mut ring = KeyRing::default();
    ring.insert(1, private);
    let mut fake = Fake::new(public);
    fake.folder_keys = true;
    let before = fake.deliver("INBOX", &mail("Before", "Sealed to the service key."), 1);
    let cal = fake.add_collection("calendar", "Calendar");
    let (inbox, sent, trash, projects) = (
        fake.box_id("INBOX"),
        fake.box_id("Sent"),
        fake.box_id("Trash"),
        fake.box_id("Projects"),
    );
    // A record for Trash that wasn't made with this account's key (its pub
    // isn't its sealed key's), which the server took (it can't tell).
    {
        let (made, _) = crypto::make_record(&ring, 1, &format!("m{trash}"), 1, 1)?;
        let mut forged = made.clone();
        forged["pub"] = json!(crypto::b64(&crypto::keypair().1));
        let pubkey: [u8; 32] = crypto::unb64(forged["pub"].as_str().unwrap())?
            .try_into()
            .unwrap();
        fake.records.push(FakeRecord {
            folder: format!("m{trash}"),
            version: 1,
            record: forged,
            proven: Some(1),
            public: pubkey,
        });
    }
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(&server.base, &ring)?;

    // The first check makes folder keys for mailboxes sealed to the service
    // key (a few at a time), each registered with a proof.
    let listed = b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(listed[0].subject, "Before");
    let made = checked_records(&fake.lock().unwrap(), &ring);
    assert_eq!(made.len(), zero_access::MAKE_PER_CHECK, "{made:?}");
    assert!(made.contains(&(format!("m{inbox}"), 1)));
    // The next makes the rest, and a new version for Trash's forged record.
    b.sync(&a, Folder::Inbox, 50)?;
    let made = checked_records(&fake.lock().unwrap(), &ring);
    for m in [inbox, sent, trash, projects] {
        assert!(
            made.iter().any(|(f, _)| *f == format!("m{m}")),
            "m{m}: {made:?}"
        );
    }
    assert!(made.contains(&(format!("m{trash}"), 2)), "{made:?}");
    assert_eq!(fake.lock().unwrap().seal_to(&format!("m{trash}")).1, 2);

    // Mail arriving now is sealed to the inbox's folder key, and opens here.
    let after =
        fake.lock()
            .unwrap()
            .deliver("INBOX", &mail("After", "Sealed to the inbox's key."), 1);
    assert_eq!(
        fake.lock()
            .unwrap()
            .message(after)
            .unwrap()
            .folder
            .as_deref(),
        Some(format!("m{inbox}").as_str())
    );
    let listed = b.sync(&a, Folder::Inbox, 50)?;
    let row = listed
        .iter()
        .find(|m| m.subject == "After")
        .unwrap()
        .clone();
    assert_eq!(
        b.read(&a, &row)?.body.as_deref().map(str::trim),
        Some("Sealed to the inbox's key.")
    );
    // Another device (nothing opened yet) lists the records to open it.
    {
        let (b2, a2, path2) = setup(&server.base, &ring)?;
        let listed = b2.sync(&a2, Folder::Inbox, 50)?;
        let row = listed
            .iter()
            .find(|m| m.subject == "After")
            .unwrap()
            .clone();
        assert!(!row.subject.is_empty());
        assert_eq!(
            b2.read(&a2, &row)?.body.as_deref().map(str::trim),
            Some("Sealed to the inbox's key.")
        );
        let _ = crate::sys::fs::remove_dir_all(path2);
    }

    // Moved to Projects: the server asks for a reseal to Projects' key.
    b.change_many(
        &a,
        std::slice::from_ref(&row),
        Change::MoveTo("Projects".into()),
    )?;
    {
        let f = fake.lock().unwrap();
        let m = f.message(after).unwrap();
        let (folder, fv, _) = f.seal_to(&format!("m{projects}"));
        assert_eq!(
            (m.mailbox, m.folder.clone(), m.fv),
            (projects, folder.clone(), fv)
        );
        let mut keys = KeyRing::default();
        keys.insert_folder(
            folder.as_deref().unwrap(),
            fv,
            folder_private(&f, &ring, folder.as_deref().unwrap(), fv),
        );
        assert!(crypto::open_message(&keys, ACCOUNT, &m.blob, &Fake::stored(m)).is_ok());
    }
    let row = b.store.za_row(&row.id)?.unwrap();
    assert_eq!(row.folder, format!("m{projects}"));
    // Still opens here once moved (its source downloaded again).
    let moved = b.store.message(&row.id)?.unwrap();
    let raw = b.download_za(&a, &moved)?;
    assert!(String::from_utf8_lossy(&raw).contains("Sealed to the inbox's key."));

    // A Sent copy is sealed here to Sent's folder key.
    b.send(
        &a,
        &Draft {
            id: "d1".into(),
            account: a.id.clone(),
            to: "ana@example.org".into(),
            subject: "Folder keyed copy".into(),
            body: "Hello".into(),
            ..Default::default()
        },
    )?;
    {
        let f = fake.lock().unwrap();
        let copy = f.messages.iter().find(|m| m.mailbox == sent).unwrap();
        assert_eq!(copy.folder, f.seal_to(&format!("m{sent}")).0);
        assert!(copy.folder.is_some());
        assert_eq!(&Fake::stored(copy)[..4], b"PZM2");
    }
    // The message from before stays sealed to the service key, and opens.
    assert!(
        fake.lock()
            .unwrap()
            .message(before)
            .unwrap()
            .folder
            .is_none()
    );

    // Calendars: the calendar gets a folder key, and new events go to it.
    let a = saved(&b, &a);
    b.connect_pinal_calendar(&a)?;
    assert!(
        checked_records(&fake.lock().unwrap(), &ring)
            .iter()
            .any(|(f, _)| *f == format!("c{cal}"))
    );
    let mut e = crate::sync::ical::Event {
        uid: "fk".into(),
        summary: "Keyed".into(),
        start: 1_800_000_000,
        end: 1_800_003_600,
        ..Default::default()
    };
    e.utc = true;
    b.save_event(e, None)?;
    {
        let f = fake.lock().unwrap();
        let c = f.collections.iter().find(|c| c.id == cal).unwrap();
        let (_, data) = c.objects.values().next().unwrap();
        assert_eq!(crypto::dav_key(data)?, KeyRef::Folder(format!("c{cal}"), 1));
        let mut keys = KeyRing::default();
        keys.insert_folder(
            &format!("c{cal}"),
            1,
            folder_private(&f, &ring, &format!("c{cal}"), 1),
        );
        assert!(String::from_utf8_lossy(&crypto::open_dav(&keys, data)?).contains("SUMMARY:Keyed"));
    }
    b.sync_calendar()?;
    assert!(
        b.calendar_events()
            .iter()
            .any(|s| s.event.summary == "Keyed")
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn a_rotation_reseals_what_folder_keys_made_under_the_old_key_hold() -> Result<()> {
    let (k1, p1) = crypto::keypair();
    let (k2, p2) = crypto::keypair();
    let mut fake = Fake::new(p1);
    fake.keys.insert(2, p2);
    fake.folder_keys = true;
    let (server, fake) = serve(fake);
    let mut ring = KeyRing::default();
    ring.insert(1, k1);
    let (mut b, a, path) = setup(&server.base, &ring)?;
    // Folder keys made under key 1, and mail sealed to the inbox's.
    b.sync(&a, Folder::Inbox, 50)?;
    let old = fake
        .lock()
        .unwrap()
        .deliver("INBOX", &mail("Old", "Under key 1."), 1);
    let inbox = fake.lock().unwrap().box_id("INBOX");
    assert_eq!(
        fake.lock().unwrap().message(old).unwrap().folder,
        Some(format!("m{inbox}"))
    );
    // The rotation: key 2, granted; the server seals to it (no folder key
    // made under it yet).
    fake.lock().unwrap().version = 2;
    ring.insert(2, k2);
    if let Some(s) = b.test_secret.as_mut() {
        s.za_keys = ring.to_json().to_string();
    }
    let mut a = a;
    a.zero_access.as_mut().unwrap().version = 2;
    b.store.save_account(&a)?;
    for _ in 0..8 {
        // As saved after each check (what it retired), as the window passes it.
        b.sync(&saved(&b, &a), Folder::Inbox, 50)?;
    }
    let f = fake.lock().unwrap();
    // New folder keys under key 2, and the old message resealed to one.
    let m = f.message(old).unwrap();
    let (folder, fv, _) = f.seal_to(&format!("m{inbox}"));
    assert!(
        folder.is_some()
            && f.records
                .iter()
                .any(|r| r.folder == format!("m{inbox}") && r.version == fv && r.proven == Some(2))
    );
    assert_eq!((m.folder.clone(), m.fv), (folder.clone(), fv));
    // Nothing needs key 1 any more: retired, and the message opens without it.
    assert_eq!(f.retired, [2]);
    let mut only2 = KeyRing::default();
    only2.insert(2, zeroize::Zeroizing::new(*ring.private(2)?));
    let fk = folder_private(&f, &only2, folder.as_deref().unwrap(), fv);
    only2.insert_folder(folder.as_deref().unwrap(), fv, fk);
    assert!(crypto::open_message(&only2, ACCOUNT, &m.blob, &Fake::stored(m)).is_ok());
    drop(f);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn keys_not_granted_ask_to_sign_in_again_for_folder_keys_and_calendars_too() -> Result<()> {
    let (k1, p1) = crypto::keypair();
    let (k2, p2) = crypto::keypair();
    let mut fake = Fake::new(p1);
    fake.keys.insert(2, p2);
    // A folder key for the inbox made under key 2 (another device, granted
    // it), and mail sealed to it; this device holds key 1 alone.
    let mut newer = KeyRing::default();
    newer.insert(2, k2);
    let inbox = fake.box_id("INBOX");
    let (record, folder_key) = crypto::make_record(&newer, 2, &format!("m{inbox}"), 1, 1)?;
    fake.records.push(FakeRecord {
        folder: format!("m{inbox}"),
        version: 1,
        record,
        proven: Some(2),
        public: crypto::public_of(&folder_key)?,
    });
    fake.version = 2;
    fake.folder_keys = true;
    fake.deliver("INBOX", &mail("Keyed", "Under key 2's folder key."), 2);
    fake.version = 1;
    let cal = fake.add_collection("calendar", "Calendar");
    fake.put_object(
        cal,
        "e.ics",
        crypto::seal_dav(
            &p2,
            &KeyRef::Service(2),
            b"BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:e\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        )?,
    );
    let (server, _fake) = serve(fake);
    let mut ring = KeyRing::default();
    ring.insert(1, k1);
    let (b, a, path) = setup(&server.base, &ring)?;
    let refused = b.sync(&a, Folder::Inbox, 50).unwrap_err();
    assert!(
        refused.downcast_ref::<AccessFailure>().is_some(),
        "{refused:#}"
    );
    let a = saved(&b, &a);
    let refused = b.connect_pinal_calendar(&a).unwrap_err();
    assert!(
        refused.downcast_ref::<AccessFailure>().is_some(),
        "{refused:#}"
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}
