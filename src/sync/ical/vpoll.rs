//! Consensus scheduling: VPOLL (draft-ietf-calext-vpoll-07).
//!
//! A poll holds the choices to vote on (events with a POLL-ITEM-ID) and
//! a PARTICIPANT for each voter (PARTICIPANT-TYPE VOTER, RFC 9073), whose
//! VOTE components each give a RESPONSE (0 to 100) to one choice. The
//! owner sends it with METHOD:REQUEST (`request`), voters answer with a
//! REPLY holding their own PARTICIPANT alone (`reply`), the owner may send
//! the standing of the votes (STATUS) and, once a choice wins, a REQUEST
//! with STATUS:CONFIRMED and POLL-WINNER.
//!
//! Earlier drafts put voters in VVOTER components (a VOTER property, then
//! VOTEs); those are read too. Only BASIC mode (one choice wins) is what
//! Picacho reads votes for.
use super::{
    Attendee, Event, escape, fold, param, param_value, parse_duration, parse_lines, parse_time,
    split_line, stamp, unescape,
};

/// The most polls read of one object, choices of one poll, voters of one
/// poll and votes of one voter.
const MAX_POLLS: usize = 4;
pub const MAX_ITEMS: usize = 50;
const MAX_VOTERS: usize = 500;
const MAX_VOTES: usize = MAX_ITEMS;
/// The longest text kept of a summary, description or comment, in
/// characters.
const MAX_TEXT: usize = 4000;

/// How a RESPONSE reads for people (§5.4.7): 0 to 39 no, 40 to 79 maybe,
/// 80 and up yes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Yes,
    Maybe,
    No,
}

impl Choice {
    pub fn of(response: u8) -> Self {
        match response {
            0..=39 => Self::No,
            40..=79 => Self::Maybe,
            _ => Self::Yes,
        }
    }
    /// The RESPONSE written for it: a plain yes, maybe and no.
    pub fn response(self) -> u8 {
        match self {
            Self::Yes => 100,
            Self::Maybe => 50,
            Self::No => 0,
        }
    }
}

/// One voter's vote on one choice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vote {
    /// POLL-ITEM-ID of the choice.
    pub item: u32,
    /// RESPONSE: 0 to 100.
    pub response: u8,
    pub comment: String,
}

/// A voter and their votes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Voter {
    /// CALENDAR-ADDRESS, without `mailto:`.
    pub address: String,
    pub name: String,
    /// PARTICIPANT-TYPE has OWNER too.
    pub owner: bool,
    pub votes: Vec<Vote>,
}

impl Voter {
    pub fn vote_on(&self, item: u32) -> Option<&Vote> {
        self.votes.iter().find(|v| v.item == item)
    }
}

/// One choice: an event (or task) with its POLL-ITEM-ID.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub id: u32,
    pub event: Event,
}

/// A poll as read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Poll {
    pub uid: String,
    pub sequence: u32,
    pub summary: String,
    pub description: String,
    /// Who runs it: ORGANIZER, else the PARTICIPANT of type OWNER.
    pub owner: Option<Attendee>,
    /// STATUS: IN-PROCESS, COMPLETED, CONFIRMED, SUBMITTED or CANCELLED;
    /// empty where not said.
    pub status: String,
    /// POLL-MODE, uppercase; BASIC where not said.
    pub mode: String,
    /// POLL-PROPERTIES: what differs between the choices.
    pub properties: Vec<String>,
    /// ACCEPT-RESPONSE (§5.4.1): what else a voter may answer with
    /// (VFREEBUSY, VAVAILABILITY…), uppercase; empty: only votes.
    pub accepts: Vec<String>,
    /// POLL-WINNER: the choice that won.
    pub winner: Option<u32>,
    /// When voting ends (DTEND, or DTSTART and DURATION).
    pub closes: Option<i64>,
    pub items: Vec<Item>,
    pub voters: Vec<Voter>,
}

impl Poll {
    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }
    /// Whether a voter may answer with their busy times (§4.6).
    pub fn accepts_busy(&self) -> bool {
        self.accepts.iter().any(|a| a == "VFREEBUSY")
    }
    /// The span its choices cover: the first start to the last end.
    pub fn span(&self) -> Option<(i64, i64)> {
        let from = self.items.iter().map(|i| i.event.start).min()?;
        let to = self
            .items
            .iter()
            .map(|i| i.event.end.max(i.event.start))
            .max()?;
        Some((from, to))
    }
    /// Whether voting is over: confirmed, submitted, completed or
    /// cancelled.
    pub fn closed(&self) -> bool {
        matches!(
            self.status.as_str(),
            "COMPLETED" | "CONFIRMED" | "SUBMITTED" | "CANCELLED"
        )
    }
    /// The voter at `address`, its case aside.
    pub fn voter(&self, address: &str) -> Option<&Voter> {
        self.voters
            .iter()
            .find(|v| v.address.eq_ignore_ascii_case(address.trim()))
    }
    /// How many said yes, maybe and no to choice `item`.
    pub fn tally(&self, item: u32) -> (usize, usize, usize) {
        let mut t = (0, 0, 0);
        for v in self.voters.iter().filter_map(|v| v.vote_on(item)) {
            match Choice::of(v.response) {
                Choice::Yes => t.0 += 1,
                Choice::Maybe => t.1 += 1,
                Choice::No => t.2 += 1,
            }
        }
        t
    }
}

fn bounded(text: String) -> String {
    if text.chars().count() > MAX_TEXT {
        text.chars().take(MAX_TEXT).collect()
    } else {
        text
    }
}

fn address(value: &str) -> String {
    let v = value.trim();
    let v = v
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map_or(v, |_| &v[7..]);
    v.chars().filter(|c| !c.is_control()).take(320).collect()
}

/// A voter being read: its address and type, and the VOTE being read.
#[derive(Default)]
struct Reading {
    voter: Voter,
    vote: Option<Vote>,
    has_item: bool,
}

/// The polls in an iCalendar object's unfolded `lines` (time zones
/// already read, as `parse` has them), at most `MAX_POLLS`.
pub(super) fn polls_in(lines: &[String]) -> Vec<Poll> {
    let mut out = Vec::new();
    // Component kinds from the VPOLL down.
    let mut depth: Vec<String> = Vec::new();
    let mut poll: Option<Poll> = None;
    let mut start: Option<i64> = None;
    let mut duration: Option<i64> = None;
    let mut reading: Option<Reading> = None;
    let mut item_lines: Vec<String> = Vec::new();
    let mut item_id: Option<u32> = None;
    for line in lines {
        let Some((name, params, value)) = split_line(line) else {
            continue;
        };
        if name == "BEGIN" {
            let kind = value.trim().to_ascii_uppercase();
            if kind == "VPOLL" && poll.is_none() && depth.is_empty() {
                poll = Some(Poll::default());
                start = None;
                duration = None;
                depth.push(kind);
                continue;
            }
            if poll.is_none() {
                continue;
            }
            match (depth.len(), kind.as_str()) {
                (1, "PARTICIPANT" | "VVOTER") => reading = Some(Reading::default()),
                (2, "VOTE") if reading.is_some() => {
                    if let Some(r) = reading.as_mut() {
                        r.vote = Some(Vote::default());
                        r.has_item = false;
                    }
                }
                (1, "VEVENT" | "VTODO") => {
                    item_lines.clear();
                    item_id = None;
                }
                _ => {}
            }
            depth.push(kind);
            if depth.len() >= 2 && matches!(depth[1].as_str(), "VEVENT" | "VTODO") {
                item_lines.push(line.clone());
            }
            continue;
        }
        if poll.is_none() {
            continue;
        }
        if name == "END" {
            let kind = depth.pop().unwrap_or_default();
            let Some(p) = poll.as_mut() else { continue };
            match (depth.len(), kind.as_str()) {
                (0, _) => {
                    if p.closes.is_none() {
                        p.closes = start.zip(duration).map(|(s, d)| s + d);
                    }
                    if p.mode.is_empty() {
                        p.mode = "BASIC".to_owned();
                    }
                    if let Some(done) = poll.take()
                        && !done.uid.is_empty()
                        && out.len() < MAX_POLLS
                    {
                        out.push(done);
                    }
                }
                (1, "PARTICIPANT" | "VVOTER") => {
                    if let Some(r) = reading.take()
                        && !r.voter.address.is_empty()
                        && p.voters.len() < MAX_VOTERS
                    {
                        if r.voter.owner && p.owner.is_none() {
                            p.owner = Some(Attendee {
                                email: r.voter.address.clone(),
                                name: r.voter.name.clone(),
                                ..Default::default()
                            });
                        }
                        p.voters.push(r.voter);
                    }
                }
                (2, "VOTE") => {
                    if let Some(r) = reading.as_mut()
                        && let Some(v) = r.vote.take()
                        && r.has_item
                        && r.voter.votes.len() < MAX_VOTES
                        && !r.voter.votes.iter().any(|x| x.item == v.item)
                    {
                        r.voter.votes.push(v);
                    }
                }
                (1, "VEVENT" | "VTODO") => {
                    item_lines.push(line.clone());
                    if let Some(id) = item_id
                        && p.items.len() < MAX_ITEMS
                        && !p.items.iter().any(|i| i.id == id)
                    {
                        let mut wrapped = vec!["BEGIN:VCALENDAR".to_owned()];
                        wrapped.append(&mut item_lines);
                        wrapped.push("END:VCALENDAR".to_owned());
                        if let Some(mut event) = parse_lines(wrapped).events.pop() {
                            // Choices are often written without a UID of their own.
                            if event.uid.is_empty() {
                                event.uid = format!("{}-{id}", p.uid);
                            }
                            p.items.push(Item { id, event });
                        }
                    }
                    item_lines.clear();
                }
                _ => {
                    if depth.len() >= 2 && matches!(depth[1].as_str(), "VEVENT" | "VTODO") {
                        item_lines.push(line.clone());
                    }
                }
            }
            continue;
        }
        let Some(p) = poll.as_mut() else { continue };
        match depth.len() {
            // The poll's own properties.
            1 => match name.as_str() {
                "UID" => p.uid = value.trim().chars().take(1024).collect(),
                "SEQUENCE" => p.sequence = value.trim().parse().unwrap_or(0),
                "SUMMARY" => p.summary = bounded(unescape(&value)),
                "DESCRIPTION" => p.description = bounded(unescape(&value)),
                "STATUS" => p.status = value.trim().to_ascii_uppercase(),
                "POLL-MODE" => p.mode = value.trim().to_ascii_uppercase(),
                "POLL-PROPERTIES" => {
                    p.properties = value
                        .split(',')
                        .map(|v| v.trim().to_ascii_uppercase())
                        .filter(|v| !v.is_empty())
                        .take(32)
                        .collect()
                }
                "POLL-WINNER" => p.winner = value.trim().parse().ok(),
                "ACCEPT-RESPONSE" => {
                    p.accepts = value
                        .split(',')
                        .map(|v| v.trim().to_ascii_uppercase())
                        .filter(|v| !v.is_empty())
                        .take(16)
                        .collect()
                }
                "DTSTART" => start = parse_time(&value, &params).map(|(t, _)| t),
                "DTEND" => p.closes = parse_time(&value, &params).map(|(t, _)| t),
                "DURATION" => duration = parse_duration(&value),
                "ORGANIZER" => {
                    p.owner = Some(Attendee {
                        email: address(&value),
                        name: param(&params, "CN").unwrap_or_default().to_owned(),
                        ..Default::default()
                    })
                }
                // Earlier drafts: a voter as a property.
                "VOTER" if p.voters.len() < MAX_VOTERS => {
                    let a = address(&value);
                    if !a.is_empty() && p.voter(&a).is_none() {
                        p.voters.push(Voter {
                            address: a,
                            name: param(&params, "CN").unwrap_or_default().to_owned(),
                            ..Default::default()
                        });
                    }
                }
                _ => {}
            },
            // A participant's own, or a choice's.
            2 => {
                if matches!(depth[1].as_str(), "VEVENT" | "VTODO") {
                    if name == "POLL-ITEM-ID" {
                        item_id = value.trim().parse().ok();
                    } else {
                        item_lines.push(line.clone());
                    }
                    continue;
                }
                let Some(r) = reading.as_mut() else { continue };
                match name.as_str() {
                    "CALENDAR-ADDRESS" | "VOTER" => {
                        r.voter.address = address(&value);
                        if let Some(cn) = param(&params, "CN") {
                            r.voter.name = cn.to_owned();
                        }
                    }
                    "PARTICIPANT-TYPE" => {
                        r.voter.owner = value
                            .split(',')
                            .any(|t| t.trim().eq_ignore_ascii_case("OWNER"));
                    }
                    "NAME" | "SUMMARY" if r.voter.name.is_empty() => {
                        r.voter.name = bounded(unescape(&value));
                    }
                    _ => {}
                }
            }
            // A vote's, or deeper in a choice.
            _ => {
                if matches!(depth[1].as_str(), "VEVENT" | "VTODO") {
                    item_lines.push(line.clone());
                    continue;
                }
                let Some(r) = reading.as_mut() else { continue };
                let Some(vote) = r.vote.as_mut() else {
                    continue;
                };
                match name.as_str() {
                    "POLL-ITEM-ID" => {
                        if let Ok(id) = value.trim().parse() {
                            vote.item = id;
                            r.has_item = true;
                        }
                    }
                    "RESPONSE" => {
                        vote.response = value.trim().parse::<u32>().unwrap_or(0).min(100) as u8
                    }
                    "COMMENT" => vote.comment = bounded(unescape(&value)),
                    _ => {}
                }
            }
        }
    }
    out
}

fn prodid() -> &'static str {
    concat!(
        "PRODID:-//Pinal Technologies//Picacho ",
        env!("CARGO_PKG_VERSION"),
        "//EN"
    )
}

/// A name as a CN parameter.
fn cn(name: &str) -> String {
    if name.trim().is_empty() {
        String::new()
    } else {
        format!(";CN={}", param_value(name.trim()))
    }
}

/// A participant's UID in a poll: the same each time it's written.
fn participant_uid(poll: &str, address: &str) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(format!("{poll}\n{}", address.to_lowercase()).as_bytes());
    hash.iter().take(12).map(|b| format!("{b:02x}")).collect()
}

fn one_line(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// A poll for the owner to send (METHOD:REQUEST, BASIC mode, chosen by
/// the owner: POLL-COMPLETION CLIENT): the choices, which differ in their
/// times, and a PARTICIPANT for each voter, asked to answer. `owner` is
/// one of the voters too where `owner_votes`.
pub fn request(poll: &Poll, owner_votes: bool) -> String {
    let now = chrono::Utc::now().timestamp();
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        prodid().to_owned(),
        "METHOD:REQUEST".to_owned(),
        "BEGIN:VPOLL".to_owned(),
        format!("UID:{}", one_line(&poll.uid)),
        format!("DTSTAMP:{}", stamp(now)),
        format!("SEQUENCE:{}", poll.sequence),
        format!("SUMMARY:{}", escape(&poll.summary)),
        "POLL-MODE:BASIC".to_owned(),
        "POLL-COMPLETION:CLIENT".to_owned(),
        "POLL-PROPERTIES:DTSTART,DTEND".to_owned(),
        format!(
            "STATUS:{}",
            if poll.status.is_empty() {
                "IN-PROCESS"
            } else {
                poll.status.as_str()
            }
        ),
    ];
    if !poll.description.is_empty() {
        lines.push(format!("DESCRIPTION:{}", escape(&poll.description)));
    }
    if let Some(closes) = poll.closes {
        lines.push(format!("DTEND:{}", stamp(closes)));
    }
    if let Some(w) = poll.winner {
        lines.push(format!("POLL-WINNER:{w}"));
    }
    if let Some(o) = poll.owner.as_ref().filter(|o| !o.email.is_empty()) {
        lines.push(format!(
            "ORGANIZER{}:mailto:{}",
            cn(&o.name),
            one_line(&o.email)
        ));
        lines.push("BEGIN:PARTICIPANT".to_owned());
        lines.push(format!("UID:{}", participant_uid(&poll.uid, &o.email)));
        lines.push(
            if owner_votes {
                "PARTICIPANT-TYPE:VOTER,OWNER"
            } else {
                "PARTICIPANT-TYPE:OWNER"
            }
            .to_owned(),
        );
        lines.push(format!(
            "CALENDAR-ADDRESS{}:mailto:{}",
            cn(&o.name),
            one_line(&o.email)
        ));
        lines.push("END:PARTICIPANT".to_owned());
    }
    for v in &poll.voters {
        if poll
            .owner
            .as_ref()
            .is_some_and(|o| o.email.eq_ignore_ascii_case(&v.address))
        {
            continue;
        }
        lines.push("BEGIN:PARTICIPANT".to_owned());
        lines.push(format!("UID:{}", participant_uid(&poll.uid, &v.address)));
        lines.push("PARTICIPANT-TYPE:VOTER".to_owned());
        lines.push(format!(
            "CALENDAR-ADDRESS{}:mailto:{}",
            cn(&v.name),
            one_line(&v.address)
        ));
        lines.push("EXPECT-REPLY:TRUE".to_owned());
        lines.extend(vote_lines(&v.votes));
        lines.push("END:PARTICIPANT".to_owned());
    }
    for item in &poll.items {
        lines.extend(item_lines(item));
    }
    lines.push("END:VPOLL".to_owned());
    lines.push("END:VCALENDAR".to_owned());
    super::with_timezones(&lines.iter().map(|l| fold(l)).collect::<String>())
}

/// A choice's lines: its event as written from its fields, with its
/// POLL-ITEM-ID.
fn item_lines(item: &Item) -> Vec<String> {
    let text = super::write_event(&item.event);
    let mut out: Vec<String> = super::unfold(&text);
    if out.len() >= 2 {
        out.insert(1, format!("POLL-ITEM-ID:{}", item.id));
    }
    out
}

fn vote_lines(votes: &[Vote]) -> Vec<String> {
    let mut out = Vec::new();
    for v in votes {
        out.push("BEGIN:VOTE".to_owned());
        out.push(format!("POLL-ITEM-ID:{}", v.item));
        out.push(format!("RESPONSE:{}", v.response.min(100)));
        if !v.comment.trim().is_empty() {
            out.push(format!("COMMENT:{}", escape(v.comment.trim())));
        }
        out.push("END:VOTE".to_owned());
    }
    out
}

/// A voter's answer to `poll` (METHOD:REPLY, §4.3): the poll's UID,
/// SEQUENCE and summary, and the voter `me` (named `my_name`) alone with a
/// VOTE for each choice in `votes`. In BASIC mode each REPLY replaces the
/// voter's earlier votes whole.
#[cfg(test)]
pub fn reply(poll: &Poll, me: &str, my_name: &str, votes: &[Vote]) -> anyhow::Result<String> {
    reply_with_busy(poll, me, my_name, votes, None)
}

/// The most busy periods sent in a reply.
const MAX_BUSY: usize = 500;

/// `reply`, with the voter's busy times over the poll's span (`busy`) as
/// a VOTE without POLL-ITEM-ID holding a VFREEBUSY (§4.6), where the poll
/// accepts that (ACCEPT-RESPONSE VFREEBUSY).
pub fn reply_with_busy(
    poll: &Poll,
    me: &str,
    my_name: &str,
    votes: &[Vote],
    busy: Option<&[(i64, i64)]>,
) -> anyhow::Result<String> {
    anyhow::ensure!(
        !poll.uid.is_empty(),
        t!("sync-ical-this-invitation-has-no-identifier-to")
    );
    let owner = poll
        .owner
        .as_ref()
        .filter(|o| !o.email.is_empty())
        .ok_or_else(|| anyhow::anyhow!(t!("sync-ical-this-invitation-doesnt-say-who-to")))?;
    let now = chrono::Utc::now().timestamp();
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        prodid().to_owned(),
        "METHOD:REPLY".to_owned(),
        "BEGIN:VPOLL".to_owned(),
        format!("UID:{}", one_line(&poll.uid)),
        format!("DTSTAMP:{}", stamp(now)),
        format!("SEQUENCE:{}", poll.sequence),
        format!("SUMMARY:{}", escape(&poll.summary)),
        format!(
            "ORGANIZER{}:mailto:{}",
            cn(&owner.name),
            one_line(&owner.email)
        ),
        "BEGIN:PARTICIPANT".to_owned(),
        format!("UID:{}", participant_uid(&poll.uid, me)),
        "PARTICIPANT-TYPE:VOTER".to_owned(),
        format!("CALENDAR-ADDRESS{}:mailto:{}", cn(my_name), one_line(me)),
    ];
    let known: Vec<Vote> = votes
        .iter()
        .filter(|v| poll.item(v.item).is_some())
        .cloned()
        .collect();
    lines.extend(vote_lines(&known));
    if let (Some(busy), true, Some((from, to))) = (busy, poll.accepts_busy(), poll.span()) {
        lines.push("BEGIN:VOTE".to_owned());
        lines.push("BEGIN:VFREEBUSY".to_owned());
        lines.push(format!("DTSTAMP:{}", stamp(now)));
        lines.push(format!("DTSTART:{}", stamp(from)));
        lines.push(format!("DTEND:{}", stamp(to)));
        for &(s, e) in busy
            .iter()
            .filter(|(s, e)| e > s && *e > from && *s < to)
            .take(MAX_BUSY)
        {
            lines.push(format!(
                "FREEBUSY;FBTYPE=BUSY:{}/{}",
                stamp(s.max(from)),
                stamp(e.min(to))
            ));
        }
        lines.push("END:VFREEBUSY".to_owned());
        lines.push("END:VOTE".to_owned());
    }
    lines.push("END:PARTICIPANT".to_owned());
    lines.push("END:VPOLL".to_owned());
    lines.push("END:VCALENDAR".to_owned());
    Ok(lines.iter().map(|l| fold(l)).collect())
}

#[cfg(test)]
#[path = "vpoll_tests.rs"]
mod tests;
