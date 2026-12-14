//! One signed-in IMAP connection per account, reused between operations.
//!
//! Signing in is the most expensive thing a mail client does to a server,
//! and Gmail limits how often an account may do it. Operations already hold
//! the account lock, so a single connection per account is enough: it is
//! taken out of the pool for an operation and put back when that succeeds.
//! A failed operation drops its connection, since its state is unknown.
use super::*;
use crate::manage::status::Throttled;
use crate::sync::transport::{Extensions, ImapSession, Name, Selected};
use std::time::{Duration, Instant};

/// A connection unused this long is checked with NOOP before it is trusted,
/// so a command that is never replayed (STORE, MOVE) is not sent on a
/// connection the server has already closed.
const CHECK_AFTER: Duration = Duration::from_secs(20);
/// Servers drop idle connections (Gmail after about half an hour); replace
/// ones idle this long instead of waiting for a timeout.
const MAX_IDLE: Duration = Duration::from_secs(10 * 60);
/// Background traffic per Gmail account per day. Gmail allows 2,500 MB of
/// IMAP downloads a day and slows the account to a crawl past it; this
/// leaves room for opening messages and for the user's other mail apps.
pub(super) const GMAIL_DAILY_BUDGET: u64 = 1024 * 1024 * 1024;
/// First pause after the server reports a limit; doubles while it persists.
const FIRST_PAUSE: Duration = Duration::from_secs(10 * 60);
const LONGEST_PAUSE: Duration = Duration::from_secs(4 * 60 * 60);
/// A mailbox's size on its server (`Connection::folder_sizes`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct FolderSize {
    /// As the cache names it.
    pub(super) name: String,
    pub(super) bytes: u64,
    /// Messages marked \\Deleted (STATUS DELETED), where the server says.
    pub(super) deleted: Option<u64>,
    /// The storage they take, in KiB (STATUS DELETED-STORAGE).
    pub(super) deleted_kib: Option<u64>,
}

/// The most times one FETCH is taken up where the server stopped it
/// (MESSAGELIMIT): each goes below the last, so a mailbox's worth.
const MAX_CONTINUED: usize = 10_000;
/// How long a mailbox's rights (MYRIGHTS) are trusted before asking again.
/// They rarely change, and the server still refuses what isn't allowed.
const RIGHTS_FOR: Duration = Duration::from_secs(5 * 60);

pub(super) struct Connection {
    pub(super) session: ImapSession,
    extensions: Option<Extensions>,
    names: Option<Vec<Name>>,
    /// The server's namespaces, once asked (NAMESPACE; empty where it has
    /// none or its reply couldn't be used).
    namespaces: Option<crate::sync::transport::Namespaces>,
    /// Only subscribed folders are listed (the account's setting).
    pub(super) subscribed_only: bool,
    /// Each folder's counters from the last listing, where the server
    /// sends them with it (LIST-STATUS).
    pub(super) statuses: std::collections::HashMap<String, crate::sync::transport::FolderStatus>,
    /// Rights by mailbox, as MYRIGHTS gave them and when.
    rights: std::collections::HashMap<String, (Option<String>, Instant)>,
    /// Each mailbox's own APPENDLIMIT, once asked (`None`: no limit there).
    append_limits: std::collections::HashMap<String, Option<u64>>,
    selected: Option<Selected>,
    used: Instant,
    /// What ENABLE turned on (QRESYNC, UTF8=ACCEPT, UIDONLY).
    pub(super) enabled: crate::sync::transport::Enabled,
    /// A copy of what the server sends, when asked (`heard`).
    tap: Option<crate::sync::stream::Tap>,
    /// `[ALERT]`s the server sent that haven't been shown yet.
    pub(super) alerts: Vec<String>,
}
impl Connection {
    pub(super) fn new(session: ImapSession) -> Self {
        Self {
            session,
            extensions: None,
            names: None,
            namespaces: None,
            subscribed_only: false,
            statuses: std::collections::HashMap::new(),
            rights: std::collections::HashMap::new(),
            append_limits: std::collections::HashMap::new(),
            selected: None,
            used: Instant::now(),
            enabled: Default::default(),
            tap: None,
            alerts: Vec::new(),
        }
    }
    /// How many messages one command names at most: `wanted`, or fewer
    /// where the server limits it (MESSAGELIMIT, RFC 9738; SAVELIMIT for
    /// copies, `saving`).
    pub(super) fn batch(&mut self, wanted: usize, saving: bool) -> usize {
        let limit = self.extensions().ok().and_then(|x| {
            if saving {
                x.save_limit.or(x.message_limit)
            } else {
                x.message_limit
            }
        });
        limit.map_or(wanted, |l| wanted.min(l as usize)).max(1)
    }
    /// UID FETCH of `set`, taking up where a server limiting how many
    /// messages one command names (MESSAGELIMIT, RFC 9738 §3.1) stopped:
    /// it works from the highest UID down and says the lowest it reached,
    /// and the rest is asked for again until it no longer stops short.
    /// The rows come whole from the session; the tap gives only the
    /// tagged reply's code, which its copy would miss past its limit.
    pub(super) fn fetch_rows(
        &mut self,
        set: &str,
        items: &str,
    ) -> Result<Vec<crate::sync::transport::Row>> {
        let mut rows = Vec::new();
        self.fetch_each(set, items, |data| {
            rows.extend(crate::sync::transport::rows_from(data)?);
            Ok(())
        })?;
        Ok(rows)
    }
    /// `UID FETCH set items`, each reply's untagged data given to `each`,
    /// taken up where MESSAGELIMIT stopped it (see `fetch_rows`).
    fn fetch_each(
        &mut self,
        set: &str,
        items: &str,
        mut each: impl FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        anyhow::ensure!(
            !set.contains(['\r', '\n']) && !items.contains(['\r', '\n']),
            t!("sync-imap-invalid-imap-fetch")
        );
        let limited = self.extensions()?.message_limit.is_some();
        let Some(tap) = self.tap.clone().filter(|_| limited) else {
            let data = self
                .session
                .run_command_and_read_response(format!("UID FETCH {set} {items}"))?;
            return each(&data);
        };
        let mut set = set.to_owned();
        for _ in 0..MAX_CONTINUED {
            tap.start();
            let result = self
                .session
                .run_command_and_read_response(format!("UID FETCH {set} {items}"));
            let tagged = tap.last_line();
            tap.take();
            self.alerts
                .extend(crate::sync::transport::alerts_in(&tagged));
            each(&result?)?;
            match crate::sync::transport::message_limit_code(&tagged) {
                // A server saying the same again isn't asked again.
                Some((_, Some(last))) => match crate::sync::transport::set_below(&set, last) {
                    Some(rest) if rest != set => set = rest,
                    _ => break,
                },
                _ => break,
            }
        }
        Ok(())
    }
    /// The flags of the selected mailbox's messages changed since `modseq`
    /// (`UID FETCH 1:* items (CHANGEDSINCE modseq)`, RFC 7162 §3.1.4), and
    /// with QRESYNC on, the UIDs removed since (the VANISHED modifier,
    /// §3.2.6: `VANISHED (EARLIER)`), for a mailbox selected without
    /// resynchronizing. Taken up where MESSAGELIMIT stopped it, as
    /// `fetch_rows` is.
    pub(super) fn fetch_changes(
        &mut self,
        items: &str,
        modseq: u64,
    ) -> Result<(Vec<crate::sync::transport::Row>, Vec<u32>)> {
        let vanished = self.enabled.qresync;
        let modifiers = if vanished {
            format!("{items} (CHANGEDSINCE {modseq} VANISHED)")
        } else {
            format!("{items} (CHANGEDSINCE {modseq})")
        };
        let mut rows = Vec::new();
        let mut gone = Vec::new();
        self.fetch_each("1:*", &modifiers, |data| {
            rows.extend(crate::sync::transport::rows_from(data)?);
            if vanished {
                gone.extend(crate::sync::transport::vanished_in(data)?);
            }
            Ok(())
        })?;
        Ok((rows, gone))
    }
    /// Runs `command` (a raw IMAP command) and returns what the server
    /// sent for it, tagged reply included, where the session keeps a copy
    /// (`Tap`); empty otherwise.
    pub(super) fn heard(&mut self, command: &str) -> imap::error::Result<Vec<u8>> {
        if let Some(tap) = &self.tap {
            tap.start();
        }
        let result = self.session.run_command_and_check_ok(command);
        let copy = self.tap.as_ref().and_then(|t| t.take()).unwrap_or_default();
        self.alerts.extend(crate::sync::transport::alerts_in(&copy));
        result.map(|()| copy)
    }
    /// Appends a message with `flags` to `mailbox` (a wire name), returning
    /// what the server sent for it (see `heard`).
    pub(super) fn append_heard(
        &mut self,
        mailbox: &str,
        raw: &[u8],
        flags: &[imap::types::Flag<'_>],
    ) -> imap::error::Result<Vec<u8>> {
        if let Some(heard) = self.append_binary(mailbox, raw, flags, None)? {
            return Ok(heard);
        }
        if let Some(tap) = &self.tap {
            tap.start();
        }
        let result = self.session.append_with_flags(mailbox, raw, flags);
        let copy = self.tap.as_ref().and_then(|t| t.take()).unwrap_or_default();
        match result {
            Err(e) if self.wants_utf8_item(&e, raw) => {
                self.append_utf8(mailbox, raw, flags, None)?.ok_or(e)
            }
            other => other.map(|()| copy),
        }
    }
    /// Whether a refused plain APPEND of a message with UTF-8 headers is
    /// tried again with RFC 6855's UTF8 data item: RFC 9755 (and IMAP4rev2)
    /// append such a message plainly once UTF8=ACCEPT is on, but a server
    /// still following RFC 6855 may want the item. Never in a rev2 session,
    /// whose syntax doesn't have it.
    fn wants_utf8_item(&self, e: &imap::error::Error, raw: &[u8]) -> bool {
        matches!(e, imap::error::Error::No(_) | imap::error::Error::Bad(_))
            && self.enabled.utf8
            && !self.enabled.rev2
            && !self.extensions.is_some_and(|x| x.rev2)
            && utf8_headers(raw)
    }
    /// A message whose headers are UTF-8 itself (internationalized mail)
    /// appended with RFC 6855's UTF8 data item (`APPEND … UTF8 (~{n}…)`),
    /// for a server still following RFC 6855 that refused it plainly (RFC
    /// 9755 removed the item). `None` where that isn't needed, or can't be
    /// sent here.
    fn append_utf8(
        &mut self,
        mailbox: &str,
        raw: &[u8],
        flags: &[imap::types::Flag<'_>],
        date: Option<chrono::DateTime<chrono::FixedOffset>>,
    ) -> imap::error::Result<Option<Vec<u8>>> {
        use crate::sync::stream::Part;
        if !self.enabled.utf8 || self.tap.is_none() || !utf8_headers(raw) {
            return Ok(None);
        }
        let quoted = crate::sync::transport::quote(mailbox)
            .map_err(|e| imap::error::Error::Bad(format!("{e:#}")))?;
        let date = date
            .map(|d| format!(" \"{}\"", d.format("%d-%b-%Y %H:%M:%S %z")))
            .unwrap_or_default();
        let head = format!("APPEND {quoted} ({}){date} UTF8 (", flag_list(flags));
        self.with_literals(&[Part::Text(&head), Part::Literal8(raw), Part::Text(")")])
            .map(Some)
            .map_err(|e| match e.downcast::<imap::error::Error>() {
                Ok(e) => e,
                Err(e) => imap::error::Error::Bad(format!("{e:#}")),
            })
    }
    /// A message holding NULs appended as literal8 (`APPEND … ~{n}`, RFC
    /// 3516 §4.4), where the server has BINARY: the plain literal the imap
    /// crate sends can't carry them. `None` where that isn't needed, or
    /// can't be sent here (no BINARY: the server has its say on the plain
    /// literal).
    fn append_binary(
        &mut self,
        mailbox: &str,
        raw: &[u8],
        flags: &[imap::types::Flag<'_>],
        date: Option<chrono::DateTime<chrono::FixedOffset>>,
    ) -> imap::error::Result<Option<Vec<u8>>> {
        use crate::sync::stream::Part;
        let binary = self.extensions().is_ok_and(|x| x.binary);
        if !binary || self.tap.is_none() || !needs_literal8(raw) {
            return Ok(None);
        }
        let quoted = crate::sync::transport::quote(mailbox)
            .map_err(|e| imap::error::Error::Bad(format!("{e:#}")))?;
        let date = date
            .map(|d| format!("\"{}\" ", d.format("%d-%b-%Y %H:%M:%S %z")))
            .unwrap_or_default();
        let head = format!("APPEND {quoted} ({}) {date}", flag_list(flags));
        self.with_literals(&[Part::Text(&head), Part::Literal8(raw)])
            .map(Some)
            .map_err(|e| match e.downcast::<imap::error::Error>() {
                Ok(e) => e,
                Err(e) => imap::error::Error::Bad(format!("{e:#}")),
            })
    }
    /// As `append_heard`, keeping the message's own date as when it
    /// arrived (APPEND's date-time, RFC 3501 §6.3.11): imported mail sorts
    /// by when it was sent, not when it was imported. See `Arrived`.
    pub(super) fn append_dated(
        &mut self,
        mailbox: &str,
        raw: &[u8],
        flags: &[imap::types::Flag<'_>],
        received: impl Into<Arrived>,
    ) -> imap::error::Result<Vec<u8>> {
        let received = received.into();
        if let Some(heard) = self.append_binary(mailbox, raw, flags, append_date(raw, received))? {
            return Ok(heard);
        }
        if let Some(tap) = &self.tap {
            tap.start();
        }
        let result = self.session.append_with_flags_and_date(
            mailbox,
            raw,
            flags,
            append_date(raw, received),
        );
        let copy = self.tap.as_ref().and_then(|t| t.take()).unwrap_or_default();
        match result {
            Err(e) if self.wants_utf8_item(&e, raw) => self
                .append_utf8(mailbox, raw, flags, append_date(raw, received))?
                .ok_or(e),
            other => other.map(|()| copy),
        }
    }
    /// What sends this session's synchronizing literals (see
    /// `run_with_literals`), where it has the tap that carries them.
    pub(super) fn literals(&self) -> Option<crate::sync::stream::Literals> {
        self.tap.as_ref().map(|t| t.literals())
    }
    /// Sets (or, with `None`, removes) an annotation (SETMETADATA, RFC
    /// 5464), its value sent as this session takes strings (a literal for
    /// several lines, or 8-bit text without UTF8=ACCEPT). Returns whether
    /// the server kept it.
    pub(super) fn set_metadata(
        &mut self,
        mailbox: &str,
        entry: &str,
        value: Option<&str>,
    ) -> Result<bool> {
        let (ext, literals) = (self.extensions()?, self.literals());
        let strings = crate::sync::transport::Strings {
            ext: &ext,
            utf8: self.enabled.utf8,
            literals: literals.as_ref(),
        };
        crate::sync::transport::set_metadata(&mut self.session, &strings, mailbox, entry, value)
    }
    /// Runs a command with literals (`Part`s, text first), returning what
    /// the server sent for it. Needs the tap, which carries the literals.
    fn with_literals(&mut self, parts: &[crate::sync::stream::Part<'_>]) -> Result<Vec<u8>> {
        let tap = self
            .tap
            .clone()
            .with_context(|| t!("manage-connection-this-connection-cant-send-messages-that"))?;
        let line = tap.literals().command(parts);
        tap.start();
        let result = self.session.run_command_and_read_response(&line);
        let copy = tap.take().unwrap_or_default();
        result?;
        Ok(copy)
    }
    /// Appends several messages to `mailbox` (a wire name) in one command
    /// (MULTIAPPEND, RFC 3502), each with its flags and dated as
    /// `append_dated` dates it; one APPEND each where the server doesn't
    /// have it. With MULTIAPPEND, a command takes at most as many as the
    /// server saves in one (SAVELIMIT, RFC 9738 §3.2, which refuses a
    /// command naming more, saving none), so a batch may take several:
    /// each adds all its messages or none. Returns, for each command, how
    /// many messages it added and what the server sent for it. Where a
    /// later command fails after earlier ones added theirs, the error
    /// carries a `PartlyAppended` saying what they added.
    pub(super) fn append_many(
        &mut self,
        mailbox: &str,
        messages: &[(&[u8], &[imap::types::Flag<'_>], Arrived)],
    ) -> Result<Vec<(usize, Vec<u8>)>> {
        // UTF-8 headers go one at a time, so one a server refuses plainly
        // can go again with RFC 6855's UTF8 item (`wants_utf8_item`).
        let utf8 = self.enabled.utf8 && messages.iter().any(|(raw, ..)| utf8_headers(raw));
        let together =
            messages.len() >= 2 && self.extensions()?.multiappend && self.tap.is_some() && !utf8;
        let per_command = if together {
            self.batch(messages.len(), true)
        } else {
            1
        };
        let mut done: Vec<(usize, Vec<u8>)> = Vec::new();
        for chunk in messages.chunks(per_command) {
            let result = match chunk {
                [(raw, flags, received)] => self
                    .append_dated(mailbox, raw, flags, *received)
                    .map_err(anyhow::Error::new),
                _ => self.multiappend(mailbox, chunk),
            };
            match result {
                Ok(heard) => done.push((chunk.len(), heard)),
                Err(e) if done.is_empty() => return Err(e),
                Err(e) => {
                    let reason = format!("{e:#}");
                    return Err(e.context(PartlyAppended {
                        added: done.iter().map(|(n, _)| n).sum(),
                        heard: done,
                        reason,
                    }));
                }
            }
        }
        Ok(done)
    }
    /// One MULTIAPPEND of `messages` (see `append_many`).
    fn multiappend(
        &mut self,
        mailbox: &str,
        messages: &[(&[u8], &[imap::types::Flag<'_>], Arrived)],
    ) -> Result<Vec<u8>> {
        use crate::sync::stream::Part;
        let binary = self.extensions()?.binary;
        let head = format!("APPEND {}", crate::sync::transport::quote(mailbox)?);
        let each: Vec<String> = messages
            .iter()
            .map(|(raw, flags, received)| {
                let flags = flag_list(flags);
                match append_date(raw, *received) {
                    Some(d) => format!(" ({flags}) \"{}\" ", d.format("%d-%b-%Y %H:%M:%S %z")),
                    None => format!(" ({flags}) "),
                }
            })
            .collect();
        let mut parts = vec![Part::Text(&head)];
        for ((raw, ..), each) in messages.iter().zip(&each) {
            parts.push(Part::Text(each));
            parts.push(message_literal(raw, binary));
        }
        self.with_literals(&parts)
    }
    /// Replaces the message `uid` in the selected mailbox with `raw` in one
    /// step (REPLACE, RFC 8508), into `mailbox` (a wire name; the same one
    /// for a draft). Returns what the server sent, with APPENDUID. `None`
    /// where the server can't, so the caller appends and removes instead.
    /// `received` (UTC seconds), where given, dates the new message as
    /// `append_dated` does: received mail rewritten keeps when it arrived.
    pub(super) fn replace(
        &mut self,
        uid: u32,
        mailbox: &str,
        raw: &[u8],
        flags: &[imap::types::Flag<'_>],
        received: Option<i64>,
    ) -> Result<Option<Vec<u8>>> {
        use crate::sync::stream::Part;
        // A draft with UTF-8 headers is appended as UTF8 instead.
        if !self.extensions()?.replace
            || self.tap.is_none()
            || (self.enabled.utf8 && utf8_headers(raw))
        {
            return Ok(None);
        }
        let date = received
            .and_then(|r| append_date(raw, Arrived::Around(r)))
            .map(|d| format!("\"{}\" ", d.format("%d-%b-%Y %H:%M:%S %z")))
            .unwrap_or_default();
        let head = format!(
            "UID REPLACE {uid} {} ({}) {date}",
            crate::sync::transport::quote(mailbox)?,
            flag_list(flags)
        );
        let binary = self.extensions()?.binary;
        Ok(Some(self.with_literals(&[
            Part::Text(&head),
            message_literal(raw, binary),
        ])?))
    }
    /// Appends a message made of `before`, then the body of the message
    /// `uid` in `source` (a wire name) as it is on the server, then
    /// `after` (CATENATE, RFC 4469): a forward that includes the original
    /// whole, without downloading and uploading it again. `None` where the
    /// server can't.
    pub(super) fn catenate(
        &mut self,
        mailbox: &str,
        flags: &[imap::types::Flag<'_>],
        before: &[u8],
        source: (&str, u32, u32),
        after: &[u8],
    ) -> Result<Option<Vec<u8>>> {
        use crate::sync::stream::Part;
        if !self.extensions()?.catenate || self.tap.is_none() {
            return Ok(None);
        }
        let (folder, validity, uid) = source;
        let head = format!(
            "APPEND {} ({}) CATENATE (TEXT ",
            crate::sync::transport::quote(mailbox)?,
            flag_list(flags)
        );
        let url = format!(
            " URL \"/{};UIDVALIDITY={validity}/;UID={uid}\" TEXT ",
            url_mailbox(folder)
        );
        Ok(Some(self.with_literals(&[
            Part::Text(&head),
            Part::Literal(before),
            Part::Text(&url),
            Part::Literal(after),
            Part::Text(")"),
        ])?))
    }
    /// An URL another server (the account's SMTP server, for BURL) may
    /// read the message `uid` of `mailbox` (a wire name) by, authorized for
    /// the account's own submission (URLAUTH, RFC 4467: GENURLAUTH with the
    /// `submit+` access).
    pub(super) fn submit_url(
        &mut self,
        host: &str,
        port: u16,
        user: &str,
        mailbox: &str,
        validity: u32,
        uid: u32,
    ) -> Result<String> {
        ensure!(
            self.extensions()?.urlauth,
            t!("manage-connection-the-server-cant-authorize-urls-no")
        );
        ensure!(
            crate::sync::transport::reads_urlauth(),
            t!("manage-connection-this-build-cant-read-the-servers")
        );
        // RFC 5092: the user is `enc-user` (`@`, `/`, `;`, `:` escaped);
        // the port is given where it isn't IMAP's 143.
        let authority = if port == 0 || port == 143 {
            host.to_owned()
        } else {
            format!("{host}:{port}")
        };
        let expire = url_expiry(chrono::Utc::now());
        let url = format!(
            "imap://{}@{authority}/{};UIDVALIDITY={validity}/;UID={uid};EXPIRE={expire};urlauth=submit+{}",
            url_user(user),
            url_mailbox(mailbox),
            url_user(user)
        );
        let heard = self.heard(&format!(
            "GENURLAUTH {} INTERNAL",
            crate::sync::transport::quote(&url)?
        ))?;
        authorized_url(&heard)
            .with_context(|| t!("manage-connection-the-server-didnt-authorize-the-url"))
    }
    /// The server's folder for `folder` (Sent, Archive, Trash, Junk,
    /// Drafts), making it where there is none and the server can mark it
    /// for that use (CREATE-SPECIAL-USE, RFC 6154), so other apps find it
    /// too. Elsewhere a missing folder stays an error.
    pub(super) fn standard_folder(&mut self, provider: Provider, folder: Folder) -> Result<String> {
        // Before the folders are listed this session: only those with a
        // special use (LIST's SPECIAL-USE selection option, RFC 6154 §3),
        // where the server marks them; else every folder, which the name
        // of one not marked is looked for among.
        if self.names.is_none()
            && let Some(found) = self.special_use_folder(provider, folder)?
        {
            return Ok(found);
        }
        let found = crate::sync::transport::resolve_in(self.names(false)?, provider, folder);
        if found.is_ok() || !self.extensions()?.create_special_use {
            return found;
        }
        let (name, special) = match folder {
            Folder::Sent => ("Sent", "\\Sent"),
            Folder::Archive => ("Archive", "\\Archive"),
            Folder::Trash => ("Trash", "\\Trash"),
            Folder::Junk => ("Junk", "\\Junk"),
            Folder::Drafts => ("Drafts", "\\Drafts"),
            _ => return found,
        };
        // In the personal namespace (`INBOX.` on servers that want it).
        let name = format!("{}{name}", self.namespace()?.unwrap_or_default());
        let wire = self.mailbox(&name)?;
        self.session
            .run_command_and_check_ok(format!("CREATE {wire} (USE ({special}))"))
            .with_context(|| {
                t!(
                    "manage-connection-the-server-has-no-folder-and",
                    label = folder.label()
                )
            })?;
        let _ = self
            .session
            .run_command_and_check_ok(format!("SUBSCRIBE {wire}"));
        crate::sync::transport::resolve_in(self.names(true)?, provider, folder)
    }
    /// The folder marked with `folder`'s special use (`\\Sent`…), from a
    /// listing of those alone (SPECIAL-USE selection), where the server
    /// has LIST-EXTENDED and SPECIAL-USE; `None` where it hasn't, refuses,
    /// or marks none so.
    fn special_use_folder(&mut self, provider: Provider, folder: Folder) -> Result<Option<String>> {
        let ext = self.extensions()?;
        if !(ext.special_use && ext.list_extended) || folder == Folder::Inbox {
            return Ok(None);
        }
        let listed =
            match crate::sync::transport::special_use_names(&mut self.session, self.enabled.utf8) {
                Ok(listed) => listed,
                Err(e)
                    if matches!(
                        e.downcast_ref::<imap::error::Error>(),
                        Some(imap::error::Error::No(_) | imap::error::Error::Bad(_))
                    ) =>
                {
                    return Ok(None);
                }
                Err(e) => return Err(e),
            };
        // Only by its mark: a folder found by its name needs every folder.
        let marked: Vec<crate::sync::transport::Name> = listed
            .into_iter()
            .filter(|n| !n.has("NonExistent") && !n.has("Noselect"))
            .collect();
        Ok(crate::sync::transport::resolve_marked(
            &marked, provider, folder,
        ))
    }
    /// The largest message `mailbox` takes (RFC 7889): its own APPENDLIMIT
    /// where the server says per mailbox (STATUS … (APPENDLIMIT), which a
    /// server listing APPENDLIMIT without a number gives), else the
    /// server's (`APPENDLIMIT=n`). Asked once per connection.
    pub(super) fn append_limit(&mut self, mailbox: &str) -> Result<Option<u64>> {
        let ext = self.extensions()?;
        if !ext.append_limit_status || !crate::sync::transport::reads_status_appendlimit() {
            return Ok(ext.append_limit);
        }
        if let Some(limit) = self.append_limits.get(mailbox) {
            return Ok(*limit);
        }
        let wire = self.mailbox(mailbox)?;
        let limit = match self.heard(&format!("STATUS {wire} (APPENDLIMIT)")) {
            Ok(heard) => {
                crate::sync::transport::status_append_limit(&heard).unwrap_or(ext.append_limit)
            }
            // A mailbox that can't say: the server's limit, if any.
            Err(imap::error::Error::No(_) | imap::error::Error::Bad(_)) => ext.append_limit,
            Err(e) => return Err(e.into()),
        };
        self.append_limits.insert(mailbox.to_owned(), limit);
        Ok(limit)
    }
    /// The space every mailbox takes, from STATUS=SIZE (RFC 8438), in KiB:
    /// storage used where the server has no QUOTA to say.
    pub(super) fn total_size_kib(&mut self) -> Result<Option<u64>> {
        Ok(self.folder_sizes(usize::MAX)?.map(|sizes| {
            sizes
                .iter()
                .fold(0u64, |total, f| total.saturating_add(f.bytes))
                .div_ceil(1024)
        }))
    }
    /// Each mailbox's size in bytes, from STATUS=SIZE (RFC 8438), as the
    /// cache names them, with how much of it is marked deleted where the
    /// server says (STATUS DELETED and DELETED-STORAGE, RFC 9208 §4.2): at
    /// most `most` mailboxes asked (one round trip each), the rest left
    /// out. `None` where the server can't say.
    pub(super) fn folder_sizes(&mut self, most: usize) -> Result<Option<Vec<FolderSize>>> {
        let ext = self.extensions()?;
        if !ext.status_size || !crate::sync::transport::reads_status_size() {
            return Ok(None);
        }
        let reads_deleted = crate::sync::transport::reads_status_deleted();
        let mut deleted = ext.status_deleted && reads_deleted;
        let mut deleted_storage = ext.status_deleted_storage && reads_deleted;
        let names: Vec<String> = self
            .names(false)?
            .iter()
            .filter(|n| !n.has("Noselect") && !n.has("NonExistent"))
            .map(|n| n.name.clone())
            .take(most)
            .collect();
        let mut sizes = Vec::with_capacity(names.len());
        for name in names {
            let wire = self.mailbox(&name)?;
            let items = format!(
                "SIZE{}{}",
                if deleted { " DELETED" } else { "" },
                if deleted_storage {
                    " DELETED-STORAGE"
                } else {
                    ""
                }
            );
            let heard = match self.heard(&format!("STATUS {wire} ({items})")) {
                // A server that lists them but won't say: not asked again.
                Err(imap::error::Error::Bad(_)) if deleted || deleted_storage => {
                    (deleted, deleted_storage) = (false, false);
                    self.heard(&format!("STATUS {wire} (SIZE)"))?
                }
                result => result?,
            };
            sizes.push(FolderSize {
                name,
                bytes: status_size(&heard).unwrap_or(0),
                deleted: status_value(&heard, "DELETED").filter(|_| deleted),
                deleted_kib: status_value(&heard, "DELETED-STORAGE").filter(|_| deleted_storage),
            });
        }
        Ok(Some(sizes))
    }
    /// A new session, with QRESYNC, UTF8=ACCEPT and UIDONLY turned on
    /// where the server has them (ENABLE comes before any SELECT).
    pub(super) fn open(session: ImapSession) -> Result<Self> {
        Self::open_tapped(session, None)
    }
    /// As `open`, keeping `tap` to read response codes with (`heard`).
    pub(super) fn open_tapped(
        session: ImapSession,
        tap: Option<crate::sync::stream::Tap>,
    ) -> Result<Self> {
        let mut c = Self::new(session);
        c.tap = tap;
        c.turn_on()?;
        Ok(c)
    }
    /// A mailbox name (as the cache keeps it) as this session takes it, quoted.
    pub(super) fn mailbox(&self, name: &str) -> Result<String> {
        crate::sync::transport::quote(&self.wire(name))
    }
    /// A mailbox name as this session takes it, for the imap crate's own
    /// commands (which quote it themselves).
    pub(super) fn wire(&self, name: &str) -> String {
        crate::sync::transport::wire_name(name, self.enabled.utf8)
    }
    pub(super) fn extensions(&mut self) -> Result<Extensions> {
        if let Some(e) = self.extensions {
            return Ok(e);
        }
        let e = crate::sync::transport::extensions(&mut self.session)?;
        self.extensions = Some(e);
        Ok(e)
    }
    /// Keeps `rights` (MYRIGHTS, just asked) as this sign-in's in
    /// `mailbox`, for `require_rights`.
    pub(super) fn note_rights(&mut self, mailbox: &str, rights: Option<String>) {
        self.rights
            .insert(mailbox.to_owned(), (rights, Instant::now()));
    }
    /// Forgets what was learned of the session and what it turned on
    /// (capabilities, ENABLE, folders and their counters, namespaces,
    /// rights, each mailbox's APPENDLIMIT, the selected mailbox), after
    /// signing in again on it: RFC 8437 §3 resets the server's side, and
    /// another sign-in may see other folders and limits.
    fn forget_session_state(&mut self) {
        self.extensions = None;
        self.names = None;
        self.namespaces = None;
        self.statuses.clear();
        self.rights.clear();
        self.append_limits.clear();
        self.selected = None;
        self.enabled = Default::default();
    }
    /// After signing in again on this session (UNAUTHENTICATE): what was
    /// learned of it forgotten, and what a new connection sets up set up
    /// again (RFC 8437 §3: the server keeps nothing of the sign-in): the
    /// language and comparator (LANGUAGE, I18NLEVEL=2), then QRESYNC,
    /// UTF8=ACCEPT, UIDONLY and IMAP4rev2 (ENABLE). COMPRESS stays on, and
    /// the server knows who is connecting (ID) already.
    pub(super) fn signed_in_again(&mut self) -> Result<()> {
        self.forget_session_state();
        let ext = self.extensions()?;
        crate::sync::transport::speak_the_language(
            &mut self.session,
            ext.language,
            ext.i18n_comparator,
        )?;
        self.turn_on()
    }
    /// ENABLE what the session uses (see `open`).
    fn turn_on(&mut self) -> Result<()> {
        let ext = self.extensions()?;
        self.enabled = crate::sync::transport::enable(&mut self.session, &ext)?;
        if self.enabled.rev2 {
            self.extensions = Some(ext.as_rev2());
        }
        Ok(())
    }
    /// The ManageSieve server the IMAP server names (IMAPSIEVE=, RFC 6785
    /// §3), as host and port.
    pub(super) fn imapsieve_server(&mut self) -> Result<Option<(String, u16)>> {
        if !self.extensions()?.imapsieve {
            return Ok(None);
        }
        let caps = self.session.capabilities()?;
        Ok(caps.iter().find_map(|c| match c {
            imap_proto::Capability::Atom(a) => crate::sync::transport::imapsieve_server(a),
            _ => None,
        }))
    }
    /// UID SEARCH in the selected mailbox, with ESEARCH where the server
    /// has it (see `uid_search_any`).
    pub(super) fn uid_search(
        &mut self,
        criteria: &str,
    ) -> imap::error::Result<std::collections::HashSet<u32>> {
        let esearch = self.extensions().map(|e| e.esearch).unwrap_or(false);
        crate::sync::transport::uid_search_any(&mut self.session, esearch, criteria)
    }
    /// The server's mailboxes, listed once per connection unless `fresh`.
    pub(super) fn names(&mut self, fresh: bool) -> Result<&[Name]> {
        if fresh || self.names.is_none() {
            let ext = self.extensions()?;
            // Other users' and shared folders, where the server has them.
            self.namespace()?;
            let options = crate::sync::transport::ListOptions {
                list_extended: ext.list_extended,
                special_use: ext.special_use,
                list_status: ext.list_status,
                condstore: ext.condstore,
                objectid: ext.objectid,
                subscribed_only: self.subscribed_only,
                mailbox_referrals: ext.mailbox_referrals,
            };
            let others = self
                .namespaces
                .as_ref()
                .map(|n| n.listed_apart())
                .unwrap_or_default();
            let (names, statuses) = crate::sync::transport::list_full(
                &mut self.session,
                &options,
                &others,
                self.enabled.utf8,
            )?;
            self.names = Some(names);
            self.statuses = statuses;
        }
        Ok(self.names.as_deref().unwrap_or_default())
    }
    /// Where new personal folders go, if the server says (NAMESPACE's
    /// first personal namespace).
    pub(super) fn namespace(&mut self) -> Result<Option<String>> {
        Ok(self.namespaces()?.default_prefix())
    }
    /// The server's namespaces (NAMESPACE, RFC 2342), asked once.
    pub(super) fn namespaces(&mut self) -> Result<&crate::sync::transport::Namespaces> {
        if self.namespaces.is_none() {
            let found = self.ask_namespaces()?;
            self.namespaces = Some(found);
        }
        Ok(self.namespaces.as_ref().expect("just set"))
    }
    fn ask_namespaces(&mut self) -> Result<crate::sync::transport::Namespaces> {
        if !self.extensions()?.namespace {
            return Ok(Default::default());
        }
        match crate::sync::transport::namespaces(&mut self.session) {
            Ok(found) => Ok(found),
            // A broken connection is no answer about namespaces.
            Err(e) if connection_failed(&e) => Err(e),
            Err(e) => {
                // RFC 2342 is only advice on where folders go: without
                // it, the hierarchy's delimiter (LIST "" "", RFC 9051
                // §6.3.9) is all that is needed, and new folders go at
                // the top, as on servers without NAMESPACE.
                let delimiter = self
                    .session
                    .list(Some(""), Some("\"\""))?
                    .iter()
                    .find_map(|n| n.delimiter().map(str::to_owned));
                eprintln!(
                    "Picacho: the server's NAMESPACE reply couldn't be used ({e:#}); folders go at the top, delimiter {delimiter:?}."
                );
                Ok(Default::default())
            }
        }
    }
    /// Refuses, before trying, what this sign-in has no right to do in
    /// `mailbox` on servers that say (ACL's MYRIGHTS). Elsewhere the server
    /// has its say when the command is sent.
    pub(super) fn require_rights(&mut self, mailbox: &str, needed: &str, what: &str) -> Result<()> {
        if let Some((rights, missing)) = self.missing_right(mailbox, needed)? {
            let label = crate::sync::transport::decode_name(mailbox);
            bail!(t!(
                "manage-connection-this-account-doesnt-have-permission-to",
                what = what,
                label = label,
                rights = rights,
                missing = missing
            ));
        }
        Ok(())
    }
    /// Whether this sign-in may do what `needed` names in `mailbox`, as far
    /// as the server says (ACL's MYRIGHTS; where it doesn't, it may). Fails
    /// only when the server couldn't be asked.
    pub(super) fn has_rights(&mut self, mailbox: &str, needed: &str) -> Result<bool> {
        Ok(self.missing_right(mailbox, needed)?.is_none())
    }
    /// The sign-in's rights in `mailbox` and the first of `needed` they
    /// lack, where the server says (ACL) and one is lacking.
    fn missing_right(&mut self, mailbox: &str, needed: &str) -> Result<Option<(String, char)>> {
        if !self.extensions()?.acl {
            return Ok(None);
        }
        // RFC 8440: every folder's rights in one LIST, rather than a
        // MYRIGHTS for each folder asked about.
        let stale = self
            .rights
            .get(mailbox)
            .is_none_or(|(_, at)| at.elapsed() >= RIGHTS_FOR);
        if stale && self.extensions()?.list_myrights {
            let utf8 = self.enabled.utf8;
            if let Ok(listed) =
                crate::sync::transport::list_extras(&mut self.session, "*", true, &[], utf8)
            {
                let now = Instant::now();
                for l in listed {
                    if let Some(r) = l.rights {
                        self.rights.insert(l.name, (Some(r), now));
                    }
                }
            }
        }
        let rights = match self.rights.get(mailbox) {
            Some((rights, at)) if at.elapsed() < RIGHTS_FOR => rights.clone(),
            _ => {
                let wire = self.wire(mailbox);
                let rights = crate::sync::transport::my_rights(&mut self.session, &wire)?;
                self.rights
                    .insert(mailbox.to_owned(), (rights.clone(), Instant::now()));
                rights
            }
        };
        let Some(rights) = rights else {
            return Ok(None);
        };
        Ok(crate::sync::transport::lacks_rights(&rights, needed).map(|missing| (rights, missing)))
    }
    /// Refuses, before sending anything, to change the selected mailbox
    /// where the server opened it read-only (`[READ-ONLY]` on SELECT, RFC
    /// 9051 §6.3.2 and §7.1): STORE, MOVE and EXPUNGE would be refused.
    pub(super) fn require_writable(&self, what: &str) -> Result<()> {
        if let Some(s) = self.selected.as_ref().filter(|s| s.read_only) {
            bail!(t!(
                "manage-connection-can-only-be-read-on-the",
                folder = crate::sync::transport::decode_name(&s.name),
                what = what
            ));
        }
        Ok(())
    }
    /// Whether `erase` can remove just `uids` from the selected mailbox: with
    /// UIDPLUS always; without, only if no other message there is already
    /// marked deleted (EXPUNGE would take those too). Checked before any
    /// change, so a refusal changes nothing.
    pub(super) fn can_erase(&mut self, uids: &[u32]) -> Result<()> {
        self.require_writable(t!("manage-connection-remove-messages"))?;
        if self.extensions()?.uidplus {
            return Ok(());
        }
        let marked = self.uid_search("DELETED")?;
        ensure!(
            marked.iter().all(|uid| uids.contains(uid)),
            t!("manage-connection-other-messages-in-this-folder-are")
        );
        Ok(())
    }
    /// Removes the selected mailbox's messages `uids` for good: marks them
    /// \Deleted and expunges just them (UID EXPUNGE). Without UIDPLUS, a
    /// plain EXPUNGE would also remove others already marked, possibly by
    /// another mail app; then nothing is changed and why is said.
    pub(super) fn erase(&mut self, uids: &[u32]) -> Result<()> {
        if uids.is_empty() {
            return Ok(());
        }
        let set = crate::sync::transport::uid_ranges(uids);
        let uidplus = self.extensions()?.uidplus;
        self.can_erase(uids)?;
        self.session.uid_store(&set, "+FLAGS.SILENT (\\Deleted)")?;
        if uidplus {
            self.session.uid_expunge(&set)?;
        } else {
            self.session.expunge()?;
        }
        Ok(())
    }
    /// SELECT, always asking the server again: for when the counts matter.
    pub(super) fn select(&mut self, name: &str) -> Result<Selected> {
        let condstore = self.extensions()?.condstore;
        self.selected = None;
        if let Some(tap) = &self.tap {
            tap.start();
        }
        let result =
            crate::sync::transport::select(&mut self.session, name, condstore, self.enabled.utf8);
        let heard = self.tap.as_ref().and_then(|t| t.take()).unwrap_or_default();
        // RFC 2193: a folder kept on another server is refused with where.
        if result.is_err()
            && let Some(to) = crate::sync::transport::referral(&String::from_utf8_lossy(&heard))
        {
            anyhow::bail!(t!(
                "manage-connection-this-folder-is-kept-on",
                host = to.host_str().unwrap_or_default()
            ));
        }
        let mut selected = result?;
        // RFC 9051 §6.3.2: `[READ-ONLY]` comes in the tagged OK, which the
        // imap crate reads and drops.
        selected.read_only |= crate::sync::transport::opened_read_only(&heard);
        self.alerts.extend(selected.alerts.iter().cloned());
        self.selected = Some(selected.clone());
        Ok(selected)
    }
    /// SELECT that resynchronizes (QRESYNC) from a saved state: also says
    /// which UIDs were removed and which messages' flags changed since.
    /// `numbered`: `known` is the whole mailbox as last seen (see
    /// `select_qresync`), never under UIDONLY, which has no sequence
    /// numbers (RFC 9586).
    pub(super) fn select_resync(
        &mut self,
        name: &str,
        validity: u32,
        modseq: u64,
        known: &[u32],
        numbered: bool,
    ) -> Result<(Selected, Option<crate::sync::transport::Resync>)> {
        self.selected = None;
        if let Some(tap) = &self.tap {
            tap.start();
        }
        let result = crate::sync::transport::select_qresync(
            &mut self.session,
            name,
            self.enabled.utf8,
            validity,
            modseq,
            known,
            numbered && !self.enabled.uidonly,
        );
        let heard = self.tap.as_ref().and_then(|t| t.take()).unwrap_or_default();
        let (mut selected, resync) = result?;
        selected.read_only |= crate::sync::transport::opened_read_only(&heard);
        self.alerts.extend(selected.alerts.iter().cloned());
        self.selected = Some(selected.clone());
        Ok((selected, resync))
    }
    /// The mailbox selected now, if any.
    pub(super) fn current(&self) -> Option<&Selected> {
        self.selected.as_ref()
    }
    /// SELECT unless this mailbox is already selected. UIDVALIDITY cannot
    /// change while a mailbox stays selected.
    pub(super) fn selected(&mut self, name: &str) -> Result<Selected> {
        match &self.selected {
            Some(s) if s.name == name => Ok(s.clone()),
            _ => self.select(name),
        }
    }
    /// Leaves `name` if it is the selected mailbox, so it can be deleted:
    /// some servers refuse to delete the mailbox a session has open.
    pub(super) fn leave(&mut self, name: &str) -> Result<()> {
        if self.selected.as_ref().is_some_and(|s| s.name == name) {
            self.selected = None;
            // UNSELECT leaves without expunging; CLOSE would remove messages
            // another app marked \Deleted but meant to keep for now.
            if self.extensions()?.unselect {
                self.session.run_command_and_check_ok("UNSELECT")?;
            } else {
                self.session.close()?;
            }
        }
        Ok(())
    }
    /// Selects a cached message's mailbox and checks its generation.
    pub(super) fn select_for(&mut self, mail: &Mail) -> Result<Selected> {
        let selected = self.selected(&mail.remote_folder)?;
        let expected = mail
            .id
            .rsplit(':')
            .nth(1)
            .and_then(|s| s.parse::<u32>().ok())
            .with_context(|| t!("manage-connection-cached-message-identity-is-invalid-refresh"))?;
        ensure!(
            expected > 0 && selected.validity == expected,
            t!("manage-connection-the-server-reset-this-mailboxs-message")
        );
        Ok(selected)
    }
}

#[derive(Default)]
pub(super) struct Limits {
    /// Background work waits until this time after the server limited us.
    paused: HashMap<String, (i64, Duration)>,
    /// Bytes downloaded in the background today (UTC day), per account.
    traffic: HashMap<String, (i64, u64)>,
    /// When a POP3 account may sign in again, where its server said how
    /// often it may (CAPA's LOGIN-DELAY, RFC 2449 §6.5).
    pop_next_login: HashMap<String, i64>,
}

impl Backend {
    /// Runs `work` on the account's connection, signing in only if there is
    /// no usable one. Callers hold the account lock.
    pub(super) fn with_imap<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&mut Connection) -> Result<T>,
    ) -> Result<T> {
        let _route = crate::sync::proxy::scope(&a.id);
        // An account that uses its provider's API never signs in over IMAP
        // (its organization may have turned IMAP off).
        ensure!(
            a.imap(),
            t!(
                "manage-connection-this-isnt-available-for-accounts",
                service = a.service_label()
            )
        );
        let mut connection = match self.pooled(a) {
            Some(c) => c,
            None => {
                let secret = self.credentials(a)?;
                let (session, tap) =
                    crate::sync::transport::imap_login_tapped(a, &secret, &self.tls_connector()?)?;
                Connection::open_tapped(session, Some(tap))?
            }
        };
        // The account's choice of folders; a change lists them again.
        if connection.subscribed_only != a.sync.subscribed_only {
            connection.subscribed_only = a.sync.subscribed_only;
            connection.names = None;
        }
        let result = work(&mut connection);
        // Whether the server shares mailboxes, for the window to offer it.
        if let Some(ext) = connection.extensions {
            self.note_acl_offer(a, ext.acl);
            self.note_convert_offer(a, ext.convert);
        }
        // The server's [ALERT]s are shown to the person (RFC 3501 §7.1).
        let alerts = std::mem::take(&mut connection.alerts);
        if !alerts.is_empty()
            && let Some(hear) = self.proton_notice.lock().unwrap().clone()
        {
            let mut seen = std::collections::HashSet::new();
            for alert in alerts.iter().filter(|t| seen.insert(t.as_str())) {
                hear(
                    a,
                    t!("manage-connection-message-from-your-mail-server"),
                    alert,
                );
            }
        }
        match &result {
            Ok(_) => {
                connection.used = Instant::now();
                // Unsolicited EXISTS/EXPUNGE/FETCH were already acted on (or
                // are re-read by the next SELECT); do not let them pile up.
                while connection.session.unsolicited_responses.try_recv().is_ok() {}
                self.connections
                    .lock()
                    .unwrap()
                    .insert(a.id.clone(), connection);
                self.limits.lock().unwrap().paused.remove(&a.id);
            }
            Err(error) => self.note_limit(a, error),
        }
        result.map_err(|e| match self.throttled_until(&a.id) {
            Some(until) if crate::sync::transport::throttled(&e) => e.context(Throttled {
                until,
                budget: false,
            }),
            // A full mailbox (RFC 9208's [OVERQUOTA]) isn't a rate limit:
            // waiting won't help, making room will.
            _ if crate::sync::transport::over_quota(&e) => {
                e.context(t!("manage-connection-the-mailbox-is-full-the-servers"))
            }
            // Other response codes, said plainly (the server's own words
            // stay in the chain).
            _ => match crate::sync::transport::response_code_meaning(&e) {
                Some(meaning) => e.context(meaning),
                None => e,
            },
        })
    }
    /// The account's pooled connection, still usable, taken out of the
    /// pool (put it back to keep it).
    pub(super) fn pooled_connection(&self, a: &Account) -> Option<Connection> {
        self.pooled(a)
    }
    /// Puts a connection taken by `pooled_connection` back, as just used.
    pub(super) fn pool_connection(&self, a: &Account, mut c: Connection) {
        c.used = Instant::now();
        self.connections.lock().unwrap().insert(a.id.clone(), c);
    }
    fn pooled(&self, a: &Account) -> Option<Connection> {
        let mut c = self.connections.lock().unwrap().remove(&a.id)?;
        let idle = c.used.elapsed();
        if idle >= MAX_IDLE {
            // Best effort; the server may already have closed it.
            let _ = c.session.logout();
            return None;
        }
        if idle >= CHECK_AFTER && c.session.noop().is_err() {
            return None;
        }
        Some(c)
    }
    /// Forgets an account's API sessions (JMAP, Gmail, Graph, EWS): each
    /// holds its credentials; a new sign-in makes a new one.
    pub(super) fn forget_sessions_but_imap(&self, id: &str) {
        self.jmap.lock().unwrap().remove(id);
        self.gmail.lock().unwrap().remove(id);
        self.graph.lock().unwrap().remove(id);
        self.ews.lock().unwrap().remove(id);
    }
    /// Signs out of an account's pooled connection, if any.
    pub(super) fn disconnect(&self, id: &str) {
        self.forget_sessions_but_imap(id);
        let pooled = self.connections.lock().unwrap().remove(id);
        if let Some(mut c) = pooled {
            let _ = c.session.logout();
        }
    }
    pub(super) fn note_limit(&self, a: &Account, error: &anyhow::Error) {
        if !crate::sync::transport::throttled(error) {
            return;
        }
        let mut limits = self.limits.lock().unwrap();
        let pause = limits
            .paused
            .get(&a.id)
            .map(|(_, last)| (*last * 2).min(LONGEST_PAUSE))
            .unwrap_or(FIRST_PAUSE);
        let until = chrono::Utc::now().timestamp() + pause.as_secs() as i64;
        limits.paused.insert(a.id.clone(), (until, pause));
    }
    /// When background work for this account may resume, while it is paused.
    pub fn throttled_until(&self, id: &str) -> Option<i64> {
        let now = chrono::Utc::now().timestamp();
        self.limits
            .lock()
            .unwrap()
            .paused
            .get(id)
            .map(|(until, _)| *until)
            .filter(|until| *until > now)
    }
    /// Notes a POP3 sign-in: where the server allows one only every so
    /// many seconds (LOGIN-DELAY), background work waits that long before
    /// the next, rather than be refused with `[LOGIN-DELAY]`.
    pub(super) fn note_pop_login(&self, a: &Account, login_delay: Option<u64>) {
        let mut limits = self.limits.lock().unwrap();
        match login_delay.filter(|d| *d > 0) {
            Some(delay) => {
                let next = chrono::Utc::now().timestamp() + delay.min(i64::MAX as u64 / 2) as i64;
                limits.pop_next_login.insert(a.id.clone(), next);
            }
            None => {
                limits.pop_next_login.remove(&a.id);
            }
        }
    }
    /// Background work refuses to run while the server is limiting us, or
    /// once the day's allowance is used.
    pub(super) fn ensure_background(&self, a: &Account) -> Result<()> {
        if let Some(until) = self.throttled_until(&a.id) {
            return Err(anyhow::Error::new(Throttled {
                until,
                budget: false,
            }));
        }
        let next_login = self
            .limits
            .lock()
            .unwrap()
            .pop_next_login
            .get(&a.id)
            .copied();
        if a.provider == Provider::Pop3
            && let Some(until) = next_login.filter(|t| *t > chrono::Utc::now().timestamp())
        {
            return Err(anyhow::Error::new(Throttled {
                until,
                budget: false,
            }));
        }
        if !self.within_budget(a) {
            let tomorrow = (chrono::Utc::now().timestamp() / 86_400 + 1) * 86_400;
            return Err(anyhow::Error::new(Throttled {
                until: tomorrow,
                budget: true,
            }));
        }
        Ok(())
    }
    /// Counts background downloads against the account's daily budget.
    pub(super) fn note_traffic(&self, a: &Account, bytes: usize) {
        let day = chrono::Utc::now().timestamp() / 86_400;
        let total = {
            let mut limits = self.limits.lock().unwrap();
            let entry = limits
                .traffic
                .entry(a.id.clone())
                .or_insert_with(|| self.saved_traffic(&a.id, day));
            if entry.0 != day {
                *entry = (day, 0);
            }
            entry.1 += bytes as u64;
            *entry
        };
        // Written in the background, batched with other settings: as its
        // own write, every downloaded message cost a transaction more. The
        // count is kept in memory meanwhile, and reads back from it.
        let _ = self.store.set_preference_soon(
            &format!("traffic:{}", a.id),
            &format!("{} {}", total.0, total.1),
        );
    }
    fn saved_traffic(&self, id: &str, day: i64) -> (i64, u64) {
        self.store
            .preference(&format!("traffic:{id}"))
            .and_then(|s| {
                let (d, b) = s.split_once(' ')?;
                Some((d.parse().ok()?, b.parse().ok()?))
            })
            .filter(|(d, _)| *d == day)
            .unwrap_or((day, 0))
    }
    /// Whether background downloads for this account are within budget.
    /// Only Gmail publishes (and enforces) a daily download limit.
    pub(super) fn within_budget(&self, a: &Account) -> bool {
        if a.provider != Provider::Gmail {
            return true;
        }
        let day = chrono::Utc::now().timestamp() / 86_400;
        let mut limits = self.limits.lock().unwrap();
        let entry = limits
            .traffic
            .entry(a.id.clone())
            .or_insert_with(|| self.saved_traffic(&a.id, day));
        entry.0 != day || entry.1 < GMAIL_DAILY_BUDGET
    }
}

/// Whether `error` is the connection failing (rather than the server
/// refusing or saying something unreadable): nothing more can be asked on it.
fn connection_failed(error: &anyhow::Error) -> bool {
    error.downcast_ref::<imap::error::Error>().is_some_and(|e| {
        matches!(
            e,
            imap::error::Error::Io(_)
                | imap::error::Error::ConnectionLost
                | imap::error::Error::Parse(_)
                | imap::error::Error::Tls(_)
                | imap::error::Error::TlsHandshake(_)
        )
    })
}

/// APPEND's date-time for a message: its Date header, if it has a sane
/// one, else `received` (UTC seconds) where sane; else none, and the
/// server dates it now.
/// When an appended message arrived, for APPEND's date-time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Arrived {
    #[default]
    Unknown,
    /// UTC seconds (an mbox `From ` line's, a cached message's date), used
    /// only where the message has no usable Date.
    Around(i64),
    /// UTC seconds the other server gave (its INTERNALDATE), kept as is:
    /// mail moved between accounts keeps when it arrived.
    At(i64),
}
impl From<Option<i64>> for Arrived {
    fn from(at: Option<i64>) -> Self {
        at.map_or(Self::Unknown, Self::Around)
    }
}

fn append_date(raw: &[u8], received: Arrived) -> Option<chrono::DateTime<chrono::FixedOffset>> {
    // Not before 1971 nor in the future: a server refuses those.
    let now = chrono::Utc::now().timestamp();
    let sane = |t: i64| (31_536_000..=now + 86_400).contains(&t);
    let at = |t: i64| Some(chrono::DateTime::from_timestamp(t, 0)?.fixed_offset());
    match received {
        Arrived::At(t) if sane(t) => at(t),
        Arrived::Around(t) => message_date(raw)
            .filter(|d| sane(d.timestamp()))
            .or_else(|| at(t).filter(|d| sane(d.timestamp()))),
        _ => message_date(raw).filter(|d| sane(d.timestamp())),
    }
}
/// A message's Date header, if it reads as one.
fn message_date(raw: &[u8]) -> Option<chrono::DateTime<chrono::FixedOffset>> {
    use mailparse::MailHeaderMap as _;
    let (headers, _) = mailparse::parse_headers(raw).ok()?;
    let date = headers.get_first_value("Date")?;
    chrono::DateTime::parse_from_rfc2822(date.trim()).ok()
}

/// Whether a message's header block has bytes outside ASCII (UTF-8
/// headers, RFC 6532), which IMAP carries with APPEND's UTF8 form.
fn utf8_headers(raw: &[u8]) -> bool {
    let end = memchr::memmem::find(raw, b"\r\n\r\n").unwrap_or(raw.len());
    !raw[..end].is_ascii()
}

/// A message as an APPEND literal: literal8 (`~{n}`, RFC 3516 §4.4)
/// where it holds NULs, which no plain literal may (RFC 9051 §4.3), and
/// the server has BINARY; a plain literal otherwise.
pub(super) fn message_literal(raw: &[u8], binary: bool) -> crate::sync::stream::Part<'_> {
    if binary && needs_literal8(raw) {
        crate::sync::stream::Part::Literal8(raw)
    } else {
        crate::sync::stream::Part::Literal(raw)
    }
}
/// Whether a message holds NULs (a part sent `binary`, RFC 3030), which
/// only literal8 carries.
fn needs_literal8(raw: &[u8]) -> bool {
    memchr::memchr(0, raw).is_some()
}

/// What a batch of APPENDs (`Connection::append_many`) added before one
/// failed: the first `added` messages, by the commands whose replies are
/// `heard` (how many each added, and what the server sent). Carried as
/// the failure's context; shown as the failure itself.
#[derive(Debug)]
pub(super) struct PartlyAppended {
    pub(super) added: usize,
    pub(super) heard: Vec<(usize, Vec<u8>)>,
    reason: String,
}
impl std::fmt::Display for PartlyAppended {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.reason)
    }
}

/// Flags as APPEND writes them, without \\Recent (servers set it).
fn flag_list(flags: &[imap::types::Flag<'_>]) -> String {
    flags
        .iter()
        .filter(|f| **f != imap::types::Flag::Recent)
        .map(|f| f.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// When a URL made for one delivery stops working (RFC 4467 §3:
/// `;EXPIRE=`, checked by the server's clock): soon, as it is made just
/// before the message is handed over and fetched at once, with a margin
/// for a computer whose clock is off (this is the computer's time, not
/// the server's).
fn url_expiry(now: chrono::DateTime<chrono::Utc>) -> String {
    (now + chrono::Duration::hours(4))
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}

/// A mailbox name in an IMAP URL (RFC 5092): percent-encoded where it
/// isn't plain.
fn url_mailbox(name: &str) -> String {
    name.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~!$&'()*+,=:@".contains(&b) || b == b'/' {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// A user name in an IMAP URL (RFC 5092 `enc-user`): only unreserved
/// characters, sub-delims but `;`, and `&` and `=` are left as they are;
/// `@`, `/`, `:` and `;` are escaped, so an address can be a user name.
fn url_user(name: &str) -> String {
    name.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~!$&'()*+,=".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// SIZE in a STATUS reply: `* STATUS "Sent" (SIZE 123456)`. Read from the
/// attribute list after the mailbox name, which may itself say SIZE.
fn status_size(heard: &[u8]) -> Option<u64> {
    status_value(heard, "SIZE")
}
/// A number among a STATUS reply's items (`* STATUS "Sent" (SIZE 1024
/// DELETED 2)`), by name.
fn status_value(heard: &[u8], item: &str) -> Option<u64> {
    let text = String::from_utf8_lossy(heard);
    text.lines().find_map(|line| {
        let rest = line.strip_prefix("* ")?;
        if !rest.get(..7)?.eq_ignore_ascii_case("STATUS ") {
            return None;
        }
        // The list is the line's last parenthesized group.
        let open = rest.rfind('(')?;
        let list = rest[open + 1..].trim_end().strip_suffix(')')?;
        let words: Vec<&str> = list.split_ascii_whitespace().collect();
        words
            .chunks(2)
            .find(|c| c.len() == 2 && c[0].eq_ignore_ascii_case(item))
            .and_then(|c| c[1].parse().ok())
    })
}

/// The URL in a GENURLAUTH reply: `* GENURLAUTH "imap://…:internal:…"`,
/// a quoted string or a literal (RFC 4467 §7; RFC 9051 §4.3).
fn authorized_url(heard: &[u8]) -> Option<String> {
    use crate::sync::transport::{Token, tokens, untagged_replies};
    untagged_replies(heard).iter().find_map(|reply| {
        let rest = reply
            .get(..11)
            .filter(|p| p.eq_ignore_ascii_case("GENURLAUTH "))
            .map(|_| &reply[11..])?;
        match tokens(rest).into_iter().next() {
            Some(Token::Text(url)) if url.starts_with("imap://") => Some(url),
            _ => None,
        }
    })
}

#[cfg(test)]
mod url_tests {
    use super::*;

    #[test]
    fn imap_urls_and_their_authorization() {
        assert_eq!(url_mailbox("Sent Items"), "Sent%20Items");
        // Four hours on, by this computer's clock.
        let now = chrono::DateTime::parse_from_rfc3339("2026-11-23T10:00:00Z")
            .unwrap()
            .to_utc();
        assert_eq!(url_expiry(now), "2026-11-23T14:00:00Z");
        assert_eq!(url_mailbox("INBOX/Work"), "INBOX/Work");
        assert_eq!(url_mailbox("ana@example.com"), "ana@example.com");
        let heard = b"* GENURLAUTH \"imap://ana@mail.example/Sent;UIDVALIDITY=7/;UID=3;urlauth=submit+ana:internal:91354a473744909de610943775f92038\"\r\na5 OK done\r\n";
        assert_eq!(
            authorized_url(heard).as_deref(),
            Some(
                "imap://ana@mail.example/Sent;UIDVALIDITY=7/;UID=3;urlauth=submit+ana:internal:91354a473744909de610943775f92038"
            )
        );
        assert_eq!(authorized_url(b"a5 NO no\r\n"), None);
        assert_eq!(
            authorized_url(b"* GENURLAUTH {22}\r\nimap://a@b/S;urlauth=x\r\na5 OK done\r\n")
                .as_deref(),
            Some("imap://a@b/S;urlauth=x")
        );
        assert_eq!(
            status_size(b"* STATUS \"Sent Items\" (SIZE 44827)\r\na3 OK\r\n"),
            Some(44827)
        );
        assert_eq!(
            status_size(b"* STATUS INBOX (MESSAGES 3 SIZE 9)\r\n"),
            Some(9)
        );
        assert_eq!(status_size(b"a3 OK\r\n"), None);
        assert_eq!(
            flag_list(&[imap::types::Flag::Seen, imap::types::Flag::Recent]),
            "\\Seen"
        );
        // APPEND's date: Date where it reads, else the mbox line's time.
        let dated = b"Date: Mon, 1 Jan 2024 10:00:00 +0100\r\n\r\nx";
        assert_eq!(
            append_date(dated, Arrived::Around(1)).unwrap().timestamp(),
            1_704_099_600
        );
        // Another server's INTERNALDATE wins over Date.
        assert_eq!(
            append_date(dated, Arrived::At(1_704_103_200))
                .unwrap()
                .timestamp(),
            1_704_103_200
        );
        let undated = b"Date: someday\r\n\r\nx";
        assert_eq!(
            append_date(undated, Arrived::Around(1_704_103_200))
                .unwrap()
                .timestamp(),
            1_704_103_200
        );
        assert_eq!(append_date(undated, Arrived::Unknown), None);
        assert_eq!(append_date(undated, Arrived::Around(5)), None);
        assert_eq!(
            append_date(dated, Arrived::At(5)).unwrap().timestamp(),
            1_704_099_600
        );
    }
}
