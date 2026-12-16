//! Address books in other files than vCard: CSV (the columns Google
//! Contacts, Outlook and Thunderbird write, and Google's, which Picacho
//! writes) and LDIF (RFC 2849, as Thunderbird and LDAP directories write
//! it).
//!
//! What they hold is written into a vCard and read by `parse_vcards`, so
//! a card from any of them is the same as one from a vCard file: its name's
//! parts are kept (N), and its UID is made from its addresses the same way.
use super::{
    Card, components, escape, fold, parse_vcards, property, split_content, unescape, unfold,
    vcard_text,
};
use std::collections::HashMap;

/// What an address book file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    VCard,
    /// vCard 2.1, written for devices that read nothing newer; read as any
    /// vCard file is.
    VCard21,
    Csv,
    Ldif,
}

impl Format {
    /// By the file's name: `.csv`, `.ldif` (or `.ldi`), `.vcf` (or
    /// `.vcard`); `None` for any other.
    pub fn of_path(path: &std::path::Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "csv" | "tsv" => Some(Self::Csv),
            "ldif" | "ldi" => Some(Self::Ldif),
            "vcf" | "vcard" => Some(Self::VCard),
            _ => None,
        }
    }

    /// By what the text starts with: a vCard begins `BEGIN:VCARD`, LDIF
    /// with `dn:` or `version:` (after comments); anything else is read
    /// as CSV.
    pub fn sniff(text: &str) -> Self {
        let first = text
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#'))
            .unwrap_or("")
            .to_ascii_lowercase();
        if first.starts_with("begin:vcard") {
            Self::VCard
        } else if first.starts_with("dn:") || first.starts_with("version:") {
            Self::Ldif
        } else {
            Self::Csv
        }
    }
}

/// A file's bytes as text: UTF-8 (a byte order mark left out), UTF-16
/// with its byte order mark, else Windows-1252, which Outlook writes its
/// CSV in.
pub fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(b"\xEF\xBB\xBF") {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if bytes.starts_with(b"\xFF\xFE") {
        return encoding_rs::UTF_16LE.decode(bytes).0.into_owned();
    }
    if bytes.starts_with(b"\xFE\xFF") {
        return encoding_rs::UTF_16BE.decode(bytes).0.into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    }
}

/// Every card in a file's bytes, read as `format`: vCard values in the
/// CHARSET each names (`parse_vcard_bytes`), the others as `decode` reads
/// the file.
pub fn parse_bytes(bytes: &[u8], format: Format) -> Vec<Card> {
    match format {
        Format::VCard | Format::VCard21 => super::parse_vcard_bytes(bytes),
        _ => parse(&decode(bytes), format),
    }
}

/// A file's format by its name, else by how its first bytes read
/// (`Format::sniff`).
pub fn format_of(path: &std::path::Path, bytes: &[u8]) -> Format {
    Format::of_path(path).unwrap_or_else(|| Format::sniff(&decode(&bytes[..bytes.len().min(4096)])))
}

/// Every card in `text`, read as `format`.
pub fn parse(text: &str, format: Format) -> Vec<Card> {
    match format {
        Format::VCard | Format::VCard21 => parse_vcards(text),
        Format::Csv => parse_csv(text),
        Format::Ldif => parse_ldif(text),
    }
}

/// `cards` written as `format`.
pub fn write(cards: &[Card], format: Format) -> String {
    match format {
        Format::VCard => super::write_vcards(cards),
        Format::VCard21 => super::write_vcards21(cards),
        Format::Csv => write_csv(cards),
        Format::Ldif => write_ldif(cards),
    }
}

/// An address's parts, as vCard's ADR has them.
#[derive(Clone, Debug, Default, PartialEq)]
struct Address {
    kind: String,
    po_box: String,
    street: Vec<String>,
    city: String,
    region: String,
    code: String,
    country: String,
    /// Written out whole, where the file has it so (Google's Formatted,
    /// LDAP's postalAddress).
    formatted: String,
}

impl Address {
    fn is_empty(&self) -> bool {
        self.po_box.is_empty()
            && self.street.iter().all(|s| s.is_empty())
            && self.city.is_empty()
            && self.region.is_empty()
            && self.code.is_empty()
            && self.country.is_empty()
            && self.formatted.is_empty()
    }
}

/// One person (or group) as read from a row or an entry, before it is a
/// card.
#[derive(Clone, Debug, Default)]
struct Person {
    name: String,
    given: String,
    middle: String,
    family: String,
    prefix: String,
    suffix: String,
    nicknames: Vec<String>,
    emails: Vec<String>,
    /// (TYPE, number).
    phones: Vec<(String, String)>,
    org: String,
    department: String,
    title: String,
    notes: Vec<String>,
    birthday: String,
    birth_parts: (String, String, String),
    anniversary: String,
    urls: Vec<String>,
    addresses: Vec<Address>,
    uid: String,
    group: bool,
    /// A group's members, by an address of theirs.
    member_emails: Vec<String>,
}

impl Person {
    /// The person as a vCard 3.0. Groups name their members by UID, which
    /// `uids` (by lowercase address) gives.
    fn vcard(&self, uids: &HashMap<String, String>) -> String {
        let mut lines = vec!["BEGIN:VCARD".to_owned(), "VERSION:3.0".to_owned()];
        let structured = [&self.given, &self.middle, &self.family]
            .into_iter()
            .filter(|p| !p.trim().is_empty())
            .map(|p| p.trim())
            .collect::<Vec<_>>()
            .join(" ");
        let first_email = self.emails.first().map(|e| e.trim()).unwrap_or("");
        let name = [
            self.name.trim(),
            structured.as_str(),
            self.org.trim(),
            first_email,
        ]
        .into_iter()
        .find(|n| !n.is_empty())
        .unwrap_or("")
        .to_owned();
        lines.push(format!("FN:{}", escape(&name)));
        if !self.group {
            lines.push(format!(
                "N:{};{};{};{};{}",
                escape(self.family.trim()),
                escape(self.given.trim()),
                escape(self.middle.trim()),
                escape(self.prefix.trim()),
                escape(self.suffix.trim())
            ));
        }
        if self.group {
            lines.push("X-ADDRESSBOOKSERVER-KIND:group".to_owned());
            let mut seen = Vec::new();
            for email in &self.member_emails {
                if let Some(uid) = uids.get(&email.to_lowercase())
                    && !seen.contains(uid)
                {
                    lines.push(format!("X-ADDRESSBOOKSERVER-MEMBER:urn:uuid:{uid}"));
                    seen.push(uid.clone());
                }
            }
        }
        let nicknames: Vec<String> = self
            .nicknames
            .iter()
            .map(|n| n.trim())
            .filter(|n| !n.is_empty())
            .map(escape)
            .collect();
        if !nicknames.is_empty() {
            lines.push(format!("NICKNAME:{}", nicknames.join(",")));
        }
        let mut emails: Vec<&str> = Vec::new();
        for email in &self.emails {
            let email = email.trim().trim_start_matches("mailto:");
            if !email.is_empty() && !emails.iter().any(|e| e.eq_ignore_ascii_case(email)) {
                emails.push(email);
            }
        }
        for (i, email) in emails.iter().enumerate() {
            let pref = if i == 0 {
                ";TYPE=INTERNET,PREF"
            } else {
                ";TYPE=INTERNET"
            };
            lines.push(format!("EMAIL{pref}:{}", escape(email)));
        }
        let mut phones: Vec<&str> = Vec::new();
        for (kind, phone) in &self.phones {
            let phone = phone.trim();
            if phone.is_empty() || phones.contains(&phone) {
                continue;
            }
            phones.push(phone);
            let kind = if kind.is_empty() {
                String::new()
            } else {
                format!(";TYPE={}", kind.to_ascii_uppercase())
            };
            lines.push(format!("TEL{kind}:{}", escape(phone)));
        }
        if !self.org.trim().is_empty() || !self.department.trim().is_empty() {
            let dept = self.department.trim();
            lines.push(if dept.is_empty() {
                format!("ORG:{}", escape(self.org.trim()))
            } else {
                format!("ORG:{};{}", escape(self.org.trim()), escape(dept))
            });
        }
        if !self.title.trim().is_empty() {
            lines.push(format!("TITLE:{}", escape(self.title.trim())));
        }
        for a in self.addresses.iter().filter(|a| !a.is_empty()) {
            let kind = if a.kind.is_empty() {
                String::new()
            } else {
                format!(";TYPE={}", a.kind.to_ascii_uppercase())
            };
            let street = a
                .street
                .iter()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
            let parts_empty = street.is_empty()
                && a.po_box.is_empty()
                && a.city.is_empty()
                && a.region.is_empty()
                && a.code.is_empty()
                && a.country.is_empty();
            if parts_empty {
                // Written out whole: the street, one line.
                let line = a
                    .formatted
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ");
                lines.push(format!("ADR{kind}:;;{};;;;", escape(&line)));
            } else {
                lines.push(format!(
                    "ADR{kind}:{};;{};{};{};{};{}",
                    escape(a.po_box.trim()),
                    escape(&street),
                    escape(a.city.trim()),
                    escape(a.region.trim()),
                    escape(a.code.trim()),
                    escape(a.country.trim())
                ));
            }
        }
        let birthday = if self.birthday.trim().is_empty() {
            let (y, m, d) = &self.birth_parts;
            match (m.trim().parse::<u32>(), d.trim().parse::<u32>()) {
                (Ok(m), Ok(d)) if (1..=12).contains(&m) && (1..=31).contains(&d) => {
                    match y.trim().parse::<u32>() {
                        Ok(y) if y > 0 => format!("{y:04}-{m:02}-{d:02}"),
                        _ => format!("--{m:02}-{d:02}"),
                    }
                }
                _ => String::new(),
            }
        } else {
            normalize_date(&self.birthday)
        };
        if !birthday.is_empty() {
            lines.push(format!("BDAY:{birthday}"));
        }
        let anniversary = normalize_date(&self.anniversary);
        if !anniversary.is_empty() {
            lines.push(format!("X-ANNIVERSARY:{anniversary}"));
        }
        let mut urls: Vec<&str> = Vec::new();
        for url in &self.urls {
            let url = url.trim();
            if !url.is_empty() && !urls.contains(&url) {
                urls.push(url);
                lines.push(format!("URL:{}", escape(url)));
            }
        }
        let note = self
            .notes
            .iter()
            .map(|n| n.trim())
            .filter(|n| !n.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n");
        if !note.is_empty() {
            lines.push(format!("NOTE:{}", escape(&note)));
        }
        if !self.uid.trim().is_empty() {
            lines.push(format!("UID:{}", escape(self.uid.trim())));
        }
        lines.push("END:VCARD".to_owned());
        lines.iter().map(|l| fold(l)).collect()
    }

    fn is_empty(&self) -> bool {
        self.name.trim().is_empty()
            && self.given.trim().is_empty()
            && self.family.trim().is_empty()
            && self.emails.iter().all(|e| e.trim().is_empty())
            && self.phones.iter().all(|(_, p)| p.trim().is_empty())
            && self.org.trim().is_empty()
    }
}

/// People and then groups as cards: groups name their members by the UIDs
/// the people were given.
fn cards_of(people: Vec<Person>) -> Vec<Card> {
    let (groups, people): (Vec<Person>, Vec<Person>) = people
        .into_iter()
        .filter(|p| p.group || !p.is_empty())
        .partition(|p| p.group);
    let none = HashMap::new();
    let text: String = people.iter().map(|p| p.vcard(&none)).collect();
    let mut cards = parse_vcards(&text);
    if groups.is_empty() {
        return cards;
    }
    let mut uids = HashMap::new();
    for card in &cards {
        for email in &card.emails {
            uids.entry(email.to_lowercase())
                .or_insert_with(|| card.uid.clone());
        }
    }
    let text: String = groups.iter().map(|g| g.vcard(&uids)).collect();
    cards.extend(parse_vcards(&text));
    cards
}

/// A date as vCard writes a birthday: `YYYY-MM-DD`, or `--MM-DD` without
/// a year. Reads ISO dates (`1990-01-31`, `19900131`, `--01-31`), Outlook's
/// US `1/31/1990`, and `31.01.1990`. Empty for none (Outlook's `0/0/00`) or
/// what can't be read.
fn normalize_date(text: &str) -> String {
    let t = text.trim().split(['T', ' ']).next().unwrap_or("").trim();
    if t.is_empty() {
        return String::new();
    }
    let ymd = |y: u32, m: u32, d: u32| {
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return String::new();
        }
        if y == 0 {
            format!("--{m:02}-{d:02}")
        } else {
            format!("{y:04}-{m:02}-{d:02}")
        }
    };
    if let Some(md) = t.strip_prefix("--") {
        let digits: String = md.chars().filter(char::is_ascii_digit).collect();
        if digits.len() == 4 {
            return ymd(
                0,
                digits[..2].parse().unwrap_or(0),
                digits[2..].parse().unwrap_or(0),
            );
        }
        return String::new();
    }
    let nums: Vec<&str> = t.split(['-', '/', '.']).collect();
    let n = |s: &str| s.trim().parse::<u32>().ok();
    match nums.as_slice() {
        [one] if one.len() == 8 && one.chars().all(|c| c.is_ascii_digit()) => ymd(
            n(&one[..4]).unwrap_or(0),
            n(&one[4..6]).unwrap_or(0),
            n(&one[6..]).unwrap_or(0),
        ),
        [y, m, d] if t.contains('-') && y.len() == 4 => match (n(y), n(m), n(d)) {
            (Some(y), Some(m), Some(d)) => ymd(y, m, d),
            _ => String::new(),
        },
        [a, b, y] => {
            let (Some(a), Some(b), Some(y)) = (n(a), n(b), n(y)) else {
                return String::new();
            };
            let y = match y {
                0 => return String::new(),
                1..=99 => {
                    if y > 30 {
                        1900 + y
                    } else {
                        2000 + y
                    }
                }
                y => y,
            };
            // Day first with dots (much of Europe), and where the first
            // number can't be a month; month first otherwise (US).
            if t.contains('.') || a > 12 {
                ymd(y, b, a)
            } else {
                ymd(y, a, b)
            }
        }
        _ => String::new(),
    }
}

// CSV.

/// The rows of a CSV file (RFC 4180): fields split at `delimiter` outside
/// double quotes, `""` a quote inside them, and line breaks inside quoted
/// fields kept.
fn csv_rows(text: &str, delimiter: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => quoted = true,
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                if row.iter().any(|f| !f.is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            c if c == delimiter => row.push(std::mem::take(&mut field)),
            c => field.push(c),
        }
    }
    row.push(field);
    if row.iter().any(|f| !f.is_empty()) {
        rows.push(row);
    }
    rows
}

/// The delimiter of a CSV file: whichever of `,` `;` and tab the header
/// line has most of outside quotes (`;` where the decimal mark is a comma).
fn delimiter_of(text: &str) -> char {
    let mut counts = [(',', 0usize), (';', 0), ('\t', 0)];
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '\n' if !quoted => break,
            c if !quoted => {
                if let Some(entry) = counts.iter_mut().find(|(d, _)| *d == c) {
                    entry.1 += 1;
                }
            }
            _ => {}
        }
    }
    counts
        .iter()
        .max_by_key(|(_, n)| *n)
        .filter(|(_, n)| *n > 0)
        .map_or(',', |(d, _)| *d)
}

/// Which part of an address a column holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddrPart {
    Formatted,
    PoBox,
    Street,
    City,
    Region,
    Code,
    Country,
}

/// What a CSV column holds, by its heading.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Column {
    Name,
    Given,
    Middle,
    Family,
    Prefix,
    Suffix,
    Nickname,
    Email,
    /// A phone number of this TYPE (or none).
    Phone(&'static str),
    Org,
    Department,
    /// A job title; `Title` alone is Outlook's name prefix where the file
    /// also has a Job Title (fixed in `columns`).
    Title,
    Note,
    Birthday,
    BirthYear,
    BirthMonth,
    BirthDay,
    Anniversary,
    Url,
    Uid,
    /// An address part, of the address named (its kind and number).
    Address(String, AddrPart),
    Ignore,
}

/// A heading's words: lowercase, digits and punctuation left out
/// (`E-mail 2 - Value` is `e mail value`), and the number it had.
fn heading_words(heading: &str) -> (String, String) {
    let lower = heading.trim().trim_start_matches('\u{feff}').to_lowercase();
    let number: String = lower.chars().filter(char::is_ascii_digit).collect();
    let words = lower
        .chars()
        .map(|c| if c.is_alphabetic() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (words, number)
}

fn column_of(heading: &str) -> Column {
    let (h, number) = heading_words(heading);
    let has = |w: &str| h.split(' ').any(|x| x == w);
    let phrase = |p: &str| h.contains(p);
    if h.is_empty()
        || has("type")
        || has("label")
        || phrase("display name") && (has("mail") || has("email"))
        || phrase("screen name")
        || phrase("file as")
        || phrase("group membership")
        || has("custom")
        || has("phonetic")
        || has("yomi")
    {
        return Column::Ignore;
    }
    match h.as_str() {
        "uid" => return Column::Uid,
        "name" | "display name" | "full name" | "formatted name" | "name value" => {
            return Column::Name;
        }
        "first name" | "given name" | "first" => return Column::Given,
        "middle name" | "additional name" | "middle" => return Column::Middle,
        "last name" | "family name" | "surname" | "last" => return Column::Family,
        "name prefix" | "prefix" => return Column::Prefix,
        "name suffix" | "suffix" => return Column::Suffix,
        "nickname" | "nick name" | "nickname value" => return Column::Nickname,
        "company" | "organization" | "organisation" | "organization name" | "org"
        | "organisation name" | "company name" => return Column::Org,
        "department" | "organization department" | "organisation department" => {
            return Column::Department;
        }
        "title" | "job title" | "organization title" | "organisation title" | "position"
        | "job" => return Column::Title,
        "notes" | "note" | "description" | "comments" => return Column::Note,
        "birthday" | "date of birth" | "birth date" | "birthdate" => return Column::Birthday,
        "birth year" | "birthyear" => return Column::BirthYear,
        "birth month" | "birthmonth" => return Column::BirthMonth,
        "birth day" => return Column::BirthDay,
        "anniversary" => return Column::Anniversary,
        _ => {}
    }
    if has("mail") || has("email") || phrase("e mail") {
        return Column::Email;
    }
    if has("fax") {
        return Column::Phone("fax");
    }
    if has("pager") {
        return Column::Phone("pager");
    }
    if has("mobile") || has("cell") || has("cellular") {
        return Column::Phone("cell");
    }
    if has("phone") || has("telephone") || has("tel") {
        let kind = if has("home") {
            "home"
        } else if has("business") || has("work") || has("company") {
            "work"
        } else {
            ""
        };
        return Column::Phone(kind);
    }
    if has("website") || phrase("web page") || phrase("web site") || has("url") || has("homepage") {
        return Column::Url;
    }
    let kind = ["home", "business", "work", "other"]
        .into_iter()
        .find(|k| h.starts_with(k))
        .unwrap_or("");
    let address = has("address") || !kind.is_empty();
    if !address {
        return Column::Ignore;
    }
    // Thunderbird's "Home Address 2" is a second street line of the same
    // address; Google's "Address 2 - City" a second address.
    let numbered = if kind.is_empty() {
        number
    } else {
        String::new()
    };
    let group = format!("{kind}{numbered}");
    let part = if has("formatted") {
        AddrPart::Formatted
    } else if phrase("po box") || has("pobox") {
        AddrPart::PoBox
    } else if has("city") || has("locality") || has("town") {
        AddrPart::City
    } else if has("country") {
        // Outlook's "Country/Region".
        AddrPart::Country
    } else if has("state") || has("region") || has("province") || has("county") {
        AddrPart::Region
    } else if has("zip") || has("zipcode") || has("postcode") || phrase("postal code") {
        AddrPart::Code
    } else if has("street") || has("extended") || h.ends_with("address") || phrase("address street")
    {
        AddrPart::Street
    } else if has("neighborhood") || has("neighbourhood") {
        return Column::Ignore;
    } else if h == "address" || h == "addresses" {
        AddrPart::Formatted
    } else {
        AddrPart::Street
    };
    Column::Address(group, part)
}

/// The columns of a CSV file's headings.
fn columns(headings: &[String]) -> Vec<Column> {
    let mut out: Vec<Column> = headings.iter().map(|h| column_of(h)).collect();
    // Outlook's "Title" is "Mr." beside its "Job Title".
    let job = headings.iter().any(|h| heading_words(h).0 == "job title");
    if job {
        for (heading, column) in headings.iter().zip(out.iter_mut()) {
            if heading_words(heading).0 == "title" {
                *column = Column::Prefix;
            }
        }
    }
    out
}

/// Every person in a CSV file of contacts, each row one.
pub fn parse_csv(text: &str) -> Vec<Card> {
    let text = text.trim_start_matches('\u{feff}');
    let mut rows = csv_rows(text, delimiter_of(text)).into_iter();
    let Some(headings) = rows.next() else {
        return Vec::new();
    };
    let columns = columns(&headings);
    let mut people = Vec::new();
    for row in rows {
        let mut p = Person::default();
        let mut addresses: Vec<(String, Address)> = Vec::new();
        for (column, value) in columns.iter().zip(row.iter()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            // Google's several values in one cell.
            let values = || {
                value
                    .split(":::")
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .map(str::to_owned)
            };
            match column {
                Column::Name => p.name = value.to_owned(),
                Column::Given => p.given = value.to_owned(),
                Column::Middle => p.middle = value.to_owned(),
                Column::Family => p.family = value.to_owned(),
                Column::Prefix => p.prefix = value.to_owned(),
                Column::Suffix => p.suffix = value.to_owned(),
                Column::Nickname => p.nicknames.extend(values()),
                Column::Email => p.emails.extend(values()),
                Column::Phone(kind) => p.phones.extend(values().map(|v| ((*kind).to_owned(), v))),
                Column::Org => p.org = value.to_owned(),
                Column::Department => p.department = value.to_owned(),
                Column::Title => p.title = value.to_owned(),
                Column::Note => p.notes.push(value.to_owned()),
                Column::Birthday => p.birthday = value.to_owned(),
                Column::BirthYear => p.birth_parts.0 = value.to_owned(),
                Column::BirthMonth => p.birth_parts.1 = value.to_owned(),
                Column::BirthDay => p.birth_parts.2 = value.to_owned(),
                Column::Anniversary => p.anniversary = value.to_owned(),
                Column::Url => p.urls.extend(values()),
                Column::Uid => p.uid = value.to_owned(),
                Column::Address(group, part) => {
                    let at = match addresses.iter().position(|(g, _)| g == group) {
                        Some(i) => i,
                        None => {
                            let kind = match group.trim_end_matches(|c: char| c.is_ascii_digit()) {
                                "business" | "work" => "work",
                                "home" => "home",
                                _ => "",
                            };
                            addresses.push((
                                group.clone(),
                                Address {
                                    kind: kind.to_owned(),
                                    ..Default::default()
                                },
                            ));
                            addresses.len() - 1
                        }
                    };
                    let a = &mut addresses[at].1;
                    match part {
                        AddrPart::Formatted => a.formatted = value.to_owned(),
                        AddrPart::PoBox => a.po_box = value.to_owned(),
                        AddrPart::Street => a.street.push(value.replace('\n', ", ")),
                        AddrPart::City => a.city = value.to_owned(),
                        AddrPart::Region => a.region = value.to_owned(),
                        AddrPart::Code => a.code = value.to_owned(),
                        AddrPart::Country => a.country = value.to_owned(),
                    }
                }
                Column::Ignore => {}
            }
        }
        p.addresses = addresses.into_iter().map(|(_, a)| a).collect();
        people.push(p);
    }
    cards_of(people)
}

/// A CSV field, quoted where it must be.
fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r', ';']) || value.starts_with(' ') || value.ends_with(' ')
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

/// A card's name parts from its vCard's N (family, given, additional,
/// prefix, suffix), where it has one.
fn name_parts(card: &Card) -> Option<[String; 5]> {
    for line in unfold(&vcard_text(card)) {
        let Some((head, value)) = split_content(&line) else {
            continue;
        };
        if property(head) == "N" {
            let parts: Vec<String> = components(value)
                .into_iter()
                .map(|p| unescape(p).trim().to_owned())
                .collect();
            let part = |i: usize| parts.get(i).cloned().unwrap_or_default();
            return Some([part(0), part(1), part(2), part(3), part(4)]);
        }
    }
    None
}

/// The people (not groups) of `cards` as CSV, in Google Contacts'
/// columns (which Outlook and Thunderbird read too), as many columns for
/// addresses, numbers, addresses and web pages as the card with most has,
/// and a UID column so reading the file back finds the same cards.
pub fn write_csv(cards: &[Card]) -> String {
    let people: Vec<&Card> = cards.iter().filter(|c| !c.group).collect();
    let most = |f: fn(&Card) -> usize| people.iter().map(|c| f(c)).max().unwrap_or(0).max(1);
    let emails = most(|c| c.emails.len());
    let phones = most(|c| c.phones.len());
    let addresses = most(|c| c.addresses.len());
    let urls = most(|c| c.urls.len());
    let mut headings: Vec<String> = [
        "Name",
        "Given Name",
        "Additional Name",
        "Family Name",
        "Name Prefix",
        "Name Suffix",
        "Nickname",
        "Birthday",
        "Notes",
        "Organization 1 - Name",
        "Organization 1 - Title",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    headings.extend((1..=emails).map(|i| format!("E-mail {i} - Value")));
    headings.extend((1..=phones).map(|i| format!("Phone {i} - Value")));
    headings.extend((1..=addresses).map(|i| format!("Address {i} - Formatted")));
    headings.extend((1..=urls).map(|i| format!("Website {i} - Value")));
    headings.push("UID".into());
    let mut out = headings
        .iter()
        .map(|h| csv_field(h))
        .collect::<Vec<_>>()
        .join(",");
    out.push_str("\r\n");
    for card in people {
        let [family, given, additional, prefix, suffix] = name_parts(card).unwrap_or_default();
        let mut row = vec![
            card.name.clone(),
            given,
            additional,
            family,
            prefix,
            suffix,
            card.nicknames.join(" ::: "),
            card.birthday.clone(),
            card.note.clone(),
            card.org.clone(),
            card.title.clone(),
        ];
        let pad = |values: &[String], n: usize| {
            (0..n)
                .map(|i| values.get(i).cloned().unwrap_or_default())
                .collect::<Vec<_>>()
        };
        row.extend(pad(&card.emails, emails));
        row.extend(pad(&card.phones, phones));
        row.extend(pad(&card.addresses, addresses));
        row.extend(pad(&card.urls, urls));
        row.push(card.uid.clone());
        out.push_str(
            &row.iter()
                .map(|f| csv_field(f))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push_str("\r\n");
    }
    out
}

// LDIF.

/// An LDIF file's entries, each its attributes (name lowercase, without
/// options, and value decoded) in order. Continuation lines (a leading
/// space) are joined, comments left out, and `attr:: ` values read as
/// base64.
fn ldif_entries(text: &str) -> Vec<Vec<(String, String)>> {
    use base64::Engine as _;
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(rest) = line.strip_prefix(' ')
            && let Some(last) = lines.last_mut()
            && !last.is_empty()
        {
            last.push_str(rest);
        } else {
            lines.push(line.to_owned());
        }
    }
    let mut entries = Vec::new();
    let mut entry: Vec<(String, String)> = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            if !entry.is_empty() {
                entries.push(std::mem::take(&mut entry));
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        let name = name
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let value = if let Some(b64) = rest.strip_prefix(':') {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(b64.trim())
                .unwrap_or_default();
            String::from_utf8_lossy(&bytes).into_owned()
        } else if rest.starts_with('<') {
            // A value by URL (a file): not read.
            continue;
        } else {
            rest.trim_start().to_owned()
        };
        if name == "version" && entry.is_empty() {
            continue;
        }
        entry.push((name, value));
    }
    if !entry.is_empty() {
        entries.push(entry);
    }
    entries
}

/// An attribute's value from a distinguished name (`mail` from
/// `cn=Ana,mail=ana@example.org`), its escapes undone.
fn dn_value(dn: &str, attribute: &str) -> Option<String> {
    let mut parts = Vec::new();
    let mut part = String::new();
    let mut chars = dn.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    part.push(next);
                }
            }
            ',' | '+' => parts.push(std::mem::take(&mut part)),
            c => part.push(c),
        }
    }
    parts.push(part);
    parts.into_iter().find_map(|p| {
        let (name, value) = p.split_once('=')?;
        name.trim()
            .eq_ignore_ascii_case(attribute)
            .then(|| value.trim().to_owned())
    })
}

/// Every person and group in an LDIF file (`inetOrgPerson`s, Thunderbird's
/// `mozillaAbPersonAlpha`, and `groupOfNames` lists).
pub fn parse_ldif(text: &str) -> Vec<Card> {
    let mut people = Vec::new();
    for entry in ldif_entries(text) {
        let mut p = Person::default();
        let mut work = Address {
            kind: "work".into(),
            ..Default::default()
        };
        let mut home = Address {
            kind: "home".into(),
            ..Default::default()
        };
        let mut cn = String::new();
        let mut dn = String::new();
        let mut display = String::new();
        for (name, value) in entry {
            let value = value.trim().to_owned();
            if value.is_empty() {
                continue;
            }
            match name.as_str() {
                "dn" => dn = value,
                "changetype" if value != "add" => {
                    p = Person::default();
                    break;
                }
                "objectclass" => {
                    let class = value.to_ascii_lowercase();
                    if class == "groupofnames" || class == "groupofuniquenames" {
                        p.group = true;
                    }
                }
                "member" | "uniquemember" => {
                    if let Some(mail) = dn_value(&value, "mail") {
                        p.member_emails.push(mail);
                    }
                }
                "cn" | "commonname" => cn = value,
                "displayname" => display = value,
                "givenname" | "gn" => p.given = value,
                "sn" | "surname" => p.family = value,
                "mozillanickname" | "xmozillanickname" | "nickname" => p.nicknames.push(value),
                "mail"
                | "mozillasecondemail"
                | "xmozillasecondemail"
                | "othermailbox"
                | "email" => p.emails.push(value),
                "telephonenumber" => p.phones.push(("work".into(), value)),
                "homephone" => p.phones.push(("home".into(), value)),
                "mobile" | "cellphone" | "mobiletelephonenumber" => {
                    p.phones.push(("cell".into(), value))
                }
                "facsimiletelephonenumber" | "fax" => p.phones.push(("fax".into(), value)),
                "pager" | "pagerphone" => p.phones.push(("pager".into(), value)),
                "o" | "company" => p.org = value,
                "ou" | "department" => p.department = value,
                "title" => p.title = value,
                "description" | "note" | "notes" => p.notes.push(value),
                "street" | "streetaddress" | "mozillaworkstreet2" => work.street.push(value),
                "postofficebox" => work.po_box = value,
                "l" | "locality" | "localityname" => work.city = value,
                "st" | "stateorprovincename" => work.region = value,
                "postalcode" => work.code = value,
                "c" | "co" | "countryname" | "friendlycountryname" => {
                    if work.country.is_empty() || name == "co" {
                        work.country = value
                    }
                }
                "postaladdress" => work.formatted = value.replace('$', "\n"),
                "homepostaladdress" => home.formatted = value.replace('$', "\n"),
                "mozillahomestreet" | "mozillahomestreet2" => home.street.push(value),
                "mozillahomelocalityname" => home.city = value,
                "mozillahomestate" => home.region = value,
                "mozillahomepostalcode" => home.code = value,
                "mozillahomecountryname" => home.country = value,
                "birthyear" => p.birth_parts.0 = value,
                "birthmonth" => p.birth_parts.1 = value,
                // Thunderbird's birthday is the day of the month; LDAP's
                // (and others') a whole date.
                "birthday" | "birthdate" | "dateofbirth" => {
                    if value.len() <= 2 && value.chars().all(|c| c.is_ascii_digit()) {
                        p.birth_parts.2 = value;
                    } else {
                        p.birthday = value;
                    }
                }
                "labeleduri" => p
                    .urls
                    .push(value.split_whitespace().next().unwrap_or("").to_owned()),
                "mozillaworkurl" | "mozillahomeurl" | "url" | "wwwhomepage" => p.urls.push(value),
                _ => {}
            }
        }
        p.name = [display, cn, dn_value(&dn, "cn").unwrap_or_default()]
            .into_iter()
            .find(|n| !n.is_empty())
            .unwrap_or_default();
        if !p.group
            && p.emails.is_empty()
            && let Some(mail) = dn_value(&dn, "mail")
        {
            p.emails.push(mail);
        }
        p.addresses = [work, home].into_iter().filter(|a| !a.is_empty()).collect();
        if p.group || !p.is_empty() {
            people.push(p);
        }
    }
    cards_of(people)
}

/// An LDIF attribute line, folded at 76 columns: base64 (`attr:: `) where
/// the value isn't a safe string (RFC 2849: ASCII without NUL, CR or LF,
/// not starting with a space, colon or `<`, not ending with a space).
fn ldif_line(name: &str, value: &str) -> String {
    use base64::Engine as _;
    let safe = value
        .bytes()
        .all(|b| (1..=127).contains(&b) && b != b'\n' && b != b'\r')
        && !value.starts_with([' ', ':', '<'])
        && !value.ends_with(' ');
    let line = if safe {
        format!("{name}: {value}")
    } else {
        format!(
            "{name}:: {}",
            base64::engine::general_purpose::STANDARD.encode(value.as_bytes())
        )
    };
    let mut out = String::new();
    let mut count = 0;
    for c in line.chars() {
        if count >= 76 {
            out.push_str("\n ");
            count = 1;
        }
        out.push(c);
        count += 1;
    }
    out.push('\n');
    out
}

/// A value escaped for a distinguished name (RFC 4514).
fn dn_escape(value: &str) -> String {
    let mut out = String::new();
    for (i, c) in value.chars().enumerate() {
        if matches!(c, ',' | '+' | '"' | '\\' | '<' | '>' | ';' | '=')
            || (i == 0 && matches!(c, ' ' | '#'))
        {
            out.push('\\');
        }
        out.push(c);
    }
    if out.ends_with(' ') {
        out.pop();
        out.push_str("\\ ");
    }
    out
}

/// `cards` as LDIF, the way Thunderbird writes its address books: people
/// as `inetOrgPerson` and `mozillaAbPersonAlpha`, groups as
/// `groupOfNames` naming their members by name and address.
pub fn write_ldif(cards: &[Card]) -> String {
    let by_uid: HashMap<&str, &Card> = cards.iter().map(|c| (c.uid.as_str(), c)).collect();
    let dn_of = |c: &Card| {
        let mut dn = format!("cn={}", dn_escape(&c.name));
        if let Some(email) = c.emails.first() {
            dn.push_str(&format!(",mail={}", dn_escape(email)));
        }
        dn
    };
    let mut out = String::new();
    for card in cards {
        out.push_str(&ldif_line("dn", &dn_of(card)));
        out.push_str(&ldif_line("objectclass", "top"));
        if card.group {
            out.push_str(&ldif_line("objectclass", "groupOfNames"));
            out.push_str(&ldif_line("cn", &card.name));
            for member in card.members.iter().filter_map(|m| by_uid.get(m.as_str())) {
                out.push_str(&ldif_line("member", &dn_of(member)));
            }
            if !card.note.is_empty() {
                out.push_str(&ldif_line("description", &card.note));
            }
            out.push('\n');
            continue;
        }
        for class in [
            "person",
            "organizationalPerson",
            "inetOrgPerson",
            "mozillaAbPersonAlpha",
        ] {
            out.push_str(&ldif_line("objectclass", class));
        }
        let [family, given, ..] = name_parts(card).unwrap_or_default();
        if !given.is_empty() {
            out.push_str(&ldif_line("givenName", &given));
        }
        if !family.is_empty() {
            out.push_str(&ldif_line("sn", &family));
        }
        out.push_str(&ldif_line("cn", &card.name));
        if !card.name.is_empty() {
            out.push_str(&ldif_line("displayName", &card.name));
        }
        if let Some(nick) = card.nicknames.first() {
            out.push_str(&ldif_line("mozillaNickname", nick));
        }
        for (i, email) in card.emails.iter().enumerate() {
            let name = if i == 1 { "mozillaSecondEmail" } else { "mail" };
            out.push_str(&ldif_line(name, email));
        }
        for phone in &card.phones {
            out.push_str(&ldif_line("telephoneNumber", phone));
        }
        if !card.org.is_empty() {
            out.push_str(&ldif_line("o", &card.org));
        }
        if !card.title.is_empty() {
            out.push_str(&ldif_line("title", &card.title));
        }
        for address in &card.addresses {
            out.push_str(&ldif_line("postalAddress", address));
        }
        let digits: String = card.birthday.chars().filter(char::is_ascii_digit).collect();
        match digits.len() {
            8 => {
                out.push_str(&ldif_line("birthyear", &digits[..4]));
                out.push_str(&ldif_line("birthmonth", &digits[4..6]));
                out.push_str(&ldif_line("birthday", &digits[6..]));
            }
            4 => {
                out.push_str(&ldif_line("birthmonth", &digits[..2]));
                out.push_str(&ldif_line("birthday", &digits[2..]));
            }
            _ => {}
        }
        for (i, url) in card.urls.iter().enumerate() {
            let name = if i == 0 {
                "mozillaWorkUrl"
            } else {
                "labeledURI"
            };
            out.push_str(&ldif_line(name, url));
        }
        if !card.note.is_empty() {
            out.push_str(&ldif_line("description", &card.note));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_contacts_csv_is_read_with_its_several_values() {
        let csv = "\u{feff}Name,Given Name,Additional Name,Family Name,Nickname,Birthday,Notes,E-mail 1 - Type,E-mail 1 - Value,Phone 1 - Type,Phone 1 - Value,Address 1 - Type,Address 1 - Formatted,Organization 1 - Name,Organization 1 - Title,Website 1 - Value\r\n\
Ana López,Ana,,López,Anita,1990-01-31,\"Met at the \"\"fair\"\",\nlast year\",* Home,ana@example.org ::: ana@work.example,Mobile,+46 70 123 45 67,Home,\"Storgatan 1\n111 22 Stockholm\",Pinal,Engineer,https://example.org/ana\r\n";
        let cards = parse_csv(csv);
        assert_eq!(cards.len(), 1);
        let ana = &cards[0];
        assert_eq!(ana.name, "Ana López");
        assert_eq!(ana.emails, ["ana@example.org", "ana@work.example"]);
        assert_eq!(ana.phones, ["+46 70 123 45 67"]);
        assert_eq!(ana.nicknames, ["Anita"]);
        assert_eq!(ana.birthday, "1990-01-31");
        assert_eq!(ana.note, "Met at the \"fair\",\nlast year");
        assert_eq!(ana.org, "Pinal");
        assert_eq!(ana.title, "Engineer");
        assert_eq!(ana.addresses, ["Storgatan 1, 111 22 Stockholm"]);
        assert_eq!(ana.urls, ["https://example.org/ana"]);
        assert_eq!(ana.uid, "ana@example.org,ana@work.example");
        assert_eq!(
            name_parts(ana).unwrap()[..2],
            ["López".to_owned(), "Ana".to_owned()]
        );
    }

    #[test]
    fn outlook_csv_is_read_with_its_address_parts_and_title() {
        let csv = "Title,First Name,Middle Name,Last Name,Suffix,Company,Department,Job Title,Business Street,Business City,Business State,Business Postal Code,Business Country/Region,Business Phone,Mobile Phone,E-mail Address,E-mail Display Name,E-mail 2 Address,Birthday,Notes\r\n\
Dr.,Bo,,Ek,,Acme,Research,Chemist,1 Main St,Springfield,IL,62701,USA,555-0100,555-0199,bo@acme.example,Bo Ek (bo@acme.example),,3/14/1985,\r\n\
,,,,,,,,,,,,,,555-0111,,,,0/0/00,\r\n";
        let cards = parse_csv(csv);
        assert_eq!(cards.len(), 2, "{cards:#?}");
        let bo = &cards[0];
        assert_eq!(bo.name, "Bo Ek");
        assert_eq!(bo.org, "Acme, Research");
        assert_eq!(bo.title, "Chemist");
        assert_eq!(bo.emails, ["bo@acme.example"]);
        assert_eq!(bo.phones, ["555-0100", "555-0199"]);
        assert_eq!(bo.addresses, ["1 Main St, Springfield, IL, 62701, USA"]);
        assert_eq!(bo.birthday, "1985-03-14");
        assert_eq!(name_parts(bo).unwrap()[3], "Dr.");
        // A number alone, with Outlook's empty birthday.
        assert_eq!(cards[1].phones, ["555-0111"]);
        assert!(cards[1].birthday.is_empty());
    }

    #[test]
    fn thunderbird_csv_with_semicolons_is_read() {
        let csv = "First Name;Last Name;Display Name;Nickname;Primary Email;Secondary Email;Work Phone;Home Address;Home Address 2;Home City;Home ZipCode;Home Country;Birth Year;Birth Month;Birth Day\n\
Cy;Ng;Cy Ng;;cy@example.net;cy@other.example;+1 555 0123;Flat 2;10 High St;Leeds;LS1 1AA;UK;;7;4\n";
        let cards = parse_csv(csv);
        assert_eq!(cards.len(), 1);
        let cy = &cards[0];
        assert_eq!(cy.name, "Cy Ng");
        assert_eq!(cy.emails, ["cy@example.net", "cy@other.example"]);
        assert_eq!(cy.addresses, ["Flat 2, 10 High St, Leeds, LS1 1AA, UK"]);
        assert_eq!(cy.birthday, "--07-04");
    }

    #[test]
    fn csv_written_reads_back_as_the_same_cards() {
        let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ana López\r\nN:López;Ana;;;\r\nEMAIL:ana@example.org\r\nEMAIL:ana@work.example\r\nTEL:+46 70 123\r\nORG:Pinal\r\nTITLE:Engineer\r\nNOTE:Likes, commas\\nand lines\r\nBDAY:1990-01-31\r\nUID:ana-1\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bo\r\nTEL:555\r\nUID:bo-1\r\nEND:VCARD\r\n";
        let cards = parse_vcards(text);
        let csv = write_csv(&cards);
        assert!(csv.starts_with("Name,Given Name,"), "{csv}");
        let back = parse_csv(&csv);
        assert_eq!(back.len(), 2);
        for (a, b) in cards.iter().zip(&back) {
            assert_eq!(a.uid, b.uid);
            assert_eq!(a.name, b.name);
            assert_eq!(a.emails, b.emails);
            assert_eq!(a.phones, b.phones);
            assert_eq!(a.org, b.org);
            assert_eq!(a.title, b.title);
            assert_eq!(a.note, b.note);
            assert_eq!(a.birthday, b.birthday);
        }
        assert_eq!(name_parts(&back[0]).unwrap()[0], "López");
    }

    #[test]
    fn thunderbird_ldif_is_read_with_its_lists() {
        let ldif = "dn: cn=Ana Lopez,mail=ana@example.org\n\
objectclass: top\n\
objectclass: person\n\
objectclass: inetOrgPerson\n\
objectclass: mozillaAbPersonAlpha\n\
givenName: Ana\n\
sn: Lopez\n\
cn:: QW5hIEzDs3Bleg==\n\
mozillaNickname: Anita\n\
mail: ana@example.org\n\
mozillaSecondEmail: ana@work.example\n\
telephoneNumber: +46 70 1\n\
mobile: +46 70 2\n\
o: Pinal\n\
title: Engineer\n\
mozillaHomeStreet: Storgatan 1\n\
mozillaHomeLocalityName: Stockholm\n\
mozillaHomePostalCode: 111 22\n\
mozillaHomeCountryName: Sweden\n\
birthyear: 1990\n\
birthmonth: 1\n\
birthday: 31\n\
description: A long note that goes on past the end of\n  the line\n\
\n\
dn: cn=Friends\n\
objectclass: top\n\
objectclass: groupOfNames\n\
cn: Friends\n\
member: cn=Ana Lopez,mail=ana@example.org\n\
\n";
        let cards = parse_ldif(ldif);
        assert_eq!(cards.len(), 2, "{cards:#?}");
        let ana = &cards[0];
        assert_eq!(ana.name, "Ana López");
        assert_eq!(ana.emails, ["ana@example.org", "ana@work.example"]);
        assert_eq!(ana.phones, ["+46 70 1", "+46 70 2"]);
        assert_eq!(ana.nicknames, ["Anita"]);
        assert_eq!(ana.addresses, ["Storgatan 1, Stockholm, 111 22, Sweden"]);
        assert_eq!(ana.birthday, "1990-01-31");
        assert_eq!(
            ana.note,
            "A long note that goes on past the end of the line"
        );
        let friends = &cards[1];
        assert!(friends.group);
        assert_eq!(friends.name, "Friends");
        assert_eq!(friends.members, std::slice::from_ref(&ana.uid));
    }

    #[test]
    fn ldif_written_reads_back_as_the_same_cards() {
        let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ana López\r\nN:López;Ana;;;\r\nEMAIL:ana@example.org\r\nTEL:+46 70 123\r\nORG:Pinal, Inc\r\nBDAY:--07-04\r\nUID:ana@example.org\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:3.0\r\nFN:Team\r\nX-ADDRESSBOOKSERVER-KIND:group\r\nX-ADDRESSBOOKSERVER-MEMBER:urn:uuid:ana@example.org\r\nUID:team\r\nEND:VCARD\r\n";
        let cards = parse_vcards(text);
        let ldif = write_ldif(&cards);
        assert!(ldif.contains("cn:: "), "non-ASCII is base64: {ldif}");
        assert!(ldif.contains("dn:: "), "{ldif}");
        assert!(ldif.contains("objectclass: groupOfNames"));
        let back = parse_ldif(&ldif);
        assert_eq!(back.len(), 2, "{back:#?}");
        assert_eq!(back[0].name, "Ana López");
        assert_eq!(back[0].emails, ["ana@example.org"]);
        assert_eq!(back[0].phones, ["+46 70 123"]);
        assert_eq!(back[0].org, "Pinal, Inc");
        assert_eq!(back[0].birthday, "--07-04");
        assert!(back[1].group);
        assert_eq!(back[1].members, std::slice::from_ref(&back[0].uid));
    }

    #[test]
    fn files_are_told_apart_by_name_and_text() {
        use std::path::Path;
        assert_eq!(Format::of_path(Path::new("a.CSV")), Some(Format::Csv));
        assert_eq!(Format::of_path(Path::new("a.ldi")), Some(Format::Ldif));
        assert_eq!(Format::of_path(Path::new("a.txt")), None);
        assert_eq!(Format::sniff("BEGIN:VCARD\r\n"), Format::VCard);
        assert_eq!(
            Format::sniff("# export\nversion: 1\ndn: cn=a\n"),
            Format::Ldif
        );
        assert_eq!(Format::sniff("Name,E-mail\n"), Format::Csv);
        assert_eq!(decode(b"\xEF\xBB\xBFName"), "Name");
        assert_eq!(decode(b"Jos\xE9"), "José");
    }

    #[test]
    fn dates_are_read_as_vcard_writes_them() {
        assert_eq!(normalize_date("1990-01-31"), "1990-01-31");
        assert_eq!(normalize_date("19900131"), "1990-01-31");
        assert_eq!(normalize_date("--01-31"), "--01-31");
        assert_eq!(normalize_date("1/31/1990"), "1990-01-31");
        assert_eq!(normalize_date("31/1/1990"), "1990-01-31");
        assert_eq!(normalize_date("31.01.1990"), "1990-01-31");
        assert_eq!(normalize_date("0/0/00"), "");
        assert_eq!(normalize_date("someday"), "");
    }
}
