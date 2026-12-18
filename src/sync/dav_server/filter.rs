//! The filters of `calendar-query` (RFC 4791 §9.7) and `addressbook-query`
//! (RFC 6352 §10.5), read from a REPORT's body and applied to an item's
//! text: components, properties and parameters defined or not, text
//! matched by collation, and time ranges (§9.9) over each instance of a
//! repeating event, task or note and over alarms' triggers, floating
//! times and dates in the query's or the calendar's zone.
use super::{CALDAV, CARDDAV, NAMESPACES, Response};
use crate::sync::ical::{
    self, Event, parse_duration, parse_time, split_line, unescape, unfold, with_zones, zone_name,
};
use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone};
use roxmltree::Node;

/// The most elements a filter is read with, and how deep its components
/// nest (VCALENDAR, VEVENT, VALARM need three).
pub const MAX_FILTER_NODES: usize = 256;
pub const MAX_FILTER_DEPTH: usize = 8;
/// The longest text a `text-match` looks for, in octets.
pub const MAX_MATCH_TEXT: usize = 1024;
/// How deep an item's components are read; deeper ones are skipped.
pub const MAX_COMPONENT_DEPTH: usize = 8;
/// The most repeats of one alarm looked at (`REPEAT`).
pub const MAX_ALARM_REPEATS: i64 = 1000;

/// Why a query's filter isn't taken (403 with the precondition).
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not a filter this server reads (`valid-filter`, `supported-filter`).
    Filter,
    /// A collation not offered (`supported-collation`).
    Collation,
    /// A `timezone-id` not known, or both it and `timezone` given
    /// (RFC 7809 `valid-timezone`).
    Timezone,
    /// A `timezone` that isn't a VTIMEZONE (`valid-calendar-data`).
    TimezoneData,
}

impl Refusal {
    pub fn response(&self, caldav: bool) -> Response {
        let condition = match (self, caldav) {
            (Refusal::Filter, true) => "c:valid-filter",
            (Refusal::Filter, false) => "card:supported-filter",
            (Refusal::Collation, true) => "c:supported-collation",
            (Refusal::Collation, false) => "card:supported-collation",
            (Refusal::Timezone, _) => "c:valid-timezone",
            (Refusal::TimezoneData, _) => "c:valid-calendar-data",
        };
        Response::xml(
            403,
            format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:error {NAMESPACES}><{condition}/></d:error>"
            ),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Collation {
    Octet,
    AsciiCasemap,
    UnicodeCasemap,
}

impl Collation {
    fn fold(self, text: &str) -> String {
        match self {
            Collation::Octet => text.to_owned(),
            Collation::AsciiCasemap => text.to_ascii_lowercase(),
            Collation::UnicodeCasemap => text.to_lowercase(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MatchType {
    Equals,
    Contains,
    StartsWith,
    EndsWith,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TextMatch {
    /// Folded by `collation` once, when read.
    text: String,
    collation: Collation,
    match_type: MatchType,
    negate: bool,
}

impl TextMatch {
    fn hit(&self, value: &str) -> bool {
        let value = self.collation.fold(value);
        match self.match_type {
            MatchType::Equals => value == self.text,
            MatchType::Contains => value.contains(&self.text),
            MatchType::StartsWith => value.starts_with(&self.text),
            MatchType::EndsWith => value.ends_with(&self.text),
        }
    }
    fn matches(&self, value: &str) -> bool {
        self.hit(value) != self.negate
    }
}

/// A time range, its open ends as far as times go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Range {
    start: i64,
    end: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ParamFilter {
    name: String,
    not_defined: bool,
    text: Option<TextMatch>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PropFilter {
    name: String,
    not_defined: bool,
    /// `test="allof"`: every condition, else any.
    all: bool,
    range: Option<Range>,
    texts: Vec<TextMatch>,
    params: Vec<ParamFilter>,
}

/// A `comp-filter`: the top one names VCALENDAR.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompFilter {
    name: String,
    not_defined: bool,
    all: bool,
    range: Option<Range>,
    props: Vec<PropFilter>,
    comps: Vec<CompFilter>,
}

/// An `addressbook-query`'s filter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardFilter {
    all: bool,
    props: Vec<PropFilter>,
}

/// What's read of a filter so far, against `MAX_FILTER_NODES`.
struct Budget(usize);

impl Budget {
    fn take(&mut self) -> Result<(), Refusal> {
        self.0 += 1;
        if self.0 > MAX_FILTER_NODES {
            return Err(Refusal::Filter);
        }
        Ok(())
    }
}

fn elements<'a, 'i>(node: Node<'a, 'i>, ns: &'a str) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children()
        .filter(move |n| n.is_element() && n.tag_name().namespace() == Some(ns))
}

/// `test`: CardDAV's default is anyof (RFC 6352 §10.5); CalDAV's filters
/// are all of their conditions, with CalendarServer's `test` read too.
fn test_all(node: Node, default_all: bool) -> Result<bool, Refusal> {
    match node.attribute("test") {
        None => Ok(default_all),
        Some(t) if t.eq_ignore_ascii_case("allof") => Ok(true),
        Some(t) if t.eq_ignore_ascii_case("anyof") => Ok(false),
        Some(_) => Err(Refusal::Filter),
    }
}

fn name_of(node: Node) -> Result<String, Refusal> {
    node.attribute("name")
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.len() <= 64)
        .map(str::to_ascii_uppercase)
        .ok_or(Refusal::Filter)
}

/// A `time-range`'s start and end where given, as `time_range` reads
/// them.
pub fn time_range_ends(node: Node) -> Result<(Option<i64>, Option<i64>), Refusal> {
    let r = time_range(node)?;
    let open = |t: i64| (t != i64::MIN && t != i64::MAX).then_some(t);
    Ok((open(r.start), open(r.end)))
}

/// A CalDAV `time-range` (UTC, `20261201T000000Z`): at least one end, the
/// start before the end.
fn time_range(node: Node) -> Result<Range, Refusal> {
    let read = |attr: &str| -> Result<Option<i64>, Refusal> {
        match node.attribute(attr) {
            None => Ok(None),
            Some(t) => super::utc(t).map(Some).ok_or(Refusal::Filter),
        }
    };
    let (start, end) = (read("start")?, read("end")?);
    if start.is_none() && end.is_none() {
        return Err(Refusal::Filter);
    }
    let range = Range {
        start: start.unwrap_or(i64::MIN),
        end: end.unwrap_or(i64::MAX),
    };
    if range.start >= range.end {
        return Err(Refusal::Filter);
    }
    Ok(range)
}

fn text_match(node: Node, caldav: bool) -> Result<TextMatch, Refusal> {
    let collation = match node.attribute("collation") {
        None if caldav => Collation::AsciiCasemap,
        None => Collation::UnicodeCasemap,
        Some(c) => match c.trim() {
            "i;octet" => Collation::Octet,
            "i;ascii-casemap" => Collation::AsciiCasemap,
            "i;unicode-casemap" => Collation::UnicodeCasemap,
            _ => return Err(Refusal::Collation),
        },
    };
    let match_type = match node.attribute("match-type").map(str::trim) {
        None | Some("contains") => MatchType::Contains,
        Some("equals") => MatchType::Equals,
        Some("starts-with") => MatchType::StartsWith,
        Some("ends-with") => MatchType::EndsWith,
        Some(_) => return Err(Refusal::Filter),
    };
    let negate = match node.attribute("negate-condition").map(str::trim) {
        None | Some("no") => false,
        Some("yes") => true,
        Some(_) => return Err(Refusal::Filter),
    };
    let mut text = String::new();
    for t in node.descendants().filter(|n| n.is_text()) {
        text.push_str(t.text().unwrap_or_default());
        if text.len() > MAX_MATCH_TEXT {
            return Err(Refusal::Filter);
        }
    }
    Ok(TextMatch {
        text: collation.fold(&text),
        collation,
        match_type,
        negate,
    })
}

fn param_filter(node: Node, ns: &str, budget: &mut Budget) -> Result<ParamFilter, Refusal> {
    let mut f = ParamFilter {
        name: name_of(node)?,
        not_defined: false,
        text: None,
    };
    for child in elements(node, ns) {
        budget.take()?;
        match child.tag_name().name() {
            "is-not-defined" => f.not_defined = true,
            "text-match" => f.text = Some(text_match(child, ns == CALDAV)?),
            _ => return Err(Refusal::Filter),
        }
    }
    Ok(f)
}

fn prop_filter(node: Node, ns: &str, budget: &mut Budget) -> Result<PropFilter, Refusal> {
    let caldav = ns == CALDAV;
    let mut f = PropFilter {
        name: name_of(node)?,
        not_defined: false,
        all: test_all(node, caldav)?,
        range: None,
        texts: Vec::new(),
        params: Vec::new(),
    };
    for child in elements(node, ns) {
        budget.take()?;
        match child.tag_name().name() {
            "is-not-defined" => f.not_defined = true,
            "time-range" if caldav => f.range = Some(time_range(child)?),
            "text-match" => f.texts.push(text_match(child, caldav)?),
            "param-filter" => f.params.push(param_filter(child, ns, budget)?),
            _ => return Err(Refusal::Filter),
        }
    }
    Ok(f)
}

fn comp_filter(node: Node, depth: usize, budget: &mut Budget) -> Result<CompFilter, Refusal> {
    if depth > MAX_FILTER_DEPTH {
        return Err(Refusal::Filter);
    }
    let mut f = CompFilter {
        name: name_of(node)?,
        not_defined: false,
        all: test_all(node, true)?,
        range: None,
        props: Vec::new(),
        comps: Vec::new(),
    };
    for child in elements(node, CALDAV) {
        budget.take()?;
        match child.tag_name().name() {
            "is-not-defined" => f.not_defined = true,
            "time-range" => f.range = Some(time_range(child)?),
            "prop-filter" => f.props.push(prop_filter(child, CALDAV, budget)?),
            "comp-filter" => f.comps.push(comp_filter(child, depth + 1, budget)?),
            _ => return Err(Refusal::Filter),
        }
    }
    Ok(f)
}

/// A `calendar-query`'s filter: its one `comp-filter`, None where the
/// query has no filter (everything matches).
pub fn calendar(query: Node) -> Result<Option<CompFilter>, Refusal> {
    let Some(filter) = elements(query, CALDAV).find(|n| n.tag_name().name() == "filter") else {
        return Ok(None);
    };
    let mut comps = elements(filter, CALDAV).filter(|n| n.tag_name().name() == "comp-filter");
    let (Some(top), None) = (comps.next(), comps.next()) else {
        return Err(Refusal::Filter);
    };
    let mut budget = Budget(0);
    comp_filter(top, 0, &mut budget).map(Some)
}

/// An `addressbook-query`'s filter, None where it has none.
pub fn card(query: Node) -> Result<Option<CardFilter>, Refusal> {
    let Some(filter) = elements(query, CARDDAV).find(|n| n.tag_name().name() == "filter") else {
        return Ok(None);
    };
    let mut budget = Budget(0);
    let mut out = CardFilter {
        all: test_all(filter, false)?,
        props: Vec::new(),
    };
    for child in elements(filter, CARDDAV) {
        budget.take()?;
        if child.tag_name().name() != "prop-filter" {
            return Err(Refusal::Filter);
        }
        out.props.push(prop_filter(child, CARDDAV, &mut budget)?);
    }
    Ok(Some(out))
}

/// A query's `limit` (`<limit><nresults>`, RFC 5323 §5.17 as CardDAV and
/// RFC 6578 read it) in namespace `ns`: None where none is given. Not a
/// count: 400; nothing at all: 403 `number-of-matches-within-limits`.
pub fn limit(query: Node, ns: &str) -> Result<Option<usize>, Response> {
    let Some(limit) = elements(query, ns).find(|n| n.tag_name().name() == "limit") else {
        return Ok(None);
    };
    let Some(n) = limit
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "nresults")
    else {
        return Err(Response::status(400));
    };
    match n.text().unwrap_or_default().trim().parse::<usize>() {
        Ok(0) => Err(Response::xml(
            403,
            format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:error {NAMESPACES}><d:number-of-matches-within-limits/></d:error>"
            ),
        )),
        Ok(n) => Ok(Some(n)),
        // Past what a usize holds: no limit worth keeping.
        Err(e) if *e.kind() == std::num::IntErrorKind::PosOverflow => Ok(Some(usize::MAX)),
        Err(_) => Err(Response::status(400)),
    }
}

/// The `response` saying a query's answer was cut short by its limit
/// (RFC 6352 §8.6.1, RFC 6578 §3.6), for the collection at `path`.
pub fn cut_short(path: &str) -> String {
    format!(
        "<d:response><d:href>{}</d:href><d:status>HTTP/1.1 507 Insufficient Storage</d:status><d:error><d:number-of-matches-within-limits/></d:error></d:response>",
        super::escape(path)
    )
}

// What a filter is applied to.

type Prop = (String, Vec<(String, String)>, String);

#[derive(Debug, Default)]
struct Component {
    name: String,
    props: Vec<Prop>,
    children: Vec<Component>,
}

impl Component {
    fn prop(&self, name: &str) -> Option<&Prop> {
        self.props.iter().find(|p| p.0 == name)
    }
    fn time(&self, name: &str, k: &Clock) -> Option<(i64, bool)> {
        self.prop(name).and_then(|(_, params, v)| k.time(v, params))
    }
    fn value(&self, name: &str) -> Option<&str> {
        self.prop(name).map(|p| p.2.trim())
    }
}

/// The components of `lines`, each with its properties (names without a
/// vCard group, upper case) and those inside it.
fn components(lines: &[String]) -> Vec<Component> {
    let mut top: Vec<Component> = Vec::new();
    let mut open: Vec<Component> = Vec::new();
    // Components past the depth read: skipped with what's in them.
    let mut skipped = 0usize;
    for line in lines {
        let Some((name, params, value)) = split_line(line) else {
            continue;
        };
        let name = match name.rsplit_once('.') {
            Some((_, n)) => n.to_owned(),
            None => name,
        };
        match name.as_str() {
            "BEGIN" if skipped > 0 || open.len() >= MAX_COMPONENT_DEPTH => skipped += 1,
            "BEGIN" => open.push(Component {
                name: value.trim().to_ascii_uppercase(),
                ..Default::default()
            }),
            "END" if skipped > 0 => skipped -= 1,
            "END" => {
                if let Some(done) = open.pop() {
                    match open.last_mut() {
                        Some(parent) => parent.children.push(done),
                        None => top.push(done),
                    }
                }
            }
            _ if skipped > 0 => {}
            _ => {
                if let Some(c) = open.last_mut() {
                    c.props.push((name, params, value));
                }
            }
        }
    }
    // Ends missing: what was read still counts.
    while let Some(done) = open.pop() {
        match open.last_mut() {
            Some(parent) => parent.children.push(done),
            None => top.push(done),
        }
    }
    top
}

fn combine(all: bool, mut tests: impl Iterator<Item = bool>) -> bool {
    if all {
        tests.all(|t| t)
    } else {
        // No conditions at all: matched by being there.
        let mut any = false;
        for t in tests {
            if t {
                return true;
            }
            any = true;
        }
        !any
    }
}

fn param_matches(f: &ParamFilter, params: &[(String, String)]) -> bool {
    let found: Vec<&str> = params
        .iter()
        .filter(|(k, _)| k.eq_ignore_ascii_case(&f.name))
        .map(|(_, v)| v.as_str())
        .collect();
    if f.not_defined {
        return found.is_empty();
    }
    match &f.text {
        None => !found.is_empty(),
        // A list (`TYPE=work,voice`) matches by any of its values, or whole.
        Some(m) => found
            .iter()
            .any(|v| (m.hit(v) || v.split(',').any(|part| m.hit(part.trim()))) != m.negate),
    }
}

fn prop_matches(f: &PropFilter, props: &[Prop], k: &Clock) -> bool {
    let mut found = props.iter().filter(|p| p.0 == f.name).peekable();
    if f.not_defined {
        return found.peek().is_none();
    }
    found.any(|(_, params, value)| {
        let range = f.range.map(|r| {
            value.split(',').any(|v| {
                let v = v.split('/').next().unwrap_or_default();
                match k.time(v, params) {
                    Some((t, true)) => {
                        r.start < k.day_after(v).unwrap_or(t.saturating_add(86_400)) && r.end > t
                    }
                    Some((t, false)) => r.start <= t && r.end > t,
                    None => false,
                }
            })
        });
        let text = unescape(value);
        combine(
            f.all,
            range
                .into_iter()
                .chain(f.texts.iter().map(|m| m.matches(&text)))
                .chain(f.params.iter().map(|p| param_matches(p, params))),
        )
    })
}

/// An item's text matched against a CardDAV filter: any card in it.
pub fn card_matches(f: &CardFilter, text: &str) -> bool {
    components(&unfold(text))
        .iter()
        .filter(|c| c.name == "VCARD")
        .any(|c| {
            combine(
                f.all,
                f.props
                    .iter()
                    .map(|p| prop_matches(p, &c.props, &Clock::Local)),
            )
        })
}

/// An item's text matched against a CalDAV filter, its floating times and
/// dates read by `k`.
pub fn calendar_matches(f: &CompFilter, text: &str, k: &Clock) -> bool {
    let lines = unfold(text);
    k.scope(&lines, || {
        let top = components(&lines);
        comp_matches(f, &top, None, k)
    })
}

/// The zone floating times and dates are read in (RFC 4791 §9.9, RFC 7809
/// §5.2): the query's `timezone` or `timezone-id`, else the calendar's
/// `calendar-timezone`, else this device's.
#[derive(Clone, Debug)]
pub enum Clock {
    Local,
    Zone(chrono_tz::Tz),
    /// A VTIMEZONE the query sent, its TZID made `QUERY_ZONE`.
    Defined(Vec<String>),
}

/// The TZID a query's own VTIMEZONE is read under, apart from any an item
/// defines.
const QUERY_ZONE: &str = "X-PICACHO-QUERY-ZONE";
/// The longest `timezone` a query may send, in octets.
pub const MAX_QUERY_ZONE: usize = 64 * 1024;

/// The zone of a TZID chrono-tz knows (Windows names too).
fn named(tzid: &str) -> Option<Clock> {
    let tzid = tzid.trim();
    if tzid.is_empty() {
        return None;
    }
    zone_name(&[("TZID".to_owned(), tzid.to_owned())])?
        .parse()
        .ok()
        .map(Clock::Zone)
}

/// `t` in zone `z`; a time a clock change skips is read an hour later.
fn in_zone<Z: TimeZone>(z: &Z, t: NaiveDateTime) -> Option<i64> {
    z.from_local_datetime(&t)
        .earliest()
        .or_else(|| {
            z.from_local_datetime(&(t + chrono::Duration::hours(1)))
                .earliest()
        })
        .map(|d| d.timestamp())
}

/// A DATE or DATE-TIME's wall clock as if UTC, its zone aside.
fn wall_secs(value: &str) -> Option<i64> {
    let v = value.trim().trim_end_matches(['Z', 'z']);
    if v.len() == 8 {
        let d = NaiveDate::parse_from_str(v, "%Y%m%d").ok()?;
        return Some(d.and_hms_opt(0, 0, 0)?.and_utc().timestamp());
    }
    Some(
        NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S")
            .ok()?
            .and_utc()
            .timestamp(),
    )
}

fn stamp(t: NaiveDateTime) -> String {
    t.format("%Y%m%dT%H%M%S").to_string()
}

impl Clock {
    /// A calendar's clock: its zone (an IANA name), else this device's.
    pub fn of_calendar(zone: &str) -> Clock {
        named(zone).unwrap_or(Clock::Local)
    }

    /// The clock a `calendar-query` asks for, else `calendar_zone`'s.
    pub fn of_query(query: Node, calendar_zone: &str) -> Result<Clock, Refusal> {
        let find = |name: &str| elements(query, CALDAV).find(|n| n.tag_name().name() == name);
        let text = |n: Node| -> Result<String, Refusal> {
            let mut out = String::new();
            for t in n.descendants().filter(|d| d.is_text()) {
                out.push_str(t.text().unwrap_or_default());
                if out.len() > MAX_QUERY_ZONE {
                    return Err(Refusal::TimezoneData);
                }
            }
            Ok(out)
        };
        match (find("timezone"), find("timezone-id")) {
            (Some(_), Some(_)) => Err(Refusal::Timezone),
            (Some(n), None) => Self::defined(&text(n)?),
            (None, Some(n)) => {
                named(&text(n).map_err(|_| Refusal::Timezone)?).ok_or(Refusal::Timezone)
            }
            (None, None) => Ok(Self::of_calendar(calendar_zone)),
        }
    }

    /// A query's `timezone`: an iCalendar object with a VTIMEZONE.
    fn defined(text: &str) -> Result<Clock, Refusal> {
        let lines = unfold(text);
        let is = |l: &String, what: &str| l.trim().eq_ignore_ascii_case(what);
        let start = lines
            .iter()
            .position(|l| is(l, "BEGIN:VTIMEZONE"))
            .ok_or(Refusal::TimezoneData)?;
        let end = lines[start..]
            .iter()
            .position(|l| is(l, "END:VTIMEZONE"))
            .ok_or(Refusal::TimezoneData)?
            + start;
        let block = &lines[start..=end];
        let tzid = block
            .iter()
            .filter_map(|l| split_line(l))
            .find(|(n, ..)| n == "TZID")
            .map(|(.., v)| v)
            .ok_or(Refusal::TimezoneData)?;
        if let Some(known) = named(&tzid) {
            return Ok(known);
        }
        let offsets = block
            .iter()
            .any(|l| split_line(l).is_some_and(|(n, ..)| n == "TZOFFSETTO"));
        if !offsets {
            return Err(Refusal::TimezoneData);
        }
        Ok(Clock::Defined(
            block
                .iter()
                .map(|l| match split_line(l) {
                    Some((n, ..)) if n == "TZID" => format!("TZID:{QUERY_ZONE}"),
                    _ => l.clone(),
                })
                .collect(),
        ))
    }

    /// Runs `f` with the zones `lines` define, and the query's own, in
    /// force for reading times.
    fn scope<T>(&self, lines: &[String], f: impl FnOnce() -> T) -> T {
        match self {
            Clock::Defined(zone) => {
                let all: Vec<String> = lines.iter().chain(zone).cloned().collect();
                with_zones(&all, f)
            }
            _ => with_zones(lines, f),
        }
    }

    /// The instant of wall clock `t`.
    fn wall(&self, t: NaiveDateTime) -> Option<i64> {
        match self {
            Clock::Local => in_zone(&chrono::Local, t),
            Clock::Zone(z) => in_zone(z, t),
            Clock::Defined(_) => {
                parse_time(&stamp(t), &[("TZID".to_owned(), QUERY_ZONE.to_owned())]).map(|x| x.0)
            }
        }
    }

    /// A DATE or DATE-TIME value as an instant, and whether it is a date:
    /// UTC and zoned times as they say, dates and floating times by this
    /// clock.
    fn time(&self, value: &str, params: &[(String, String)]) -> Option<(i64, bool)> {
        let v = value.trim();
        let date = params
            .iter()
            .any(|(k, x)| k == "VALUE" && x.eq_ignore_ascii_case("DATE"))
            || v.len() == 8;
        if date {
            let d = NaiveDate::parse_from_str(v, "%Y%m%d").ok()?;
            return Some((self.wall(d.and_hms_opt(0, 0, 0)?)?, true));
        }
        if v.ends_with(['Z', 'z']) || params.iter().any(|(k, _)| k == "TZID") {
            return parse_time(v, params);
        }
        let t = NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S").ok()?;
        Some((self.wall(t)?, false))
    }

    /// When the day after date `value` begins.
    fn day_after(&self, value: &str) -> Option<i64> {
        let d = NaiveDate::parse_from_str(value.trim(), "%Y%m%d").ok()?;
        self.wall(d.succ_opt()?.and_hms_opt(0, 0, 0)?)
    }
}

/// The times of one instance of an event, task or note.
#[derive(Clone, Copy, Debug, Default)]
struct Times {
    start: Option<i64>,
    date: bool,
    /// Where `start` is a date: when the next day begins (23 or 25 hours
    /// on, where clocks change).
    day_end: Option<i64>,
    end: Option<i64>,
    duration: Option<i64>,
    due: Option<i64>,
    completed: Option<i64>,
    created: Option<i64>,
}

impl Times {
    fn of(c: &Component, k: &Clock) -> Self {
        let dtstart = c.prop("DTSTART");
        let start = dtstart.and_then(|(_, p, v)| k.time(v, p));
        let date = start.is_some_and(|s| s.1);
        Times {
            start: start.map(|s| s.0),
            date,
            day_end: dtstart
                .filter(|_| date)
                .and_then(|(_, _, v)| k.day_after(v)),
            end: c.time("DTEND", k).map(|t| t.0),
            duration: c.value("DURATION").and_then(parse_duration),
            due: c.time("DUE", k).map(|t| t.0),
            completed: c.time("COMPLETED", k).map(|t| t.0),
            created: c.time("CREATED", k).map(|t| t.0),
        }
    }
    fn shifted(self, by: i64) -> Self {
        let shift = |t: Option<i64>| t.map(|t| t.saturating_add(by));
        Times {
            start: shift(self.start),
            day_end: shift(self.day_end),
            end: shift(self.end),
            due: shift(self.due),
            ..self
        }
    }
    /// What a repeat's time is counted from: DTSTART (a task without one,
    /// its DUE).
    fn anchor(&self) -> Option<i64> {
        self.start.or(self.due)
    }
    /// Where a date's day ends.
    fn day_end_of(&self, start: i64) -> i64 {
        self.day_end.unwrap_or(start.saturating_add(86_400))
    }
    /// How far past its anchor an instance's times reach.
    fn reach(&self) -> i64 {
        let Some(a) = self.anchor() else { return 0 };
        [
            self.end,
            self.due,
            self.start,
            self.date.then(|| self.day_end_of(a)),
        ]
        .into_iter()
        .flatten()
        .map(|t| t.saturating_sub(a).saturating_abs())
        .chain(self.duration.map(i64::saturating_abs))
        .max()
        .unwrap_or(0)
    }
    /// RFC 4791 §9.9's table for a VEVENT.
    fn event_in(&self, r: Range) -> bool {
        // No start (an iTIP object's): not left out.
        let Some(start) = self.start else { return true };
        match (self.end, self.duration) {
            (Some(end), _) if end > start => r.start < end && r.end > start,
            (None, Some(d)) if d > 0 => r.start < start.saturating_add(d) && r.end > start,
            (None, None) if self.date => r.start < self.day_end_of(start) && r.end > start,
            _ => r.start <= start && r.end > start,
        }
    }
    /// RFC 4791 §9.9's table for a VTODO.
    fn task_in(&self, r: Range) -> bool {
        let (s, e) = (r.start, r.end);
        match (self.start, self.duration, self.due) {
            (Some(start), Some(d), _) => {
                let end = start.saturating_add(d);
                (s <= start || s < end) && (e > start || e >= end)
            }
            (Some(start), None, Some(due)) => (s < due || s <= start) && (e > start || e >= due),
            (Some(start), None, None) => s <= start && e > start,
            (None, _, Some(due)) => s < due && e >= due,
            (None, _, None) => match (self.completed, self.created) {
                (Some(done), Some(made)) => (s <= made || s <= done) && (e >= made || e >= done),
                (Some(done), None) => s <= done && e >= done,
                (None, Some(made)) => e > made,
                (None, None) => true,
            },
        }
    }
    /// RFC 4791 §9.9's table for a VJOURNAL.
    fn journal_in(&self, r: Range) -> bool {
        match self.start {
            Some(start) if self.date => r.start < self.day_end_of(start) && r.end > start,
            Some(start) => r.start <= start && r.end > start,
            None => false,
        }
    }
    fn within(&self, kind: &str, r: Range) -> bool {
        match kind {
            "VEVENT" => self.event_in(r),
            "VTODO" => self.task_in(r),
            _ => self.journal_in(r),
        }
    }
}

fn uid(c: &Component) -> &str {
    c.value("UID").unwrap_or_default()
}

/// The furthest a wall clock is from UTC (RFC 5545 allows ±23:59:59).
const MAX_OFFSET: i64 = 86_400;

/// The instances of `c` whose times may fall in `[from, to)`: itself where
/// it doesn't repeat (or is one repeat changed); its repeats otherwise,
/// but those `siblings` (of its UID) change, which are instances of their
/// own, and those after a THISANDFUTURE change, which take its times. None
/// where its repeats can't be told.
fn instances(
    c: &Component,
    siblings: &[Component],
    from: i64,
    to: i64,
    k: &Clock,
) -> Option<Vec<Times>> {
    let times = Times::of(c, k);
    let rule = c.value("RRULE").unwrap_or_default();
    let repeats = !rule.is_empty() || c.prop("RDATE").is_some();
    if !repeats || c.prop("RECURRENCE-ID").is_some() {
        return Some(vec![times]);
    }
    let anchor_prop = if times.start.is_some() {
        "DTSTART"
    } else {
        "DUE"
    };
    let (_, params, value) = c.prop(anchor_prop)?;
    let tzid = params
        .iter()
        .find(|(k, _)| k == "TZID")
        .map(|(_, v)| v.as_str());
    let utc = value.trim().ends_with(['Z', 'z']);
    let known = zone_name(params);
    // Dates, floating times and zones the calendar defines itself repeat
    // by the wall clock, which the expanders count in as if UTC; each
    // repeat is then placed by the query's clock, or that zone.
    let on_wall = !utc && known.is_none();
    let place = |frame: i64| -> Option<i64> {
        if !on_wall {
            return Some(frame);
        }
        let t = DateTime::from_timestamp(frame, 0)?.naive_utc();
        match tzid {
            Some(z) => parse_time(&stamp(t), &[("TZID".to_owned(), z.to_owned())]).map(|x| x.0),
            None => k.wall(t),
        }
    };
    let read = |v: &str, p: &[(String, String)]| -> Option<i64> {
        if on_wall {
            wall_secs(v)
        } else {
            k.time(v, p).map(|t| t.0)
        }
    };
    let anchor = read(value, params)?;
    let mut probe = Event {
        start: anchor,
        end: anchor,
        all_day: times.date,
        tzid: known.unwrap_or_default(),
        utc: utc || on_wall,
        recurrence: rule.to_owned(),
        ..Default::default()
    };
    for (name, params, value) in &c.props {
        match name.as_str() {
            "EXDATE" => probe
                .exdates
                .extend(value.split(',').filter_map(|v| read(v, params))),
            "RDATE" => {
                for v in value.split(',').take(10_000) {
                    let (begin, period_end) = match v.split_once('/') {
                        Some((b, e)) => (b, Some(e.trim())),
                        None => (v, None),
                    };
                    let Some(t) = read(begin, params) else {
                        continue;
                    };
                    probe.rdates.push(t);
                    let end = period_end.and_then(|e| {
                        if e.trim_start_matches(['+', '-']).starts_with('P') {
                            parse_duration(e).and_then(|d| t.checked_add(d))
                        } else {
                            read(e, params)
                        }
                    });
                    if let Some(end) = end.filter(|end| *end >= t) {
                        probe.rdate_periods.push((t, end));
                    }
                }
            }
            "EXRULE" if probe.exrules.len() < 8 && value.len() <= 1024 => {
                probe.exrules.push(value.trim().to_owned())
            }
            _ => {}
        }
    }
    if !ical::expands_here(&probe) {
        return None;
    }
    // Repeats changed on their own are matched as themselves; one changing
    // this and the future gives its times to the repeats after it.
    let mut changed = std::collections::HashSet::new();
    let mut futures: Vec<(i64, Times)> = Vec::new();
    for s in siblings
        .iter()
        .filter(|s| s.name == c.name && uid(s) == uid(c))
    {
        let Some((_, params, value)) = s.prop("RECURRENCE-ID") else {
            continue;
        };
        let Some((at, _)) = k.time(value, params) else {
            continue;
        };
        changed.insert(at);
        if params
            .iter()
            .any(|(k, v)| k == "RANGE" && v.eq_ignore_ascii_case("THISANDFUTURE"))
        {
            futures.push((at, Times::of(s, k)));
        }
    }
    futures.sort_by_key(|f| f.0);
    let moved = futures
        .iter()
        .filter_map(|(at, t)| Some(t.anchor()?.saturating_sub(*at).saturating_abs()))
        .max()
        .unwrap_or(0);
    let reach = futures
        .iter()
        .map(|f| f.1.reach())
        .fold(times.reach(), i64::max)
        .saturating_add(moved)
        .saturating_add(if on_wall { MAX_OFFSET } else { 0 })
        .saturating_add(1);
    let frame_of = |name: &str| -> Option<i64> {
        let (_, p, v) = c.prop(name)?;
        read(v, p)
    };
    let (start_f, end_f, due_f) = (frame_of("DTSTART"), frame_of("DTEND"), frame_of("DUE"));
    let mut out = Vec::new();
    for o in ical::occurrences(
        &probe,
        &[],
        from.saturating_sub(reach),
        to.saturating_add(reach),
    ) {
        let Some(at) = place(o.start) else { continue };
        if changed.contains(&at) {
            continue;
        }
        if let Some((since, t)) = futures.iter().rev().find(|(since, _)| *since <= at) {
            out.push(t.shifted(at - since));
            continue;
        }
        // Each time the series has, as far from the repeat as from its
        // first, on the same clock.
        let delta = o.start - anchor;
        let shift = |t: Option<i64>| t.and_then(|f| place(f.saturating_add(delta)));
        let mut t = Times {
            start: shift(start_f),
            end: shift(end_f),
            due: shift(due_f),
            day_end: if times.date {
                shift(start_f.map(|s| s.saturating_add(86_400)))
            } else {
                None
            },
            ..times
        };
        if o.end > o.start {
            t.end = place(o.end);
            t.duration = None;
        }
        out.push(t);
    }
    Some(out)
}

/// A busy time: start, end, and its FBTYPE (RFC 5545 §3.2.9).
pub type BusyTime = (i64, i64, &'static str);

/// What an item makes busy from `from` to `to` (RFC 4791 §7.10): each
/// time of its events but transparent or cancelled ones (BUSY-TENTATIVE
/// where tentative), and its VFREEBUSY periods but FREE ones; at most
/// `max`. A rule no expander here reads gives its first time alone.
/// Floating times and dates are read by `k`.
pub fn busy(text: &str, from: i64, to: i64, max: usize, k: &Clock) -> Vec<BusyTime> {
    let lines = unfold(text);
    k.scope(&lines, || {
        let mut out = Vec::new();
        for cal in components(&lines).iter().filter(|c| c.name == "VCALENDAR") {
            for c in &cal.children {
                if out.len() >= max {
                    return out;
                }
                match c.name.as_str() {
                    "VEVENT" => event_busy(c, &cal.children, (from, to), max, &mut out, k),
                    "VFREEBUSY" => periods_busy(c, from, to, max, &mut out, k),
                    _ => {}
                }
            }
        }
        out
    })
}

fn event_busy(
    c: &Component,
    siblings: &[Component],
    (from, to): (i64, i64),
    max: usize,
    out: &mut Vec<BusyTime>,
    k: &Clock,
) {
    let said = |name: &str, what: &str| c.value(name).is_some_and(|v| v.eq_ignore_ascii_case(what));
    if said("TRANSP", "TRANSPARENT") || said("STATUS", "CANCELLED") {
        return;
    }
    let kind = if said("STATUS", "TENTATIVE") {
        "BUSY-TENTATIVE"
    } else {
        "BUSY"
    };
    let times = instances(c, siblings, from, to, k).unwrap_or_else(|| vec![Times::of(c, k)]);
    for t in times {
        if out.len() >= max {
            return;
        }
        let Some(start) = t.start else { continue };
        let end = match (t.end, t.duration) {
            (Some(end), _) if end > start => end,
            (None, Some(d)) if d > 0 => start.saturating_add(d),
            (None, None) if t.date => t.day_end_of(start),
            _ => continue,
        };
        let (a, b) = (start.max(from), end.min(to));
        if a < b {
            out.push((a, b, kind));
        }
    }
}

/// A FREEBUSY property's periods (start/end or start/duration).
fn periods<'a>(
    value: &'a str,
    params: &'a [(String, String)],
    k: &'a Clock,
) -> impl Iterator<Item = (i64, i64)> + 'a {
    value.split(',').filter_map(move |period| {
        let (a, b) = period.split_once('/')?;
        let (start, _) = k.time(a, params)?;
        let end = if b.trim_start_matches(['+', '-']).starts_with('P') {
            parse_duration(b).and_then(|d| start.checked_add(d))
        } else {
            k.time(b, params).map(|t| t.0)
        }?;
        Some((start, end))
    })
}

fn periods_busy(c: &Component, from: i64, to: i64, max: usize, out: &mut Vec<BusyTime>, k: &Clock) {
    for (_, params, value) in c.props.iter().filter(|p| p.0 == "FREEBUSY") {
        let kind = match params
            .iter()
            .find(|(k, _)| k == "FBTYPE")
            .map(|(_, v)| v.to_ascii_uppercase())
            .as_deref()
        {
            None | Some("BUSY") => "BUSY",
            Some("BUSY-TENTATIVE") => "BUSY-TENTATIVE",
            Some("BUSY-UNAVAILABLE") => "BUSY-UNAVAILABLE",
            // FREE, and types not known (RFC 5545: taken as BUSY).
            Some("FREE") => continue,
            Some(_) => "BUSY",
        };
        for (start, end) in periods(value, params, k) {
            if out.len() >= max {
                return;
            }
            let (a, b) = (start.max(from), end.min(to));
            if a < b {
                out.push((a, b, kind));
            }
        }
    }
}

/// Whether an alarm goes off at a set time rather than relative to its
/// component's.
fn absolute(alarm: &Component) -> bool {
    alarm.prop("TRIGGER").is_some_and(|(_, params, value)| {
        params
            .iter()
            .any(|(k, v)| k == "VALUE" && v.eq_ignore_ascii_case("DATE-TIME"))
            || !value.trim().trim_start_matches(['+', '-']).starts_with('P')
    })
}

/// When an alarm goes off for an instance whose times are `parent`.
fn triggers(alarm: &Component, kind: &str, parent: &Times, k: &Clock) -> Vec<i64> {
    let Some((_, params, value)) = alarm.prop("TRIGGER") else {
        return Vec::new();
    };
    let first = if absolute(alarm) {
        k.time(value, params).map(|t| t.0)
    } else {
        let to_end = params
            .iter()
            .any(|(k, v)| k == "RELATED" && v.eq_ignore_ascii_case("END"));
        let base = if to_end {
            match kind {
                "VTODO" => parent
                    .due
                    .or_else(|| Some(parent.start?.saturating_add(parent.duration?))),
                _ => parent.end.or_else(|| {
                    let start = parent.start?;
                    Some(match parent.duration {
                        Some(d) => start.saturating_add(d),
                        None if parent.date => parent.day_end_of(start),
                        None => start,
                    })
                }),
            }
        } else {
            parent.anchor()
        };
        parse_duration(value).and_then(|d| base?.checked_add(d))
    };
    let Some(first) = first else {
        return Vec::new();
    };
    let repeats = alarm
        .value("REPEAT")
        .and_then(|r| r.parse::<i64>().ok())
        .unwrap_or(0)
        .clamp(0, MAX_ALARM_REPEATS);
    let every = alarm
        .value("DURATION")
        .and_then(parse_duration)
        .unwrap_or(0);
    let mut out = vec![first];
    if every > 0 {
        out.extend((1..=repeats).filter_map(|k| first.checked_add(every.checked_mul(k)?)));
    }
    out
}

/// How far from its instance's times an alarm may go off.
fn alarm_reach(alarm: &Component) -> i64 {
    let offset = alarm
        .value("TRIGGER")
        .and_then(parse_duration)
        .unwrap_or(0)
        .saturating_abs();
    let repeats = alarm
        .value("REPEAT")
        .and_then(|r| r.parse::<i64>().ok())
        .unwrap_or(0)
        .clamp(0, MAX_ALARM_REPEATS);
    let every = alarm
        .value("DURATION")
        .and_then(parse_duration)
        .unwrap_or(0)
        .saturating_abs();
    offset.saturating_add(every.saturating_mul(repeats))
}

/// The component an alarm's in, with its siblings: its instances say
/// when the alarm goes off.
#[derive(Clone, Copy)]
struct Parent<'a> {
    comp: &'a Component,
    siblings: &'a [Component],
}

fn in_range(
    c: &Component,
    siblings: &[Component],
    parent: Option<Parent>,
    r: Range,
    k: &Clock,
) -> bool {
    match c.name.as_str() {
        "VEVENT" | "VTODO" | "VJOURNAL" => match instances(c, siblings, r.start, r.end, k) {
            Some(list) => list.iter().any(|t| t.within(&c.name, r)),
            None => true,
        },
        "VFREEBUSY" => {
            let t = Times::of(c, k);
            if let (Some(start), Some(end)) = (t.start, t.end) {
                return r.start <= end && r.end > start;
            }
            c.props
                .iter()
                .filter(|p| p.0 == "FREEBUSY")
                .any(|(_, params, value)| {
                    periods(value, params, k).any(|(start, end)| r.start < end && r.end > start)
                })
        }
        "VALARM" => {
            let Some(p) = parent else { return true };
            let hit = |t: &Times| {
                triggers(c, &p.comp.name, t, k)
                    .into_iter()
                    .any(|at| r.start <= at && r.end > at)
            };
            // A trigger at a set time goes off once, whatever repeats.
            if absolute(c) {
                return hit(&Times::of(p.comp, k));
            }
            let reach = alarm_reach(c);
            match instances(
                p.comp,
                p.siblings,
                r.start.saturating_sub(reach),
                r.end.saturating_add(reach),
                k,
            ) {
                Some(list) => list.iter().any(hit),
                None => true,
            }
        }
        // Time ranges aren't defined for others: not left out.
        _ => true,
    }
}

/// Whether `f` holds for `candidates` (the components at one level).
fn comp_matches(
    f: &CompFilter,
    candidates: &[Component],
    parent: Option<Parent>,
    k: &Clock,
) -> bool {
    let mut named = candidates.iter().filter(|c| c.name == f.name).peekable();
    if f.not_defined {
        return named.peek().is_none();
    }
    named.any(|c| {
        let inner = Some(Parent {
            comp: c,
            siblings: candidates,
        });
        combine(
            f.all,
            f.range
                .map(|r| in_range(c, candidates, parent, r, k))
                .into_iter()
                .chain(f.props.iter().map(|p| prop_matches(p, &c.props, k)))
                .chain(
                    f.comps
                        .iter()
                        .map(|sub| comp_matches(sub, &c.children, inner, k)),
                ),
        )
    })
}

#[cfg(test)]
#[path = "filter_tests.rs"]
mod tests;
