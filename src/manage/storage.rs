//! Settings → Storage: what mail takes on its servers and on this
//! computer, and what to clean up first (`display::storage` draws it).
//!
//! The report gathers, for each account, what its mail takes as the cache
//! knows it (the servers' own sizes, copies a server keeps once counted
//! once; `store_storage.rs`), its senders whose mail takes the most, and
//! its largest messages and attachments; the largest messages kept in
//! Local Folders; and the room Picacho's own files take: the database
//! (and how much of it is free to give back), Maildir storage, Local
//! Folders, Local AI's and translation's models, copies of opened
//! attachments and unfinished downloads.
//!
//! Everything is bounded: each list keeps its largest `TOP` (per account,
//! merged when the window shows them together), and folders are measured
//! a file at a time up to `MAX_ENTRIES`, never following links, so a
//! location chosen for Local Folders that holds far more than mail can't
//! take the walk anywhere else or for ever. It is made off the window's
//! thread, and stops between accounts and folders once asked.
//!
//! Its cleanups free room without losing mail: Strip and Detach take
//! attachments out of messages (`detach.rs`; `local_folders.rs` for Local
//! Folders), opened attachments' copies are made again when next opened,
//! and giving the database's free pages back to the system changes
//! nothing in it.
use super::local_folders::FolderPath;
use super::*;
use crate::manage::store::{AccountBytes, DatabaseBytes, SenderBytes, TopN};
use std::collections::HashMap;
use std::path::Path;

/// How many senders, messages and attachments each list keeps.
pub const TOP: usize = 25;
/// The most files and folders measuring one folder counts.
pub const MAX_ENTRIES: usize = 1_000_000;

/// The most mailboxes `server_folder_sizes` asks the server about.
pub const MAX_SERVER_FOLDERS: usize = 500;

/// A mailbox on its server, and what it takes there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerFolder {
    /// As the cache names it (`RemoteFolder::name`, "INBOX"…).
    pub name: String,
    pub bytes: u64,
    /// Messages there marked deleted, where the server says (STATUS
    /// DELETED, RFC 9208 §4.2.1).
    pub deleted: Option<u64>,
    /// The bytes they take, where the server says (DELETED-STORAGE,
    /// §4.2.2): freed once they're expunged.
    pub deleted_bytes: Option<u64>,
}

/// What a folder on disk holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub bytes: u64,
    pub files: u64,
    /// Every file was counted: not stopped at `MAX_ENTRIES`, nor asked to.
    pub complete: bool,
}

/// Measures what the folder at `path` holds (or the file, if it's one):
/// its files' sizes, without following links, at most `limit` entries.
/// Nothing there is nothing. Checks `stop` every few thousand entries.
pub fn usage(path: &Path, limit: usize, stop: &dyn Fn() -> bool) -> Usage {
    let mut out = Usage {
        complete: true,
        ..Usage::default()
    };
    let Ok(meta) = crate::sys::fs::symlink_metadata(path) else {
        return out;
    };
    if meta.is_file() {
        out.bytes = meta.len();
        out.files = 1;
        return out;
    }
    if !meta.is_dir() {
        return out;
    }
    let mut seen = 0usize;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = crate::sys::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            seen += 1;
            if seen > limit || (seen.is_multiple_of(4096) && stop()) {
                out.complete = false;
                return out;
            }
            // The entry's own type: a link is neither followed nor counted.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                stack.push(entry.path());
            } else if kind.is_file() {
                out.files += 1;
                out.bytes = out
                    .bytes
                    .saturating_add(entry.metadata().map_or(0, |m| m.len()));
            }
        }
    }
    out
}

/// One of the largest messages of an account.
#[derive(Clone, Debug, PartialEq)]
pub struct LargeMessage {
    pub id: String,
    pub account: String,
    pub mailbox: Mailbox,
    /// The sender's address, and the name their mail gives.
    pub from: String,
    pub sender: String,
    pub subject: String,
    pub date: i64,
    pub size: u64,
    /// Whether it has attachments to strip (whether or not they're
    /// listed here yet: only its headers may have been downloaded).
    pub has_attachments: bool,
    /// How many are listed here.
    pub attachments: usize,
}

/// One of the largest attachments of an account, and its message.
#[derive(Clone, Debug, PartialEq)]
pub struct LargeAttachment {
    /// Its message's id, account and mailbox.
    pub id: String,
    pub account: String,
    pub mailbox: Mailbox,
    pub from: String,
    pub subject: String,
    pub date: i64,
    pub name: String,
    pub mime: String,
    pub size: u64,
    /// Its place among its message's listed attachments, as Delete and
    /// Detach Attachments take it.
    pub index: usize,
}

/// One of the largest messages in Local Folders.
#[derive(Clone, Debug, PartialEq)]
pub struct LargeLocal {
    pub folder: FolderPath,
    pub unique: String,
    pub from: String,
    pub subject: String,
    pub date: i64,
    pub size: u64,
    pub attachments: bool,
    /// In Local Folders' Trash, or a folder inside it.
    pub trash: bool,
}

/// What an account's mail takes, and its largest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccountUsage {
    pub account: String,
    pub here: AccountBytes,
    pub senders: Vec<SenderBytes>,
    pub messages: Vec<LargeMessage>,
    pub attachments: Vec<LargeAttachment>,
}

/// The room Picacho's own files take on this computer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceUsage {
    pub database: DatabaseBytes,
    /// Maildir storage's tree, where it's on or still holds anything.
    pub maildir: Option<Usage>,
    pub local_folders: Usage,
    /// Local AI's models (sign-in codes, dates, categories, summaries).
    pub models: u64,
    /// Envoy Translate's models.
    pub translation_models: u64,
    /// Copies of attachments made to open them in other apps.
    pub opened: Usage,
    /// Downloads of large messages not finished yet.
    pub partials: Usage,
}

impl DeviceUsage {
    /// Everything together.
    pub fn total(&self) -> u64 {
        [
            self.database.file,
            self.database.journal,
            self.maildir.map_or(0, |m| m.bytes),
            self.local_folders.bytes,
            self.models,
            self.translation_models,
            self.opened.bytes,
            self.partials.bytes,
        ]
        .into_iter()
        .fold(0u64, u64::saturating_add)
    }
}

/// Settings → Storage's figures.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StorageReport {
    pub accounts: Vec<AccountUsage>,
    pub local: Vec<LargeLocal>,
    pub device: DeviceUsage,
    /// When it was made (Unix time).
    pub at: i64,
    /// Stopped before it was done: what's here is part of it.
    pub stopped: bool,
}

impl StorageReport {
    fn of<'a>(&'a self, account: Option<&str>) -> impl Iterator<Item = &'a AccountUsage> {
        self.accounts
            .iter()
            .filter(move |a| account.is_none_or(|id| a.account == id))
    }

    /// What the mail of `account` (every account's for `None`) takes here.
    pub fn here(&self, account: Option<&str>) -> AccountBytes {
        self.of(account)
            .fold(AccountBytes::default(), |mut total, a| {
                total.messages += a.here.messages;
                total.bytes = total.bytes.saturating_add(a.here.bytes);
                total.with_attachments = total
                    .with_attachments
                    .saturating_add(a.here.with_attachments);
                total
            })
    }

    /// The senders whose mail takes the most in `account` (or all of
    /// them): one sender's mail in several accounts together.
    pub fn senders(&self, account: Option<&str>) -> Vec<SenderBytes> {
        let mut merged: HashMap<&str, SenderBytes> = HashMap::new();
        for s in self.of(account).flat_map(|a| &a.senders) {
            let entry = merged
                .entry(s.address.as_str())
                .or_insert_with(|| SenderBytes {
                    address: s.address.clone(),
                    name: s.name.clone(),
                    ..SenderBytes::default()
                });
            entry.messages += s.messages;
            entry.bytes = entry.bytes.saturating_add(s.bytes);
            if entry.name.is_empty() {
                entry.name = s.name.clone();
            }
        }
        let mut top = TopN::new(TOP);
        for s in merged.into_values() {
            top.offer(s.bytes, s);
        }
        let mut out = top.into_sorted();
        // Equal sizes in a steady order, not the map's.
        out.sort_by(|a, b| {
            b.bytes
                .cmp(&a.bytes)
                .then_with(|| a.address.cmp(&b.address))
        });
        out
    }

    /// The largest messages of `account` (or all of them), largest first.
    pub fn messages(&self, account: Option<&str>) -> Vec<&LargeMessage> {
        let mut out: Vec<&LargeMessage> = self.of(account).flat_map(|a| &a.messages).collect();
        out.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.id.cmp(&b.id)));
        out.truncate(TOP);
        out
    }

    /// The largest attachments of `account` (or all of them), largest first.
    pub fn attachments(&self, account: Option<&str>) -> Vec<&LargeAttachment> {
        let mut out: Vec<&LargeAttachment> =
            self.of(account).flat_map(|a| &a.attachments).collect();
        out.sort_by(|a, b| {
            b.size
                .cmp(&a.size)
                .then_with(|| a.id.cmp(&b.id))
                .then_with(|| a.index.cmp(&b.index))
        });
        out.truncate(TOP);
        out
    }
}

impl Backend {
    /// Settings → Storage's figures for `accounts`, made now. Stops between
    /// accounts and folders once `stop` says so, with what it has.
    pub fn storage_report(
        &self,
        accounts: &[Account],
        stop: &dyn Fn() -> bool,
    ) -> Result<StorageReport> {
        let mut report = StorageReport {
            at: chrono::Utc::now().timestamp(),
            ..StorageReport::default()
        };
        for a in accounts {
            if stop() {
                report.stopped = true;
                return Ok(report);
            }
            report.accounts.push(self.account_usage(a)?);
        }
        if stop() {
            report.stopped = true;
            return Ok(report);
        }
        // Local Folders may be in a location that's gone (a removable
        // disk): not worth failing the rest over.
        report.local = match self.local_largest(TOP, stop) {
            Ok(found) => found
                .into_iter()
                .map(|(m, trash)| LargeLocal {
                    folder: m.folder,
                    unique: m.unique,
                    from: if m.summary.sender.is_empty() {
                        m.summary.from
                    } else {
                        m.summary.sender
                    },
                    subject: m.summary.subject,
                    date: m.date,
                    size: m.size,
                    attachments: m.summary.attachments,
                    trash,
                })
                .collect(),
            Err(e) => {
                eprintln!("Picacho: Local Folders couldn't be measured: {e:#}");
                Vec::new()
            }
        };
        report.device = self.device_usage(stop)?;
        report.stopped = stop();
        Ok(report)
    }

    /// One account's part of the report.
    fn account_usage(&self, a: &Account) -> Result<AccountUsage> {
        let (here, senders) = self.store.sender_bytes(&a.id, TOP)?;
        // Several copies of one message (labels, folders): one listed.
        // Asked for more than kept, so copies don't crowd others out.
        let largest = self.store.largest_messages(&a.id, TOP * 3)?;
        let mut messages: Vec<LargeMessage> = crate::manage::subscriptions::one_copy_each(largest)
            .into_iter()
            .map(|m| LargeMessage {
                mailbox: m.mailbox(),
                has_attachments: m.has_attachments(),
                attachments: m.attachments().len(),
                size: u64::from(m.size),
                id: m.id,
                account: m.account.to_string(),
                from: m.from.to_string(),
                sender: m.sender.to_string(),
                subject: m.subject,
                date: m.date,
            })
            .collect();
        messages.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.id.cmp(&b.id)));
        messages.truncate(TOP);
        let rows = self.store.largest_attachments(&a.id, TOP * 3)?;
        let mut ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
        ids.sort();
        ids.dedup();
        let mails = self.store.listed_rows(&ids)?;
        let mut seen = std::collections::HashSet::new();
        let mut attachments = Vec::new();
        for row in rows {
            let Some(m) = mails.get(&row.id) else {
                continue;
            };
            let Some(x) = m.attachments().get(row.index) else {
                continue;
            };
            // The same attachment in several copies of the message: once.
            let identity = crate::manage::subscriptions::identity(m);
            if !seen.insert((identity.to_owned(), x.name.clone(), x.size)) {
                continue;
            }
            attachments.push(LargeAttachment {
                id: m.id.clone(),
                account: m.account.to_string(),
                mailbox: m.mailbox(),
                from: if m.sender.is_empty() {
                    m.from.to_string()
                } else {
                    m.sender.to_string()
                },
                subject: m.subject.clone(),
                date: m.date,
                name: x.name.chars().take(255).collect(),
                mime: x.mime.chars().take(127).collect(),
                size: row.size,
                index: row.index,
            });
            if attachments.len() == TOP {
                break;
            }
        }
        Ok(AccountUsage {
            account: a.id.clone(),
            here,
            senders,
            messages,
            attachments,
        })
    }

    /// What Picacho's own files take on this computer.
    fn device_usage(&self, stop: &dyn Fn() -> bool) -> Result<DeviceUsage> {
        let database = self.store.database_bytes()?;
        let maildir_root = self.store.maildir_root();
        let maildir = (self.store.maildir_on() || maildir_root.is_dir())
            .then(|| usage(maildir_root, MAX_ENTRIES, stop));
        let local_folders = usage(&self.local_root(), MAX_ENTRIES, stop);
        // Measured as other folders are: bounded, never through a link.
        let all_models = usage(
            &crate::manage::local_ai::models_dir(&self.store),
            MAX_ENTRIES,
            stop,
        );
        let translation_models = usage(
            &crate::manage::local_ai::translation_dir(&self.store),
            MAX_ENTRIES,
            stop,
        )
        .bytes;
        let models = all_models.bytes.saturating_sub(translation_models);
        let opened = usage(&self.opened_attachments(), MAX_ENTRIES, stop);
        let partials = usage(
            &self.store.path.join(crate::manage::sealed_files::PARTIALS),
            MAX_ENTRIES,
            stop,
        );
        Ok(DeviceUsage {
            database,
            maildir,
            local_folders,
            models,
            translation_models,
            opened,
            partials,
        })
    }

    /// What each of `a`'s mailboxes takes on its server, largest first, in
    /// bytes, where the server says (IMAP's STATUS=SIZE, RFC 8438): at
    /// most `MAX_SERVER_FOLDERS` mailboxes asked, one round trip each.
    /// `None` for servers that can't say, and for other kinds of account.
    pub fn server_folder_sizes(&self, a: &Account) -> Result<Option<Vec<ServerFolder>>> {
        if !a.imap() || a.provider == Provider::Pop3 {
            return Ok(None);
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let sizes = self.with_imap(a, |c| c.folder_sizes(MAX_SERVER_FOLDERS))?;
        Ok(sizes.map(|sizes| {
            let mut out: Vec<ServerFolder> = sizes
                .into_iter()
                .filter(|f| f.bytes > 0)
                .map(|f| ServerFolder {
                    name: f.name,
                    bytes: f.bytes,
                    deleted: f.deleted,
                    deleted_bytes: f.deleted_kib.map(|k| k.saturating_mul(1024)),
                })
                .collect();
            out.sort_by(|x, y| y.bytes.cmp(&x.bytes).then_with(|| x.name.cmp(&y.name)));
            out
        }))
    }

    /// Removes every copy of an opened attachment (made again when next
    /// opened). Returns the room it freed.
    pub fn clear_opened_attachments(&self) -> u64 {
        let before = usage(&self.opened_attachments(), MAX_ENTRIES, &|| false);
        self.forget_opened_attachments();
        let after = usage(&self.opened_attachments(), MAX_ENTRIES, &|| false);
        before.bytes.saturating_sub(after.bytes)
    }

    /// Gives the database's free pages back to the system, a batch at a
    /// time with the database released in between (`Store::give_back_space`),
    /// where it can do that (`DatabaseBytes::incremental`). One that can't
    /// is rebuilt as Picacho quits, never while it runs: a rebuild holds
    /// the database until it's done. Returns how much smaller its files are.
    pub fn give_back_database_space(&self) -> Result<u64> {
        let size = |d: &DatabaseBytes| d.file.saturating_add(d.journal);
        let before = self.store.database_bytes()?;
        if !before.incremental {
            return Ok(0);
        }
        self.store.give_back_space()?;
        let after = self.store.database_bytes()?;
        Ok(size(&before).saturating_sub(size(&after)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_are_measured_without_following_links_and_within_bounds() {
        let dir = crate::sys::temp_dir().join(format!("picacho-usage-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(dir.join("a/b")).unwrap();
        crate::sys::fs::write(dir.join("one"), [0u8; 100]).unwrap();
        crate::sys::fs::write(dir.join("a/two"), [0u8; 50]).unwrap();
        crate::sys::fs::write(dir.join("a/b/three"), [0u8; 7]).unwrap();
        let outside =
            crate::sys::temp_dir().join(format!("picacho-usage-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&outside).unwrap();
        crate::sys::fs::write(outside.join("big"), vec![0u8; 10_000]).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, dir.join("link")).unwrap();
        let all = usage(&dir, MAX_ENTRIES, &|| false);
        assert_eq!(
            all,
            Usage {
                bytes: 157,
                files: 3,
                complete: true
            }
        );
        // Cut short: what was counted, and said to be part.
        assert!(!usage(&dir, 2, &|| false).complete);
        assert_eq!(usage(&dir.join("one"), 10, &|| false).bytes, 100);
        assert_eq!(
            usage(&dir.join("none"), 10, &|| false),
            Usage {
                complete: true,
                ..Usage::default()
            }
        );
        crate::sys::fs::remove_dir_all(&dir).unwrap();
        crate::sys::fs::remove_dir_all(&outside).unwrap();
    }

    fn large(id: &str, account: &str, size: u64) -> LargeMessage {
        LargeMessage {
            id: id.into(),
            account: account.into(),
            mailbox: Mailbox::Standard(Folder::Inbox),
            from: String::new(),
            sender: String::new(),
            subject: String::new(),
            date: 0,
            size,
            has_attachments: true,
            attachments: 1,
        }
    }

    #[test]
    fn the_report_merges_accounts_or_shows_one() {
        let sender = |address: &str, bytes: u64| SenderBytes {
            address: address.into(),
            name: String::new(),
            messages: 1,
            bytes,
        };
        let report = StorageReport {
            accounts: vec![
                AccountUsage {
                    account: "a".into(),
                    here: AccountBytes {
                        messages: 2,
                        bytes: 30,
                        with_attachments: 20,
                    },
                    senders: vec![sender("ana@x", 20), sender("bo@x", 10)],
                    messages: vec![large("a:1", "a", 20)],
                    attachments: Vec::new(),
                },
                AccountUsage {
                    account: "b".into(),
                    here: AccountBytes {
                        messages: 1,
                        bytes: 15,
                        with_attachments: 0,
                    },
                    senders: vec![sender("bo@x", 15)],
                    messages: vec![large("b:1", "b", 15)],
                    attachments: Vec::new(),
                },
            ],
            ..StorageReport::default()
        };
        assert_eq!(report.here(None).bytes, 45);
        assert_eq!(report.here(Some("b")).messages, 1);
        let all = report.senders(None);
        assert_eq!(all[0].address, "bo@x");
        assert_eq!(all[0].bytes, 25);
        assert_eq!(all[0].messages, 2);
        assert_eq!(report.senders(Some("a"))[0].address, "ana@x");
        let ids: Vec<&str> = report
            .messages(None)
            .iter()
            .map(|m| m.id.as_str())
            .collect();
        assert_eq!(ids, ["a:1", "b:1"]);
        assert_eq!(report.messages(Some("b")).len(), 1);
    }
}
