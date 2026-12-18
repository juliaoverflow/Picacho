//! ActiveSync on the EWS fake (`ews/tests.rs`): the same folders and
//! messages, spoken to in WBXML as MS-ASCMD describes, signed in with
//! NTLMv2 as EWS is. A server that wants its policy accepted answers 449
//! until it is. Manage's tests (`manage/activesync_tests.rs`) use it too.
use super::wbxml::{Element as E, Tag};
use super::*;
use crate::sync::ews::tests::{Fake, FakeFolder, FakeItem, serve};
use crate::sync::rest::test_server::{FullAnswer, Request};
use base64::Engine as _;
use std::sync::Arc;

/// What a message looked like when a folder's key last listed it.
type Seen = HashMap<String, Marks>;
/// Read, flagged, categories.
type Marks = (bool, bool, Vec<String>);

#[derive(Debug, Default)]
pub(crate) struct EasFake {
    /// The versions OPTIONS offers ("" for the default).
    pub versions: String,
    /// A policy must be accepted first: the key it gives.
    pub policy: Option<String>,
    /// Whether the policy asks for a device password.
    pub demands: bool,
    /// The acknowledgments received (their Status).
    pub acknowledged: Vec<String>,
    /// The key the policy was accepted with, once it was.
    pub accepted: Option<String>,
    pub folder_key: u32,
    /// The folders as the device was last told: id, (name, parent, type).
    pub told: HashMap<String, (String, String, u8)>,
    /// Each folder's key, and what it listed.
    pub keys: HashMap<String, (u32, Seen)>,
    /// Commands, in order.
    pub commands: Vec<String>,
    /// Pings answered with news before they answer with none.
    pub news: u32,
    /// Device ids seen.
    pub devices: Vec<String>,
}

fn answer(e: &E) -> FullAnswer {
    (200, WBXML.into(), wbxml::encode(e), Vec::new())
}
fn status(tag: Tag, code: u32) -> E {
    E::text(tag, code.to_string())
}

impl Fake {
    fn eas_folders(&self) -> Vec<(String, String, String, u8)> {
        let root = self
            .folders
            .iter()
            .find(|f| f.distinguished.as_deref() == Some("msgfolderroot"))
            .map(|f| f.id.clone())
            .unwrap_or_default();
        self.folders
            .iter()
            .filter(|f| f.id != root)
            .map(|f| {
                let kind = match (f.distinguished.as_deref(), f.class.as_str()) {
                    (Some("inbox"), _) => 2,
                    (Some("drafts"), _) => 3,
                    (Some("deleteditems"), _) => 4,
                    (Some("sentitems"), _) => 5,
                    (Some("outbox"), _) => 6,
                    (_, "IPF.Appointment") => 8,
                    (_, "IPF.Contact") => 9,
                    (_, "IPF.Task") => 7,
                    _ => 12,
                };
                let parent = if f.parent == root {
                    "0".to_owned()
                } else {
                    f.parent.clone()
                };
                (f.id.clone(), f.name.clone(), parent, kind)
            })
            .collect()
    }
    fn new_id(&mut self, prefix: &str) -> String {
        self.next += 1;
        format!("{prefix}{}:{}", self.next, self.next * 7)
    }
    fn folder_of(&self, distinguished: &str) -> String {
        self.folders
            .iter()
            .find(|f| f.distinguished.as_deref() == Some(distinguished))
            .map(|f| f.id.clone())
            .unwrap_or_default()
    }

    /// Answers an ActiveSync request (signed in already).
    pub(crate) fn respond_eas(&mut self, r: &Request) -> FullAnswer {
        if r.method == "OPTIONS" {
            let versions = if self.eas.versions.is_empty() {
                "2.5,12.0,12.1,14.0,14.1,16.0,16.1".to_owned()
            } else {
                self.eas.versions.clone()
            };
            return (
                200,
                "text/plain".into(),
                Vec::new(),
                vec![
                    ("MS-ASProtocolVersions".into(), versions),
                    ("MS-ASProtocolCommands".into(), "Sync,FolderSync".into()),
                ],
            );
        }
        let query: HashMap<String, String> = url::Url::parse(&format!("http://x{}", r.path))
            .map(|u| u.query_pairs().into_owned().collect())
            .unwrap_or_default();
        let cmd = query.get("Cmd").cloned().unwrap_or_default();
        let device = query.get("DeviceId").cloned().unwrap_or_default();
        if !self.eas.devices.contains(&device) {
            self.eas.devices.push(device);
        }
        self.eas.commands.push(cmd.clone());
        let accepted = self
            .eas
            .accepted
            .as_ref()
            .is_some_and(|k| r.header("x-ms-policykey") == k);
        if cmd != "Provision" && self.eas.policy.is_some() && !accepted {
            return (449, "text/plain".into(), Vec::new(), Vec::new());
        }
        if cmd == "SendMail" && r.content_type.starts_with("message/rfc822") {
            self.sent.push((r.body.clone(), None));
            return (200, WBXML.into(), Vec::new(), Vec::new());
        }
        let Ok(request) = wbxml::decode(&r.body) else {
            return (400, "text/plain".into(), Vec::new(), Vec::new());
        };
        match cmd.as_str() {
            "Provision" => self.eas_provision(&request),
            "FolderSync" => self.eas_folder_sync(&request),
            "FolderCreate" | "FolderUpdate" | "FolderDelete" => {
                self.eas_folder_change(&cmd, &request)
            }
            "Sync" => self.eas_sync(&request),
            "ItemOperations" => self.eas_item_operations(&request),
            "MoveItems" => self.eas_move(&request),
            "SendMail" => {
                let mime = request
                    .child(compose::MIME)
                    .map(|m| m.data.clone())
                    .unwrap_or_default();
                self.sent.push((mime, None));
                (200, WBXML.into(), Vec::new(), Vec::new())
            }
            "Ping" => {
                let news = self.eas.news > 0;
                self.eas.news = self.eas.news.saturating_sub(1);
                answer(&E::new(ping::PING).with(status(ping::STATUS, if news { 2 } else { 1 })))
            }
            "GetItemEstimate" => {
                let c = request.at(&[estimate::COLLECTIONS, estimate::COLLECTION]);
                let id = c
                    .map(|c| c.text_of(estimate::COLLECTION_ID))
                    .unwrap_or_default();
                let count = self.eas_changes(&id).0.len();
                answer(
                    &E::new(estimate::GET_ITEM_ESTIMATE)
                        .with(status(estimate::STATUS, 1))
                        .with(
                            E::new(estimate::RESPONSE)
                                .with(status(estimate::STATUS, 1))
                                .with(
                                    E::new(estimate::COLLECTION)
                                        .with(E::text(estimate::COLLECTION_ID, &id))
                                        .with(E::text(estimate::ESTIMATE, count.to_string())),
                                ),
                        ),
                )
            }
            _ => (501, "text/plain".into(), Vec::new(), Vec::new()),
        }
    }

    fn eas_provision(&mut self, request: &E) -> FullAnswer {
        let policy = request.at(&[provision::POLICIES, provision::POLICY]);
        let key = policy
            .map(|p| p.text_of(provision::POLICY_KEY))
            .unwrap_or_default();
        let mut reply =
            E::new(provision::POLICY).with(E::text(provision::POLICY_TYPE, POLICY_TYPE));
        if key.is_empty() {
            let Some(_) = &self.eas.policy else {
                reply = reply.with(status(provision::STATUS, 2));
                return answer(
                    &E::new(provision::PROVISION)
                        .with(status(provision::STATUS, 1))
                        .with(E::new(provision::POLICIES).with(reply)),
                );
            };
            reply = reply
                .with(status(provision::STATUS, 1))
                .with(E::text(provision::POLICY_KEY, "TEMPORARY"))
                .with(
                    E::new(provision::DATA).with(E::new(provision::EAS_PROVISION_DOC).with(
                        E::text(
                            provision::DEVICE_PASSWORD_ENABLED,
                            if self.eas.demands { "1" } else { "0" },
                        ),
                    )),
                );
        } else {
            let applied = policy
                .map(|p| p.text_of(provision::STATUS))
                .unwrap_or_default();
            self.eas.acknowledged.push(applied);
            let final_key = self.eas.policy.clone().unwrap_or_default();
            self.eas.accepted = Some(final_key.clone());
            reply = reply
                .with(status(provision::STATUS, 1))
                .with(E::text(provision::POLICY_KEY, final_key));
        }
        answer(
            &E::new(provision::PROVISION)
                .with(status(provision::STATUS, 1))
                .with(E::new(provision::POLICIES).with(reply)),
        )
    }

    fn eas_folder_sync(&mut self, request: &E) -> FullAnswer {
        let key = request.text_of(folders::SYNC_KEY);
        if key == "0" {
            self.eas.told.clear();
        } else if key != self.eas.folder_key.to_string() {
            return answer(&E::new(folders::FOLDER_SYNC).with(status(folders::STATUS, 9)));
        }
        let now = self.eas_folders();
        let mut changes = Vec::new();
        for (id, name, parent, kind) in &now {
            let entry = (name.clone(), parent.clone(), *kind);
            match self.eas.told.get(id) {
                Some(told) if *told == entry => {}
                known => {
                    let tag = if known.is_some() {
                        folders::UPDATE
                    } else {
                        folders::ADD
                    };
                    changes.push(
                        E::new(tag)
                            .with(E::text(folders::SERVER_ID, id))
                            .with(E::text(folders::PARENT_ID, parent))
                            .with(E::text(folders::DISPLAY_NAME, name))
                            .with(E::text(folders::TYPE, kind.to_string())),
                    );
                    self.eas.told.insert(id.clone(), entry);
                }
            }
        }
        let gone: Vec<String> = self
            .eas
            .told
            .keys()
            .filter(|id| !now.iter().any(|(i, ..)| i == *id))
            .cloned()
            .collect();
        for id in gone {
            self.eas.told.remove(&id);
            changes.push(E::new(folders::DELETE).with(E::text(folders::SERVER_ID, id)));
        }
        self.eas.folder_key += 1;
        answer(
            &E::new(folders::FOLDER_SYNC)
                .with(status(folders::STATUS, 1))
                .with(E::text(folders::SYNC_KEY, self.eas.folder_key.to_string()))
                .with(E::new(folders::CHANGES).with_all(changes)),
        )
    }

    fn eas_folder_change(&mut self, cmd: &str, request: &E) -> FullAnswer {
        let root_tag = request.tag;
        if request.text_of(folders::SYNC_KEY) != self.eas.folder_key.to_string() {
            return answer(&E::new(root_tag).with(status(folders::STATUS, 9)));
        }
        let root = self.folder_of("msgfolderroot");
        let parent = match request.text_of(folders::PARENT_ID).as_str() {
            "0" => root.clone(),
            p => p.to_owned(),
        };
        let mut reply = E::new(root_tag).with(status(folders::STATUS, 1));
        match cmd {
            "FolderCreate" => {
                let name = request.text_of(folders::DISPLAY_NAME);
                if self
                    .folders
                    .iter()
                    .any(|f| f.parent == parent && f.name == name)
                {
                    return answer(&E::new(root_tag).with(status(folders::STATUS, 2)));
                }
                let id = self.new_id("F");
                self.folders.push(FakeFolder {
                    id: id.clone(),
                    name: name.clone(),
                    parent: parent.clone(),
                    distinguished: None,
                    class: "IPF.Note".into(),
                });
                let told_parent = if parent == root {
                    "0".to_owned()
                } else {
                    parent
                };
                self.eas.told.insert(id.clone(), (name, told_parent, 12));
                reply = reply.with(E::text(folders::SERVER_ID, id));
            }
            "FolderUpdate" => {
                let id = request.text_of(folders::SERVER_ID);
                let name = request.text_of(folders::DISPLAY_NAME);
                let Some(f) = self.folders.iter_mut().find(|f| f.id == id) else {
                    return answer(&E::new(root_tag).with(status(folders::STATUS, 4)));
                };
                f.name = name.clone();
                if let Some(told) = self.eas.told.get_mut(&id) {
                    told.0 = name;
                }
            }
            _ => {
                let id = request.text_of(folders::SERVER_ID);
                if !self.folders.iter().any(|f| f.id == id) {
                    return answer(&E::new(root_tag).with(status(folders::STATUS, 4)));
                }
                self.folders.retain(|f| f.id != id && f.parent != id);
                self.items.retain(|i| i.folder != id);
                self.eas.told.remove(&id);
            }
        }
        self.eas.folder_key += 1;
        answer(&reply.with(E::text(folders::SYNC_KEY, self.eas.folder_key.to_string())))
    }

    /// What changed in folder `id` since its key last listed it: messages
    /// added or changed (by id), and gone.
    fn eas_changes(&self, id: &str) -> (Vec<String>, Vec<String>) {
        let seen = self
            .eas
            .keys
            .get(id)
            .map(|(_, s)| s.clone())
            .unwrap_or_default();
        let mut items: Vec<&FakeItem> = self.items.iter().filter(|i| i.folder == id).collect();
        items.sort_by_key(|i| std::cmp::Reverse(i.received));
        let changed = items
            .iter()
            .filter(|i| seen.get(&i.id) != Some(&(i.read, i.flagged, i.categories.clone())))
            .map(|i| i.id.clone())
            .collect();
        let gone = seen
            .keys()
            .filter(|s| !items.iter().any(|i| i.id == **s))
            .cloned()
            .collect();
        (changed, gone)
    }

    fn eas_item_data(i: &FakeItem) -> E {
        let date = chrono::DateTime::from_timestamp(i.received, 0)
            .unwrap()
            .format("%Y-%m-%dT%H:%M:%S.000Z")
            .to_string();
        let mut flag = E::new(email::FLAG);
        if i.flagged {
            flag = flag
                .with(E::text(email::FLAG_STATUS, "2"))
                .with(E::text(email::FLAG_TYPE, "Flag for follow up"));
        }
        E::new(airsync::APPLICATION_DATA)
            .with(E::text(email::TO, "\"QA\" <qa@corp.example>"))
            .with(E::text(email::FROM, "\"Bo Berg\" <bo@example.se>"))
            .with(E::text(email::SUBJECT, &i.subject))
            .with(E::text(email::DATE_RECEIVED, date))
            .with(E::text(email::DISPLAY_TO, "QA"))
            .with(E::text(email::IMPORTANCE, "1"))
            .with(E::text(email::READ, if i.read { "1" } else { "0" }))
            .with(
                E::new(base::BODY)
                    .with(E::text(base::TYPE, "1"))
                    .with(E::text(base::ESTIMATED_DATA_SIZE, i.mime.len().to_string()))
                    .with(E::text(base::TRUNCATED, "1"))
                    .with(E::text(base::DATA, format!("About {}.", i.subject))),
            )
            .with(E::text(email::MESSAGE_CLASS, "IPM.Note"))
            .with(flag)
            .with(
                E::new(email::CATEGORIES)
                    .with_all(i.categories.iter().map(|c| E::text(email::CATEGORY, c))),
            )
            .with(E::opaque(
                email2::CONVERSATION_ID,
                i.subject.as_bytes().to_vec(),
            ))
    }

    fn eas_sync(&mut self, request: &E) -> FullAnswer {
        let Some(c) = request.at(&[airsync::COLLECTIONS, airsync::COLLECTION]) else {
            return answer(&E::new(airsync::SYNC).with(status(airsync::STATUS, 4)));
        };
        let id = c.text_of(airsync::COLLECTION_ID);
        let key = c.text_of(airsync::SYNC_KEY);
        let mut out = E::new(airsync::COLLECTION);
        if key == "0" {
            self.eas.keys.insert(id.clone(), (1, HashMap::new()));
            return answer(
                &E::new(airsync::SYNC).with(
                    E::new(airsync::COLLECTIONS).with(
                        out.with(E::text(airsync::SYNC_KEY, "1"))
                            .with(E::text(airsync::COLLECTION_ID, &id))
                            .with(status(airsync::STATUS, 1)),
                    ),
                ),
            );
        }
        let current = self.eas.keys.get(&id).map(|(k, _)| *k);
        if current.map(|k| k.to_string()) != Some(key) {
            return answer(
                &E::new(airsync::SYNC).with(
                    E::new(airsync::COLLECTIONS).with(
                        out.with(E::text(airsync::SYNC_KEY, "0"))
                            .with(E::text(airsync::COLLECTION_ID, &id))
                            .with(status(airsync::STATUS, 3)),
                    ),
                ),
            );
        }
        // The device's changes.
        let to_trash = c.number_of(airsync::DELETES_AS_MOVES) != Some(0);
        let trash = self.folder_of("deleteditems");
        let mut responses = Vec::new();
        for command in c
            .child(airsync::COMMANDS)
            .into_iter()
            .flat_map(|c| c.children.iter())
        {
            let item_id = command.text_of(airsync::SERVER_ID);
            let Some(pos) = self
                .items
                .iter()
                .position(|i| i.id == item_id && i.folder == id)
            else {
                responses.push(
                    E::new(command.tag)
                        .with(E::text(airsync::SERVER_ID, &item_id))
                        .with(status(airsync::STATUS, 8)),
                );
                continue;
            };
            if command.tag == airsync::DELETE {
                if to_trash && id != trash {
                    self.items[pos].folder = trash.clone();
                } else {
                    self.items.remove(pos);
                }
                if let Some((_, seen)) = self.eas.keys.get_mut(&id) {
                    seen.remove(&item_id);
                }
                continue;
            }
            let Some(data) = command.child(airsync::APPLICATION_DATA) else {
                continue;
            };
            let item = &mut self.items[pos];
            if let Some(read) = data.number_of(email::READ) {
                item.read = read == 1;
            }
            if let Some(flag) = data.child(email::FLAG) {
                item.flagged = flag.number_of(email::FLAG_STATUS) == Some(2);
            }
            if let Some(categories) = data.child(email::CATEGORIES) {
                item.categories = categories
                    .children(email::CATEGORY)
                    .map(E::string)
                    .collect();
            }
            // What the device changed, it knows.
            let state = (item.read, item.flagged, item.categories.clone());
            if let Some((_, seen)) = self.eas.keys.get_mut(&id) {
                seen.insert(item_id.clone(), state);
            }
        }
        let mut more = false;
        let mut commands = Vec::new();
        if c.number_of(airsync::GET_CHANGES) != Some(0) {
            let window = c.number_of(airsync::WINDOW_SIZE).unwrap_or(100) as usize;
            let (changed, gone) = self.eas_changes(&id);
            let seen = self
                .eas
                .keys
                .get(&id)
                .map(|(_, s)| s.clone())
                .unwrap_or_default();
            more = changed.len() + gone.len() > window;
            let mut news: Vec<(String, Marks)> = Vec::new();
            for item_id in changed.iter().take(window) {
                let i = self.item(item_id).unwrap();
                let tag = if seen.contains_key(item_id) {
                    airsync::CHANGE
                } else {
                    airsync::ADD
                };
                let data = if tag == airsync::ADD {
                    Self::eas_item_data(i)
                } else {
                    let mut flag = E::new(email::FLAG);
                    if i.flagged {
                        flag = flag.with(E::text(email::FLAG_STATUS, "2"));
                    }
                    E::new(airsync::APPLICATION_DATA)
                        .with(E::text(email::READ, if i.read { "1" } else { "0" }))
                        .with(flag)
                        .with(
                            E::new(email::CATEGORIES)
                                .with_all(i.categories.iter().map(|c| E::text(email::CATEGORY, c))),
                        )
                };
                commands.push(
                    E::new(tag)
                        .with(E::text(airsync::SERVER_ID, item_id))
                        .with(data),
                );
                news.push((item_id.clone(), (i.read, i.flagged, i.categories.clone())));
            }
            let room = window.saturating_sub(news.len());
            let deleted: Vec<String> = gone.into_iter().take(room).collect();
            for item_id in &deleted {
                commands.push(E::new(airsync::DELETE).with(E::text(airsync::SERVER_ID, item_id)));
            }
            if let Some((_, seen)) = self.eas.keys.get_mut(&id) {
                for (item_id, state) in news {
                    seen.insert(item_id, state);
                }
                for item_id in deleted {
                    seen.remove(&item_id);
                }
            }
        }
        let next = current.unwrap_or(0) + 1;
        if let Some((k, _)) = self.eas.keys.get_mut(&id) {
            *k = next;
        }
        out = out
            .with(E::text(airsync::SYNC_KEY, next.to_string()))
            .with(E::text(airsync::COLLECTION_ID, &id))
            .with(status(airsync::STATUS, 1));
        if !commands.is_empty() {
            out = out.with(E::new(airsync::COMMANDS).with_all(commands));
        }
        if !responses.is_empty() {
            out = out.with(E::new(airsync::RESPONSES).with_all(responses));
        }
        if more {
            out = out.with(E::new(airsync::MORE_AVAILABLE));
        }
        answer(&E::new(airsync::SYNC).with(E::new(airsync::COLLECTIONS).with(out)))
    }

    fn eas_item_operations(&mut self, request: &E) -> FullAnswer {
        let mut response = E::new(items::RESPONSE);
        for op in &request.children {
            if op.tag == items::EMPTY_FOLDER_CONTENTS {
                let id = op.text_of(airsync::COLLECTION_ID);
                let done = id == self.folder_of("deleteditems");
                if done {
                    self.items.retain(|i| i.folder != id);
                }
                response = response.with(
                    E::new(items::EMPTY_FOLDER_CONTENTS)
                        .with(status(items::STATUS, if done { 1 } else { 3 }))
                        .with(E::text(airsync::COLLECTION_ID, id)),
                );
                continue;
            }
            if op.tag != items::FETCH {
                continue;
            }
            let reference = op.text_of(base::FILE_REFERENCE);
            if !reference.is_empty() {
                self.attachment_reads += 1;
                let (item_id, index) = reference.rsplit_once('|').unwrap_or_default();
                let leaf = self.item(item_id).and_then(|i| {
                    crate::sync::apart::fake::leaves(&i.mime)
                        .into_iter()
                        .find(|l| l.index.to_string() == index)
                });
                response = response.with(match leaf {
                    Some(l) => E::new(items::FETCH)
                        .with(status(items::STATUS, 1))
                        .with(E::text(base::FILE_REFERENCE, &reference))
                        .with(E::new(items::PROPERTIES).with(E::text(
                            items::DATA,
                            base64::engine::general_purpose::STANDARD.encode(&l.bytes),
                        ))),
                    None => E::new(items::FETCH).with(status(items::STATUS, 6)),
                });
                continue;
            }
            let folder = op.text_of(airsync::COLLECTION_ID);
            let item_id = op.text_of(airsync::SERVER_ID);
            let kind = op
                .at(&[items::OPTIONS, base::BODY_PREFERENCE])
                .and_then(|p| p.number_of(base::TYPE))
                .unwrap_or(1);
            let Some(i) = self
                .items
                .iter()
                .find(|i| i.id == item_id && i.folder == folder)
            else {
                response = response.with(
                    E::new(items::FETCH)
                        .with(status(items::STATUS, 6))
                        .with(E::text(airsync::SERVER_ID, item_id)),
                );
                continue;
            };
            let mut properties = E::new(items::PROPERTIES);
            if kind == 4 {
                self.raws += 1;
                properties = properties.with(
                    E::new(base::BODY)
                        .with(E::text(base::TYPE, "4"))
                        .with(E::text(base::DATA, &i.mime)),
                );
            } else {
                let leaves = crate::sync::apart::fake::leaves(&i.mime);
                let html = leaves
                    .iter()
                    .find(|l| !l.file && l.mime == "text/html")
                    .map(|l| crate::sync::apart::decode_text(&l.bytes, &l.content_type));
                let plain = leaves
                    .iter()
                    .find(|l| !l.file && l.mime == "text/plain")
                    .map(|l| crate::sync::apart::decode_text(&l.bytes, &l.content_type));
                let (body_type, text) = match (html, plain) {
                    (Some(h), _) => ("2", h),
                    (None, Some(p)) => ("1", p),
                    _ => ("1", String::new()),
                };
                properties = properties
                    .with(
                        E::new(base::BODY)
                            .with(E::text(base::TYPE, body_type))
                            .with(E::text(base::DATA, text)),
                    )
                    .with(E::new(base::ATTACHMENTS).with_all(
                        leaves.iter().filter(|l| l.file).map(|l| {
                            E::new(base::ATTACHMENT)
                                .with(E::text(base::DISPLAY_NAME, &l.name))
                                .with(E::text(
                                    base::FILE_REFERENCE,
                                    format!("{}|{}", i.id, l.index),
                                ))
                                .with(E::text(base::METHOD, "1"))
                                .with(E::text(
                                    base::ESTIMATED_DATA_SIZE,
                                    l.bytes.len().to_string(),
                                ))
                        }),
                    ));
            }
            response = response.with(
                E::new(items::FETCH)
                    .with(status(items::STATUS, 1))
                    .with(E::text(airsync::COLLECTION_ID, folder))
                    .with(E::text(airsync::SERVER_ID, item_id))
                    .with(properties),
            );
        }
        answer(
            &E::new(items::ITEM_OPERATIONS)
                .with(status(items::STATUS, 1))
                .with(response),
        )
    }

    fn eas_move(&mut self, request: &E) -> FullAnswer {
        let mut out = E::new(mv::MOVE_ITEMS);
        for m in request.children(mv::MOVE) {
            let (id, from, to) = (
                m.text_of(mv::SRC_MSG_ID),
                m.text_of(mv::SRC_FLD_ID),
                m.text_of(mv::DST_FLD_ID),
            );
            let mut r = E::new(mv::RESPONSE).with(E::text(mv::SRC_MSG_ID, &id));
            if !self.folders.iter().any(|f| f.id == to) {
                out = out.with(r.with(status(mv::STATUS, 2)));
                continue;
            }
            let new = self.new_id("M");
            match self
                .items
                .iter_mut()
                .find(|i| i.id == id && i.folder == from)
            {
                Some(i) => {
                    i.id = new.clone();
                    i.folder = to;
                    r = r
                        .with(status(mv::STATUS, 3))
                        .with(E::text(mv::DST_MSG_ID, new));
                }
                None => r = r.with(status(mv::STATUS, 1)),
            }
            out = out.with(r);
        }
        answer(&out)
    }
}

fn tls() -> crate::sync::trust::Tls {
    crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap())
}

fn session(port: u16, state: State) -> (Session, Arc<std::sync::Mutex<State>>) {
    let kept: Arc<std::sync::Mutex<State>> = Arc::new(std::sync::Mutex::new(state.clone()));
    let keep = kept.clone();
    let s = Session::open(
        &format!("http://127.0.0.1:{port}{PATH}"),
        "CORP\\qa",
        Auth::Ntlm(super::super::ntlm::Identity::new("CORP\\qa", "secret")),
        tls(),
        state,
        move |s| *keep.lock().unwrap() = s.clone(),
    )
    .unwrap();
    (s, kept)
}

#[test]
fn addresses_are_told_apart() {
    assert!(is_url(
        "https://mail.corp.example/Microsoft-Server-ActiveSync"
    ));
    assert!(is_url(
        "https://mail.corp.example/microsoft-server-activesync/"
    ));
    assert!(!is_url("https://mail.corp.example/EWS/Exchange.asmx"));
    assert!(!is_url(""));
    assert_eq!(
        url_beside("https://mail.corp.example:8443/EWS/Exchange.asmx").as_deref(),
        Some("https://mail.corp.example:8443/Microsoft-Server-ActiveSync")
    );
}

#[test]
fn a_mailbox_is_listed_changed_read_and_sent_through_activesync() {
    let mut fake = Fake::new("secret");
    let budget = fake.add("Budget", "f-inbox", 5);
    fake.add("Agenda", "f-inbox", 10);
    fake.eas.policy = Some("POLICY7".into());
    let (server, fake) = serve(fake);
    let (s, kept) = session(server.port, State::new());

    // The policy is accepted first, as nothing it asks is left undone.
    assert_eq!(s.version().unwrap(), "14.1");
    let folders = s.folder_sync().unwrap();
    {
        let f = fake.lock().unwrap();
        assert_eq!(f.eas.acknowledged, ["1"]);
        assert_eq!(f.eas.accepted.as_deref(), Some("POLICY7"));
    }
    assert_eq!(kept.lock().unwrap().policy_key, "POLICY7");
    let inbox = folders.iter().find(|f| f.kind == 2).unwrap().clone();
    assert!(
        folders
            .iter()
            .any(|f| f.name == "Junk Email" && f.parent == "0")
    );
    assert!(!folders.iter().any(|f| f.name == "Top of Information Store"));

    // Listed from the start: every message, and then that it is all.
    let delta = s.sync(&inbox.id, 0).unwrap();
    assert_eq!(
        delta
            .added
            .iter()
            .map(|i| i.subject.as_str())
            .collect::<Vec<_>>(),
        ["Budget", "Agenda"]
    );
    let first = &delta.added[0];
    assert_eq!(first.from, "\"Bo Berg\" <bo@example.se>");
    assert!(!first.read && !first.flagged && first.received > 0);
    assert_eq!(first.preview, "About Budget.");
    assert_eq!(first.conversation, hex_of("Budget"));
    assert_eq!(delta.relisted.as_ref().map(|r| r.len()), Some(2));

    // Changes made here, then elsewhere.
    s.edit(&inbox.id, std::slice::from_ref(&budget), &Edit::Read(true))
        .unwrap();
    s.edit(&inbox.id, std::slice::from_ref(&budget), &Edit::Flag(true))
        .unwrap();
    s.edit(
        &inbox.id,
        std::slice::from_ref(&budget),
        &Edit::Categories(vec!["Finance".into()]),
    )
    .unwrap();
    {
        let f = fake.lock().unwrap();
        let m = f.item(&budget).unwrap();
        assert!(m.read && m.flagged);
        assert_eq!(m.categories, ["Finance"]);
    }
    let delta = s.sync(&inbox.id, 0).unwrap();
    assert!(
        delta.added.is_empty() && delta.changed.is_empty(),
        "its own changes aren't news"
    );
    fake.lock()
        .unwrap()
        .items
        .iter_mut()
        .find(|i| i.id == budget)
        .unwrap()
        .read = false;
    let added = fake.lock().unwrap().add("Minutes", "f-inbox", 1);
    let delta = s.sync(&inbox.id, 0).unwrap();
    assert_eq!(delta.added.len(), 1);
    assert_eq!(delta.added[0].id, added);
    assert_eq!(delta.changed.len(), 1);
    assert_eq!(delta.changed[0].read, Some(false));
    assert!(delta.relisted.is_none());

    // Read whole, and in parts.
    let raw = s.mime(&inbox.id, &budget).unwrap();
    assert!(String::from_utf8_lossy(&raw).contains("Subject: Budget"));
    assert!(crate::sync::rest::not_found(
        &s.mime(&inbox.id, "nothing").unwrap_err()
    ));

    // Moved: a new id, there.
    let new = s
        .move_items(&[(inbox.id.clone(), budget.clone())], "f-archive")
        .unwrap();
    assert_eq!(new.len(), 1);
    assert!(
        fake.lock()
            .unwrap()
            .item(&new[0])
            .is_some_and(|i| i.folder == "f-archive")
    );

    // Deleted for good, and sent.
    s.delete(&inbox.id, std::slice::from_ref(&added), false)
        .unwrap();
    assert!(fake.lock().unwrap().item(&added).is_none());
    s.send(b"From: qa@corp.example\r\nTo: bo@example.se\r\nBcc: hidden@corp.example\r\nSubject: Hi\r\n\r\nHello\r\n")
        .unwrap();
    let sent = fake.lock().unwrap().sent.clone();
    assert!(String::from_utf8_lossy(&sent[0].0).contains("Bcc: hidden@corp.example"));

    // A key the server no longer knows starts the folder over.
    fake.lock().unwrap().eas.keys.clear();
    let delta = s.sync(&inbox.id, 0).unwrap();
    assert_eq!(delta.added.len(), 1, "Agenda, what is left");
    assert!(delta.relisted.is_some());

    // One device throughout.
    assert_eq!(fake.lock().unwrap().eas.devices.len(), 1);
}

fn hex_of(text: &str) -> String {
    text.bytes().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn a_policy_asking_for_a_password_is_acknowledged_as_partly_applied() {
    let mut fake = Fake::new("secret");
    fake.eas.policy = Some("STRICT".into());
    fake.eas.demands = true;
    let (server, fake) = serve(fake);
    let (s, _) = session(server.port, State::new());
    s.folder_sync().unwrap();
    assert_eq!(fake.lock().unwrap().eas.acknowledged, ["2"]);
}

#[test]
fn folders_are_made_renamed_and_removed_and_listed_in_windows() {
    let mut fake = Fake::new("secret");
    for n in 0..(WINDOW + 20) {
        fake.add(&format!("Note {n}"), "f-inbox", n as i64 + 1);
    }
    let (server, _fake) = serve(fake);
    let (s, kept) = session(server.port, State::new());
    s.folder_sync().unwrap();
    let id = s.create_folder("0", "Projects").unwrap();
    s.rename_folder(&id, "Plans").unwrap();
    assert!(
        s.folder_sync()
            .unwrap()
            .iter()
            .any(|f| f.id == id && f.name == "Plans")
    );
    let inside = s.create_folder(&id, "2027").unwrap();
    let path = s
        .folders()
        .into_iter()
        .find(|f| f.id == inside)
        .unwrap()
        .path(&s.folders());
    assert_eq!(path, "Plans/2027");
    s.delete_folder(&id).unwrap();
    assert!(
        !s.folder_sync()
            .unwrap()
            .iter()
            .any(|f| f.id == id || f.id == inside)
    );

    let inbox = s.folders().into_iter().find(|f| f.kind == 2).unwrap();
    let first = s.sync(&inbox.id, 0).unwrap();
    assert_eq!(first.added.len(), WINDOW);
    assert!(first.more && first.relisted.is_none());
    assert!(kept.lock().unwrap().resyncing.contains(&inbox.id));
    let rest = s.sync(&inbox.id, 0).unwrap();
    assert_eq!(rest.added.len(), 20);
    assert_eq!(rest.relisted.map(|r| r.len()), Some(WINDOW + 20));
    assert!(!kept.lock().unwrap().resyncing.contains(&inbox.id));

    // A session after a restart picks up where the keys are.
    let state = kept.lock().unwrap().clone();
    let (again, _) = session(server.port, state);
    let delta = again.sync(&inbox.id, 0).unwrap();
    assert!(delta.added.is_empty() && !delta.more);
}

#[test]
fn ping_hears_news_and_older_servers_send_mime_as_is() {
    let mut fake = Fake::new("secret");
    fake.eas.news = 1;
    fake.eas.versions = "2.5,12.0,12.1".into();
    let (server, fake) = serve(fake);
    let (s, _) = session(server.port, State::new());
    assert_eq!(s.version().unwrap(), "12.1");
    let inbox = s
        .folder_sync()
        .unwrap()
        .into_iter()
        .find(|f| f.kind == 2)
        .unwrap();
    s.sync(&inbox.id, 0).unwrap();
    let stop = AtomicBool::new(false);
    assert!(s.ping(&inbox.id, &stop).unwrap());
    assert!(!s.ping(&inbox.id, &stop).unwrap());
    s.send(b"Subject: Old\r\n\r\nHi\r\n").unwrap();
    assert_eq!(
        fake.lock().unwrap().sent[0].0,
        b"Subject: Old\r\n\r\nHi\r\n"
    );
}

#[test]
fn wrong_passwords_and_missing_activesync_say_so() {
    let fake = Fake::new("other");
    let (server, _fake) = serve(fake);
    let (s, _) = session(server.port, State::new());
    let e = s.folder_sync().unwrap_err();
    assert!(
        e.downcast_ref::<crate::manage::status::AccessFailure>()
            .is_some()
    );
}
