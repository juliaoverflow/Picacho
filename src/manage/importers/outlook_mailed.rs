//! Outlook items that come by mail in winmail.dat (`sync::mime::tnef_items`):
//! a meeting's request, answer or cancellation as an iTIP message (RFC
//! 5546), and an appointment, task, contact or distribution list attached
//! as a file, as iCalendar and vCard. MS-OXCICAL says which property is
//! which; the items themselves are written as those of a PST file are.
use super::*;

/// What a property is called in the item it came in.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    Id(u16),
    /// The property set's GUID, as it's written, and a number or a name.
    Number([u8; 16], u32),
    Name([u8; 16], String),
}
pub(crate) use super::Value;

/// An item's properties, recipients and what is read of its attachments.
#[derive(Default)]
pub(crate) struct Item {
    pub(crate) props: Vec<(Key, Value)>,
    pub(crate) recipients: Vec<MapiProps>,
    /// A repeating appointment's changed occurrences.
    pub(crate) exceptions: Vec<Vec<(Key, Value)>>,
    pub(crate) photo: Option<Vec<u8>>,
}

/// Someone's name and address.
pub(crate) type Person = (String, String);

/// What the mail carrying a meeting's message says, which its properties
/// don't override (MS-OXTNEF §2.1.3.5.2).
#[derive(Clone, Debug, Default)]
pub(crate) struct Envelope {
    pub(crate) from: Option<Person>,
    pub(crate) to: Vec<Person>,
    pub(crate) cc: Vec<Person>,
    pub(crate) subject: String,
    pub(crate) body: String,
}

impl Envelope {
    /// That of a message kept as MAPI properties.
    pub(crate) fn of(props: &MapiProps, recipients: &[MapiProps]) -> Self {
        let text = |id: u16| props.strings.get(&id).cloned().unwrap_or_default();
        let from = [
            (0x0042, 0x5D02),
            (0x0042, 0x0065),
            (0x0C1A, 0x5D01),
            (0x0C1A, 0x0C1F),
        ]
        .into_iter()
        .map(|(name, email)| (text(name), text(email).trim().to_owned()))
        .find(|(_, email)| email.contains('@'));
        let people = |wanted: fn(u64) -> bool| {
            recipients
                .iter()
                .filter(|r| wanted(r.fixed.get(&0x0C15).copied().unwrap_or(1)))
                .filter_map(|r| {
                    let name = r.strings.get(&0x3001).cloned().unwrap_or_default();
                    Some((name, recipient_address(r)?))
                })
                .collect()
        };
        Self {
            from,
            to: people(|kind| kind == 1),
            cc: people(|kind| kind == 2),
            subject: text(0x0037),
            body: String::new(),
        }
    }
}

const PSETID_GUIDS: [Guid; 7] = [
    PSETID_APPOINTMENT,
    PSETID_TASK,
    PSETID_ADDRESS,
    PSETID_COMMON,
    PSETID_MEETING,
    PS_MAPI,
    PS_PUBLIC_STRINGS,
];

fn guid(b: &[u8; 16]) -> Guid {
    let [a, b1, c, d, e, f, g, h, rest @ ..] = *b;
    (
        u32::from_le_bytes([a, b1, c, d]),
        u16::from_le_bytes([e, f]),
        u16::from_le_bytes([g, h]),
        rest,
    )
}

impl Named {
    /// The property ID for `key`, given the first time it's asked for.
    fn place(&mut self, key: Key) -> Option<u16> {
        let next = 0x8000 + self.numbers.len() + self.names.len();
        let next = u16::try_from(next).ok();
        match key {
            Key::Id(id) => Some(id),
            Key::Number(set, number) => {
                let set = guid(&set);
                if !PSETID_GUIDS.contains(&set) {
                    return None;
                }
                Some(*self.numbers.entry((set, number)).or_insert(next?))
            }
            Key::Name(set, name) => {
                let set = guid(&set);
                if set != PS_PUBLIC_STRINGS {
                    return None;
                }
                Some(*self.names.entry((set, name)).or_insert(next?))
            }
        }
    }
    fn read_props(&mut self, props: Vec<(Key, Value)>) -> ItemProps {
        ItemProps(
            props
                .into_iter()
                .filter_map(|(key, value)| Some((self.place(key)?, value)))
                .collect(),
        )
    }
    /// Sets property `number` of `set`.
    fn set(&mut self, p: &mut ItemProps, set: Guid, number: u32, value: Value) {
        let next = 0x8000 + self.numbers.len() + self.names.len();
        if let Ok(next) = u16::try_from(next) {
            let id = *self.numbers.entry((set, number)).or_insert(next);
            p.0.insert(id, value);
        }
    }
}

/// What a file made of an item is.
pub(crate) struct ItemFile {
    /// The item's name for itself.
    pub(crate) name: String,
    pub(crate) extension: &'static str,
    pub(crate) mime: &'static str,
    pub(crate) text: String,
}

/// An appointment, task, contact or distribution list (by its `class`) as
/// a file; `None` for anything else, or one with nothing to say.
pub(crate) fn file(item: Item, class: &str) -> Option<ItemFile> {
    let mut named = Named::default();
    let mut p = named.read_props(item.props);
    p.0.insert(0x001A, Value::Text(class.to_owned()));
    // The same file each time it's made, not of the time that is.
    if p.time(Some(0x3008)).is_none() && p.time(Some(0x3007)).is_none() {
        p.0.insert(0x3008, time_value(chrono::DateTime::UNIX_EPOCH.naive_utc()));
    }
    let name = p.text(Some(0x0037));
    let calendar = |lines: Lines| {
        let text = crate::sync::ical::with_timezones(&ical_text::calendar(&lines.into_string()));
        with_method(&text, "PUBLISH")
    };
    let (extension, mime, text) = match kind_of(class) {
        Kind::Appointment => {
            if repeats_unsaid(&p, &named) {
                return None;
            }
            let exceptions: Vec<ItemProps> = item
                .exceptions
                .into_iter()
                .take(MAX_EXCEPTIONS)
                .map(|e| named.read_props(e))
                .collect();
            let lines = appointment(&p, &item.recipients, &exceptions, &named)?;
            (".ics", "text/calendar", calendar(lines))
        }
        Kind::Task => {
            let text = calendar(task(&p, &named)?);
            (".ics", "text/calendar", with_task_id(text, &p, &named))
        }
        Kind::Contact => {
            let text = contact_text(&p, &named, item.photo.as_deref())?;
            (".vcf", "text/vcard", text)
        }
        Kind::DistList => (".vcf", "text/vcard", distribution_list_text(&p, &named)?),
        Kind::Other => return None,
    };
    let name = match kind_of(class) {
        Kind::Contact | Kind::DistList if !p.text(Some(0x3001)).trim().is_empty() => {
            p.text(Some(0x3001))
        }
        _ => name,
    };
    Some(ItemFile {
        name,
        extension,
        mime,
        text,
    })
}

/// A task's UID from PidLidTaskGlobalId, which stays the same in every copy
/// and update of it (MS-OXOTASK §2.2.2.2.32).
fn with_task_id(text: String, p: &ItemProps, named: &Named) -> String {
    let id = p
        .binary(named.id(PSETID_COMMON, 0x8519))
        .filter(|id| id.len() == 16 && id.iter().any(|&b| b != 0));
    let (Some(id), Some(start)) = (id, text.find("\r\nUID:")) else {
        return text;
    };
    let start = start + "\r\nUID:".len();
    let end = text[start..].find("\r\n").map_or(text.len(), |n| start + n);
    let hex: String = id.iter().map(|b| format!("{b:02x}")).collect();
    format!("{}{hex}{}", &text[..start], &text[end..])
}

/// Whether a meeting repeats in a way only the oldest properties say
/// (PidLidTimeZone and the like, MS-OXOCAL §2.2.5.6), which aren't read:
/// shown as happening once, it would be wrong.
fn repeats_unsaid(p: &ItemProps, named: &Named) -> bool {
    let meeting = |n| named.id(PSETID_MEETING, n);
    let recurring = p.flag(meeting(0x0005)) || p.flag(named.id(PSETID_APPOINTMENT, 0x8223));
    let pattern = p
        .binary(named.id(PSETID_APPOINTMENT, 0x8216))
        .and_then(|data| Pattern::read(data, true));
    recurring && !p.flag(meeting(0x000A)) && pattern.is_none_or(|p| !p.gregorian())
}

/// A meeting's request, answer, proposal or cancellation, by its `class`,
/// as an iTIP message; an appointment or task sent as the message itself,
/// as one published. `None` for any other message, and for one that
/// doesn't say enough to act on.
pub(crate) fn scheduling(item: Item, class: &str, mail: &Envelope) -> Option<String> {
    let lower = class.to_ascii_lowercase();
    let response = |tail: &str| lower.starts_with(&format!("ipm.schedule.meeting.resp.{tail}"));
    let (mut method, answer) = if lower.starts_with("ipm.schedule.meeting.request") {
        ("REQUEST", None)
    } else if lower.starts_with("ipm.schedule.meeting.canceled") {
        ("CANCEL", None)
    } else if response("pos") {
        ("REPLY", Some(3u64))
    } else if response("neg") {
        ("REPLY", Some(4))
    } else if response("tent") {
        ("REPLY", Some(2))
    } else if matches!(kind_of(class), Kind::Appointment | Kind::Task) {
        return file(item, class).map(|f| f.text);
    } else {
        return None;
    };
    let mut named = Named::default();
    let mut p = named.read_props(item.props);
    if repeats_unsaid(&p, &named) {
        return None;
    }
    let goid = |named: &Named, number| {
        p.binary(named.id(PSETID_MEETING, number))
            .filter(|g| g.len() >= 40)
            .map(<[u8]>::to_vec)
    };
    let id = goid(&named, 0x0003).or_else(|| goid(&named, 0x0023));
    let Some(id) = id else {
        // Nothing to tell the meeting by: it can be read, not answered.
        if method != "REQUEST" {
            return None;
        }
        method = "PUBLISH";
        return publish(p, named, mail, method);
    };
    let occurrence = p.flag(named.id(PSETID_MEETING, 0x000A)) || id[16..20].iter().any(|&b| b != 0);
    let replaced = p.time(named.id(PSETID_APPOINTMENT, 0x8228));
    // One occurrence must say which: it isn't to change the whole series.
    if occurrence && replaced.is_none() {
        return None;
    }
    if occurrence && let Some(at) = named.id(PSETID_APPOINTMENT, 0x8216) {
        p.0.remove(&at);
    }
    let counter = answer.is_some() && p.flag(named.id(PSETID_APPOINTMENT, 0x8257));
    let mut extra = Lines::new();
    if counter {
        method = "COUNTER";
        let time = |number| p.time(named.id(PSETID_APPOINTMENT, number));
        let (from, to) = (time(0x8250)?, time(0x8251)?);
        for (name, number) in [("ORIGINALSTART", 0x820D), ("ORIGINALEND", 0x820E)] {
            if let Some(at) = time(number) {
                extra.raw(&format!("X-MS-OLK-{name}:{}", ical_text::utc(at)));
            }
        }
        for (number, at) in [(0x820D, from), (0x820E, to)] {
            named.set(&mut p, PSETID_APPOINTMENT, number, time_value(at));
        }
    }
    let (organizer, attendees) = match answer {
        None => (mail.from.clone()?, None),
        Some(status) => (
            mail.to.first().cloned().unwrap_or_default(),
            Some((mail.from.clone()?, status)),
        ),
    };
    let recipients = match attendees {
        Some((who, status)) => vec![recipient(&who, 1, status)],
        None => std::iter::once(recipient(&organizer, 1, 0))
            .chain(mail.to.iter().map(|who| recipient(who, 1, 0)))
            .chain(mail.cc.iter().map(|who| recipient(who, 2, 0)))
            .collect(),
    };
    settle(&mut p, &mut named, mail, &organizer, answer.is_some());
    if let Some(at) = replaced.filter(|_| occurrence) {
        let start = p.time(named.id(PSETID_APPOINTMENT, 0x820D)).unwrap_or(at);
        let zone = zone_of(&p, &named, start, None);
        if p.flag(named.id(PSETID_APPOINTMENT, 0x8215)) {
            let day = zone.map_or_else(|| nearest_date(at), |z| z.local(at).date());
            extra.raw(&format!(
                "RECURRENCE-ID;VALUE=DATE:{}",
                ical_text::date(day)
            ));
        } else {
            let zone = zone.unwrap_or(Zone::Utc);
            extra.raw(&zone.line("RECURRENCE-ID", zone.local(at)));
        }
    }
    if method == "CANCEL" {
        extra.raw("STATUS:CANCELLED");
    }
    if answer.is_some() {
        extra.text("COMMENT", &mail.body);
    }
    let exceptions: Vec<ItemProps> = item
        .exceptions
        .into_iter()
        .take(MAX_EXCEPTIONS)
        .map(|e| named.read_props(e))
        .collect();
    let event = appointment(&p, &recipients, &exceptions, &named)?.into_string();
    let event = event.replacen(
        "BEGIN:VEVENT\r\n",
        &format!("BEGIN:VEVENT\r\n{}", extra.into_string()),
        1,
    );
    Some(with_method(
        &crate::sync::ical::with_timezones(&ical_text::calendar(&event)),
        method,
    ))
}

/// A request that can't be told apart, as an event to look at.
fn publish(mut p: ItemProps, mut named: Named, mail: &Envelope, method: &str) -> Option<String> {
    let organizer = mail.from.clone().unwrap_or_default();
    settle(&mut p, &mut named, mail, &organizer, false);
    let event = appointment(&p, &[], &[], &named)?;
    Some(with_method(
        &crate::sync::ical::with_timezones(&ical_text::calendar(&event.into_string())),
        method,
    ))
}

fn with_method(calendar: &str, method: &str) -> String {
    calendar.replacen(
        "VERSION:2.0\r\n",
        &format!("VERSION:2.0\r\nMETHOD:{method}\r\n"),
        1,
    )
}

fn recipient((name, email): &Person, kind: u64, status: u64) -> MapiProps {
    MapiProps {
        strings: HashMap::from([(0x39FE, email.clone()), (0x3001, name.clone())]),
        fixed: HashMap::from([(0x0C15, kind), (0x5FFF, status)]),
        ..MapiProps::default()
    }
}

fn time_value(at: NaiveDateTime) -> Value {
    let base = NaiveDate::from_ymd_opt(1601, 1, 1)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .unwrap_or_default();
    Value::Time(
        (at - base)
            .num_microseconds()
            .unwrap_or_default()
            .saturating_mul(10),
    )
}

/// Puts what a meeting's message says differently from an appointment, and
/// what its mail says better, where `appointment` looks for it.
fn settle(
    p: &mut ItemProps,
    named: &mut Named,
    mail: &Envelope,
    (name, email): &Person,
    answers: bool,
) {
    p.0.insert(0x5D02, Value::Text(email.clone()));
    p.0.insert(0x0042, Value::Text(name.clone()));
    if !mail.subject.trim().is_empty() {
        p.0.insert(0x0037, Value::Text(mail.subject.clone()));
    }
    // The text of an answer is its writer's comment, not the meeting's.
    if answers {
        for id in [0x1000, 0x1009, 0x1013] {
            p.0.remove(&id);
        }
    } else if p.body().trim().is_empty() {
        p.0.insert(0x1000, Value::Text(mail.body.clone()));
    }
    // DTSTAMP (MS-OXCICAL §2.1.3.1.1.20.9).
    let changed = named.id(PSETID_MEETING, if answers { 0x0001 } else { 0x001A });
    if let Some(at) = p.time(changed) {
        p.0.insert(0x3008, time_value(at));
    }
    p.0.remove(&0x3007);
    if p.int(named.id(PSETID_APPOINTMENT, 0x8201)).is_none() {
        named.set(p, PSETID_APPOINTMENT, 0x8201, Value::Int(0));
    }
    if p.text(named.id(PSETID_APPOINTMENT, 0x8208))
        .trim()
        .is_empty()
    {
        let place = p.text(named.id(PSETID_MEETING, 0x0002));
        named.set(p, PSETID_APPOINTMENT, 0x8208, Value::Text(place));
    }
    // A request is tentative until it's answered: what the organizer meant
    // is in PidLidIntendedBusyStatus (MS-OXOCAL §2.2.6.4). No STATUS is
    // written for it (MS-OXCICAL §2.1.3.1.1.20.23).
    let intended = p
        .int(named.id(PSETID_APPOINTMENT, 0x8224))
        .filter(|b| (0..=4).contains(b));
    let busy = intended
        .or_else(|| p.int(named.id(PSETID_APPOINTMENT, 0x8205)))
        .map_or(2, |b| if b == 1 { 2 } else { b });
    named.set(p, PSETID_APPOINTMENT, 0x8205, Value::Int(busy));
    if answers {
        named.set(p, PSETID_COMMON, 0x8503, Value::Int(0));
    }
}
