//! Outlook's calendars, tasks and contacts in PST files, as iCalendar and
//! vCard text Picacho reads as it reads any other (`ical_text`).
//!
//! Most of what Outlook keeps of an appointment, a task or a contact is in
//! named properties ([MS-OXPROPS]): numbered within a property set (a
//! GUID), each mapped to a property id of the PST file's own by its
//! name-to-id map (`Named`). Appointments ([MS-OXOCAL]) become VEVENTs:
//! their times in their time zone (by the zone definition's Windows name,
//! else the zone whose offsets match its rule), their recurrence
//! (`PidLidAppointmentRecur`'s pattern) an RRULE with EXDATEs, and the
//! occurrences changed in it VEVENTs of their own (RECURRENCE-ID); their
//! attendees, reminders, categories, privacy and free/busy as Outlook had
//! them. Tasks ([MS-OXOTASK]) become VTODOs, with their recurrence;
//! contacts ([MS-OXOCNTC]) vCards with their names, addresses, phones,
//! birthdays, web pages and pictures; distribution lists groups of their
//! members' addresses.
//!
//! Everything read comes from a file of anywhere: lengths and counts are
//! checked before they're followed, and what's past its bounds is left out.
use super::super::ical_text::{self, Lines};
use super::*;
use chrono::{Datelike, NaiveDate, NaiveDateTime, TimeZone};
use outlook_pst::messaging::named_prop::{NamedPropertyGuid, NamedPropertyId};
use std::collections::HashMap;

#[path = "outlook_mailed.rs"]
pub(crate) mod mailed;

/// The most items read from one folder.
const MAX_ITEMS: usize = 100_000;
/// The most changed or deleted occurrences of one repeating appointment.
const MAX_INSTANCES: usize = 5_000;
/// The most changed occurrences' own items read for an appointment.
pub(super) const MAX_EXCEPTIONS: usize = 2_048;
/// The largest contact picture kept, in bytes.
pub(super) const MAX_PHOTO: usize = 1024 * 1024;

/// A property set: a GUID as its four fields.
type Guid = (u32, u16, u16, [u8; 8]);

const fn outlook_set(data1: u32) -> Guid {
    (data1, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46])
}
const PSETID_APPOINTMENT: Guid = outlook_set(0x0006_2002);
const PSETID_TASK: Guid = outlook_set(0x0006_2003);
const PSETID_ADDRESS: Guid = outlook_set(0x0006_2004);
const PSETID_COMMON: Guid = outlook_set(0x0006_2008);
const PS_MAPI: Guid = outlook_set(0x0002_0328);
const PS_PUBLIC_STRINGS: Guid = outlook_set(0x0002_0329);
const PSETID_MEETING: Guid = (
    0x6ED8_DA90,
    0x450B,
    0x101B,
    [0x98, 0xDA, 0x00, 0xAA, 0x00, 0x3F, 0x13, 0x05],
);

fn guid_of(g: &outlook_pst::ltp::prop_context::GuidValue) -> Guid {
    (g.data1(), g.data2(), g.data3(), *g.data4())
}

/// A PST file's named properties: which property id each (set, number)
/// and (set, name) has in it.
#[derive(Debug, Default)]
pub(super) struct Named {
    numbers: HashMap<(Guid, u32), u16>,
    names: HashMap<(Guid, String), u16>,
}

impl Named {
    /// The file's map, as its name-to-id map node has it (none: an empty
    /// map, and items read with their standard properties alone).
    pub(super) fn read(store: &Rc<dyn PstStore>) -> Self {
        let mut named = Self::default();
        let Ok(map) = store.named_property_map() else {
            return named;
        };
        let props = map.properties();
        let guids: Vec<Guid> = props
            .stream_guid()
            .map(|g| g.iter().map(guid_of).collect())
            .unwrap_or_default();
        let strings = match props.get(0x0004) {
            Some(PropertyValue::Binary(b)) => b.buffer().to_vec(),
            _ => Vec::new(),
        };
        let Ok(entries) = props.stream_entry() else {
            return named;
        };
        for entry in entries.into_iter().take(0x8000) {
            let set = match entry.guid() {
                NamedPropertyGuid::None => continue,
                NamedPropertyGuid::Mapi => PS_MAPI,
                NamedPropertyGuid::PublicStrings => PS_PUBLIC_STRINGS,
                NamedPropertyGuid::GuidIndex(i) => match guids.get(usize::from(i)) {
                    Some(g) => *g,
                    None => continue,
                },
            };
            match entry.id() {
                NamedPropertyId::Number(n) => {
                    named.numbers.insert((set, n), entry.prop_id());
                }
                NamedPropertyId::StringOffset(at) => {
                    if let Some(name) = string_at(&strings, at as usize) {
                        named.names.insert((set, name), entry.prop_id());
                    }
                }
            }
        }
        named
    }
    fn id(&self, set: Guid, number: u32) -> Option<u16> {
        self.numbers.get(&(set, number)).copied()
    }
    /// The properties read of each item, sorted: the standard ones items
    /// are made of, and the named ones of the sets they use. An item's
    /// others (some large: its attachments' previews, its search keys,
    /// conflict data) aren't read at all.
    pub(super) fn wanted(&self) -> Vec<u16> {
        let sets = [
            PSETID_APPOINTMENT,
            PSETID_TASK,
            PSETID_ADDRESS,
            PSETID_COMMON,
            PSETID_MEETING,
        ];
        let mut ids: Vec<u16> = STANDARD.to_vec();
        ids.extend(
            self.numbers
                .iter()
                .filter(|((set, _), _)| sets.contains(set))
                .map(|(_, id)| *id),
        );
        ids.extend(self.name(PS_PUBLIC_STRINGS, "Keywords"));
        ids.sort_unstable();
        ids.dedup();
        ids
    }
    fn name(&self, set: Guid, name: &str) -> Option<u16> {
        self.names.get(&(set, name.to_owned())).copied()
    }
}

/// The standard properties appointments, tasks and contacts are read
/// from: the message's class, importance, sensitivity, subject, sender,
/// times and bodies, and a contact's names, numbers, addresses, dates
/// and web pages.
const STANDARD: &[u16] = &[
    0x001A, 0x0017, 0x0036, 0x0037, 0x0042, 0x0060, 0x0061, 0x0065, 0x0C1F, 0x1000, 0x1009, 0x1013,
    0x3001, 0x3007, 0x3008, 0x3A05, 0x3A06, 0x3A08, 0x3A09, 0x3A11, 0x3A16, 0x3A17, 0x3A18, 0x3A1A,
    0x3A1B, 0x3A1C, 0x3A1E, 0x3A1F, 0x3A21, 0x3A24, 0x3A25, 0x3A26, 0x3A27, 0x3A28, 0x3A29, 0x3A2A,
    0x3A2E, 0x3A2F, 0x3A41, 0x3A42, 0x3A44, 0x3A45, 0x3A4F, 0x3A50, 0x3A51, 0x3A57, 0x3A59, 0x3A5A,
    0x3A5B, 0x3A5C, 0x3A5D, 0x3A5F, 0x3A60, 0x3A61, 0x3A62, 0x3A63, 0x5D01, 0x5D02,
];

/// The name at `at` in the map's string stream: a length, then that many
/// bytes of UTF-16.
fn string_at(stream: &[u8], at: usize) -> Option<String> {
    let len = u32::from_le_bytes(stream.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize;
    if len > 1024 || !len.is_multiple_of(2) {
        return None;
    }
    let start = at + 4;
    let bytes = stream.get(start..start.checked_add(len)?)?;
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    Some(String::from_utf16_lossy(&units))
}

/// A property's value, as an item's are kept for reading.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Text(String),
    Texts(Vec<String>),
    Int(i64),
    Float(f64),
    /// A FILETIME.
    Time(i64),
    Binary(Vec<u8>),
    Binaries(Vec<Vec<u8>>),
}

impl Value {
    /// A PST property's value, where it's of a kind items are read for.
    pub(super) fn of(value: &PropertyValue) -> Option<Self> {
        Some(match value {
            PropertyValue::Unicode(v) => {
                Self::Text(v.to_string().trim_end_matches('\0').to_owned())
            }
            PropertyValue::String8(v) => Self::Text(ansi(v.buffer())),
            PropertyValue::MultipleUnicode(v) => Self::Texts(
                v.iter()
                    .map(|s| s.to_string().trim_end_matches('\0').to_owned())
                    .collect(),
            ),
            PropertyValue::MultipleString8(v) => {
                Self::Texts(v.iter().map(|s| ansi(s.buffer())).collect())
            }
            PropertyValue::Integer16(v) => Self::Int(i64::from(*v)),
            PropertyValue::Integer32(v) => Self::Int(i64::from(*v)),
            PropertyValue::Integer64(v) => Self::Int(*v),
            PropertyValue::Boolean(v) => Self::Int(i64::from(*v)),
            PropertyValue::Floating32(v) => Self::Float(f64::from(*v)),
            PropertyValue::Floating64(v) => Self::Float(*v),
            PropertyValue::Time(v) => Self::Time(*v),
            PropertyValue::Binary(v) => Self::Binary(v.buffer().to_vec()),
            PropertyValue::MultipleBinary(v) => {
                Self::Binaries(v.iter().map(|b| b.buffer().to_vec()).collect())
            }
            _ => return None,
        })
    }
}

/// An item's properties, as read from the file.
#[derive(Clone, Debug, Default)]
pub(super) struct ItemProps(pub(super) HashMap<u16, Value>);

impl ItemProps {
    /// A PST item's properties.
    pub(super) fn of<'a>(values: impl Iterator<Item = (&'a u16, &'a PropertyValue)>) -> Self {
        Self(
            values
                .filter_map(|(id, v)| Some((*id, Value::of(v)?)))
                .collect(),
        )
    }
    fn get(&self, id: Option<u16>) -> Option<&Value> {
        self.0.get(&id?)
    }
    fn text(&self, id: Option<u16>) -> String {
        match self.get(id) {
            Some(Value::Text(t)) => t.clone(),
            _ => String::new(),
        }
    }
    fn texts(&self, id: Option<u16>) -> Vec<String> {
        match self.get(id) {
            Some(Value::Texts(v)) => v.clone(),
            Some(Value::Text(t)) => vec![t.clone()],
            _ => Vec::new(),
        }
        .into_iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect()
    }
    fn int(&self, id: Option<u16>) -> Option<i64> {
        match self.get(id)? {
            Value::Int(v) => Some(*v),
            _ => None,
        }
    }
    fn flag(&self, id: Option<u16>) -> bool {
        self.int(id).is_some_and(|v| v != 0)
    }
    fn float(&self, id: Option<u16>) -> Option<f64> {
        match self.get(id)? {
            Value::Float(v) => Some(*v),
            Value::Int(v) => Some(*v as f64),
            _ => None,
        }
    }
    /// A time property (`PtypTime`), in UTC.
    fn time(&self, id: Option<u16>) -> Option<NaiveDateTime> {
        match self.get(id)? {
            Value::Time(ft) => filetime(*ft),
            _ => None,
        }
    }
    fn binary(&self, id: Option<u16>) -> Option<&[u8]> {
        match self.get(id)? {
            Value::Binary(b) => Some(b),
            _ => None,
        }
    }
    fn binaries(&self, id: Option<u16>) -> Vec<&[u8]> {
        match self.get(id) {
            Some(Value::Binaries(v)) => v.iter().map(Vec::as_slice).collect(),
            Some(Value::Binary(b)) => vec![b.as_slice()],
            _ => Vec::new(),
        }
    }
    /// The item's text: its plain body, else its RTF or HTML body as text.
    fn body(&self) -> String {
        let plain = self.text(Some(0x1000));
        if !plain.trim().is_empty() {
            return plain;
        }
        let mut props = MapiProps::default();
        for id in [0x1009u16, 0x1013] {
            match self.0.get(&id) {
                Some(Value::Binary(b)) => {
                    props.binaries.insert(id, b.clone());
                }
                Some(Value::Text(t)) => {
                    props.strings.insert(id, t.clone());
                }
                _ => {}
            }
        }
        crate::sync::msg::mapi_body_text(&props)
    }
}

/// 8-bit text as Outlook's ANSI files keep it: UTF-8 where it is,
/// else Windows-1252.
fn ansi(bytes: &[u8]) -> String {
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    };
    text.trim_end_matches('\0').to_owned()
}

/// A Windows FILETIME (100-ns ticks since 1601, UTC) as a time.
fn filetime(ft: i64) -> Option<NaiveDateTime> {
    if ft <= 0 {
        return None;
    }
    // Outlook's "none" (4501-01-01) and its like aren't times.
    const NONE: i64 = 0x0CB3_4557_4D80_6000;
    if ft >= NONE {
        return None;
    }
    let base = NaiveDate::from_ymd_opt(1601, 1, 1)?.and_hms_opt(0, 0, 0)?;
    base.checked_add_signed(chrono::Duration::microseconds(ft / 10))
}

/// Minutes since 1601 (Outlook's recurrence patterns' times) as a time.
fn minutes(m: u32) -> Option<NaiveDateTime> {
    let base = NaiveDate::from_ymd_opt(1601, 1, 1)?.and_hms_opt(0, 0, 0)?;
    base.checked_add_signed(chrono::Duration::minutes(i64::from(m)))
}

/// The date a day's midnight in its own zone stands for, given in UTC:
/// the nearest midnight (all-day items' and birthdays' times, where the
/// zone isn't known; any offset within twelve hours lands on its date).
fn nearest_date(at: NaiveDateTime) -> NaiveDate {
    (at + chrono::Duration::hours(12)).date()
}

// --- Time zones -------------------------------------------------------------

/// A SYSTEMTIME of a time zone rule: when its daylight or standard time
/// starts, as a month's nth (5: last) weekday at a time, or a date.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Onset {
    year: u16,
    month: u16,
    weekday: u16,
    day: u16,
    hour: u16,
    minute: u16,
}

impl Onset {
    fn read(r: &mut Reader) -> Option<Self> {
        let year = r.u16()?;
        let month = r.u16()?;
        let weekday = r.u16()?;
        let day = r.u16()?;
        let hour = r.u16()?;
        let minute = r.u16()?;
        r.skip(4)?;
        Some(Self {
            year,
            month,
            weekday,
            day,
            hour,
            minute,
        })
    }
    /// When it is in `year`, as local wall time.
    fn in_year(&self, year: i32) -> Option<NaiveDateTime> {
        if !(1..=12).contains(&self.month) {
            return None;
        }
        let month = u32::from(self.month);
        let time = chrono::NaiveTime::from_hms_opt(
            u32::from(self.hour).min(23),
            u32::from(self.minute).min(59),
            0,
        )?;
        if self.year != 0 {
            let day = NaiveDate::from_ymd_opt(year, month, u32::from(self.day).max(1))?;
            return Some(day.and_time(time));
        }
        let first = NaiveDate::from_ymd_opt(year, month, 1)?;
        let want = u32::from(self.weekday % 7);
        let first_weekday = first.weekday().num_days_from_sunday();
        let mut day = 1 + (want + 7 - first_weekday) % 7;
        day += 7 * (u32::from(self.day.clamp(1, 5)) - 1);
        let last = days_in_month(year, month);
        while day > last {
            day -= 7;
        }
        Some(NaiveDate::from_ymd_opt(year, month, day)?.and_time(time))
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next.and_then(|n| n.pred_opt()).map_or(28, |d| d.day())
}

/// A time zone as Outlook writes one: its bias from UTC (minutes, UTC =
/// local + bias) and when daylight time starts and ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ZoneRule {
    bias: i32,
    standard_bias: i32,
    daylight_bias: i32,
    standard: Onset,
    daylight: Onset,
}

impl ZoneRule {
    /// PidLidTimeZoneStruct: the biases, then each onset after a year.
    fn from_struct(data: &[u8]) -> Option<Self> {
        let mut r = Reader::new(data);
        let bias = r.i32()?;
        let standard_bias = r.i32()?;
        let daylight_bias = r.i32()?;
        r.skip(2)?;
        let standard = Onset::read(&mut r)?;
        r.skip(2)?;
        let daylight = Onset::read(&mut r)?;
        Some(Self {
            bias,
            standard_bias,
            daylight_bias,
            standard,
            daylight,
        })
    }
    /// A TZRULE of a zone definition (66 bytes): (its flags, its year, it).
    fn from_tzrule(r: &mut Reader) -> Option<(u16, u16, Self)> {
        r.skip(4)?;
        let flags = r.u16()?;
        let year = r.u16()?;
        r.skip(14)?;
        let bias = r.i32()?;
        let standard_bias = r.i32()?;
        let daylight_bias = r.i32()?;
        let standard = Onset::read(r)?;
        let daylight = Onset::read(r)?;
        Some((
            flags,
            year,
            Self {
                bias,
                standard_bias,
                daylight_bias,
                standard,
                daylight,
            },
        ))
    }
    fn has_daylight(&self) -> bool {
        self.standard.month != 0 && self.daylight.month != 0
    }
    /// Whether daylight time is in force at local time `at`.
    fn daylight_at(&self, at: NaiveDateTime) -> bool {
        if !self.has_daylight() {
            return false;
        }
        let year = at.year();
        let (Some(begins), Some(ends)) = (self.daylight.in_year(year), self.standard.in_year(year))
        else {
            return false;
        };
        if begins < ends {
            at >= begins && at < ends
        } else {
            // The southern hemisphere's: daylight across the new year.
            at >= begins || at < ends
        }
    }
    /// The offset from UTC (local − UTC) at local time `at`, in minutes.
    fn offset_at(&self, at: NaiveDateTime) -> i32 {
        let extra = if self.daylight_at(at) {
            self.daylight_bias
        } else {
            self.standard_bias
        };
        -(self.bias + extra)
    }
}

/// An Outlook zone definition (PidLidAppointmentTimeZoneDefinition…):
/// its Windows name and the rule in force now.
fn zone_definition(data: &[u8]) -> Option<(String, Option<ZoneRule>)> {
    let mut r = Reader::new(data);
    r.skip(2)?;
    let header = usize::from(r.u16()?);
    r.skip(2)?;
    let chars = usize::from(r.u16()?);
    if chars > 260 {
        return None;
    }
    let mut units = Vec::with_capacity(chars);
    for _ in 0..chars {
        units.push(r.u16()?);
    }
    let name = String::from_utf16_lossy(&units);
    // The rules follow the header, whatever else it holds.
    r.at = 4usize.checked_add(header)?;
    let count = usize::from(r.u16().unwrap_or(0)).min(1024);
    let mut chosen = None;
    for _ in 0..count {
        let Some((flags, _, rule)) = ZoneRule::from_tzrule(&mut r) else {
            break;
        };
        // TZRULE_FLAG_EFFECTIVE_TZREG: the rule in force; else the last.
        if flags & 0x0002 != 0 || chosen.is_none() {
            chosen = Some(rule);
        }
        if flags & 0x0002 != 0 {
            break;
        }
    }
    Some((name, chosen))
}

/// The zone an item's times are written in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Zone {
    Named(chrono_tz::Tz),
    Utc,
}

impl Zone {
    fn of(tz: chrono_tz::Tz) -> Self {
        if tz == chrono_tz::UTC {
            Self::Utc
        } else {
            Self::Named(tz)
        }
    }
    /// A UTC time as wall time here.
    fn local(&self, utc: NaiveDateTime) -> NaiveDateTime {
        match self {
            Self::Named(tz) => tz.from_utc_datetime(&utc).naive_local(),
            Self::Utc => utc,
        }
    }
    /// Wall time here in UTC (the earlier of two, or the time after a gap).
    fn utc(&self, local: NaiveDateTime) -> NaiveDateTime {
        match self {
            Self::Named(tz) => match tz.from_local_datetime(&local) {
                chrono::LocalResult::Single(t) | chrono::LocalResult::Ambiguous(t, _) => {
                    t.naive_utc()
                }
                chrono::LocalResult::None => tz
                    .from_local_datetime(&(local + chrono::Duration::hours(1)))
                    .earliest()
                    .map_or(local, |t| t.naive_utc()),
            },
            Self::Utc => local,
        }
    }
    /// `NAME;TZID=…:local` (or in UTC) for wall time `local` here.
    fn line(&self, name: &str, local: NaiveDateTime) -> String {
        match self {
            Self::Named(tz) => format!("{name};TZID={}:{}", tz.name(), ical_text::local(local)),
            Self::Utc => format!("{name}:{}", ical_text::utc(local)),
        }
    }
    /// The offset from UTC at UTC time `at`, in minutes.
    fn offset_at(&self, at: NaiveDateTime) -> i32 {
        use chrono::Offset as _;
        match self {
            Self::Named(tz) => tz.offset_from_utc_datetime(&at).fix().local_minus_utc() / 60,
            Self::Utc => 0,
        }
    }
}

/// An IANA zone of a fixed offset from UTC (minutes, local − UTC), where
/// there is one: `Etc/GMT±h` for whole hours (its sign the other way).
fn fixed_zone(offset: i32) -> Option<Zone> {
    if offset == 0 {
        return Some(Zone::Utc);
    }
    if offset % 60 != 0 || !(-12 * 60..=14 * 60).contains(&offset) {
        return None;
    }
    let hours = -offset / 60;
    format!("Etc/GMT{hours:+}").parse().ok().map(Zone::Named)
}

/// The zones a rule may be: this computer's first, then each of Windows'.
fn candidate_zones() -> Vec<chrono_tz::Tz> {
    let mut out: Vec<chrono_tz::Tz> = Vec::new();
    if let Some(tz) = crate::manage::backend::calendar::local_zone().and_then(|z| z.parse().ok()) {
        out.push(tz);
    }
    for (_, iana) in crate::sync::ical::WINDOWS_ZONES {
        if let Ok(tz) = iana.parse::<chrono_tz::Tz>()
            && !out.contains(&tz)
        {
            out.push(tz);
        }
    }
    out
}

/// The IANA zone whose offsets are the rule's through `year` (each month's
/// middle, and the days its daylight time starts and ends).
fn zone_matching(rule: &ZoneRule, year: i32) -> Option<Zone> {
    let mut samples: Vec<NaiveDateTime> = (1..=12)
        .filter_map(|m| NaiveDate::from_ymd_opt(year, m, 15)?.and_hms_opt(12, 0, 0))
        .collect();
    for onset in [rule.daylight, rule.standard] {
        if let Some(at) = onset.in_year(year) {
            samples.push(at + chrono::Duration::hours(3));
            samples.push(at - chrono::Duration::hours(3));
        }
    }
    candidate_zones().into_iter().map(Zone::of).find(|zone| {
        samples.iter().all(|local| {
            let offset = rule.offset_at(*local);
            let utc = *local - chrono::Duration::minutes(i64::from(offset));
            zone.offset_at(utc) == offset
        })
    })
}

/// The zone an appointment's times are in: its definition's Windows name
/// as an IANA zone, else the zone whose offsets match its rule, else a
/// fixed offset; with neither, the offset its first occurrence's wall
/// time (`local`) has from its UTC time (`utc`). `None`: nothing says.
fn zone_of(
    p: &ItemProps,
    named: &Named,
    utc: NaiveDateTime,
    local: Option<NaiveDateTime>,
) -> Option<Zone> {
    let appointment = |n| named.id(PSETID_APPOINTMENT, n);
    let mut rule = None;
    for id in [0x8260, 0x825E, 0x825F] {
        if let Some((name, r)) = p.binary(appointment(id)).and_then(zone_definition) {
            if let Some(tz) = crate::sync::ical::iana_zone(&name).and_then(|z| z.parse().ok()) {
                return Some(Zone::of(tz));
            }
            rule = rule.or(r);
        }
    }
    let rule = rule.or_else(|| {
        p.binary(appointment(0x8233))
            .and_then(ZoneRule::from_struct)
    });
    if let Some(rule) = rule {
        let year = local.unwrap_or(utc).year();
        if let Some(zone) = zone_matching(&rule, year) {
            return Some(zone);
        }
        let standard = -(rule.bias + rule.standard_bias);
        return fixed_zone(standard).or(Some(Zone::Utc));
    }
    let local = local?;
    let offset = (local - utc).num_minutes();
    let offset = i32::try_from(offset).ok()?;
    let here = crate::manage::backend::calendar::local_zone()
        .and_then(|z| z.parse::<chrono_tz::Tz>().ok())
        .map(Zone::of);
    if let Some(zone) = here
        && zone.offset_at(utc) == offset
    {
        return Some(zone);
    }
    fixed_zone(offset)
}

// --- Recurrence -------------------------------------------------------------

/// A bounded reader of little-endian binary properties.
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let out = self.data.get(self.at..end)?;
        self.at = end;
        Some(out)
    }
    fn skip(&mut self, n: usize) -> Option<()> {
        self.bytes(n).map(|_| ())
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.bytes(2)?.try_into().ok()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.bytes(4)?.try_into().ok()?))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.bytes(4)?.try_into().ok()?))
    }
    /// A count, refused past `most`.
    fn count32(&mut self, most: usize) -> Option<usize> {
        let n = self.u32()? as usize;
        (n <= most).then_some(n)
    }
}

/// A changed occurrence of a repeating appointment (an ExceptionInfo, with
/// its ExtendedException's Unicode subject and location where written).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Changed {
    /// Its wall times, and the original occurrence's.
    start: u32,
    end: u32,
    original: u32,
    flags: u16,
    subject: Option<String>,
    location: Option<String>,
    busy: Option<u32>,
    reminder_delta: Option<u32>,
    reminder_set: Option<bool>,
    all_day: Option<bool>,
}

const ARO_SUBJECT: u16 = 0x0001;
const ARO_MEETINGTYPE: u16 = 0x0002;
const ARO_REMINDERDELTA: u16 = 0x0004;
const ARO_REMINDER: u16 = 0x0008;
const ARO_LOCATION: u16 = 0x0010;
const ARO_BUSYSTATUS: u16 = 0x0020;
const ARO_ATTACHMENT: u16 = 0x0040;
const ARO_SUBTYPE: u16 = 0x0080;
const ARO_APPTCOLOR: u16 = 0x0100;
const ARO_EXCEPTIONAL_BODY: u16 = 0x0200;

/// A recurrence pattern ([MS-OXOCAL] 2.2.1.44.1), with an appointment's
/// part after it (2.2.1.44.5) where there is one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Pattern {
    frequency: u16,
    kind: u16,
    calendar: u16,
    period: u32,
    /// Days of the week (bit 0 Sunday); a day of the month; which of the
    /// month's weekdays (5: the last).
    weekdays: u32,
    day: u32,
    nth: u32,
    end_type: u32,
    count: u32,
    first_weekday: u32,
    deleted: Vec<u32>,
    modified: Vec<u32>,
    start_date: u32,
    end_date: u32,
    /// The appointment's: minutes after midnight it starts and ends.
    start_offset: u32,
    end_offset: u32,
    changed: Vec<Changed>,
}

const END_AFTER_DATE: u32 = 0x2021;
const END_AFTER_COUNT: u32 = 0x2022;

impl Pattern {
    fn read(data: &[u8], appointment: bool) -> Option<Self> {
        let mut r = Reader::new(data);
        r.skip(4)?;
        let mut p = Self {
            frequency: r.u16()?,
            kind: r.u16()?,
            calendar: r.u16()?,
            ..Self::default()
        };
        r.skip(4)?; // FirstDateTime
        p.period = r.u32()?;
        r.skip(4)?; // SlidingFlag
        match p.kind {
            0x0001 => p.weekdays = r.u32()?,
            0x0002 | 0x0003 | 0x000A | 0x000C => p.day = r.u32()?,
            0x0004 | 0x000B => {
                p.weekdays = r.u32()?;
                p.nth = r.u32()?;
            }
            _ => {}
        }
        p.end_type = r.u32()?;
        p.count = r.u32()?;
        p.first_weekday = r.u32()?;
        let deleted = r.count32(MAX_INSTANCES)?;
        for _ in 0..deleted {
            p.deleted.push(r.u32()?);
        }
        let modified = r.count32(MAX_INSTANCES)?;
        for _ in 0..modified {
            p.modified.push(r.u32()?);
        }
        p.start_date = r.u32()?;
        p.end_date = r.u32()?;
        if !appointment {
            return Some(p);
        }
        r.skip(4)?; // ReaderVersion2
        let writer = r.u32()?;
        p.start_offset = r.u32()?;
        p.end_offset = r.u32()?;
        // The changed occurrences are a bonus: a pattern whose list of
        // them can't be read is still the pattern.
        if let Some(changed) = Self::read_changed(&mut r, writer) {
            p.changed = changed;
        }
        Some(p)
    }

    fn read_changed(r: &mut Reader, writer: u32) -> Option<Vec<Changed>> {
        let count = usize::from(r.u16()?);
        if count > MAX_INSTANCES {
            return None;
        }
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            let mut c = Changed {
                start: r.u32()?,
                end: r.u32()?,
                original: r.u32()?,
                flags: r.u16()?,
                ..Changed::default()
            };
            if c.flags & ARO_SUBJECT != 0 {
                r.skip(2)?;
                let len = usize::from(r.u16()?);
                c.subject = Some(ansi(r.bytes(len)?));
            }
            if c.flags & ARO_MEETINGTYPE != 0 {
                r.skip(4)?;
            }
            if c.flags & ARO_REMINDERDELTA != 0 {
                c.reminder_delta = Some(r.u32()?);
            }
            if c.flags & ARO_REMINDER != 0 {
                c.reminder_set = Some(r.u32()? != 0);
            }
            if c.flags & ARO_LOCATION != 0 {
                r.skip(2)?;
                let len = usize::from(r.u16()?);
                c.location = Some(ansi(r.bytes(len)?));
            }
            if c.flags & ARO_BUSYSTATUS != 0 {
                c.busy = Some(r.u32()?);
            }
            if c.flags & ARO_ATTACHMENT != 0 {
                r.skip(4)?;
            }
            if c.flags & ARO_SUBTYPE != 0 {
                c.all_day = Some(r.u32()? != 0);
            }
            if c.flags & ARO_APPTCOLOR != 0 {
                r.skip(4)?;
            }
            out.push(c);
        }
        // ReservedBlock1, then each one's ExtendedException: its subject
        // and location in Unicode.
        let reserved = r.count32(1 << 20)?;
        r.skip(reserved)?;
        for c in out.iter_mut() {
            let Some(()) = Self::read_extended(r, writer, c) else {
                break;
            };
        }
        Some(out)
    }

    fn read_extended(r: &mut Reader, writer: u32, c: &mut Changed) -> Option<()> {
        if writer >= 0x3009 {
            let size = r.count32(1 << 20)?;
            r.skip(size)?;
        }
        let reserved = r.count32(1 << 20)?;
        r.skip(reserved)?;
        if c.flags & (ARO_SUBJECT | ARO_LOCATION) != 0 {
            r.skip(12)?;
            let wide = |r: &mut Reader| -> Option<String> {
                let chars = usize::from(r.u16()?);
                let mut units = Vec::with_capacity(chars);
                for _ in 0..chars {
                    units.push(r.u16()?);
                }
                Some(String::from_utf16_lossy(&units))
            };
            if c.flags & ARO_SUBJECT != 0 {
                c.subject = Some(wide(r)?);
            }
            if c.flags & ARO_LOCATION != 0 {
                c.location = Some(wide(r)?);
            }
            let reserved = r.count32(1 << 20)?;
            r.skip(reserved)?;
        }
        Some(())
    }

    /// Whether it repeats in the Gregorian calendar (Hijri patterns and
    /// other calendars aren't written as RRULEs).
    fn gregorian(&self) -> bool {
        matches!(self.calendar, 0 | 1) && !matches!(self.kind, 0x000A..=0x000C)
    }

    /// Its RRULE (without UNTIL or COUNT), starting at `start` (wall time).
    fn rule(&self, start: NaiveDateTime) -> Option<String> {
        if !self.gregorian() {
            return None;
        }
        let days = weekdays(self.weekdays);
        let wkst = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"]
            .get(self.first_weekday as usize)
            .copied()
            .unwrap_or("SU");
        let nth = if self.nth >= 5 {
            -1
        } else {
            self.nth.max(1) as i32
        };
        let month_day = if self.kind == 0x0003 || self.day >= 31 {
            -1
        } else {
            self.day.max(1) as i32
        };
        Some(match (self.frequency, self.kind) {
            // Daily: every n days (minutes), or every weekday.
            (0x200A, 0x0000) => format!("FREQ=DAILY;INTERVAL={}", (self.period / 1440).max(1)),
            (0x200A, 0x0001) => format!("FREQ=WEEKLY;BYDAY={days};WKST={wkst}"),
            (0x200B, _) if !days.is_empty() => format!(
                "FREQ=WEEKLY;INTERVAL={};BYDAY={days};WKST={wkst}",
                self.period.max(1)
            ),
            (0x200B, _) => format!("FREQ=WEEKLY;INTERVAL={}", self.period.max(1)),
            (0x200C, 0x0002 | 0x0003) => format!(
                "FREQ=MONTHLY;INTERVAL={};BYMONTHDAY={month_day}",
                self.period.max(1)
            ),
            (0x200C, 0x0004) if !days.is_empty() => format!(
                "FREQ=MONTHLY;INTERVAL={};BYDAY={days};BYSETPOS={nth}",
                self.period.max(1)
            ),
            (0x200D, 0x0002 | 0x0003) => format!(
                "FREQ=YEARLY;INTERVAL={};BYMONTH={};BYMONTHDAY={month_day}",
                (self.period / 12).max(1),
                start.month()
            ),
            (0x200D, 0x0004) if !days.is_empty() => format!(
                "FREQ=YEARLY;INTERVAL={};BYMONTH={};BYDAY={days};BYSETPOS={nth}",
                (self.period / 12).max(1),
                start.month()
            ),
            _ => return None,
        })
    }
}

/// Days of the week (bit 0 Sunday) as RRULE's BYDAY.
fn weekdays(bits: u32) -> String {
    ["SU", "MO", "TU", "WE", "TH", "FR", "SA"]
        .iter()
        .enumerate()
        .filter(|(i, _)| bits & (1 << i) != 0)
        .map(|(_, d)| *d)
        .collect::<Vec<_>>()
        .join(",")
}

// --- Appointments -----------------------------------------------------------

/// An item's UID: the iCalendar UID it came with (a GOID's `vCal-Uid`),
/// else its GOID in hex as Exchange writes it, else one made from what it
/// is, the same each time it's read.
fn uid_of(p: &ItemProps, named: &Named, what: &[&str]) -> String {
    let meeting = |n| named.id(PSETID_MEETING, n);
    let goid = p
        .binary(meeting(0x0023))
        .or_else(|| p.binary(meeting(0x0003)))
        .filter(|g| g.len() >= 40);
    if let Some(goid) = goid {
        let data = &goid[40..];
        if let Some(rest) = data.strip_prefix(b"vCal-Uid\x01\x00\x00\x00") {
            let end = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
            let uid = String::from_utf8_lossy(&rest[..end]).trim().to_owned();
            if !uid.is_empty() && uid.len() <= 1024 {
                return uid;
            }
        }
        let mut clean = goid.to_vec();
        // The occurrence's date (bytes 16-19) isn't the series'.
        clean[16..20].fill(0);
        return clean.iter().map(|b| format!("{b:02X}")).collect();
    }
    use sha2::Digest as _;
    let mut hash = sha2::Sha256::new();
    for part in what {
        hash.update(part.as_bytes());
        hash.update([0]);
    }
    if let Some(created) = p.time(Some(0x3007)) {
        hash.update(created.and_utc().timestamp().to_le_bytes());
    }
    let hex: String = hash.finalize()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{hex}@outlook-pst")
}

/// PRIORITY for PR_IMPORTANCE (0 low, 1 normal, 2 high).
fn priority_of(p: &ItemProps) -> Option<u8> {
    match p.int(Some(0x0017))? {
        0 => Some(9),
        2 => Some(1),
        _ => None,
    }
}

/// CLASS for PR_SENSITIVITY (0 normal, 1 personal, 2 private,
/// 3 confidential).
fn class_of(p: &ItemProps) -> Option<&'static str> {
    match p.int(Some(0x0036))? {
        2 => Some("PRIVATE"),
        3 => Some("CONFIDENTIAL"),
        _ => None,
    }
}

/// The categories (`Keywords`) of an item.
fn categories_of(p: &ItemProps, named: &Named) -> Vec<String> {
    p.texts(named.name(PS_PUBLIC_STRINGS, "Keywords"))
}

fn categories_line(lines: &mut Lines, categories: &[String]) {
    if categories.is_empty() {
        return;
    }
    let list: Vec<String> = categories
        .iter()
        .take(64)
        .map(|c| crate::sync::ical::escape(ical_text::cut(c, 256)))
        .collect();
    lines.raw(&format!("CATEGORIES:{}", list.join(",")));
}

/// A recipient's address: its SMTP one, else its address where it's one.
fn recipient_address(r: &MapiProps) -> Option<String> {
    [0x39FE, 0x3003, 0x5FF7]
        .iter()
        .filter_map(|id| r.strings.get(id))
        .map(|s| s.trim())
        .find(|s| s.contains('@') && !s.contains([' ', '<', '>', '"']))
        .map(str::to_owned)
}

/// The organizer's and attendees' lines of a meeting.
fn people_lines(lines: &mut Lines, p: &ItemProps, recipients: &[MapiProps]) {
    let attendees: Vec<&MapiProps> = recipients
        .iter()
        .filter(|r| recipient_address(r).is_some())
        .collect();
    if attendees.is_empty() {
        return;
    }
    let organizer = [0x5D02u16, 0x0065, 0x5D01, 0x0C1F]
        .iter()
        .map(|id| p.text(Some(*id)))
        .find(|s| s.contains('@'));
    if let Some(email) = &organizer {
        let name = p.text(Some(0x0042));
        let cn = if name.trim().is_empty() {
            String::new()
        } else {
            format!(";CN={}", ical_text::param(name.trim()))
        };
        lines.raw(&format!("ORGANIZER{cn}:mailto:{}", email.trim()));
    }
    for r in attendees.into_iter().take(1000) {
        let Some(email) = recipient_address(r) else {
            continue;
        };
        if organizer
            .as_deref()
            .is_some_and(|o| o.trim().eq_ignore_ascii_case(&email))
        {
            continue;
        }
        let kind = r.fixed.get(&0x0C15).copied().unwrap_or(1);
        let role = match kind {
            2 => "OPT-PARTICIPANT",
            3 => "NON-PARTICIPANT",
            _ => "REQ-PARTICIPANT",
        };
        let cutype = if kind == 3 { ";CUTYPE=RESOURCE" } else { "" };
        let partstat = match r.fixed.get(&0x5FFF).copied().unwrap_or(0) {
            2 => "TENTATIVE",
            3 => "ACCEPTED",
            4 => "DECLINED",
            _ => "NEEDS-ACTION",
        };
        let name = r.strings.get(&0x3001).map(|s| s.trim()).unwrap_or("");
        let cn = if name.is_empty() || name.eq_ignore_ascii_case(&email) {
            String::new()
        } else {
            format!(";CN={}", ical_text::param(name))
        };
        // PidTagResponseRequested, read of mailed meetings alone.
        let rsvp = if p.flag(Some(0x0063)) {
            ";RSVP=TRUE"
        } else {
            ""
        };
        lines.raw(&format!(
            "ATTENDEE;ROLE={role}{cutype};PARTSTAT={partstat}{rsvp}{cn}:mailto:{email}"
        ));
    }
}

/// A reminder `minutes` before the start.
fn alarm_lines(lines: &mut Lines, minutes: i64, summary: &str) {
    lines.raw("BEGIN:VALARM");
    lines.raw("ACTION:DISPLAY");
    lines.text(
        "DESCRIPTION",
        if summary.is_empty() {
            "Reminder"
        } else {
            summary
        },
    );
    lines.raw(&format!("TRIGGER:-PT{}M", minutes.clamp(0, 527_040)));
    lines.raw("END:VALARM");
}

/// TRANSP and STATUS for a free/busy status (0 free, 1 tentative, 2 busy,
/// 3 away, 4 working elsewhere).
fn busy_lines(lines: &mut Lines, busy: i64) {
    match busy {
        0 => lines.raw("TRANSP:TRANSPARENT"),
        1 => {
            lines.raw("TRANSP:OPAQUE");
            lines.raw("STATUS:TENTATIVE");
        }
        _ => lines.raw("TRANSP:OPAQUE"),
    }
}

/// Whether an appointment's changed occurrences have texts of their own,
/// kept in their own items (its exception attachments).
pub(super) fn changes_texts(p: &ItemProps, named: &Named) -> bool {
    p.binary(named.id(PSETID_APPOINTMENT, 0x8216))
        .and_then(|data| Pattern::read(data, true))
        .is_some_and(|pat| {
            pat.changed
                .iter()
                .any(|c| c.flags & ARO_EXCEPTIONAL_BODY != 0)
        })
}

/// An appointment (`IPM.Appointment…`) as a VEVENT, and the occurrences
/// changed in it as VEVENTs of their own (with their own texts, from
/// `exceptions`, their items). `None`: it has no start.
pub(super) fn appointment(
    p: &ItemProps,
    recipients: &[MapiProps],
    exceptions: &[ItemProps],
    named: &Named,
) -> Option<Lines> {
    let appt = |n| named.id(PSETID_APPOINTMENT, n);
    let common = |n| named.id(PSETID_COMMON, n);
    let start = p.time(appt(0x820D)).or_else(|| p.time(Some(0x0060)))?;
    let end = p
        .time(appt(0x820E))
        .or_else(|| p.time(Some(0x0061)))
        .filter(|e| *e >= start)
        .unwrap_or(start);
    let all_day = p.flag(appt(0x8215));
    let summary = p.text(Some(0x0037));
    let location = p.text(appt(0x8208));
    let pattern = p
        .binary(appt(0x8216))
        .filter(|_| p.flag(appt(0x8223)) || p.binary(appt(0x8216)).is_some())
        .and_then(|data| Pattern::read(data, true));
    let first_local = pattern.as_ref().and_then(|pat| {
        minutes(pat.start_date)
            .map(|d| d + chrono::Duration::minutes(i64::from(pat.start_offset.min(10_080))))
    });
    let zone = zone_of(p, named, start, first_local);
    let uid = uid_of(
        p,
        named,
        &[&summary, &ical_text::utc(start), &ical_text::utc(end)],
    );
    let reminder = p
        .flag(common(0x8503))
        .then(|| p.int(common(0x8501)))
        .flatten()
        .filter(|m| (0..=527_040).contains(m));
    let busy = p.int(appt(0x8205)).unwrap_or(2);
    let body = p.body();
    let categories = categories_of(p, named);

    let mut lines = Lines::new();
    lines.raw("BEGIN:VEVENT");
    lines.text("UID", &uid);
    let stamp = p
        .time(Some(0x3008))
        .or_else(|| p.time(Some(0x3007)))
        .unwrap_or(start);
    lines.raw(&format!("DTSTAMP:{}", ical_text::utc(stamp)));
    if let Some(created) = p.time(Some(0x3007)) {
        lines.raw(&format!("CREATED:{}", ical_text::utc(created)));
    }
    if let Some(sequence) = p.int(appt(0x8201)).filter(|s| (0..=100_000).contains(s)) {
        lines.raw(&format!("SEQUENCE:{sequence}"));
    }
    // Its times: in its zone, or in UTC where nothing says which.
    let zone_or_utc = zone.unwrap_or(Zone::Utc);
    let (day_of, local_of) = (
        |at: NaiveDateTime| match zone {
            Some(z) => z.local(at).date(),
            None => nearest_date(at),
        },
        |at: NaiveDateTime| zone_or_utc.local(at),
    );
    let start_local = local_of(start);
    if all_day {
        let first = day_of(start);
        let last = day_of(end).max(first.succ_opt().unwrap_or(first));
        lines.raw(&format!("DTSTART;VALUE=DATE:{}", ical_text::date(first)));
        lines.raw(&format!("DTEND;VALUE=DATE:{}", ical_text::date(last)));
    } else {
        lines.raw(&zone_or_utc.line("DTSTART", start_local));
        lines.raw(&zone_or_utc.line("DTEND", local_of(end)));
    }
    let mut overrides = Lines::new();
    if let Some(pat) = &pattern
        && let Some(rule) = pat.rule(start_local)
    {
        let until = match pat.end_type {
            END_AFTER_COUNT if pat.count > 0 => format!(";COUNT={}", pat.count.min(100_000)),
            END_AFTER_DATE => match minutes(pat.end_date) {
                Some(last) if all_day => format!(";UNTIL={}", ical_text::date(last.date())),
                Some(last) => {
                    let at =
                        last + chrono::Duration::minutes(i64::from(pat.start_offset.min(1439)));
                    format!(";UNTIL={}", ical_text::utc(zone_or_utc.utc(at)))
                }
                None => String::new(),
            },
            _ => String::new(),
        };
        lines.raw(&format!("RRULE:{rule}{until}"));
        // Occurrences taken out (changed ones are written below).
        let at_of = |day: u32| -> Option<NaiveDateTime> {
            let day = minutes(day)?.date().and_hms_opt(0, 0, 0)?;
            Some(day + chrono::Duration::minutes(i64::from(pat.start_offset.min(1439))))
        };
        for day in pat
            .deleted
            .iter()
            .filter(|d| !pat.modified.contains(d))
            .take(MAX_INSTANCES)
        {
            let Some(at) = at_of(*day) else { continue };
            if all_day {
                lines.raw(&format!("EXDATE;VALUE=DATE:{}", ical_text::date(at.date())));
            } else {
                lines.raw(&zone_or_utc.line("EXDATE", at));
            }
        }
        for changed in pat.changed.iter().take(MAX_INSTANCES) {
            let (Some(from), Some(to), Some(original)) = (
                minutes(changed.start),
                minutes(changed.end),
                minutes(changed.original),
            ) else {
                continue;
            };
            let mut o = Lines::new();
            o.raw("BEGIN:VEVENT");
            o.text("UID", &uid);
            o.raw(&format!("DTSTAMP:{}", ical_text::utc(stamp)));
            let day = changed.all_day.unwrap_or(all_day);
            if all_day {
                o.raw(&format!(
                    "RECURRENCE-ID;VALUE=DATE:{}",
                    ical_text::date(original.date())
                ));
            } else {
                o.raw(&zone_or_utc.line("RECURRENCE-ID", original));
            }
            if day {
                let first = from.date();
                let last = to.date().max(first.succ_opt().unwrap_or(first));
                o.raw(&format!("DTSTART;VALUE=DATE:{}", ical_text::date(first)));
                o.raw(&format!("DTEND;VALUE=DATE:{}", ical_text::date(last)));
            } else {
                o.raw(&zone_or_utc.line("DTSTART", from));
                o.raw(&zone_or_utc.line("DTEND", to.max(from)));
            }
            let title = changed.subject.clone().unwrap_or_else(|| summary.clone());
            o.text("SUMMARY", &title);
            o.text(
                "LOCATION",
                changed.location.as_deref().unwrap_or(location.as_str()),
            );
            // Its own text, from its own item (PidLidExceptionReplaceTime:
            // the occurrence it replaces, in UTC).
            let replaced = zone_or_utc.utc(original);
            let own = (changed.flags & ARO_EXCEPTIONAL_BODY != 0)
                .then(|| {
                    exceptions.iter().find(|e| {
                        e.time(appt(0x8228))
                            .is_some_and(|t| (t - replaced).num_seconds().abs() < 60)
                    })
                })
                .flatten()
                .map(ItemProps::body)
                .filter(|b| !b.trim().is_empty());
            o.text("DESCRIPTION", own.as_deref().unwrap_or(&body));
            busy_lines(&mut o, changed.busy.map_or(busy, i64::from));
            if let Some(class) = class_of(p) {
                o.raw(&format!("CLASS:{class}"));
            }
            categories_line(&mut o, &categories);
            people_lines(&mut o, p, recipients);
            let set = changed.reminder_set.unwrap_or(reminder.is_some());
            let delta = changed
                .reminder_delta
                .map(i64::from)
                .or(reminder)
                .filter(|m| (0..=527_040).contains(m));
            if set && let Some(delta) = delta {
                alarm_lines(&mut o, delta, &title);
            }
            o.raw("END:VEVENT");
            overrides.append(o);
        }
    }
    lines.text("SUMMARY", &summary);
    lines.text("LOCATION", &location);
    lines.text("DESCRIPTION", &body);
    busy_lines(&mut lines, busy);
    if let Some(class) = class_of(p) {
        lines.raw(&format!("CLASS:{class}"));
    }
    if let Some(priority) = priority_of(p) {
        lines.raw(&format!("PRIORITY:{priority}"));
    }
    categories_line(&mut lines, &categories);
    people_lines(&mut lines, p, recipients);
    if let Some(minutes) = reminder {
        alarm_lines(&mut lines, minutes, &summary);
    }
    lines.raw("END:VEVENT");
    lines.append(overrides);
    Some(lines)
}

// --- Tasks ------------------------------------------------------------------

/// A task (`IPM.Task…`) as a VTODO.
pub(super) fn task(p: &ItemProps, named: &Named) -> Option<Lines> {
    let task = |n| named.id(PSETID_TASK, n);
    let common = |n| named.id(PSETID_COMMON, n);
    let summary = p.text(Some(0x0037));
    if summary.trim().is_empty() {
        return None;
    }
    let due = p.time(task(0x8105)).map(nearest_date);
    let begins = p.time(task(0x8104)).map(nearest_date);
    let uid = uid_of(
        p,
        named,
        &[
            &summary,
            &due.map(ical_text::date).unwrap_or_default(),
            &begins.map(ical_text::date).unwrap_or_default(),
        ],
    );
    let status = p.int(task(0x8101)).unwrap_or(0);
    let done = p.flag(task(0x811C)) || status == 2;
    let mut lines = Lines::new();
    lines.raw("BEGIN:VTODO");
    lines.text("UID", &uid);
    let stamp = p
        .time(Some(0x3008))
        .or_else(|| p.time(Some(0x3007)))
        .unwrap_or_else(|| chrono::Utc::now().naive_utc());
    lines.raw(&format!("DTSTAMP:{}", ical_text::utc(stamp)));
    if let Some(created) = p.time(Some(0x3007)) {
        lines.raw(&format!("CREATED:{}", ical_text::utc(created)));
    }
    lines.text("SUMMARY", &summary);
    lines.text("DESCRIPTION", &p.body());
    if let Some(day) = begins {
        lines.raw(&format!("DTSTART;VALUE=DATE:{}", ical_text::date(day)));
    }
    if let Some(day) = due {
        lines.raw(&format!("DUE;VALUE=DATE:{}", ical_text::date(day)));
    }
    let pattern = p
        .binary(task(0x8116))
        .filter(|_| p.flag(task(0x8126)))
        .and_then(|data| Pattern::read(data, false));
    if !done
        && let Some(pattern) = &pattern
        && let Some(anchor) = due.or(begins).and_then(|d| d.and_hms_opt(0, 0, 0))
        && let Some(rule) = pattern.rule(anchor)
    {
        let until = match pattern.end_type {
            END_AFTER_COUNT if pattern.count > 0 => {
                format!(";COUNT={}", pattern.count.min(100_000))
            }
            END_AFTER_DATE => minutes(pattern.end_date)
                .map(|d| format!(";UNTIL={}", ical_text::date(d.date())))
                .unwrap_or_default(),
            _ => String::new(),
        };
        lines.raw(&format!("RRULE:{rule}{until}"));
    }
    lines.raw(match status {
        _ if done => "STATUS:COMPLETED",
        1 => "STATUS:IN-PROCESS",
        _ => "STATUS:NEEDS-ACTION",
    });
    let percent = if done {
        100
    } else {
        p.float(task(0x8102))
            .map_or(0, |f| (f * 100.0).round().clamp(0.0, 100.0) as u8)
    };
    if percent > 0 {
        lines.raw(&format!("PERCENT-COMPLETE:{percent}"));
    }
    if done {
        let at = p
            .time(task(0x810F))
            .or_else(|| p.time(Some(0x3008)))
            .unwrap_or(stamp);
        lines.raw(&format!("COMPLETED:{}", ical_text::utc(at)));
    }
    if let Some(priority) = priority_of(p) {
        lines.raw(&format!("PRIORITY:{priority}"));
    }
    if let Some(class) = class_of(p) {
        lines.raw(&format!("CLASS:{class}"));
    }
    categories_line(&mut lines, &categories_of(p, named));
    // A reminder at a time (PidLidReminderTime), while it's to do.
    if !done
        && p.flag(common(0x8503))
        && let Some(at) = p.time(common(0x8502)).or_else(|| p.time(common(0x8560)))
    {
        lines.raw("BEGIN:VALARM");
        lines.raw("ACTION:DISPLAY");
        lines.text("DESCRIPTION", &summary);
        lines.raw(&format!("TRIGGER;VALUE=DATE-TIME:{}", ical_text::utc(at)));
        lines.raw("END:VALARM");
    }
    lines.raw("END:VTODO");
    Some(lines)
}

// --- Contacts ---------------------------------------------------------------

/// vCard text escaped as a property value (as `importers::vcard_escape`).
fn v(value: &str) -> String {
    vcard_escape(ical_text::cut(value.trim(), ical_text::MOST_TEXT))
}

/// A contact (`IPM.Contact`) as a card, with its picture where it has one.
/// `None` for one without an email address or phone number.
pub(super) fn contact(p: &ItemProps, named: &Named, photo: Option<&[u8]>) -> Option<Card> {
    first_card(
        &contact_text(p, named, photo)
            .filter(|text| text.contains("\r\nEMAIL;") || text.contains("\r\nTEL;"))?,
    )
}

fn first_card(text: &str) -> Option<Card> {
    crate::sync::carddav::parse_vcards(text).into_iter().next()
}

/// `contact` as a vCard.
fn contact_text(p: &ItemProps, named: &Named, photo: Option<&[u8]>) -> Option<String> {
    let address = |n| named.id(PSETID_ADDRESS, n);
    let s = |id: u16| p.text(Some(id)).trim().to_owned();
    let mut lines = Lines::new();
    lines.raw("BEGIN:VCARD");
    lines.raw("VERSION:3.0");
    let (first, last, middle) = (s(0x3A06), s(0x3A11), s(0x3A44));
    let mut shown = s(0x3001);
    if shown.is_empty() {
        shown = p.text(address(0x8005)).trim().to_owned();
    }
    if shown.is_empty() {
        shown = [first.as_str(), middle.as_str(), last.as_str()]
            .iter()
            .filter(|n| !n.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
    }
    if shown.is_empty() {
        shown = s(0x3A16);
    }
    lines.raw(&format!("FN:{}", v(&shown)));
    lines.raw(&format!(
        "N:{};{};{};{};{}",
        v(&last),
        v(&first),
        v(&middle),
        v(&s(0x3A45)),
        v(&s(0x3A05))
    ));
    let nickname = s(0x3A4F);
    if !nickname.is_empty() {
        lines.raw(&format!("NICKNAME:{}", v(&nickname)));
    }
    let mut emails: Vec<String> = Vec::new();
    for (address_id, kind_id) in [(0x8083, 0x8082), (0x8093, 0x8092), (0x80A3, 0x80A2)] {
        let kind = p.text(address(kind_id));
        let email = p.text(address(address_id)).trim().to_owned();
        if (kind.is_empty() || kind.eq_ignore_ascii_case("SMTP"))
            && email.contains('@')
            && !emails.iter().any(|e| e.eq_ignore_ascii_case(&email))
        {
            emails.push(email);
        }
    }
    for email in &emails {
        lines.raw(&format!("EMAIL;TYPE=INTERNET:{}", v(email)));
    }
    let phones: [(u16, &str); 13] = [
        (0x3A1C, "CELL"),
        (0x3A08, "WORK,VOICE"),
        (0x3A1B, "WORK,VOICE"),
        (0x3A09, "HOME,VOICE"),
        (0x3A2F, "HOME,VOICE"),
        (0x3A1A, "PREF,VOICE"),
        (0x3A57, "WORK,VOICE"),
        (0x3A24, "WORK,FAX"),
        (0x3A25, "HOME,FAX"),
        (0x3A1E, "CAR"),
        (0x3A21, "PAGER"),
        (0x3A1F, "VOICE"),
        (0x3A2E, "VOICE"),
    ];
    for (id, kind) in phones {
        let number = s(id);
        if !number.is_empty() {
            lines.raw(&format!("TEL;TYPE={kind}:{}", v(&number)));
        }
    }
    let org = s(0x3A16);
    let department = s(0x3A18);
    if !org.is_empty() || !department.is_empty() {
        let mut value = v(&org);
        if !department.is_empty() {
            value = format!("{value};{}", v(&department));
        }
        lines.raw(&format!("ORG:{value}"));
    }
    let title = s(0x3A17);
    if !title.is_empty() {
        lines.raw(&format!("TITLE:{}", v(&title)));
    }
    // A chat address (PidLidInstantMessagingAddress): a URI where it
    // names its scheme (`sip:…`), else an address taken as SIP's.
    let chat = p.text(address(0x8062)).trim().to_owned();
    if !chat.is_empty() && !chat.contains(char::is_whitespace) {
        let uri = if chat.contains(':') {
            chat
        } else {
            format!("sip:{chat}")
        };
        lines.raw(&format!("IMPP:{}", v(&uri)));
    }
    // Addresses: work (the standard business address, else the named
    // one), home, other.
    let work = [0x3A29, 0x3A27, 0x3A28, 0x3A2A, 0x3A26].map(&s);
    let work_named =
        [0x8045, 0x8046, 0x8047, 0x8048, 0x8049].map(|n| p.text(address(n)).trim().to_owned());
    let home = [0x3A5D, 0x3A59, 0x3A5C, 0x3A5B, 0x3A5A].map(&s);
    let other = [0x3A63, 0x3A5F, 0x3A62, 0x3A61, 0x3A60].map(&s);
    let work = if work.iter().all(String::is_empty) {
        work_named
    } else {
        work
    };
    for (kind, parts) in [("WORK", work), ("HOME", home), ("OTHER", other)] {
        if parts.iter().all(String::is_empty) {
            continue;
        }
        let [street, city, region, postal, country] = parts;
        let kind = if kind == "OTHER" {
            String::new()
        } else {
            format!(";TYPE={kind}")
        };
        lines.raw(&format!(
            "ADR{kind}:;;{};{};{};{};{}",
            v(&street),
            v(&city),
            v(&region),
            v(&postal),
            v(&country)
        ));
    }
    if let Some(day) = p.time(Some(0x3A42)).map(nearest_date) {
        lines.raw(&format!("BDAY:{}", day.format("%Y-%m-%d")));
    }
    if let Some(day) = p.time(Some(0x3A41)).map(nearest_date) {
        lines.raw(&format!("ANNIVERSARY:{}", day.format("%Y-%m-%d")));
    }
    for url in [p.text(address(0x802B)), s(0x3A51), s(0x3A50)] {
        let url = url.trim();
        if !url.is_empty() {
            lines.raw(&format!("URL:{}", v(url)));
        }
    }
    let note = p.body();
    if !note.trim().is_empty() {
        lines.raw(&format!("NOTE:{}", v(&note)));
    }
    let categories = categories_of(p, named);
    if !categories.is_empty() {
        let list: Vec<String> = categories.iter().take(64).map(|c| v(c)).collect();
        lines.raw(&format!("CATEGORIES:{}", list.join(",")));
    }
    if let Some(photo) = photo.filter(|b| !b.is_empty() && b.len() <= MAX_PHOTO) {
        use base64::Engine as _;
        let kind = if photo.starts_with(b"\x89PNG") {
            "PNG"
        } else if photo.starts_with(b"GIF8") {
            "GIF"
        } else {
            "JPEG"
        };
        lines.raw(&format!(
            "PHOTO;ENCODING=b;TYPE={kind}:{}",
            base64::engine::general_purpose::STANDARD.encode(photo)
        ));
    }
    lines.raw("END:VCARD");
    let text = lines.into_string();
    // More than its frame: a name, a number, an address.
    (!shown.is_empty() || text.lines().count() > 5).then_some(text)
}

/// The display name and address a one-off entry id names ([MS-OXCDATA]
/// 2.2.5.1): a distribution list's member written as an address.
fn one_off(entry: &[u8]) -> Option<(String, String)> {
    const ONE_OFF: [u8; 16] = [
        0x81, 0x2B, 0x1F, 0xA4, 0xBE, 0xA3, 0x10, 0x19, 0x9D, 0x6E, 0x00, 0xDD, 0x01, 0x0F, 0x54,
        0x02,
    ];
    let mut r = Reader::new(entry);
    r.skip(4)?;
    if r.bytes(16)? != ONE_OFF {
        return None;
    }
    r.skip(2)?;
    let flags = r.u16()?;
    let unicode = flags & 0x8000 != 0;
    let text = |r: &mut Reader| -> Option<String> {
        if unicode {
            let mut units = Vec::new();
            loop {
                let u = r.u16()?;
                if u == 0 || units.len() > 1024 {
                    break;
                }
                units.push(u);
            }
            Some(String::from_utf16_lossy(&units))
        } else {
            let mut bytes = Vec::new();
            loop {
                let b = *r.bytes(1)?.first()?;
                if b == 0 || bytes.len() > 1024 {
                    break;
                }
                bytes.push(b);
            }
            Some(ansi(&bytes))
        }
    };
    let name = text(&mut r)?;
    let kind = text(&mut r)?;
    let email = text(&mut r)?;
    (kind.eq_ignore_ascii_case("SMTP") && email.contains('@')).then_some((name, email))
}

/// A distribution list (`IPM.DistList`) as a group card of its members'
/// addresses (those written as addresses; members that are contacts of
/// the file are named by their one-off entries too).
pub(super) fn distribution_list(p: &ItemProps, named: &Named) -> Option<Card> {
    first_card(&distribution_list_text(p, named)?)
}

/// `distribution_list` as a vCard.
fn distribution_list_text(p: &ItemProps, named: &Named) -> Option<String> {
    let address = |n| named.id(PSETID_ADDRESS, n);
    let name = p.text(Some(0x3001));
    let name = if name.trim().is_empty() {
        p.text(address(0x8053))
    } else {
        name
    };
    let mut members: Vec<(String, String)> = Vec::new();
    for entry in p
        .binaries(address(0x8054))
        .into_iter()
        .chain(p.binaries(address(0x8055)))
        .take(5_000)
    {
        if let Some((n, e)) = one_off(entry)
            && !members.iter().any(|(_, m)| m.eq_ignore_ascii_case(&e))
        {
            members.push((n, e));
        }
    }
    if members.is_empty() || name.trim().is_empty() {
        return None;
    }
    let mut lines = Lines::new();
    lines.raw("BEGIN:VCARD");
    lines.raw("VERSION:4.0");
    lines.raw("KIND:group");
    lines.raw(&format!("FN:{}", v(&name)));
    for (_, email) in &members {
        lines.raw(&format!("MEMBER:mailto:{}", email.trim()));
    }
    let note = p.body();
    if !note.trim().is_empty() {
        lines.raw(&format!("NOTE:{}", v(&note)));
    }
    lines.raw("END:VCARD");
    Some(lines.into_string())
}

/// The kind of item a message class is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Appointment,
    Task,
    Contact,
    DistList,
    Other,
}

pub(super) fn kind_of(class: &str) -> Kind {
    let class = class.to_ascii_lowercase();
    if class.starts_with("ipm.appointment") {
        Kind::Appointment
    } else if class.starts_with("ipm.task") && !class.starts_with("ipm.taskrequest") {
        Kind::Task
    } else if class.starts_with("ipm.contact") {
        Kind::Contact
    } else if class.starts_with("ipm.distlist") {
        Kind::DistList
    } else {
        Kind::Other
    }
}

/// The calendar (appointments) or task list in a PST folder, as one
/// VCALENDAR; with how many items were left out (unreadable, or past
/// `ical_text::MOST_CALENDAR`).
pub(super) fn read_calendar(opened: &Opened, folder: &dyn PstFolder) -> Result<(String, usize)> {
    let store = opened.store();
    let named = Named::read(&store);
    let wanted = named.wanted();
    let mut body = Lines::new();
    let mut left_out = 0;
    let Some(contents) = folder.contents_table() else {
        return Ok((ical_text::calendar(""), 0));
    };
    for row in contents.rows_matrix().take(MAX_ITEMS) {
        let node = NodeId::from(u32::from(row.id()));
        let Ok(entry) = store.properties().make_entry_id(node) else {
            left_out += 1;
            continue;
        };
        let Ok(item) = opened.item(&entry, &wanted, Attached::Nothing) else {
            left_out += 1;
            continue;
        };
        let lines = match kind_of(&item.props.text(Some(0x001A))) {
            Kind::Appointment if changes_texts(&item.props, &named) => {
                let exceptions = opened
                    .item(&entry, &wanted, Attached::Exceptions)
                    .map(|i| i.exceptions)
                    .unwrap_or_default();
                appointment(&item.props, &item.recipients, &exceptions, &named)
            }
            Kind::Appointment => appointment(&item.props, &item.recipients, &[], &named),
            Kind::Task => task(&item.props, &named),
            _ => continue,
        };
        match lines {
            Some(lines) if body.len() + lines.len() <= ical_text::MOST_CALENDAR => {
                body.append(lines)
            }
            _ => left_out += 1,
        }
    }
    Ok((ical_text::calendar(&body.into_string()), left_out))
}

/// Whether item `entry` says it has a contact picture (PidLidHasPicture),
/// read alone: its attachments are read only then.
fn item_has_picture(opened: &Opened, entry: &EntryId, id: Option<u16>) -> bool {
    let Some(id) = id else { return false };
    opened
        .item(entry, &[0x001A, id], Attached::Nothing)
        .is_ok_and(|i| i.props.flag(Some(id)))
}

/// The contacts and distribution lists in a PST folder.
pub(super) fn read_contacts(opened: &Opened, folder: &dyn PstFolder) -> Result<Vec<Card>> {
    let store = opened.store();
    let named = Named::read(&store);
    let wanted = named.wanted();
    let mut cards = Vec::new();
    let Some(contents) = folder.contents_table() else {
        return Ok(cards);
    };
    let has_picture = named.id(PSETID_ADDRESS, 0x8015);
    // Pictures, a megabyte at most each, up to this much in all.
    let mut pictures_left = ical_text::MOST_CALENDAR;
    for row in contents.rows_matrix().take(MAX_ITEMS) {
        let node = NodeId::from(u32::from(row.id()));
        let Ok(entry) = store.properties().make_entry_id(node) else {
            continue;
        };
        let picture = pictures_left > 0 && item_has_picture(opened, &entry, has_picture);
        let attached = if picture {
            Attached::Photo
        } else {
            Attached::Nothing
        };
        let Ok(item) = opened.item(&entry, &wanted, attached) else {
            continue;
        };
        let card = match kind_of(&item.props.text(Some(0x001A))) {
            Kind::Contact => {
                let photo = item.photo.clone();
                pictures_left = pictures_left.saturating_sub(photo.as_ref().map_or(0, Vec::len));
                contact(&item.props, &named, photo.as_deref())
            }
            Kind::DistList => distribution_list(&item.props, &named),
            _ => None,
        };
        cards.extend(card);
    }
    Ok(cards)
}

#[cfg(test)]
#[path = "outlook_items_tests.rs"]
mod tests;
