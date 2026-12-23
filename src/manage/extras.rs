//! Smaller account operations: server threads (IMAP THREAD), marking the
//! message a reply or forward answers, read receipts, forwarding a
//! message's attachments or the message itself, server-side filters and
//! vacation replies (ManageSieve), and the server's own notes (METADATA).
use super::*;
use crate::sync::sieve;

/// What attachments are converted to for the preview, best first.
const CONVERT_TO: [&str; 3] = ["application/pdf", "text/plain", "text/html"];

/// An attachment as its server converted it (`converted_attachment`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    pub bytes: Vec<u8>,
    /// What it is now.
    pub mime: String,
}

/// Threads are worked out for this many days of mail at most.
const THREAD_DAYS: u32 = 90;
/// The server-wide annotations shown in Settings (RFC 5464).
const SERVER_NOTES: [&str; 2] = ["/shared/comment", "/shared/admin"];
/// The most messages a server's order places: past them, the rest of a
/// huge mailbox is ordered here (its UIDs alone would take megabytes).
pub(super) const MOST_ORDERED: usize = 200_000;
/// The shortest and longest lines of base64 a part is taken to be in
/// (RFC 2045 §6.8 lines are at most 76 characters; encoders write 60 to
/// 76).
const BASE64_LINES: std::ops::RangeInclusive<usize> = 60..=76;

/// A part URLFETCH gave in its transfer encoding, decoded where it is
/// unmistakably base64: two lines or more, all but the last of one length
/// fit for base64 (`BASE64_LINES`, a multiple of 4), only its alphabet,
/// and it decodes. Anything else (one line, text) is left as it came, not
/// guessed at.
fn decoded_base64(data: &[u8]) -> Option<Vec<u8>> {
    use base64::Engine as _;
    let text = std::str::from_utf8(data).ok()?;
    let lines: Vec<&str> = text
        .split('\n')
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.is_empty())
        .collect();
    let (last, whole) = lines.split_last()?;
    let width = whole.first()?.len();
    let alphabet = |l: &&str| {
        l.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
    };
    let fits = BASE64_LINES.contains(&width)
        && width % 4 == 0
        && whole.iter().all(|l| l.len() == width)
        && last.len() <= width
        && lines.iter().all(alphabet);
    if !fits {
        return None;
    }
    base64::engine::general_purpose::STANDARD
        .decode(lines.concat())
        .ok()
}

/// A search kept on the server under a name (FILTERS, RFC 5466).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptSearch {
    /// Its name on the server.
    pub name: String,
    /// Its IMAP search criteria, as kept.
    pub criteria: String,
    /// What it's for, where whoever kept it said.
    pub description: Option<String>,
    /// Kept for everyone on the server (usually by its administrators):
    /// run like the person's own, but not theirs to remove.
    pub shared: bool,
}

/// A mailbox's messages in the order the server sorts them
/// (`Backend::server_order`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailboxOrder {
    /// The ids of the mailbox's messages in this generation start with
    /// this (`account:mailbox:validity:`).
    pub prefix: String,
    /// The mailbox on the server.
    pub remote: String,
    /// Its messages' UIDs, in order.
    pub uids: Vec<u32>,
    /// Its messages' ids in order, where the server orders by id rather
    /// than UID (JMAP: `Email/query` with `sort`); `uids` is empty then.
    pub ids: Vec<String>,
    /// Whether every message was placed (see `MOST_ORDERED`).
    pub complete: bool,
}

/// What the server says about itself (METADATA's server annotations), and
/// what it offers that Settings and the reader show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerNotes {
    /// A note from the server's administrators.
    pub comment: Option<String>,
    /// How to reach them (often a mailto: or https: address).
    pub admin: Option<String>,
    /// Folders have notes (METADATA, RFC 5464 `/shared/comment`).
    pub folder_notes: bool,
    /// Messages have notes (ANNOTATE, RFC 5257).
    pub message_notes: bool,
    /// Filters run when mail comes into a folder (IMAPSIEVE, RFC 6785).
    pub folder_filters: bool,
    /// Searches kept on the server (FILTERS, RFC 5466, on METADATA).
    pub server_searches: bool,
    /// Links to messages the account authorized (URLAUTH, RFC 4467), which
    /// can all be revoked (RESETKEY).
    pub url_keys: bool,
    /// Storage limits the sign-in may set (QUOTASET, RFC 9208 §4.1).
    pub storage_limits: bool,
}

impl Backend {
    /// Gives the selected mailbox's recent messages the server's
    /// conversation ids (THREAD, RFC 5256: REFS where offered, else
    /// REFERENCES, else ORDEREDSUBJECT), on servers that have no permanent
    /// thread ids (Gmail's and OBJECTID's come with headers).
    pub(super) fn thread_mailbox(
        &self,
        c: &mut Connection,
        a: &Account,
        remote: &str,
        validity: u32,
    ) -> Result<()> {
        let ext = c.extensions()?;
        let Some(algorithm) = ext.thread.filter(|_| !ext.gmail && !ext.objectid) else {
            return Ok(());
        };
        let days = match a.sync.days {
            0 => THREAD_DAYS,
            d => d.min(THREAD_DAYS),
        };
        let since = chrono::Utc::now() - chrono::Duration::days(days.into());
        let threads = threads(
            &mut c.session,
            algorithm,
            &format!("SINCE {}", since.format("%-d-%b-%Y")),
        )?;
        let mut ids = Vec::new();
        for thread in threads.into_iter().filter(|t| t.len() > 1) {
            let root = thread.iter().copied().min().unwrap_or_default();
            let id = format!("t:{remote}:{validity}:{root}");
            for uid in thread {
                ids.push((format!("{}:{remote}:{validity}:{uid}", a.id), id.clone()));
            }
        }
        self.store.set_thread_ids(&ids)
    }
    /// Marks the message a sent draft replied to or forwarded (\\Answered or
    /// $Forwarded). Offline, the mark waits in the offline queue; a failure
    /// is no reason to say the message wasn't sent.
    pub(super) fn mark_original(&self, a: &Account, d: &Draft) {
        if d.original.is_empty() {
            return;
        }
        let Ok(Some(m)) = self.store.message(&d.original) else {
            return;
        };
        if m.account != a.id {
            return;
        }
        let mark = if d.forwarding {
            Mark::Forwarded
        } else {
            Mark::Answered
        };
        let _ = self.change_many(a, &[m], Change::Mark(mark));
    }
    /// Sends the read receipt `m`'s sender asked for (RFC 8098), then
    /// marks it $MDNSent so no mail app asks again. It goes to every
    /// address the message named (RFC 8098 §2.1), in one report.
    pub fn send_receipt(&self, a: &Account, m: &Mail) -> Result<()> {
        let to: Vec<String> = m
            .receipt_to()
            .split(", ")
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
            .collect();
        ensure!(
            !to.is_empty(),
            t!("manage-extras-the-sender-didnt-ask-for-a")
        );
        // The addresses are the sender's to write: checked for every
        // provider, not only for SMTP's envelope (`deliver_raw`).
        // Plain addresses: list separators, quotes or a second `@` could
        // make more recipients of one for some servers.
        for to in &to {
            ensure!(
                !to.contains(|c: char| {
                    c.is_control()
                        || c.is_whitespace()
                        || matches!(c, '<' | '>' | ',' | ';' | '"' | '(' | ')')
                }) && to.matches('@').count() == 1
                    && !to.starts_with('@')
                    && !to.ends_with('@'),
                t!(
                    "manage-extras-the-read-receipts-address-isnt-valid",
                    to = to
                )
            );
        }
        ensure!(
            m.account == a.id,
            t!("manage-extras-message-belongs-to-another-account")
        );
        // Original-Recipient, where the receiving server noted it (RFC
        // 8098 §3.2.3: copied into the report when present).
        let original_recipient = self
            .original(a, m)
            .ok()
            .and_then(|raw| {
                use mailparse::MailHeaderMap as _;
                mailparse::parse_headers(&raw)
                    .ok()
                    .and_then(|(h, _)| h.get_first_value("Original-Recipient"))
            })
            .unwrap_or_default();
        // A report names the message (its subject): to someone a recipient
        // rule requires encrypting mail to, it goes encrypted (RFC 8098
        // §6.2 allows a protected report), or not at all.
        let plain = crate::sync::smtp::receipt(a, m, &to, &original_recipient);
        let raw = self.protect_raw_for_rules(a, &a.email, &to, &plain)?;
        let encrypted = raw.as_ref() != plain.as_slice();
        let raw = raw.into_owned();
        let to_all = to;
        if a.provider == Provider::Proton {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            self.send_proton(a, &a.email, &to_all, &raw)?;
        } else if a.tuta() {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            self.send_tuta(a, &a.email, &to_all, &raw)?;
        } else if a.zero_access() {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            self.send_za(a, &a.email, &to_all, &raw, None)?;
        } else if a.provider == Provider::Jmap {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            // The server's own read receipts (MDN/send, RFC 9007) where it
            // has them: it writes the report and marks the message.
            // Not where it must go encrypted: the server writes it in the
            // clear.
            let by_server = !encrypted
                && self.with_jmap(a, |s| {
                    let Some(id) = super::jmap::jmap_id(a, m) else {
                        return Ok(false);
                    };
                    if !s.has(crate::sync::jmap::MDN) {
                        return Ok(false);
                    }
                    let identity = s.identities()?.into_iter().find(|i| i.covers(&a.email));
                    let Some(identity) = identity else {
                        return Ok(false);
                    };
                    // RFC 9007 §2 with RFC 8098 §3.2.3: the Original-Recipient
                    // the receiving server noted goes in the report too.
                    let (subject, text) = crate::i18n::in_outgoing(|| {
                        (
                            t!("outgoing-read", subject = m.subject),
                            t!("outgoing-your-message-was-displayed", subject = m.subject),
                        )
                    });
                    let mut receipt = crate::sync::jmap::Receipt::displayed(subject, text);
                    receipt.original_recipient = original_recipient.clone();
                    s.send_receipt(id, &identity.id, &receipt)?;
                    Ok(true)
                })?;
            if !by_server {
                self.send_jmap(a, &a.email, &to_all, &raw, &Default::default())?;
            }
        } else if a.native_api() || a.ews() {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            // The report names its recipients itself; the API sends it there.
            if a.gmail_api() {
                self.with_gmail(a, |s| s.send(&raw).map(drop))?;
            } else if a.activesync() {
                self.with_eas(a, |s| s.send(&raw))?;
            } else if a.ews() {
                self.with_ews(a, |s| s.send(&raw, None))?;
            } else {
                self.with_graph(a, |s| s.send(&raw))?;
            }
        } else {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            let s = self.credentials(a)?;
            let secret = if a.oauth { s.access_token } else { s.password };
            // A report goes with the null reverse-path (RFC 8098 §3), so
            // nothing ever answers it.
            crate::sync::smtp::deliver_raw(
                a,
                "",
                &to_all,
                &raw,
                &crate::sync::smtp::Endpoint::of(a),
                &secret,
                &self.tls_connector()?,
            )?;
        }
        self.change_many(
            a,
            std::slice::from_ref(m),
            Change::Mark(Mark::ReceiptHandled),
        )
    }
    /// Declines a read receipt: marks the message $MDNSent without sending.
    pub fn decline_receipt(&self, a: &Account, m: &Mail) -> Result<()> {
        self.change_many(
            a,
            std::slice::from_ref(m),
            Change::Mark(Mark::ReceiptHandled),
        )
    }
    /// The readable source of a message, downloading it first if needed.
    fn readable_source(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        // Mail whose text alone was read ahead of time downloads whole now.
        ensure!(
            m.size as usize <= large::MAX_DOWNLOAD,
            t!("manage-extras-this-message-is-too-large-to")
        );
        let raw = self.original(a, m)?;
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        // Handed over, not copied, where nothing decrypts it.
        Ok(self.plaintext(a, raw)?.1)
    }
    /// Saves `m`'s attachments as files for draft `draft`, so a forward
    /// carries them. Downloads the message (or, when it is too large to
    /// keep, each attachment) as needed.
    pub fn forward_files(
        &self,
        a: &Account,
        m: &Mail,
        draft: &str,
    ) -> Result<Vec<std::path::PathBuf>> {
        let dir = self.draft_files(draft);
        let mut used = std::collections::HashSet::new();
        let mut out = Vec::new();
        let mut save = |name: &str, bytes: &[u8], i: usize| -> Result<()> {
            crate::sys::fs::create_dir_all(&dir)?;
            let name: String = std::path::Path::new(name)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .filter(|n| !n.is_empty() && n != "." && n != "..")
                .unwrap_or_else(|| format!("attachment-{}", i + 1));
            let path = dir.join(distinct_name(&name, &mut used));
            // Sealed while the database is encrypted (`sealed_files`).
            crate::manage::sealed_files::write(&path, bytes)?;
            out.push(path);
            Ok(())
        };
        if m.partial || m.size as usize > large::MAX_DOWNLOAD {
            let current = self.read(a, m)?;
            for (i, attachment) in current.attachments().iter().enumerate() {
                let bytes = self.attachment(a, &current, attachment.part)?;
                save(&attachment.name, &bytes, i)?;
            }
            return Ok(out);
        }
        let plain = self.readable_source(a, m)?;
        drop(save);
        self.source_files(a, &plain, m, draft)
    }
    /// Saves the attachments of `plain`, the readable source of `m`, as
    /// files for draft `draft` (`forward_files`, and rules forwarding mail
    /// just sent).
    pub(super) fn source_files(
        &self,
        a: &Account,
        plain: &[u8],
        m: &Mail,
        draft: &str,
    ) -> Result<Vec<std::path::PathBuf>> {
        let dir = self.draft_files(draft);
        let mut used = std::collections::HashSet::new();
        let mut out = Vec::new();
        let parsed = mailparse::parse_mail(plain)?;
        // Numbered as the reader lists them: a multilingual message's files
        // are those of the language it's shown in.
        let (folder, remote) = (m.folder, &m.remote_folder);
        let read = self.read_as(m);
        let listed =
            crate::sync::mime::parse_message_as(plain, a, &m.id, folder, remote, m.uid, read)?;
        for (i, attachment) in listed.attachments().iter().enumerate() {
            let Ok(bytes) = crate::sync::mime::part_bytes(&parsed, attachment.part) else {
                continue;
            };
            crate::sys::fs::create_dir_all(&dir)?;
            let name: String = std::path::Path::new(&attachment.name)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .filter(|n| !n.is_empty() && n != "." && n != "..")
                .unwrap_or_else(|| format!("attachment-{}", i + 1));
            let path = dir.join(distinct_name(&name, &mut used));
            // Sealed while the database is encrypted (`sealed_files`).
            crate::manage::sealed_files::write(&path, &bytes)?;
            out.push(path);
        }
        Ok(out)
    }
    /// Saves `m` itself as a file (message/rfc822, `.eml`) for draft
    /// `draft`, to forward it as an attachment.
    pub fn forward_as_attachment(
        &self,
        a: &Account,
        m: &Mail,
        draft: &str,
    ) -> Result<std::path::PathBuf> {
        let plain = self.readable_source(a, m)?;
        let dir = self.draft_files(draft);
        crate::sys::fs::create_dir_all(&dir)?;
        let stem: String = m
            .subject
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || " -_.,()".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .take(60)
            .collect::<String>()
            .trim()
            .to_owned();
        let stem = if stem.is_empty() {
            "Forwarded message".to_owned()
        } else {
            stem
        };
        let path = dir.join(format!("{stem}.eml"));
        crate::manage::sealed_files::write(&path, &plain)?;
        Ok(path)
    }
    /// `m` as a new draft `id` (Edit as New): its recipients (To, Cc, and
    /// Bcc where its copy kept them), subject, text and formatting, with
    /// its attachments and the pictures its HTML shows as the draft's
    /// files. The draft answers and forwards nothing (no In-Reply-To or
    /// References, and `m` isn't marked once it is sent). `m` may come from
    /// anyone, so only what it shows is taken (`draft_parts`). Downloads
    /// the message (or, when it is too large to keep, each attachment) as
    /// needed. `id` must be new: should reading fail, its files' folder
    /// is removed.
    pub fn draft_as_new(&self, a: &Account, m: &Mail, id: &str) -> Result<Draft> {
        let made = self.made_as_new(a, m, id);
        if made.is_err() {
            // Files saved before it failed belong to no draft.
            let _ = crate::sys::fs::remove_dir_all(self.draft_files(id));
        }
        made
    }
    fn made_as_new(&self, a: &Account, m: &Mail, id: &str) -> Result<Draft> {
        let mut d = if m.partial || m.size as usize > large::MAX_DOWNLOAD {
            self.large_draft_as_new(a, m, id)?
        } else {
            let plain = self.readable_source(a, m)?;
            // Mail this app can't open stays sealed: there'd be nothing of
            // it to write but its encrypted part.
            ensure!(
                crate::manage::crypto::encrypted_part(&plain).is_none()
                    && !crate::manage::crypto::sender_encrypted(&plain),
                t!("manage-extras-this-message-couldnt-be-decrypted-to")
            );
            self.draft_parts(a, id, &plain, false)?
        };
        // RFC 9788 §6.1: the real subject, not a hidden one's "...".
        if d.subject.trim() == crate::manage::openpgp::HIDDEN_SUBJECT {
            d.subject = self.real_subject(m);
        }
        // A new message of its own, in no thread.
        d.id = id.to_owned();
        d.account = a.id.clone();
        d.reply_id.clear();
        d.references.clear();
        d.original.clear();
        d.forwarding = false;
        d.remote = None;
        d.uploaded.clear();
        d.send_at = None;
        d.send_error.clear();
        d.outbox = None;
        Ok(d)
    }
    /// `draft_as_new` of mail too large to download whole: its text and
    /// HTML as read from its parts, the pictures its HTML shows that were
    /// found with it, and each attachment downloaded by itself.
    fn large_draft_as_new(&self, a: &Account, m: &Mail, id: &str) -> Result<Draft> {
        let current = self.read(a, m)?;
        let mut d = Draft {
            id: id.to_owned(),
            account: a.id.clone(),
            to: current.to.to_string(),
            cc: current.cc().to_owned(),
            subject: current.subject.clone(),
            body: current.body.clone().unwrap_or_default(),
            ..Draft::default()
        };
        d.attachments = self.forward_files(a, &current, id)?;
        let Some(html) = current.html.as_deref().filter(|h| !h.trim().is_empty()) else {
            return Ok(d);
        };
        // Its `cid:` pictures, as files of the draft.
        let mut pictures: Vec<(String, String)> = Vec::new();
        let mut used: std::collections::HashSet<String> = d
            .attachments
            .iter()
            .filter_map(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_lowercase())
            .collect();
        let doc = crate::manage::richtext::html::parse(html, false);
        let dir = self.draft_files(id);
        for block in &doc.blocks {
            for (_, image) in block.images() {
                let src = image.src.trim();
                let Some(cid) = src
                    .get(..4)
                    .filter(|p| p.eq_ignore_ascii_case("cid:"))
                    .map(|_| &src[4..])
                else {
                    continue;
                };
                let cid = percent_encoding::percent_decode_str(cid)
                    .decode_utf8_lossy()
                    .trim()
                    .to_lowercase();
                if cid.is_empty() || pictures.iter().any(|(c, _)| *c == cid) {
                    continue;
                }
                let Some(bytes) = current.inline.get(&format!("cid:{cid}")) else {
                    continue;
                };
                // Pictures only: a part that isn't one is left as it was.
                let Ok(format) = image::guess_format(&bytes) else {
                    continue;
                };
                let extension = format.extensions_str().first().copied().unwrap_or("png");
                let name = distinct_name(
                    &format!("image-{}.{extension}", pictures.len() + 1),
                    &mut used,
                );
                crate::sys::fs::create_dir_all(&dir)?;
                let path = dir.join(&name);
                // Sealed while the database is encrypted (`sealed_files`).
                crate::manage::sealed_files::write(&path, &bytes)?;
                d.attachments.push(path);
                pictures.push((cid, name));
            }
        }
        let (html, text) = super::draft_html(html, &pictures);
        d.formatted = true;
        d.html = html;
        d.body = text;
        Ok(d)
    }
    /// Where the account's filter server is: ManageSieve on the incoming
    /// server's host.
    fn sieve_endpoint(&self, a: &Account) -> sieve::Endpoint {
        // Where the IMAP server says its filter server is (IMAPSIEVE=,
        // RFC 6785 §3), within its own domain; else where the domain says
        // (RFC 5804 §1.8: SRV `_sieve._tcp`), when that's in the domain
        // itself, as for JMAP: DNS isn't authenticated. Else the incoming
        // server, on 4190.
        let advertised = if a.imap() {
            self.with_imap(a, |c| c.imapsieve_server()).ok().flatten()
        } else {
            None
        }
        .filter(|(host, _)| {
            url::Url::parse(&format!("imap://{host}/"))
                .is_ok_and(|u| crate::sync::transport::may_follow(&a.incoming_host, &u))
        });
        let (host, port) = advertised
            .or_else(|| {
                crate::sync::discover::domain(&a.email).and_then(|domain| {
                    crate::sync::auth::srv(&format!("_sieve._tcp.{domain}"))
                        .ok()?
                        .into_iter()
                        .find(|(host, _)| host == &domain || host.ends_with(&format!(".{domain}")))
                })
            })
            .unwrap_or_else(|| (a.incoming_host.clone(), sieve::PORT));
        sieve::Endpoint {
            host,
            port,
            user: a.login().to_owned(),
            oauth: a.oauth,
            kerberos: a.kerberos,
            client_certificate: (!a.client_certificate.is_empty()).then(|| a.id.clone()),
            route: Some(a.id.clone()),
            act_as: a.authzid().to_owned(),
        }
    }
    /// Whether the account's provider might have a filter server. Gmail,
    /// Outlook and POP3 accounts don't offer ManageSieve; a JMAP server may
    /// offer JMAP for Sieve Scripts.
    pub fn may_filter(a: &Account) -> bool {
        // Gmail's filters and Microsoft 365's inbox rules, through their
        // APIs; Proton's Sieve filters and auto-responder, and Tuta's inbox
        // rules and out-of-office reply, through theirs.
        a.native_api()
            || (a.ews() && !a.activesync())
            || a.provider == Provider::Jmap
            || a.provider == Provider::Proton
            || a.tuta()
            || a.provider == Provider::Imap
                && !matches!(
                    a.service,
                    Service::ICloud | Service::ProtonBridge | Service::Zoho
                )
    }
    /// The account's server-side filters and vacation reply. Changes made
    /// offline go to the server first; offline, filters saved then that
    /// haven't reached it are shown as they will be.
    pub fn filters(&self, a: &Account) -> Result<sieve::State> {
        ensure!(
            Self::may_filter(a),
            t!("manage-extras-this-mail-service-doesnt-offer-server")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let result = self.online(a, |_| self.filters_now(a), || self.filters_now(a));
        match result {
            Ok(state) => {
                self.note_filters_meta(a, &state);
                Ok(state)
            }
            Err(e) if crate::sync::retry::later(&e) => match self.waiting_filters(a) {
                Some(filters) => Ok(self.queued_filters_state(a, filters)),
                None => Err(e),
            },
            Err(e) => Err(e),
        }
    }
    /// `filters`, asked of the server. Callers hold the lock.
    fn filters_now(&self, a: &Account) -> Result<sieve::State> {
        if a.provider == Provider::Jmap {
            return self.filters_jmap(a);
        }
        if a.provider == Provider::Proton {
            return self.filters_proton(a);
        }
        if a.tuta() {
            return self.filters_tuta(a);
        }
        if a.gmail_api() {
            return self.filters_gmail(a);
        }
        if a.graph() {
            return self.filters_graph(a);
        }
        if a.ews() {
            return self.filters_ews(a);
        }
        let s = self.credentials(a)?;
        let secret = if a.oauth { s.access_token } else { s.password };
        let mut state = sieve::load(&self.sieve_endpoint(a), &secret, &self.tls_connector()?)?;
        // RFC 9042: rules follow folders renamed since they were saved.
        if let Ok(ids) = self.store.mailbox_ids(&a.id) {
            sieve::follow_renames(&mut state.filters, &ids);
        }
        Ok(state)
    }
    /// Saves the account's server-side filters and vacation reply. The
    /// vacation reply answers mail to the account's own addresses.
    /// Offline, they are saved with the next connection (`State::queued`).
    pub fn save_filters(&self, a: &Account, filters: &sieve::Filters) -> Result<sieve::State> {
        ensure!(
            Self::may_filter(a),
            t!("manage-extras-this-mail-service-doesnt-offer-server")
        );
        // Gmail's filters and Microsoft's and Tuta's inbox rules aren't Sieve.
        ensure!(
            filters.raw.is_none()
                || a.imap()
                || a.provider == Provider::Jmap
                || a.provider == Provider::Proton,
            t!("manage-extras-this-server-runs-no-sieve-scripts")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let result = self.online(
            a,
            |_| self.save_filters_now(a, filters),
            || self.save_filters_now(a, filters),
        );
        match result {
            Ok(state) => {
                self.note_filters_meta(a, &state);
                Ok(state)
            }
            Err(e) if crate::sync::retry::later(&e) => {
                self.queue_filters(a, filters)?;
                Ok(self.queued_filters_state(a, filters.clone()))
            }
            Err(e) => Err(e),
        }
    }
    /// `save_filters`, on the server. Callers hold the lock.
    pub(super) fn save_filters_now(
        &self,
        a: &Account,
        filters: &sieve::Filters,
    ) -> Result<sieve::State> {
        let addresses = Self::filter_addresses(a);
        if a.provider == Provider::Jmap {
            return self.save_filters_jmap(a, filters, &addresses);
        }
        if a.provider == Provider::Proton {
            return self.save_filters_proton(a, filters, &addresses);
        }
        // Gmail's filters and Microsoft's inbox rules aren't Sieve.
        ensure!(
            filters.raw.is_none() || a.imap(),
            t!("manage-extras-this-server-runs-no-sieve-scripts")
        );
        if a.gmail_api() {
            return self.save_filters_gmail(a, filters);
        }
        if a.graph() {
            return self.save_filters_graph(a, filters);
        }
        if a.ews() {
            return self.save_filters_ews(a, filters);
        }
        if a.tuta() {
            return self.save_filters_tuta(a, filters);
        }
        let s = self.credentials(a)?;
        let secret = if a.oauth { s.access_token } else { s.password };
        // RFC 9042: the folders' ids, where the server has OBJECTID.
        let mut filters = filters.clone();
        sieve::note_mailbox_ids(&mut filters, &self.store.mailbox_ids(&a.id)?);
        sieve::save(
            &self.sieve_endpoint(a),
            &secret,
            &self.tls_connector()?,
            &filters,
            &addresses,
        )
    }
    /// The addresses the vacation reply answers for: the account's and its
    /// identities'.
    pub fn filter_addresses(a: &Account) -> Vec<String> {
        let mut addresses = vec![a.email.clone()];
        for i in &a.identities {
            let email = i.email.trim();
            if !email.is_empty() && !addresses.iter().any(|x| x.eq_ignore_ascii_case(email)) {
                addresses.push(email.to_owned());
            }
        }
        addresses
    }
    /// Has the account's filter server check Picacho's script for
    /// `filters` without saving it: for a script written by hand.
    pub fn check_filters(&self, a: &Account, filters: &sieve::Filters) -> Result<sieve::Checked> {
        ensure!(
            Self::may_filter(a)
                && (a.provider == Provider::Jmap || a.provider == Provider::Proton || a.imap()),
            t!("manage-extras-this-server-runs-no-sieve-scripts")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let addresses = Self::filter_addresses(a);
        if a.provider == Provider::Jmap {
            return self.check_filters_jmap(a, filters, &addresses);
        }
        if a.provider == Provider::Proton {
            return self.check_filters_proton(a, filters, &addresses);
        }
        let s = self.credentials(a)?;
        let secret = if a.oauth { s.access_token } else { s.password };
        sieve::check(
            &self.sieve_endpoint(a),
            &secret,
            &self.tls_connector()?,
            filters,
            &addresses,
        )
    }
    /// The server's notes for its users (METADATA), where it has any.
    pub fn server_notes(&self, a: &Account) -> Result<ServerNotes> {
        if !a.imap() {
            return Ok(ServerNotes::default());
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let ext = c.extensions()?;
            // Notes on messages go in annotations from now on, or not.
            self.note_annotate(a, ext.annotate);
            let mut notes = ServerNotes {
                folder_notes: ext.metadata,
                message_notes: ext.annotate,
                folder_filters: ext.imapsieve,
                server_searches: ext.filters && ext.metadata_server,
                url_keys: ext.urlauth,
                storage_limits: ext.quota && ext.quota_set,
                ..Default::default()
            };
            if !ext.metadata_server {
                return Ok(notes);
            }
            for (entry, value) in get_metadata(&mut c.session, "", &SERVER_NOTES)? {
                let value = value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
                match entry.as_str() {
                    "/shared/comment" => notes.comment = value,
                    "/shared/admin" => notes.admin = value,
                    _ => {}
                }
            }
            Ok(notes)
        })
    }
}

/// More IMAP extensions: folder comments with the listing (LIST-METADATA,
/// RFC 9590), filters run on a folder's events (IMAPSIEVE, RFC 6785),
/// searches kept on the server (FILTERS, RFC 5466) and notes on single
/// messages (ANNOTATE, RFC 5257), shown in an account's Settings and the
/// reader; decoded parts by URL (URLAUTH=BINARY, RFC 5524), for links to
/// them opened from mail; attachments converted by the server (CONVERT,
/// RFC 5259), for the preview; lists sorted by the names shown
/// (SORT=DISPLAY, RFC 5957); and new credentials on the same connection
/// (UNAUTHENTICATE, RFC 8437), used when an account signs in again.
impl Backend {
    /// Each folder's comment (`/shared/comment`, and the person's own
    /// `/private/comment` before it), from one listing where the server has
    /// LIST-METADATA, else asked folder by folder.
    pub fn folder_comments(&self, a: &Account) -> Result<Vec<(String, String)>> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let ext = c.extensions()?;
            ensure!(
                ext.metadata,
                t!("manage-extras-this-server-keeps-no-folder-notes")
            );
            let entries = ["/private/comment", "/shared/comment"];
            let comment_of = |values: &[(String, Option<String>)]| {
                entries.iter().find_map(|e| {
                    values
                        .iter()
                        .find(|(k, v)| k == e && v.as_deref().is_some_and(|v| !v.trim().is_empty()))
                        .and_then(|(_, v)| v.clone())
                })
            };
            if ext.list_metadata {
                let utf8 = c.enabled.utf8;
                return Ok(crate::sync::transport::list_extras(
                    &mut c.session,
                    "*",
                    false,
                    &entries,
                    utf8,
                )?
                .into_iter()
                .filter_map(|l| comment_of(&l.metadata).map(|v| (l.name, v)))
                .collect());
            }
            let names: Vec<String> = c.names(false)?.iter().map(|n| n.name.clone()).collect();
            let mut out = Vec::new();
            for name in names {
                let wire = c.wire(&name);
                let values = get_metadata(&mut c.session, &wire, &entries)?;
                if let Some(v) = comment_of(&values) {
                    out.push((name, v));
                }
            }
            Ok(out)
        })
    }
    /// The filter (a Sieve script on the account's filter server) run when
    /// mail comes into the account's `folder` (IMAPSIEVE, RFC 6785 §3.1).
    pub fn folder_filter(&self, a: &Account, folder: Folder) -> Result<Option<String>> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            ensure!(
                c.extensions()?.imapsieve,
                t!("manage-extras-this-server-doesnt-run-filters-for")
            );
            let name = crate::sync::transport::resolve_in(c.names(false)?, a.provider, folder)?;
            let wire = c.wire(&name);
            crate::sync::transport::mailbox_script(&mut c.session, &wire)
        })
    }
    /// Has the filter `script` run when mail comes into `folder`, or no
    /// filter (`None`); a spam-learning script on Junk is the usual one.
    pub fn set_folder_filter(
        &self,
        a: &Account,
        folder: Folder,
        script: Option<&str>,
    ) -> Result<()> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            ensure!(
                c.extensions()?.imapsieve,
                t!("manage-extras-this-server-doesnt-run-filters-for")
            );
            let name = crate::sync::transport::resolve_in(c.names(false)?, a.provider, folder)?;
            let wire = c.wire(&name);
            let (ext, literals) = (c.extensions()?, c.literals());
            let strings = crate::sync::transport::Strings {
                ext: &ext,
                utf8: c.enabled.utf8,
                literals: literals.as_ref(),
            };
            crate::sync::transport::set_mailbox_script(&mut c.session, &strings, &wire, script)
        })
    }
    /// Keeps a search on the server by name (FILTERS, RFC 5466), as IMAP
    /// search keys made from Picacho's search text; `None` removes it.
    pub fn save_server_search(&self, a: &Account, name: &str, text: Option<&str>) -> Result<bool> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let ext = c.extensions()?;
            ensure!(
                ext.filters && ext.metadata_server,
                t!("manage-extras-this-server-cant-keep-searches")
            );
            let criteria = match text {
                Some(t) => Some(crate::sync::transport::search_string(
                    t,
                    &ext,
                    c.enabled.utf8,
                )?),
                None => None,
            };
            let criteria = criteria.map(|c| format!("TEXT {c}"));
            let literals = c.literals();
            let strings = crate::sync::transport::Strings {
                ext: &ext,
                utf8: c.enabled.utf8,
                literals: literals.as_ref(),
            };
            crate::sync::transport::set_filter(
                &mut c.session,
                &strings,
                name,
                criteria.as_deref().zip(text),
            )
        })
    }
    /// The searches kept on the account's server (FILTERS, RFC 5466), by
    /// name: kept here, by other mail apps, or by the server's own tools.
    pub fn kept_searches(&self, a: &Account) -> Result<Vec<KeptSearch>> {
        ensure!(a.imap(), t!("manage-extras-this-server-cant-keep-searches"));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let ext = c.extensions()?;
            ensure!(
                ext.filters && ext.metadata_server,
                t!("manage-extras-this-server-cant-keep-searches")
            );
            Ok(crate::sync::transport::named_filters(&mut c.session)?
                .into_iter()
                .map(|f| KeptSearch {
                    name: f.name,
                    criteria: f.criteria,
                    description: f.description,
                    shared: f.shared,
                })
                .collect())
        })
    }
    /// What a search kept on the server finds in `mailbox` (SEARCH's
    /// FILTER key, RFC 5466 §3.2), the newest `limit` of it: the server
    /// runs the search as it was kept, whoever kept it. All Mail and
    /// Starred look in the account's folders as a server search does
    /// (Starred only at flagged mail). Matches not listed yet are fetched
    /// (headers only) and kept like other mail.
    pub fn run_server_search(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        name: &str,
        limit: usize,
    ) -> Result<ServerResults> {
        ensure!(a.imap(), t!("manage-extras-this-server-cant-keep-searches"));
        ensure!(
            mailbox.folder() != Folder::Drafts,
            t!("manage-remote-search-drafts-are-searched-on-this-computer")
        );
        let mut criteria = crate::sync::transport::filter_criteria(name)?;
        if mailbox.folder() == Folder::Starred {
            criteria.push_str(" FLAGGED");
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            ensure!(
                c.extensions()?.filters,
                t!("manage-extras-this-server-cant-keep-searches")
            );
            let names = c.names(false)?.to_vec();
            let remotes = super::remote_search::search_targets(&names, a, mailbox, true, &[])?;
            let mut out = self.search_remotes(c, a, mailbox, remotes, &criteria, limit)?;
            out.mails.sort_by(Mail::newest_first);
            // The same message in two folders (a copy in Archive) once.
            let mut seen = std::collections::HashSet::new();
            let before = out.mails.len();
            out.mails.retain(|m| {
                seen.insert(if m.message_id.is_empty() {
                    m.id.clone()
                } else {
                    m.message_id.clone()
                })
            });
            out.total = out.total.saturating_sub(before - out.mails.len());
            out.mails.truncate(limit);
            Ok(out)
        })
    }
    /// A part named by an authorized IMAP URL: a link to
    /// `imap://…;URLAUTH=…` opened from mail (`url_account` chooses whose
    /// server). Decoded by the server where it can (URLFETCH … BINARY, RFC
    /// 5524); else as URLFETCH gives it (RFC 4467 §7), a part in its
    /// transfer encoding, decoded here where that is unmistakably base64
    /// (`decoded_base64`).
    pub fn fetch_url_part(&self, a: &Account, url: &str) -> Result<Option<Vec<u8>>> {
        ensure!(
            crate::sync::transport::fetchable_url(url),
            t!("manage-extras-not-an-imap-link")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let ext = c.extensions()?;
            if ext.urlauth_binary {
                return crate::sync::transport::urlfetch_binary(&mut c.session, url);
            }
            ensure!(
                ext.urlauth,
                t!("manage-extras-this-server-cant-send-decoded-parts")
            );
            let data = crate::sync::transport::urlfetch(&mut c.session, url)?;
            Ok(data.map(|d| {
                if crate::sync::transport::url_names_part(url) {
                    decoded_base64(&d).unwrap_or(d)
                } else {
                    d
                }
            }))
        })
    }
    /// Revokes every link the account's IMAP server authorized (RESETKEY,
    /// RFC 4467): links handed to other servers and people stop working.
    pub fn reset_url_keys(&self, a: &Account) -> Result<()> {
        ensure!(a.imap(), t!("manage-extras-this-server-cant-revoke-links"));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            ensure!(
                c.extensions()?.urlauth,
                t!("manage-extras-this-server-cant-revoke-links")
            );
            crate::sync::transport::reset_url_keys(&mut c.session)
        })
    }
    /// The inbox's quota roots and their limits (GETQUOTAROOT, then
    /// GETQUOTA for a root the server named without them; RFC 9208).
    pub fn quota_roots(&self, a: &Account) -> Result<Vec<crate::sync::transport::QuotaRoot>> {
        if !a.imap() {
            return Ok(Vec::new());
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            if !c.extensions()?.quota {
                return Ok(Vec::new());
            }
            crate::sync::transport::quota_roots(&mut c.session, "INBOX")
        })
    }
    /// Sets quota root `root`'s storage limit to `kib` KiB, or lifts it
    /// (`None`), keeping its limit on messages (SETQUOTA, RFC 9208 §4.1;
    /// it replaces all of a root's limits). Returns the root as the server
    /// then says it is (GETQUOTA).
    pub fn set_storage_limit(
        &self,
        a: &Account,
        root: &str,
        kib: Option<u64>,
    ) -> Result<crate::sync::transport::QuotaRoot> {
        ensure!(
            a.imap(),
            t!("manage-extras-this-server-doesnt-let-limits-be-set")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let ext = c.extensions()?;
            ensure!(
                ext.quota && ext.quota_set,
                t!("manage-extras-this-server-doesnt-let-limits-be-set")
            );
            let now = crate::sync::transport::get_quota(&mut c.session, root)?;
            let mut limits: Vec<(&str, u64)> = Vec::new();
            if let Some(kib) = kib {
                limits.push(("STORAGE", kib));
            }
            if let Some((_, messages)) = now.and_then(|q| q.messages) {
                limits.push(("MESSAGE", messages));
            }
            crate::sync::transport::set_quota(&mut c.session, root, &limits)?;
            Ok(crate::sync::transport::QuotaRoot {
                name: root.to_owned(),
                quota: crate::sync::transport::get_quota(&mut c.session, root)?,
            })
        })
    }
    /// Notes whether the account's IMAP server converts parts (CONVERT),
    /// as learned on connecting, for the reader to offer a preview of
    /// attachments only it can convert. Memory only: the reader asks as it
    /// draws, and an account's first connection comes with its first sync.
    pub(super) fn note_convert_offer(&self, a: &Account, convert: bool) {
        self.convert_offers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(a.id.clone(), convert);
    }
    /// Whether the account's IMAP server, when last connected to in this
    /// session, converted parts (CONVERT, RFC 5259).
    pub fn offers_conversion(&self, a: &Account) -> bool {
        a.imap()
            && self
                .convert_offers
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&a.id)
                .copied()
                .unwrap_or(false)
    }
    /// An attachment converted by its IMAP server to something the preview
    /// shows (CONVERT, RFC 5259): a PDF where the server can make one, else
    /// plain text (UTF-8), else HTML. `None` where it can convert it to
    /// none of them. The message needn't be downloaded: only its part's
    /// section is needed, asked from its structure where it isn't known.
    pub fn converted_attachment(
        &self,
        a: &Account,
        item: &crate::manage::attachments::Item,
    ) -> Result<Option<Converted>> {
        let m = &item.mail;
        let attachment = item.attachment();
        ensure!(
            a.imap()
                && m.uid != 0
                && !m.remote_folder.is_empty()
                // The server knows the part a file is packed in, not the file.
                && !crate::sync::mime::is_nested(attachment.part),
            t!("manage-extras-this-server-cant-convert")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            ensure!(
                c.extensions()?.convert,
                t!("manage-extras-this-server-cant-convert")
            );
            let (_, m) = &c.here(m)?;
            let section = if attachment.section.is_empty() {
                let leaves = crate::sync::transport::structure(&mut c.session, m.uid)?;
                // The part as listed here: same place, and the same type or
                // name, so another part is never converted in its stead.
                let leaf = leaves
                    .get(attachment.part)
                    .filter(|l| {
                        l.mime.eq_ignore_ascii_case(attachment.mime.trim())
                            || l.filename.as_deref() == Some(attachment.name.as_str())
                    })
                    .with_context(|| t!("manage-backend-attachment-not-found"))?;
                leaf.section.clone()
            } else {
                attachment.section.clone()
            };
            let offered =
                crate::sync::transport::available_conversions(&mut c.session, m.uid, &section)?;
            let own = attachment.mime.to_ascii_lowercase();
            let Some(to) = CONVERT_TO
                .iter()
                .find(|t| **t != own && offered.iter().any(|o| o == *t))
            else {
                return Ok(None);
            };
            Ok(crate::sync::transport::convert_part(
                &mut c.session,
                m.uid,
                &section,
                to,
                crate::manage::preview::MAX_FILE,
            )?
            .map(|bytes| Converted {
                bytes,
                mime: (*to).to_owned(),
            }))
        })
    }
    /// A mailbox's messages in the server's order `by` (SORT, RFC 5256):
    /// by sender or recipient the names shown (DISPLAYFROM and DISPLAYTO,
    /// RFC 5957), by subject without "Re:", by size; `descending` from Z
    /// to A or largest first. The server knows every message the mailbox
    /// has, listed here or not, and orders names as other mail apps on the
    /// account do. `None` where the server can't sort so: by a name, a
    /// server without SORT=DISPLAY would sort by the address instead. A
    /// JMAP server is asked with Email/query's `sort` (`jmap_server_order`).
    pub fn server_order(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        by: SortBy,
        descending: bool,
    ) -> Result<Option<MailboxOrder>> {
        if mailbox.folder().is_virtual() {
            return Ok(None);
        }
        if a.provider == Provider::Jmap {
            return self.jmap_server_order(a, mailbox, by, descending);
        }
        if !a.imap() {
            return Ok(None);
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let ext = c.extensions()?;
            if !ext.sort || (by.needs_display() && !ext.sort_display) {
                return Ok(None);
            }
            let remote = remote_name(c.names(false)?, a, mailbox)?;
            let selected = c.select(&remote)?;
            let prefix = format!("{}:{remote}:{}:", a.id, selected.validity);
            if selected.exists == 0 {
                return Ok(Some(MailboxOrder {
                    prefix,
                    remote,
                    uids: Vec::new(),
                    ids: Vec::new(),
                    complete: true,
                }));
            }
            let (uids, complete) = crate::sync::transport::sorted_by(
                &mut c.session,
                by,
                descending,
                "ALL",
                MOST_ORDERED,
            )?;
            Ok(Some(MailboxOrder {
                prefix,
                remote,
                uids,
                ids: Vec::new(),
                complete,
            }))
        })
    }
    /// Signs the account's open connection in again with `password`
    /// without a new connection (UNAUTHENTICATE, RFC 8437), where the
    /// server has it; else the account's connections are closed so the
    /// next one signs in anew. For when its password changed: the caller
    /// holds the account's lock. Says whether the connection was kept.
    pub(super) fn sign_in_again(&self, a: &Account, password: &str) -> bool {
        let kept = a.imap()
            && !a.oauth
            && !a.kerberos
            && !password.is_empty()
            && self.pooled_connection(a).is_some_and(|mut c| {
                let again = c.extensions().is_ok_and(|e| e.unauthenticate)
                    && crate::sync::transport::sign_in_again(
                        &mut c.session,
                        a.login(),
                        a.authzid(),
                        password,
                    )
                    .is_ok()
                    // What was learned and turned on for the other sign-in
                    // goes; ENABLE is sent again.
                    && c.signed_in_again().is_ok();
                if again {
                    self.pool_connection(a, c);
                } else {
                    let _ = c.session.logout();
                }
                again
            });
        if kept {
            // The rest (JMAP sessions and the like) hold the old password.
            self.forget_sessions_but_imap(&a.id);
        } else {
            self.disconnect(&a.id);
        }
        kept
    }
}

/// Mail waiting at a relay for a domain whose own server is only
/// sometimes connected: asked to be sent on (ETRN, RFC 1985), or taken over
/// this connection (ODMR's ATRN, RFC 2645) into the account's inbox.
/// Settings offers it once the outgoing server was seen offering either.
impl Backend {
    /// The domains whose mail waits at the account's relay.
    pub fn relay_domains(&self, account: &str) -> Vec<String> {
        self.store
            .preference(&format!("relay_domains:{account}"))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
    /// Keeps the domains whose mail waits at the account's relay; each a
    /// domain name.
    pub fn set_relay_domains(&self, account: &str, domains: &[String]) -> Result<()> {
        for d in domains {
            ensure!(
                !d.is_empty()
                    && d.len() <= 253
                    && d.contains('.')
                    && d.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-.".contains(c)),
                t!("sync-smtp-thats-not-a-domain-name")
            );
        }
        let key = format!("relay_domains:{account}");
        if domains.is_empty() {
            self.store.remove_preference(&key)
        } else {
            self.store
                .set_preference(&key, &serde_json::to_string(domains)?)
        }
    }
    /// What the account's outgoing server offers for relayed mail, as last
    /// seen when sending: (ETRN, ATRN).
    pub fn relay_offer(&self, account: &str) -> (bool, bool) {
        let v = self
            .store
            .preference(&format!("relay_offer:{account}"))
            .unwrap_or_default();
        (v.contains("etrn"), v.contains("atrn"))
    }
    /// Notes what the outgoing server offered when it last sent mail.
    pub(super) fn note_relay_offer(&self, a: &Account, etrn: bool, atrn: bool) {
        let key = format!("relay_offer:{}", a.id);
        let value = [(etrn, "etrn"), (atrn, "atrn")]
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, n)| *n)
            .collect::<Vec<_>>()
            .join(",");
        if self.store.preference(&key).unwrap_or_default() != value {
            let _ = if value.is_empty() {
                self.store.remove_preference(&key)
            } else {
                self.store.set_preference(&key, &value)
            };
        }
    }
    /// Asks the account's outgoing server to deliver `domain`'s waiting
    /// mail to the domain's own servers now (ETRN). Returns its answer.
    pub fn request_queue_run(&self, a: &Account, domain: &str) -> Result<String> {
        let s = self.credentials(a)?;
        let secret = if a.oauth { s.access_token } else { s.password };
        crate::sync::smtp::request_queue_run(
            &crate::sync::smtp::Endpoint::of(a),
            &secret,
            &self.tls_connector()?,
            domain,
        )
    }
    /// Takes the mail waiting at the account's relay for `domains` (ODMR,
    /// on the outgoing server's host, port 366) and puts it in the account's
    /// inbox on its IMAP server. Returns how many messages came.
    ///
    /// The relay lets go of each message it handed over, so one the inbox
    /// can't take now is kept as a file (`relayed_queue`) and put in first
    /// the next time, before the relay is asked again; never dropped.
    pub fn retrieve_relayed(&self, a: &Account, domains: &[String]) -> Result<usize> {
        ensure!(a.imap(), t!("manage-extras-relayed-mail-goes-to-an-imap"));
        let s = self.credentials(a)?;
        let secret = if a.oauth {
            s.access_token.clone()
        } else {
            s.password.clone()
        };
        let queue = self.relayed_queue(&a.id);
        // What an earlier turn couldn't file goes first; while it can't,
        // the relay keeps the rest.
        let earlier = self.file_queued_relayed(a, &queue)?;
        let mut endpoint = crate::sync::smtp::Endpoint::of(a);
        endpoint.port = crate::sync::smtp::odmr::PORT;
        endpoint.implicit_tls = false;
        let relayed =
            crate::sync::smtp::odmr::retrieve(&endpoint, &secret, &self.tls_connector()?, domains)?;
        if relayed.is_empty() {
            return Ok(earlier);
        }
        let count = relayed.len();
        let mut pending = relayed.into_iter().map(|m| m.data);
        let filed = {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            self.with_imap(a, |c| {
                let inbox =
                    crate::sync::transport::resolve_in(c.names(false)?, a.provider, Folder::Inbox)?;
                let wire = c.wire(&inbox);
                for data in pending.by_ref() {
                    if let Err(e) = c.append_heard(&wire, &data, &[]) {
                        super::write_queued(&queue, &data)?;
                        return Err(e.into());
                    }
                }
                Ok(())
            })
        };
        if let Err(e) = filed {
            // Those not tried (the connection failed, or one before them
            // did) wait with the one refused.
            for data in pending {
                super::write_queued(&queue, &data)?;
            }
            let waiting = Self::relayed_files(&queue).len();
            return Err(e.context(t!("manage-extras-relayed-mail-waits", count = waiting)));
        }
        Ok(earlier + count)
    }
    /// The relayed messages waiting in `queue`, oldest first.
    fn relayed_files(queue: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut files: Vec<std::path::PathBuf> = crate::sys::fs::read_dir(queue)
            .map(|d| {
                d.flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "eml"))
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        files
    }
    /// Puts the relayed messages waiting in `queue` in the inbox, oldest
    /// first, one at a time (each file read alone). Returns how many; an
    /// error where any is still waiting.
    fn file_queued_relayed(&self, a: &Account, queue: &std::path::Path) -> Result<usize> {
        let files = Self::relayed_files(queue);
        if files.is_empty() {
            return Ok(0);
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let mut filed = 0;
        let done = self.with_imap(a, |c| {
            let inbox =
                crate::sync::transport::resolve_in(c.names(false)?, a.provider, Folder::Inbox)?;
            let wire = c.wire(&inbox);
            for path in &files {
                let data = crate::sys::fs::read(path)?;
                c.append_heard(&wire, &data, &[])?;
                let _ = crate::sys::fs::remove_file(path);
                filed += 1;
            }
            Ok(())
        });
        done.map(|()| filed).map_err(|e| {
            e.context(t!(
                "manage-extras-relayed-mail-waits",
                count = files.len() - filed
            ))
        })
    }
}

/// Message tracking (MTRK, RFC 3885; MTQP, RFC 3887): a message sent with
/// delivery receipts through a server that tracks mail is kept with its
/// envelope id and secret, by Message-ID, so the sent message can be asked
/// about later.
impl Backend {
    /// The key a sent message's tracking is kept under.
    fn tracking_key(account: &str) -> String {
        format!("mtrk:{account}")
    }
    /// Each kept tracking of the account's sent mail: (Message-ID, its
    /// transactions' tracking).
    fn trackings(&self, account: &str) -> Vec<(String, Vec<crate::sync::smtp::Tracking>)> {
        self.store
            .preference(&Self::tracking_key(account))
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    /// Keeps how message `message_id`, just sent, is tracked: the last
    /// few hundred messages' (servers keep tracking data for days, RFC
    /// 3885 §3.1).
    pub(super) fn note_tracking(
        &self,
        a: &Account,
        message_id: &str,
        tracking: &[crate::sync::smtp::Tracking],
    ) {
        if message_id.is_empty() || tracking.is_empty() {
            return;
        }
        let mut all = self.trackings(&a.id);
        all.push((message_id.to_owned(), tracking.to_vec()));
        let excess = all.len().saturating_sub(500);
        all.drain(..excess);
        if let Ok(json) = serde_json::to_string(&all) {
            let _ = self.store.set_preference(&Self::tracking_key(&a.id), &json);
        }
    }
    /// How `m` is tracked: a sent message by its Message-ID, a delivery
    /// report by the envelope id it names (`envid`).
    fn tracking_of(&self, m: &Mail, envid: Option<&str>) -> Vec<crate::sync::smtp::Tracking> {
        let bare = |id: &str| {
            id.trim()
                .trim_start_matches('<')
                .trim_end_matches('>')
                .to_ascii_lowercase()
        };
        let wanted = bare(&m.message_id);
        let all = self.trackings(&m.account);
        match envid.filter(|e| !e.is_empty()) {
            Some(envid) => all
                .into_iter()
                .flat_map(|(_, t)| t)
                .filter(|t| t.envid == envid)
                .collect(),
            None if !wanted.is_empty() => all
                .into_iter()
                .rev()
                .find(|(id, _)| bare(id) == wanted)
                .map(|(_, t)| t)
                .unwrap_or_default(),
            None => Vec::new(),
        }
    }
    /// Whether `m` can be tracked: a message sent from here with tracking,
    /// or a delivery report about one (by its envelope id).
    pub fn trackable(&self, m: &Mail, envid: Option<&str>) -> bool {
        !self.tracking_of(m, envid).is_empty()
    }
    /// What became of `m`'s copies (or the copies a delivery report about
    /// it names, by `envid`), asked of the servers that tracked them:
    /// each recipient's furthest known state. Empty where no server knows
    /// of it.
    pub fn track_delivery(
        &self,
        m: &Mail,
        envid: Option<&str>,
    ) -> Result<Vec<crate::sync::smtp::mtqp::Tracked>> {
        let _route = crate::sync::proxy::scope(&m.account);
        let tracking = self.tracking_of(m, envid);
        ensure!(!tracking.is_empty(), t!("sync-smtp-mtqp-not-tracked"));
        let tls = self.tls_connector()?;
        let mut out = Vec::new();
        let mut first_error = None;
        for t in &tracking {
            match crate::sync::smtp::mtqp::track(&t.server, &t.envid, &t.secret, &tls) {
                Ok(found) => out.extend(found.unwrap_or_default()),
                Err(e) => {
                    first_error.get_or_insert(e);
                }
            }
        }
        match first_error {
            Some(e) if out.is_empty() => Err(e),
            _ => Ok(out),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sent_mail_is_tracked_by_message_id_and_envelope_id() -> Result<()> {
        let path = crate::sys::temp_dir().join(format!("picacho-mtrk-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        let mut a = Account::new(Provider::Imap);
        a.email = "ana@example.com".into();
        let tracking = |envid: &str| crate::sync::smtp::Tracking {
            envid: envid.into(),
            secret: "c2VjcmV0".into(),
            server: "smtp.example.com".into(),
        };
        b.note_tracking(
            &a,
            "<M1@example.com>",
            &[tracking("d1@example.com"), tracking("d1-bcc1@example.com")],
        );
        b.note_tracking(&a, "", &[tracking("d2@example.com")]);
        let sent = Mail {
            account: a.id.as_str().into(),
            message_id: "<m1@example.com>".into(),
            ..Default::default()
        };
        assert!(b.trackable(&sent, None));
        assert_eq!(b.tracking_of(&sent, None).len(), 2);
        // A delivery report names one transaction by its envelope id.
        let report = Mail {
            account: a.id.as_str().into(),
            ..Default::default()
        };
        assert_eq!(
            b.tracking_of(&report, Some("d1-bcc1@example.com")),
            [tracking("d1-bcc1@example.com")]
        );
        assert!(!b.trackable(&report, None));
        assert!(!b.trackable(&report, Some("d2@example.com")));
        assert!(b.track_delivery(&report, None).is_err());
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    #[test]
    fn only_unmistakable_base64_is_decoded() {
        use base64::Engine as _;
        let file: Vec<u8> = (0..=255u8).cycle().take(1000).collect();
        let encoded = base64::engine::general_purpose::STANDARD.encode(&file);
        let lines: Vec<&str> = encoded
            .as_bytes()
            .chunks(76)
            .map(|c| std::str::from_utf8(c).unwrap())
            .collect();
        assert_eq!(decoded_base64(lines.join("\r\n").as_bytes()), Some(file));
        // One line, text, or lines of uneven length: left as they came.
        assert_eq!(decoded_base64(b"Test"), None);
        assert_eq!(
            decoded_base64(b"Hello there,\r\nthis is plain text.\r\n"),
            None
        );
        let uneven = format!("{}\r\n{}\r\n{}", lines[0], &lines[1][..72], lines[2]);
        assert_eq!(decoded_base64(uneven.as_bytes()), None);
    }
}
