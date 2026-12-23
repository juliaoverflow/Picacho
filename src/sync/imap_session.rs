//! An IMAP session: imap-next's `Client` driven over Picacho's own stream
//! (`ImapStream`), replies framed and read with imap-codec.
//!
//! Most commands are sent as text (`Client::enqueue_raw_command`) and
//! answered with the untagged responses' bytes, as the server sent them,
//! which `imap.rs` reads; LOGIN, AUTHENTICATE and IDLE go as imap-next's
//! typed commands.
use super::{stream::ImapStream, wire::RESPONSE_LIMIT};
use imap_codec::{
    ResponseCodec,
    decode::Decoder,
    encode::Fragment,
    fragmentizer::{FragmentInfo, Fragmentizer, LiteralAnnouncement},
    imap_types::{
        IntoStatic,
        auth::{AuthMechanism, AuthenticateData},
        command::{Command, CommandBody},
        core::{LiteralMode, Tag, TagGenerator},
        fetch::MessageDataItem,
        flag::Flag,
        response::{Code, CommandContinuationRequest, Data, Response, Status, StatusBody},
        secret::Secret,
    },
};
use imap_next::{
    Interrupt, Io, State,
    client::{self, Client, Event},
};
use std::{
    borrow::Cow,
    collections::HashSet,
    io::{self, Read, Write},
    time::Duration,
};

/// What went wrong with an IMAP command.
#[derive(Debug)]
pub(crate) enum ImapError {
    /// Reading from or writing to the server failed.
    Io(io::Error),
    /// The server closed the connection (or said BYE) before answering.
    ConnectionLost,
    /// The server refused the command (NO), with what it said: its
    /// response code (`[OVERQUOTA]`…) and text.
    No(String),
    /// The server took the command for a mistake (BAD), with what it said.
    Bad(String),
    /// A reply that couldn't be read, read to its end (so the connection
    /// can still be used); its first bytes.
    Unreadable(Vec<u8>),
    /// The server didn't follow the protocol (a reply too long, a
    /// continuation that never came…).
    Protocol(String),
}
pub(crate) type ImapResult<T> = std::result::Result<T, ImapError>;
impl std::fmt::Display for ImapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => e.fmt(f),
            Self::ConnectionLost => f.write_str("Connection Lost"),
            Self::No(text) => write!(f, "No Response: {text}"),
            Self::Bad(text) => write!(f, "Bad Response: {text}"),
            Self::Unreadable(_) => f.write_str("Unable to parse status response"),
            Self::Protocol(why) => f.write_str(why),
        }
    }
}
impl std::error::Error for ImapError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}
impl From<io::Error> for ImapError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl ImapError {
    /// The connection can't be used any more (as opposed to a refusal).
    pub(crate) fn broken(&self) -> bool {
        matches!(
            self,
            Self::Io(_) | Self::ConnectionLost | Self::Unreadable(_) | Self::Protocol(_)
        )
    }
}

/// What a server says it can do (CAPABILITY), each as it named it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Capabilities(Vec<String>);
impl Capabilities {
    pub(crate) fn has_str(&self, name: &str) -> bool {
        self.0.iter().any(|c| c.eq_ignore_ascii_case(name))
    }
    pub(crate) fn iter(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }
}

/// One message of a FETCH reply.
#[derive(Clone, Debug)]
pub(crate) struct Fetch {
    pub(crate) uid: Option<u32>,
    pub(crate) items: Vec<MessageDataItem<'static>>,
}
impl Fetch {
    /// The whole message (`BODY[]`, or `RFC822`).
    pub(crate) fn body(&self) -> Option<&[u8]> {
        self.items.iter().find_map(|item| match item {
            MessageDataItem::BodyExt {
                section: None,
                origin: None,
                data,
            }
            | MessageDataItem::Rfc822(data) => data.0.as_ref().map(AsRef::as_ref),
            _ => None,
        })
    }
    pub(crate) fn bodystructure(
        &self,
    ) -> Option<&imap_codec::imap_types::body::BodyStructure<'static>> {
        self.items.iter().find_map(|item| match item {
            MessageDataItem::BodyStructure(bs) => Some(bs),
            _ => None,
        })
    }
}

/// How an IDLE ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IdleOutcome {
    /// The server said something: the mailbox may have changed.
    MailboxChanged,
    /// Nothing came before the time was up.
    TimedOut,
}

/// What the server answered a command: the untagged responses that came
/// first, each whole with its literals, and its tagged reply.
struct Answer {
    untagged: Vec<Vec<u8>>,
    tagged: Vec<u8>,
}

/// What the client handed back next (see `ImapSession::pump`).
// Handed straight to a match, never stored: boxing would cost an
// allocation per response.
#[allow(clippy::large_enum_variant)]
enum Pumped {
    Event(Event),
    /// A response that couldn't be read (its bytes are `received_bytes`'),
    /// or one too long to keep.
    Unreadable(client::Error),
    /// Nothing came before the time a waiting read had (IDLE).
    TimedOut,
}

pub(crate) struct ImapSession {
    stream: ImapStream,
    client: Client,
    tags: TagGenerator,
    buffer: Vec<u8>,
    /// Whose `[ALERT]`s its server's are (`imap_alerts`).
    account: String,
    /// The connection failed or was signed out of: nothing more is sent.
    ended: bool,
    /// An IDLE was left without DONE, as its wait was interrupted.
    idling: bool,
    /// OBJECTID+ is on: its ids are read as RFC 8474's (`imap_objectid`).
    pub(super) object_ids: Option<super::imap_objectid::ObjectIds>,
}
impl ImapSession {
    /// A session on a connection whose greeting was already read.
    pub(crate) fn new(stream: ImapStream) -> Self {
        // `client::Options` can't be built with its fields from outside.
        let mut options = client::Options::default();
        options.crlf_relaxed = true;
        options.max_response_size = RESPONSE_LIMIT as u32;
        options.discard_greeting = true;
        Self {
            stream,
            client: Client::new(options),
            tags: TagGenerator::new(),
            buffer: vec![0; 16 * 1024],
            account: String::new(),
            ended: false,
            idling: false,
            object_ids: None,
        }
    }
    /// The account whose ids OBJECTID+ gives, where it is on.
    pub(crate) fn object_account(&self) -> Option<&str> {
        self.object_ids.as_ref().map(|ids| ids.own.as_str())
    }
    /// Whether ids of one's own messages say nothing in the mailbox
    /// selected (it's another account's).
    pub(crate) fn ids_are_anothers(&self) -> bool {
        self.object_ids.as_ref().is_some_and(|ids| ids.elsewhere())
    }
    /// Notes the server's `[ALERT]`s as `account`'s.
    pub(crate) fn alerts_for(&mut self, account: &str) {
        account.clone_into(&mut self.account);
    }
    pub(crate) fn get_ref(&self) -> &ImapStream {
        &self.stream
    }
    /// Drives the client to its next event: writes what it has to send,
    /// reads what it needs to hear. With `waiting` (IDLE), a read that
    /// runs out of time is `Pumped::TimedOut`, not an error.
    fn pump(&mut self, waiting: bool) -> ImapResult<Pumped> {
        let pumped = self.pump_once(waiting);
        match &pumped {
            Ok(Pumped::Event(
                Event::StatusReceived { .. }
                | Event::CommandRejected { .. }
                | Event::RawCommandRejected { .. }
                | Event::AuthenticateStatusReceived { .. }
                | Event::IdleRejected { .. },
            ))
            | Ok(Pumped::Unreadable(client::Error::MalformedMessage { .. })) => {
                super::imap_alerts::note(&self.account, self.client.received_bytes());
            }
            Ok(_) => {}
            Err(_) => self.ended = true,
        }
        pumped
    }
    fn pump_once(&mut self, waiting: bool) -> ImapResult<Pumped> {
        loop {
            match self.client.next() {
                Ok(event) => return Ok(Pumped::Event(event)),
                Err(Interrupt::Error(e)) => return Ok(Pumped::Unreadable(e)),
                Err(Interrupt::Io(Io::Output(bytes))) => {
                    self.stream.write_all(&bytes)?;
                    self.stream.flush()?;
                }
                Err(Interrupt::Io(Io::NeedMoreInput)) => {
                    let read = match self.stream.read(&mut self.buffer) {
                        Ok(read) => read,
                        Err(e)
                            if waiting
                                && matches!(
                                    e.kind(),
                                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                                ) =>
                        {
                            return Ok(Pumped::TimedOut);
                        }
                        Err(e) => return Err(e.into()),
                    };
                    if read == 0 {
                        return Err(ImapError::ConnectionLost);
                    }
                    self.client.enqueue_input(&self.buffer[..read]);
                }
            }
        }
    }
    /// What the server answers the command tagged `tag`, already queued:
    /// its untagged responses up to its tagged reply, each as sent.
    /// AUTHENTICATE's challenges are answered by `step` (nothing cancels).
    fn answer(
        &mut self,
        tag: &Tag<'static>,
        mut step: impl FnMut(&[u8]) -> Option<Vec<u8>>,
    ) -> ImapResult<Answer> {
        let ours = |bytes: &[u8]| {
            bytes.starts_with(tag.as_ref().as_bytes())
                && bytes.get(tag.as_ref().len()) == Some(&b' ')
        };
        let mut untagged = Vec::new();
        let mut too_long = false;
        let mut steps = 0;
        let tagged = loop {
            match self.pump(false)? {
                Pumped::Event(
                    Event::StatusReceived { status }
                    | Event::CommandRejected { status, .. }
                    | Event::RawCommandRejected { status, .. }
                    | Event::AuthenticateStatusReceived { status, .. }
                    | Event::IdleRejected { status, .. },
                ) => match status {
                    Status::Tagged(t) if t.tag == *tag => {
                        break self.client.received_bytes().to_vec();
                    }
                    // Another command's (or one sent before this session
                    // read it): no answer to this one.
                    Status::Tagged(_) => {}
                    Status::Untagged(_) | Status::Bye(_) => {
                        untagged.push(self.client.received_bytes().to_vec())
                    }
                },
                Pumped::Event(Event::DataReceived { .. }) => {
                    untagged.push(self.client.received_bytes().to_vec())
                }
                Pumped::Event(Event::AuthenticateContinuationRequestReceived {
                    continuation_request,
                    ..
                }) => {
                    steps += 1;
                    let answer = if steps > MAX_SASL_STEPS {
                        None
                    } else {
                        step(&challenge(continuation_request))
                    };
                    let data = match answer {
                        Some(answer) => AuthenticateData::r#continue(answer),
                        None => AuthenticateData::Cancel,
                    };
                    let _ = self.client.set_authenticate_data(data);
                }
                Pumped::Event(_) => {}
                Pumped::Unreadable(client::Error::ResponseTooLong { .. }) => too_long = true,
                Pumped::Unreadable(_) => {
                    let bytes = self.client.received_bytes();
                    // A tagged reply imap-codec can't read is still read
                    // here, by its words (`completed`).
                    if ours(bytes) {
                        break bytes.to_vec();
                    }
                    if bytes.starts_with(b"* ") {
                        untagged.push(bytes.to_vec());
                    }
                }
                Pumped::TimedOut => unreachable!("only waiting reads time out"),
            }
        };
        // The rest of the reply was read: the session can still be used.
        if too_long {
            return Err(ImapError::Protocol(
                t!("sync-wire-mail-server-response-exceeds-the-32").into(),
            ));
        }
        if steps > MAX_SASL_STEPS {
            return Err(ImapError::Protocol(
                t!("sync-imap-session-sign-in-too-many-steps").into(),
            ));
        }
        if let Some(ids) = &mut self.object_ids {
            untagged = untagged.into_iter().map(|r| ids.plain(r)).collect();
        }
        Ok(Answer { untagged, tagged })
    }
    /// Sends `command` (without its tag or final CRLF; literals in it are
    /// sent as RFC 3501 §7.5 says), returning what the server answered.
    fn exchange(&mut self, command: &[u8]) -> ImapResult<Answer> {
        let tag = self.tags.generate();
        let mut line = Vec::with_capacity(tag.as_ref().len() + command.len() + 3);
        line.extend_from_slice(tag.as_ref().as_bytes());
        line.push(b' ');
        line.extend_from_slice(command);
        line.extend_from_slice(b"\r\n");
        let fragments = fragments(&line)
            .ok_or_else(|| ImapError::Bad(t!("sync-imap-session-cant-send-command").into()))?;
        self.client.enqueue_raw_command(tag.clone(), fragments);
        self.answer(&tag, |_| None)
    }
    /// Sends a command imap-next encodes, returning what the server
    /// answered.
    fn typed(
        &mut self,
        body: CommandBody<'static>,
        step: impl FnMut(&[u8]) -> Option<Vec<u8>>,
    ) -> ImapResult<Answer> {
        let tag = self.tags.generate();
        let command = Command {
            tag: tag.clone(),
            body,
        };
        self.client.enqueue_command(command);
        self.answer(&tag, step)
    }
    /// The command's tagged reply as a result: OK, or NO or BAD with what
    /// the server said.
    fn completed(tagged: &[u8]) -> ImapResult<()> {
        let text = String::from_utf8_lossy(tagged);
        let rest = text
            .split_once(' ')
            .map_or("", |(_, rest)| rest)
            .trim_end_matches(['\r', '\n']);
        let (status, said) = rest.split_once(' ').unwrap_or((rest, ""));
        let said = said.trim();
        let said = if said.is_empty() {
            "no explanation given".to_owned()
        } else {
            said.to_owned()
        };
        if status.eq_ignore_ascii_case("OK") {
            Ok(())
        } else if status.eq_ignore_ascii_case("NO") {
            Err(ImapError::No(said))
        } else if status.eq_ignore_ascii_case("BAD") {
            Err(ImapError::Bad(said))
        } else {
            Err(ImapError::Unreadable(tagged.to_vec()))
        }
    }
    /// Runs a command, returning the untagged responses' bytes that came
    /// before its OK, in order.
    pub(crate) fn run_command_and_read_response(
        &mut self,
        command: impl AsRef<[u8]>,
    ) -> ImapResult<Vec<u8>> {
        let answer = self.exchange(command.as_ref())?;
        Self::completed(&answer.tagged)?;
        Ok(answer.untagged.concat())
    }
    pub(crate) fn run_command_and_check_ok(&mut self, command: impl AsRef<[u8]>) -> ImapResult<()> {
        let answer = self.exchange(command.as_ref())?;
        Self::completed(&answer.tagged)
    }
    pub(crate) fn capabilities(&mut self) -> ImapResult<Capabilities> {
        let answer = self.exchange(b"CAPABILITY")?;
        Self::completed(&answer.tagged)?;
        let mut out = Vec::new();
        for response in &answer.untagged {
            match ResponseCodec::new().decode(response) {
                Ok((_, Response::Data(Data::Capability(caps)))) => {
                    out.extend(caps.as_ref().iter().map(|c| c.to_string()));
                }
                Ok(_) => {}
                // A list imap-codec refuses is still a list of words.
                Err(_) => {
                    let text = String::from_utf8_lossy(response);
                    if let Some(listed) = text.strip_prefix("* ").and_then(|t| {
                        t.get(..11)
                            .filter(|w| w.eq_ignore_ascii_case("CAPABILITY "))
                            .map(|_| &t[11..])
                    }) {
                        out.extend(listed.split_ascii_whitespace().map(str::to_owned));
                    }
                }
            }
        }
        Ok(Capabilities(out))
    }
    /// DELETE `mailbox` (a wire name).
    pub(crate) fn delete(&mut self, mailbox: &str) -> ImapResult<()> {
        self.run_command_and_check_ok(format!("DELETE {}", quoted(mailbox)?))
    }
    /// UNSUBSCRIBE `mailbox` (a wire name).
    pub(crate) fn unsubscribe(&mut self, mailbox: &str) -> ImapResult<()> {
        self.run_command_and_check_ok(format!("UNSUBSCRIBE {}", quoted(mailbox)?))
    }
    pub(crate) fn noop(&mut self) -> ImapResult<()> {
        self.run_command_and_check_ok("NOOP")
    }
    /// Leaves the selected mailbox, `name` (a wire name), on a server
    /// without UNSELECT. CLOSE alone would expunge the mail marked deleted
    /// there; after EXAMINE it removes nothing (RFC 9051 §6.4.1), and a
    /// refused EXAMINE leaves no mailbox selected (§6.3.2).
    pub(crate) fn close_unchanged(&mut self, name: &str) -> ImapResult<()> {
        match self.examine(name) {
            Ok(_) => self.run_command_and_check_ok("CLOSE"),
            Err(ImapError::No(_)) => Ok(()),
            Err(e) => Err(e),
        }
    }
    pub(crate) fn expunge(&mut self) -> ImapResult<()> {
        self.run_command_and_check_ok("EXPUNGE")
    }
    pub(crate) fn uid_expunge(&mut self, set: impl AsRef<str>) -> ImapResult<()> {
        self.run_command_and_check_ok(format!("UID EXPUNGE {}", set.as_ref()))
    }
    pub(crate) fn uid_store(
        &mut self,
        set: impl AsRef<str>,
        query: impl AsRef<str>,
    ) -> ImapResult<()> {
        self.run_command_and_check_ok(format!("UID STORE {} {}", set.as_ref(), query.as_ref()))
    }
    /// LOGOUT. The server says BYE and closes the connection.
    pub(crate) fn logout(&mut self) -> ImapResult<()> {
        let result = self.say_logout();
        self.ended = true;
        result
    }
    /// LOGOUT, if the connection still works and it wasn't sent: a session
    /// that is let go for any reason ends so (RFC 9051 §3.4).
    pub(crate) fn sign_off(&mut self) {
        if self.ended {
            return;
        }
        if !self.stream.stopping() {
            let _ = self.logout();
            return;
        }
        // Interrupted: the server is still told, but not heard.
        self.ended = true;
        let done = if self.idling { "DONE\r\n" } else { "" };
        let tag = self.tags.generate();
        let goodbye = format!("{done}{} LOGOUT\r\n", tag.as_ref());
        let _ = self
            .stream
            .write_all(goodbye.as_bytes())
            .and_then(|()| self.stream.flush());
    }
    fn say_logout(&mut self) -> ImapResult<()> {
        match self.run_command_and_check_ok("LOGOUT") {
            Err(ImapError::ConnectionLost) => Ok(()),
            other => other,
        }
    }
    /// UID SEARCH, the UIDs found.
    pub(crate) fn uid_search(&mut self, query: impl AsRef<str>) -> ImapResult<HashSet<u32>> {
        let answer = self.exchange(format!("UID SEARCH {}", query.as_ref()).as_bytes())?;
        Self::completed(&answer.tagged)?;
        let mut out = HashSet::new();
        for response in &answer.untagged {
            match ResponseCodec::new().decode(response) {
                Ok((_, Response::Data(Data::Search(ids, ..)))) => {
                    out.extend(ids.iter().map(|id| id.get()));
                }
                Ok(_) => {}
                Err(_) if keyword(response) == Some("SEARCH") => {
                    return Err(ImapError::Unreadable(response.clone()));
                }
                Err(_) => {}
            }
        }
        Ok(out)
    }
    /// UID FETCH, the messages described. Every FETCH reply is read
    /// (unasked ones about other messages too); one that can't be read
    /// fails the command, once the rest of the reply was read.
    pub(crate) fn uid_fetch(
        &mut self,
        set: impl AsRef<str>,
        query: impl AsRef<str>,
    ) -> ImapResult<Vec<Fetch>> {
        let command = format!("UID FETCH {} {}", set.as_ref(), query.as_ref());
        let answer = self.exchange(command.as_bytes())?;
        Self::completed(&answer.tagged)?;
        let mut out = Vec::new();
        let mut unreadable = None;
        for response in &answer.untagged {
            match ResponseCodec::new().decode(response) {
                Ok((_, Response::Data(Data::Fetch { items, .. }))) => {
                    let items: Vec<MessageDataItem<'static>> = items
                        .into_inner()
                        .into_iter()
                        .map(IntoStatic::into_static)
                        .collect();
                    let uid = items.iter().find_map(|i| match i {
                        MessageDataItem::Uid(uid) => Some(uid.get()),
                        _ => None,
                    });
                    out.push(Fetch { uid, items });
                }
                Ok(_) => {}
                Err(_) if matches!(keyword(response), Some("FETCH" | "UIDFETCH")) => {
                    unreadable.get_or_insert_with(|| response.clone());
                }
                Err(_) => {}
            }
        }
        match unreadable {
            Some(bytes) => Err(ImapError::Unreadable(bytes)),
            None => Ok(out),
        }
    }
    /// EXAMINE `name` (a wire name), its UIDVALIDITY.
    pub(crate) fn examine(&mut self, name: &str) -> ImapResult<Option<u32>> {
        let answer = self.exchange(format!("EXAMINE {}", quoted(name)?).as_bytes())?;
        Self::completed(&answer.tagged)?;
        Ok(answer.untagged.iter().find_map(|response| {
            match ResponseCodec::new().decode(response) {
                Ok((
                    _,
                    Response::Status(Status::Untagged(StatusBody {
                        code: Some(Code::UidValidity(v)),
                        ..
                    })),
                )) => Some(v.get()),
                _ => None,
            }
        }))
    }
    /// APPEND of one message with `flags`, dated `date` where given, as a
    /// synchronizing literal.
    pub(crate) fn append(
        &mut self,
        mailbox: &str,
        raw: &[u8],
        flags: &[Flag<'_>],
        date: Option<chrono::DateTime<chrono::FixedOffset>>,
    ) -> ImapResult<()> {
        let quoted = quoted(mailbox)?;
        let flags = flags
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        let date = date
            .map(|d| format!(" \"{}\"", d.format("%d-%b-%Y %H:%M:%S %z")))
            .unwrap_or_default();
        let mut command =
            format!("APPEND {quoted} ({flags}){date} {{{}}}\r\n", raw.len()).into_bytes();
        command.extend_from_slice(raw);
        self.run_command_and_check_ok(command)
    }
    /// LOGIN, with the user name and password as IMAP strings (quoted, or
    /// literals where they need it).
    pub(crate) fn login(&mut self, user: &str, password: &str) -> ImapResult<()> {
        let body = CommandBody::login(user.to_owned(), password.to_owned())
            .map_err(|_| ImapError::Bad(t!("sync-imap-session-cant-send-sign-in").into()))?;
        let answer = self.typed(body, |_| None)?;
        Self::completed(&answer.tagged)
    }
    /// AUTHENTICATE with SASL `mechanism`: `initial` goes with the command
    /// (SASL-IR; empty is sent as `=`); each challenge is answered with
    /// what `step` makes of it, and the exchange cancelled where it makes
    /// nothing.
    pub(crate) fn authenticate(
        &mut self,
        mechanism: &str,
        initial: Option<Vec<u8>>,
        step: impl FnMut(&[u8]) -> Option<Vec<u8>>,
    ) -> ImapResult<()> {
        let mechanism = AuthMechanism::try_from(mechanism.to_owned())
            .map_err(|_| ImapError::Bad(t!("sync-imap-session-cant-send-sign-in").into()))?;
        let body = CommandBody::Authenticate {
            mechanism,
            initial_response: initial.map(|i| Secret::new(Cow::Owned(i))),
        };
        let answer = self.typed(body, step)?;
        Self::completed(&answer.tagged)
    }
    /// IDLE until the server says something or `timeout` passes, then
    /// DONE.
    pub(crate) fn idle_wait(&mut self, timeout: Duration) -> ImapResult<IdleOutcome> {
        let result = self.idle(timeout);
        self.stream.wait_for(None);
        result
    }
    fn idle(&mut self, timeout: Duration) -> ImapResult<IdleOutcome> {
        let tag = self.tags.generate();
        self.client.enqueue_command(Command {
            tag: tag.clone(),
            body: CommandBody::Idle,
        });
        let mut changed = false;
        // The server said to go ahead, and DONE wasn't sent yet: reads may
        // wait until the time is up.
        let mut idling = false;
        loop {
            let news = match self.pump(idling)? {
                // Interrupted: `sign_off` ends it.
                Pumped::TimedOut if self.stream.stopping() => {
                    self.idling = true;
                    return Ok(IdleOutcome::TimedOut);
                }
                Pumped::TimedOut => {
                    self.done();
                    idling = false;
                    false
                }
                Pumped::Event(Event::IdleAccepted { .. }) => {
                    if changed {
                        self.done();
                    } else {
                        idling = true;
                        self.stream.wait_for(Some(timeout));
                    }
                    false
                }
                Pumped::Event(Event::IdleRejected { .. }) => {
                    Self::completed(self.client.received_bytes())?;
                    return Err(ImapError::Protocol(
                        t!("sync-imap-session-idle-refused").into(),
                    ));
                }
                Pumped::Event(Event::StatusReceived {
                    status: Status::Tagged(t),
                }) if t.tag == tag => {
                    Self::completed(self.client.received_bytes())?;
                    return Ok(if changed {
                        IdleOutcome::MailboxChanged
                    } else {
                        IdleOutcome::TimedOut
                    });
                }
                Pumped::Event(Event::StatusReceived {
                    status: Status::Bye(_),
                }) => return Err(ImapError::ConnectionLost),
                Pumped::Event(Event::StatusReceived {
                    status: Status::Untagged(_),
                })
                | Pumped::Event(Event::DataReceived { .. }) => true,
                Pumped::Unreadable(client::Error::ResponseTooLong { .. }) => true,
                // What the parser can't read (an ESEARCH update, NOTIFY's
                // STATUS with data it doesn't model) is news all the same.
                Pumped::Unreadable(_) => self.client.received_bytes().starts_with(b"* "),
                Pumped::Event(_) => false,
            };
            if news && !changed {
                changed = true;
                if idling {
                    self.done();
                    idling = false;
                }
            }
        }
    }
    /// Ends IDLE (DONE), with the usual limits on reads again.
    fn done(&mut self) {
        self.stream.wait_for(None);
        let _ = self.client.set_idle_done();
    }
}

/// A continuation request's challenge, decoded.
fn challenge(request: CommandContinuationRequest<'_>) -> Vec<u8> {
    match request {
        CommandContinuationRequest::Base64(data) => data.into_owned(),
        CommandContinuationRequest::Basic(basic) => {
            // A server sending text where base64 belongs: read it as base64
            // where it is (some put a space before it).
            let text = basic.text().inner().trim();
            base64::Engine::decode(&base64::engine::general_purpose::STANDARD, text)
                .unwrap_or_default()
        }
    }
}
/// A whole command (tag, text and literals, CRLF ended) as imap-next sends
/// it: its lines, each literal after the line announcing it, with its mode
/// (`{n}` waits for the server's go-ahead, LITERAL+'s `{n+}` doesn't).
/// `None` where it isn't one whole command.
fn fragments(command: &[u8]) -> Option<Vec<Fragment>> {
    let mut framing = Fragmentizer::without_max_message_size();
    framing.enqueue_bytes(command);
    let mut out = Vec::new();
    let mut mode = LiteralMode::Sync;
    while let Some(info) = framing.progress() {
        let data = framing.fragment_bytes(info).to_vec();
        match info {
            FragmentInfo::Line { announcement, .. } => {
                if let Some(LiteralAnnouncement { mode: m, .. }) = announcement {
                    mode = m;
                }
                out.push(Fragment::Line { data });
            }
            FragmentInfo::Literal { .. } => out.push(Fragment::Literal { data, mode }),
        }
        if framing.is_message_complete() {
            let whole = framing.message_bytes().len() == command.len();
            return whole.then_some(out);
        }
    }
    None
}

/// A mailbox name as an IMAP quoted string.
fn quoted(name: &str) -> ImapResult<String> {
    super::imap::quote(name).map_err(|e| ImapError::Bad(format!("{e:#}")))
}
/// The most challenges one AUTHENTICATE answers.
const MAX_SASL_STEPS: usize = 16;

/// An untagged response's keyword: `FETCH` in `* 3 FETCH (…)`, `LIST` in
/// `* LIST (…)`, uppercase.
pub(crate) fn keyword(response: &[u8]) -> Option<&'static str> {
    const KNOWN: [&str; 14] = [
        "FETCH",
        "UIDFETCH",
        "LIST",
        "LSUB",
        "STATUS",
        "SEARCH",
        "METADATA",
        "EXISTS",
        "RECENT",
        "EXPUNGE",
        "FLAGS",
        "CAPABILITY",
        "VANISHED",
        "ENABLED",
    ];
    let rest = response.strip_prefix(b"* ")?;
    let rest = match rest.iter().position(|b| !b.is_ascii_digit()) {
        Some(0) => rest,
        Some(at) => rest[at..].strip_prefix(b" ")?,
        None => return None,
    };
    let end = rest
        .iter()
        .position(|b| !(b.is_ascii_alphanumeric() || *b == b'-'))
        .unwrap_or(rest.len());
    let word = &rest[..end];
    KNOWN
        .into_iter()
        .find(|k| k.as_bytes().eq_ignore_ascii_case(word))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::model::{Account, Provider, Secret};
    use std::io::{BufRead, BufReader};

    /// A loopback server greeting with PREAUTH that answers IDLE with a
    /// go-ahead, then `during` (if anything) after a moment, and DONE with
    /// OK. Returns the lines it heard.
    fn idle_server(
        during: &'static str,
    ) -> (u16, Vec<u8>, crate::sys::thread::JoinHandle<Vec<String>>) {
        let (cert, acceptor) = crate::manage::backend::protocol_tests_tls().unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = crate::sys::thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            let mut r = BufReader::new(acceptor.accept(socket).unwrap());
            write!(r.get_mut(), "* PREAUTH [CAPABILITY IMAP4rev1 IDLE] hi\r\n").unwrap();
            let mut seen = Vec::new();
            let mut idling = None;
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap_or(0) == 0 {
                    return seen;
                }
                let line = line.trim_end().to_owned();
                seen.push(line.clone());
                if line == "DONE" {
                    let tag: String = idling.take().unwrap();
                    write!(r.get_mut(), "{tag} OK idle done\r\n").unwrap();
                    continue;
                }
                let (tag, command) = line.split_once(' ').unwrap();
                match command {
                    "CAPABILITY" => {
                        write!(r.get_mut(), "* CAPABILITY IMAP4rev1 IDLE\r\n{tag} OK\r\n").unwrap()
                    }
                    "IDLE" => {
                        write!(r.get_mut(), "+ idling\r\n").unwrap();
                        if !during.is_empty() {
                            crate::sys::thread::sleep(Duration::from_millis(100));
                            write!(r.get_mut(), "{during}").unwrap();
                        }
                        idling = Some(tag.to_owned());
                    }
                    "LOGOUT" => {
                        write!(r.get_mut(), "* BYE\r\n{tag} OK\r\n").unwrap();
                        return seen;
                    }
                    _ => write!(r.get_mut(), "{tag} OK\r\n").unwrap(),
                }
            }
        });
        (port, cert, server)
    }
    fn session(port: u16, cert: &[u8]) -> ImapSession {
        let mut a = Account::new(Provider::Imap);
        a.incoming_host = "localhost".into();
        a.incoming_port = port;
        let tls = native_tls::TlsConnector::builder()
            .add_root_certificate(native_tls::Certificate::from_pem(cert).unwrap())
            .build()
            .unwrap();
        super::super::imap::imap_login(&a, &Secret::default(), &tls).unwrap()
    }

    /// IDLE ends with DONE when the time is up, or as soon as the server
    /// says anything, even what the parser can't read; the session goes
    /// on after.
    #[test]
    fn idle_ends_on_time_or_on_news() {
        for (during, outcome) in [
            ("", IdleOutcome::TimedOut),
            ("* 4 EXISTS\r\n", IdleOutcome::MailboxChanged),
            (
                "* OK [ALERT] Down at 18:00\r\n",
                IdleOutcome::MailboxChanged,
            ),
            (
                "* ESEARCH (TAG \"x\") ADDTO (1 7)\r\n",
                IdleOutcome::MailboxChanged,
            ),
        ] {
            let (port, cert, server) = idle_server(during);
            let mut session = session(port, &cert);
            session.alerts_for("idle-test");
            let wait = if during.is_empty() {
                Duration::from_millis(300)
            } else {
                Duration::from_secs(5)
            };
            assert_eq!(session.idle_wait(wait).unwrap(), outcome, "{during}");
            let alerts = super::super::imap_alerts::take("idle-test");
            assert_eq!(!alerts.is_empty(), during.contains("ALERT"), "{alerts:?}");
            session.noop().unwrap();
            session.logout().unwrap();
            let seen = server.join().unwrap();
            assert!(seen.iter().any(|l| l == "DONE"), "{seen:?}");
            assert!(seen.iter().any(|l| l.ends_with(" NOOP")), "{seen:?}");
        }
    }
    #[test]
    fn keywords_are_read_past_numbers() {
        assert_eq!(keyword(b"* 3 FETCH (UID 1)\r\n"), Some("FETCH"));
        assert_eq!(keyword(b"* 3 uidfetch (UID 1)\r\n"), Some("UIDFETCH"));
        assert_eq!(keyword(b"* LIST () \"/\" x\r\n"), Some("LIST"));
        assert_eq!(keyword(b"* MYRIGHTS x lr\r\n"), None);
        assert_eq!(keyword(b"* 3\r\n"), None);
    }
    #[test]
    fn commands_are_cut_at_their_literals() {
        let bytes = |f: &[Fragment]| -> Vec<u8> {
            f.iter()
                .flat_map(|f| match f {
                    Fragment::Line { data } | Fragment::Literal { data, .. } => data.clone(),
                })
                .collect()
        };
        let command = b"a1 APPEND x {2}\r\nab ~{3}\r\n\0\r\n {1+}\r\nz\r\n";
        let f = fragments(command).unwrap();
        assert_eq!(bytes(&f), command);
        let modes: Vec<Option<LiteralMode>> = f
            .iter()
            .map(|f| match f {
                Fragment::Literal { mode, .. } => Some(*mode),
                Fragment::Line { .. } => None,
            })
            .collect();
        assert_eq!(
            modes,
            [
                None,
                Some(LiteralMode::Sync),
                None,
                Some(LiteralMode::Sync),
                None,
                Some(LiteralMode::NonSync),
                None
            ]
        );
        assert_eq!(fragments(b"a1 NOOP\r\n").unwrap().len(), 1);
        // Not one whole command.
        assert!(fragments(b"a1 APPEND x {5}\r\nab").is_none());
        assert!(fragments(b"a1 NOOP\r\na2 NOOP\r\n").is_none());
    }
    #[test]
    fn tagged_replies_are_read() {
        assert!(ImapSession::completed(b"a1 OK done\r\n").is_ok());
        assert!(matches!(
            ImapSession::completed(b"a1 NO [OVERQUOTA] full\r\n"),
            Err(ImapError::No(t)) if t == "[OVERQUOTA] full"
        ));
        assert!(matches!(
            ImapSession::completed(b"a1 BAD\r\n"),
            Err(ImapError::Bad(t)) if t == "no explanation given"
        ));
    }
}
