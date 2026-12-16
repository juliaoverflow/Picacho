//! How the contact editor shows a card's further properties as text, and
//! reads them back: labels before a value (`work, pref: ana@example.com`),
//! names in other languages (`sv: Ana Ek`), RFC 6715's levels
//! (`expert: Rust`), GENDER (`F; woman`), and keys, logos and sounds the
//! card holds, shown by what they are rather than their data.
use super::lazy_input::LazyInput;
use super::multi_input::{MultiField, MultiInput};
use super::*;
use crate::sync::carddav::{
    Card,
    fields::{self, KeyKind},
};

/// The contact editor's fields for a card's further properties (RFC 6350
/// §6.2.7–§6.9, RFC 6715).
pub(super) struct ContactExtras {
    pub role: LazyInput,
    /// GENDER, as `write_gender` writes it.
    pub gender: LazyInput,
    pub geo: LazyInput,
    pub tz: LazyInput,
    pub logo: LazyInput,
    pub sound: LazyInput,
    pub alt_names: MultiInput,
    pub categories: MultiInput,
    pub langs: MultiInput,
    pub keys: MultiInput,
    pub fb_urls: MultiInput,
    pub cal_uris: MultiInput,
    pub cal_adr_uris: MultiInput,
    pub expertise: MultiInput,
    pub hobbies: MultiInput,
    pub interests: MultiInput,
    pub directories: MultiInput,
}

impl ContactExtras {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let optional = || t!("contacts-optional").to_string();
        let mut multi = |placeholder: &str| MultiInput::new(placeholder, window, cx);
        Self {
            role: LazyInput::new(optional, false),
            gender: LazyInput::new(|| t!("contacts-sex-placeholder").to_string(), false),
            geo: LazyInput::new(|| t!("contacts-geo-placeholder").to_string(), false),
            tz: LazyInput::new(|| t!("contacts-tz-placeholder").to_string(), false),
            logo: LazyInput::new(|| t!("contacts-media-placeholder").to_string(), false),
            sound: LazyInput::new(|| t!("contacts-media-placeholder").to_string(), false),
            alt_names: multi(t!("contacts-alt-name-placeholder")),
            categories: multi(t!("contacts-category-placeholder")),
            langs: multi(t!("contacts-language-placeholder")),
            keys: multi(t!("contacts-key-placeholder")),
            fb_urls: multi(t!("contacts-address-placeholder")),
            cal_uris: multi(t!("contacts-address-placeholder")),
            cal_adr_uris: multi(t!("contacts-invitations-placeholder")),
            expertise: multi(t!("contacts-expertise-placeholder")),
            hobbies: multi(t!("contacts-hobby-placeholder")),
            interests: multi(t!("contacts-interest-placeholder")),
            directories: multi(t!("contacts-address-placeholder")),
        }
    }
    /// Its single-line fields.
    pub(super) fn lazy(&self) -> [&LazyInput; 6] {
        [
            &self.role,
            &self.gender,
            &self.geo,
            &self.tz,
            &self.logo,
            &self.sound,
        ]
    }
    /// Its fields of several values.
    pub(super) fn multis(&self) -> [&MultiInput; 11] {
        [
            &self.alt_names,
            &self.categories,
            &self.langs,
            &self.keys,
            &self.fb_urls,
            &self.cal_uris,
            &self.cal_adr_uris,
            &self.expertise,
            &self.hobbies,
            &self.interests,
            &self.directories,
        ]
    }
    /// Its fields, to make again in another window.
    pub(super) fn fields_mut(&mut self) -> ([&mut LazyInput; 6], [&mut MultiInput; 11]) {
        (
            [
                &mut self.role,
                &mut self.gender,
                &mut self.geo,
                &mut self.tz,
                &mut self.logo,
                &mut self.sound,
            ],
            [
                &mut self.alt_names,
                &mut self.categories,
                &mut self.langs,
                &mut self.keys,
                &mut self.fb_urls,
                &mut self.cal_uris,
                &mut self.cal_adr_uris,
                &mut self.expertise,
                &mut self.hobbies,
                &mut self.interests,
                &mut self.directories,
            ],
        )
    }
}

/// The most of a key's or certificate's data read to name it.
const MOST_KEY: usize = 256 * 1024;

/// `value` with its labels in front, as the editor shows it.
pub(super) fn write_labelled(label: &str, value: &str) -> String {
    let label = label.replace(',', ", ");
    if label.trim().is_empty() {
        value.to_owned()
    } else {
        format!("{label}: {value}")
    }
}

/// Splits `label: value` where what's before `: ` passes `is_label`;
/// otherwise it's all the value.
fn split_labelled(line: &str, is_label: impl Fn(&str) -> bool) -> Option<(String, String)> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    if let Some((label, rest)) = line.split_once(':')
        && rest.starts_with(' ')
        && !rest.trim().is_empty()
        && is_label(label.trim())
    {
        return Some((label.trim().to_owned(), rest.trim().to_owned()));
    }
    Some((String::new(), line.to_owned()))
}

/// An address or number as the editor shows it read back: (its labels as
/// `Card` keeps them, the value).
pub(super) fn read_typed(line: &str) -> Option<(String, String)> {
    let (label, value) = split_labelled(line, |l| {
        // Words alone: `Unit 5: Main St.` is an address, not a label.
        !l.is_empty()
            && l.chars()
                .all(|c| c.is_ascii_alphabetic() || matches!(c, '-' | ',' | ' '))
    })?;
    Some((fields::normalize_types(&label), value))
}

/// An RFC 6715 entry (`property` EXPERTISE, HOBBY or INTEREST) read back:
/// (LEVEL, text), the level only where it's one the property has.
pub(super) fn read_leveled(property: &str, line: &str) -> Option<(String, String)> {
    let (level, text) = split_labelled(line, |l| fields::known_level(property, l))?;
    Some((level.to_ascii_lowercase(), text))
}

/// A name in another language read back: (language tag, name).
pub(super) fn read_alt_name(line: &str) -> Option<Result<(String, String), String>> {
    let (language, name) = split_labelled(line, |l| fields::language_tag(l).is_some())?;
    if language.is_empty() {
        return Some(Err(name));
    }
    Some(Ok((language, name)))
}

/// GENDER as the editor shows it: `F`, `O; non-binary`, `; agender`.
pub(super) fn write_gender(sex: &str, identity: &str) -> String {
    match (sex.is_empty(), identity.is_empty()) {
        (_, true) => sex.to_owned(),
        (true, false) => format!("; {identity}"),
        (false, false) => format!("{sex}; {identity}"),
    }
}

/// `write_gender`'s text read back: (sex, identity). A word alone is the
/// identity, unless it's one of the sexes' letters.
pub(super) fn read_gender(text: &str) -> (String, String) {
    let text = text.trim();
    let is_sex = |s: &str| matches!(s, "M" | "F" | "O" | "N" | "U");
    match text.split_once(';') {
        Some((sex, identity))
            if is_sex(&sex.trim().to_ascii_uppercase()) || sex.trim().is_empty() =>
        {
            (sex.trim().to_ascii_uppercase(), identity.trim().to_owned())
        }
        _ if is_sex(&text.to_ascii_uppercase()) => (text.to_ascii_uppercase(), String::new()),
        _ => (String::new(), text.to_owned()),
    }
}

/// Whether `text` reads as a URI: a scheme, a colon, and no spaces.
pub(super) fn uri_like(text: &str) -> bool {
    let Some((scheme, rest)) = text.split_once(':') else {
        return false;
    };
    !scheme.is_empty()
        && scheme.len() <= 32
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
        && scheme.as_bytes()[0].is_ascii_alphabetic()
        && !rest.is_empty()
        && !text.contains(char::is_whitespace)
}

/// Hex digits in groups of four.
fn grouped(hex: &str) -> String {
    hex.as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// How the editor names a key or certificate the card holds (a `data:`
/// URI): its kind and fingerprint; one at an address is that address.
pub(super) fn key_label(key: &str) -> String {
    if !key.starts_with("data:") {
        return key.to_owned();
    }
    let data = (key.len() <= MOST_KEY * 2)
        .then(|| crate::sync::carddav::photo_data(key))
        .flatten()
        .filter(|d| d.len() <= MOST_KEY);
    match fields::key_kind(key) {
        KeyKind::OpenPgp => {
            let id = data
                .as_deref()
                .and_then(crate::manage::openpgp::key_fingerprint)
                .map(|fp| {
                    let fp = fp.replace(' ', "").to_ascii_uppercase();
                    grouped(&fp[fp.len().saturating_sub(16)..])
                })
                .unwrap_or_default();
            format!("[{}]", t!("contacts-key-openpgp", id = id).trim())
        }
        KeyKind::Smime => {
            use sha2::Digest as _;
            let id = data
                .map(|d| {
                    let hash = sha2::Sha256::digest(&d);
                    let hex: String = hash.iter().take(8).map(|b| format!("{b:02X}")).collect();
                    grouped(&hex)
                })
                .unwrap_or_default();
            format!("[{}]", t!("contacts-key-smime", id = id).trim())
        }
        KeyKind::Other => format!("[{}]", t!("contacts-key-other")),
    }
}

/// How the editor names a logo or sound the card holds; one at an
/// address is that address.
pub(super) fn media_label(uri: &str, sound: bool) -> String {
    if !uri.starts_with("data:") {
        return uri.to_owned();
    }
    let size = crate::i18n::decimal(uri.len() as f64 * 0.75 / 1024., 0);
    format!(
        "[{}]",
        if sound {
            t!("contacts-embedded-sound", size = size)
        } else {
            t!("contacts-embedded-image", size = size)
        }
    )
}

/// What a field naming a key, logo or sound says, read back: one shown
/// for what the card held (`label` names it) is that, else an address.
/// `Err` with the text where it's neither.
pub(super) fn read_media<'a>(
    text: &str,
    held: impl IntoIterator<Item = &'a String>,
    label: impl Fn(&str) -> String,
) -> Result<String, String> {
    let text = text.trim();
    if let Some(h) = held.into_iter().find(|h| label(h) == text) {
        return Ok(h.clone());
    }
    if uri_like(text) {
        Ok(text.to_owned())
    } else {
        Err(text.to_owned())
    }
}

/// Values as the editor shows them, a label each, read back: the values,
/// and the labels of those that have some.
pub(super) fn read_typed_rows(rows: Vec<String>) -> (Vec<String>, Vec<(String, String)>) {
    let mut values = Vec::new();
    let mut types = Vec::new();
    for (label, value) in rows.iter().filter_map(|r| read_typed(r)) {
        if !label.is_empty() && !types.iter().any(|(v, _): &(String, String)| *v == value) {
            types.push((value.clone(), label));
        }
        values.push(value);
    }
    (values, types)
}

impl MailApp {
    /// Shows `card`'s further properties in the contact editor.
    pub(super) fn show_contact_extras(
        &mut self,
        card: &Card,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let x = &self.contact_extras;
        for (input, text) in [
            (&x.role, card.role.clone()),
            (&x.gender, write_gender(&card.gender, &card.gender_identity)),
            (&x.geo, card.geo.clone()),
            (&x.tz, card.tz.clone()),
            (&x.logo, media_label(&card.logo, false)),
            (&x.sound, media_label(&card.sound, true)),
        ] {
            input.update(w, cx, |i, w, cx| i.set_text(text, w, cx));
        }
        let labelled = |list: &[(String, String)]| -> Vec<String> {
            list.iter().map(|(l, v)| write_labelled(l, v)).collect()
        };
        let x = &mut self.contact_extras;
        x.alt_names.set_values(labelled(&card.alt_names), w, cx);
        x.categories.set_values(card.categories.clone(), w, cx);
        x.langs.set_values(card.langs.clone(), w, cx);
        x.keys
            .set_values(card.keys.iter().map(|k| key_label(k)), w, cx);
        x.fb_urls.set_values(card.fb_urls.clone(), w, cx);
        x.cal_uris.set_values(card.cal_uris.clone(), w, cx);
        x.cal_adr_uris.set_values(card.cal_adr_uris.clone(), w, cx);
        x.expertise.set_values(labelled(&card.expertise), w, cx);
        x.hobbies.set_values(labelled(&card.hobbies), w, cx);
        x.interests.set_values(labelled(&card.interests), w, cx);
        x.directories
            .set_values(card.org_directories.clone(), w, cx);
    }

    /// Reads the editor's further fields into `card` (as read before the
    /// edit: what it held stays where it's shown unchanged). `Err` says
    /// what doesn't read.
    pub(super) fn read_contact_extras(
        &self,
        card: &mut Card,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let x = &self.contact_extras;
        let text = |input: &LazyInput, w: &mut Window, cx: &mut Context<Self>| {
            input.get(w, cx).read(cx).value().trim().to_owned()
        };
        card.role = text(&x.role, w, cx);
        (card.gender, card.gender_identity) = read_gender(&text(&x.gender, w, cx));
        // What the card held and is shown unchanged stays as it was, even
        // where it isn't what Picacho would write; what's typed is checked.
        let geo = text(&x.geo, w, cx);
        card.geo = if geo.is_empty() || geo == card.geo {
            geo
        } else {
            fields::geo_uri(&geo).ok_or_else(|| t!("contacts-geo-invalid").to_owned())?
        };
        card.tz = text(&x.tz, w, cx);
        let media = |field: &LazyInput,
                     held: &String,
                     sound: bool,
                     w: &mut Window,
                     cx: &mut Context<Self>| {
            let t = text(field, w, cx);
            if t.is_empty() {
                return Ok(String::new());
            }
            read_media(&t, [held], |u| media_label(u, sound))
                .map_err(|t| t!("contacts-media-invalid", text = t))
        };
        card.logo = media(&x.logo, &card.logo.clone(), false, w, cx)?;
        card.sound = media(&x.sound, &card.sound.clone(), true, w, cx)?;
        let held_pair = |list: &[(String, String)], row: &str| {
            list.iter()
                .find(|(l, v)| write_labelled(l, v) == row)
                .cloned()
        };
        let mut alt_names = Vec::new();
        for row in x.alt_names.values(cx) {
            if let Some(held) = held_pair(&card.alt_names, &row) {
                alt_names.push(held);
                continue;
            }
            match read_alt_name(&row) {
                Some(Ok(alt)) => alt_names.push(alt),
                Some(Err(t)) => return Err(t!("contacts-alt-name-invalid", text = t)),
                None => {}
            }
        }
        card.alt_names = alt_names;
        card.categories = x.categories.values(cx);
        let held_langs = card.langs.clone();
        card.langs = x
            .langs
            .values(cx)
            .into_iter()
            .map(|l| {
                if held_langs.contains(&l) {
                    return Ok(l);
                }
                fields::language_tag(&l).ok_or_else(|| t!("contacts-language-invalid", text = l))
            })
            .collect::<Result<_, _>>()?;
        let held = card.keys.clone();
        card.keys = x
            .keys
            .values(cx)
            .into_iter()
            .map(|row| {
                read_media(&row, &held, key_label).map_err(|t| t!("contacts-key-invalid", text = t))
            })
            .collect::<Result<_, _>>()?;
        let addresses = |m: &MultiInput, held: &[String], mail: bool| {
            m.values(cx)
                .into_iter()
                .map(|a| {
                    if uri_like(&a) || held.contains(&a) {
                        Ok(a)
                    } else if mail && a.contains('@') && !a.contains(char::is_whitespace) {
                        Ok(format!("mailto:{a}"))
                    } else {
                        Err(t!("contacts-address-invalid", text = a))
                    }
                })
                .collect::<Result<Vec<String>, String>>()
        };
        card.fb_urls = addresses(&x.fb_urls, &card.fb_urls, false)?;
        card.cal_uris = addresses(&x.cal_uris, &card.cal_uris, false)?;
        card.cal_adr_uris = addresses(&x.cal_adr_uris, &card.cal_adr_uris, true)?;
        card.org_directories = addresses(&x.directories, &card.org_directories, false)?;
        let leveled = |m: &MultiInput, held: &[(String, String)], property: &str| {
            m.values(cx)
                .iter()
                .filter_map(|r| held_pair(held, r).or_else(|| read_leveled(property, r)))
                .collect::<Vec<_>>()
        };
        card.expertise = leveled(&x.expertise, &card.expertise, "EXPERTISE");
        card.hobbies = leveled(&x.hobbies, &card.hobbies, "HOBBY");
        card.interests = leveled(&x.interests, &card.interests, "INTEREST");
        Ok(())
    }

    /// The contact editor's further fields, below the others.
    pub(super) fn contact_extras_rows(&self, busy: bool, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let x = &self.contact_extras;
        let labelled = |text: &'static str, id: &'static str, input: &LazyInput| {
            div()
                .flex_1()
                .min_w(px(200.))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.muted))
                        .child(text),
                )
                .child(div().id(id).debug_selector(move || id.into()).child(field(
                    Input::new(input.shown(cx)),
                    c,
                    busy,
                )))
        };
        let pair = |a: Div, b: Div| div().flex().flex_wrap().gap_4().child(a).child(b);
        let multi = |f: MultiField, label: &str| self.multi_field(f, label, busy, cx);
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(pair(
                labelled(t!("contacts-role"), "contact-role", &x.role),
                labelled(t!("contacts-sex"), "contact-sex", &x.gender),
            ))
            .child(multi(
                MultiField::ContactCategories,
                t!("contacts-categories"),
            ))
            .child(multi(MultiField::ContactLangs, t!("contacts-langs")))
            .child(pair(
                labelled(t!("contacts-tz"), "contact-tz", &x.tz),
                labelled(t!("contacts-geo"), "contact-geo", &x.geo),
            ))
            .child(multi(MultiField::ContactKeys, t!("contacts-keys")))
            .child(multi(MultiField::ContactCalUris, t!("contacts-cal-uris")))
            .child(multi(MultiField::ContactFbUrls, t!("contacts-fb-urls")))
            .child(multi(
                MultiField::ContactCalAdrUris,
                t!("contacts-cal-adr-uris"),
            ))
            .child(multi(
                MultiField::ContactExpertise,
                t!("contacts-expertise"),
            ))
            .child(multi(MultiField::ContactHobbies, t!("contacts-hobbies")))
            .child(multi(
                MultiField::ContactInterests,
                t!("contacts-interests"),
            ))
            .child(multi(
                MultiField::ContactDirectories,
                t!("contacts-directories"),
            ))
            .child(pair(
                labelled(t!("contacts-logo"), "contact-logo", &x.logo),
                labelled(t!("contacts-sound"), "contact-sound", &x.sound),
            ))
    }
}

#[cfg(test)]
#[path = "contact_fields_tests.rs"]
mod tests;
