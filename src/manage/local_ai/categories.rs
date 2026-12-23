//! Sift Categories, the inbox category model: it reads what the message
//! list holds of a message (the sender's name and address, the subject, the
//! preview and the list headers) and scores the inbox's categories
//! (`manage::categories::Category`), in `models/categories/classes.json`'s
//! order. `manage::categories` asks it where its rules are unsure.
//!
//! Features are built exactly as `models/categories/features.py` builds
//! them for training; `models/categories/parity.json` checks the two
//! agree.
//!
//! On top of it, `Learned` is what this computer learned from the messages
//! the person moved to another category (Move to Category…, or dragged onto
//! a tab): a small linear layer over the same features, added to the
//! model's scores, so mail like what they moved goes where they put it,
//! whoever sends it. It stays on this device unless Settings Sync's
//! encrypted Local AI Learning group shares it (`to_compact`), and can be
//! forgotten.
use super::otp::{vector_in, words};
use super::replies::concepts_in;
use super::runtime::NativeTagger;
use crate::manage::categories::Category;
use crate::manage::list_headers::ListLinkKind;
use crate::manage::model::Mail;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

/// The hashed feature space (a power of two, <= 65536 for `Learned`'s u16 compact form).
pub const DIM: usize = 1 << 16;
const SUBJECT_WORDS: usize = 16;
const PREVIEW_CHARS: usize = 400;
const PREVIEW_WORDS: usize = 60;
const PREVIEW_PAIRS: usize = 30;
const NAME_WORDS: usize = 4;
const LOCAL_TOKENS: usize = 4;
const PROMO_EMOJI: &str = "🛍🎁💸💰🏷🤑🛒🔥⚡🎉⏰💥✨🌟🎊🎀🥳📣🚨⏳";
const TRAVEL_EMOJI: &str = "✈🛫🛬🚂🚆🏨🧳🚗🗺";
const CURRENCY: &str = "$€£¥₹₽₩₺₫฿₪₴৳₱";
const REPLY_PREFIXES: [&str; 8] = [
    "re:", "aw:", "sv:", "odp:", "antw:", "回复:", "答复:", "rif:",
];
const FWD_PREFIXES: [&str; 9] = [
    "fw:", "fwd:", "wg:", "tr:", "rv:", "转发:", "轉寄:", "vs:", "vl:",
];
const TWO_PART_SLDS: [&str; 13] = [
    "co", "com", "org", "net", "ac", "gov", "edu", "ne", "or", "go", "gr", "mil", "sch",
];
const NAME_PARTICLES: [&str; 15] = [
    "de", "da", "di", "do", "dos", "das", "van", "von", "der", "den", "la", "le", "del", "bin",
    "al",
];
const QUOTE_MARKERS: [&str; 6] = [
    " wrote:",
    " schrieb:",
    " escribió:",
    " a écrit",
    "-----original message",
    "\n>",
];
const QUOTE_START: [char; 3] = ['"', '“', '«'];
const AND_MORE_SUFFIXES: [&str; 5] = ["and more", "& more", "y más", "und mehr", "et plus"];
const SUBJECT_SEPS: [&str; 5] = [" | ", " · ", " • ", " — ", " – "];
const NAME_NEWS: [&str; 17] = [
    "news",
    "digest",
    "daily",
    "weekly",
    "brief",
    "briefing",
    "dispatch",
    "gazette",
    "times",
    "journal",
    "newsletter",
    "insider",
    "letters",
    "bulletin",
    "boletin",
    "tribune",
    "chronicle",
];
const NAME_BANK: [&str; 17] = [
    "bank",
    "banking",
    "credit",
    "card",
    "cards",
    "capital",
    "financial",
    "finance",
    "investments",
    "brokerage",
    "insurance",
    "payroll",
    "tax",
    "mutual",
    "savings",
    "wealth",
    "mortgage",
];
const NAME_TRAVEL: [&str; 14] = [
    "air", "airlines", "airways", "hotel", "hotels", "rail", "railway", "resort", "inn", "suites",
    "travel", "flights", "rentals", "cruises",
];
const NAME_CARRIER: [&str; 8] = [
    "delivery", "shipping", "parcel", "postal", "courier", "tracking", "freight", "cargo",
];
const NAME_SHOP: [&str; 10] = [
    "store", "shop", "deals", "offers", "rewards", "shopping", "market", "outlet", "boutique",
    "mall",
];
const NAME_SUPPORT: [&str; 10] = [
    "support",
    "help",
    "helpdesk",
    "security",
    "alerts",
    "notifications",
    "calendar",
    "billing",
    "account",
    "accounts",
];
const NAME_DEV: [&str; 14] = [
    "github",
    "gitlab",
    "bitbucket",
    "sentry",
    "datadog",
    "circleci",
    "linear",
    "jira",
    "vercel",
    "cloudflare",
    "supabase",
    "builds",
    "ci",
    "devops",
];
const NAME_JOBS: [&str; 9] = [
    "jobs",
    "careers",
    "recruiting",
    "talent",
    "hiring",
    "indeed",
    "glassdoor",
    "greenhouse",
    "lever",
];
const NAME_HEALTH: [&str; 10] = [
    "health", "clinic", "medical", "pharmacy", "hospital", "dental", "mychart", "care", "lab",
    "doctor",
];
const NAME_EVENTS: [&str; 8] = [
    "calendar",
    "events",
    "tickets",
    "zoom",
    "calendly",
    "eventbrite",
    "ticketmaster",
    "rsvp",
];
const SOCIAL_SEC_CONCEPTS: [&str; 5] = ["security", "password", "login", "policy", "acct_sec"];
const SOCIAL_PROMO_CONCEPTS: [&str; 5] = ["sale", "discount", "code", "free", "cart_promo"];
const SOCIAL_RECEIPT_CONCEPTS: [&str; 4] = ["receipt", "refund", "payment", "order"];
/// How many classes the model scores: one per category.
pub const CLASSES: usize = Category::ALL.len();

static LEXICON: LazyLock<Vec<(String, Vec<String>)>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../models/categories/lexicon.json")).expect("lexicon")
});

#[derive(Deserialize)]
struct Senders {
    services: Vec<String>,
    automated: Vec<String>,
    freemail: Vec<String>,
    newsletters: Vec<String>,
    forums: Vec<String>,
    social: Vec<String>,
    dev_hosts: Vec<String>,
    job_hosts: Vec<String>,
    health_hosts: Vec<String>,
    support_hosts: Vec<String>,
    event_hosts: Vec<String>,
    promo_subs: Vec<String>,
    alert_subs: Vec<String>,
    news_subs: Vec<String>,
}
static SENDERS: LazyLock<Senders> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../models/categories/senders.json")).expect("senders")
});

/// The model's outputs, as categories.
static OUTPUTS: LazyLock<Vec<Category>> = LazyLock::new(|| {
    let names: Vec<String> =
        serde_json::from_str(include_str!("../../../models/categories/classes.json"))
            .expect("classes");
    names
        .iter()
        .map(|n| Category::parse(n).expect("a category"))
        .collect()
});

/// What the model reads of a message.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub name: &'a str,
    pub address: &'a str,
    pub subject: &'a str,
    pub preview: &'a str,
    pub unsubscribe: &'a str,
    pub list_id: &'a str,
    pub list_post: bool,
}

impl<'a> Input<'a> {
    pub fn of(m: &'a Mail) -> Self {
        Self {
            name: &m.sender,
            address: &m.from,
            subject: &m.subject,
            preview: &m.snippet,
            unsubscribe: &m.list_unsubscribe,
            list_id: m.list_id(),
            list_post: m.list_links().iter().any(|l| l.kind == ListLinkKind::Post),
        }
    }
}

/// Runs of ASCII letters and digits, without trailing digits, leaving out
/// those that were only digits.
fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut run = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_alphanumeric() {
            run.push(c);
        } else {
            let t = run.trim_end_matches(|c: char| c.is_ascii_digit());
            if !t.is_empty() {
                out.push(t.to_owned());
            }
            run.clear();
        }
    }
    out
}

/// A currency sign beside a digit, allowing one space ("$20", "20€", "20 €", "R$ 49").
fn priced(text: &[char]) -> bool {
    text.iter().enumerate().any(|(i, c)| {
        CURRENCY.contains(*c)
            && ((i > 0 && text[i - 1].is_ascii_digit())
                || text.get(i + 1).is_some_and(char::is_ascii_digit)
                || (i > 1 && text[i - 1] == ' ' && text[i - 2].is_ascii_digit())
                || (text.get(i + 1) == Some(&' ')
                    && text.get(i + 2).is_some_and(char::is_ascii_digit)))
    })
}

fn percent(text: &[char]) -> bool {
    text.iter()
        .enumerate()
        .any(|(i, c)| (*c == '%' || *c == '％') && i > 0 && text[i - 1].is_ascii_digit())
}

fn has_hash_num(text: &[char]) -> bool {
    text.iter()
        .enumerate()
        .any(|(i, c)| (*c == '#' || *c == '№') && text.get(i + 1).is_some_and(char::is_ascii_digit))
}

/// A name like a person's: two or three capitalized words (allowing lowercase
/// particles like "de" or "van"), without digits, "@", or role markers.
fn person(name: &str) -> bool {
    let lower = name.to_lowercase();
    if name.contains('@')
        || name.chars().any(|c| c.is_ascii_digit())
        || lower.contains(" via ")
        || lower.contains(" at ")
        || lower.contains(" from ")
    {
        return false;
    }
    let parts: Vec<&str> = name.split_whitespace().collect();
    if !(2..=4).contains(&parts.len()) {
        return false;
    }
    if !(parts[0].chars().next().is_some_and(char::is_uppercase)
        && parts[parts.len() - 1]
            .chars()
            .next()
            .is_some_and(char::is_uppercase))
    {
        return false;
    }
    let mut non_particle = 0usize;
    for p in parts {
        if p.chars().next().is_some_and(char::is_uppercase) {
            non_particle += 1;
        } else if NAME_PARTICLES.contains(&p.to_lowercase().as_str()) {
            continue;
        } else {
            return false;
        }
    }
    (2..=3).contains(&non_particle)
}

fn domain_matches(domain: &str, patterns: &[String]) -> bool {
    !domain.is_empty()
        && patterns.iter().any(|pat| {
            domain == pat
                || domain
                    .strip_suffix(pat.as_str())
                    .is_some_and(|rest| rest.ends_with('.'))
        })
}

fn strip_subject_prefixes(mut s: &str) -> &str {
    loop {
        s = s.trim_start();
        let mut matched = false;
        for p in REPLY_PREFIXES.iter().chain(&FWD_PREFIXES) {
            if let Some(rest) = s.strip_prefix(p) {
                s = rest;
                matched = true;
                break;
            }
        }
        if !matched {
            return s;
        }
    }
}

/// The feature strings of a message.
pub(crate) fn features(i: &Input) -> Vec<String> {
    let preview: String = i.preview.chars().take(PREVIEW_CHARS).collect();
    let name = i.name.trim();
    let take = |mut v: Vec<String>, n: usize| {
        v.truncate(n);
        v
    };
    let sw = take(words(i.subject, true), SUBJECT_WORDS);
    let pw = take(words(&preview, true), PREVIEW_WORDS);
    let nw = take(words(name, true), NAME_WORDS);
    let address = i.address.trim().to_lowercase();
    let (local, domain) = match address.rsplit_once('@') {
        Some((l, d)) => (l.to_owned(), d.to_owned()),
        None => (address.clone(), String::new()),
    };
    let lt = take(tokens(&local), LOCAL_TOKENS);
    let mut f: Vec<String> = sw.iter().map(|w| format!("S:{w}")).collect();
    for w in &sw {
        if w.chars().count() >= 5 && w.chars().next().is_some_and(char::is_alphabetic) {
            let p: String = w.chars().take(4).collect();
            f.push(format!("SP:{p}"));
        }
    }
    f.extend(sw.windows(2).map(|p| format!("SB:{}_{}", p[0], p[1])));
    f.extend(pw.iter().map(|w| format!("P:{w}")));
    let pp = &pw[..pw.len().min(PREVIEW_PAIRS)];
    for w in pp {
        if w.chars().count() >= 5 && w.chars().next().is_some_and(char::is_alphabetic) {
            let p: String = w.chars().take(4).collect();
            f.push(format!("PP:{p}"));
        }
    }
    f.extend(pp.windows(2).map(|p| format!("PB:{}_{}", p[0], p[1])));
    f.extend(nw.iter().map(|w| format!("N:{w}")));
    f.extend(lt.iter().map(|t| format!("L:{t}")));
    if let Some(first) = lt.first() {
        f.push(format!("LW:{first}"));
    }
    let labels: Vec<&str> = domain.split('.').filter(|l| !l.is_empty()).collect();
    let mut reg_label = "";
    if labels.len() >= 2 {
        let (tld, subs) = if labels.len() >= 3
            && labels[labels.len() - 1].chars().count() == 2
            && TWO_PART_SLDS.contains(&labels[labels.len() - 2])
        {
            reg_label = labels[labels.len() - 3];
            (
                format!("{}.{}", labels[labels.len() - 2], labels[labels.len() - 1]),
                &labels[..labels.len() - 3],
            )
        } else {
            reg_label = labels[labels.len() - 2];
            (
                labels[labels.len() - 1].to_owned(),
                &labels[..labels.len() - 2],
            )
        };
        f.push(format!("D:{reg_label}"));
        f.push(format!("DT:{tld}"));
        f.push(format!("R:{reg_label}.{tld}"));
        let mut sub_toks = Vec::new();
        for sub in subs {
            if let Some(t) = tokens(sub).into_iter().next() {
                f.push(format!("DS:{t}"));
                sub_toks.push(t);
            }
        }
        f.push(format!("sub:{}", subs.len().min(2)));
        if sub_toks.iter().any(|t| SENDERS.promo_subs.contains(t)) {
            f.push("sub:promo".into());
        }
        if sub_toks.iter().any(|t| SENDERS.alert_subs.contains(t)) {
            f.push("sub:alert".into());
        }
        if sub_toks.iter().any(|t| SENDERS.news_subs.contains(t)) {
            f.push("sub:news".into());
        }
    }
    let text = format!("{}\n{preview}", i.subject);
    let all_c = concepts_in(&LEXICON, &words(&text, false));
    let subj_c = concepts_in(&LEXICON, &words(i.subject, false));
    f.extend(all_c.iter().map(|c| format!("C:{c}")));
    f.extend(subj_c.iter().map(|c| format!("CS:{c}")));
    let unsub = i.unsubscribe.to_lowercase();
    let has_unsub = !i.unsubscribe.trim().is_empty();
    if has_unsub {
        f.push("unsub".into());
        if unsub.contains("mailto:") {
            f.push("unsub:mailto".into());
        }
        if unsub.contains("http") {
            f.push("unsub:http".into());
        }
    }
    let is_esp = SENDERS
        .services
        .iter()
        .any(|s| unsub.contains(s.as_str()) || domain.contains(s.as_str()));
    if is_esp {
        f.push("esp".into());
    }
    let is_freemail = domain_matches(&domain, &SENDERS.freemail);
    if is_freemail {
        f.push("freemail".into());
    }
    let is_nlhost = domain_matches(&domain, &SENDERS.newsletters);
    if is_nlhost {
        f.push("nlhost".into());
    }
    let lower_list = i.list_id.to_lowercase();
    let is_forumhost =
        domain_matches(&domain, &SENDERS.forums) || domain_matches(&lower_list, &SENDERS.forums);
    if is_forumhost {
        f.push("forumhost".into());
    }
    let is_socialhost = domain_matches(&domain, &SENDERS.social);
    if is_socialhost {
        f.push("socialhost".into());
    }
    let is_devhost = domain_matches(&domain, &SENDERS.dev_hosts);
    if is_devhost {
        f.push("devhost".into());
    }
    let is_jobhost = domain_matches(&domain, &SENDERS.job_hosts);
    if is_jobhost {
        f.push("jobhost".into());
    }
    let is_healthhost = domain_matches(&domain, &SENDERS.health_hosts);
    if is_healthhost {
        f.push("healthhost".into());
    }
    let is_supporthost = domain_matches(&domain, &SENDERS.support_hosts);
    if is_supporthost {
        f.push("supporthost".into());
    }
    let is_eventhost = domain_matches(&domain, &SENDERS.event_hosts);
    if is_eventhost {
        f.push("eventhost".into());
    }
    if !i.list_id.is_empty() {
        f.push("listid".into());
        let parts: Vec<&str> = lower_list.split('.').collect();
        for l in &parts[..parts.len() - 1] {
            if let Some(t) = tokens(l).into_iter().next() {
                f.push(format!("LI:{t}"));
            }
        }
    }
    if i.list_post {
        f.push("listpost".into());
    }
    let noheaders = !has_unsub && i.list_id.is_empty() && !i.list_post;
    if noheaders {
        f.push("noheaders".into());
    }
    let squeezed: String = local.chars().filter(char::is_ascii_alphanumeric).collect();
    let is_auto = SENDERS
        .automated
        .iter()
        .any(|a| squeezed.contains(a.as_str()));
    if is_auto {
        f.push("auto".into());
    }
    let chars: Vec<char> = text.chars().collect();
    if percent(&chars) {
        f.push("pct".into());
    }
    if priced(&chars) {
        f.push("money".into());
    }
    if has_hash_num(&chars) {
        f.push("hashnum".into());
    }
    if PROMO_EMOJI.chars().any(|e| i.subject.contains(e)) {
        f.push("emoji".into());
    }
    if TRAVEL_EMOJI.chars().any(|e| i.subject.contains(e)) {
        f.push("temoji".into());
    }
    let subj_chars: Vec<char> = i.subject.chars().collect();
    if percent(&subj_chars) {
        f.push("spct".into());
    }
    if priced(&subj_chars) {
        f.push("smoney".into());
    }
    if has_hash_num(&subj_chars) {
        f.push("shashnum".into());
    }
    let s = i.subject.trim().to_lowercase();
    let is_re = REPLY_PREFIXES.iter().any(|p| s.starts_with(p));
    if is_re {
        f.push("re".into());
    }
    let is_fwd = FWD_PREFIXES.iter().any(|p| s.starts_with(p));
    if is_fwd {
        f.push("fwd".into());
    }
    let stripped = strip_subject_prefixes(&s);
    if let Some(rest) = stripped.strip_prefix('[')
        && let Some(end) = rest.find(']')
    {
        if rest[..end].contains('/') {
            f.push("repotag".into());
        } else {
            f.push("tag".into());
        }
    }
    if i.subject.contains(['?', '？', '؟']) {
        f.push("qmark".into());
    }
    if i.subject.contains(['!', '！']) {
        f.push("exclam".into());
    }
    if i.subject
        .split_whitespace()
        .any(|w| w.chars().count() >= 3 && w.chars().all(|c| c.is_ascii_uppercase()))
    {
        f.push("caps".into());
    }
    let digits = i.subject.chars().filter(char::is_ascii_digit).count();
    f.push(format!("digits:{}", digits.min(9) / 3));
    if i.subject.trim().starts_with(QUOTE_START) {
        f.push("qsubj".into());
    }
    if AND_MORE_SUFFIXES.iter().any(|suf| s.ends_with(suf)) {
        f.push("andmore".into());
    }
    if SUBJECT_SEPS.iter().any(|sep| i.subject.contains(sep)) {
        f.push("sep".into());
    }
    if let Some(first_sc) = words(stripped, true).into_iter().next() {
        f.push(format!("SC:{first_sc}"));
    }
    let brand = reg_label.replace('-', "");
    let squashed: String = name.to_lowercase().split_whitespace().collect();
    if brand.chars().count() >= 3
        && !squashed.is_empty()
        && (squashed.contains(&brand) || brand.contains(&squashed))
    {
        f.push("brand".into());
    }
    let lower_name = name.to_lowercase();
    if lower_name.contains(" via ") {
        f.push("via".into());
    }
    let is_person = person(name);
    if is_person {
        f.push("person".into());
    }
    if name.is_empty() || lower_name == address || lower_name == local {
        f.push("noname".into());
    }
    let lower_prev = preview.to_lowercase();
    let is_noprev = preview.trim().is_empty();
    if is_noprev {
        f.push("noprev".into());
    } else if lower_prev.trim_start().starts_with('>')
        || QUOTE_MARKERS.iter().any(|m| lower_prev.contains(m))
    {
        f.push("quoted".into());
    }
    f.push(format!("slen:{}", (sw.len() / 4).min(4)));
    f.push(format!("plen:{}", (pw.len() / 10).min(4)));
    if nw.iter().any(|w| NAME_NEWS.contains(&w.as_str())) {
        f.push("NR:news".into());
    }
    if nw.iter().any(|w| NAME_BANK.contains(&w.as_str())) {
        f.push("NR:bank".into());
    }
    if nw.iter().any(|w| NAME_TRAVEL.contains(&w.as_str())) {
        f.push("NR:travel".into());
    }
    if nw.iter().any(|w| NAME_CARRIER.contains(&w.as_str())) {
        f.push("NR:carrier".into());
    }
    if nw.iter().any(|w| NAME_SHOP.contains(&w.as_str())) {
        f.push("NR:shop".into());
    }
    if nw.iter().any(|w| NAME_SUPPORT.contains(&w.as_str())) {
        f.push("NR:support".into());
    }
    if nw.iter().any(|w| NAME_DEV.contains(&w.as_str())) {
        f.push("NR:dev".into());
    }
    if nw.iter().any(|w| NAME_JOBS.contains(&w.as_str())) {
        f.push("NR:jobs".into());
    }
    if nw.iter().any(|w| NAME_HEALTH.contains(&w.as_str())) {
        f.push("NR:health".into());
    }
    if nw.iter().any(|w| NAME_EVENTS.contains(&w.as_str())) {
        f.push("NR:events".into());
    }
    let is_bulk = has_unsub || !i.list_id.is_empty() || is_esp || is_nlhost;
    let is_auto_bulk = is_auto
        || is_bulk
        || i.list_post
        || is_socialhost
        || is_devhost
        || is_jobhost
        || is_healthhost
        || is_supporthost
        || is_eventhost;
    let is_human = noheaders
        && (is_person || is_freemail)
        && !is_auto
        && !is_esp
        && !is_nlhost
        && !is_forumhost
        && !is_socialhost
        && !is_devhost
        && !is_jobhost
        && !is_healthhost
        && !is_supporthost
        && !is_eventhost;
    if is_human {
        f.push("X:human".into());
    }
    if noheaders && (is_re || is_fwd) && !is_auto && !is_esp {
        f.push("X:human_re".into());
    }
    if is_bulk {
        f.push("X:bulk".into());
    }
    if is_auto_bulk {
        f.push("X:auto_bulk".into());
    }
    if all_c.is_empty() {
        f.push("X:no_concept".into());
    }
    if is_noprev && is_bulk {
        f.push("X:noprev_bulk".into());
    }
    if is_noprev && is_human {
        f.push("X:noprev_human".into());
    }
    if is_noprev && is_socialhost {
        f.push("X:noprev_social".into());
    }
    if is_socialhost {
        let s_sec = all_c.iter().any(|c| SOCIAL_SEC_CONCEPTS.contains(c));
        let s_promo = all_c.iter().any(|c| SOCIAL_PROMO_CONCEPTS.contains(c));
        let s_rcpt = all_c.iter().any(|c| SOCIAL_RECEIPT_CONCEPTS.contains(c));
        if s_sec {
            f.push("X:social_sec".into());
        }
        if s_promo {
            f.push("X:social_promo".into());
        }
        if !s_sec && !s_promo && !s_rcpt {
            f.push("X:social_plain".into());
        }
    }
    let prefix_all = if is_auto_bulk { "X:B:" } else { "X:H:" };
    for c in &all_c {
        f.push(format!("{prefix_all}{c}"));
    }
    let prefix_subj = if is_auto_bulk { "X:BS:" } else { "X:HS:" };
    for c in &subj_c {
        f.push(format!("{prefix_subj}{c}"));
    }
    f
}

/// The hashed, normalized features of a message.
pub(crate) fn vector(features: &[String]) -> Vec<(usize, f32)> {
    vector_in(features, DIM)
}

/// The loaded model.
pub struct Model {
    tagger: NativeTagger,
}

impl Model {
    pub fn new(tagger: NativeTagger) -> Result<Self> {
        ensure!(
            tagger.classes() == CLASSES && OUTPUTS.len() == CLASSES,
            t!(
                "manage-local-ai-categories-the-model-has-outputs-but",
                classes = tagger.classes(),
                count = CLASSES
            )
        );
        Ok(Self { tagger })
    }
    /// The model's probability of each category (`classes.json`'s order)
    /// for features `x`.
    fn probabilities(&self, x: &[(usize, f32)]) -> Vec<f32> {
        self.tagger.probabilities(x)
    }
}

/// What this computer learned from the mail the person moved: a weight per
/// category for each feature seen in it, and a bias, added to the model's
/// log-probabilities. Kept small: past `MAX_FEATURES` the weakest go.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Learned {
    weights: BTreeMap<u32, [f32; CLASSES]>,
    bias: [f32; CLASSES],
    /// How many messages it learned from.
    pub lessons: u32,
}

/// The categories of the first model, before Security, Events, Developer,
/// Jobs, Health and Support, in its order: what it learned is read into
/// today's columns.
const FIRST_CLASSES: [Category; 9] = [
    Category::Primary,
    Category::Transactions,
    Category::Travel,
    Category::Finance,
    Category::Updates,
    Category::Newsletters,
    Category::Promotions,
    Category::Social,
    Category::Forums,
];

/// Where each of `classes` categories' columns goes today, for the
/// numbers of categories a model has had.
fn columns(classes: usize) -> Option<Vec<usize>> {
    let index = |c: &Category| Category::ALL.iter().position(|a| a == c);
    match classes {
        CLASSES => Some((0..CLASSES).collect()),
        9 => FIRST_CLASSES.iter().map(index).collect(),
        _ => None,
    }
}

fn spread(values: &[f32], to: &[usize]) -> [f32; CLASSES] {
    let mut out = [0.; CLASSES];
    for (&v, &i) in values.iter().zip(to) {
        out[i] = v;
    }
    out
}

/// The most features `Learned` keeps.
const MAX_FEATURES: usize = 6000;
/// How far each lesson moves the weights, how many passes it takes, and
/// the largest a weight may grow.
const RATE: f32 = 0.6;
const PASSES: usize = 4;
const LIMIT: f32 = 4.;

/// What starts `Learned::to_compact`'s bytes: the format and its version.
const COMPACT_MAGIC: &[u8; 3] = b"PL1";
/// A weight's step in the compact form: weights are kept as multiples of
/// it, in 16 bits (`LIMIT` times this fits).
const COMPACT_SCALE: f32 = 8192.;

impl Learned {
    pub fn is_empty(&self) -> bool {
        self.lessons == 0
    }

    /// What was saved as a preference, also by a model with fewer
    /// categories (theirs keep what they learned, the new ones start at 0).
    pub fn from_json(text: &str) -> Option<Self> {
        if let Ok(learned) = serde_json::from_str(text) {
            return Some(learned);
        }
        #[derive(Deserialize)]
        struct Any {
            weights: BTreeMap<u32, Vec<f32>>,
            bias: Vec<f32>,
            #[serde(default)]
            lessons: u32,
        }
        let any: Any = serde_json::from_str(text).ok()?;
        let to = columns(any.bias.len())?;
        let mut weights = BTreeMap::new();
        for (i, w) in any.weights {
            if w.len() != to.len() || i as usize >= DIM {
                return None;
            }
            weights.insert(i, spread(&w, &to));
        }
        Some(Self {
            weights,
            bias: spread(&any.bias, &to),
            lessons: any.lessons,
        })
    }

    /// As text for Settings Sync, small: the bias as it is, each weight in
    /// 16 bits (steps of 1/8192, a weight never passing `LIMIT`), base64.
    /// Read back (`from_compact`) and written again, the same text.
    pub fn to_compact(&self) -> String {
        use base64::Engine as _;
        let n = self.weights.len().min(MAX_FEATURES);
        let mut out =
            Vec::with_capacity(COMPACT_MAGIC.len() + 7 + 4 * CLASSES + n * (2 + 2 * CLASSES));
        out.extend_from_slice(COMPACT_MAGIC);
        out.push(CLASSES as u8);
        out.extend_from_slice(&self.lessons.to_le_bytes());
        for b in self.bias {
            out.extend_from_slice(&b.clamp(-LIMIT, LIMIT).to_le_bytes());
        }
        out.extend_from_slice(&(n as u16).to_le_bytes());
        for (i, w) in self.weights.iter().take(n) {
            out.extend_from_slice(&(*i as u16).to_le_bytes());
            for w in w {
                let q = (w.clamp(-LIMIT, LIMIT) * COMPACT_SCALE)
                    .round()
                    .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
                out.extend_from_slice(&q.to_le_bytes());
            }
        }
        base64::engine::general_purpose::STANDARD.encode(out)
    }

    /// What `to_compact` wrote, or `None` for anything else: a number of
    /// categories no model had, features outside the model's, out of order
    /// or past `MAX_FEATURES`, values that aren't numbers, a wrong length.
    /// A model with fewer categories' (another computer's older Picacho)
    /// is read into today's columns.
    pub fn from_compact(text: &str) -> Option<Self> {
        use base64::Engine as _;
        let most = COMPACT_MAGIC.len() + 7 + 4 * CLASSES + MAX_FEATURES * (2 + 2 * CLASSES);
        if text.len() > most.div_ceil(3) * 4 {
            return None;
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(text.trim())
            .ok()?;
        let rest = bytes.strip_prefix(COMPACT_MAGIC.as_slice())?;
        let (&classes, rest) = rest.split_first()?;
        let classes = usize::from(classes);
        let to = columns(classes)?;
        let (lessons, rest) = rest.split_first_chunk::<4>()?;
        let mut learned = Learned {
            lessons: u32::from_le_bytes(*lessons),
            ..Learned::default()
        };
        let mut rest = rest;
        let mut bias = vec![0.; classes];
        for b in &mut bias {
            let (v, r) = rest.split_first_chunk::<4>()?;
            let v = f32::from_le_bytes(*v);
            if !v.is_finite() {
                return None;
            }
            *b = v.clamp(-LIMIT, LIMIT);
            rest = r;
        }
        learned.bias = spread(&bias, &to);
        let (n, mut rest) = rest.split_first_chunk::<2>()?;
        let n = usize::from(u16::from_le_bytes(*n));
        if n > MAX_FEATURES || rest.len() != n * (2 + 2 * classes) {
            return None;
        }
        let mut last: Option<u16> = None;
        for _ in 0..n {
            let (i, r) = rest.split_first_chunk::<2>()?;
            let i = u16::from_le_bytes(*i);
            if usize::from(i) >= DIM || last.is_some_and(|l| l >= i) {
                return None;
            }
            last = Some(i);
            rest = r;
            let mut w = vec![0.; classes];
            for w in &mut w {
                let (q, r) = rest.split_first_chunk::<2>()?;
                *w = (f32::from(i16::from_le_bytes(*q)) / COMPACT_SCALE).clamp(-LIMIT, LIMIT);
                rest = r;
            }
            learned.weights.insert(u32::from(i), spread(&w, &to));
        }
        Some(learned)
    }
    /// What it adds to each category's log-probability for features `x`.
    fn adjust(&self, x: &[(usize, f32)]) -> [f32; CLASSES] {
        let mut out = self.bias;
        if self.weights.is_empty() {
            return out;
        }
        for &(i, v) in x {
            if let Some(w) = self.weights.get(&(i as u32)) {
                for (o, w) in out.iter_mut().zip(w) {
                    *o += w * v;
                }
            }
        }
        out
    }
}

/// The model with what was learned here: what sorts mail.
#[derive(Clone)]
pub struct Ai {
    model: Arc<Model>,
    pub learned: Learned,
    /// Changes whenever what it says may have: a message's verdict from an
    /// older generation is worked out again.
    pub generation: u64,
}

impl std::fmt::Debug for Ai {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ai")
            .field("lessons", &self.learned.lessons)
            .field("generation", &self.generation)
            .finish()
    }
}

/// The generation of the model with `learned`: the same for the same model
/// and learning, from one launch to the next (the looks kept in the cache,
/// `Store::save_looks`, stay good), and another once either changes. Never 0,
/// which stands for no model.
fn generation_of(learned: &Learned) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    super::CATEGORIES.installed.hash(&mut h);
    serde_json::to_string(learned)
        .unwrap_or_default()
        .hash(&mut h);
    h.finish().max(1)
}

impl Ai {
    pub fn new(model: Model, learned: Learned) -> Self {
        Self {
            model: Arc::new(model),
            generation: generation_of(&learned),
            learned,
        }
    }

    /// The probability of each category for features `x`: the model's,
    /// adjusted by what was learned.
    fn combined(&self, x: &[(usize, f32)]) -> Vec<f32> {
        let p = self.model.probabilities(x);
        if self.learned.is_empty() {
            return p;
        }
        let adjust = self.learned.adjust(x);
        let mut z: Vec<f32> = p
            .iter()
            .zip(adjust)
            .map(|(p, a)| p.max(1e-6).ln() + a)
            .collect();
        let max = z.iter().copied().fold(f32::MIN, f32::max);
        let mut total = 0.;
        for z in &mut z {
            *z = (*z - max).exp();
            total += *z;
        }
        z.iter_mut().for_each(|z| *z /= total);
        z
    }

    /// The probability of each category (in `Category::ALL`'s order) for
    /// a message.
    pub fn probabilities(&self, m: &Mail) -> [f32; CLASSES] {
        let p = self.combined(&vector(&features(&Input::of(m))));
        let mut out = [0.; CLASSES];
        for (k, c) in OUTPUTS.iter().enumerate() {
            out[*c as usize] = p[k];
        }
        out
    }

    /// The likeliest category for a message, and how likely.
    pub fn verdict(&self, m: &Mail) -> (Category, f32) {
        let p = self.probabilities(m);
        let (k, best) =
            p.iter().enumerate().fold(
                (0, f32::MIN),
                |b, (k, p)| if *p > b.1 { (k, *p) } else { b },
            );
        (Category::ALL[k], best)
    }

    /// Learns that `messages` belong in `category`: a few passes of
    /// gradient steps on the learned layer, the model's own weights left
    /// as they are. Returns the new generation of it.
    pub fn learn(&self, messages: &[&Mail], category: Category) -> Self {
        let mut next = self.clone();
        let target = OUTPUTS.iter().position(|c| *c == category).unwrap_or(0);
        let xs: Vec<Vec<(usize, f32)>> = messages
            .iter()
            .map(|m| vector(&features(&Input::of(m))))
            .collect();
        for _ in 0..PASSES {
            for x in &xs {
                let p = next.combined(x);
                let learned = &mut next.learned;
                for k in 0..CLASSES {
                    let g = p[k] - if k == target { 1. } else { 0. };
                    learned.bias[k] = (learned.bias[k] - RATE * 0.05 * g).clamp(-LIMIT, LIMIT);
                    for &(i, v) in x {
                        let w = learned.weights.entry(i as u32).or_insert([0.; CLASSES]);
                        w[k] = (w[k] - RATE * g * v).clamp(-LIMIT, LIMIT);
                    }
                }
            }
        }
        next.learned.lessons = next.learned.lessons.saturating_add(xs.len() as u32);
        if next.learned.weights.len() > MAX_FEATURES {
            let mut strength: Vec<(u32, f32)> = next
                .learned
                .weights
                .iter()
                .map(|(i, w)| (*i, w.iter().map(|w| w.abs()).sum()))
                .collect();
            strength.sort_by(|a, b| b.1.total_cmp(&a.1));
            let keep: std::collections::HashSet<u32> = strength
                .into_iter()
                .take(MAX_FEATURES)
                .map(|(i, _)| i)
                .collect();
            next.learned.weights.retain(|i, _| keep.contains(i));
        }
        next.generation = generation_of(&next.learned);
        next
    }

    /// The same model with what was learned `learned` (read again after
    /// Settings Sync brought another computer's).
    pub fn with_learned(&self, learned: Learned) -> Self {
        Self {
            model: self.model.clone(),
            generation: generation_of(&learned),
            learned,
        }
    }

    /// The same model, having forgotten what it learned here.
    pub fn forgetting(&self) -> Self {
        Self {
            model: self.model.clone(),
            learned: Learned::default(),
            generation: generation_of(&Learned::default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The trained model, where `models/categories/train.py` has written
    /// it (it isn't published yet, nor kept in git): None, and the test
    /// skipped, where it hasn't.
    pub(crate) fn trained() -> Option<Model> {
        let path =
            super::super::local_dir(&super::super::CATEGORIES).join(super::super::CATEGORIES.file);
        if !path.exists() {
            eprintln!(
                "skipping: {} isn't there (run models/categories/train.py)",
                path.display()
            );
            return None;
        }
        let path = super::super::test_model(super::super::CATEGORIES.file);
        Some(
            Model::new(NativeTagger::load(&path).expect("the model loads"))
                .expect("model and classes agree"),
        )
    }

    fn mail(name: &str, from: &str, subject: &str, preview: &str) -> Mail {
        Mail {
            id: format!("{from}:{subject}"),
            sender: name.into(),
            from: from.into(),
            subject: subject.into(),
            snippet: preview.into(),
            ..Mail::default()
        }
    }

    #[test]
    fn the_outputs_are_the_categories_in_order() {
        assert_eq!(OUTPUTS.as_slice(), Category::ALL.as_slice());
    }

    #[test]
    fn features_read_the_sender_headers_and_words() {
        let f = features(&Input {
            name: "Kestrel Outfitters",
            address: "News@E.Kestrel.co",
            subject: "Up to 70% off 🔥",
            preview: "Shop now: $20 off",
            unsubscribe: "<https://kestrel.us4.list-manage.com/u>",
            list_id: "4f2a.list-id.mcsv.net",
            list_post: false,
        });
        for want in [
            "S:70",
            "L:news",
            "LW:news",
            "D:kestrel",
            "DT:co",
            "R:kestrel.co",
            "DS:e",
            "sub:1",
            "C:discount",
            "unsub",
            "unsub:http",
            "esp",
            "listid",
            "LI:list",
            "pct",
            "money",
            "emoji",
            "brand",
        ] {
            assert!(f.iter().any(|x| x == want), "{want} in {f:?}");
        }
        // A shop's name can look like a person's; its domain says it's the
        // shop's ("brand").
        assert!(!f.iter().any(|x| x == "auto" || x == "re"));
        let f = features(&Input {
            name: "Ana Silva",
            address: "ana.silva@gmail.com",
            subject: "Re: dinner",
            ..Input::default()
        });
        assert!(f.iter().any(|x| x == "person") && f.iter().any(|x| x == "re"));
        assert!(features(&Input::default()).iter().any(|x| x == "noname"));
    }

    /// The features, vectors and probabilities the training code computed
    /// for its examples come out the same here.
    #[test]
    fn matches_the_training_code() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("models/categories/parity.json");
        let Ok(text) = crate::sys::fs::read_to_string(&path) else {
            eprintln!(
                "skipping: {} isn't there (run models/categories/train.py)",
                path.display()
            );
            return;
        };
        let parity: serde_json::Value = serde_json::from_str(&text).unwrap();
        let model = trained();
        for case in parity["cases"].as_array().unwrap() {
            let s = |k: &str| case[k].as_str().unwrap();
            let input = Input {
                name: s("name"),
                address: s("address"),
                subject: s("subject"),
                preview: s("preview"),
                unsubscribe: s("unsubscribe"),
                list_id: s("list_id"),
                list_post: case["list_post"].as_bool().unwrap(),
            };
            let f = features(&input);
            let want: Vec<String> = serde_json::from_value(case["features"].clone()).unwrap();
            assert_eq!(f, want, "features of {:?}", input.subject);
            let x = vector(&f);
            let want: Vec<(usize, f32)> = case["vector"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    (
                        p[0].as_u64().unwrap() as usize,
                        p[1].as_f64().unwrap() as f32,
                    )
                })
                .collect();
            assert_eq!(x.len(), want.len());
            for ((i, v), (j, u)) in x.iter().zip(&want) {
                assert_eq!(i, j);
                assert!((v - u).abs() < 1e-5, "{v} vs {u}");
            }
            if let Some(model) = &model {
                let p = model.probabilities(&x);
                for (k, want) in case["probabilities"].as_array().unwrap().iter().enumerate() {
                    let want = want.as_f64().unwrap() as f32;
                    assert!((p[k] - want).abs() < 1e-4, "{k}: {} vs {want}", p[k]);
                }
            }
        }
    }

    /// Held-out wordings (`eval.json`): the model's category is right for
    /// nearly all, and people's mail stays in Primary.
    #[test]
    fn sorts_held_out_mail() {
        let Some(model) = trained() else { return };
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("models/categories/eval.json");
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(&crate::sys::fs::read_to_string(path).unwrap()).unwrap();
        let ai = Ai::new(model, Learned::default());
        let (mut right, mut people, mut people_kept) = (0, 0, 0);
        // By language: (right, all) of people's mail and of the rest.
        let mut by_language: BTreeMap<String, [(usize, usize); 2]> = BTreeMap::new();
        for c in &cases {
            let s = |k: &str| c[k].as_str().unwrap().to_owned();
            let mut m = mail(&s("name"), &s("address"), &s("subject"), &s("preview"));
            m.list_unsubscribe = s("unsub").into();
            m.set_list_id(s("list_id"));
            if c["list_post"].as_bool().unwrap() {
                m.set_list_links(vec![crate::manage::list_headers::ListLink {
                    kind: ListLinkKind::Post,
                    uri: "mailto:list@example.org".into(),
                }]);
            }
            let (guess, _) = ai.verdict(&m);
            let gold = Category::parse(&s("category")).unwrap();
            right += usize::from(guess == gold);
            if gold == Category::Primary {
                people += 1;
                people_kept += usize::from(guess == Category::Primary);
            }
            let tally = &mut by_language.entry(s("lang")).or_default()
                [usize::from(gold != Category::Primary)];
            tally.0 += usize::from(guess == gold);
            tally.1 += 1;
        }
        let share = right as f32 / cases.len() as f32;
        assert!(share > 0.9, "right for {share}");
        assert!(
            people_kept as f32 / people as f32 > 0.995,
            "{people_kept} of {people} kept in Primary"
        );
        // Every language the other models have (the reply model's catalog
        // words its replies in each), each doing well on its own.
        let catalog: serde_json::Value =
            serde_json::from_str(include_str!("../../../models/replies/catalog.json")).unwrap();
        let languages: Vec<&String> = catalog["replies"].as_object().unwrap().keys().collect();
        assert_eq!(languages.len(), 38);
        for lang in languages {
            let [(p_ok, p_all), (o_ok, o_all)] = by_language
                .get(lang)
                .copied()
                .unwrap_or_else(|| panic!("no held-out mail in {lang}"));
            assert!(
                o_all > 0 && p_all > 0,
                "{lang}: {o_all} sorted, {p_all} people's"
            );
            let (people_share, other_share) =
                (p_ok as f32 / p_all as f32, o_ok as f32 / o_all as f32);
            assert!(
                people_share > 0.97,
                "{lang}: people's mail right for {people_share}"
            );
            assert!(
                other_share > 0.8,
                "{lang}: the rest right for {other_share}"
            );
        }
    }

    /// Moving a few messages teaches mail like them to go there, from
    /// other senders too; forgetting undoes it.
    #[test]
    fn learns_from_messages_moved() {
        let Some(model) = trained() else { return };
        let ai = Ai::new(model, Learned::default());
        let webinar = |n: u32| {
            mail(
                "Northwind",
                &format!("events{n}@northwind{n}.io"),
                "Join our free webinar on cloud costs",
                "Register now: Thursday at 11 AM. Seats are limited.",
            )
        };
        let before = ai.probabilities(&webinar(9))[Category::Updates as usize];
        let moved: Vec<Mail> = (0..3).map(webinar).collect();
        let refs: Vec<&Mail> = moved.iter().collect();
        let taught = ai.learn(&refs, Category::Updates);
        assert!(taught.generation != ai.generation && taught.learned.lessons == 3);
        let after = taught.probabilities(&webinar(9))[Category::Updates as usize];
        assert!(after > before && after > 0.5, "{before} → {after}");
        assert_eq!(taught.verdict(&webinar(9)).0, Category::Updates);
        // Unrelated mail is left as it was.
        let person = mail(
            "Ana Silva",
            "ana@gmail.com",
            "Lunch on Friday?",
            "Are you free around noon?",
        );
        assert_eq!(taught.verdict(&person).0, Category::Primary);
        // Kept as JSON, and forgotten.
        let json = serde_json::to_string(&taught.learned).unwrap();
        assert_eq!(
            serde_json::from_str::<Learned>(&json).unwrap(),
            taught.learned
        );
        let forgot = taught.forgetting();
        assert!(forgot.learned.is_empty());
        // A generation is the model's and its learning's: the same from one
        // launch to the next (kept looks stay good), another once learning
        // changes, and back once it's forgotten.
        assert_eq!(forgot.generation, ai.generation);
        assert_eq!(
            generation_of(&serde_json::from_str(&json).unwrap()),
            taught.generation
        );
        assert!(
            (forgot.probabilities(&webinar(9))[Category::Updates as usize] - before).abs() < 1e-6
        );
    }

    #[test]
    fn learning_goes_compact_and_back_exactly() {
        let mut learned = Learned {
            lessons: 7,
            ..Learned::default()
        };
        learned.bias[0] = 0.125;
        learned.bias[CLASSES - 1] = -9.;
        learned.weights.insert(3, [0.3; CLASSES]);
        learned.weights.insert((DIM - 1) as u32, [-3.999; CLASSES]);
        let text = learned.to_compact();
        let back = Learned::from_compact(&text).unwrap();
        assert_eq!(back.lessons, 7);
        assert_eq!(back.bias[CLASSES - 1], -LIMIT, "clamped");
        assert!((back.weights[&3][0] - 0.3).abs() < 1. / COMPACT_SCALE);
        // Read back and written again: the same text, so it isn't shared
        // again for having been read.
        assert_eq!(back.to_compact(), text);
        assert_eq!(Learned::default().to_compact().len() % 4, 0);
        // Anything else is refused.
        use base64::Engine as _;
        let raw = base64::engine::general_purpose::STANDARD
            .decode(&text)
            .unwrap();
        for bad in [
            raw[..raw.len() - 1].to_vec(),
            [b"XX1".as_slice(), &raw[3..]].concat(),
            {
                let mut r = raw.clone();
                r[3] = CLASSES as u8 + 1;
                r
            },
            {
                // Features out of order.
                let mut r = raw.clone();
                let first = 3 + 1 + 4 + 4 * CLASSES + 2;
                let second = first + 2 + 2 * CLASSES;
                let (a, b) = (r[first..first + 2].to_vec(), r[second..second + 2].to_vec());
                r[first..first + 2].copy_from_slice(&b);
                r[second..second + 2].copy_from_slice(&a);
                r
            },
        ] {
            let text = base64::engine::general_purpose::STANDARD.encode(bad);
            assert!(Learned::from_compact(&text).is_none());
        }
        assert!(Learned::from_compact("not base64!").is_none());
        let nan = {
            let mut r = raw.clone();
            r[8..12].copy_from_slice(&f32::NAN.to_le_bytes());
            base64::engine::general_purpose::STANDARD.encode(r)
        };
        assert!(Learned::from_compact(&nan).is_none());
    }

    #[test]
    fn what_the_nine_category_model_learned_is_kept() {
        let updates = Category::ALL
            .iter()
            .position(|c| *c == Category::Updates)
            .unwrap();
        let forums = CLASSES - 1;
        // As the first model saved it: Updates fifth of nine, Forums last.
        let mut w = [0.; 9];
        w[4] = 1.5;
        w[8] = -0.5;
        let json = serde_json::json!({
            "weights": { "42": w },
            "bias": [0.25, 0., 0., 0., 0.75, 0., 0., 0., 0.],
            "lessons": 3,
        })
        .to_string();
        let learned = Learned::from_json(&json).unwrap();
        assert_eq!(learned.lessons, 3);
        assert_eq!(learned.bias[0], 0.25);
        assert_eq!(learned.bias[updates], 0.75);
        assert_eq!(learned.weights[&42][updates], 1.5);
        assert_eq!(learned.weights[&42][forums], -0.5);
        let security = Category::ALL
            .iter()
            .position(|c| *c == Category::Security)
            .unwrap();
        assert_eq!(learned.weights[&42][security], 0.);
        // Today's own reads back as it is; nonsense doesn't.
        let today = serde_json::to_string(&learned).unwrap();
        assert_eq!(Learned::from_json(&today).unwrap(), learned);
        assert!(Learned::from_json(r#"{"weights":{},"bias":[1,2,3]}"#).is_none());

        // The same through Settings Sync, from another computer's older Picacho.
        use base64::Engine as _;
        let mut raw = COMPACT_MAGIC.to_vec();
        raw.push(9);
        raw.extend_from_slice(&3u32.to_le_bytes());
        for b in [0.25f32, 0., 0., 0., 0.75, 0., 0., 0., 0.] {
            raw.extend_from_slice(&b.to_le_bytes());
        }
        raw.extend_from_slice(&1u16.to_le_bytes());
        raw.extend_from_slice(&42u16.to_le_bytes());
        for v in w {
            raw.extend_from_slice(&((v * COMPACT_SCALE) as i16).to_le_bytes());
        }
        let text = base64::engine::general_purpose::STANDARD.encode(raw);
        assert_eq!(Learned::from_compact(&text).unwrap(), learned);
    }
}
