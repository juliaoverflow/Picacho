//! Look-alike senders and display-name impersonation.
//!
//! Fake mail rarely forges a known address outright (SPF, DKIM and DMARC
//! catch that); it borrows a known person's *name* from an address of its
//! own ("Ana Lima <ana.lima.office@gmail.com>"), or writes from a domain
//! that reads like one the person deals with (`paypa1.com`, `arnazon.com`,
//! `аpple.com` in Cyrillic, `acme-billing.com`). The reader warns about both
//! above the message (`display/impersonation.rs`), as `display/links.rs`
//! warns about such links.
//!
//! Who the person knows (`Familiar`) is read from what they already have:
//! their VIPs (`inbox_control`), their contacts, the people their latest
//! sent mail went to, and the senders of their latest mail outside Spam and
//! Trash (`RECENT_PER_FOLDER` messages a folder, so a large mailbox costs
//! no more than a small one). It covers every account together, as the
//! categories' `Known` does: a colleague who writes to the work account is
//! known when writing to the personal one too. Nothing is stored: it is
//! read again, in the background, from time to time.
//!
//! A message is flagged when its sender's address isn't familiar (written
//! to, a contact, a VIP, or heard from at least `FREQUENT_RECEIVED` times)
//! and either
//! - its display name is that of a VIP, a contact or a frequent
//!   correspondent (`name_key`: compared without case, accents, look-alike
//!   letters or word order), from another organisation's domain, or a
//!   shared mail provider's (`SHARED_PROVIDERS`), or shows a familiar
//!   address that isn't the one it comes from; or
//! - its domain could pass for one written with often (`likeness`): the
//!   same once look-alike letters are read as what they imitate (UTS #39's
//!   skeletons, in a small form), a letter or two apart, or the familiar
//!   name with words added to it.
//!
//! Names used by many organisations ("Support", "Billing Team") protect
//! no one and aren't compared (`MAX_NAME_DOMAINS`, `ROLE_NAMES`). A sender
//! the person says is fine is trusted from the warning, and not checked
//! again (the display's `trusted_senders`).
use std::collections::{HashMap, HashSet};

use unicode_normalization::UnicodeNormalization;

use super::backend::Backend;
use super::model::{Account, Folder};

/// Messages read a folder (and from Sent) for who the person corresponds
/// with: their latest, along the store's `mailbox` index.
pub const RECENT_PER_FOLDER: usize = 5_000;
/// The folders whose senders the person hears from; Spam and Trash aren't
/// counted, so mail thrown away never makes its sender familiar.
pub const HEARD_IN: [Folder; 3] = [Folder::Inbox, Folder::Archive, Folder::Other];
/// Recipients counted a sent message: one to a whole list doesn't make
/// everyone on it a frequent correspondent.
pub const MAX_LISTED_PER_MESSAGE: usize = 50;
/// Messages written to an address that make it a frequent correspondent,
/// whose name is protected. Once is enough to make it familiar.
pub const FREQUENT_SENT: u32 = 2;
/// Messages from an address that make it familiar, and its name protected.
/// The message being checked is one of them, so a first message from an
/// address is never enough, nor a second.
pub const FREQUENT_RECEIVED: u32 = 3;
/// A name used at more organisations (registered domains) than this among
/// the people known is a common one ("Support", "Info Team"), not one
/// person's, and isn't compared.
pub const MAX_NAME_DOMAINS: usize = 2;
/// Addresses kept count of: a mailbox's latest messages hold far fewer.
pub const MAX_PEOPLE: usize = 50_000;
/// Names kept for one address (people sign a few ways).
pub const MAX_NAMES_PER_ADDRESS: usize = 4;
/// Domains that look-alikes are compared with, the most written with
/// first.
pub const MAX_FREQUENT_DOMAINS: usize = 500;
/// The most of a display name compared: `mime::shown_name` keeps 100.
const MAX_NAME_CHARS: usize = 200;
/// The longest domain name (RFC 1035 §2.3.4).
const MAX_DOMAIN_CHARS: usize = 253;
/// Single words that name a role, not a person: whoever writes as
/// "Support" isn't pretending to be anyone in particular.
const ROLE_NAMES: &[&str] = &[
    "accounts",
    "admin",
    "alerts",
    "billing",
    "contact",
    "hello",
    "help",
    "helpdesk",
    "info",
    "mailer",
    "news",
    "newsletter",
    "noreply",
    "notification",
    "notifications",
    "postmaster",
    "sales",
    "security",
    "service",
    "support",
    "team",
    "updates",
];
/// The names (before the public suffix) of mail providers anyone can have
/// an address at: two people of the same name there are two people, and a
/// provider's own name is never a look-alike of another's (`mail.com` and
/// `gmail.com`).
const SHARED_PROVIDERS: &[&str] = &[
    "126",
    "163",
    "aol",
    "email",
    "fastmail",
    "free",
    "gmail",
    "gmx",
    "googlemail",
    "hey",
    "hotmail",
    "icloud",
    "laposte",
    "libero",
    "live",
    "mac",
    "mail",
    "mailbox",
    "me",
    "msn",
    "naver",
    "orange",
    "outlook",
    "pm",
    "posteo",
    "proton",
    "protonmail",
    "qq",
    "rediffmail",
    "seznam",
    "t-online",
    "tuta",
    "tutanota",
    "web",
    "yahoo",
    "yandex",
    "ymail",
    "zoho",
];

/// What makes a message's sender look like someone they aren't.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Impersonation {
    /// Its display name is a known person's, from an address that isn't
    /// theirs.
    Name {
        /// The name as the message shows it.
        name: String,
        /// The address the person known by it writes from.
        usual: String,
        /// The address the message is from.
        address: String,
    },
    /// Its sender's domain could pass for one the person writes with
    /// often. Both are shown in Unicode, as they read.
    Domain {
        domain: String,
        like: String,
        how: Likeness,
    },
}

/// How a domain resembles a familiar one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Likeness {
    /// The same, once look-alike letters (other alphabets' twins, `0` for
    /// `o`, `rn` for `m`) are read as what they imitate.
    Letters,
    /// A letter or two apart (`paypai.com`, `gooogle.com`).
    Spelling,
    /// The familiar name with words added (`acme-billing.com`).
    Extended,
}

/// Who the person corresponds with, as `Familiar::build` read it.
#[derive(Default)]
pub struct Sources {
    /// The person's own addresses, lowercase.
    pub own: HashSet<String>,
    /// VIP entries: addresses, or `@domain` for a whole domain.
    pub vips: Vec<String>,
    /// The address book: (name, address).
    pub contacts: Vec<(String, String)>,
    /// Received mail: (From, the sender's shown name).
    pub received: Vec<(String, String)>,
    /// Sent mail: (To, Cc).
    pub sent: Vec<(String, String)>,
}

#[derive(Default)]
struct Person {
    received: u32,
    sent: u32,
    contact: bool,
    vip: bool,
    /// The names they're known by, as written.
    names: Vec<String>,
}
impl Person {
    fn add_name(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty()
            || self.names.len() >= MAX_NAMES_PER_ADDRESS
            || self.names.iter().any(|n| n == name)
        {
            return;
        }
        self.names
            .push(name.chars().take(MAX_NAME_CHARS).collect::<String>());
    }
    /// Familiar: an address mail from it isn't questioned for.
    fn known(&self) -> bool {
        self.sent > 0 || self.contact || self.vip || self.received >= FREQUENT_RECEIVED
    }
    /// Someone whose name, and domain, are worth protecting.
    fn frequent(&self) -> bool {
        self.contact || self.vip || self.sent >= FREQUENT_SENT || self.received >= FREQUENT_RECEIVED
    }
}

/// The count kept of `address` in `people`, where it is someone else's
/// than the person's own and there is room (`MAX_PEOPLE`).
fn person_in<'a>(
    people: &'a mut HashMap<String, Person>,
    own: &HashSet<String>,
    address: &str,
) -> Option<&'a mut Person> {
    let address = address.trim().to_lowercase();
    if !plausible_address(&address) || own.contains(&address) {
        return None;
    }
    if people.len() >= MAX_PEOPLE && !people.contains_key(&address) {
        return None;
    }
    Some(people.entry(address).or_default())
}

/// A domain written with often, ready to compare.
#[derive(Debug)]
struct Frequent {
    /// As written (ASCII, lowercase).
    domain: String,
    /// In Unicode, as shown.
    shown: String,
    skeleton: String,
    /// The skeleton of its name before the public suffix.
    label: String,
}

/// The people and domains the person knows, to check senders against.
#[derive(Default)]
pub struct Familiar {
    own: HashSet<String>,
    /// Addresses mail from which isn't questioned.
    known: HashSet<String>,
    /// Protected names (`name_key`) with who goes by each: (address, the
    /// name as they write it).
    names: HashMap<String, Vec<(String, String)>>,
    /// Registered domains of familiar addresses, the person's own and the
    /// VIP domains: never look-alikes.
    known_domains: HashSet<String>,
    /// Domains written with often, the most first.
    frequent: Vec<Frequent>,
}

impl Familiar {
    /// Who `accounts` correspond with: `vips` (`InboxControl::vips`), the
    /// contacts, and their latest mail in and out. Reads the store; call
    /// it off the window's thread.
    pub fn load(backend: &Backend, accounts: &[Account], vips: &[String]) -> anyhow::Result<Self> {
        let store = &backend.store;
        let mut sources = Sources {
            vips: vips.to_vec(),
            ..Sources::default()
        };
        for a in accounts {
            sources.own.extend(
                std::iter::once(a.email.trim().to_lowercase())
                    .chain(a.identities.iter().map(|i| i.email.trim().to_lowercase()))
                    .filter(|e| !e.is_empty()),
            );
        }
        sources.contacts = super::backend::contacts::people(&backend.contacts());
        for a in accounts {
            for folder in HEARD_IN {
                sources
                    .received
                    .extend(store.recent_senders(&a.id, folder, RECENT_PER_FOLDER)?);
            }
            sources
                .sent
                .extend(store.recent_recipients(&a.id, RECENT_PER_FOLDER)?);
        }
        Ok(Self::build(sources))
    }

    /// `Familiar` from what was read (`load`).
    pub fn build(sources: Sources) -> Self {
        let own = sources.own;
        let mut people: HashMap<String, Person> = HashMap::new();
        let mut vip_domains = HashSet::new();
        for entry in &sources.vips {
            match entry.strip_prefix('@') {
                Some(domain) => vip_domains.extend(registered(domain)),
                None => {
                    if let Some(p) = person_in(&mut people, &own, entry) {
                        p.vip = true;
                    }
                }
            }
        }
        for (name, address) in &sources.contacts {
            if let Some(p) = person_in(&mut people, &own, address) {
                p.contact = true;
                if !name.eq_ignore_ascii_case(address) {
                    p.add_name(name);
                }
            }
        }
        for (from, shown) in &sources.received {
            let Some((name, address)) = mailbox(from) else {
                continue;
            };
            if let Some(p) = person_in(&mut people, &own, &address) {
                p.received += 1;
                let name = if shown.trim().is_empty() {
                    name
                } else {
                    shown.trim().to_owned()
                };
                if !name.eq_ignore_ascii_case(&address) {
                    p.add_name(&name);
                }
            }
        }
        for (to, cc) in &sources.sent {
            for (name, address) in listed(to)
                .into_iter()
                .chain(listed(cc))
                .take(MAX_LISTED_PER_MESSAGE)
            {
                if let Some(p) = person_in(&mut people, &own, &address) {
                    p.sent += 1;
                    if !name.eq_ignore_ascii_case(&address) {
                        p.add_name(&name);
                    }
                }
            }
        }

        let mut familiar = Familiar {
            known_domains: vip_domains.clone(),
            ..Familiar::default()
        };
        familiar
            .known_domains
            .extend(own.iter().filter_map(|a| domain_of(a)));
        // How often each frequent domain is written with.
        let mut domains: HashMap<String, u64> = vip_domains
            .iter()
            .map(|d| (d.clone(), u64::from(u32::MAX)))
            .collect();
        for (address, p) in &people {
            if !p.known() {
                continue;
            }
            familiar.known.insert(address.clone());
            let domain = domain_of(address);
            if let Some(domain) = &domain {
                familiar.known_domains.insert(domain.clone());
            }
            if !p.frequent() {
                continue;
            }
            if let Some(domain) = domain {
                let weight = u64::from(p.sent) + u64::from(p.received) + 1;
                *domains.entry(domain).or_default() += weight;
            }
            for name in &p.names {
                if let Some(key) = name_key(name) {
                    let held = familiar.names.entry(key).or_default();
                    if !held.iter().any(|(a, _)| a == address) {
                        held.push((address.clone(), name.clone()));
                    }
                }
            }
        }
        // A name many organisations use is no one's in particular.
        familiar.names.retain(|_, held| {
            let organisations: HashSet<Option<String>> =
                held.iter().map(|(a, _)| domain_of(a)).collect();
            organisations.len() <= MAX_NAME_DOMAINS
        });
        let mut domains: Vec<(String, u64)> = domains.into_iter().collect();
        domains.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        familiar.frequent = domains
            .into_iter()
            .take(MAX_FREQUENT_DOMAINS)
            .filter_map(|(domain, _)| Frequent::of(domain))
            .collect();
        familiar.own = own;
        familiar
    }

    /// Whether mail from `address` is from someone familiar.
    pub fn knows(&self, address: &str) -> bool {
        let address = address.trim().to_lowercase();
        self.own.contains(&address) || self.known.contains(&address)
    }

    /// What about a message from `from` (its From: an address, or
    /// `Name <address>`) shown as `name` makes it pass for someone else.
    pub fn check(&self, name: &str, from: &str) -> Option<Impersonation> {
        let (written, address) = mailbox(from)?;
        if self.knows(&address) {
            return None;
        }
        let name = if name.trim().is_empty() {
            written
        } else {
            name.trim().to_owned()
        };
        let domain = domain_of(&address)?;
        self.name_check(&name, &address, &domain)
            .or_else(|| self.domain_check(&domain))
    }

    /// What makes the writer `name`, named in a message from `from` (its
    /// Author, RFC 9057), pass for someone else: `from`'s owner wrote that
    /// name, whatever address it came with.
    pub fn check_author(&self, name: &str, from: &str) -> Option<Impersonation> {
        // "Ana via Team" is how a list names itself, never a writer.
        let name = name
            .to_lowercase()
            .find(" via ")
            .map_or(name, |at| name.get(..at).unwrap_or(name));
        if name.trim().is_empty() {
            return None;
        }
        self.check(name, from)
    }

    fn name_check(&self, name: &str, address: &str, domain: &str) -> Option<Impersonation> {
        let flag = |usual: &str| Impersonation::Name {
            name: name.chars().take(MAX_NAME_CHARS).collect(),
            usual: usual.to_owned(),
            address: address.to_owned(),
        };
        // A name relayed by a mailing list ("Ana via Team") is the list
        // speaking for her, from its own address.
        if name.to_lowercase().contains(" via ") {
            return None;
        }
        // A name that is a familiar address other than the one it's from
        // ("ceo@acme.com" <someone@elsewhere.net>).
        let shown: Vec<String> = super::categories::addresses_in(name).take(4).collect();
        if !shown.is_empty() {
            return shown
                .iter()
                .find(|s| *s != address && self.knows(s))
                .map(|s| flag(s));
        }
        let held = self.names.get(&name_key(name)?)?;
        // Someone new at the same organisation, as a company writes from
        // many addresses: unless anyone can have an address there.
        let shared = shared_provider(domain);
        if !shared
            && held
                .iter()
                .any(|(a, _)| domain_of(a).as_deref() == Some(domain))
        {
            return None;
        }
        held.iter()
            .find(|(a, _)| a != address)
            .map(|(a, _)| flag(a))
    }

    fn domain_check(&self, domain: &str) -> Option<Impersonation> {
        if self.known_domains.contains(domain) || shared_provider(domain) {
            return None;
        }
        let ours = Frequent::of(domain.to_owned())?;
        self.frequent.iter().find_map(|f| {
            likeness(&ours, f).map(|how| Impersonation::Domain {
                domain: ours.shown.clone(),
                like: f.shown.clone(),
                how,
            })
        })
    }
}

impl Frequent {
    fn of(domain: String) -> Option<Self> {
        let (shown, _) = idna::domain_to_unicode(&domain);
        let skeleton = skeleton(&shown);
        let suffix = psl::suffix_str(&domain)?;
        let name = domain.strip_suffix(suffix)?.strip_suffix('.')?;
        let (name, _) = idna::domain_to_unicode(name);
        Some(Self {
            label: skeleton_of(&name),
            domain,
            shown,
            skeleton,
        })
    }
}

/// How `ours` (a sender's registered domain) resembles `familiar`, if it
/// could pass for it.
fn likeness(ours: &Frequent, familiar: &Frequent) -> Option<Likeness> {
    if ours.domain == familiar.domain {
        return None;
    }
    if ours.skeleton == familiar.skeleton {
        return Some(Likeness::Letters);
    }
    let len = familiar.label.chars().count();
    // Its name with words added on either side, by hyphens.
    if len >= 4
        && ours.label != familiar.label
        && ours.label.split('-').any(|part| part == familiar.label)
    {
        return Some(Likeness::Extended);
    }
    // Short names are a letter apart from many others that are someone
    // else's own.
    let allowed = match len {
        0..=4 => return None,
        5..=8 => 1,
        _ => 2,
    };
    (distance(&ours.skeleton, &familiar.skeleton, allowed) <= allowed).then_some(Likeness::Spelling)
}

/// The edit distance between `a` and `b` (insertions, deletions,
/// substitutions and swaps of neighbours: the optimal string alignment
/// distance), or `limit + 1` once it is more than `limit`.
pub fn distance(a: &str, b: &str, limit: usize) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > limit {
        return limit + 1;
    }
    let width = b.len() + 1;
    let mut before: Vec<usize> = vec![0; width];
    let mut last: Vec<usize> = (0..width).collect();
    let mut row: Vec<usize> = vec![0; width];
    for i in 1..=a.len() {
        row[0] = i;
        let mut least = row[0];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut d = (last[j] + 1).min(row[j - 1] + 1).min(last[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(before[j - 2] + 1);
            }
            row[j] = d;
            least = least.min(d);
        }
        if least > limit {
            return limit + 1;
        }
        std::mem::swap(&mut before, &mut last);
        std::mem::swap(&mut last, &mut row);
    }
    last[b.len()].min(limit + 1)
}

/// `text` as it reads, for comparing: lowercase, without accents or
/// invisible characters, with Cyrillic and Greek letters drawn like Latin
/// ones, and digits and letter pairs that pass for letters (`0`, `1`,
/// `rn`, `vv`), read as the Latin letters they imitate.
pub fn skeleton(text: &str) -> String {
    text.split('.')
        .map(skeleton_of)
        .collect::<Vec<_>>()
        .join(".")
}

/// A file's name as it is told from another's (`file_name`).
#[derive(PartialEq, Eq, Hash)]
pub(in crate::manage) struct FileName {
    /// What can be read of it, one way of writing it for all.
    pub text: String,
    /// What it looks like: letters of other alphabets as the Latin ones
    /// they are drawn as, and what is one stroke, or one dash, as one.
    pub look: String,
}

pub(in crate::manage) fn file_name(name: &str) -> FileName {
    let clean = crate::sync::apart::clean_name(name);
    let seen: String = clean
        .chars()
        .filter(|c| !invisible(*c) && !blank(*c))
        .nfkc()
        .flat_map(char::to_lowercase)
        .collect();
    let text = seen.split_whitespace().collect::<Vec<_>>().join(" ");
    let look = skeleton_of(&text).chars().map(stroke).collect();
    FileName { look, text }
}

/// One of the characters many fonts draw the same way: a stroke, or a dash.
fn stroke(c: char) -> char {
    match c {
        'i' | 'l' | '1' | '|' | '!' | '\u{00A6}' | '\u{2223}' | '\u{23D0}' | '\u{2758}' => 'l',
        '\u{00AF}'
        | '\u{02D7}'
        | '\u{058A}'
        | '\u{05BE}'
        | '\u{2010}'..='\u{2015}'
        | '\u{2043}'
        | '\u{2212}'
        | '\u{23AF}'
        | '\u{2500}'
        | '\u{2796}'
        | '\u{2E3A}'
        | '\u{2E3B}'
        | '\u{30FC}'
        | '\u{4E00}' => '-',
        _ => c,
    }
}

/// Other characters nothing shows for: fillers, tags, and the marks that
/// choose how the one before is drawn.
fn blank(c: char) -> bool {
    matches!(c, '\u{061C}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}' | '\u{180B}'..='\u{180F}' | '\u{2800}' | '\u{3164}' | '\u{FE00}'..='\u{FE0F}' | '\u{FFA0}' | '\u{FFF0}'..='\u{FFFB}' | '\u{1D173}'..='\u{1D17A}' | '\u{E0000}'..='\u{E0FFF}')
}

fn skeleton_of(text: &str) -> String {
    let letters: String = text
        .chars()
        .take(MAX_DOMAIN_CHARS.max(MAX_NAME_CHARS))
        .filter(|c| !invisible(*c))
        .flat_map(char::to_lowercase)
        .nfkd()
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .map(twin)
        .collect();
    letters.replace("rn", "m").replace("vv", "w")
}

/// The Latin letter `c` is drawn like, or `c`.
fn twin(c: char) -> char {
    match c {
        'а' | 'α' => 'a',
        'в' | 'ь' | 'β' => 'b',
        'с' | 'ϲ' => 'c',
        'ԁ' | 'đ' => 'd',
        'е' | 'ё' | 'ε' => 'e',
        'г' => 'r',
        'һ' | 'н' => 'h',
        'і' | 'ї' | 'ι' | 'ı' | 'ɩ' => 'i',
        'ј' => 'j',
        'к' | 'κ' => 'k',
        'ӏ' | 'ł' | '1' | 'ǀ' => 'l',
        'м' => 'm',
        'п' | 'η' => 'n',
        'о' | 'ο' | 'ø' | '0' | 'σ' => 'o',
        'р' | 'ρ' => 'p',
        'ԛ' => 'q',
        'ѕ' => 's',
        'т' | 'τ' => 't',
        'υ' => 'u',
        'ν' => 'v',
        'ԝ' | 'ω' => 'w',
        'х' | 'χ' => 'x',
        'у' | 'γ' => 'y',
        _ => c,
    }
}

/// Characters that take no room: joiners, direction marks, soft hyphens.
fn invisible(c: char) -> bool {
    matches!(c, '\u{00AD}' | '\u{034F}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}')
}

/// A display name as compared: its words' skeletons, sorted (so "Lima,
/// Ana" is "Ana Lima"). `None` for a name too short to be anyone's in
/// particular, or a role's (`ROLE_NAMES`).
pub fn name_key(name: &str) -> Option<String> {
    let name: String = name.chars().take(MAX_NAME_CHARS).collect();
    let read = skeleton_of(&name);
    let mut words: Vec<&str> = read
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    words.sort_unstable();
    words.dedup();
    let letters: usize = words.iter().map(|w| w.chars().count()).sum();
    // Names in Chinese, Japanese or Korean are two or three characters.
    let wide = words
        .iter()
        .flat_map(|w| w.chars())
        .all(|c| c >= '\u{2E80}');
    if letters < if wide { 2 } else { 4 } {
        return None;
    }
    if words.len() == 1 && ROLE_NAMES.contains(&words[0]) {
        return None;
    }
    Some(words.join(" "))
}

/// The display name and address (lowercase) of a From: `Name <address>`,
/// or an address alone.
fn mailbox(from: &str) -> Option<(String, String)> {
    let from = from.trim();
    let (name, address) = match from.rfind('<') {
        Some(open) => {
            let inside = &from[open + 1..];
            let close = inside.find('>')?;
            let name = from[..open].trim().trim_matches('"').trim();
            (name.to_owned(), inside[..close].trim().to_lowercase())
        }
        None => (String::new(), from.to_lowercase()),
    };
    plausible_address(&address).then_some((name, address))
}

/// The people in a To or Cc: (name, address), lowercase addresses.
fn listed(list: &str) -> Vec<(String, String)> {
    if list.trim().is_empty() {
        return Vec::new();
    }
    match mailparse::addrparse(list) {
        Ok(found) => found
            .iter()
            .flat_map(|a| match a {
                mailparse::MailAddr::Single(s) => vec![s.clone()],
                mailparse::MailAddr::Group(g) => g.addrs.clone(),
            })
            .take(MAX_LISTED_PER_MESSAGE)
            .map(|s| (s.display_name.unwrap_or_default(), s.addr.to_lowercase()))
            .collect(),
        Err(_) => super::categories::addresses_in(list)
            .take(MAX_LISTED_PER_MESSAGE)
            .map(|a| (String::new(), a))
            .collect(),
    }
}

fn plausible_address(address: &str) -> bool {
    address.len() <= MAX_DOMAIN_CHARS + 65
        && !address.contains(char::is_whitespace)
        && address
            .rsplit_once('@')
            .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'))
}

/// The registered domain (the name under its public suffix, ASCII,
/// lowercase) an address is at.
fn domain_of(address: &str) -> Option<String> {
    registered(address.rsplit_once('@')?.1)
}

/// The name registered under `domain`'s public suffix, ASCII, lowercase.
fn registered(domain: &str) -> Option<String> {
    let domain = domain.trim().trim_end_matches('.');
    if domain.is_empty() || domain.len() > MAX_DOMAIN_CHARS * 4 {
        return None;
    }
    let ascii = idna::domain_to_ascii(domain).ok()?;
    if ascii.len() > MAX_DOMAIN_CHARS {
        return None;
    }
    psl::domain_str(&ascii).map(str::to_owned)
}

/// Whether anyone can have an address at `domain` (a registered domain).
fn shared_provider(domain: &str) -> bool {
    psl::suffix_str(domain)
        .and_then(|suffix| domain.strip_suffix(suffix)?.strip_suffix('.'))
        .is_some_and(|name| SHARED_PROVIDERS.contains(&name))
}

#[cfg(test)]
#[path = "impersonation_tests.rs"]
mod tests;
