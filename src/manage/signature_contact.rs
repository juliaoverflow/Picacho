//! Contacts found in signatures: the name, job title, organization, phone
//! numbers and postal addresses a sender writes under their mail, read
//! into a suggestion to add them to the address book, or to bring their
//! card up to date (the reader's contact panel offers it).
//!
//! - The signature is the part a client marks as one in HTML (Gmail's,
//!   Apple Mail's, Thunderbird's, Outlook's, Proton's), else what follows
//!   the "-- " delimiter, else what follows a sign-off ("Best regards,")
//!   near the end, else the short lines the message ends with. The quoted
//!   message is never read (`summarize::text::before_quote`).
//! - Each line is split where signatures separate things on one line
//!   ("|", "•", " – ") and each piece is told apart by its shape: phone
//!   numbers by their labels ("T:", "Mobile") or their digits and
//!   separators, postal addresses by street words and postal codes (with
//!   the lines that continue them), titles by the words job titles use,
//!   organizations by their legal forms or the sender's domain, and the
//!   name by the sender's own (from the message's header or address).
//! - Signatures are read in the languages Picacho is translated into
//!   throughout and their scripts: labels, title and organization words,
//!   sign-offs, disclaimers, countries and address shapes in Spanish,
//!   German, French, Portuguese, Japanese, Chinese, Russian, Arabic and
//!   Hebrew besides English; full-width forms are read as ASCII, and
//!   names and titles in scripts without capitals or spaces are told by
//!   the sender's name and by the words in them.
//! - Mail is untrusted: nothing found is saved without the person's
//!   click, every field is bounded, links, addresses and fax numbers are
//!   never taken, and characters that hide or reorder text are removed.
//!   The matching is linear (the `regex` crate) on input bounded by
//!   `summarize::text::SOURCE_BYTES` and by the lines read here.
use crate::manage::backend::Backend;
use crate::manage::model::Mail;
use crate::manage::summarize::text::{before_quote, clean, html_with_signature, phone_signature};
use crate::sync::carddav::Card;
use anyhow::Result;
use regex::Regex;

/// Phone numbers and postal addresses taken from one signature, at most.
pub const MAX_PHONES: usize = 4;
pub const MAX_ADDRESSES: usize = 2;
/// A name, title or organization longer than this, in characters, isn't one.
const FIELD_CHARS: usize = 100;
/// A postal address longer than this, in characters, isn't one.
const ADDRESS_CHARS: usize = 200;
/// A line longer than this, in characters, is prose or a disclaimer.
const LINE_CHARS: usize = 160;
/// The lines of a signature read at most.
const BLOCK_LINES: usize = 16;
/// Without a marked signature, the short lines a message ends with read
/// at most, and how short they are (in characters).
const TAIL_LINES: usize = 10;
const TAIL_CHARS: usize = 90;
/// How near the end (in non-empty lines) a sign-off is looked for.
const SIGN_OFF_REACH: usize = 24;
/// Messages from them the contact panel reads for a signature at most,
/// newest first.
pub const SCANNED: usize = 4;

/// What a signature says about who wrote it. Empty fields weren't found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    pub title: String,
    pub org: String,
    pub phones: Vec<String>,
    /// Each on one line, its parts joined by ", ", as a card keeps them.
    pub addresses: Vec<String>,
}

impl Found {
    /// Whether it says more than a name (the header has that).
    pub fn useful(&self) -> bool {
        !self.title.is_empty()
            || !self.org.is_empty()
            || !self.phones.is_empty()
            || !self.addresses.is_empty()
    }
}

/// How sure it is that the lines read are a signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certainty {
    /// Marked as one (HTML's markup, the "-- " delimiter) or following a
    /// sign-off.
    Marked,
    /// The short lines a message ends with: taken only with the sender's
    /// name among them, or a phone number with a title or organization.
    Guessed,
}

/// What the signature of `mail` says about its sender, named `name` (the
/// header's, maybe empty) at `address`. `None` without a signature, or one
/// that says no more than a name.
pub fn found_in(mail: &Mail, name: &str, address: &str) -> Option<Found> {
    let (lines, certainty) = signature_of(mail)?;
    parse(&lines, certainty, name, address)
}

/// The lines of `mail`'s signature, and how sure that is.
pub fn signature_of(mail: &Mail) -> Option<(Vec<String>, Certainty)> {
    match mail.html.as_deref().filter(|h| !h.trim().is_empty()) {
        Some(html) => {
            let (text, marked) = html_with_signature(html);
            let marked = lines_of(clean(&marked).lines());
            if !marked.is_empty() {
                return Some((marked, Certainty::Marked));
            }
            signature_in(&before_quote(&text))
        }
        None => signature_in(&before_quote(mail.body.as_deref()?)),
    }
}

/// The signature at the end of `text` (what its writer wrote, the quote
/// cut): after the "-- " delimiter, else after a sign-off near the end,
/// else the short lines it ends with.
pub fn signature_in(text: &str) -> Option<(Vec<String>, Certainty)> {
    let all: Vec<&str> = text.lines().collect();
    if let Some(at) = all.iter().position(|l| l.trim_end() == "--") {
        let lines = lines_of(all[at + 1..].iter().copied());
        return (!lines.is_empty()).then_some((lines, Certainty::Marked));
    }
    let filled: Vec<usize> = (0..all.len())
        .filter(|&i| !all[i].trim().is_empty())
        .collect();
    let reach = &filled[filled.len().saturating_sub(SIGN_OFF_REACH)..];
    if let Some(&at) = reach.iter().rev().find(|&&i| sign_off(all[i])) {
        let lines = lines_of(all[at + 1..].iter().copied());
        if !lines.is_empty() {
            return Some((lines, Certainty::Marked));
        }
    }
    // The short lines it ends with, up to a long one (prose).
    let mut tail = Vec::new();
    for &i in filled.iter().rev() {
        let line = all[i].trim();
        if line.chars().count() > TAIL_CHARS || tail.len() == TAIL_LINES || sign_off(line) {
            break;
        }
        tail.push(line);
    }
    tail.reverse();
    let lines = lines_of(tail.into_iter());
    (!lines.is_empty()).then_some((lines, Certainty::Guessed))
}

/// A signature's lines as they are read: trimmed, cleaned, without empty
/// lines, rules, phones' "Sent from" lines and prose, up to a disclaimer,
/// at most `BLOCK_LINES`.
fn lines_of<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out = Vec::new();
    for line in lines {
        let line = narrow(&clean(line));
        let line = line.trim();
        if disclaimer(line) {
            break;
        }
        if !line.chars().any(char::is_alphanumeric)
            || line.chars().count() > LINE_CHARS
            || phone_signature(line)
        {
            continue;
        }
        out.push(collapse(line));
        if out.len() == BLOCK_LINES {
            break;
        }
    }
    out
}

/// `text` with full-width forms (as Japanese and Chinese signatures write
/// digits, colons and bars: "ＴＥＬ：０３－１２３４") as their ASCII
/// characters, and the ideographic space as a space.
fn narrow(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
            '\u{3000}' => ' ',
            _ => c,
        })
        .collect()
}

/// Whether `c` is a letter of a script without capitals (Han, kana,
/// Hangul, Arabic, Hebrew, Thai…), whose names and words aren't
/// capitalized.
fn uncased(c: char) -> bool {
    c.is_alphabetic() && !c.is_uppercase() && !c.is_lowercase()
}

/// Whether `text` holds a letter of a script without capitals.
fn has_uncased(text: &str) -> bool {
    text.chars().any(uncased)
}

/// What the signature `lines` say about their writer, named `name` (maybe
/// empty) at `address`. `None` where they say no more than a name, or,
/// `Guessed`, where nothing shows they are a signature.
pub fn parse(lines: &[String], certainty: Certainty, name: &str, address: &str) -> Option<Found> {
    let hint = Hint::new(name, address);
    let mut found = Found::default();
    let mut named = false;
    // Pieces not told apart yet: their place, and text.
    let mut unknown: Vec<(usize, String)> = Vec::new();
    let mut title_at = None;
    let mut postal = Postal::default();
    let mut place = 0usize;
    for line in lines {
        for piece in pieces(line) {
            place += 1;
            let piece = without_pronouns(&piece);
            let piece = piece.trim().trim_matches(|c: char| c == ',' || c == ';');
            let piece = piece.trim();
            if piece.is_empty() || skipped(piece) {
                postal.end(&mut found);
                continue;
            }
            // Phone numbers, labelled or as they are.
            let (phones, consumed) = phones_in(piece);
            if consumed {
                postal.end(&mut found);
                for phone in phones {
                    add_phone(&mut found.phones, phone);
                }
                continue;
            }
            // Postal addresses, over the pieces that continue them.
            if postal.take(piece, &mut found) {
                continue;
            }
            // The name.
            if let Some((who, rest)) = hint.name_in(piece) {
                if !named {
                    named = true;
                    if who.chars().count() <= FIELD_CHARS {
                        found.name = who.to_owned();
                    }
                }
                if let Some(rest) = rest
                    && !credentials(rest)
                {
                    work(rest, &hint, &mut found, &mut title_at, place, &mut unknown);
                }
                continue;
            }
            if !named && hint.unnamed() && place <= 2 && looks_like_name(piece) {
                named = true;
                found.name = piece.to_owned();
                continue;
            }
            work(piece, &hint, &mut found, &mut title_at, place, &mut unknown);
        }
    }
    postal.end(&mut found);
    // An organization by its place: just after the title, or just before
    // it (after the name), unclassified and shaped like one.
    let sure = certainty == Certainty::Marked || (named && !hint.unnamed());
    if found.org.is_empty()
        && sure
        && let Some(at) = title_at
        && let Some((_, org)) = unknown
            .iter()
            .find(|(p, s)| (*p == at + 1 || *p + 1 == at) && looks_like_org(s))
    {
        found.org = org.clone();
    }
    if certainty == Certainty::Guessed {
        let matched = named && !hint.unnamed();
        let shaped = !found.phones.is_empty() && (!found.title.is_empty() || !found.org.is_empty());
        if !matched && !shaped {
            return None;
        }
    }
    found.useful().then_some(found)
}

/// Tells a title and an organization in `piece` ("Title", "Org", "Title
/// at Org", "Title, Org"), else keeps it among the `unknown`.
fn work(
    piece: &str,
    hint: &Hint,
    found: &mut Found,
    title_at: &mut Option<usize>,
    place: usize,
    unknown: &mut Vec<(usize, String)>,
) {
    if piece.chars().count() > FIELD_CHARS {
        return;
    }
    if is_title(piece) {
        // "Title at Org", "Title @ Org", "Title, Org".
        let split = [" at ", " @ ", ", "].iter().find_map(|sep| {
            let (t, o) = piece.split_once(sep)?;
            let (t, o) = (t.trim(), o.trim());
            (is_title(t) && !is_title(o) && !o.is_empty() && (*sep != ", " || is_org(o, hint)))
                .then_some((t, o))
        });
        // An organization and a title written side by side in a script
        // without capitals ("株式会社アクメ 代表取締役").
        if split.is_none()
            && has_uncased(piece)
            && let Some((org, title)) = org_and_title(piece, hint)
        {
            if found.title.is_empty() {
                found.title = title;
                *title_at = Some(place);
            }
            if found.org.is_empty() {
                found.org = org;
            }
            return;
        }
        // An organization whose name has a title's word in it ("Acme
        // Marketing Ltd") is one by its legal form.
        if split.is_none() && legal_form(piece) {
            if found.org.is_empty() {
                found.org = piece.to_owned();
            }
            return;
        }
        let (title, org) = split.unwrap_or((piece, ""));
        if found.title.is_empty() {
            found.title = title.to_owned();
            *title_at = Some(place);
        }
        if !org.is_empty() && found.org.is_empty() {
            found.org = org.to_owned();
        }
        return;
    }
    if is_org(piece, hint) {
        if found.org.is_empty() {
            found.org = piece.to_owned();
        }
        return;
    }
    unknown.push((place, piece.to_owned()));
}

/// `piece` as an organization and a title side by side, split at a space,
/// in either order: (organization, title).
fn org_and_title(piece: &str, hint: &Hint) -> Option<(String, String)> {
    let parts: Vec<&str> = piece.split_whitespace().collect();
    (1..parts.len()).find_map(|i| {
        let (a, b) = (parts[..i].join(" "), parts[i..].join(" "));
        let org = |x: &str| is_org(x, hint) && !is_title(x);
        let title = |x: &str| is_title(x) && !legal_form(x);
        if org(&a) && title(&b) {
            Some((a, b))
        } else if title(&a) && org(&b) {
            Some((b, a))
        } else {
            None
        }
    })
}

/// The sender as the header and address name them, to know their name in
/// a signature and their organization by its domain.
struct Hint {
    /// The name's words, lowercase.
    words: Vec<String>,
    /// The address's local part's words ("ana.silva" → ana, silva).
    local: Vec<String>,
    /// The organization's part of the domain (`acme` of `ana@mail.acme.co.uk`),
    /// unless it's a mail service's.
    domain: Option<String>,
    /// The name without spaces, lowercase: names in scripts without
    /// spaces are written with or without one ("山田 太郎", "山田太郎").
    compact: String,
}

impl Hint {
    fn new(name: &str, address: &str) -> Self {
        let (local, domain) = address.rsplit_once('@').unwrap_or((address, ""));
        // A header's name that is the address itself names no one.
        let words = if name.contains('@') {
            Vec::new()
        } else {
            words(name)
        };
        let compact = words.concat();
        Self {
            words,
            compact,
            local: local
                .split(|c: char| !c.is_alphabetic())
                .filter(|w| w.chars().count() >= 2)
                .map(str::to_lowercase)
                .collect(),
            domain: organization_domain(domain),
        }
    }

    /// Whether the header gives no name to know them by.
    fn unnamed(&self) -> bool {
        self.words.is_empty()
    }

    /// Where `piece` starts with their name: the name as written there,
    /// and what follows it after a comma ("Ana Silva, PhD").
    fn name_in<'a>(&self, piece: &'a str) -> Option<(&'a str, Option<&'a str>)> {
        let (who, rest) = match piece.split_once(',') {
            Some((who, rest)) => (who.trim(), Some(rest.trim())),
            None => (piece, None),
        };
        if !looks_like_name(who) {
            return None;
        }
        let have = words(who);
        let known = if self.words.is_empty() {
            &self.local
        } else {
            &self.words
        };
        if known.is_empty() {
            return None;
        }
        // Every word of theirs, or (the header naming them in full) their
        // first or last name with another.
        let all = known.iter().all(|w| have.contains(w));
        let most = known.len() >= 2
            && have.len() >= 2
            && have.iter().filter(|w| known.contains(w)).count() >= 2.min(known.len());
        let local = self.words.is_empty() && have.iter().all(|w| self.local.contains(w));
        let compact = has_uncased(who) && have.concat() == self.compact;
        (all || most || local || compact).then_some((who, rest))
    }
}

/// The words of `text`, lowercase, of letters and digits.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// `text` with runs of whitespace as one space.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The organization's label of `domain` (`acme` of `mail.acme.co.uk`),
/// unless it's a mail service's (`gmail.com`), where it says nothing.
fn organization_domain(domain: &str) -> Option<String> {
    const SERVICES: &[&str] = &[
        "gmail",
        "googlemail",
        "outlook",
        "hotmail",
        "live",
        "msn",
        "yahoo",
        "ymail",
        "icloud",
        "me",
        "mac",
        "aol",
        "proton",
        "protonmail",
        "pm",
        "gmx",
        "web",
        "mail",
        "yandex",
        "zoho",
        "fastmail",
        "tutanota",
        "tuta",
        "hey",
        "qq",
        "163",
        "126",
        "naver",
        "comcast",
        "pinal",
        "orange",
        "free",
        "libero",
        "seznam",
        "wp",
        "o2",
        "t-online",
        "rediffmail",
        "posteo",
    ];
    const SECOND: &[&str] = &[
        "co", "com", "org", "net", "ac", "gov", "edu", "ne", "or", "gv",
    ];
    let domain = domain.trim().trim_end_matches('.').to_lowercase();
    let labels: Vec<&str> = domain.split('.').filter(|l| !l.is_empty()).collect();
    if labels.len() < 2 {
        return None;
    }
    let n = labels.len();
    let label = if n >= 3 && SECOND.contains(&labels[n - 2]) {
        labels[n - 3]
    } else {
        labels[n - 2]
    };
    (label.chars().count() >= 3 && !SERVICES.contains(&label)).then(|| {
        label
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
    })
}

/// A line split where signatures separate things on one line: bars,
/// bullets and dots, and dashes with spaces around them.
fn pieces(line: &str) -> Vec<String> {
    static SEPARATORS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || Regex::new(r"\s*[|•·∙◦⋅¦‖]\s*|\s+[-–—]\s+").expect("separators"),
        crate::manage::memory::REGEX_IDLE,
    );
    SEPARATORS
        .get()
        .split(line)
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `piece` without pronouns ("(she/her)", "they/them").
fn without_pronouns(piece: &str) -> String {
    static PRONOUNS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(
            r"(?i)\(?\b(?:she|he|they|ze|xe|ey)\s*/\s*(?:her|hers|him|his|them|theirs|hir|zir|xem|em)(?:\s*/\s*[a-z]+)?\b\)?",
        )
        .expect("pronouns")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    PRONOUNS.get().replace_all(piece, "").into_owned()
}

/// Whether `piece` is something a card doesn't take from a signature:
/// email addresses, handles, links and social networks, sign-offs.
fn skipped(piece: &str) -> bool {
    static LINK: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(
            r"(?i)https?://|\bwww\.|^@\w|\S@\S|\b[a-z0-9-]+\.(?:com|org|net|io|co|ai|app|dev|me|info|biz|edu|gov|eu|uk|de|fr|es|it|nl|ch|at|se|no|dk|fi|be|pl|pt|br|mx|ca|au|jp|cn|in|ru|tech|xyz|online|site|studio|agency|email)(?:/\S*)?\b",
        )
        .expect("links")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    const SOCIAL: &[&str] = &[
        "linkedin",
        "twitter",
        "facebook",
        "instagram",
        "github",
        "gitlab",
        "youtube",
        "tiktok",
        "mastodon",
        "bluesky",
        "skype",
        "calendly",
        "wechat",
        "weixin",
        "微信",
        "weibo",
        "微博",
        "vk",
        "вконтакте",
        "xing",
    ];
    let lower = piece.to_lowercase();
    LINK.get().is_match(piece)
        || words(&lower).iter().any(|w| SOCIAL.contains(&w.as_str()))
        || sign_off(piece)
}

/// Whether `line` is a sign-off ("Best regards,", "Thanks!", "Cheers").
fn sign_off(line: &str) -> bool {
    const SIGN_OFFS: &[&str] = &[
        "best",
        "best regards",
        "kind regards",
        "warm regards",
        "warmest regards",
        "regards",
        "many thanks",
        "thanks",
        "thank you",
        "thanks again",
        "thanks in advance",
        "cheers",
        "sincerely",
        "sincerely yours",
        "yours sincerely",
        "yours truly",
        "yours faithfully",
        "yours",
        "all the best",
        "best wishes",
        "with best wishes",
        "kindest regards",
        "with regards",
        "with kind regards",
        "respectfully",
        "take care",
        "talk soon",
        "speak soon",
        "cordially",
        "thx",
        "br",
        "mit freundlichen grüßen",
        "mit freundlichen grüssen",
        "viele grüße",
        "beste grüße",
        "liebe grüße",
        "gruß",
        "grüße",
        "cordialement",
        "bien cordialement",
        "bien à vous",
        "saludos",
        "un saludo",
        "atentamente",
        "cordiales saludos",
        "saluti",
        "cordiali saluti",
        "met vriendelijke groet",
        "groeten",
        "atenciosamente",
        "abraços",
        "med vänliga hälsningar",
        "vänliga hälsningar",
        "hälsningar",
        "med venlig hilsen",
        "mvh",
        "pozdrawiam",
        "danke",
        "vielen dank",
        "mit besten grüßen",
        "freundliche grüße",
        "herzliche grüße",
        "merci",
        "merci beaucoup",
        "salutations",
        "bien à toi",
        "gracias",
        "muchas gracias",
        "un abrazo",
        "obrigado",
        "obrigada",
        "cumprimentos",
        "att",
        "с уважением",
        "с наилучшими пожеланиями",
        "всего доброго",
        "спасибо",
        "よろしくお願いします",
        "よろしくお願いいたします",
        "よろしくお願い致します",
        "宜しくお願いいたします",
        "敬具",
        "以上",
        "此致",
        "此致敬礼",
        "敬礼",
        "祝好",
        "谢谢",
        "謝謝",
        "顺祝商祺",
        "مع التحية",
        "مع خالص التحية",
        "مع أطيب التحيات",
        "تحياتي",
        "شكرا",
        "شكراً",
        "בברכה",
        "תודה",
        "בכבוד רב",
    ];
    let lower = line
        .trim()
        .trim_end_matches(|c: char| {
            c.is_ascii_punctuation() || c.is_whitespace() || "。、，！،".contains(c)
        })
        .to_lowercase();
    lower.chars().count() <= 40 && SIGN_OFFS.contains(&lower.as_str())
}

/// Whether `line` starts a disclaimer or notice, where a signature ends.
fn disclaimer(line: &str) -> bool {
    const STARTS: &[&str] = &[
        "confidential",
        "confidentiality",
        "disclaimer",
        "this e-mail",
        "this email",
        "this message",
        "this communication",
        "the information contained",
        "the information in this",
        "the contents of this",
        "privileged",
        "notice:",
        "important notice",
        "please consider the environment",
        "think before you print",
        "please don't print",
        "please do not print",
        "diese e-mail",
        "diese nachricht",
        "vertraulich",
        "ce message",
        "ce courriel",
        "ce courrier électronique",
        "confidentiel",
        "este mensaje",
        "este correo",
        "confidencial",
        "aviso legal",
        "esta mensagem",
        "este e-mail",
        "это сообщение",
        "данное сообщение",
        "конфиденциально",
        "この電子メール",
        "このメール",
        "本メール",
        "本邮件",
        "本郵件",
        "此邮件",
        "此郵件",
        "هذه الرسالة",
        "هذا البريد",
        "הודעה זו",
        "הודעת דואר זו",
    ];
    let lower = line
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    STARTS.iter().any(|s| lower.starts_with(s))
}

/// The phone numbers in `piece` (fax numbers aside), and whether `piece`
/// is only that: labelled numbers ("T: +1 555 010 0199", "Mobile 070…"),
/// or a number alone.
fn phones_in(piece: &str) -> (Vec<String>, bool) {
    static LABELLED: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(
            r"(?i)(?:^|[\s,;(])(tel(?:ephone)?|t|phone|ph|p|mobile|mob|m|cell(?:ular)?|cel|c|office|off|o|direct(?: line)?|dir|dd|d|work|w|main|home|h|fax|f|tél|tlf|telefon|telefono|teléfono|telefone|telemóvel|telemovel|mobil|handy|móvil|movil|celular|whatsapp|тел|телефон|моб|мобильный|сот|факс|電話|携帯|携帯電話|手机|手機|电话|直通|傳真|传真|ファックス|هاتف|جوال|موبايل|فاكس|טל|טלפון|נייד|פקס)\.?['׳]?\s*[:：.]?\s*(\+?\(?\d[\d\s().\-/\u{a0}]{5,24}\d(?:\s*(?:ext\.?|x|#)\s*\d{1,6})?)",
        )
        .expect("labelled phones")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    static ALONE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(r"(?i)^\+?\(?\d[\d\s().\-\u{a0}]{5,24}\d(?:\s*(?:ext\.?|x|#)\s*\d{1,6})?$")
                .expect("phone")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    let mut phones = Vec::new();
    let mut labelled = false;
    for caps in LABELLED.get().captures_iter(piece) {
        let label = caps[1].to_lowercase();
        let number = caps[2].trim();
        if !phone_shaped(number, true) {
            continue;
        }
        labelled = true;
        if !matches!(
            label.as_str(),
            "fax" | "f" | "факс" | "傳真" | "传真" | "ファックス" | "فاكس" | "פקס"
        ) {
            phones.push(collapse(number));
        }
    }
    if labelled {
        return (phones, true);
    }
    if ALONE.get().is_match(piece) && phone_shaped(piece, false) {
        return (vec![collapse(piece)], true);
    }
    (Vec::new(), false)
}

/// Whether `number` has a phone number's shape: 7 to 15 digits (E.164's
/// most) before any extension, and, without a label, a "+" or "(" or two
/// separators between groups, and not a date or a ZIP+4 code.
fn phone_shaped(number: &str, labelled: bool) -> bool {
    static EXTENSION: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || Regex::new(r"(?i)\s*(?:ext\.?|x|#)\s*\d{1,6}$").expect("extension"),
        crate::manage::memory::REGEX_IDLE,
    );
    static DATE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(r"^(?:\d{4}[-./]\d{1,2}[-./]\d{1,2}|\d{1,2}[-./]\d{1,2}[-./]\d{2,4})$")
                .expect("date")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    static ZIP4: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || Regex::new(r"^\d{5}-\d{4}$").expect("zip"),
        crate::manage::memory::REGEX_IDLE,
    );
    let main = EXTENSION.get().replace(number.trim(), "");
    let main = main.trim();
    let digits = main.chars().filter(char::is_ascii_digit).count();
    if !(7..=15).contains(&digits) || DATE.get().is_match(main) || ZIP4.get().is_match(main) {
        return false;
    }
    if labelled {
        return true;
    }
    let groups = main
        .split(|c: char| !c.is_ascii_digit())
        .filter(|g| !g.is_empty())
        .count();
    main.starts_with('+') || main.starts_with('(') || groups >= 3
}

/// Adds `phone` to `phones` unless it's there (the same number written
/// another way) or they're full.
fn add_phone(phones: &mut Vec<String>, phone: String) {
    if phones.len() < MAX_PHONES && !phones.iter().any(|p| same_phone(p, &phone)) {
        phones.push(phone);
    }
}

/// Whether `a` and `b` are the same number (as duplicate contacts compare
/// them: by their last nine digits), or, too short to compare so, the same
/// digits.
fn same_phone(a: &str, b: &str) -> bool {
    use crate::manage::backend::contact_merge::phone_key;
    match (phone_key(a), phone_key(b)) {
        (Some(a), Some(b)) => a == b,
        _ => {
            let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
            digits(a) == digits(b)
        }
    }
}

/// Whether `a` and `b` say the same, case, spacing and punctuation aside.
fn same_text(a: &str, b: &str) -> bool {
    words(a) == words(b)
}

/// What a piece of a postal address is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// "Address: …": an address of its own.
    Labelled,
    /// A street and number, or a post office box.
    Street,
    /// A suite, floor or building: kept with a street or postal code.
    Unit,
    /// A city with its postal code; `alone` where its shape is clear
    /// enough without a street ("Springfield, IL 62701", "SW1A 1AA").
    Postal { alone: bool },
    /// A country, ending an address.
    Country,
}

fn part(piece: &str) -> Option<Part> {
    static LABEL: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(r"(?i)^(?:address|addr|adresse|dirección|direccion|indirizzo|endereço|morada|adres|anschrift|адрес|地址|住所|所在地|عنوان|العنوان|כתובת)\s*[:：]\s*\S")
            .expect("address label")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    static STREET: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(
            r"(?i)(?:\b\d+[a-z]?\b(?:\s+[\p{L}'.-]+){1,5}?\s+(?:street|st|avenue|ave|av|road|rd|boulevard|blvd|lane|ln|drive|dr|way|court|ct|place|pl|square|sq|parkway|pkwy|highway|hwy|terrace|ter|circle|cir|plaza|crescent|close|row|alley|trail|broadway)\b\.?)|(?:^(?:rue|avenue|av\.|calle|c/|avenida|avda\.?|via|viale|corso|piazza|rua|praça|carrer|chemin|boulevard|plaza|paseo|ulica|ul\.)\s+\S.*\d)|(?:\w*(?:straße|strasse|str\.|weg|platz|gasse|allee|damm|gatan|vägen|torget|vej|gade|laan|straat|gracht|plein|veien|gata|katu)\s*\d)|(?:\b(?:p\.?\s?o\.?\s?box|post office box|postfach|apartado|case postale|casilla|caixa postal|а/я)\s*\d+)|(?:(?:^|[\s,])(?:ул\.|улица|пр-т|просп\.|проспект|пер\.|переулок|наб\.|набережная|бульвар|б-р|шоссе|пл\.|площадь)\s*\S)|(?:(?:شارع|طريق|רחוב|רח'|שדרות|שד')\s*\S)|(?:\p{Han}{1,6}[都道府県省]\p{Han}{1,8}[市区郡町村])|(?:\p{Han}{1,8}[市区區县縣]\p{Han}{0,12}(?:路|街|道|大道)(?:\p{Han}{1,3}段)?\s*\d+\s*[号號])|(?:[市区]\p{Han}{0,8}\P{Han}{0,6}\d+(?:-\d+){1,2})",
        )
        .expect("street")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    static UNIT: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(r"(?i)^(?:suite|ste\.?|floor|fl\.?|unit|apt\.?|apartment|building|bldg\.?|room|rm\.?|level|stock|etage|étage|piso|planta|#)\s*\S{1,8}$|^\d+(?:st|nd|rd|th)\s+floor$")
            .expect("unit")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    static US: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || Regex::new(r"\p{L}.*,?\s+[A-Z]{2}\s+\d{5}(?:-\d{4})?$").expect("us postal"),
        crate::manage::memory::REGEX_IDLE,
    );
    static UK: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(r"\b(?:[A-Z]{1,2}\d[A-Z\d]?\s*\d[A-Z]{2}|[A-Z]\d[A-Z]\s?\d[A-Z]\d)\b")
                .expect("uk or ca postal")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    static JP: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || Regex::new(r"〒\s*\d{3}-\d{4}").expect("jp postal"),
        crate::manage::memory::REGEX_IDLE,
    );
    static CODE_CITY: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(r"^(?:[A-Z]{1,2}[- ])?\d{4,5}(?:\s?[A-Z]{2})?\s+\p{Lu}\p{L}+|^\p{Lu}\p{L}+(?:\s\p{Lu}\p{L}+)*,?\s+\d{4,6}$|^\d{6},?\s+(?:г\.\s*)?\p{Lu}\p{L}+|^\d{5}-\d{3}\s+\p{Lu}\p{L}+")
            .expect("postal code and city")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    if LABEL.get().is_match(piece) {
        return Some(Part::Labelled);
    }
    let digits = piece.chars().any(|c| c.is_ascii_digit());
    if digits && STREET.get().is_match(piece) {
        return Some(Part::Street);
    }
    if UNIT.get().is_match(piece) {
        return Some(Part::Unit);
    }
    if digits && (US.get().is_match(piece) || JP.get().is_match(piece)) {
        return Some(Part::Postal { alone: true });
    }
    if digits && UK.get().is_match(piece) && piece.chars().filter(|c| c.is_alphabetic()).count() > 4
    {
        return Some(Part::Postal { alone: true });
    }
    if digits && CODE_CITY.get().is_match(piece) {
        return Some(Part::Postal { alone: false });
    }
    if country(piece) {
        return Some(Part::Country);
    }
    None
}

/// Whether `piece` names a country (as signatures end addresses with).
fn country(piece: &str) -> bool {
    const COUNTRIES: &[&str] = &[
        "usa",
        "u s a",
        "us",
        "u s",
        "united states",
        "united states of america",
        "uk",
        "u k",
        "united kingdom",
        "great britain",
        "england",
        "scotland",
        "wales",
        "northern ireland",
        "ireland",
        "canada",
        "australia",
        "new zealand",
        "germany",
        "deutschland",
        "france",
        "spain",
        "españa",
        "italy",
        "italia",
        "netherlands",
        "the netherlands",
        "nederland",
        "belgium",
        "belgië",
        "belgique",
        "switzerland",
        "schweiz",
        "suisse",
        "svizzera",
        "austria",
        "österreich",
        "sweden",
        "sverige",
        "norway",
        "norge",
        "denmark",
        "danmark",
        "finland",
        "suomi",
        "iceland",
        "portugal",
        "poland",
        "polska",
        "czech republic",
        "czechia",
        "slovakia",
        "hungary",
        "romania",
        "bulgaria",
        "greece",
        "turkey",
        "türkiye",
        "luxembourg",
        "estonia",
        "latvia",
        "lithuania",
        "croatia",
        "slovenia",
        "serbia",
        "ukraine",
        "mexico",
        "méxico",
        "brazil",
        "brasil",
        "argentina",
        "chile",
        "colombia",
        "peru",
        "perú",
        "uruguay",
        "japan",
        "china",
        "taiwan",
        "hong kong",
        "south korea",
        "korea",
        "india",
        "singapore",
        "malaysia",
        "indonesia",
        "philippines",
        "thailand",
        "vietnam",
        "israel",
        "united arab emirates",
        "uae",
        "saudi arabia",
        "qatar",
        "egypt",
        "south africa",
        "nigeria",
        "kenya",
        "morocco",
        "estados unidos",
        "reino unido",
        "alemania",
        "francia",
        "japón",
        "suiza",
        "países bajos",
        "alemanha",
        "espanha",
        "frança",
        "suíça",
        "japão",
        "états unis",
        "royaume uni",
        "allemagne",
        "espagne",
        "italie",
        "japon",
        "chine",
        "pays bas",
        "belgien",
        "frankreich",
        "spanien",
        "italien",
        "vereinigte staaten",
        "vereinigtes königreich",
        "niederlande",
        "россия",
        "российская федерация",
        "рф",
        "日本",
        "中国",
        "中國",
        "中华人民共和国",
        "中華人民共和國",
        "台灣",
        "台湾",
        "香港",
        "대한민국",
        "한국",
        "ישראל",
        "مصر",
        "السعودية",
        "المملكة العربية السعودية",
        "الإمارات",
        "الإمارات العربية المتحدة",
        "الأردن",
        "لبنان",
        "المغرب",
        "قطر",
    ];
    let key = words(piece).join(" ");
    piece.chars().count() <= 40 && COUNTRIES.contains(&key.as_str())
}

/// Postal addresses as they're read, over the pieces and lines that
/// continue them.
#[derive(Default)]
struct Postal {
    parts: Vec<String>,
    /// It has a street or a postal code clear on its own (a unit or a
    /// country alone isn't an address).
    core: bool,
    /// The last piece was its postal code.
    closing: bool,
}

impl Postal {
    /// Takes `piece` if it's part of an address, ending the one before
    /// where it starts another.
    fn take(&mut self, piece: &str, found: &mut Found) -> bool {
        let Some(kind) = part(piece) else {
            self.end(found);
            return false;
        };
        let open = !self.parts.is_empty();
        match kind {
            Part::Labelled => {
                self.end(found);
                let value = piece.split_once([':', '：']).map_or(piece, |(_, v)| v);
                self.parts.push(value.trim().to_owned());
                self.core = true;
            }
            Part::Street => {
                if open && (self.core || self.closing) {
                    self.end(found);
                }
                self.parts.push(piece.to_owned());
                self.core = true;
            }
            Part::Unit => {
                if open && self.closing {
                    self.end(found);
                }
                self.parts.push(piece.to_owned());
            }
            Part::Postal { alone } => {
                if open && self.closing {
                    self.end(found);
                }
                if !self.parts.is_empty() || alone {
                    self.parts.push(piece.to_owned());
                    self.core = true;
                    self.closing = true;
                } else {
                    // A postal code and city alone, shaped too loosely:
                    // not taken, nor anything else.
                    return false;
                }
            }
            Part::Country => {
                if !open {
                    return false;
                }
                self.parts.push(piece.to_owned());
                self.end(found);
                return true;
            }
        }
        true
    }

    /// Keeps the address read so far, if it is one.
    fn end(&mut self, found: &mut Found) {
        let parts = std::mem::take(&mut self.parts);
        let core = std::mem::take(&mut self.core);
        self.closing = false;
        if !core || parts.is_empty() {
            return;
        }
        let address = collapse(&parts.join(", ").replace(",,", ","));
        if address.chars().count() <= ADDRESS_CHARS
            && found.addresses.len() < MAX_ADDRESSES
            && !found.addresses.iter().any(|a| same_text(a, &address))
        {
            found.addresses.push(address);
        }
    }
}

/// Whether `piece` reads as a job title, by the words titles use.
fn is_title(piece: &str) -> bool {
    const TITLES: &[&str] = &[
        "engineer",
        "engineering",
        "manager",
        "management",
        "director",
        "president",
        "vice",
        "vp",
        "svp",
        "evp",
        "avp",
        "ceo",
        "cto",
        "cfo",
        "coo",
        "cmo",
        "cio",
        "ciso",
        "cpo",
        "cro",
        "founder",
        "cofounder",
        "co-founder",
        "owner",
        "partner",
        "head",
        "lead",
        "officer",
        "specialist",
        "consultant",
        "analyst",
        "developer",
        "designer",
        "architect",
        "administrator",
        "admin",
        "coordinator",
        "assistant",
        "associate",
        "executive",
        "representative",
        "rep",
        "advisor",
        "adviser",
        "attorney",
        "lawyer",
        "counsel",
        "paralegal",
        "solicitor",
        "barrister",
        "accountant",
        "auditor",
        "controller",
        "professor",
        "lecturer",
        "researcher",
        "scientist",
        "fellow",
        "editor",
        "producer",
        "recruiter",
        "chair",
        "chairman",
        "chairwoman",
        "chairperson",
        "secretary",
        "treasurer",
        "principal",
        "supervisor",
        "intern",
        "trainee",
        "technician",
        "nurse",
        "doctor",
        "physician",
        "surgeon",
        "dentist",
        "pharmacist",
        "therapist",
        "strategist",
        "writer",
        "author",
        "journalist",
        "agent",
        "broker",
        "realtor",
        "teacher",
        "librarian",
        "clerk",
        "officer",
        "operator",
        "planner",
        "buyer",
        "economist",
        "photographer",
        "translator",
        "interpreter",
        "student",
        "postdoc",
        "dean",
        "provost",
        "rector",
        "superintendent",
        "commissioner",
        "councillor",
        "councilor",
        "mayor",
        "senator",
        "governor",
        "minister",
        "ambassador",
        "pastor",
        "reverend",
        "evangelist",
        "advocate",
        "chief",
        "senior",
        "junior",
        "staff",
        "programmer",
        "tester",
        "devops",
        "sre",
        "marketer",
        "sales",
        "marketing",
        "support",
        "success",
        "operations",
        "ops",
        "hr",
        "recruiting",
        "geschäftsführer",
        "geschäftsführerin",
        "leiter",
        "leiterin",
        "berater",
        "beraterin",
        "ingenieur",
        "ingenieurin",
        "directeur",
        "directrice",
        "responsable",
        "chargé",
        "chargée",
        "gérant",
        "gérante",
        "ingénieur",
        "director",
        "directora",
        "gerente",
        "jefe",
        "jefa",
        "ingeniero",
        "ingeniera",
        "abogado",
        "abogada",
        "responsabile",
        "direttore",
        "direttrice",
        // German, French, Spanish and Portuguese besides.
        "referent",
        "referentin",
        "sachbearbeiter",
        "sachbearbeiterin",
        "vorstand",
        "prokurist",
        "inhaber",
        "inhaberin",
        "chef",
        "conseiller",
        "conseillère",
        "fondateur",
        "fondatrice",
        "fundador",
        "fundadora",
        "diretor",
        "diretora",
        "engenheiro",
        "engenheira",
        "coordenador",
        "coordenadora",
        "coordinador",
        "coordinadora",
        "asesor",
        "asesora",
        "socio",
        "socia",
        "sócio",
        "sócia",
        "advogado",
        "advogada",
        "presidente",
        "gestor",
        "gestora",
        // Russian.
        "директор",
        "менеджер",
        "руководитель",
        "начальник",
        "инженер",
        "специалист",
        "разработчик",
        "юрист",
        "бухгалтер",
        "аналитик",
        "консультант",
        "президент",
        "основатель",
        "заместитель",
        "генеральный",
        "главный",
        "ведущий",
        "старший",
        "дизайнер",
        "архитектор",
        "координатор",
        "помощник",
        "профессор",
        "редактор",
    ];
    // Scripts without spaces or with prefixes joined to words (Han, kana,
    // Arabic, Hebrew): found within the text.
    const WITHIN: &[&str] = &[
        "部長",
        "課長",
        "係長",
        "社長",
        "会長",
        "取締役",
        "代表",
        "主任",
        "室長",
        "支店長",
        "所長",
        "担当",
        "マネージャー",
        "ディレクター",
        "エンジニア",
        "デザイナー",
        "コンサルタント",
        "プロデューサー",
        "経理",
        "经理",
        "經理",
        "总监",
        "總監",
        "主管",
        "工程师",
        "工程師",
        "董事",
        "总裁",
        "總裁",
        "主席",
        "助理",
        "专员",
        "專員",
        "顾问",
        "顧問",
        "首席",
        "教授",
        "研究员",
        "研究員",
        "设计师",
        "設計師",
        "律师",
        "律師",
        "会计",
        "會計",
        "مدير",
        "مديرة",
        "مهندس",
        "رئيس",
        "مستشار",
        "محاسب",
        "محامي",
        "أخصائي",
        "منسق",
        "مساعد",
        "نائب",
        "مؤسس",
        "أستاذ",
        "מנהל",
        "מהנדס",
        "יועץ",
        "יועצת",
        "מנכ\"ל",
        "סמנכ\"ל",
        "סמנכ״ל",
        "מנכ״ל",
        "ראש צוות",
        "עו\"ד",
        "רו\"ח",
        "מייסד",
        "מייסדת",
        "מעצב",
        "מעצבת",
        "מפתח",
        "מפתחת",
        "רכז",
        "רכזת",
        "פרופסור",
    ];
    let w = words(piece);
    !w.is_empty()
        && w.len() <= 10
        && (w.iter().any(|w| TITLES.contains(&w.as_str()))
            || (has_uncased(piece) && WITHIN.iter().any(|t| piece.contains(t))))
}

/// Whether `piece` names a legal form ("Inc.", "GmbH", "S.A."), as an
/// organization's name ends.
fn legal_form(piece: &str) -> bool {
    static FORM: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || {
            Regex::new(
            r"\b(?:Inc|LLC|L\.L\.C|Ltd|LTD|Ltda|LTDA|Limited|SASU|EURL|S/A|GmbH|gGmbH|AG|SA|S\.A|SAS|S\.A\.S|SARL|SL|S\.L|SRL|S\.r\.l|SpA|S\.p\.A|BV|B\.V|NV|N\.V|Corp|PLC|plc|Pty|LLP|LP|KG|OHG|eV|e\.V|Oy|Oyj|AB|AS|A/S|ApS|KK|K\.K|SE|Co)\b\.?",
        )
        .expect("legal forms")
        },
        crate::manage::memory::REGEX_IDLE,
    );
    // Russian forms, and others whose scripts have no word boundary
    // before them: found within the text.
    static CYRILLIC: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
        || Regex::new(r"\b(?:ООО|ОАО|ЗАО|ПАО|АО|НКО|ИП|ГК)\b").expect("russian legal forms"),
        crate::manage::memory::REGEX_IDLE,
    );
    const WITHIN: &[&str] = &[
        "株式会社",
        "有限会社",
        "合同会社",
        "(株)",
        "㈱",
        "(有)",
        "有限公司",
        "股份",
        "公司",
        "集团",
        "集團",
        "בע\"מ",
        "בע״מ",
        "شركة",
        "ش.م.م",
        "ش.م.ع",
        "مؤسسة",
    ];
    FORM.get().is_match(piece)
        || CYRILLIC.get().is_match(piece)
        || WITHIN.iter().any(|f| piece.contains(f))
}

/// Whether `piece` reads as an organization: by its legal form or a word
/// organizations' names use, or as the sender's domain names it.
fn is_org(piece: &str, hint: &Hint) -> bool {
    const NAMES: &[&str] = &[
        "incorporated",
        "corporation",
        "company",
        "university",
        "universität",
        "universidad",
        "université",
        "università",
        "college",
        "institute",
        "institut",
        "instituto",
        "school",
        "academy",
        "foundation",
        "stiftung",
        "fundación",
        "group",
        "gruppe",
        "groupe",
        "grupo",
        "lab",
        "labs",
        "laboratory",
        "laboratories",
        "hospital",
        "clinic",
        "agency",
        "association",
        "bank",
        "partners",
        "technologies",
        "technology",
        "solutions",
        "systems",
        "studio",
        "studios",
        "consulting",
        "consultancy",
        "ventures",
        "capital",
        "holdings",
        "industries",
        "enterprises",
        "media",
        "software",
        "services",
        "council",
        "ministry",
        "society",
        "trust",
        "llp",
        "co-op",
        "cooperative",
        "network",
        "networks",
        "press",
        "publishing",
        "records",
        "law",
        "firm",
        "associates",
        "international",
        "global",
        "universidade",
        "fundação",
        "empresa",
        "compañía",
        "companhia",
        "société",
        "gesellschaft",
        "университет",
        "институт",
        "компания",
        "группа",
        "банк",
        "фонд",
        "агентство",
        "холдинг",
    ];
    const WITHIN: &[&str] = &[
        "大学",
        "大學",
        "研究所",
        "銀行",
        "银行",
        "医院",
        "醫院",
        "病院",
        "学院",
        "學院",
        "جامعة",
        "بنك",
        "مستشفى",
        "معهد",
        "אוניברסיטת",
        "האוניברסיטה",
        "בנק",
        "מכון",
    ];
    if piece.chars().count() > FIELD_CHARS {
        return false;
    }
    if legal_form(piece)
        || words(piece).iter().any(|w| NAMES.contains(&w.as_str()))
        || (has_uncased(piece) && WITHIN.iter().any(|n| piece.contains(n)))
    {
        return true;
    }
    // Named as their domain is: "Acme" or "ACME Corp" for acme.com.
    hint.domain.as_ref().is_some_and(|d| {
        let flat: String = piece
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .to_lowercase();
        words(piece).len() <= 6 && flat.contains(d.as_str())
    })
}

/// Whether `piece`, unclassified, could be an organization by its place:
/// short, a few words, starting with a capital or a digit.
fn looks_like_org(piece: &str) -> bool {
    let w = words(piece);
    (1..=6).contains(&w.len())
        && piece.chars().count() <= 60
        && piece
            .chars()
            .next()
            .is_some_and(|c| c.is_uppercase() || c.is_ascii_digit() || uncased(c))
        && !sign_off(piece)
}

/// Whether `piece` could be a person's name: two to five words of letters,
/// each capitalized (or a particle, "van", "de"), or an initial.
fn looks_like_name(piece: &str) -> bool {
    const PARTICLES: &[&str] = &[
        "de", "da", "do", "dos", "das", "del", "della", "der", "den", "di", "du", "la", "le",
        "van", "von", "y", "e", "bin", "binti", "al", "ibn", "ten", "ter", "zu", "af", "st",
    ];
    let w: Vec<&str> = piece.split_whitespace().collect();
    // Written without spaces: one word of a script without capitals
    // ("山田太郎"), two to eight letters.
    let unspaced =
        w.len() == 1 && w[0].chars().all(uncased) && (2..=8).contains(&w[0].chars().count());
    if !(unspaced || (2..=5).contains(&w.len())) || piece.chars().count() > 60 {
        return false;
    }
    let shaped = w.iter().all(|word| {
        let letters = word
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, '-' | '\'' | '’' | '.' | '・'));
        let first = word
            .chars()
            .next()
            .is_some_and(|c| c.is_uppercase() || uncased(c));
        letters && (first || PARTICLES.contains(word))
    });
    shaped && !is_title(piece) && !sign_off(piece) && !country(piece)
}

/// Whether what follows a name after a comma is credentials ("PhD",
/// "MBA, CPA", "Esq."), not a title.
fn credentials(rest: &str) -> bool {
    !rest.is_empty()
        && !is_title(rest)
        && rest.split([',', ' ']).filter(|t| !t.is_empty()).all(|t| {
            t.chars().count() <= 6
                && t.chars().any(char::is_uppercase)
                && t.chars().all(|c| c.is_alphabetic() || c == '.')
        })
}

/// What a signature offers to add to the address book, or to change on
/// the card already there: only what the card doesn't say yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Suggestion {
    /// Their address, lowercase: a new card's.
    pub address: String,
    /// The card it updates (its UID); a new card where `None`.
    pub uid: Option<String>,
    /// A name for a new card, or for one without a name.
    pub name: Option<String>,
    /// A title or organization the card doesn't have (or has another).
    pub title: Option<String>,
    pub org: Option<String>,
    /// Phone numbers and postal addresses the card doesn't have.
    pub phones: Vec<String>,
    pub addresses: Vec<String>,
}

impl Suggestion {
    /// What `found` (in the signature of `address`, named `name` by the
    /// header) adds to `card`, or makes a new card of. `None` where it
    /// adds nothing.
    pub fn new(found: &Found, card: Option<&Card>, name: &str, address: &str) -> Option<Self> {
        let new = |value: &str, had: &str| {
            (!value.is_empty() && !same_text(value, had)).then(|| value.to_owned())
        };
        let s = match card {
            Some(card) => Self {
                address: address.to_owned(),
                uid: Some(card.uid.clone()),
                name: card
                    .name
                    .trim()
                    .is_empty()
                    .then(|| found.name.clone())
                    .filter(|n| !n.is_empty()),
                title: new(&found.title, &card.title),
                org: new(&found.org, &card.org),
                phones: found
                    .phones
                    .iter()
                    .filter(|p| !card.phones.iter().any(|h| same_phone(h, p)))
                    .cloned()
                    .collect(),
                addresses: found
                    .addresses
                    .iter()
                    .filter(|a| !card.addresses.iter().any(|h| same_text(h, a)))
                    .cloned()
                    .collect(),
            },
            None => Self {
                address: address.to_owned(),
                uid: None,
                name: [found.name.as_str(), name.trim()]
                    .into_iter()
                    .find(|n| !n.is_empty() && !n.contains('@'))
                    .map(str::to_owned),
                title: new(&found.title, ""),
                org: new(&found.org, ""),
                phones: found.phones.clone(),
                addresses: found.addresses.clone(),
            },
        };
        let changes = s.title.is_some()
            || s.org.is_some()
            || !s.phones.is_empty()
            || !s.addresses.is_empty()
            || s.uid.is_some() && s.name.is_some();
        changes.then_some(s)
    }

    /// Whether it changes a card already there, rather than adding one.
    pub fn updates(&self) -> bool {
        self.uid.is_some()
    }

    /// `card` with what this suggests: the name where it has none, the
    /// title and organization, and the phone numbers and addresses it
    /// doesn't have yet (each compared again, as `card` may be newer than
    /// what this was made from); their address where it lacks it.
    pub fn apply(&self, mut card: Card) -> Card {
        if let Some(name) = &self.name
            && card.name.trim().is_empty()
        {
            card.name = name.clone();
        }
        if let Some(title) = &self.title {
            card.title = title.clone();
        }
        if let Some(org) = &self.org {
            card.org = org.clone();
        }
        for phone in &self.phones {
            if !card.phones.iter().any(|h| same_phone(h, phone)) {
                card.phones.push(phone.clone());
            }
        }
        for address in &self.addresses {
            if !card.addresses.iter().any(|h| same_text(h, address)) {
                card.addresses.push(address.clone());
            }
        }
        if !self.address.is_empty()
            && !card
                .emails
                .iter()
                .any(|e| e.trim().eq_ignore_ascii_case(&self.address))
        {
            card.emails.push(self.address.clone());
        }
        card
    }
}

/// The suggestion the contact panel offers for `address` (named `name` by
/// the header; their card, if any, `card`): from the newest signature of
/// theirs among the message `open` and `mail` (their latest mail), at
/// most `SCANNED` messages with text read. The message open is read as
/// the reader holds it (`shown`, its text decrypted or downloaded but
/// maybe not saved here) where given, else as saved. The newest signature
/// decides: one that says what the card does already offers nothing,
/// rather than an older one offering what's out of date. Encrypted text
/// not decrypted here is passed over; what was decrypted stays in memory.
/// Stops, offering nothing, once `overtaken`.
pub fn suggestion_for(
    b: &Backend,
    open: &str,
    shown: Option<Mail>,
    (name, address): (&str, &str),
    card: Option<&Card>,
    mail: &[Mail],
    overtaken: impl Fn() -> bool,
) -> Option<Suggestion> {
    use crate::manage::summarize::sources::{ciphertext, has_text};
    let from = |m: &Mail| m.from.trim().eq_ignore_ascii_case(address);
    let mut candidates: Vec<(i64, String)> = mail
        .iter()
        .filter(|m| from(m))
        .map(|m| (m.date, m.id.clone()))
        .collect();
    let shown = shown.filter(|m| m.id == open && has_text(m));
    let opened = match shown {
        Some(m) => Some(m),
        None => (!open.is_empty())
            .then(|| b.store.message(open).ok().flatten())
            .flatten(),
    }
    .filter(from);
    if let Some(m) = &opened
        && !candidates.iter().any(|(_, id)| id == &m.id)
    {
        candidates.push((m.date, m.id.clone()));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    let mut read = 0;
    for (_, id) in candidates.into_iter().take(SCANNED * 3) {
        if read == SCANNED || overtaken() {
            return None;
        }
        let m = match &opened {
            Some(m) if m.id == id => m.clone(),
            _ => match b.store.message(&id) {
                Ok(Some(m)) => m,
                _ => continue,
            },
        };
        let m = b.with_readable(vec![m]).remove(0);
        if !has_text(&m) || ciphertext(&m) {
            continue;
        }
        read += 1;
        if let Some(found) = found_in(&m, name, address) {
            return Suggestion::new(&found, card, name, address);
        }
    }
    None
}

impl Backend {
    /// Adds the contact `s` suggests, or updates their card with it: the
    /// card as it is now (by UID, else by their address), so a card
    /// changed or added since is updated rather than overwritten or
    /// duplicated. Returns the card as saved.
    pub fn apply_signature(&self, s: &Suggestion) -> Result<Card> {
        let cards = self.contacts();
        let current = s
            .uid
            .as_ref()
            .and_then(|uid| cards.iter().find(|c| &c.uid == uid))
            .or_else(|| crate::manage::attachments::card_for(&cards, &s.address))
            .cloned();
        drop(cards);
        let card = s.apply(current.unwrap_or_default());
        self.save_contact(card)
    }
}

#[cfg(test)]
#[path = "signature_contact_tests.rs"]
mod tests;
