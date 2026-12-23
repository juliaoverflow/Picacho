//! Listening to a directory (RFC 4533 `refreshAndPersist`, §3.4): the
//! people kept are brought up to date as `sync` does, by the same rules,
//! and the search then stays open, the server sending each change as it's
//! made.
//!
//! A connection nobody speaks on looks the same alive or dead. After a
//! quiet while the server is asked something small on it (its root DSE,
//! nothing of it), beside the open search, and must answer. That also
//! crosses proxies, which a TCP keepalive ends at, and keeps routers from
//! forgetting the connection.
use super::sync::{
    Content, Mode, Polled, Reader, Reading, SYNC_REFRESH_REQUIRED, State, named_cookie, said_of,
    session_of,
};
use super::*;
use std::io::ErrorKind;
use std::time::Duration;
use web_time::Instant;

/// How long the server may say nothing before it's asked whether it's
/// there, and how long it may take to answer.
#[cfg(not(test))]
const QUIET: Duration = Duration::from_secs(4 * 60);
#[cfg(not(test))]
const ANSWER: Duration = Duration::from_secs(60);
#[cfg(test)]
const QUIET: Duration = Duration::from_millis(400);
#[cfg(test)]
const ANSWER: Duration = Duration::from_secs(2);

/// Changes that come together are taken together: until none has come for
/// `SETTLE`, or for `MOST_WAIT` in all, or as many as a page, or this much.
const SETTLE: Duration = Duration::from_millis(300);
const MOST_WAIT: Duration = Duration::from_secs(2);
const MOST_BYTES: usize = 4 * 1024 * 1024;

/// What asking to listen came to.
pub enum Listened {
    /// Listening, and what's to be kept as of now.
    Listening(Box<Listening>, Reading),
    /// Not with this server, or not with this many people: they're read
    /// with `refresh`.
    Unsuited,
    /// The connection broke once the server was asked to: that can be the
    /// network, or its way to refuse.
    BrokenOff,
}

/// A directory listened to.
pub struct Listening {
    session: Session,
    /// The search that stays open.
    search: i64,
    /// The most people kept.
    limit: usize,
    /// How the search ended, once it has.
    ended: Option<anyhow::Error>,
}

/// Changes to a directory, in the order they were made.
pub struct Changes(Vec<Message>);

/// Signs in to `dir` and synchronizes as `refresh` does, then goes on
/// listening. `hold` is given what ends the connection from another thread;
/// it returns false to go no further. Fails where the server can't be
/// reached or signed in to.
pub fn listen(
    url: &str,
    dir: &Directory,
    login: &Login<'_>,
    tls: &crate::sync::trust::Tls,
    known: &[Card],
    state: &State,
    hold: &dyn Fn(crate::sync::wire::Interrupter) -> bool,
) -> Result<Listened> {
    let limit = dir.offline.min(MAX_OFFLINE) as usize;
    if limit == 0 {
        return Ok(Listened::Unsuited);
    }
    let filter = filter::encode(&people_filter(dir, ""))?;
    let mut door = Door::new(url, login, tls)?;
    door.hold = Some(hold);
    let mut session = door.open()?;
    let features = match session.features() {
        Err(e) if broke(&e) => return Err(e),
        features => features.unwrap_or_default(),
    };
    let same = session_of(&session.address, url, dir, login, &filter);
    if !features.sync || !state.may_synchronize(&same, limit) {
        session.close();
        return Ok(Listened::Unsuited);
    }
    // Before the search: from then on only its changes are read.
    let (identity, changes_passwords) = said_of(&mut session, Some(features), dir, login);
    let fresh = State::default();
    let state = if state.session == same { state } else { &fresh };
    let mut reader = Reader {
        door: &door,
        session,
        dir,
        filter: &filter,
        limit,
        search: 0,
    };
    let (content, continued) = match reader.synchronize(known, state, Mode::RefreshAndPersist) {
        Ok((Polled::Content(content), continued)) => (content, continued),
        Ok(_) => {
            reader.session.close();
            return Ok(Listened::Unsuited);
        }
        Err(e) if broke(&e) => return Ok(Listened::BrokenOff),
        // An answer that can't be read won't get better.
        Err(_) => return Ok(Listened::Unsuited),
    };
    let (cards, mut state) = content.settled(known);
    // Without a cookie nothing says what the changes to come are to.
    if !state.continues() {
        reader.session.close();
        return Ok(Listened::Unsuited);
    }
    state.session = same;
    let listening = Listening {
        session: reader.session,
        search: reader.search,
        limit,
        ended: None,
    };
    let reading = Reading {
        cards,
        state,
        continued,
        identity,
        changes_passwords,
    };
    Ok(Listened::Listening(Box::new(listening), reading))
}

/// Whether `error` is the connection's, rather than what came over it.
fn broke(error: &anyhow::Error) -> bool {
    error.downcast_ref::<std::io::Error>().is_some()
}

impl Session {
    /// The next message, whatever it answers; `None` where none begins
    /// within `wait`. One that has begun has as long as any answer.
    fn receive_within(&mut self, wait: Duration) -> Result<Option<Message>> {
        self.conn.wire().wait_for(Some(wait));
        let mut first = [0u8];
        match self.conn.read(&mut first) {
            Ok(0) => return Err(std::io::Error::from(ErrorKind::UnexpectedEof).into()),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Ok(None);
            }
            Err(e) => return Err(e.into()),
        }
        self.conn.wire().wait_for(None);
        self.conn.wire().replenish();
        let message = Message::read(&mut first.as_slice().chain(&mut self.conn))?;
        match message.disconnection() {
            Some(e) => Err(e),
            None => Ok(Some(message)),
        }
    }

    /// Asks something any server answers, if only with a refusal.
    fn ask_if_there(&mut self) -> Result<()> {
        let filter = filter::encode("(objectClass=*)")?;
        let request = Query {
            base: "",
            scope: Scope::Base,
            filter: &filter,
            attributes: &["1.1"],
            limit: 1,
            page: 0,
            seconds: TIME_LIMIT,
            values: 1,
        }
        .request();
        self.send(&request, &[])?;
        Ok(())
    }
}

impl Listening {
    /// Waits for changes: those that come together. Fails once the server
    /// has ended the search or the connection, or doesn't answer; and once
    /// `Interrupter::stop` was called, which `stopped` says.
    pub fn next(&mut self, stopped: impl Fn() -> bool) -> Result<Changes> {
        if let Some(e) = self.ended.take() {
            return Err(e);
        }
        let mut changes = Vec::new();
        let mut bytes = 0;
        let mut since = Instant::now();
        let mut asked = false;
        loop {
            let wait = match (changes.is_empty(), asked) {
                (false, _) => SETTLE,
                (true, false) => QUIET,
                (true, true) => ANSWER,
            };
            let message = self.session.receive_within(wait);
            if stopped() {
                return Err(std::io::Error::from(ErrorKind::Interrupted).into());
            }
            let Some(message) = message? else {
                if !changes.is_empty() {
                    break;
                }
                ensure!(!asked, std::io::Error::from(ErrorKind::TimedOut));
                self.session.ask_if_there()?;
                asked = true;
                continue;
            };
            // Whatever it says, someone is there.
            asked = false;
            if message.id != self.search {
                continue;
            }
            if message.op == SEARCH_DONE {
                let ended = self.end(&message);
                if changes.is_empty() {
                    return Err(ended);
                }
                // After what came before it.
                self.ended = Some(ended);
                break;
            }
            if changes.is_empty() {
                since = Instant::now();
            }
            bytes += message.body.len();
            changes.push(message);
            if changes.len() >= PAGE || bytes >= MOST_BYTES || since.elapsed() >= MOST_WAIT {
                break;
            }
        }
        Ok(Changes(changes))
    }

    /// Why the server ended the search.
    fn end(&self, done: &Message) -> anyhow::Error {
        match Outcome::read(&mut ber::Reader::new(&done.body)) {
            Ok(outcome) if outcome.code == SYNC_REFRESH_REQUIRED => RefreshRequired {
                cookie: named_cookie(&done.controls),
            }
            .into(),
            Ok(outcome) => outcome.error(""),
            Err(e) => e,
        }
    }

    /// `changes` made to `known`, the directory's cards kept now, which
    /// `state` describes. `None` where they can't be: someone kept has gone
    /// since, or there are more people now than are kept.
    pub fn apply(
        &self,
        changes: &Changes,
        known: &[Card],
        state: &State,
    ) -> Result<Option<Reading>> {
        let Some(mut content) = Content::kept(known, state) else {
            return Ok(None);
        };
        content.most = 2 * self.limit;
        content.persisting = true;
        for message in &changes.0 {
            content.apply(message)?;
        }
        if content.entries.len() > self.limit {
            return Ok(None);
        }
        let (cards, mut next) = content.settled(known);
        next.session.clone_from(&state.session);
        Ok(Some(Reading {
            cards,
            state: next,
            continued: true,
            identity: None,
            changes_passwords: None,
        }))
    }

    /// Ends the search and says goodbye.
    pub fn close(mut self) {
        let _ = self.session.abandon(self.search);
        self.session.close();
    }
}

impl Changes {
    /// Whether they are only news of how far the server has come: changes
    /// to entries that aren't among the people looked for.
    pub fn only_progress(&self) -> bool {
        self.0.iter().all(|message| {
            message.op == INTERMEDIATE_RESPONSE && {
                let mut r = ber::Reader::new(&message.body);
                let _name = r.optional(REQUEST_NAME);
                r.optional(REQUEST_VALUE)
                    .ok()
                    .flatten()
                    .is_some_and(|value| value.body.first() == Some(&sync::NEW_COOKIE))
            }
        })
    }
}

/// The server asks for a refresh while listened to (e-syncRefreshRequired,
/// §3.8).
#[derive(Debug)]
pub struct RefreshRequired {
    cookie: Option<Vec<u8>>,
}

impl RefreshRequired {
    /// Where `state` is to go on from: the cookie the server named, or
    /// nothing.
    pub fn state(&self, mut state: State) -> State {
        use base64::Engine as _;
        let cookie = self.cookie.as_deref().unwrap_or_default();
        state.cookie = base64::engine::general_purpose::STANDARD.encode(cookie);
        state
    }
}

impl std::fmt::Display for RefreshRequired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the directory asks to be read again")
    }
}

impl std::error::Error for RefreshRequired {}
