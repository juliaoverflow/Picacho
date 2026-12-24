//! Address books: vCard (RFC 6350, the 3.0 cards most servers still keep,
//! and 2.1 files from phones and older apps, read as 3.0 by `vcard21`)
//! and CardDAV (RFC 6352), read and written through `dav`.
//!
//! Picacho shows and edits a card's name, email addresses, phone numbers,
//! postal addresses (with their labels), birthday, photo, organization and
//! note, the further properties of `fields`, and groups
//! (vCard 4's `KIND:group` with `MEMBER`s, and Apple's
//! `X-ADDRESSBOOKSERVER-KIND`/`-MEMBER`). A card read from a server keeps
//! its original text, and an edit replaces only those properties in it,
//! so what other apps keep stays as it was.
use crate::sync::{dav, jcal};
use anyhow::{Result, bail, ensure};

pub mod directory;
pub mod fields;
/// Address books as CSV and LDIF files.
pub mod files;
pub mod photo;
mod share;
pub mod vcard21;
pub use directory::{DIRECTORY_HREF, suggest};
pub use share::{answer_invitation, book_shares, find_people, invitations, share_book};

/// Someone in an address book.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Card {
    /// The card's UID, or one made from its addresses.
    pub uid: String,
    pub name: String,
    pub emails: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phones: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub org: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// Where it is on the CardDAV server, if it came from (or went to) one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub href: String,
    /// The server's ETag for the version this is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub etag: String,
    /// The card as the server had it, so an edit keeps what Picacho
    /// doesn't show.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub vcard: String,
    /// Postal addresses, one line each, as people write them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<String>,
    /// The birthday: `YYYY-MM-DD`, or `--MM-DD` without a year.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub birthday: String,
    /// The photo: a `data:` URI (embedded) or an address.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub photo: String,
    /// JMAP: the blob the photo was read from, when the server keeps it
    /// as one (`photo` then holds its bytes inlined to show).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub photo_blob: String,
    /// What `photo` was as read, to tell an edit from the inlined blob.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub photo_read: String,
    /// A group rather than a person: its members, by UID.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub group: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<String>,
    /// NICKNAME (RFC 6350 §6.2.3), every one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nicknames: Vec<String>,
    /// TITLE (RFC 6350 §6.6.1): the job title.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// IMPP (RFC 6350 §6.4.3, RFC 4770): chat addresses as URIs
    /// (`xmpp:ana@example.org`, `sip:…`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub impps: Vec<String>,
    /// URL (RFC 6350 §6.7.8): web pages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<String>,
    /// ANNIVERSARY (RFC 6350 §6.2.6), as `birthday` is written.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub anniversary: String,
    /// RELATED (RFC 6350 §6.6.6): people related, each (TYPE, value),
    /// such as (`spouse`, `urn:uuid:…`) or (``, `Bo`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<(String, String)>,
    /// KIND (RFC 6350 §6.1.4) other than an individual or a group:
    /// `org`, `location`, or another, lowercase. Empty for a person;
    /// groups are `group`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    /// PRONOUNS (RFC 9554 §3.4): how they are referred to, every one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pronouns: Vec<String>,
    /// GRAMGENDER (RFC 9554 §3.2): the grammatical gender to address them
    /// by (`feminine`, `masculine`, `neuter`, `common`, `animate`,
    /// `inanimate`), lowercase.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub gram_gender: String,
    /// LANGUAGE (RFC 9554 §3.3): the language the card's text is in.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub language: String,
    /// SOCIALPROFILE (RFC 9554 §3.5), and the X-SOCIALPROFILE address
    /// books wrote before it: (service, profile URI or user name).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub social: Vec<(String, String)>,
    /// CREATED (RFC 9554 §3.1): when the card was made, as written.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub created: String,
    /// BIRTHPLACE and DEATHPLACE (RFC 6474 §2.1–§2.2), as text.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub birth_place: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub death_place: String,
    /// DEATHDATE (RFC 6474 §2.3), as `birthday` is written.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub death_date: String,
    /// CONTACT-URI (RFC 8605 §2.1): addresses or web forms that reach
    /// them without naming them (`mailto:`, `https:`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contact_uris: Vec<String>,
    /// The labels of addresses, numbers and postal addresses: (the value
    /// in `emails`, `phones` or `addresses`, its TYPE values lowercase,
    /// comma-joined and sorted, `pref` among them where it's preferred).
    /// Values without labels have no entry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub email_types: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phone_types: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub address_types: Vec<(String, String)>,
    /// FN in other languages (RFC 6350 §5.4: lines sharing the name's
    /// ALTID): (LANGUAGE, name).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alt_names: Vec<(String, String)>,
    /// KEY (RFC 6350 §6.8.1): public keys and certificates (OpenPGP's
    /// `application/pgp-keys`, S/MIME's `application/pkix-cert`), each a
    /// `data:` URI where the card holds it, else where it is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<String>,
    /// LOGO and SOUND (RFC 6350 §6.6.3, §6.7.5), as `photo` is kept.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub logo: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sound: String,
    /// GENDER (RFC 6350 §6.2.7): the sex (`M`, `F`, `O`, `N`, `U`; empty
    /// where not said) and the gender identity, as text.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub gender: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub gender_identity: String,
    /// CATEGORIES (RFC 6350 §6.7.1): tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    /// ROLE (RFC 6350 §6.6.2): what they do where they work.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub role: String,
    /// GEO (RFC 6350 §6.5.2): where they are, as a `geo:` URI.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub geo: String,
    /// TZ (RFC 6350 §6.5.1): their time zone, a name (`Europe/Stockholm`),
    /// an offset (`+01:00`) or a URI, as written.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tz: String,
    /// LANG (RFC 6350 §6.4.4): languages to speak with them, the
    /// preferred first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub langs: Vec<String>,
    /// FBURL, CALURI and CALADRURI (RFC 6350 §6.9.1–§6.9.3): where their
    /// free/busy and calendars are, and where invitations go.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fb_urls: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cal_uris: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cal_adr_uris: Vec<String>,
    /// CLIENTPIDMAP (RFC 6350 §6.7.7): (source id, the URI of the app
    /// that gave the card's PIDs). PIDs stay on their lines, and on a
    /// line rewritten in place of another.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub client_pids: Vec<(String, String)>,
    /// RFC 6715: EXPERTISE, HOBBY and INTEREST as (LEVEL, text), and
    /// ORG-DIRECTORY's addresses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub expertise: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hobbies: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub interests: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub org_directories: Vec<String>,
    /// JSPROP (RFC 9555 §3.3.1): JSContact properties vCard has no
    /// property for, as (JSPTR, JSON text).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub js_props: Vec<(String, String)>,
    /// Which of the card's properties were read into it from `vcard`:
    /// `fields::MODEL` for every one above. A card kept from before
    /// (0) has them read again before it's shown or written (`upgrade`).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub model: u8,
    /// What a service keeps with the contact for other apps (Google's
    /// `clientData` but Picacho's), as JSON: written back as it was, as
    /// the service replaces it whole.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub service_data: String,
}

fn is_zero_u8(n: &u8) -> bool {
    *n == 0
}

/// Whether `card` was read from its vCard before the properties of
/// `fields` were.
fn stale(card: &Card) -> bool {
    card.model < fields::MODEL && !card.vcard.is_empty()
}

/// The properties of `fields`, as `from` (the same card read again) has
/// them.
fn take_fields(card: &mut Card, from: &Card) {
    card.email_types = from.email_types.clone();
    card.phone_types = from.phone_types.clone();
    card.address_types = from.address_types.clone();
    card.alt_names = from.alt_names.clone();
    card.keys = from.keys.clone();
    card.logo = from.logo.clone();
    card.sound = from.sound.clone();
    card.gender = from.gender.clone();
    card.gender_identity = from.gender_identity.clone();
    card.categories = from.categories.clone();
    card.role = from.role.clone();
    card.geo = from.geo.clone();
    card.tz = from.tz.clone();
    card.langs = from.langs.clone();
    card.fb_urls = from.fb_urls.clone();
    card.cal_uris = from.cal_uris.clone();
    card.cal_adr_uris = from.cal_adr_uris.clone();
    card.client_pids = from.client_pids.clone();
    card.expertise = from.expertise.clone();
    card.hobbies = from.hobbies.clone();
    card.interests = from.interests.clone();
    card.org_directories = from.org_directories.clone();
    card.js_props = from.js_props.clone();
    card.model = fields::MODEL;
}

/// A card kept from before the properties of `fields` were read, with
/// them read from its vCard now; others as they are.
pub fn upgrade(card: &mut Card) {
    if !stale(card) {
        return;
    }
    match read_vcards(&vcard_text(card)).into_iter().next() {
        Some(read) => take_fields(card, &read),
        None => card.model = fields::MODEL,
    }
}

impl Card {
    /// The photo's bytes, where it is embedded.
    pub fn photo_bytes(&self) -> Option<Vec<u8>> {
        photo_data(&self.photo)
    }
    /// The labels of `email`, as `email_types` keeps them.
    pub fn email_types_of(&self, email: &str) -> &str {
        fields::types_for(&self.email_types, email, |a, b| a.eq_ignore_ascii_case(b))
    }
    pub fn phone_types_of(&self, phone: &str) -> &str {
        fields::types_for(&self.phone_types, phone, |a, b| a == b)
    }
    pub fn address_types_of(&self, address: &str) -> &str {
        fields::types_for(&self.address_types, address, |a, b| a == b)
    }
}

/// The picture in a card's `photo` (a `data:` URI), decoded. Line breaks
/// and spaces left in the data, and padding left out (as some phones
/// write it), are taken.
pub fn photo_data(photo: &str) -> Option<Vec<u8>> {
    use base64::Engine as _;
    const LENIENT: base64::engine::GeneralPurpose = base64::engine::GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        base64::engine::GeneralPurposeConfig::new()
            .with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent)
            .with_decode_allow_trailing_bits(true),
    );
    let data = photo.strip_prefix("data:")?;
    let (_, b64) = data.split_once(";base64,")?;
    if b64.bytes().any(|b| b.is_ascii_whitespace()) {
        let clean: String = b64.chars().filter(|c| !c.is_ascii_whitespace()).collect();
        return LENIENT.decode(clean).ok();
    }
    LENIENT.decode(b64).ok()
}

/// A structured value's components (N, ADR, ORG), split at `;` but not
/// at an escaped `\;`, each still escaped.
fn components(value: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let bytes = value.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b';' => {
                out.push(&value[start..i]);
                start = i + 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    out.push(&value[start.min(value.len())..]);
    out
}
/// A content line's name and parameters, and its value: split at the first
/// colon outside a quoted parameter value (`TYPE="a:b"`).
fn split_content(line: &str) -> Option<(&str, &str)> {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => return Some((&line[..i], &line[i + 1..])),
            _ => {}
        }
    }
    None
}
/// A value as written: quoted-printable decoded and in UTF-8 where vCard
/// 2.1's parameters say (`ENCODING=QUOTED-PRINTABLE`, `CHARSET=`).
fn decoded_value(head: &str, value: &str) -> String {
    let upper = head.to_ascii_uppercase();
    if !upper.contains("QUOTED-PRINTABLE") {
        return value.to_owned();
    }
    let charset = upper
        .split(';')
        .find_map(|p| p.strip_prefix("CHARSET="))
        .unwrap_or("UTF-8")
        .trim_matches('"')
        .to_owned();
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'='
            && let Some(b) = bytes
                .get(i + 1..i + 3)
                .and_then(|h| std::str::from_utf8(h).ok())
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(b);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    let encoding =
        encoding_rs::Encoding::for_label(charset.as_bytes()).unwrap_or(encoding_rs::UTF_8);
    encoding.decode(&out).0.into_owned()
}

/// An ADR value (`;;street;city;region;code;country`) as one line. RFC
/// 9554 §2.1's further components (room, floor, street number and name,
/// building, district…) stand in for the street where it is empty; where
/// it isn't, it already combines them (as §2.1 asks writers to).
fn address_line(value: &str) -> String {
    let parts: Vec<String> = components(value)
        .into_iter()
        .map(|p| unescape(p).replace('\n', ", ").trim().to_owned())
        .collect();
    let mut first: Vec<String> = parts.iter().take(7).cloned().collect();
    if parts.len() > 7 && first.get(2).is_none_or(|s| s.is_empty()) {
        // RFC 9554 §2.1's order: room, apartment, floor, street number,
        // street name, building, block, subdistrict, district, landmark,
        // direction; the street is the number and name, then the rest.
        let extra = |i: usize| parts.get(i).cloned().unwrap_or_default();
        let street = [extra(10), extra(11)]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let rest: Vec<String> = [7, 8, 9, 12, 13, 14, 15, 16, 17]
            .into_iter()
            .map(extra)
            .filter(|p| !p.is_empty())
            .collect();
        let street = std::iter::once(street)
            .chain(rest)
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        if first.len() < 3 {
            first.resize(3, String::new());
        }
        first[2] = street;
    }
    first
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}
/// An ADR line as one line: its LABEL parameter (RFC 9554 §4.5, RFC
/// 6350 §6.3.1: the address formatted for delivery) where it has one,
/// else its components.
fn address_of(head: &str, value: &str) -> String {
    match param_of(head, "LABEL") {
        Some(label) if !label.trim().is_empty() => label
            .replace("\\n", "\n")
            .replace("\\N", "\n")
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        _ => address_line(value),
    }
}
/// A parameter's value in a line's head (name and parameters), unquoted
/// and RFC 6868-decoded; `None` where it isn't there.
fn param_of(head: &str, name: &str) -> Option<String> {
    let mut quoted = false;
    let mut parts = Vec::new();
    let mut start = 0;
    for (i, c) in head.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                parts.push(&head[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&head[start..]);
    parts.into_iter().skip(1).find_map(|p| {
        let (k, v) = p.split_once('=')?;
        k.trim().eq_ignore_ascii_case(name).then(|| {
            v.trim()
                .trim_matches('"')
                .replace("^n", "\n")
                .replace("^'", "\"")
                .replace("^^", "^")
        })
    })
}
/// Whether a line is marked as derived from the card's other properties
/// (RFC 9554 §4.4 `DERIVED=TRUE`), which clients mustn't change.
fn derived(head: &str) -> bool {
    param_of(head, "DERIVED").is_some_and(|v| v.eq_ignore_ascii_case("TRUE"))
}
/// Whether a line is how another of its name is pronounced (RFC 9554
/// §4.6 `PHONETIC`), rather than the value itself.
fn phonetic(head: &str) -> bool {
    param_of(head, "PHONETIC").is_some()
}
/// A SOCIALPROFILE (or Apple's X-SOCIALPROFILE) line's (service, value):
/// the service from SERVICE-TYPE (RFC 9554 §4.9), or the older TYPE.
fn social_value(head: &str, value: &str) -> (String, String) {
    let service = param_of(head, "SERVICE-TYPE")
        .or_else(|| param_of(head, "TYPE"))
        .unwrap_or_default();
    let v = unescape(value).trim().to_owned();
    // Apple's `x-apple:` placeholder with the user name in X-USER.
    let v = if v.starts_with("x-apple:") {
        param_of(head, "X-USER").unwrap_or(v)
    } else {
        v
    };
    (service, v)
}

/// A one-line address as ADR's parts (`street, city, region, code,
/// country`, as people write them, and as `address_line` writes an ADR
/// back): each part in its field; with fewer parts, the street and the
/// rest as the city.
fn address_value(line: &str) -> String {
    let parts: Vec<&str> = line.split(',').map(str::trim).collect();
    match parts.as_slice() {
        [street, city, region, code, country] => format!(
            ";;{};{};{};{};{}",
            escape(street),
            escape(city),
            escape(region),
            escape(code),
            escape(country)
        ),
        [street, city, code, country] => format!(
            ";;{};{};;{};{}",
            escape(street),
            escape(city),
            escape(code),
            escape(country)
        ),
        _ => {
            let mut it = line.splitn(2, ',').map(str::trim);
            let street = it.next().unwrap_or_default();
            let rest = it.next().unwrap_or_default();
            format!(";;{};{};;;", escape(street), escape(rest))
        }
    }
}

/// A one-line address as its (street, city, region, postal code,
/// country), as `address_value` divides it; and back, as `address_line`
/// joins them.
pub fn address_parts(line: &str) -> [String; 5] {
    let value = address_value(line);
    let parts: Vec<String> = components(&value)
        .into_iter()
        .skip(2)
        .map(|p| unescape(p).trim().to_owned())
        .collect();
    std::array::from_fn(|i| parts.get(i).cloned().unwrap_or_default())
}
pub fn address_of_parts(parts: &[&str]) -> String {
    parts
        .iter()
        .map(|p| p.trim().replace('\n', ", "))
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// A BDAY value (`19900101`, `1990-01-01`, `--0101`, `--01-01`) as
/// `YYYY-MM-DD` or `--MM-DD`.
fn birthday_value(value: &str) -> String {
    let v = value.trim().split('T').next().unwrap_or_default();
    // Apple's placeholder year: no year.
    if let Some(md) = v.strip_prefix("1604-").or_else(|| v.strip_prefix("1604")) {
        let digits: String = md.chars().filter(char::is_ascii_digit).collect();
        if digits.len() == 4 {
            return format!("--{}-{}", &digits[..2], &digits[2..]);
        }
    }
    let digits: String = v.chars().filter(char::is_ascii_digit).collect();
    if v.starts_with("--") && digits.len() == 4 {
        return format!("--{}-{}", &digits[..2], &digits[2..]);
    }
    if digits.len() == 8 {
        return format!("{}-{}-{}", &digits[..4], &digits[4..6], &digits[6..]);
    }
    v.to_owned()
}

/// Lines of a vCard file unfolded (continuation lines start with a space or
/// tab), with CRLF or LF line ends. vCard 2.1's quoted-printable soft
/// breaks (a line ending in `=`) join too.
fn unfold(text: &str) -> Vec<String> {
    const QP: &[u8] = b"QUOTED-PRINTABLE";
    let mut lines: Vec<String> = Vec::new();
    let mut soft = false;
    // Whether the line being unfolded says it's quoted-printable, and how
    // much of it was looked through for that: only what each piece adds
    // (and a word's length before it) is, not the whole line again for
    // every piece, which made a long soft-broken line quadratic.
    let mut qp = false;
    let mut scanned: usize = 0;
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if soft && let Some(last) = lines.last_mut() {
            last.pop();
            last.push_str(line);
        } else if let Some(rest) = line.strip_prefix([' ', '\t'])
            && let Some(last) = lines.last_mut()
        {
            last.push_str(rest);
        } else {
            lines.push(line.to_owned());
            qp = false;
            scanned = 0;
        }
        let last = lines.last().map(String::as_str).unwrap_or("");
        if !qp {
            let from = scanned.saturating_sub(QP.len() - 1).min(last.len());
            qp = last.as_bytes()[from..]
                .windows(QP.len())
                .any(|w| w.eq_ignore_ascii_case(QP));
        }
        scanned = last.len();
        soft = last.ends_with('=') && qp;
    }
    lines
}

/// A property value with vCard's escapes (`\,` `\;` `\n` `\\`) undone.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// A line's property name, without a group prefix or parameters.
fn property(head: &str) -> String {
    let name = head.split(';').next().unwrap_or("");
    name.rsplit('.').next().unwrap_or(name).to_ascii_uppercase()
}

/// Every card in a vCard file (one or many `BEGIN:VCARD` … `END:VCARD`),
/// read as text already. vCard 2.1 cards are read as 3.0 (`vcard21`).
pub fn parse_vcards(text: &str) -> Vec<Card> {
    if vcard21::is_vcard21(text) {
        return read_vcards(&vcard21::from_text(text));
    }
    read_vcards(text)
}

/// Every card in a vCard file's bytes: each value read in the CHARSET it
/// names (quoted-printable or not), else as UTF-8 where it is that, else
/// as Windows-1252; vCard 2.1 cards as 3.0.
pub fn parse_vcard_bytes(bytes: &[u8]) -> Vec<Card> {
    read_vcards(&vcard21::decode(bytes))
}

/// The text a card was read from (`Card::vcard`) as vCard 3.0 or 4.0:
/// one read from a 2.1 file before it was turned on reading is turned now.
fn vcard_text(card: &Card) -> std::borrow::Cow<'_, str> {
    if vcard21::is_vcard21(&card.vcard) {
        std::borrow::Cow::Owned(vcard21::from_text(&card.vcard))
    } else {
        std::borrow::Cow::Borrowed(&card.vcard)
    }
}

/// How preferred an EMAIL or TEL line is: its PREF (RFC 6350 §5.3, 1 the
/// most), 1 for 3.0's `TYPE=pref` and 2.1's bare PREF, else last.
fn pref_rank(head: &str) -> u8 {
    let mut rank = u8::MAX;
    for (k, v) in vcard21::params_of(head) {
        let r = match k.as_str() {
            "PREF" => v.trim().parse::<u8>().unwrap_or(1).clamp(1, 100),
            "TYPE" if v.split(',').any(|t| t.trim().eq_ignore_ascii_case("pref")) => 1,
            _ => continue,
        };
        rank = rank.min(r);
    }
    rank
}

/// A PHOTO line's picture: a `data:` URI of its base64 data (3.0's
/// `ENCODING=b`, 2.1's `BASE64`, named or bare), its format from TYPE (or
/// a bare `JPEG`), else the address it gives.
fn photo_value(head: &str, value: &str) -> String {
    let params = vcard21::params_of(head);
    let base64 = params
        .iter()
        .any(|(k, v)| k == "ENCODING" && matches!(v.to_ascii_uppercase().as_str(), "B" | "BASE64"));
    let value = value.trim();
    if !base64 {
        return value.to_owned();
    }
    let kind = params
        .iter()
        .filter(|(k, _)| k == "TYPE" || k == "MEDIATYPE")
        .flat_map(|(_, v)| v.split(','))
        .map(|t| {
            let t = t.trim().to_ascii_lowercase();
            let t = t.strip_prefix("image/").unwrap_or(&t).to_owned();
            if t == "jpg" { "jpeg".to_owned() } else { t }
        })
        .find(|t| {
            !t.is_empty()
                && t.len() <= 32
                && t != "pref"
                && t.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
        })
        .unwrap_or_else(|| "jpeg".into());
    let data: String = value.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    format!("data:image/{kind};base64,{data}")
}

/// A card being read.
#[derive(Default)]
struct Reading {
    card: Card,
    /// Its name from N.
    structured: String,
    lines: Vec<String>,
    /// How preferred each of its addresses, numbers and languages is
    /// (`pref_rank`).
    email_ranks: Vec<u8>,
    phone_ranks: Vec<u8>,
    lang_ranks: Vec<u8>,
    /// The (property, ALTID) of lines read: a later line of the same is
    /// another form of the same value (RFC 6350 §5.4).
    altids: Vec<(String, String)>,
}

/// A line's ALTID, where it has one.
fn altid_of(head: &str) -> Option<String> {
    param_of(head, "ALTID").filter(|a| !a.trim().is_empty())
}

/// Pushes `value`'s labels (`fields::line_types`) to `list`, where it has
/// some and isn't there already.
fn note_types(list: &mut Vec<(String, String)>, property: &str, head: &str, value: &str) {
    let types = fields::line_types(property, head);
    if !types.is_empty() && !list.iter().any(|(v, _)| v == value) {
        list.push((value.to_owned(), types));
    }
}

fn read_vcards(text: &str) -> Vec<Card> {
    let mut cards = Vec::new();
    let mut current: Option<Reading> = None;
    for line in unfold(text) {
        let Some((head, value)) = split_content(&line) else {
            continue;
        };
        let decoded = decoded_value(head, value);
        let value = decoded.as_str();
        let name = property(head);
        match name.as_str() {
            "BEGIN" if value.eq_ignore_ascii_case("VCARD") => {
                current = Some(Reading {
                    lines: vec![line.clone()],
                    ..Default::default()
                });
            }
            "END" if value.eq_ignore_ascii_case("VCARD") => {
                if let Some(Reading {
                    mut card,
                    structured,
                    mut lines,
                    email_ranks,
                    phone_ranks,
                    lang_ranks,
                    ..
                }) = current.take()
                {
                    lines.push(line.clone());
                    card.vcard = lines.join("\r\n") + "\r\n";
                    card.model = fields::MODEL;
                    if card.name.is_empty() {
                        card.name = structured;
                    }
                    if card.uid.is_empty() {
                        card.uid = card.emails.join(",").to_lowercase();
                    }
                    // No UID and no address (a phone-only card): one made
                    // from what it says, so it stays the same card.
                    if card.uid.is_empty() {
                        card.uid =
                            format!("{}:{}", card.name, card.phones.join(",")).to_lowercase();
                    }
                    // The preferred address and number first (the UID made
                    // above stays as the card's lines have them).
                    by_rank(&mut card.emails, &email_ranks);
                    by_rank(&mut card.phones, &phone_ranks);
                    by_rank(&mut card.langs, &lang_ranks);
                    if !card.emails.is_empty()
                        || !card.phones.is_empty()
                        || !card.name.is_empty()
                        || card.group
                    {
                        cards.push(card);
                    }
                }
            }
            _ => {
                let Some(Reading {
                    card,
                    structured,
                    lines,
                    email_ranks,
                    phone_ranks,
                    lang_ranks,
                    altids,
                }) = current.as_mut()
                else {
                    continue;
                };
                lines.push(line.clone());
                // RFC 9554 §4.6: a pronunciation of another line isn't
                // the value itself.
                if phonetic(head) {
                    continue;
                }
                // RFC 6350 §5.4: the same value again, in another
                // language or script, isn't another value. Names in other
                // languages are kept as such.
                if let Some(altid) = altid_of(head) {
                    let key = (name.clone(), altid);
                    if altids.contains(&key) {
                        if name == "FN" {
                            let language = param_of(head, "LANGUAGE").unwrap_or_default();
                            let alt = (language, unescape(value).trim().to_owned());
                            if !alt.1.is_empty() && !card.alt_names.contains(&alt) {
                                card.alt_names.push(alt);
                            }
                        }
                        continue;
                    }
                    altids.push(key);
                }
                match name.as_str() {
                    "FN" => card.name = unescape(value).trim().to_owned(),
                    "N" => {
                        // Family;Given;Additional;Prefix;Suffix
                        let parts: Vec<String> = components(value)
                            .into_iter()
                            .map(|p| unescape(p).trim().to_owned())
                            .collect();
                        let given = parts.get(1).cloned().unwrap_or_default();
                        let mut family = parts.first().cloned().unwrap_or_default();
                        // RFC 9554 §2.2: a secondary surname and a
                        // generation, where not already in the family
                        // name and suffixes as §2.2 has writers repeat them.
                        for (i, before) in [(5, 0), (6, 4)] {
                            let extra = parts.get(i).cloned().unwrap_or_default();
                            let already = parts.get(before).is_some_and(|b| b.contains(&extra));
                            if !extra.is_empty() && !already {
                                family = format!("{family} {extra}").trim().to_owned();
                            }
                        }
                        *structured = format!("{given} {family}").trim().to_owned();
                    }
                    "EMAIL" => {
                        let email = unescape(value)
                            .trim()
                            .trim_start_matches("mailto:")
                            .to_owned();
                        let rank = pref_rank(head);
                        match card
                            .emails
                            .iter()
                            .position(|e| e.eq_ignore_ascii_case(&email))
                        {
                            Some(i) => email_ranks[i] = email_ranks[i].min(rank),
                            None if email.contains('@') => {
                                note_types(&mut card.email_types, "EMAIL", head, &email);
                                card.emails.push(email);
                                email_ranks.push(rank);
                            }
                            None => {}
                        }
                    }
                    "TEL" => {
                        let phone = unescape(value).trim().trim_start_matches("tel:").to_owned();
                        if !phone.is_empty() {
                            note_types(&mut card.phone_types, "TEL", head, &phone);
                            card.phones.push(phone);
                            phone_ranks.push(pref_rank(head));
                        }
                    }
                    "ORG" => {
                        card.org = components(value)
                            .into_iter()
                            .map(|p| unescape(p).trim().to_owned())
                            .filter(|p| !p.is_empty())
                            .collect::<Vec<_>>()
                            .join(", ")
                    }
                    "NOTE" => card.note = unescape(value).trim().to_owned(),
                    "UID" => card.uid = unescape(value).trim().to_owned(),
                    "ADR" => {
                        let a = address_of(head, value);
                        if !a.is_empty() {
                            note_types(&mut card.address_types, "ADR", head, &a);
                            card.addresses.push(a);
                        }
                    }
                    "KEY" => {
                        let k = fields::media_value(fields::Media::Key, head, value);
                        if !k.is_empty() && !card.keys.contains(&k) {
                            card.keys.push(k);
                        }
                    }
                    "LOGO" => card.logo = fields::media_value(fields::Media::Logo, head, value),
                    "SOUND" => card.sound = fields::media_value(fields::Media::Sound, head, value),
                    "GENDER" => (card.gender, card.gender_identity) = fields::gender_value(value),
                    "CATEGORIES" => {
                        for c in text_list(value) {
                            if !c.is_empty() && !card.categories.contains(&c) {
                                card.categories.push(c);
                            }
                        }
                    }
                    "ROLE" => card.role = unescape(value).trim().to_owned(),
                    "GEO" => card.geo = fields::geo_value(value),
                    "TZ" => card.tz = unescape(value).trim().to_owned(),
                    "LANG" => {
                        let v = value.trim().to_owned();
                        if !v.is_empty() && !card.langs.contains(&v) {
                            card.langs.push(v);
                            lang_ranks.push(pref_rank(head));
                        }
                    }
                    "FBURL" | "CALURI" | "CALADRURI" | "ORG-DIRECTORY" => {
                        let list = match name.as_str() {
                            "FBURL" => &mut card.fb_urls,
                            "CALURI" => &mut card.cal_uris,
                            "CALADRURI" => &mut card.cal_adr_uris,
                            _ => &mut card.org_directories,
                        };
                        let v = unescape(value).trim().to_owned();
                        if !v.is_empty() && !list.contains(&v) {
                            list.push(v);
                        }
                    }
                    "CLIENTPIDMAP" => {
                        if let Some((id, uri)) = value.split_once(';') {
                            let pair = (id.trim().to_owned(), uri.trim().to_owned());
                            if !card.client_pids.contains(&pair) {
                                card.client_pids.push(pair);
                            }
                        }
                    }
                    "EXPERTISE" | "HOBBY" | "INTEREST" => {
                        let entry = leveled_value(head, value);
                        let list = match name.as_str() {
                            "EXPERTISE" => &mut card.expertise,
                            "HOBBY" => &mut card.hobbies,
                            _ => &mut card.interests,
                        };
                        if !entry.1.is_empty() && !list.contains(&entry) {
                            list.push(entry);
                        }
                    }
                    "JSPROP" => {
                        let entry = js_prop_value(head, value);
                        if !entry.0.is_empty() && !card.js_props.contains(&entry) {
                            card.js_props.push(entry);
                        }
                    }
                    "PRONOUNS" => {
                        let v = unescape(value).trim().to_owned();
                        if !v.is_empty() {
                            card.pronouns.push(v);
                        }
                    }
                    "GRAMGENDER" if card.gram_gender.is_empty() => {
                        card.gram_gender = value.trim().to_ascii_lowercase()
                    }
                    "LANGUAGE" => card.language = value.trim().to_owned(),
                    "SOCIALPROFILE" | "X-SOCIALPROFILE" => {
                        let s = social_value(head, value);
                        if !s.1.is_empty() && !card.social.contains(&s) {
                            card.social.push(s);
                        }
                    }
                    "CREATED" => card.created = value.trim().to_owned(),
                    "BIRTHPLACE" => card.birth_place = unescape(value).trim().to_owned(),
                    "DEATHPLACE" => card.death_place = unescape(value).trim().to_owned(),
                    "DEATHDATE" => card.death_date = birthday_value(value),
                    "CONTACT-URI" => {
                        let v = value.trim().to_owned();
                        if !v.is_empty() {
                            card.contact_uris.push(v);
                        }
                    }
                    "BDAY" => card.birthday = birthday_value(value),
                    // vCard 4: a URI. vCard 3: base64 with ENCODING=b.
                    "PHOTO" => card.photo = photo_value(head, value),
                    "KIND" | "X-ADDRESSBOOKSERVER-KIND" => {
                        let kind = value.trim().to_ascii_lowercase();
                        card.group = kind == "group";
                        card.kind = if card.group || kind == "individual" {
                            String::new()
                        } else {
                            kind
                        };
                    }
                    // RFC 6350 §6.2.3: a list of nicknames.
                    "NICKNAME" => card
                        .nicknames
                        .extend(text_list(value).into_iter().filter(|n| !n.is_empty())),
                    "TITLE" => card.title = unescape(value).trim().to_owned(),
                    p if IMPP_NAMES.contains(&p) => {
                        let uri = impp_uri(p, value);
                        if !uri.is_empty() && !card.impps.contains(&uri) {
                            card.impps.push(uri);
                        }
                    }
                    "URL" => {
                        let v = unescape(value).trim().to_owned();
                        if !v.is_empty() {
                            card.urls.push(v);
                        }
                    }
                    "ANNIVERSARY" | "X-ANNIVERSARY" if card.anniversary.is_empty() => {
                        card.anniversary = birthday_value(value)
                    }
                    "RELATED" => {
                        let r = related_value(head, value);
                        if !r.1.is_empty() {
                            card.related.push(r);
                        }
                    }
                    "MEMBER" | "X-ADDRESSBOOKSERVER-MEMBER" => {
                        // A uid by `urn:uuid:` as the bare uid; any other
                        // URI (`mailto:`) as it is, so it's written back so.
                        let v = value.trim();
                        let m = v.strip_prefix("urn:uuid:").unwrap_or(v).to_owned();
                        if !m.is_empty() {
                            card.members.push(m);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    cards
}

/// `values` ordered by `ranks` (one each), the most preferred first, those
/// ranked alike as they were.
fn by_rank(values: &mut Vec<String>, ranks: &[u8]) {
    if values.len() != ranks.len() || ranks.windows(2).all(|w| w[0] <= w[1]) {
        return;
    }
    let mut ranked: Vec<(u8, String)> = ranks.iter().copied().zip(values.drain(..)).collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    values.extend(ranked.into_iter().map(|(_, v)| v));
}

/// The properties a chat address is written in: IMPP (RFC 6350 §6.4.3)
/// and the X- forms vCard 3 apps used before it (RFC 4770 §1).
const IMPP_NAMES: [&str; 7] = [
    "IMPP", "X-JABBER", "X-SKYPE", "X-ICQ", "X-AIM", "X-MSN", "X-YAHOO",
];
/// A chat address line's value as an IMPP URI (`X-JABBER:ana@x` is
/// `xmpp:ana@x`).
fn impp_uri(property: &str, value: &str) -> String {
    let v = unescape(value).trim().to_owned();
    let scheme = match property {
        "X-JABBER" => "xmpp",
        "X-SKYPE" => "skype",
        "X-ICQ" => "icq",
        "X-AIM" => "aim",
        "X-MSN" => "msnim",
        "X-YAHOO" => "ymsgr",
        _ => return v,
    };
    if v.is_empty() || v.contains(':') {
        v
    } else {
        format!("{scheme}:{v}")
    }
}
/// A RELATED line's (TYPE, value), as `parse_vcards` reads it.
fn related_value(head: &str, value: &str) -> (String, String) {
    let kind = head
        .split(';')
        .skip(1)
        .find_map(|p| {
            let (k, v) = p.split_once('=')?;
            k.eq_ignore_ascii_case("TYPE")
                .then(|| v.trim_matches('"').to_ascii_lowercase())
        })
        .unwrap_or_default();
    (kind, unescape(value).trim().to_owned())
}

/// An EXPERTISE, HOBBY or INTEREST line's (LEVEL, text) (RFC 6715).
fn leveled_value(head: &str, value: &str) -> (String, String) {
    let level = param_of(head, "LEVEL")
        .map(|l| l.trim().to_ascii_lowercase())
        .unwrap_or_default();
    (level, unescape(value).trim().to_owned())
}

/// A JSPROP line's (JSPTR, JSON text) (RFC 9555 §3.3.1).
fn js_prop_value(head: &str, value: &str) -> (String, String) {
    let pointer = param_of(head, "JSPTR").unwrap_or_default();
    (pointer, unescape(value).trim().to_owned())
}

/// A list value (NICKNAME, CATEGORIES: RFC 6350 §3.4) split at unescaped
/// commas, each unescaped.
fn text_list(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                current.push(c);
                current.extend(chars.next());
            }
            ',' => out.push(
                unescape(std::mem::take(&mut current).trim())
                    .trim()
                    .to_owned(),
            ),
            c => current.push(c),
        }
    }
    out.push(unescape(current.trim()).trim().to_owned());
    out
}

/// A value escaped for a vCard property.
fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(',', "\\,")
        .replace(';', "\\;")
        .replace("\r\n", "\\n")
        .replace('\n', "\\n")
}

/// Folds a line at 75 octets. A line break or NUL inside it (a value a
/// server or imported file gave, such as a bare CR, which `escape` leaves)
/// is left out: it would end the line and start a property.
fn fold(line: &str) -> String {
    let mut out = String::new();
    let mut count = 0;
    for c in line.chars().filter(|c| !matches!(c, '\r' | '\n' | '\0')) {
        if count + c.len_utf8() > 75 {
            out.push_str("\r\n ");
            count = 1;
        }
        out.push(c);
        count += c.len_utf8();
    }
    out.push_str("\r\n");
    out
}

/// The card's own properties, as Picacho writes them.
fn own_lines(card: &Card) -> Vec<String> {
    let name = if card.name.is_empty() {
        card.emails.first().cloned().unwrap_or_default()
    } else {
        card.name.clone()
    };
    // Names in other languages share the name's ALTID (RFC 6350 §5.4).
    let alts: Vec<(String, &String)> = card
        .alt_names
        .iter()
        .filter_map(|(l, n)| Some((fields::language_tag(l)?, n)))
        .filter(|(_, n)| !n.trim().is_empty())
        .collect();
    let mut lines = vec![if alts.is_empty() {
        format!("FN:{}", escape(&name))
    } else {
        format!("FN;ALTID=1:{}", escape(&name))
    }];
    lines.extend(
        alts.iter()
            .map(|(l, n)| format!("FN;ALTID=1;LANGUAGE={l}:{}", escape(n.trim()))),
    );
    // N is required by vCard 3.0: family name last, as people write it.
    let (given, family) = match name.trim().rsplit_once(' ') {
        Some((g, f)) => (g.to_owned(), f.to_owned()),
        None => (name.trim().to_owned(), String::new()),
    };
    lines.push(format!("N:{};{};;;", escape(&family), escape(&given)));
    lines.extend(card.emails.iter().map(|e| {
        format!(
            "EMAIL{}:{}",
            fields::type_param(card.email_types_of(e)),
            escape(e)
        )
    }));
    lines.extend(card.phones.iter().map(|p| {
        format!(
            "TEL{}:{}",
            fields::type_param(card.phone_types_of(p)),
            escape(p)
        )
    }));
    if !card.org.is_empty() {
        lines.push(format!("ORG:{}", escape(&card.org)));
    }
    if !card.note.is_empty() {
        lines.push(format!("NOTE:{}", escape(&card.note)));
    }
    lines.extend(card.addresses.iter().map(|a| {
        format!(
            "ADR{}:{}",
            fields::type_param(card.address_types_of(a)),
            address_value(a)
        )
    }));
    if !card.birthday.is_empty() {
        // 1990-01-01 → 19900101; --01-01 (no year) → --0101.
        // 1990-01-01 → 1990-01-01. Without a year: vCard 3.0 needs one, so
        // Apple's placeholder year and its marker (as iOS and macOS write
        // it); `to_vcard4` makes it vCard 4.0's --MMDD.
        let b = &card.birthday;
        match b.strip_prefix("--") {
            Some(md) => lines.push(format!("BDAY;X-APPLE-OMIT-YEAR=1604:1604-{md}")),
            None => lines.push(format!("BDAY:{b}")),
        }
    }
    if !card.photo.is_empty() {
        // vCard 3's form, which every address book reads.
        match card
            .photo
            .strip_prefix("data:")
            .and_then(|d| d.split_once(";base64,"))
        {
            Some((kind, data)) => lines.push(format!(
                "PHOTO;ENCODING=b;TYPE={}:{data}",
                kind.trim_start_matches("image/").to_ascii_uppercase()
            )),
            None => lines.push(format!("PHOTO;VALUE=uri:{}", card.photo)),
        }
    }
    if !card.nicknames.is_empty() {
        lines.push(format!(
            "NICKNAME:{}",
            card.nicknames
                .iter()
                .map(|n| escape(n))
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    if !card.title.is_empty() {
        lines.push(format!("TITLE:{}", escape(&card.title)));
    }
    // RFC 4770 brought IMPP to vCard 3 as well.
    lines.extend(card.impps.iter().map(|i| format!("IMPP:{i}")));
    lines.extend(card.urls.iter().map(|u| format!("URL:{u}")));
    if !card.anniversary.is_empty() {
        // vCard 3 has no ANNIVERSARY: the X- form Evolution and KDE
        // write, which `to_vcard4` makes ANNIVERSARY.
        let a = &card.anniversary;
        lines.push(match a.strip_prefix("--") {
            Some(md) => format!("X-ANNIVERSARY:--{}", md.replace('-', "")),
            None => format!("X-ANNIVERSARY:{a}"),
        });
    }
    for (kind, value) in &card.related {
        let kind = if kind.is_empty() {
            String::new()
        } else {
            format!(";TYPE={kind}")
        };
        lines.push(format!("RELATED{kind}:{}", escape(value)));
    }
    if !card.kind.is_empty() && !card.group {
        lines.push(format!("KIND:{}", card.kind));
    }
    // RFC 9554 §3.
    lines.extend(
        card.pronouns
            .iter()
            .map(|p| format!("PRONOUNS:{}", escape(p))),
    );
    if !card.gram_gender.is_empty() {
        lines.push(format!("GRAMGENDER:{}", card.gram_gender));
    }
    if !card.language.is_empty() {
        lines.push(format!("LANGUAGE:{}", card.language));
    }
    for (service, value) in &card.social {
        let service = if service.is_empty() {
            String::new()
        } else {
            format!(";SERVICE-TYPE={}", social_param(service))
        };
        // §3.5: a user name (not a URI) is text, with its service.
        let text = if value.contains(':') || service.is_empty() {
            ""
        } else {
            ";VALUE=text"
        };
        lines.push(format!("SOCIALPROFILE{service}{text}:{}", value));
    }
    if !card.created.is_empty() {
        lines.push(format!("CREATED:{}", card.created));
    }
    // RFC 6474.
    if !card.birth_place.is_empty() {
        lines.push(format!("BIRTHPLACE:{}", escape(&card.birth_place)));
    }
    if !card.death_place.is_empty() {
        lines.push(format!("DEATHPLACE:{}", escape(&card.death_place)));
    }
    if !card.death_date.is_empty() {
        let d = &card.death_date;
        lines.push(match d.strip_prefix("--") {
            Some(md) => format!("DEATHDATE:--{}", md.replace('-', "")),
            None => format!("DEATHDATE:{}", d.replace('-', "")),
        });
    }
    // RFC 8605.
    lines.extend(card.contact_uris.iter().map(|u| format!("CONTACT-URI:{u}")));
    lines.extend(
        card.keys
            .iter()
            .map(|k| fields::media_line(fields::Media::Key, "KEY", k)),
    );
    if !card.logo.is_empty() {
        lines.push(fields::media_line(fields::Media::Logo, "LOGO", &card.logo));
    }
    if !card.sound.is_empty() {
        lines.push(fields::media_line(
            fields::Media::Sound,
            "SOUND",
            &card.sound,
        ));
    }
    lines.extend(fields::gender_line(&card.gender, &card.gender_identity));
    if !card.categories.is_empty() {
        lines.push(format!(
            "CATEGORIES:{}",
            card.categories
                .iter()
                .map(|c| escape(c))
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    if !card.role.is_empty() {
        lines.push(format!("ROLE:{}", escape(&card.role)));
    }
    lines.extend(fields::geo_line(&card.geo));
    if !card.tz.is_empty() {
        lines.push(fields::tz_line(&card.tz));
    }
    // The preferred first; several get their order as PREF.
    let langs: Vec<String> = card
        .langs
        .iter()
        .filter_map(|l| fields::language_tag(l))
        .collect();
    let ranked = langs.len() > 1;
    lines.extend(langs.iter().enumerate().map(|(i, l)| {
        if ranked {
            format!("LANG;PREF={}:{l}", (i + 1).min(100))
        } else {
            format!("LANG:{l}")
        }
    }));
    // RFC 6350 §6.9.
    lines.extend(card.fb_urls.iter().map(|u| format!("FBURL:{u}")));
    lines.extend(card.cal_uris.iter().map(|u| format!("CALURI:{u}")));
    lines.extend(card.cal_adr_uris.iter().map(|u| format!("CALADRURI:{u}")));
    lines.extend(
        card.client_pids
            .iter()
            .map(|(id, uri)| format!("CLIENTPIDMAP:{id};{uri}")),
    );
    // RFC 6715.
    for (property, list) in [
        ("EXPERTISE", &card.expertise),
        ("HOBBY", &card.hobbies),
        ("INTEREST", &card.interests),
    ] {
        lines.extend(list.iter().map(|(level, text)| {
            if level.trim().is_empty() {
                format!("{property}:{}", escape(text))
            } else {
                format!(
                    "{property};LEVEL={}:{}",
                    fields::param_text(&level.trim().to_ascii_lowercase(), false),
                    escape(text)
                )
            }
        }));
    }
    lines.extend(
        card.org_directories
            .iter()
            .map(|u| format!("ORG-DIRECTORY:{u}")),
    );
    // RFC 9555 §3.3.1.
    lines.extend(card.js_props.iter().map(|(pointer, json)| {
        format!(
            "JSPROP;JSPTR={}:{}",
            fields::param_text(pointer, true),
            escape(json)
        )
    }));
    if card.group {
        // Apple's form, which vCard 3 servers (iCloud too) keep.
        lines.push("X-ADDRESSBOOKSERVER-KIND:group".into());
        lines.extend(card.members.iter().map(|m| {
            if m.contains(':') {
                format!("X-ADDRESSBOOKSERVER-MEMBER:{m}")
            } else {
                format!("X-ADDRESSBOOKSERVER-MEMBER:urn:uuid:{m}")
            }
        }));
    }
    lines
}

/// A parameter value written safely: RFC 6868's caret escapes for `^`,
/// `"` and line breaks, quoted where it has `;`, `:` or `,`.
fn social_param(v: &str) -> String {
    fields::param_text(v, false)
}

/// A line's group (`item1` in `item1.EMAIL;…`), uppercase, if it has one.
fn group(head: &str) -> Option<String> {
    let name = head.split(';').next().unwrap_or("");
    name.rsplit_once('.').map(|(g, _)| g.to_ascii_uppercase())
}

/// An EMAIL line's address, as `parse_vcards` reads it.
fn email_value(value: &str) -> String {
    unescape(value)
        .trim()
        .trim_start_matches("mailto:")
        .to_owned()
}

/// A TEL line's number, as `parse_vcards` reads it.
fn phone_value(value: &str) -> String {
    unescape(value).trim().trim_start_matches("tel:").to_owned()
}

/// One card as vCard text. A card read from a server keeps every property
/// Picacho doesn't edit, and the lines of those it does edit whose value
/// didn't change, with their labels (`TYPE=work`, `pref`, Apple's
/// `item1.X-ABLabel`) and structure (`N`'s prefixes, middle names and
/// suffixes, `ORG`'s units). Only changed values are written anew.
pub fn write_vcard(card: &Card) -> String {
    let source = vcard_text(card);
    let original = unfold(&source);
    let before = read_vcards(&source).into_iter().next();
    // Kept from before these properties were read: they're as its vCard
    // has them, not taken out.
    let upgraded;
    let card = match &before {
        Some(b) if stale(card) => {
            let mut c = card.clone();
            take_fields(&mut c, b);
            upgraded = c;
            &upgraded
        }
        _ => card,
    };
    let Some(before) = before else {
        // Made here: nothing to keep.
        let mut out = String::from("BEGIN:VCARD\r\nVERSION:3.0\r\n");
        for line in own_lines(card) {
            out.push_str(&fold(&line));
        }
        if !card.uid.is_empty() {
            out.push_str(&fold(&format!("UID:{}", escape(&card.uid))));
        }
        out.push_str("END:VCARD\r\n");
        return out;
    };
    let name_same = before.name == card.name;
    let mut addresses_left: Vec<&String> = card.addresses.iter().collect();
    let mut members_left: Vec<&String> = card.members.iter().collect();
    let mut emails_left: Vec<&String> = card.emails.iter().collect();
    let mut phones_left: Vec<&String> = card.phones.iter().collect();
    let mut impps_left: Vec<&String> = card.impps.iter().collect();
    let mut urls_left: Vec<&String> = card.urls.iter().collect();
    let mut related_left: Vec<&(String, String)> = card.related.iter().collect();
    let mut pronouns_left: Vec<&String> = card.pronouns.iter().collect();
    let mut social_left: Vec<&(String, String)> = card.social.iter().collect();
    let mut contact_left: Vec<&String> = card.contact_uris.iter().collect();
    let mut keys_left: Vec<&String> = card.keys.iter().collect();
    let mut fb_left: Vec<&String> = card.fb_urls.iter().collect();
    let mut cal_left: Vec<&String> = card.cal_uris.iter().collect();
    let mut cal_adr_left: Vec<&String> = card.cal_adr_uris.iter().collect();
    let mut directories_left: Vec<&String> = card.org_directories.iter().collect();
    let mut expertise_left: Vec<&(String, String)> = card.expertise.iter().collect();
    let mut hobbies_left: Vec<&(String, String)> = card.hobbies.iter().collect();
    let mut interests_left: Vec<&(String, String)> = card.interests.iter().collect();
    let mut js_left: Vec<&(String, String)> = card.js_props.iter().collect();
    let mut alt_left: Vec<&(String, String)> = card.alt_names.iter().collect();
    // Takes a value from what's left, where it is there: then its line
    // stays as it was.
    fn take<T: PartialEq + ?Sized>(left: &mut Vec<&T>, v: &T) -> bool {
        match left.iter().position(|x| *x == v) {
            Some(i) => {
                left.remove(i);
                true
            }
            None => false,
        }
    }
    let mut kept: Vec<String> = Vec::new();
    let mut dropped_groups: Vec<String> = Vec::new();
    // Addresses and numbers not kept, with their PID (RFC 6350 §5.5):
    // (property, value, PID). One written in place of such a line keeps
    // it, so other apps see the same property changed.
    let mut dropped_pids: Vec<(String, String, String)> = Vec::new();
    // Whether the first line of each (property, ALTID) was kept: the
    // other forms of its value (RFC 6350 §5.4) go with it.
    let mut altids: Vec<((String, String), bool)> = Vec::new();
    // The name's own FN line: its ALTID, and where it is in `kept`.
    let mut name_altid: Option<String> = None;
    let mut main_fn: Option<usize> = None;
    let mut version = "VERSION:3.0".to_owned();
    let has = |p: &str, kept: &Vec<String>| {
        kept.iter()
            .any(|l| property(l.split(':').next().unwrap_or("")) == p)
    };
    for line in original.iter().filter(|l| !l.is_empty()) {
        let Some((head, value)) = split_content(line) else {
            continue;
        };
        let decoded = decoded_value(head, value);
        let value = decoded.as_str();
        let p = property(head);
        let altid = if phonetic(head) { None } else { altid_of(head) };
        let alternative = altid.as_ref().and_then(|a| {
            altids
                .iter()
                .find(|(k, _)| k.0 == p && &k.1 == a)
                .map(|(_, keep)| *keep)
        });
        let keep = match p.as_str() {
            "BEGIN" | "END" => false,
            // RFC 9554 §4.4: derived from the rest; never changed here.
            _ if derived(head) && p != "VERSION" => {
                if p == "FN" && alternative.is_none() {
                    name_altid = altid.clone();
                    main_fn = Some(kept.len());
                }
                true
            }
            // RFC 9554 §4.6: how another line is said stays with it.
            _ if phonetic(head) => true,
            "VERSION" => {
                version = line.clone();
                false
            }
            // The name in another language: kept while it's there.
            "FN" if alternative.is_some() => {
                let language = param_of(head, "LANGUAGE").unwrap_or_default();
                take(
                    &mut alt_left,
                    &(language, unescape(value).trim().to_owned()),
                )
            }
            _ if alternative.is_some() => alternative.unwrap_or_default(),
            "FN" => {
                name_altid = altid.clone();
                if name_same {
                    main_fn = Some(kept.len());
                }
                name_same
            }
            "N" => name_same,
            "ORG" => before.org == card.org,
            "NOTE" => before.note == card.note,
            "UID" => before.uid == card.uid,
            "EMAIL" => {
                let v = email_value(value);
                let same = before.email_types_of(&v) == card.email_types_of(&v);
                match emails_left.iter().position(|e| e.eq_ignore_ascii_case(&v)) {
                    Some(i) if same => {
                        emails_left.remove(i);
                        true
                    }
                    _ => false,
                }
            }
            "TEL" => {
                let v = phone_value(value);
                let same = before.phone_types_of(&v) == card.phone_types_of(&v);
                match phones_left.iter().position(|t| **t == v) {
                    Some(i) if same => {
                        phones_left.remove(i);
                        true
                    }
                    _ => false,
                }
            }
            "ADR" => {
                let v = address_of(head, value);
                let same = before.address_types_of(&v) == card.address_types_of(&v);
                match addresses_left.iter().position(|a| **a == v) {
                    Some(i) if same => {
                        addresses_left.remove(i);
                        true
                    }
                    _ => false,
                }
            }
            "KEY" => take(
                &mut keys_left,
                &fields::media_value(fields::Media::Key, head, value),
            ),
            "LOGO" => before.logo == card.logo,
            "SOUND" => before.sound == card.sound,
            "GENDER" => {
                before.gender == card.gender && before.gender_identity == card.gender_identity
            }
            "CATEGORIES" => before.categories == card.categories,
            "ROLE" => before.role == card.role,
            "GEO" => before.geo == card.geo,
            "TZ" => before.tz == card.tz,
            "LANG" => before.langs == card.langs,
            "FBURL" => take(&mut fb_left, &unescape(value).trim().to_owned()),
            "CALURI" => take(&mut cal_left, &unescape(value).trim().to_owned()),
            "CALADRURI" => take(&mut cal_adr_left, &unescape(value).trim().to_owned()),
            "ORG-DIRECTORY" => take(&mut directories_left, &unescape(value).trim().to_owned()),
            // PIDs on the card's lines name these: never taken off.
            "CLIENTPIDMAP" => true,
            "EXPERTISE" => take(&mut expertise_left, &leveled_value(head, value)),
            "HOBBY" => take(&mut hobbies_left, &leveled_value(head, value)),
            "INTEREST" => take(&mut interests_left, &leveled_value(head, value)),
            "JSPROP" => take(&mut js_left, &js_prop_value(head, value)),
            "BDAY" => birthday_value(value) == card.birthday,
            "PHOTO" => before.photo == card.photo,
            "KIND" | "X-ADDRESSBOOKSERVER-KIND" => {
                before.group == card.group && before.kind == card.kind
            }
            "NICKNAME" => before.nicknames == card.nicknames,
            "TITLE" => before.title == card.title,
            p if IMPP_NAMES.contains(&p) => take(&mut impps_left, &impp_uri(p, value)),
            "URL" => take(&mut urls_left, &unescape(value).trim().to_owned()),
            "ANNIVERSARY" | "X-ANNIVERSARY" => birthday_value(value) == card.anniversary,
            "RELATED" => take(&mut related_left, &related_value(head, value)),
            "PRONOUNS" => take(&mut pronouns_left, &unescape(value).trim().to_owned()),
            "GRAMGENDER" => before.gram_gender == card.gram_gender,
            "LANGUAGE" => before.language == card.language,
            "SOCIALPROFILE" | "X-SOCIALPROFILE" => {
                take(&mut social_left, &social_value(head, value))
            }
            "CREATED" => before.created == card.created,
            "BIRTHPLACE" => before.birth_place == card.birth_place,
            "DEATHPLACE" => before.death_place == card.death_place,
            "DEATHDATE" => birthday_value(value) == card.death_date,
            "CONTACT-URI" => take(&mut contact_left, &value.trim().to_owned()),
            "MEMBER" | "X-ADDRESSBOOKSERVER-MEMBER" => {
                let v = value.trim();
                let v = v.strip_prefix("urn:uuid:").unwrap_or(v);
                match members_left.iter().position(|m| m.as_str() == v) {
                    Some(i) => {
                        members_left.remove(i);
                        true
                    }
                    None => false,
                }
            }
            _ => true,
        };
        if let Some(a) = altid.filter(|_| alternative.is_none()) {
            altids.push(((p.clone(), a), keep));
        }
        if keep {
            kept.push(line.clone());
            continue;
        }
        if let Some(g) = group(head) {
            dropped_groups.push(g);
        }
        if matches!(p.as_str(), "EMAIL" | "TEL" | "ADR")
            && let (_, Some(pid)) = fields::without_param(head, "PID")
        {
            let v = match p.as_str() {
                "EMAIL" => email_value(value),
                "TEL" => phone_value(value),
                _ => address_of(head, value),
            };
            dropped_pids.push((p.clone(), v, pid));
        }
    }
    // The ALTID names in other languages share with the name.
    let altid = name_altid.unwrap_or_else(|| "1".to_owned());
    let altid_param = fields::param_text(&altid, false);
    let has_alts = !card.alt_names.is_empty();
    if has_alts
        && let Some(i) = main_fn
        && altid_of(kept[i].split(':').next().unwrap_or("")).is_none()
    {
        kept[i] = fields::with_param(&kept[i], "ALTID", &altid_param);
    }
    // A line written in place of one with a PID keeps it: the one of the
    // same value, else the first of its property left.
    let mut with_pid = |p: &str, value: &str, line: String| -> String {
        let same = |v: &str| {
            if p == "EMAIL" {
                v.eq_ignore_ascii_case(value)
            } else {
                v == value
            }
        };
        let at = dropped_pids
            .iter()
            .position(|(q, v, _)| q == p && same(v))
            .or_else(|| dropped_pids.iter().position(|(q, ..)| q == p));
        match at {
            Some(i) => {
                let (_, _, pid) = dropped_pids.remove(i);
                fields::with_param(&line, "PID", &pid)
            }
            None => line,
        }
    };
    // A label (`item1.X-ABLabel`) whose address or number went goes too.
    kept.retain(|l| {
        let head = l.split(':').next().unwrap_or("");
        match group(head) {
            Some(g) if dropped_groups.contains(&g) => !property(head).starts_with("X-AB"),
            _ => true,
        }
    });
    // What changed, or wasn't there, written from the card's fields.
    let mut added: Vec<String> = Vec::new();
    let mut pids = fields::PidMaker::new(&original, &before.client_pids);
    for line in own_lines(card) {
        let p = property(line.split(':').next().unwrap_or(""));
        let (head, value) = split_content(&line).unwrap_or((&line, ""));
        let line = match p.as_str() {
            "FN" if param_of(head, "LANGUAGE").is_some() => {
                let alt = (
                    param_of(head, "LANGUAGE").unwrap_or_default(),
                    unescape(value).trim().to_owned(),
                );
                if alt_left.contains(&&alt) {
                    added.push(fields::with_param(&line, "ALTID", &altid_param));
                }
                continue;
            }
            "FN" if has_alts => fields::with_param(&line, "ALTID", &altid_param),
            "EMAIL" | "TEL" | "ADR" => {
                let v = match p.as_str() {
                    "EMAIL" => email_value(value),
                    "TEL" => phone_value(value),
                    _ => address_line(value),
                };
                let wanted = match p.as_str() {
                    "EMAIL" => emails_left.iter().any(|e| e.eq_ignore_ascii_case(&v)),
                    "TEL" => phones_left.iter().any(|t| **t == v),
                    _ => addresses_left.iter().any(|a| **a == v),
                };
                if wanted {
                    added.push(pids.with_pid(with_pid(&p, &v, line.clone())));
                }
                continue;
            }
            _ => line.clone(),
        };
        let (head, value) = split_content(&line).unwrap_or((&line, ""));
        let wanted = match p.as_str() {
            "FN" => main_fn.is_none(),
            "N" => !has(&p, &kept),
            "ORG" => !has("ORG", &kept),
            "NOTE" => !has("NOTE", &kept),
            "BDAY" => !has("BDAY", &kept),
            "PHOTO" => !has("PHOTO", &kept),
            "X-ADDRESSBOOKSERVER-KIND" | "KIND" => {
                !has("X-ADDRESSBOOKSERVER-KIND", &kept) && !has("KIND", &kept)
            }
            "NICKNAME" | "TITLE" => !has(&p, &kept),
            "IMPP" => impps_left
                .iter()
                .any(|i| Some(i.as_str()) == line.split_once(':').map(|(_, v)| v)),
            "URL" => urls_left
                .iter()
                .any(|u| Some(u.as_str()) == line.split_once(':').map(|(_, v)| v)),
            "X-ANNIVERSARY" => !has("ANNIVERSARY", &kept) && !has("X-ANNIVERSARY", &kept),
            "RELATED" => {
                let (head, value) = line.split_once(':').unwrap_or((&line, ""));
                related_left.contains(&&related_value(head, value))
            }
            "PRONOUNS" => {
                let v = unescape(line.split_once(':').map_or("", |(_, v)| v));
                pronouns_left.iter().any(|p| **p == v)
            }
            "SOCIALPROFILE" => {
                let (head, value) = line.split_once(':').unwrap_or((&line, ""));
                social_left.contains(&&social_value(head, value))
            }
            "CONTACT-URI" => {
                let v = line.split_once(':').map_or("", |(_, v)| v);
                contact_left.iter().any(|u| u.as_str() == v)
            }
            "GRAMGENDER" | "LANGUAGE" | "CREATED" | "BIRTHPLACE" | "DEATHPLACE" | "DEATHDATE"
            | "LOGO" | "SOUND" | "GENDER" | "CATEGORIES" | "ROLE" | "GEO" | "TZ" | "LANG" => {
                !has(&p, &kept)
            }
            "CLIENTPIDMAP" => {
                let pair = value.split_once(';').map(|(i, u)| (i.trim(), u.trim()));
                !kept.iter().any(|l| {
                    property(l.split(':').next().unwrap_or("")) == "CLIENTPIDMAP"
                        && l.split_once(':')
                            .and_then(|(_, v)| v.split_once(';'))
                            .map(|(i, u)| (i.trim(), u.trim()))
                            == pair
                })
            }
            "KEY" => keys_left.contains(&&fields::media_value(fields::Media::Key, head, value)),
            "FBURL" => fb_left.iter().any(|u| u.as_str() == value),
            "CALURI" => cal_left.iter().any(|u| u.as_str() == value),
            "CALADRURI" => cal_adr_left.iter().any(|u| u.as_str() == value),
            "ORG-DIRECTORY" => directories_left.iter().any(|u| u.as_str() == value),
            "EXPERTISE" => expertise_left.contains(&&leveled_value(head, value)),
            "HOBBY" => hobbies_left.contains(&&leveled_value(head, value)),
            "INTEREST" => interests_left.contains(&&leveled_value(head, value)),
            "JSPROP" => js_left.contains(&&js_prop_value(head, value)),
            "X-ADDRESSBOOKSERVER-MEMBER" => {
                let v = line.split_once(':').map_or("", |(_, v)| v);
                let v = v.strip_prefix("urn:uuid:").unwrap_or(v);
                members_left.iter().any(|m| m.as_str() == v)
            }
            _ => true,
        };
        if wanted {
            added.push(line);
        }
    }
    added.extend(pids.map_line());
    if !card.uid.is_empty() && !has("UID", &kept) {
        added.push(format!("UID:{}", escape(&card.uid)));
    }
    let mut out = String::from("BEGIN:VCARD\r\n");
    out.push_str(&fold(&version));
    for line in kept.iter().chain(&added) {
        out.push_str(&fold(line));
    }
    out.push_str("END:VCARD\r\n");
    // A vCard 4.0 card keeps its version's syntax for what was written
    // anew (no ENCODING=b, KIND and MEMBER rather than Apple's).
    if version.trim().eq_ignore_ascii_case("VERSION:4.0") {
        return to_vcard4(&out);
    }
    out
}

/// Cards written as one vCard file, which address books everywhere import.
pub fn write_vcards(cards: &[Card]) -> String {
    cards.iter().map(write_vcard).collect()
}

/// Cards written as one vCard 2.1 file, for phones, car kits and older
/// apps that read nothing newer (`vcard21::from_v3`).
pub fn write_vcards21(cards: &[Card]) -> String {
    cards
        .iter()
        .map(|card| vcard21::from_v3(&write_vcard(card)))
        .collect()
}

/// Where and how to reach a CardDAV server.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Server {
    /// The address the person gave: the server, or an address book on it.
    pub url: String,
    pub user: String,
    /// The address book new contacts go to, once found.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub book: String,
    /// Contacts kept by one of the mail accounts' JMAP servers (JMAP for
    /// Contacts) instead of a CardDAV server: that account's id here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub jmap_account: String,
    /// Contacts kept by Exchange, reached through one of the mail
    /// accounts' Microsoft Graph sign-in: that account's id here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub graph_account: String,
    /// Kept by Exchange Server, reached through one of the mail accounts'
    /// Exchange Web Services sign-in: that account's id here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ews_account: String,
    /// Each address book's state when last read: its sync token (RFC 6578)
    /// or ctag, so an unchanged book costs no download and a changed one
    /// only what changed.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub states: std::collections::BTreeMap<String, dav::State>,
    /// The book new cards go to takes only vCard 4.0
    /// (`supported-address-data`): new cards are written that way.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vcard4: bool,
    /// The largest card that book takes, in octets (`max-resource-size`);
    /// 0 where it doesn't say.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub max_size: u64,
    /// What each address book takes, by href (RFC 6352 §6.2.2
    /// `supported-address-data`, §6.2.3 `max-resource-size`): a card is
    /// saved by its own book's, not the one new cards go to.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub books: std::collections::BTreeMap<String, BookLimits>,
    /// Signs in as one of the mail accounts does (by its id), as
    /// `caldav::Server::mail_account`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mail_account: String,
    /// The secret given is an OAuth access token, sent as Bearer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bearer: bool,
    /// Contacts kept by Google, reached through the Google People API with
    /// one of the mail accounts' OAuth sign-in: that account's id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub google_account: String,
    /// Contacts kept by Proton, reached through a Proton (without Bridge)
    /// mail account's session and keys: that account's id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub proton_account: String,
    /// Contacts kept by Tuta, reached through a Tuta mail account's session
    /// and keys: that account's id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tuta_account: String,
    /// Contacts kept sealed by Pinal Mail, reached through a zero-access
    /// Pinal account's sign-in and keys (`sync::za`): that account's id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pinal_account: String,
    /// An LDAP directory (`url` is its `ldap://` or `ldaps://` address,
    /// `user` the DN it signs in as): read-only, searched, and its people
    /// kept for offline use (`sync::ldap`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ldap: Option<super::ldap::Directory>,
    /// The CardDAV server's directories (`directory::directories`): the
    /// principal's `directory-gateway` address books and those marked
    /// `directory`. Searched, never read whole.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub directories: Vec<String>,
    /// Its directories aren't asked as recipients are typed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub directory_quiet: bool,
}

impl Server {
    /// The mail account it signs in as, if it shares one's sign-in.
    pub fn account(&self) -> Option<&str> {
        [
            &self.mail_account,
            &self.jmap_account,
            &self.graph_account,
            &self.ews_account,
            &self.google_account,
            &self.proton_account,
            &self.tuta_account,
            &self.pinal_account,
        ]
        .into_iter()
        .find(|a| !a.is_empty())
        .map(String::as_str)
    }
}
/// The DAV client for `server`, signed in with `password`, or with it as a
/// Bearer token where the server takes one.
/// The contacts server's DAV client, for what works on any collection
/// (WebDAV Push, `dav::push`).
pub fn dav_client(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<dav::Client> {
    client(server, password, tls)
}

fn client(server: &Server, password: &str, tls: crate::sync::trust::Tls) -> Result<dav::Client> {
    if server.bearer {
        dav::Client::with_token(&server.user, password, tls)
    } else {
        dav::Client::new(&server.user, password, tls)
    }
}
fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// What one address book takes.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BookLimits {
    /// Only vCard 4.0 (RFC 6352 §6.2.2).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vcard4: bool,
    /// The largest card in octets; 0 where it doesn't say (§6.2.3).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub max_size: u64,
    /// The form cards are read and written in, where the book takes only
    /// another than vCard text: jCard (`application/vcard+json`, RFC 7095)
    /// or xCard (`application/vcard+xml`, RFC 6351). Empty: `text/vcard`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub data_type: String,
    /// The vCard version asked for where cards are read as vCard text
    /// (RFC 6352 §10.4 `address-data`'s `version`): 4.0 where the book
    /// lists it, else 3.0 where it lists that; empty where it lists no
    /// vCard text version (asked without one, as the server keeps them).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// Where the book takes new cards it names itself (RFC 5995).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub add_member: String,
    /// Its name (`displayname`), for choosing it and showing what's in it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Whether this account may add to it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub writable: bool,
    /// What its owner says it's for (`addressbook-description`, RFC 6352
    /// §6.2.1), where it says.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Its place among the account's, where the server keeps its home in an
    /// order people chose (RFC 3648).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<usize>,
    /// Whose it is, by address, where another zero-access Pinal account
    /// shares it with this one: left rather than deleted, never shared on.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub shared_by: String,
}
impl Server {
    /// The books in the order the server keeps them, those it keeps in
    /// none after them by address.
    pub fn books_in_order(&self) -> Vec<(&String, &BookLimits)> {
        let mut books: Vec<_> = self.books.iter().collect();
        books.sort_by_key(|(_, b)| (b.place.is_none(), b.place));
        books
    }
    /// The limits of the book `href` is in (a card's href, or a book's),
    /// else those of the book new cards go to.
    pub fn limits_for(&self, href: &str) -> BookLimits {
        self.books
            .iter()
            .filter(|(book, _)| {
                url::Url::parse(book)
                    .is_ok_and(|b| href == book.as_str() || dav::in_collection(href, &b))
            })
            .map(|(_, l)| l.clone())
            .next()
            .unwrap_or(BookLimits {
                vcard4: self.vcard4,
                max_size: self.max_size,
                ..Default::default()
            })
    }
}
/// A collection's limits as an address book's.
fn book_limits(b: &dav::Collection) -> BookLimits {
    let takes = |ty: &str| {
        b.address_types.iter().any(|t| {
            t.split_whitespace()
                .next()
                .is_some_and(|k| k.eq_ignore_ascii_case(ty))
        })
    };
    // RFC 6352 §6.2.2: vCard text where it lists nothing, or lists it;
    // else jCard, else xCard.
    let data_type = if b.address_types.is_empty() || takes("text/vcard") {
        ""
    } else if takes(jcal::JCARD_TYPE) {
        jcal::JCARD_TYPE
    } else if takes(jcal::XCARD_TYPE) {
        jcal::XCARD_TYPE
    } else {
        ""
    };
    BookLimits {
        vcard4: (!b.vcard_versions.is_empty() && !b.vcard_versions.iter().any(|v| v == "3.0"))
            || !data_type.is_empty(),
        max_size: b.max_size,
        data_type: data_type.to_owned(),
        version: if data_type.is_empty() {
            text_version(&b.address_types).to_owned()
        } else {
            String::new()
        },
        add_member: b
            .add_member
            .as_ref()
            .map(|u| u.to_string())
            .unwrap_or_default(),
        name: b.name.clone(),
        writable: b.writable,
        description: b.description.clone(),
        place: None,
        shared_by: String::new(),
    }
}

/// The vCard text version to ask a book for, of the `text/vcard` ones its
/// `supported-address-data` lists (RFC 6352 §6.2.2): 4.0, which carries
/// what 3.0 can't (KIND, MEMBER, PREF, ANNIVERSARY) and which a server
/// keeping 4.0 cards may otherwise turn into 3.0, else 3.0. Empty where
/// it lists neither.
fn text_version(address_types: &[String]) -> &'static str {
    let listed = |version: &str| {
        address_types.iter().any(|t| {
            let mut w = t.split_whitespace();
            w.next()
                .is_some_and(|k| k.eq_ignore_ascii_case("text/vcard"))
                && w.next() == Some(version)
        })
    };
    if listed("4.0") {
        "4.0"
    } else if listed("3.0") {
        "3.0"
    } else {
        ""
    }
}

impl BookLimits {
    /// The `address-data` element a book's cards are asked for with: in
    /// its form, as vCard text in `version` where it has one.
    fn element(&self) -> String {
        if self.data_type.is_empty() && !self.version.is_empty() {
            dav::data_element_with("address-data", "text/vcard", &self.version, "")
        } else {
            dav::data_element("address-data", &self.data_type)
        }
    }
    /// `run` with the book's `address-data` element; where the server
    /// refuses the version asked for, once more without it.
    fn ask<T>(&self, run: impl Fn(&str) -> Result<T>) -> Result<T> {
        match run(&self.element()) {
            Err(e) if !self.version.is_empty() && refused(&e) => {
                run(&dav::data_element("address-data", &self.data_type))
            }
            other => other,
        }
    }
}

/// Whether the server refused what a report asked of the data (an
/// element or version it won't do), rather than failing otherwise.
fn refused(e: &anyhow::Error) -> bool {
    e.is::<dav::Forbidden>()
        || e.downcast_ref::<dav::Answered>()
            .is_some_and(|a| matches!(a.status().as_u16(), 400 | 415 | 422 | 501))
}

/// A book's cards matching `query` (with `<c:address-data/>` where the
/// data element goes), asked for in its form.
fn list_book(
    client: &dav::Client,
    href: &url::Url,
    limits: &BookLimits,
    query: &str,
) -> Result<Vec<dav::Resource>> {
    limits.ask(|element| {
        client.list(
            href,
            &query.replace("<c:address-data/>", element),
            "address-data",
        )
    })
}

/// The cards of a resource read from a book, its jCard or xCard (RFC
/// 7095, RFC 6351) read as vCard first.
fn resource_cards(limits: &BookLimits, resource: &dav::Resource) -> Vec<Card> {
    let text = if limits.data_type.is_empty() {
        resource.data.clone()
    } else {
        jcal::to_text(&limits.data_type, &resource.data).unwrap_or_else(|_| resource.data.clone())
    };
    let mut cards = parse_vcards(&text);
    for card in &mut cards {
        card.href = resource.href.to_string();
        card.etag = resource.etag.clone();
    }
    cards
}

/// A card written as vCard 3.0, as vCard 4.0 (RFC 6350) for a book that
/// takes nothing else: VERSION, a photo as a data URI, a group's
/// KIND/MEMBER instead of Apple's X-ADDRESSBOOKSERVER ones, and no N
/// requirement (kept anyway; it is allowed).
pub fn to_vcard4(text: &str) -> String {
    let mut out = String::new();
    for line in unfold(text) {
        let upper = line.to_ascii_uppercase();
        let line = if upper.starts_with("VERSION:") {
            "VERSION:4.0".to_owned()
        } else if let Some(rest) = upper.strip_prefix("X-ADDRESSBOOKSERVER-KIND:") {
            format!("KIND:{}", rest.to_ascii_lowercase())
        } else if upper.starts_with("X-ADDRESSBOOKSERVER-MEMBER:") {
            format!("MEMBER:{}", &line["X-ADDRESSBOOKSERVER-MEMBER:".len()..])
        } else if upper.starts_with("PHOTO;ENCODING=B;TYPE=") {
            // PHOTO;ENCODING=b;TYPE=JPEG:<data> → PHOTO:data:image/jpeg;base64,<data>
            let (head, data) = line.split_once(':').unwrap_or((&line, ""));
            let kind = head
                .rsplit('=')
                .next()
                .unwrap_or("jpeg")
                .to_ascii_lowercase();
            format!("PHOTO:data:image/{kind};base64,{data}")
        } else if upper.starts_with("PHOTO;VALUE=URI:") {
            format!("PHOTO:{}", &line["PHOTO;VALUE=uri:".len()..])
        } else if let Some(md) = upper.strip_prefix("BDAY;X-APPLE-OMIT-YEAR=1604:1604-") {
            format!("BDAY:--{}", md.replace('-', ""))
        } else if upper.starts_with("X-ANNIVERSARY:") {
            // RFC 6350 §6.2.6.
            format!("ANNIVERSARY:{}", &line["X-ANNIVERSARY:".len()..])
        } else if let Some(v4) = fields::media_line_v4(&line).or_else(|| fields::geo_line_v4(&line))
        {
            v4
        } else if let Some((head, value)) = split_content(&line)
            && upper.contains("PREF")
            && let Some(head) = fields::pref_v4(head)
        {
            // RFC 6350 §5.3: PREF in place of 3.0's TYPE=pref.
            format!("{head}:{value}")
        } else {
            line
        };
        out.push_str(&fold(&line));
    }
    out
}

/// vCard 4.0's properties that 3.0 has no name for, given an `X-` one.
const V4_ONLY: &[&str] = &[
    "CLIENTPIDMAP",
    "LANG",
    "XML",
    "CALADRURI",
    "CALURI",
    "FBURL",
    "RELATED",
    "BIRTHPLACE",
    "DEATHPLACE",
    "DEATHDATE",
    "EXPERTISE",
    "HOBBY",
    "INTEREST",
    "ORG-DIRECTORY",
    "CONTACT-URI",
    "CREATED",
    "GRAMGENDER",
    "LANGUAGE",
    "PRONOUNS",
    "SOCIALPROFILE",
    "GENDER",
];

/// A content line's head split at semicolons outside quotes.
fn head_parts(head: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut quoted = false;
    let mut at = 0;
    for (i, c) in head.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                out.push(&head[at..i]);
                at = i + 1;
            }
            _ => {}
        }
    }
    out.push(&head[at..]);
    out
}

/// A vCard 4.0 card (or several) as vCard 3.0 (RFC 2426), for an app
/// asking for 3.0 (RFC 6352 §10.4 `address-data`'s `version`): what
/// `to_vcard4` turns into 4.0's forms turned back (KIND and MEMBER as
/// Apple's, ANNIVERSARY, a year-less BDAY, data URIs as `ENCODING=b`,
/// `geo:` URIs, PREF as `TYPE=pref`), a `tel:` URI as the number, 4.0's
/// own properties as `X-` ones, and an empty N where there's none (3.0
/// requires one). Text that isn't vCard 4.0 is given back as it is.
pub fn to_vcard3(text: &str) -> String {
    let lines = unfold(text);
    if !lines
        .iter()
        .any(|l| l.trim().eq_ignore_ascii_case("VERSION:4.0"))
    {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut has_n = false;
    for line in lines {
        let Some((head, value)) = split_content(&line) else {
            out.push_str(&fold(&line));
            continue;
        };
        let parts = head_parts(head);
        let full_name = parts[0];
        let (group, name) = match full_name.rsplit_once('.') {
            Some((g, n)) => (format!("{g}."), n.to_ascii_uppercase()),
            None => (String::new(), full_name.to_ascii_uppercase()),
        };
        let mut params: Vec<String> = Vec::new();
        let mut types: Vec<String> = Vec::new();
        let mut value_uri = false;
        for p in &parts[1..] {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            match k.trim().to_ascii_uppercase().as_str() {
                "PREF" => {
                    if v.trim() == "1" {
                        types.push("pref".into());
                    }
                }
                "TYPE" => types.extend(
                    v.trim_matches('"')
                        .split(',')
                        .map(|t| t.trim().to_owned())
                        .filter(|t| !t.is_empty()),
                ),
                "VALUE" if v.eq_ignore_ascii_case("uri") => value_uri = true,
                // 4.0's own: PID and ALTID say nothing to 3.0.
                "PID" | "ALTID" => {}
                _ => params.push((*p).to_owned()),
            }
        }
        let mut name = name;
        let mut value = value.to_owned();
        match name.as_str() {
            "BEGIN" | "END" => {}
            "VERSION" => value = "3.0".into(),
            "N" => has_n = true,
            "KIND" => {
                name = "X-ADDRESSBOOKSERVER-KIND".into();
            }
            "MEMBER" => name = "X-ADDRESSBOOKSERVER-MEMBER".into(),
            "ANNIVERSARY" => name = "X-ANNIVERSARY".into(),
            "BDAY" => {
                let digits: String = value.trim().trim_start_matches("--").replace('-', "");
                if value.trim().starts_with("--")
                    && digits.len() == 4
                    && digits.chars().all(|c| c.is_ascii_digit())
                {
                    params.push("X-APPLE-OMIT-YEAR=1604".into());
                    value = format!("1604-{}-{}", &digits[..2], &digits[2..]);
                }
            }
            "TEL" => {
                if let Some(number) = value.trim().strip_prefix("tel:") {
                    value = number.to_owned();
                    value_uri = false;
                }
            }
            "GEO" => {
                if let Some(line) = fields::geo_line(value.trim()) {
                    value = line["GEO:".len()..].to_owned();
                }
            }
            "PHOTO" | "LOGO" | "SOUND" | "KEY" => {
                let data = value
                    .trim()
                    .strip_prefix("data:")
                    .and_then(|d| d.split_once(";base64,"));
                if let Some((media, data)) = data {
                    let sub = media
                        .rsplit('/')
                        .next()
                        .unwrap_or(media)
                        .to_ascii_uppercase();
                    let token = match sub.as_str() {
                        "PGP-KEYS" => "PGP".to_owned(),
                        "PKIX-CERT" | "X-X509-CA-CERT" | "X-X509-USER-CERT" => "X509".to_owned(),
                        _ => sub,
                    };
                    params.push("ENCODING=b".into());
                    types = vec![token];
                    value = data.trim().to_owned();
                    value_uri = false;
                } else {
                    value_uri = true;
                }
            }
            n if V4_ONLY.contains(&n) => name = format!("X-{n}"),
            _ => {}
        }
        let mut head = format!("{group}{name}");
        for p in &params {
            head.push(';');
            head.push_str(p);
        }
        if !types.is_empty() {
            types.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
            head.push_str(";TYPE=");
            head.push_str(&types.join(","));
        }
        if value_uri {
            head.push_str(";VALUE=uri");
        }
        if name == "END" && !has_n {
            out.push_str(&fold("N:;;;;"));
        }
        if name == "END" {
            has_n = false;
        }
        out.push_str(&fold(&format!("{head}:{value}")));
    }
    out
}

const QUERY: &str = "<?xml version=\"1.0\"?><c:addressbook-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:carddav\"><d:prop><d:getetag/><c:address-data/></d:prop></c:addressbook-query>";

/// An addressbook-query (RFC 6352 §8.6) for the cards whose `properties`
/// (`FN`, `EMAIL`, `NICKNAME`, `TEL`…) contain `text`: any of them
/// (`anyof`), compared without case (`i;unicode-casemap`, RFC 5051;
/// `match-type` contains, RFC 6352 §10.5.4).
/// At most `limit` cards (§8.6.1), so a huge book isn't read whole.
pub fn search_query(properties: &[&str], text: &str, limit: Option<u32>) -> String {
    search_query_matching(properties, text, limit, "contains")
}
/// `search_query` with another `match-type` (RFC 6352 §10.5.4:
/// `equals`, `contains`, `starts-with`, `ends-with`).
pub fn search_query_matching(
    properties: &[&str],
    text: &str,
    limit: Option<u32>,
    match_type: &str,
) -> String {
    let match_type = match match_type {
        "equals" | "starts-with" | "ends-with" => match_type,
        _ => "contains",
    };
    let filters: String = properties
        .iter()
        .map(|p| {
            format!(
                "<c:prop-filter name=\"{}\"><c:text-match collation=\"i;unicode-casemap\" match-type=\"{match_type}\">{}</c:text-match></c:prop-filter>",
                xml_text(&p.to_ascii_uppercase()),
                xml_text(text)
            )
        })
        .collect();
    let limit = limit.map_or(String::new(), |n| {
        format!("<c:limit><c:nresults>{n}</c:nresults></c:limit>")
    });
    format!(
        "<?xml version=\"1.0\"?><c:addressbook-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:carddav\"><d:prop><d:getetag/><c:address-data/></d:prop><c:filter test=\"anyof\">{filters}</c:filter>{limit}</c:addressbook-query>"
    )
}
fn xml_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The cards in every address book whose name, nickname or email address
/// contains `text`, as the server finds them (RFC 6352 §8.6): for
/// address books too large to read whole, and directories (such as an
/// organization's) that list only what is asked for.
pub fn search(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    text: &str,
    limit: u32,
) -> Result<Vec<Card>> {
    ensure!(
        !text.trim().is_empty(),
        t!("sync-carddav-write-something-to-look-for")
    );
    let client = client(server, password, tls)?;
    let (books, directories) = discover_books(&client, server, true)?;
    let query = search_query(&["FN", "NICKNAME", "EMAIL"], text.trim(), Some(limit));
    let mut out = Vec::new();
    for book in books.iter().filter(|b| !b.directory) {
        let limits = book_limits(book);
        for resource in list_book(&client, &book.href, &limits, &query)? {
            out.extend(resource_cards(&limits, &resource));
        }
        if out.len() >= limit as usize {
            out.truncate(limit as usize);
            return Ok(out);
        }
    }
    let left = limit.saturating_sub(out.len() as u32);
    let found = directory::search_all(&client, &directories, text.trim(), left, "contains");
    match found {
        Ok(found) => out.extend(found),
        // The books' people are there even where a directory failed.
        Err(e) if out.is_empty() => return Err(e),
        Err(_) => {}
    }
    out.truncate(limit as usize);
    Ok(out)
}

/// The account's address books, and its directories: the principal's
/// directory gateways and the books marked directory
/// (`directory::directories`). Where the address given is itself a book
/// or home, the principal is asked for its gateways only with `look`;
/// otherwise those found before (`Server::directories`) are kept.
fn discover_books(
    client: &dav::Client,
    server: &Server,
    look: bool,
) -> Result<(Vec<dav::Collection>, Vec<String>)> {
    let (books, gateways) = dav::discover_with(
        client,
        &server.url,
        "carddav",
        "addressbook",
        "addressbook-home-set",
        dav::CARDDAV,
        Some(dav::Also {
            property: "directory-gateway",
            when_given_directly: look,
        }),
    )?;
    let gateways = gateways.unwrap_or_else(|| {
        server
            .directories
            .iter()
            .filter_map(|d| url::Url::parse(d).ok())
            .filter(|d| url::Url::parse(&server.url).is_ok_and(|given| dav::same_site(d, &given)))
            .collect()
    });
    let directories = directory::directories(&books, &gateways);
    Ok((books, directories))
}

/// Reads every address book the account can see, whole. Returns the
/// cards, each with its href and ETag, and the address book new cards go to
/// (the first one the account may write to).
#[cfg(test)]
pub fn fetch(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<(Vec<Card>, String)> {
    let fetched = fetch_changes(server, password, tls, &[])?;
    Ok((fetched.cards, fetched.book))
}

/// What `fetch_changes` found.
pub struct Fetched {
    /// Every card on the server.
    pub cards: Vec<Card>,
    /// The address book new cards go to.
    pub book: String,
    /// Each address book's state now, for the next sync.
    pub states: std::collections::BTreeMap<String, dav::State>,
    /// What that book takes (`Server::vcard4`, `Server::max_size`).
    pub vcard4: bool,
    pub max_size: u64,
    /// What every book takes, by href (`Server::books`).
    pub books: std::collections::BTreeMap<String, BookLimits>,
    /// The server's directories (`Server::directories`).
    pub directories: Vec<String>,
}

/// Reads the address books, downloading only what changed since `known`
/// (the cards read last time) where the server can say: by sync token
/// (RFC 6578), else not at all for a book whose ctag is the same.
pub fn fetch_changes(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    known: &[Card],
) -> Result<Fetched> {
    let client = client(server, password, tls)?;
    // Asked for where the address given is a book itself only when
    // reading it the first time: each sync would cost two requests more.
    let (all, directories) = discover_books(&client, server, known.is_empty())?;
    // A directory is searched, never read whole.
    let books: Vec<dav::Collection> = all.into_iter().filter(|b| !b.directory).collect();
    let mut cards = Vec::new();
    let mut states = std::collections::BTreeMap::new();
    for book in &books {
        let key = book.href.to_string();
        let before: Vec<&Card> = known
            .iter()
            .filter(|c| dav::in_collection(&c.href, &book.href))
            .collect();
        let previous = server.states.get(&key).filter(|_| !known.is_empty());
        let limits = book_limits(book);
        let read = dav::read_collection(
            &client,
            book,
            previous,
            &before
                .iter()
                .map(|c| (c.href.clone(), c.etag.clone()))
                .collect::<Vec<_>>(),
            |c| list_book(c, &book.href, &limits, QUERY),
            |c, hrefs| {
                limits.ask(|element| {
                    c.multiget_element(
                        &book.href,
                        "addressbook-multiget",
                        dav::CARDDAV,
                        "address-data",
                        element,
                        hrefs,
                    )
                })
            },
        )?;
        // Cards kept as they were, then those read anew.
        cards.extend(
            before
                .into_iter()
                .filter(|c| read.kept.contains(&c.href))
                .cloned(),
        );
        for resource in read.fetched {
            cards.extend(resource_cards(&limits, &resource));
        }
        states.insert(key, read.state);
    }
    let writable = books.iter().find(|b| b.writable);
    let book = writable.map(|b| b.href.to_string()).unwrap_or_default();
    let chosen = writable.map(book_limits).unwrap_or_default();
    Ok(Fetched {
        cards,
        book,
        states,
        vcard4: chosen.vcard4,
        max_size: chosen.max_size,
        books: books
            .iter()
            .enumerate()
            .map(|(place, b)| {
                let mut limits = book_limits(b);
                limits.place = b.ordered_home.as_ref().map(|_| place);
                (b.href.to_string(), limits)
            })
            .collect(),
        directories,
    })
}

/// Makes an address book named `name` in the account's address book home.
/// Returns its address.
pub fn create_book(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    name: &str,
) -> Result<String> {
    let client = client(server, password, tls)?;
    let home = client.home(&server.url, "carddav", "addressbook-home-set", dav::CARDDAV)?;
    let href = dav::new_href(&home, &uuid::Uuid::new_v4().to_string(), "x")?;
    let href = url::Url::parse(&format!("{}/", href.as_str().trim_end_matches(".x")))?;
    client.make_address_book(&home, &href, name, &dav::CollectionSetup::default())?;
    Ok(href.to_string())
}

/// The address books, by href and name, for choosing among them.
pub fn books(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Vec<(String, String, bool)>> {
    let client = client(server, password, tls)?;
    Ok(dav::discover(
        &client,
        &server.url,
        "carddav",
        "addressbook",
        "addressbook-home-set",
        dav::CARDDAV,
    )?
    .into_iter()
    .filter(|b| !b.directory)
    .map(|b| (b.href.to_string(), b.name, b.writable))
    .collect())
}
/// The account's storage on the contacts server, used and left in
/// octets, where it says (RFC 4331 on the address book home).
pub fn quota(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Option<(u64, u64)>> {
    let client = client(server, password, tls)?;
    let home = client.home(&server.url, "carddav", "addressbook-home-set", dav::CARDDAV)?;
    client.quota(&home)
}
/// Renames an address book (PROPPATCH).
pub fn rename_book(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    href: &str,
    name: &str,
) -> Result<()> {
    ensure!(
        !name.trim().is_empty(),
        t!("sync-carddav-give-the-address-book-a-name")
    );
    client(server, password, tls)?.rename_collection(&url::Url::parse(href)?, name.trim(), "")
}
/// Deletes an address book and its cards.
pub fn delete_book(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    href: &str,
) -> Result<()> {
    client(server, password, tls)?.delete_collection(&url::Url::parse(href)?)
}

/// Moves a card to address book `book` on the same server (MOVE, RFC 4918
/// §9.9), keeping its name there. Returns it as kept there.
pub fn move_card(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    card: &Card,
    book: &str,
) -> Result<Card> {
    let from = url::Url::parse(&card.href)?;
    let name = from
        .path_segments()
        .and_then(|mut s| s.next_back())
        .filter(|n| !n.is_empty())
        .ok_or_else(|| anyhow::anyhow!(t!("sync-carddav-no-resource-name").to_owned()))?
        .to_owned();
    let mut to = url::Url::parse(book)?;
    if !to.path().ends_with('/') {
        to.set_path(&format!("{}/", to.path()));
    }
    let to = to.join(&name)?;
    let etag = client(server, password, tls)?.transfer(&from, &to, &card.etag, false)?;
    Ok(Card {
        href: to.to_string(),
        etag,
        ..card.clone()
    })
}

/// Saves a card on the server: a new one in `book`, or a change to the
/// one at its href (if it is still the version with its ETag). Returns the
/// card as saved, with its href and new ETag.
pub fn save(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    card: &Card,
) -> Result<Card> {
    let client = client(server, password, tls)?;
    let mut saved = card.clone();
    let href = if card.href.is_empty() {
        ensure!(
            !server.book.is_empty(),
            t!("sync-carddav-no-address-book-on-the-server")
        );
        dav::new_href(&url::Url::parse(&server.book)?, &card.uid, "vcf")?
    } else {
        url::Url::parse(&card.href)?
    };
    let limits = server.limits_for(href.as_str());
    let mut text = write_vcard(card);
    // A new card for a book that only takes vCard 4.0; edited ones keep
    // the version they came in.
    if card.href.is_empty() && limits.vcard4 {
        text = to_vcard4(&text);
    }
    if limits.max_size > 0 && text.len() as u64 > limits.max_size {
        bail!(t!(
            "sync-carddav-this-contact-is-too-large-for",
            kilobytes = limits.max_size / 1024
        ));
    }
    // A book taking only jCard or xCard (RFC 7095, RFC 6351) is written
    // in that form.
    let (content_type, body) = if limits.data_type.is_empty() {
        (text_content_type(&text), text.clone())
    } else {
        (
            limits.data_type.as_str(),
            jcal::from_text(&limits.data_type, &text)?,
        )
    };
    // RFC 6350 §10.1: a 4.0 card says so in its media type. A server
    // refusing the parameter (400, 415) is sent it again without.
    let put =
        |content_type: &str| client.put_written(&href, content_type, &card.etag, "", body.clone());
    let (content_type, first) = match put(content_type) {
        Err(e)
            if content_type != PLAIN_VCARD
                && limits.data_type.is_empty()
                && e.downcast_ref::<dav::Answered>()
                    .is_some_and(|a| matches!(a.status().as_u16(), 400 | 415)) =>
        {
            (PLAIN_VCARD, put(PLAIN_VCARD))
        }
        other => (content_type, other),
    };
    let written = match first {
        // A server that won't take a name chosen here names the card
        // itself (RFC 5995 §3.3).
        Err(e)
            if card.href.is_empty()
                && (e.is::<dav::Forbidden>()
                    || e.downcast_ref::<dav::Answered>()
                        .is_some_and(|a| matches!(a.status().as_u16(), 405 | 409)))
                && let Ok(add) = url::Url::parse(&limits.add_member) =>
        {
            client.post_member(&add, content_type, body)?
        }
        other => other?,
    };
    let href = written.href.clone().unwrap_or(href);
    saved.etag = written.etag;
    saved.href = href.to_string();
    saved.vcard = text;
    // RFC 8144 §3.2: the card as the server stored it, where it said.
    if let Some(stored) = written.stored.as_deref() {
        let stored = jcal::to_text(content_type, stored).unwrap_or_else(|_| stored.to_owned());
        if let Some(mut kept) = parse_vcards(&stored).into_iter().next() {
            kept.href = saved.href.clone();
            kept.etag = saved.etag.clone();
            kept.photo_blob = saved.photo_blob.clone();
            kept.photo_read = saved.photo_read.clone();
            saved = kept;
        }
    }
    Ok(saved)
}

/// vCard text's media type without a version.
const PLAIN_VCARD: &str = "text/vcard; charset=utf-8";

/// The media type of vCard text: with `version=4.0` for a 4.0 card (RFC
/// 6350 §10.1), else plain (3.0 is what servers take for vCard text).
fn text_content_type(text: &str) -> &'static str {
    let four = unfold(text)
        .iter()
        .take_while(|l| !l.to_ascii_uppercase().starts_with("END:VCARD"))
        .any(|l| l.trim().eq_ignore_ascii_case("VERSION:4.0"));
    if four {
        "text/vcard; charset=utf-8; version=4.0"
    } else {
        PLAIN_VCARD
    }
}

/// Removes a card from the server.
pub fn delete(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    card: &Card,
) -> Result<()> {
    if card.href.is_empty() {
        return Ok(());
    }
    let client = client(server, password, tls)?;
    client.delete(&url::Url::parse(&card.href)?, &card.etag)
}

#[cfg(test)]
#[path = "carddav/vcard3_tests.rs"]
mod vcard3_tests;
#[cfg(test)]
#[path = "carddav/version_tests.rs"]
mod version_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_cards_go_as_vcard4_where_only_that_is_taken() {
        let card = Card {
            uid: "g".into(),
            name: "Friends".into(),
            group: true,
            members: vec!["bo".into()],
            photo: "data:image/png;base64,aGVsbG8=".into(),
            ..Default::default()
        };
        let v4 = to_vcard4(&write_vcard(&card));
        assert!(
            v4.contains("VERSION:4.0\r\n") && !v4.contains("VERSION:3.0"),
            "{v4}"
        );
        assert!(
            v4.contains("KIND:group") && v4.contains("MEMBER:urn:uuid:bo"),
            "{v4}"
        );
        assert!(v4.contains("PHOTO:data:image/png;base64,aGVsbG8="), "{v4}");
        let back = parse_vcards(&v4).remove(0);
        assert!(back.group && back.members == ["bo"]);
    }

    #[test]
    fn vcards_of_both_versions_are_read() {
        let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nN:Chen;Sophie;;;\r\nitem1.EMAIL;TYPE=INTERNET,pref:sophie@example.com\r\nEMAIL;TYPE=work:s.chen@\r\n work.example\r\nTEL;TYPE=cell:+1 555 0100\r\nORG:Acme;Research\r\nUID:abc-1\r\nEND:VCARD\r\nBEGIN:VCARD\nVERSION:4.0\nFN:O\\'Neil\\, Pat\nEMAIL:mailto:pat@example.org\nEND:VCARD\n";
        let cards = parse_vcards(text);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].name, "Sophie Chen");
        assert_eq!(
            cards[0].emails,
            ["sophie@example.com", "s.chen@work.example"]
        );
        assert_eq!(cards[0].phones, ["+1 555 0100"]);
        assert_eq!(cards[0].org, "Acme, Research");
        assert_eq!(cards[0].uid, "abc-1");
        assert_eq!(cards[1].name, "O'Neil, Pat");
        assert_eq!(cards[1].uid, "pat@example.org");
        let again = parse_vcards(&write_vcards(&cards));
        assert_eq!(again[0].emails, cards[0].emails);
        assert_eq!(again[1].name, cards[1].name);
    }

    /// RFC 6352 §8.6: a search is an addressbook-query with prop-filters
    /// (any of them), case-insensitive, limited; its cards come back with
    /// their hrefs.
    #[test]
    fn the_server_is_searched_by_addressbook_query() -> Result<()> {
        let q = search_query(&["fn", "EMAIL"], "Ana & <Co>", Some(5));
        assert!(q.contains("<c:filter test=\"anyof\"><c:prop-filter name=\"FN\"><c:text-match collation=\"i;unicode-casemap\" match-type=\"contains\">Ana &amp; &lt;Co&gt;</c:text-match></c:prop-filter><c:prop-filter name=\"EMAIL\">"), "{q}");
        assert!(q.contains("<c:limit><c:nresults>5</c:nresults></c:limit></c:addressbook-query>"));
        assert!(roxmltree::Document::parse(&q).is_ok());
        // The address given is a book itself: its principal is asked for
        // directories too (twice, PROPFIND), then the book searched.
        let (port, server) = dav::test_server(4, |method, _, body| {
            match method {
            "PROPFIND" => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/dir/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><r:addressbook/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            _ => {
                assert!(body.contains("match-type=\"contains\">lind</c:text-match>") && body.contains("name=\"NICKNAME\""), "{body}");
                ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/dir/bo.vcf</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><r:address-data>BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bo Lindqvist\r\nEMAIL:bo@example.se\r\nEND:VCARD\r\n</r:address-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into())
            }
        }
        });
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let found = search(
            &srv,
            "secret",
            crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
            " lind ",
            50,
        )?;
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].name.as_str(), found[0].etag.as_str()),
            ("Bo Lindqvist", "\"1\"")
        );
        assert!(found[0].href.ends_with("/dir/bo.vcf"));
        assert!(
            search(
                &srv,
                "secret",
                crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
                "  ",
                50
            )
            .is_err()
        );
        server.join().unwrap();
        Ok(())
    }

    /// RFC 6352 §6.2.2–§6.2.3: each book's vCard versions and size are
    /// kept, and a card is saved by its own book's; RFC 4331 quota is read
    /// from the address book home.
    #[test]
    fn each_book_has_its_own_limits_and_quota_is_read() -> Result<()> {
        let (port, server) = dav::test_server(8, |method, path, _| {
            match (method, path) {
            ("PROPFIND", "/.well-known/carddav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/ab/big/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><r:addressbook/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response><d:response><d:href>/ab/small/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><r:addressbook/></d:resourcetype><r:max-resource-size>200</r:max-resource-size><r:supported-address-data><r:address-data-type content-type=\"text/vcard\" version=\"4.0\"/></r:supported-address-data><d:current-user-privilege-set><d:privilege><d:read/></d:privilege></d:current-user-privilege-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("REPORT", _) => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"/>".into()),
            ("PROPFIND", "/p/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/p/</d:href><d:propstat><d:prop><r:addressbook-home-set><d:href>/ab/</d:href></r:addressbook-home-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/ab/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/ab/</d:href><d:propstat><d:prop><d:quota-used-bytes>1048576</d:quota-used-bytes><d:quota-available-bytes>9437184</d:quota-available-bytes></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            _ => ("404 Not Found", String::new()),
        }
        });
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let fetched = fetch_changes(&srv, "secret", tls(), &[])?;
        let base = format!("http://127.0.0.1:{port}");
        assert_eq!(fetched.book, format!("{base}/ab/big/"));
        assert_eq!((fetched.vcard4, fetched.max_size), (false, 0));
        let srv = Server {
            book: fetched.book.clone(),
            books: fetched.books.clone(),
            ..srv
        };
        // A card in the small, vCard-4-only book is held to its limits,
        // though new ones go to the big one.
        // (Each book's name and whether it's writable come along too.)
        let small = srv.limits_for(&format!("{base}/ab/small/x.vcf"));
        assert_eq!((small.vcard4, small.max_size), (true, 200));
        let big = srv.limits_for(&format!("{base}/ab/big/y.vcf"));
        assert_eq!((big.vcard4, big.max_size), (false, 0));
        let big = Card {
            uid: "x".into(),
            name: "X".into(),
            note: "n".repeat(300),
            href: format!("{base}/ab/small/x.vcf"),
            ..Default::default()
        };
        assert!(
            save(&srv, "secret", tls(), &big)
                .unwrap_err()
                .to_string()
                .contains("too large")
        );
        // Given the principal's address, which names no other principal.
        let srv = Server {
            url: format!("{base}/p/"),
            ..srv
        };
        assert_eq!(quota(&srv, "secret", tls())?, Some((1_048_576, 9_437_184)));
        // Discovery and its directory lookup (2), two book reads; the
        // principal twice (its principal, its home set) and the home's
        // quota.
        assert_eq!(server.join().unwrap().len(), 8);
        Ok(())
    }

    /// RFC 6350's NICKNAME, TITLE, IMPP, URL, ANNIVERSARY, RELATED and
    /// KIND are read, and survive an edit of something else exactly as
    /// written; changed, they're written anew in the card's version.
    #[test]
    fn vcard4_properties_are_modelled() {
        let v4 = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Ana López\r\nNICKNAME:Anita,La Jefa\r\nTITLE:Head of Research\r\nIMPP;PREF=1:xmpp:ana@example.org\r\nURL;TYPE=work:https://example.org/ana\r\nANNIVERSARY:20100612\r\nRELATED;TYPE=spouse:urn:uuid:bo-1\r\nRELATED;VALUE=text:Cy\r\nUID:ana\r\nEND:VCARD\r\n";
        let ana = parse_vcards(v4).remove(0);
        assert_eq!(ana.nicknames, ["Anita", "La Jefa"]);
        assert_eq!(ana.title, "Head of Research");
        assert_eq!(ana.impps, ["xmpp:ana@example.org"]);
        assert_eq!(ana.urls, ["https://example.org/ana"]);
        assert_eq!(ana.anniversary, "2010-06-12");
        assert_eq!(
            ana.related,
            [
                ("spouse".to_owned(), "urn:uuid:bo-1".to_owned()),
                (String::new(), "Cy".to_owned())
            ]
        );
        // Another field edited: these lines stay as written, once each.
        let mut edited = ana.clone();
        edited.note = "Met at the conference".into();
        let written = write_vcard(&edited);
        for line in [
            "NICKNAME:Anita,La Jefa",
            "IMPP;PREF=1:xmpp:ana@example.org",
            "URL;TYPE=work:https://example.org/ana",
            "ANNIVERSARY:20100612",
            "RELATED;TYPE=spouse:urn:uuid:bo-1",
            "RELATED;VALUE=text:Cy",
        ] {
            assert_eq!(written.matches(line).count(), 1, "{line} in {written}");
        }
        assert_eq!(written.matches("IMPP").count(), 1);
        // Changed: written anew, nothing doubled.
        edited.title = "Director".into();
        edited.impps.push("sip:ana@example.org".into());
        edited.urls.clear();
        edited.anniversary = "--06-12".into();
        edited.related.remove(1);
        let back = parse_vcards(&write_vcard(&edited)).remove(0);
        assert_eq!(
            (back.title.as_str(), back.anniversary.as_str()),
            ("Director", "--06-12")
        );
        assert_eq!(back.impps, edited.impps);
        assert!(back.urls.is_empty());
        assert_eq!(back.related, edited.related);
        assert!(
            write_vcard(&edited).contains("ANNIVERSARY:--0612"),
            "{}",
            write_vcard(&edited)
        );
        // vCard 3's chat forms read as IMPP; an organization's KIND.
        let v3 = parse_vcards(
            "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Acme\r\nX-JABBER:acme@example.com\r\nX-SKYPE:acme.support\r\nX-ANNIVERSARY:1999-01-01\r\nKIND:org\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:4.0\r\nFN:Room 4\r\nKIND:location\r\nEND:VCARD\r\n",
        );
        assert_eq!(v3[0].impps, ["xmpp:acme@example.com", "skype:acme.support"]);
        assert_eq!(
            (v3[0].kind.as_str(), v3[0].anniversary.as_str()),
            ("org", "1999-01-01")
        );
        assert_eq!(v3[1].kind, "location");
        // Made here: each written once, and read back the same.
        let made = Card {
            uid: "n".into(),
            name: "Acme".into(),
            kind: "org".into(),
            nicknames: vec!["A, Inc".into()],
            ..v3[0].clone()
        };
        let made = Card {
            vcard: String::new(),
            ..made
        };
        let text = write_vcard(&made);
        assert!(
            text.contains("KIND:org")
                && text.contains("X-ANNIVERSARY:1999-01-01")
                && text.contains("NICKNAME:A\\, Inc"),
            "{text}"
        );
        let back = parse_vcards(&text).remove(0);
        assert_eq!(
            (back.kind, back.impps, back.nicknames),
            (
                made.kind.clone(),
                made.impps.clone(),
                made.nicknames.clone()
            )
        );
        assert!(to_vcard4(&text).contains("ANNIVERSARY:1999-01-01"));
    }

    #[test]
    fn edits_keep_what_picacho_doesnt_show() {
        let original = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bo\r\nEMAIL:bo@example.se\r\nPHOTO;ENCODING=b;TYPE=JPEG:AAAA\r\nBDAY:1990-01-01\r\nUID:1\r\nEND:VCARD\r\n";
        let mut card = parse_vcards(original).remove(0);
        card.name = "Bo Lindqvist".into();
        card.emails.push("bo@work.se".into());
        let written = write_vcard(&card);
        assert!(
            written.contains("PHOTO;ENCODING=b;TYPE=JPEG:AAAA")
                && written.contains("BDAY:1990-01-01")
        );
        assert!(written.contains("VERSION:3.0") && written.contains("N:Lindqvist;Bo;;;"));
        let back = parse_vcards(&written).remove(0);
        assert_eq!(back.name, "Bo Lindqvist");
        assert_eq!(back.emails, ["bo@example.se", "bo@work.se"]);
        assert_eq!(written.matches("UID:").count(), 1);
    }

    #[test]
    fn addresses_birthdays_photos_and_groups() {
        let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bo\r\nEMAIL:bo@example.se\r\nADR;TYPE=home:;;Storgatan 1;Stockholm;;111 22;Sweden\r\nBDAY:1990-01-31\r\nPHOTO;ENCODING=b;TYPE=PNG:aGVsbG8=\r\nUID:bo\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:3.0\r\nFN:Friends\r\nX-ADDRESSBOOKSERVER-KIND:group\r\nX-ADDRESSBOOKSERVER-MEMBER:urn:uuid:bo\r\nUID:g1\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:4.0\r\nFN:Cy\r\nBDAY:--0704\r\nKIND:individual\r\nEND:VCARD\r\n";
        let cards = parse_vcards(text);
        assert_eq!(cards.len(), 3);
        let bo = &cards[0];
        assert_eq!(bo.addresses, ["Storgatan 1, Stockholm, 111 22, Sweden"]);
        assert_eq!(bo.birthday, "1990-01-31");
        assert_eq!(bo.photo_bytes().as_deref(), Some(&b"hello"[..]));
        assert!(cards[1].group && cards[1].members == ["bo"]);
        assert_eq!(cards[2].birthday, "--07-04");
        assert!(!cards[2].group);
        // Unchanged, they're kept as they were; changed, written anew.
        let same = write_vcard(bo);
        assert!(same.contains("ADR;TYPE=home:;;Storgatan 1;Stockholm;;111 22;Sweden\r\n"));
        assert!(same.contains("PHOTO;ENCODING=b;TYPE=PNG:aGVsbG8=\r\n"));
        let mut moved = bo.clone();
        moved.addresses = vec!["Kungsgatan 5, Göteborg".into()];
        moved.birthday = "--01-31".into();
        let written = write_vcard(&moved);
        assert!(!written.contains("Storgatan"));
        assert!(written.contains("ADR:;;Kungsgatan 5;Göteborg;;;\r\n"));
        // vCard 3.0 needs a year: Apple's placeholder, and its marker.
        assert!(
            written.contains("BDAY;X-APPLE-OMIT-YEAR=1604:1604-01-31\r\n")
                && !written.contains("1990")
        );
        assert!(to_vcard4(&written).contains("BDAY:--0131\r\n"));
        // An address with its region, code and country keeps them.
        let mut full = bo.clone();
        full.addresses = vec!["Kungsgatan 5, Göteborg, Västra Götaland, 411 19, Sweden".into()];
        assert!(
            write_vcard(&full)
                .contains("ADR:;;Kungsgatan 5;Göteborg;Västra Götaland;411 19;Sweden\r\n")
        );
        // Escaped semicolons stay in their part; quoted colons don't split.
        let tricky = parse_vcards(
            "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:X\r\nN:O\\;Brien;Ann;;;\r\nEMAIL;X-NOTE=\"a:b\":ann@x.org\r\nNOTE;ENCODING=QUOTED-PRINTABLE;CHARSET=ISO-8859-1:Caf=E9\r\nEND:VCARD\r\n",
        );
        assert_eq!(tricky[0].emails, ["ann@x.org"]);
        assert_eq!(tricky[0].note, "Café");
        let back = parse_vcards(&written).remove(0);
        assert_eq!(back.addresses, ["Kungsgatan 5, Göteborg"]);
        assert_eq!(back.birthday, "--01-31");
        let mut group = cards[1].clone();
        group.members.push("cy".into());
        let written = write_vcard(&group);
        assert_eq!(
            written
                .matches("X-ADDRESSBOOKSERVER-MEMBER:urn:uuid:")
                .count(),
            2
        );
        let new_group = Card {
            uid: "g2".into(),
            name: "Team".into(),
            group: true,
            members: vec!["a".into()],
            ..Default::default()
        };
        assert!(write_vcard(&new_group).contains("X-ADDRESSBOOKSERVER-KIND:group"));
    }

    #[test]
    fn edits_keep_labels_names_and_organizations() {
        let original = "BEGIN:VCARD\r\nVERSION:3.0\r\nN:García López;María;José;Dr.;PhD\r\nFN:Dr. María José García López\r\nitem1.EMAIL;TYPE=INTERNET,pref:maria@example.es\r\nitem1.X-ABLabel:_$!<Work>!$_\r\nitem2.EMAIL;TYPE=INTERNET:old@example.es\r\nitem2.X-ABLabel:School\r\nTEL;TYPE=CELL:+34 600 000 000\r\nORG:Acme;Research\r\nUID:m\r\nEND:VCARD\r\n";
        let mut card = parse_vcards(original).remove(0);
        card.emails.retain(|e| e != "old@example.es");
        card.emails.push("new@example.es".into());
        card.note = "Met in Madrid".into();
        let written = write_vcard(&card);
        // What wasn't edited is as it was, labels and all.
        assert!(written.contains("N:García López;María;José;Dr.;PhD\r\n"));
        assert!(written.contains("item1.EMAIL;TYPE=INTERNET,pref:maria@example.es\r\n"));
        assert!(written.contains("item1.X-ABLabel:_$!<Work>!$_\r\n"));
        assert!(written.contains("TEL;TYPE=CELL:+34 600 000 000\r\n"));
        assert!(written.contains("ORG:Acme;Research\r\n"));
        // The removed address goes with its label; the new one is added.
        assert!(!written.contains("old@example.es") && !written.contains("School"));
        assert!(written.contains("EMAIL:new@example.es\r\n"));
        assert!(written.contains("NOTE:Met in Madrid\r\n"));
        assert_eq!(written.matches("UID:").count(), 1);
        assert_eq!(written.matches("FN:").count(), 1);
        let back = parse_vcards(&written).remove(0);
        assert_eq!(back.emails, ["maria@example.es", "new@example.es"]);
        assert_eq!(back.org, "Acme, Research");
        // A changed name is written anew, once.
        let mut renamed = back.clone();
        renamed.name = "María García".into();
        let written = write_vcard(&renamed);
        assert!(written.contains("FN:María García\r\n") && written.contains("N:García;María;;;"));
        assert_eq!(written.matches("\r\nN:").count(), 1);
    }

    #[test]
    fn cards_are_found_read_saved_and_removed() -> Result<()> {
        let (port, server) = dav::test_server(8, |method, path, _| {
            match (method, path) {
            ("PROPFIND", "/.well-known/carddav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/.well-known/carddav</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/principals/ana/</d:href></d:current-user-principal><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/principals/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/principals/ana/</d:href><d:propstat><d:prop><c:addressbook-home-set><d:href>/books/ana/</d:href></c:addressbook-home-set></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/books/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/books/ana/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response><d:response><d:href>/books/ana/default/</d:href><d:propstat><d:prop><d:displayname>Contacts</d:displayname><d:resourcetype><d:collection/><c:addressbook/></d:resourcetype></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("REPORT", "/books/ana/default/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/books/ana/default/1.vcf</d:href><d:propstat><d:prop><d:getetag>\"v1\"</d:getetag><c:address-data>BEGIN:VCARD&#13;\nVERSION:3.0&#13;\nFN:Bo Lindqvist&#13;\nEMAIL:bo@example.se&#13;\nUID:1&#13;\nEND:VCARD&#13;\n</c:address-data></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PUT", _) => ("201 Created", String::new()),
            ("DELETE", _) => ("204 No Content", String::new()),
            _ => ("404 Not Found", String::new()),
        }
        });
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let mut srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let (cards, book) = fetch(&srv, "secret", tls())?;
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].name, "Bo Lindqvist");
        assert_eq!(cards[0].etag, "\"v1\"");
        assert!(cards[0].href.ends_with("/books/ana/default/1.vcf"));
        assert!(book.ends_with("/books/ana/default/"));
        srv.book = book;
        let mut edited = cards[0].clone();
        edited.phones.push("+46 8 123".into());
        let saved = save(&srv, "secret", tls(), &edited)?;
        assert_eq!(saved.etag, "\"e-5\"");
        let new = save(
            &srv,
            "secret",
            tls(),
            &Card {
                uid: "new 1".into(),
                name: "Cy".into(),
                emails: vec!["cy@x.net".into()],
                ..Default::default()
            },
        )?;
        assert!(new.href.ends_with("/books/ana/default/new_1.vcf"));
        delete(&srv, "secret", tls(), &saved)?;
        let seen = server.join().unwrap();
        // The well-known address, as a collection and then for its principal.
        assert_eq!(seen[0].1, "/.well-known/carddav");
        assert_eq!(seen[1].1, "/.well-known/carddav");
        assert_eq!(seen[5].0, "PUT");
        assert!(seen[5].2.contains("TEL:+46 8 123"));
        assert_eq!(seen[6].1, "/books/ana/default/new_1.vcf");
        assert_eq!(seen[7].0, "DELETE");
        Ok(())
    }

    #[test]
    fn newer_vcard_properties_are_modelled() {
        let text = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN;DERIVED=TRUE:Dr. Ana Ek\r\nN:Ek;Ana;;Dr.;;Lind;\r\nN;PHONETIC=ipa:ɛːk;ana;;;\r\nPRONOUNS;LANGUAGE=en;PREF=1:she/her\r\nGRAMGENDER;LANGUAGE=de:feminine\r\nLANGUAGE:de-AT\r\nSOCIALPROFILE;SERVICE-TYPE=Mastodon:https://example.com/@ana\r\nSOCIALPROFILE;SERVICE-TYPE=SomeSite;VALUE=text:ana94\r\nX-SOCIALPROFILE;TYPE=twitter:https://twitter.com/ana\r\nCREATED:20220705T093412Z\r\nBIRTHPLACE:Lund\\, Sweden\r\nDEATHDATE:20990101\r\nCONTACT-URI;PREF=1:mailto:contact@example.com\r\nADR;CC=SE;LABEL=\"Storgatan 1^n222 22 Lund\":;;;Lund;;222 22;Sweden;;;;1;Storgatan;;;;;;\r\nUID:ana\r\nEND:VCARD\r\n";
        let card = parse_vcards(text).remove(0);
        assert_eq!(card.name, "Dr. Ana Ek");
        assert_eq!(card.pronouns, vec!["she/her".to_owned()]);
        assert_eq!(card.gram_gender, "feminine");
        assert_eq!(card.language, "de-AT");
        assert_eq!(
            card.social,
            vec![
                ("Mastodon".to_owned(), "https://example.com/@ana".to_owned()),
                ("SomeSite".to_owned(), "ana94".to_owned()),
                ("twitter".to_owned(), "https://twitter.com/ana".to_owned()),
            ]
        );
        assert_eq!(card.created, "20220705T093412Z");
        assert_eq!(card.birth_place, "Lund, Sweden");
        assert_eq!(card.death_date, "2099-01-01");
        assert_eq!(
            card.contact_uris,
            vec!["mailto:contact@example.com".to_owned()]
        );
        // The delivery label, where given (RFC 9554 §4.5).
        assert_eq!(card.addresses, vec!["Storgatan 1, 222 22 Lund".to_owned()]);
        // Without it, the street from its number and name (§2.1).
        assert_eq!(
            address_line(";;;Lund;;222 22;Sweden;;;;1;Storgatan;;;;;;"),
            "1 Storgatan, Lund, 222 22, Sweden"
        );
        // An edit changes what changed; the derived name, the phonetic
        // name and the label stay as they are.
        let mut edited = card.clone();
        edited.name = "Ana Lind".into();
        edited.pronouns = vec!["they/them".into()];
        edited.social.remove(1);
        edited.death_place = "Malmö".into();
        let out = write_vcard(&edited);
        assert!(out.contains("FN;DERIVED=TRUE:Dr. Ana Ek"), "{out}");
        assert!(!out.contains("FN:Ana Lind"), "{out}");
        assert!(out.contains("N;PHONETIC=ipa:"), "{out}");
        assert!(
            out.contains("PRONOUNS:they/them") && !out.contains("she/her"),
            "{out}"
        );
        assert!(!out.contains("ana94"), "{out}");
        assert!(
            out.contains("SOCIALPROFILE;SERVICE-TYPE=Mastodon:https://example.com/@ana"),
            "{out}"
        );
        assert!(out.contains("DEATHPLACE:Malmö"), "{out}");
        assert!(out.contains("ADR;CC=SE;LABEL="), "{out}");
        let back = parse_vcards(&out).remove(0);
        assert_eq!(back.social.len(), 2);
        assert_eq!(back.gram_gender, "feminine");
        // Made here: user names go as text with their service.
        let made = write_vcard(&Card {
            name: "Bo".into(),
            social: vec![("SomeSite".into(), "bo".into())],
            ..Default::default()
        });
        assert!(
            made.contains("SOCIALPROFILE;SERVICE-TYPE=SomeSite;VALUE=text:bo"),
            "{made}"
        );
    }

    #[test]
    fn json_only_books_are_read_and_written_as_jcard() -> Result<()> {
        let book = dav::Collection {
            href: url::Url::parse("https://dav.example/ab/json/")?,
            name: "J".into(),
            writable: true,
            components: vec![],
            color: String::new(),
            sync_token: String::new(),
            ctag: String::new(),
            max_size: 0,
            vcard_versions: vec!["4.0".into()],
            limits: Default::default(),
            add_member: None,
            timezone_id: String::new(),
            address_types: vec!["application/vcard+json 4.0".into()],
            transparent: false,
            default_alarms: Default::default(),
            shared_in: false,
            order: None,
            ordered_home: None,
            directory: false,
            description: String::new(),
        };
        let limits = book_limits(&book);
        assert_eq!(limits.data_type, jcal::JCARD_TYPE);
        assert!(
            limits
                .element()
                .contains("content-type=\"application/vcard+json\" version=\"4.0\"")
        );
        let resource = dav::Resource {
            href: url::Url::parse("https://dav.example/ab/json/a.vcf")?,
            etag: "\"1\"".into(),
            data: r#"["vcard",[["version",{},"text","4.0"],["fn",{},"text","Ana Ek"],["email",{"type":"work"},"text","ana@example.se"],["pronouns",{},"text","she/her"]]]"#.into(),
            schedule_tag: String::new(),
        };
        let cards = resource_cards(&limits, &resource);
        assert_eq!(cards[0].name, "Ana Ek");
        assert_eq!(cards[0].emails, vec!["ana@example.se".to_owned()]);
        assert_eq!(cards[0].pronouns, vec!["she/her".to_owned()]);
        assert_eq!(cards[0].etag, "\"1\"");
        Ok(())
    }

    /// Against a real CardDAV server, when one is named (not run
    /// otherwise): `PICACHO_LIVE_CARDDAV=url,user,password cargo test
    /// live_carddav -- --ignored`. Makes an address book, saves a contact
    /// with RFC 9554 and RFC 6474 fields, reads it back, and cleans up.
    #[test]
    #[ignore]
    fn live_carddav() -> Result<()> {
        let Ok(spec) = std::env::var("PICACHO_LIVE_CARDDAV") else {
            return Ok(());
        };
        let mut parts = spec.splitn(3, ',');
        let (url, user, password) = (
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
        );
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let mut srv = Server {
            url: url.into(),
            user: user.into(),
            ..Default::default()
        };
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let book = create_book(&srv, password, tls(), &format!("Live {tag}"))?;
        srv.book = book.clone();
        let card = Card {
            uid: format!("live-{tag}"),
            name: "Rae Park".into(),
            emails: vec!["rae@example.com".into()],
            pronouns: vec!["they/them".into()],
            gram_gender: "neuter".into(),
            language: "de-CH".into(),
            social: vec![("Mastodon".into(), "@rae@example.social".into())],
            birth_place: "Basel".into(),
            contact_uris: vec!["https://example.com/contact".into()],
            ..Default::default()
        };
        let saved = save(&srv, password, tls(), &card)?;
        let (cards, _) = fetch(&srv, password, tls())?;
        let back = cards
            .iter()
            .find(|c| c.uid == card.uid)
            .expect("the contact is read back");
        assert_eq!(back.pronouns, card.pronouns);
        assert_eq!(back.gram_gender, card.gram_gender);
        assert_eq!(back.language, card.language);
        assert_eq!(back.social, card.social);
        assert_eq!(back.birth_place, card.birth_place);
        assert_eq!(back.contact_uris, card.contact_uris);
        delete(&srv, password, tls(), &saved)?;
        delete_book(&srv, password, tls(), &book)?;
        Ok(())
    }
}
