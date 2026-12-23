//! Tuta's inbox rules and out-of-office reply as Picacho's filters
//! (`sieve::Rule`, `sieve::Vacation`), as `api_filters.rs` does for Gmail
//! and Microsoft 365.
//!
//! A Tuta rule is a set of conditions that must all match (an address, a
//! domain, words in the subject or the headers, attachments, each value
//! plain or a `/regular expression/`) and actions: move to a folder, add a
//! label, mark read, keep out of Spam (Picacho's "keep in the inbox",
//! as for Gmail). Only the first matching rule runs. Rules Picacho has no
//! words for (a target folder gone, a regular expression with other
//! flags) are left as they are, after Picacho's, and counted
//! (`State::kept_elsewhere`); what Tuta can't do with a rule is refused
//! when it is saved.
//!
//! Tuta's server doesn't run the rules: the client its event channel
//! names the leader does (`sync::tuta::inbox`), Picacho among them.
use super::*;
use crate::sync::sieve::{Act, Field, Filters, Match, Rule, State, Test, Vacation};
use crate::sync::tuta;
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::mail::MailSetKind;
use safe_email_bridge::mail::rules::{ActionType, ConditionType, InboxRule};
use safe_email_bridge::mail::settings::{
    OutOfOffice, OutOfOfficeAudience, OutOfOfficeMessage, StoredInboxRule,
};

/// What the filter editor offers for Tuta (as Sieve extensions): folders,
/// labels and reading state, attachments, and a reply between two dates.
const TUTA_FEATURES: &[&str] = &[
    "fileinto",
    "imap4flags",
    "vacation",
    "date",
    "relational",
    "mime",
];
/// The longest rule value written.
const MAX_VALUE: usize = 1000;
/// How often the spam classifier's training data is filled in.
const TRAINING_EVERY: i64 = 7 * 86_400;

fn unsupported(what: &str) -> anyhow::Error {
    anyhow::anyhow!(t!(
        "manage-api-filters-cant-do-this",
        service = "Tuta",
        what = what
    ))
}

/// A `/regular expression/` with flags, as Tuta's rules take them.
fn regex(pattern: &str, flags: &str) -> String {
    format!("/{pattern}/{flags}")
}
/// A `/…/flags` value's pattern and flags, where it is one.
fn split_regex(value: &str) -> Option<(&str, &str)> {
    let rest = value.strip_prefix('/')?;
    let end = rest.rfind('/')?;
    let (pattern, flags) = (&rest[..end], &rest[end + 1..]);
    flags
        .chars()
        .all(|c| "gimsuyd".contains(c))
        .then_some((pattern, flags))
}
/// `regex::escape` undone, where `pattern` is a literal escaped so.
fn literal(pattern: &str) -> Option<String> {
    let mut out = String::with_capacity(pattern.len());
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            out.push(chars.next()?);
        } else if "\\.+*?()|[]{}^$#&-~".contains(c) {
            return None;
        } else {
            out.push(c);
        }
    }
    Some(out)
}
/// A wildcard pattern (`*`, `?`) as a regular expression.
fn wildcards(value: &str) -> String {
    let mut out = String::from("^");
    for c in value.chars() {
        match c {
            '*' => out.push_str(".*"),
            '?' => out.push('.'),
            c => out.push_str(&regex::escape(&c.to_string())),
        }
    }
    out.push('$');
    out
}
/// A wildcard pattern, where `pattern` is one `wildcards` made.
fn unwildcards(pattern: &str) -> Option<String> {
    let inner = pattern.strip_prefix('^')?.strip_suffix('$')?;
    let mut out = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '.' if chars.peek() == Some(&'*') => {
                chars.next();
                out.push('*');
            }
            '.' => out.push('?'),
            '\\' => out.push(chars.next()?),
            c if "+()|[]{}^$#&-~".contains(c) => return None,
            c => out.push(c),
        }
    }
    Some(out)
}

/// A test as a Tuta condition.
fn condition(t: &Test) -> Result<(ConditionType, String)> {
    let value = t.value.trim();
    ensure!(
        value.chars().count() <= MAX_VALUE,
        unsupported(t!("manage-tuta-filters-long-value"))
    );
    ensure!(
        t.matching != Match::List || !t.field.has_value(),
        unsupported(t.matching.label())
    );
    let addressed = |kind: ConditionType| -> Result<(ConditionType, String)> {
        ensure!(!t.negate, unsupported(t!("manage-tuta-filters-not")));
        Ok((
            kind,
            match t.matching {
                // An address, or a domain for every address there.
                Match::Is => value.to_owned(),
                Match::Contains | Match::List => regex(&regex::escape(value), "i"),
                Match::Matches => regex(&wildcards(value), "i"),
                Match::Regex => regex(value, "i"),
            },
        ))
    };
    match t.field {
        Field::From => addressed(ConditionType::FromEquals),
        Field::To => addressed(ConditionType::ToEquals),
        Field::Recipients => addressed(ConditionType::AnyRecipientEquals),
        Field::Cc => addressed(ConditionType::CcEquals),
        Field::Bcc => addressed(ConditionType::BccEquals),
        Field::Subject => {
            ensure!(!t.negate, unsupported(t!("manage-tuta-filters-not")));
            Ok((
                ConditionType::SubjectContains,
                match t.matching {
                    Match::Contains | Match::List => value.to_owned(),
                    Match::Is => regex(&format!("^{}$", regex::escape(value)), "i"),
                    Match::Matches => regex(&wildcards(value), "i"),
                    Match::Regex => regex(value, "i"),
                },
            ))
        }
        Field::List if t.matching == Match::Contains && !t.negate => Ok((
            ConditionType::HeaderContains,
            regex(&format!("^List-Id:.*{}", regex::escape(value)), "im"),
        )),
        Field::Header if t.matching == Match::Contains && !t.negate => {
            let name = t.header.trim();
            ensure!(
                !name.is_empty() && !name.contains([':', '\r', '\n']),
                unsupported(t!("manage-tuta-filters-header"))
            );
            Ok((ConditionType::HeaderContains, format!("{name}: {value}")))
        }
        Field::Attachment => Ok((
            if t.negate {
                ConditionType::HasNoAttachment
            } else {
                ConditionType::HasAttachment
            },
            String::new(),
        )),
        _ => Err(unsupported(t.field.label())),
    }
}

/// A Tuta condition as a test, where Picacho has words for it.
fn test_of(kind: ConditionType, value: &str) -> Option<Test> {
    let test = |field: Field, value: String, matching: Match| Test {
        field,
        value,
        matching,
        ..Test::default()
    };
    let addressed = |field: Field| -> Option<Test> {
        Some(match split_regex(value) {
            None => test(field, value.to_owned(), Match::Is),
            Some((p, "i")) => match (literal(p), unwildcards(p)) {
                (Some(l), _) => test(field, l, Match::Contains),
                (None, Some(w)) => test(field, w, Match::Matches),
                _ => test(field, p.to_owned(), Match::Regex),
            },
            Some(_) => return None,
        })
    };
    match kind {
        ConditionType::FromEquals => addressed(Field::From),
        ConditionType::ToEquals => addressed(Field::To),
        ConditionType::AnyRecipientEquals => addressed(Field::Recipients),
        ConditionType::SubjectContains => Some(match split_regex(value) {
            None => test(Field::Subject, value.to_owned(), Match::Contains),
            Some((p, "i")) => {
                if let Some(l) = p
                    .strip_prefix('^')
                    .and_then(|p| p.strip_suffix('$'))
                    .and_then(literal)
                {
                    test(Field::Subject, l, Match::Is)
                } else if let Some(w) = unwildcards(p) {
                    test(Field::Subject, w, Match::Matches)
                } else {
                    test(Field::Subject, p.to_owned(), Match::Regex)
                }
            }
            Some(_) => return None,
        }),
        ConditionType::HeaderContains => match split_regex(value) {
            Some((p, "im")) => {
                let list = p.strip_prefix("^List-Id:.*").and_then(literal)?;
                Some(test(Field::List, list, Match::Contains))
            }
            Some(_) => None,
            None => {
                let (name, v) = value.split_once(':')?;
                let name = name.trim();
                (!name.is_empty() && !name.contains(' ')).then(|| Test {
                    header: name.to_owned(),
                    ..test(Field::Header, v.trim_start().to_owned(), Match::Contains)
                })
            }
        },
        ConditionType::HasAttachment => {
            Some(test(Field::Attachment, String::new(), Match::Contains))
        }
        ConditionType::HasNoAttachment => Some(Test {
            negate: true,
            ..test(Field::Attachment, String::new(), Match::Contains)
        }),
        ConditionType::CcEquals => addressed(Field::Cc),
        ConditionType::BccEquals => addressed(Field::Bcc),
    }
}

/// The role filters name a Tuta folder by, where it is one of Tuta's own
/// a filter can file into.
fn role_of(kind: MailSetKind) -> Option<&'static str> {
    Some(match kind {
        MailSetKind::Archive => "\\Archive",
        MailSetKind::Spam => "\\Junk",
        MailSetKind::Trash => "\\Trash",
        MailSetKind::Sent => "\\Sent",
        _ => return None,
    })
}

/// The account's own folders and labels a rule can name (a shared
/// mailbox's aren't).
fn own(folders: &[tuta::Folder]) -> impl Iterator<Item = &tuta::Folder> {
    folders.iter().filter(|f| f.shared.is_none())
}

/// An action as Tuta's.
fn action(
    act: &Act,
    folders: &[tuta::Folder],
    labels_made: &mut Vec<String>,
) -> Result<(ActionType, Option<IdTuple>)> {
    let kind = |kind: MailSetKind| {
        own(folders)
            .find(|f| f.kind == Some(kind))
            .map(|f| f.id.clone())
    };
    Ok(match act {
        Act::Inbox => (
            ActionType::Move,
            Some(
                kind(MailSetKind::Inbox)
                    .with_context(|| unsupported(t!("filters-keep-in-the-inbox")))?,
            ),
        ),
        Act::Folder(name) => {
            let target = match name.as_str() {
                "\\Archive" => kind(MailSetKind::Archive),
                "\\Junk" => kind(MailSetKind::Spam),
                "\\Trash" => kind(MailSetKind::Trash),
                "\\Sent" => kind(MailSetKind::Sent),
                "INBOX" => kind(MailSetKind::Inbox),
                path => own(folders)
                    .find(|f| f.kind == Some(MailSetKind::Custom) && f.path == path)
                    .map(|f| f.id.clone()),
            };
            (
                ActionType::Move,
                Some(target.with_context(|| {
                    t!(
                        "manage-tuta-the-folder-no-longer-exists-at",
                        name = name.clone()
                    )
                })?),
            )
        }
        Act::Label(name) => {
            let found = own(folders)
                .find(|f| f.kind == Some(MailSetKind::Label) && f.path.eq_ignore_ascii_case(name))
                .map(|f| f.id.clone());
            match found {
                Some(id) => (ActionType::Label, Some(id)),
                None => {
                    if !labels_made.iter().any(|l| l.eq_ignore_ascii_case(name)) {
                        labels_made.push(name.clone());
                    }
                    (ActionType::Label, None)
                }
            }
        }
        Act::MarkRead => (ActionType::MarkRead, None),
        Act::Star => return Err(unsupported(t!("filters-act-star"))),
        Act::Discard => return Err(unsupported(t!("filters-act-delete"))),
        Act::Redirect(_) => return Err(unsupported(t!("filters-send-on"))),
        Act::Reject(_) => return Err(unsupported(t!("filters-act-refuse"))),
        Act::Calendar(_) => return Err(unsupported(t!("filters-act-calendar"))),
        Act::Notify(_) => return Err(unsupported(t!("filters-notify"))),
        Act::Snooze(_) => return Err(unsupported(t!("filters-snooze"))),
    })
}

/// Picacho's rules as Tuta's, in order; labels they name that Tuta hasn't
/// are added to `labels_made` (their actions without a target yet).
pub(super) fn tuta_rules(
    rules: &[Rule],
    folders: &[tuta::Folder],
    labels_made: &mut Vec<String>,
) -> Result<Vec<InboxRule>> {
    let mut out = Vec::with_capacity(rules.len());
    for r in rules {
        let tests = r.tests();
        ensure!(
            !r.any || tests.len() < 2,
            unsupported(t!("filters-any-of-these-tests"))
        );
        let conditions = tests.iter().map(condition).collect::<Result<Vec<_>>>()?;
        let mut actions = Vec::new();
        for a in r.acts() {
            // Kept in the inbox: never to Spam (as Gmail's filters say
            // it), and moved back there should the spam filter have
            // chosen Spam.
            if *a == Act::Inbox {
                actions.push((ActionType::ExcludeFromSpamFilter, None));
            }
            actions.push(action(a, folders, labels_made)?);
        }
        let name: String = r.value.trim().chars().take(60).collect();
        out.push(InboxRule {
            id: None,
            name: if name.is_empty() {
                "Picacho".into()
            } else {
                name
            },
            enabled: true,
            conditions,
            actions,
        });
    }
    Ok(out)
}

/// A Tuta rule as Picacho's, where Picacho has words for all of it.
fn rule_of(rule: &InboxRule, folders: &[tuta::Folder]) -> Option<Rule> {
    if !rule.enabled || rule.conditions.is_empty() || rule.actions.is_empty() {
        return None;
    }
    let tests = rule
        .conditions
        .iter()
        .map(|(k, v)| test_of(*k, v))
        .collect::<Option<Vec<_>>>()?;
    let mut acts = Vec::new();
    for (kind, target) in &rule.actions {
        let set = target
            .as_ref()
            .and_then(|t| own(folders).find(|f| f.id.element_id == t.element_id));
        acts.push(match kind {
            ActionType::Move => {
                let f = set?;
                match f.kind? {
                    MailSetKind::Inbox => Act::Inbox,
                    MailSetKind::Custom => Act::Folder(f.path.clone()),
                    k => Act::Folder(role_of(k)?.to_owned()),
                }
            }
            ActionType::Label => Act::Label(set.filter(|f| !f.exclusive())?.path.clone()),
            ActionType::MarkRead => Act::MarkRead,
            ActionType::ExcludeFromSpamFilter => Act::Inbox,
        });
    }
    // "Keep in the inbox" is written as two of Tuta's actions.
    let mut once: Vec<Act> = Vec::with_capacity(acts.len());
    for a in acts {
        if !once.contains(&a) {
            once.push(a);
        }
    }
    let acts = once;
    let mut r = Rule {
        // Only the first matching rule runs.
        stop: true,
        ..Rule::default()
    };
    r.set_tests(tests);
    r.set_acts(acts);
    Some(r)
}

/// The day (YYYY-MM-DD) a time is on, in `zone` ("+hhmm") or here.
fn day_of(ms: i64, zone: &str) -> Option<String> {
    let at = chrono::DateTime::from_timestamp_millis(ms)?;
    let day = match offset(zone) {
        Some(o) => at.with_timezone(&o).date_naive(),
        None => at.with_timezone(&chrono::Local).date_naive(),
    };
    Some(day.format("%Y-%m-%d").to_string())
}
/// The start of a day (YYYY-MM-DD) in `zone` ("+hhmm") or here, in ms.
fn start_of(day: &str, zone: &str) -> Option<i64> {
    use chrono::TimeZone;
    let midnight = chrono::NaiveDate::parse_from_str(day.trim(), "%Y-%m-%d")
        .ok()?
        .and_hms_opt(0, 0, 0)?;
    Some(match offset(zone) {
        Some(o) => o
            .from_local_datetime(&midnight)
            .earliest()?
            .timestamp_millis(),
        None => chrono::Local
            .from_local_datetime(&midnight)
            .earliest()?
            .timestamp_millis(),
    })
}
fn offset(zone: &str) -> Option<chrono::FixedOffset> {
    let zone = zone.trim();
    let (sign, digits) = match zone.split_at_checked(1)? {
        ("+", d) => (1, d),
        ("-", d) => (-1, d),
        _ => return None,
    };
    if digits.len() != 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let hours: i32 = digits[..2].parse().ok()?;
    let minutes: i32 = digits[2..].parse().ok()?;
    chrono::FixedOffset::east_opt(sign * (hours * 3600 + minutes * 60))
}

/// Tuta's out-of-office reply as the away reply; `zone` the one shown.
pub(super) fn vacation_of(reply: Option<&OutOfOffice>, zone: &str) -> Vacation {
    let Some(reply) = reply else {
        return Vacation {
            days: 7,
            ..Vacation::default()
        };
    };
    let message = reply
        .messages
        .iter()
        .find(|m| m.audience == OutOfOfficeAudience::External)
        .or_else(|| reply.messages.first());
    let html = message.map(|m| m.message.clone()).unwrap_or_default();
    let body = crate::manage::translate::text::html_text(&html, 64 * 1024, |_| {
        crate::manage::translate::text::Visit::Read
    });
    Vacation {
        on: reply.enabled,
        subject: message.map(|m| m.subject.clone()).unwrap_or_default(),
        days: 7,
        from: reply.start_ms.and_then(|t| day_of(t, zone)),
        // The reply ends at the start of the day after the last.
        until: reply.end_ms.and_then(|t| day_of(t - 1, zone)),
        zone: zone.to_owned(),
        html_for: if html.trim().is_empty() {
            String::new()
        } else {
            body.clone()
        },
        html: Some(html).filter(|h| !h.trim().is_empty()),
        body,
        ..Vacation::default()
    }
}

/// The away reply as Tuta's out-of-office reply: the same words for mail
/// from outside and from the person's organisation.
pub(super) fn out_of_office(v: &Vacation) -> Result<OutOfOffice> {
    if v.on {
        ensure!(
            !v.body.trim().is_empty(),
            t!("sync-sieve-write-the-vacation-replys-message")
        );
    }
    let date = |d: &Option<String>| -> Result<Option<String>> {
        match d.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
            None => Ok(None),
            Some(d) => {
                ensure!(
                    chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok(),
                    t!("sync-sieve-enter-dates-like-2026-12-24")
                );
                Ok(Some(d.to_owned()))
            }
        }
    };
    let start = date(&v.from)?.and_then(|d| start_of(&d, &v.zone));
    let end = date(&v.until)?.and_then(|d| {
        let next = chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d")
            .ok()?
            .succ_opt()?
            .format("%Y-%m-%d")
            .to_string();
        start_of(&next, &v.zone)
    });
    let message = match &v.html {
        Some(html) if v.body == v.html_for => html.clone(),
        _ => super::jmap::html_of_text(&v.body),
    };
    let messages = if message.trim().is_empty() && !v.on {
        Vec::new()
    } else {
        [
            OutOfOfficeAudience::External,
            OutOfOfficeAudience::Organisation,
        ]
        .into_iter()
        .map(|audience| OutOfOfficeMessage {
            audience,
            subject: v.subject.trim().to_owned(),
            message: message.clone(),
        })
        .collect()
    };
    Ok(OutOfOffice {
        enabled: v.on,
        start_ms: start,
        end_ms: end,
        messages,
    })
}

/// What a Tuta account's filters are, from its rules, folders and reply.
pub(super) fn tuta_state(
    rules: &[StoredInboxRule],
    folders: &[tuta::Folder],
    reply: Option<&OutOfOffice>,
) -> (State, Vec<usize>) {
    let mut shown = Vec::new();
    let mut picacho = Vec::new();
    let mut kept = 0;
    for (i, stored) in rules.iter().enumerate() {
        match rule_of(&stored.rule, folders) {
            Some(r) => {
                picacho.push(r);
                shown.push(i);
            }
            None => kept += 1,
        }
    }
    let state = State {
        filters: Filters {
            rules: picacho,
            vacation: vacation_of(reply, ""),
            ..Filters::default()
        },
        extensions: TUTA_FEATURES.iter().map(|s| (*s).to_owned()).collect(),
        active: true,
        kept_elsewhere: kept,
        reply_apart: true,
        ..State::default()
    };
    (state, shown)
}

impl Backend {
    pub(super) fn filters_tuta(&self, a: &Account) -> Result<State> {
        self.with_tuta(a, |s| {
            let rules = s.inbox_rules()?;
            let reply = s.out_of_office()?;
            Ok(tuta_state(&rules, &s.folders(), reply.as_ref()).0)
        })
    }
    /// Replaces the inbox rules Picacho can show with `filters`' rules, in
    /// order (each changed in place where there was one; labels they name
    /// made), and sets the out-of-office reply where it changed.
    pub(super) fn save_filters_tuta(&self, a: &Account, filters: &Filters) -> Result<State> {
        self.with_tuta(a, |s| {
            s.reload_folders()?;
            let mut made = Vec::new();
            tuta_rules(&filters.rules, &s.folders(), &mut made)?;
            for name in &made {
                s.create_label(name)?;
            }
            if !made.is_empty() {
                s.reload_folders()?;
            }
            let folders = s.folders();
            let wanted = tuta_rules(&filters.rules, &folders, &mut Vec::new())?;
            let stored = s.inbox_rules()?;
            let (_, shown) = tuta_state(&stored, &folders, None);
            let kept: Vec<StoredInboxRule> = shown.iter().map(|&i| stored[i].clone()).collect();
            let untouched: Vec<IdTuple> = stored
                .iter()
                .enumerate()
                .filter(|(i, _)| !shown.contains(i))
                .map(|(_, r)| r.id.clone())
                .collect();
            s.save_inbox_rules(&wanted, &kept, &untouched)?;
            let reply = s.out_of_office()?;
            let before = vacation_of(reply.as_ref(), &filters.vacation.zone);
            if !same_reply(&before, &filters.vacation) {
                s.set_out_of_office(&out_of_office(&filters.vacation)?)?;
            }
            let rules = s.inbox_rules()?;
            let reply = s.out_of_office()?;
            Ok(tuta_state(&rules, &folders, reply.as_ref()).0)
        })
    }
    /// Fills in the spam classifier's training data from filed mail, once
    /// a week per account, on a thread of its own: it reads 90 days of
    /// mail, which the inbox's check doesn't wait for.
    pub(super) fn populate_tuta_spam_training(&self, a: &Account) {
        let key = format!("tuta_spam_training:{}", a.id);
        let now = chrono::Utc::now().timestamp();
        let last = self
            .store
            .preference(&key)
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0);
        if now - last < TRAINING_EVERY {
            return;
        }
        // Noted first, so a check meanwhile doesn't start another; one
        // that fails is tried again the next week.
        if self.store.set_preference(&key, &now.to_string()).is_err() {
            return;
        }
        let Ok(session) = self.tuta_session(a) else {
            return;
        };
        let route = a.id.clone();
        let _ = crate::sys::thread::Builder::new()
            .name(format!("tuta-spam-{}", a.id))
            .spawn(move || {
                let _route = crate::sync::proxy::scope(&route);
                let _ = session.populate_spam_training();
            });
    }
}

/// Whether two away replies say the same: what Tuta keeps of them.
pub(super) fn same_reply(a: &Vacation, b: &Vacation) -> bool {
    let day = |d: &Option<String>| {
        d.as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
            .map(str::to_owned)
    };
    a.on == b.on
        && a.subject.trim() == b.subject.trim()
        && a.body.trim() == b.body.trim()
        && day(&a.from) == day(&b.from)
        && day(&a.until) == day(&b.until)
}

#[cfg(test)]
#[path = "tuta_filters_tests.rs"]
mod tests;
