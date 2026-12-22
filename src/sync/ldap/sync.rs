//! Keeping a directory's people up to date: by content synchronization
//! (RFC 4533), which sends only what changed since a cookie the server
//! gave, where the server offers it and holds no more people than are
//! kept; else read whole, a page at a time.
//!
//! Here the server is polled (`refreshOnly`), as contacts are read now and
//! then; `persist` listens for changes (`refreshAndPersist`), by the same
//! rules.
//!
//! What's kept is only ever replaced by a content set the server said is
//! complete. Anything else (a refusal, an answer that can't be read, more
//! people than are kept, a broken connection) ends in the paged read,
//! which works with any server.
use super::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub(super) const REQUEST: &str = "1.3.6.1.4.1.4203.1.9.1.1";
pub(super) const SYNC_STATE: &str = "1.3.6.1.4.1.4203.1.9.1.2";
pub(super) const SYNC_DONE: &str = "1.3.6.1.4.1.4203.1.9.1.3";
pub(super) const SYNC_INFO: &str = "1.3.6.1.4.1.4203.1.9.1.4";
/// The server can't go on from the cookie: everything is read again, or
/// what changed since the cookie it names instead (RFC 4533 §3.8).
pub(super) const SYNC_REFRESH_REQUIRED: i64 = 4096;

/// syncRequestValue's mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    RefreshOnly = 1,
    RefreshAndPersist = 3,
}

// syncStateValue's states (RFC 4533 §2.3).
const PRESENT: i64 = 0;
const ADD: i64 = 1;
const MODIFY: i64 = 2;
const DELETE: i64 = 3;

// syncInfoValue's choices (§2.5).
pub(super) const NEW_COOKIE: u8 = 0x80;
pub(super) const REFRESH_DELETE: u8 = 0xa1;
pub(super) const REFRESH_PRESENT: u8 = 0xa2;
pub(super) const SYNC_ID_SET: u8 = 0xa3;

/// The longest cookie kept, in octets. OpenLDAP's are some 100, more with
/// several servers writing. A longer one is dropped: the next read is whole.
pub(super) const MAX_COOKIE: usize = 16 * 1024;
/// The most entries one poll may name, by message or in sets of UUIDs. A
/// server's deletions can include entries never sent, so more than are kept.
pub(super) const MAX_NAMED: usize = 100_000;
/// After a server that offers synchronization refuses it from the start,
/// how many reads go by before it's asked again.
pub(super) const READS_BEFORE_ASKING_AGAIN: u32 = 24;

/// The operational attribute with an entry's UUID (RFC 4530).
const ENTRY_UUID: &str = "entryUUID";
/// Where a card's entry UUID is kept: as its `etag`, which a directory's
/// cards have no other use for, so a card and its identity are saved as one.
const UUID_TAG: &str = "entryUUID:";

/// Where the last read left off, kept with the contacts source.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct State {
    /// What was asked, of whom and as whom (`session_of`): a cookie is only
    /// good for the same again (RFC 4533 §3.1).
    pub(super) session: String,
    /// The server's cookie (base64); empty to read everything.
    pub(super) cookie: String,
    /// How many people that left here. Fewer now (one was deleted here)
    /// means the cookie no longer describes what's kept.
    people: usize,
    /// The UUIDs of entries in the content that aren't people to keep:
    /// without a usable address, or references to other servers.
    others: Vec<String>,
    /// The directory had more people than this many, the most then kept.
    cut_at: u32,
    /// Reads left before synchronization is asked for again.
    paged_reads: u32,
}

impl State {
    /// Whether synchronizing `session`, keeping up to `limit` people, is
    /// worth asking for: not where there were too many people, or the
    /// server refused lately.
    pub(super) fn may_synchronize(&self, session: &str, limit: usize) -> bool {
        self.session != session || limit > self.cut_at as usize && self.paged_reads == 0
    }

    /// Whether the next read can go on from here.
    pub fn continues(&self) -> bool {
        !self.cookie.is_empty()
    }
}

/// What a read of the directory came to.
#[derive(Default)]
pub struct Reading {
    /// The people to keep, instead of those kept before.
    pub cards: Vec<Card>,
    pub state: State,
    /// Changes were added to what was kept, so the state before is good
    /// until the new one is saved.
    pub continued: bool,
    /// Who the server takes the sign-in for (`Directory::identity`), where
    /// it was asked and said.
    pub identity: Option<String>,
    /// `Directory::changes_passwords`, where the server was asked.
    pub changes_passwords: Option<bool>,
}

/// Reads the people of `dir` to keep for offline use, up to `dir.offline`
/// of them, without photos: what changed since `state`, where the server
/// can say, applied to `known` (the directory's cards kept now).
///
/// Where none are kept, only what the server says of the sign-in is asked,
/// if there's something to learn. That's no reason to fail: a server that
/// can't be reached is told of by whatever is asked of it next.
pub fn refresh(
    url: &str,
    dir: &Directory,
    login: &Login<'_>,
    tls: &crate::sync::trust::Tls,
    known: &[Card],
    state: &State,
) -> Result<Reading> {
    let limit = dir.offline.min(MAX_OFFLINE);
    if limit == 0 {
        let unknown = dir.identity.is_none() || !dir.changes_passwords || login.user.is_empty();
        let learned = unknown
            .then(|| learn(&Door::new(url, login, tls).ok()?, dir).ok())
            .flatten();
        let (identity, changes_passwords) = learned.unwrap_or_default();
        return Ok(Reading {
            cards: Vec::new(),
            state: State::default(),
            continued: false,
            identity,
            changes_passwords,
        });
    }
    let filter = filter::encode(&people_filter(dir, ""))?;
    let door = Door::new(url, login, tls)?;
    let mut session = door.open()?;
    // A server that won't say what it can do is read as one that can't.
    let features = session.features();
    let offers = features.as_ref().is_ok_and(|f| f.sync);
    let same = session_of(&session.address, url, dir, login, &filter);
    let fresh = State::default();
    let state = if state.session == same { state } else { &fresh };
    let mut reader = Reader {
        door: &door,
        session,
        dir,
        filter: &filter,
        limit: limit as usize,
        search: 0,
    };

    let mut refused = false;
    let mut synced = None;
    if offers && state.may_synchronize(&same, reader.limit) {
        match reader.synchronize(known, state, Mode::RefreshOnly)? {
            (Polled::Content(content), continued) => synced = Some((content, continued)),
            (_, continued) => refused = !continued,
        }
    }
    let (cards, mut next, continued) = match synced {
        Some((content, continued)) => {
            let (cards, next) = content.settled(known);
            (cards, next, continued)
        }
        None => {
            let (cards, more) = reader.pages(offers)?;
            let next = State {
                cut_at: if more { limit } else { 0 },
                paged_reads: if more {
                    0
                } else if refused {
                    READS_BEFORE_ASKING_AGAIN
                } else {
                    state.paged_reads.saturating_sub(1)
                },
                ..State::default()
            };
            (settle(cards, known), next, false)
        }
    };
    next.session = same;
    next.people = tracked(&cards);

    let (identity, changes_passwords) = said_of(&mut reader.session, features.ok(), dir, login);
    reader.session.close();
    Ok(Reading {
        cards,
        state: next,
        continued,
        identity,
        changes_passwords,
    })
}

/// `Reading::identity` and `Reading::changes_passwords`.
type Learned = (Option<String>, Option<bool>);

/// Signs in only to learn what the server says of it.
fn learn(door: &Door<'_>, dir: &Directory) -> Result<Learned> {
    let mut session = door.open()?;
    let features = session.features()?;
    let learned = said_of(&mut session, Some(features), dir, door.login);
    session.close();
    Ok(learned)
}

/// What a server with `features` (where it said) says of the sign-in.
pub(super) fn said_of(
    session: &mut Session,
    features: Option<features::Features>,
    dir: &Directory,
    login: &Login<'_>,
) -> Learned {
    let Some(features) = features else {
        return (None, None);
    };
    // Where the sign-in's name isn't what decides it, it can change.
    let ask = dir.identity.is_none() || login.user.is_empty();
    let identity = (features.who_am_i && ask)
        .then(|| session.who_am_i().ok())
        .flatten();
    (identity, Some(features.changes_passwords))
}

/// How many of `cards` are told apart by entry UUID.
pub(super) fn tracked(cards: &[Card]) -> usize {
    cards.iter().filter(|c| uuid_of(c).is_some()).count()
}

/// A digest of everything a synchronization session depends on: the server
/// and address, how it's signed in to, and what the search asks for.
pub(super) fn session_of(
    address: &str,
    url: &str,
    dir: &Directory,
    login: &Login<'_>,
    filter: &[u8],
) -> String {
    use sha2::Digest as _;
    let mut hash = sha2::Sha256::new();
    for part in [
        address.as_bytes(),
        url.as_bytes(),
        login.user.as_bytes(),
        &[u8::from(login.kerberos), u8::from(login.external)],
        dir.base.as_bytes(),
        &dir.scope.code().to_be_bytes(),
        filter,
        ATTRIBUTES.join(",").as_bytes(),
    ] {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part);
    }
    BASE64.encode(hash.finalize())
}

/// The entry UUID kept with `card`, if it has one.
fn uuid_of(card: &Card) -> Option<Uuid> {
    Uuid::parse_str(card.etag.strip_prefix(UUID_TAG)?).ok()
}

/// The entry as a card, marked with its UUID.
fn tagged(entry: &Entry, uuid: Uuid) -> Option<Card> {
    card(entry, false).map(|c| Card {
        etag: format!("{UUID_TAG}{uuid}"),
        ..c
    })
}

/// Gives each of `cards` its UID and puts them in order. A person known
/// already (by entry UUID, in `known`) keeps the UID they have, whatever
/// became of their DN. A new one's comes from their DN, as ever, unless
/// someone who has moved on still has it: then from their UUID.
fn settle(mut cards: Vec<Card>, known: &[Card]) -> Vec<Card> {
    let uids: HashMap<Uuid, &str> = known
        .iter()
        .filter_map(|c| Some((uuid_of(c)?, c.uid.as_str())))
        .collect();
    let mut entries = HashSet::new();
    cards.retain(|c| uuid_of(c).is_none_or(|uuid| entries.insert(uuid)));
    let mut taken: HashSet<String> = HashSet::new();
    let (mut settled, new): (Vec<Card>, Vec<Card>) = cards
        .into_iter()
        .partition(|c| uuid_of(c).is_some_and(|uuid| uids.contains_key(&uuid)));
    for card in &mut settled {
        if let Some(uid) = uuid_of(card).and_then(|uuid| uids.get(&uuid)) {
            card.uid = (*uid).to_owned();
            taken.insert(card.uid.clone());
        }
    }
    for mut card in new {
        if !taken.insert(card.uid.clone()) {
            // The same DN twice and nothing to tell them apart: once.
            let Some(uuid) = uuid_of(&card) else { continue };
            card.uid = format!("ldap-{}", uuid.simple());
            taken.insert(card.uid.clone());
        }
        settled.push(card);
    }
    by_name(&mut settled);
    settled
}

/// The directory's content as it's put together: every entry in it, with
/// its card where it's a person to keep.
#[derive(Default)]
pub(super) struct Content {
    pub(super) entries: HashMap<Uuid, Option<Card>>,
    /// Those this poll said are there, changed or not.
    mentioned: HashSet<Uuid>,
    /// The newest cookie: the one sent, until the server gives another.
    cookie: Option<Vec<u8>>,
    /// Entries said to be there that aren't here, or not yet: OpenLDAP
    /// names everyone there is first, and then sends those that are new.
    absent: HashSet<Uuid>,
    /// Entries named so far, and the most there may be at once.
    named: usize,
    pub(super) most: usize,
    /// The server gave a cookie in this poll.
    given: bool,
    /// It sent entries in this poll, and ended it with a delete phase.
    changed: bool,
    deletes: bool,
    /// The refresh stage is over (`Mode::RefreshAndPersist`).
    pub(super) refreshed: bool,
    /// Listening: each message is a change by itself, and there are no
    /// phases to end.
    pub(super) persisting: bool,
}

impl Content {
    /// What was kept as `state` describes it; `None` where there's no
    /// cookie, or something kept has gone since.
    pub(super) fn kept(known: &[Card], state: &State) -> Option<Self> {
        let cookie = BASE64
            .decode(&state.cookie)
            .ok()
            .filter(|c| !c.is_empty())?;
        let mut entries: HashMap<Uuid, Option<Card>> = known
            .iter()
            .filter_map(|c| Some((uuid_of(c)?, Some(c.clone()))))
            .collect();
        if entries.len() != state.people {
            return None;
        }
        for other in &state.others {
            entries.entry(Uuid::parse_str(other).ok()?).or_insert(None);
        }
        Some(Self {
            entries,
            cookie: Some(cookie),
            ..Self::default()
        })
    }

    /// The people to keep, those in `known` still the same contacts, and
    /// the state that describes them (its session left to fill in).
    pub(super) fn settled(self, known: &[Card]) -> (Vec<Card>, State) {
        let cookie = BASE64.encode(self.cookie.as_deref().unwrap_or_default());
        let (cards, others) = self.into_parts();
        let cards = settle(cards, known);
        let state = State {
            cookie,
            others,
            people: tracked(&cards),
            ..State::default()
        };
        (cards, state)
    }

    /// The people, and the UUIDs of the rest.
    fn into_parts(self) -> (Vec<Card>, Vec<String>) {
        let mut cards = Vec::new();
        let mut others = Vec::new();
        for (uuid, card) in self.entries {
            match card {
                Some(card) => cards.push(card),
                None => others.push(uuid.to_string()),
            }
        }
        others.sort_unstable();
        (cards, others)
    }

    fn name(&mut self, uuid: &ber::Element<'_>) -> Result<Uuid> {
        self.named += 1;
        ensure!(
            uuid.tag == ber::OCTET_STRING && self.named <= MAX_NAMED,
            malformed()
        );
        Uuid::from_slice(uuid.body).map_err(|_| malformed())
    }

    fn put(&mut self, uuid: Uuid, card: Option<Card>) -> Result<()> {
        self.changed = true;
        self.entries.insert(uuid, card);
        self.mentioned.insert(uuid);
        self.absent.remove(&uuid);
        ensure!(self.entries.len() <= self.most, "more than are kept");
        Ok(())
    }

    fn present(&mut self, uuid: Uuid) {
        if self.entries.contains_key(&uuid) {
            self.mentioned.insert(uuid);
        } else {
            self.absent.insert(uuid);
        }
    }

    fn delete(&mut self, uuid: Uuid) {
        self.entries.remove(&uuid);
        self.mentioned.remove(&uuid);
        self.absent.remove(&uuid);
    }

    /// The end of a present phase: whatever wasn't mentioned is gone.
    fn keep_mentioned(&mut self) {
        let mentioned = &self.mentioned;
        self.entries.retain(|uuid, _| mentioned.contains(uuid));
    }

    fn take_cookie(&mut self, cookie: Option<ber::Element<'_>>) {
        // OpenLDAP writes an empty one where it has none to give.
        if let Some(cookie) = cookie.filter(|c| !c.body.is_empty()) {
            self.given = true;
            self.cookie = (cookie.body.len() <= MAX_COOKIE).then(|| cookie.body.to_vec());
        }
    }

    /// What the server's `controls` leave to go on from, where it ended a
    /// poll asking for a refresh: what came of it until then, with the
    /// cookie it names (§3.8). `None` where it names none.
    fn resumed(mut self, controls: &[(String, Vec<u8>)]) -> Option<Self> {
        self.cookie = named_cookie(controls);
        self.cookie.as_ref()?;
        // Phases and what they mentioned start again.
        self.mentioned.clear();
        self.given = false;
        self.changed = false;
        self.deletes = false;
        self.refreshed = false;
        Some(self)
    }

    /// Whether this answer to a cookie looks like one to none. OpenLDAP
    /// sends everyone in answer to a cookie it can't read, but says that
    /// only deletions were left out (§3.3.1 has it say otherwise): someone
    /// who has gone would stay. It then gives no cookie of its own, which
    /// it otherwise does with every change.
    fn ignored_the_cookie(&self) -> bool {
        self.changed && self.deletes && !self.given
    }

    /// Applies one message of a poll, other than its last.
    pub(super) fn apply(&mut self, message: &Message) -> Result<()> {
        match message.op {
            SEARCH_ENTRY => {
                let (state, uuid) = self.entry_state(message)?.ok_or_else(malformed)?;
                match state {
                    ADD | MODIFY => {
                        let entry = Entry::read(&message.body)?;
                        self.put(uuid, tagged(&entry, uuid))?;
                    }
                    PRESENT if !self.persisting => {
                        self.present(uuid);
                        // Its DN now, which a renaming alone may not make
                        // a change of (§4.1).
                        let dn = Entry::read(&message.body)?.dn;
                        if !dn.is_empty()
                            && let Some(Some(card)) = self.entries.get_mut(&uuid)
                        {
                            card.href = format!("ldap:{dn}");
                        }
                    }
                    DELETE => self.delete(uuid),
                    _ => bail!(malformed()),
                }
            }
            // Not followed, but the server counts them with the entries.
            SEARCH_REFERENCE => match self.entry_state(message)? {
                Some((ADD | MODIFY, uuid)) => self.put(uuid, None)?,
                Some((PRESENT, uuid)) if !self.persisting => self.present(uuid),
                Some((DELETE, uuid)) => self.delete(uuid),
                Some(_) => bail!(malformed()),
                None => {}
            },
            INTERMEDIATE_RESPONSE => {
                let mut r = ber::Reader::new(&message.body);
                let name = r.optional(REQUEST_NAME)?.map(|n| n.text());
                let value = r.optional(REQUEST_VALUE)?;
                if name.as_deref() == Some(SYNC_INFO) {
                    self.info(value.ok_or_else(malformed)?.body)?;
                }
            }
            _ => bail!(malformed()),
        }
        Ok(())
    }

    /// The Sync State control of an entry or reference: its state and UUID.
    fn entry_state(&mut self, message: &Message) -> Result<Option<(i64, Uuid)>> {
        let Some((_, value)) = message.controls.iter().find(|(k, _)| k == SYNC_STATE) else {
            return Ok(None);
        };
        let mut r = ber::Reader::new(value).expect(ber::SEQUENCE)?.children();
        let state = r.expect(ber::ENUMERATED)?.integer()?;
        let uuid = self.name(&r.expect(ber::OCTET_STRING)?)?;
        self.take_cookie(r.optional(ber::OCTET_STRING)?);
        Ok(Some((state, uuid)))
    }

    /// A Sync Info message (§2.5).
    pub(super) fn info(&mut self, value: &[u8]) -> Result<()> {
        let info = ber::Reader::new(value).next()?.ok_or_else(malformed)?;
        let mut r = info.children();
        match info.tag {
            NEW_COOKIE => self.take_cookie(Some(info)),
            REFRESH_DELETE | REFRESH_PRESENT if !self.persisting => {
                self.take_cookie(r.optional(ber::OCTET_STRING)?);
                self.deletes = info.tag == REFRESH_DELETE;
                if !self.deletes {
                    self.keep_mentioned();
                }
                // BOOLEAN DEFAULT TRUE.
                self.refreshed = match r.optional(ber::BOOLEAN)? {
                    Some(done) => done.integer()? != 0,
                    None => true,
                };
            }
            SYNC_ID_SET => {
                self.take_cookie(r.optional(ber::OCTET_STRING)?);
                let deleted = flag(&mut r)?;
                ensure!(deleted || !self.persisting, malformed());
                let mut uuids = r.expect(ber::SET)?.children();
                while let Some(uuid) = uuids.next()? {
                    let uuid = self.name(&uuid)?;
                    if deleted {
                        self.delete(uuid);
                    } else {
                        self.present(uuid);
                    }
                }
            }
            _ => bail!(malformed()),
        }
        Ok(())
    }

    /// The Sync Done control of a poll that succeeded (§2.4): it, and only
    /// it, says the content is complete.
    fn finish(&mut self, controls: &[(String, Vec<u8>)]) -> Result<()> {
        let (_, value) = controls
            .iter()
            .find(|(kind, _)| kind == SYNC_DONE)
            .ok_or_else(malformed)?;
        let mut r = ber::Reader::new(value).expect(ber::SEQUENCE)?.children();
        self.take_cookie(r.optional(ber::OCTET_STRING)?);
        self.deletes = flag(&mut r)?;
        if !self.deletes {
            self.keep_mentioned();
        }
        Ok(())
    }
}

/// The cookie a Sync Done control among `controls` holds, where it's one
/// to send.
pub(super) fn named_cookie(controls: &[(String, Vec<u8>)]) -> Option<Vec<u8>> {
    let (_, value) = controls.iter().find(|(kind, _)| kind == SYNC_DONE)?;
    let mut done = ber::Reader::new(value)
        .expect(ber::SEQUENCE)
        .ok()?
        .children();
    let cookie = done.optional(ber::OCTET_STRING).ok()??.body;
    (1..=MAX_COOKIE)
        .contains(&cookie.len())
        .then(|| cookie.to_vec())
}

/// A BOOLEAN DEFAULT FALSE.
fn flag(r: &mut ber::Reader<'_>) -> Result<bool> {
    match r.optional(ber::BOOLEAN)? {
        Some(b) => Ok(b.integer()? != 0),
        None => Ok(false),
    }
}

/// What a poll came to.
pub(super) enum Polled {
    /// The whole content, as it is now.
    Content(Content),
    /// It must be read again: from nothing, or from here.
    Reload(Option<Content>),
    /// Nothing to go by: the server refused, answered nonsense or sent
    /// more than is kept.
    Refused,
}

/// Reads a directory's people over a connection, opened again where it's
/// left unusable.
pub(super) struct Reader<'a> {
    pub(super) door: &'a Door<'a>,
    pub(super) session: Session,
    pub(super) dir: &'a Directory,
    pub(super) filter: &'a [u8],
    /// The most people kept.
    pub(super) limit: usize,
    /// The latest synchronization asked for.
    pub(super) search: i64,
}

impl Reader<'_> {
    /// Synchronizes from `state`, which describes `known`, and from nothing
    /// where the server can't go on from there. Whether it went on, too.
    pub(super) fn synchronize(
        &mut self,
        known: &[Card],
        state: &State,
        mode: Mode,
    ) -> Result<(Polled, bool)> {
        let from = Content::kept(known, state);
        let continued = from.is_some();
        let mut polled = self.poll(from, mode)?;
        // Once: a server naming cookie after cookie gets nowhere.
        if let Polled::Reload(Some(content)) = polled {
            polled = self.poll(Some(content), mode)?;
        }
        if continued && matches!(polled, Polled::Reload(_)) {
            return Ok((self.poll(None, mode)?, false));
        }
        Ok((polled, continued))
    }

    /// Synchronizes from `from`, or from nothing. Polling fails only where
    /// the server can't be reached again after a poll that broke off.
    fn poll(&mut self, from: Option<Content>, mode: Mode) -> Result<Polled> {
        match self.try_poll(from, mode) {
            // The rest of its answer may still be on its way.
            Err(_) if mode == Mode::RefreshOnly => {
                self.session = self.door.open()?;
                Ok(Polled::Refused)
            }
            polled => polled,
        }
    }

    fn try_poll(&mut self, from: Option<Content>, mode: Mode) -> Result<Polled> {
        let updating = from.is_some();
        let mut content = from.unwrap_or_default();
        // Changes can come before the deletions that make room for them.
        content.most = if updating { 2 * self.limit } else { self.limit };
        let request = Query {
            base: &self.dir.base,
            scope: self.dir.scope,
            filter: self.filter,
            attributes: ATTRIBUTES,
            limit: content.most,
            page: 0,
            seconds: TIME_LIMIT,
            values: MAX_VALUES,
        }
        .request();
        let mut value = Vec::new();
        ber::constructed(&mut value, ber::SEQUENCE, |v| {
            ber::integer(v, ber::ENUMERATED, mode as i64);
            if let Some(cookie) = &content.cookie {
                ber::tlv(v, ber::OCTET_STRING, cookie);
            }
            // No reloadHint: with it a server sends everyone again rather
            // than name a cookie to go on from.
        });
        let mut controls = Vec::new();
        // Critical: a server that can't would send everyone for nothing.
        control(&mut controls, REQUEST, true, &value);
        let id = self.session.send(&request, &controls)?;
        self.search = id;
        let mut messages = 0;
        let done = loop {
            if mode == Mode::RefreshAndPersist && content.refreshed {
                break None;
            }
            let message = self.session.receive(id)?;
            if message.op == SEARCH_DONE {
                break Some(message);
            }
            messages += 1;
            ensure!(messages <= MAX_NAMED, malformed());
            content.apply(&message)?;
            // As much and as long again as a page read gets.
            if messages % PAGE == 0 {
                self.session.replenish();
            }
        };
        if let Some(done) = &done {
            let outcome = Outcome::read(&mut ber::Reader::new(&done.body))?;
            match outcome.code {
                // A server that was to go on listening and stopped.
                SUCCESS if mode == Mode::RefreshAndPersist => return Ok(Polled::Refused),
                SUCCESS => {}
                SYNC_REFRESH_REQUIRED => {
                    return Ok(Polled::Reload(content.resumed(&done.controls)));
                }
                _ => return Ok(Polled::Refused),
            }
            if content.finish(&done.controls).is_err() {
                return Ok(Polled::Refused);
            }
        }
        let polled = if content.entries.len() > self.limit {
            Polled::Refused
        } else if !content.absent.is_empty() || updating && content.ignored_the_cookie() {
            Polled::Reload(None)
        } else {
            return Ok(Polled::Content(content));
        };
        if done.is_none() {
            self.session.abandon(id)?;
        }
        Ok(polled)
    }

    /// Reads up to `limit` people a page at a time, with their entries'
    /// UUIDs where the server has them (`uuids`), and whether there were
    /// more.
    fn pages(&mut self, uuids: bool) -> Result<(Vec<Card>, bool)> {
        let mut attributes = ATTRIBUTES.to_vec();
        if uuids {
            attributes.push(ENTRY_UUID);
        }
        let (entries, more) = sort::search(
            self.door,
            &mut self.session,
            &Query {
                base: &self.dir.base,
                scope: self.dir.scope,
                filter: self.filter,
                attributes: &attributes,
                limit: self.limit,
                page: PAGE.min(self.limit),
                seconds: TIME_LIMIT,
                values: MAX_VALUES,
            },
        )?;
        let cards = entries
            .iter()
            .filter_map(
                |e| match e.text(ENTRY_UUID).and_then(|u| Uuid::parse_str(&u).ok()) {
                    Some(uuid) => tagged(e, uuid),
                    None => card(e, false),
                },
            )
            .collect();
        Ok((cards, more))
    }
}
