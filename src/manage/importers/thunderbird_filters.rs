//! Thunderbird's message filters (`msgFilterRules.dat` in each account's
//! mail folder) as Picacho's rules (`organize::Rule`), applied here as
//! mail arrives.
//!
//! A filter file is lines of `name="value"`, each filter starting at its
//! `name`; values are quoted with backslash escapes. A filter's
//! `condition` is its tests, `AND (attribute,operator,value)` or `OR …`
//! (or `ALL`), and each `action` (with its `actionValue`) one thing it
//! does. Tests and actions Picacho has are translated: the sender,
//! recipients, subject, text, any header, size and attachments; moving,
//! copying, deleting, marking read or starred, tagging, junk, forwarding
//! and stopping. A filter with a test Picacho can't make (age, status,
//! priority, tags, address books, junk scores) isn't imported at all, so
//! no rule matches more than its filter did; actions it can't do (replies
//! with a template, priority, ignoring or watching threads) are left out
//! of the rule, and a filter left with none isn't imported.
use super::*;
use crate::manage::organize::{Condition, Rule, RuleAction, RuleField, RuleOp, RuleWhen};

/// The largest filter file read.
const MAX_FILE: u64 = 4 * 1024 * 1024;
/// The most filters read from one file.
const MAX_FILTERS: usize = 1_000;
/// The most tests and actions of one filter.
const MAX_PARTS: usize = 64;

/// Thunderbird's filter types (`nsMsgFilterType`): new mail (before and
/// after junk classification), news, and mail just sent.
const INBOX: i64 = 0x01 | 0x02 | 0x20;
const POST_OUTGOING: i64 = 0x40;

/// One filter as the file has it.
#[derive(Debug, Default)]
struct Filter {
    name: String,
    enabled: bool,
    kind: i64,
    actions: Vec<(String, String)>,
    condition: String,
}

/// A value as the file writes it: quoted, `\"` and `\\` escaped.
fn unquote(value: &str) -> String {
    let value = value.trim();
    let inner = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value);
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\'
            && let Some(next) = chars.next()
        {
            out.push(next);
        } else {
            out.push(c);
        }
    }
    out
}

/// The filters of a file's text.
fn parse_file(text: &str) -> Vec<Filter> {
    let mut filters: Vec<Filter> = Vec::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = unquote(value);
        match key.trim() {
            "name" => {
                if filters.len() >= MAX_FILTERS {
                    break;
                }
                filters.push(Filter {
                    name: value,
                    ..Filter::default()
                });
            }
            key => {
                let Some(f) = filters.last_mut() else {
                    continue;
                };
                match key {
                    "enabled" => f.enabled = value == "yes",
                    "type" => f.kind = value.trim().parse().unwrap_or(0),
                    "action" if f.actions.len() < MAX_PARTS => {
                        f.actions.push((value, String::new()))
                    }
                    "actionValue" => {
                        if let Some(last) = f.actions.last_mut() {
                            last.1 = value;
                        }
                    }
                    "condition" => f.condition = value,
                    _ => {}
                }
            }
        }
    }
    filters
}

/// A test as the file writes it: its attribute, operator and value.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Term {
    attribute: String,
    /// The attribute was quoted: a header's name.
    header: bool,
    op: String,
    value: String,
}

/// A condition's tests and whether any is enough (OR); `None` where it
/// can't be read. `ALL` is no tests at all.
fn parse_condition(text: &str) -> Option<(Vec<Term>, bool)> {
    let text = text.trim();
    if text.eq_ignore_ascii_case("ALL") || text.is_empty() {
        return Some((Vec::new(), false));
    }
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut terms = Vec::new();
    let mut any = None;
    // A field: quoted (escapes kept out), or up to `stop`; and whether
    // it was quoted.
    let field = |i: &mut usize, stop: char| -> Option<(String, bool)> {
        if chars.get(*i) == Some(&'"') {
            *i += 1;
            let mut out = String::new();
            loop {
                match chars.get(*i)? {
                    '\\' => {
                        out.push(*chars.get(*i + 1)?);
                        *i += 2;
                    }
                    '"' => {
                        *i += 1;
                        break;
                    }
                    c => {
                        out.push(*c);
                        *i += 1;
                    }
                }
            }
            Some((out, true))
        } else {
            let start = *i;
            while *chars.get(*i)? != stop {
                *i += 1;
            }
            Some((chars[start..*i].iter().collect(), false))
        }
    };
    while i < chars.len() {
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        let word: String = chars[i..]
            .iter()
            .take_while(|c| c.is_ascii_alphabetic())
            .collect();
        let or = match word.to_ascii_uppercase().as_str() {
            "AND" => false,
            "OR" => true,
            _ => return None,
        };
        // Mixed AND and OR (grouped tests) aren't a rule's.
        if *any.get_or_insert(or) != or {
            return None;
        }
        i += word.len();
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        if chars.get(i) != Some(&'(') {
            return None;
        }
        i += 1;
        let (attribute, header) = field(&mut i, ',')?;
        if chars.get(i) != Some(&',') {
            return None;
        }
        i += 1;
        let (op, _) = field(&mut i, ',')?;
        if chars.get(i) != Some(&',') {
            return None;
        }
        i += 1;
        let (value, _) = field(&mut i, ')')?;
        while chars.get(i).is_some_and(|c| *c != ')') {
            i += 1;
        }
        if chars.get(i) != Some(&')') {
            return None;
        }
        i += 1;
        terms.push(Term {
            attribute: attribute.trim().to_owned(),
            header,
            op: op.trim().to_owned(),
            value,
        });
        if terms.len() > MAX_PARTS {
            return None;
        }
    }
    Some((terms, any.unwrap_or(false)))
}

/// A test as a rule's condition; `None` where Picacho has none like it.
fn condition_of(term: &Term) -> Option<Condition> {
    let (op, negate) = match term.op.to_ascii_lowercase().as_str() {
        "contains" => (RuleOp::Contains, false),
        "doesn't contain" => (RuleOp::Contains, true),
        "is" => (RuleOp::Is, false),
        "isn't" => (RuleOp::Is, true),
        "begins with" => (RuleOp::StartsWith, false),
        "ends with" => (RuleOp::EndsWith, false),
        "matches" => (RuleOp::Regex, false),
        "doesn't match" => (RuleOp::Regex, true),
        "is greater than" => (RuleOp::Over, false),
        "is less than" => (RuleOp::Under, false),
        _ => return None,
    };
    let attribute = term.attribute.to_ascii_lowercase();
    let value = term.value.trim().to_owned();
    let text_op = !matches!(op, RuleOp::Over | RuleOp::Under);
    let condition = |field: RuleField| Condition {
        field,
        op,
        value: value.clone(),
        negate,
        ..Condition::default()
    };
    let made = match attribute.as_str() {
        "subject" if text_op => condition(RuleField::Subject),
        "from" if text_op => condition(RuleField::From),
        // Picacho's recipients are To and Cc together: either alone is
        // its header, never matching more than the filter did.
        "to or cc" if text_op => condition(RuleField::To),
        "to" | "cc" if text_op => Condition {
            header: attribute.clone(),
            ..condition(RuleField::Header)
        },
        "body" if text_op => condition(RuleField::Body),
        "size" if !text_op && value.parse::<u64>().is_ok() => condition(RuleField::Size),
        "has attachment status" if matches!(op, RuleOp::Is) => {
            let has = matches!(
                value.to_ascii_lowercase().as_str(),
                "true" | "yes" | "has attachments"
            );
            Condition {
                field: RuleField::Attachment,
                negate: negate == has,
                ..Condition::default()
            }
        }
        "list-id" if text_op && term.header => condition(RuleField::List),
        // A header of its own: Thunderbird quotes its name.
        _ if text_op
            && term.header
            && !term.attribute.is_empty()
            && term
                .attribute
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-') =>
        {
            Condition {
                header: term.attribute.clone(),
                ..condition(RuleField::Header)
            }
        }
        _ => return None,
    };
    made.problem().is_none().then_some(made)
}

/// A folder URI's server (`user@host`, unescaped) and its path of names.
fn folder_of(uri: &str) -> Option<(String, Vec<String>)> {
    let (_, rest) = uri.split_once("://")?;
    let (server, path) = rest.split_once('/').unwrap_or((rest, ""));
    let decode = |s: &str| {
        percent_encoding::percent_decode_str(s)
            .decode_utf8_lossy()
            .into_owned()
    };
    let names: Vec<String> = path
        .split('/')
        .filter(|n| !n.is_empty())
        .map(|n| decode(n.strip_suffix(".sbd").unwrap_or(n)))
        .collect();
    Some((decode(server).to_ascii_lowercase(), names))
}

/// Whether `tag` can be a message keyword (an IMAP atom, RFC 3501 §9):
/// Thunderbird's tags' keys are.
fn keyword(tag: &str) -> bool {
    !tag.is_empty()
        && tag.len() <= 128
        && tag.chars().all(|c| {
            c.is_ascii_graphic() && !matches!(c, '(' | ')' | '{' | '%' | '*' | '"' | '\\' | ']')
        })
}

/// Whether a folder's path of names can name a server folder here: no
/// control characters, not too long.
fn folder_path(names: &[String]) -> bool {
    let len: usize = names.iter().map(|n| n.len() + 1).sum();
    len <= 1024
        && names
            .iter()
            .all(|n| !n.trim().is_empty() && !n.chars().any(char::is_control))
}

/// A filter's action as the rule's, for a filter of the server whose
/// folders' URIs start with `server` (`user@host`); `None` where Picacho
/// can't do it, `Some(None)` where there's nothing to do here (POP3's).
fn action_of(action: &str, value: &str, server: &str) -> Option<Option<RuleAction>> {
    let value = value.trim();
    let folder = |copy: bool| -> Option<Option<RuleAction>> {
        let (on, names) = folder_of(value)?;
        // Only into the account's own folders.
        if on != server || names.is_empty() || !folder_path(&names) {
            return None;
        }
        if !copy && names.len() == 1 {
            match standard_folder(&names[0]) {
                Some(Folder::Trash) => return Some(Some(RuleAction::Trash)),
                Some(Folder::Junk) => return Some(Some(RuleAction::Spam)),
                Some(Folder::Archive) => return Some(Some(RuleAction::Archive)),
                _ => {}
            }
        }
        let path = names.join("/");
        Some(Some(if copy {
            RuleAction::CopyTo(path)
        } else {
            RuleAction::MoveTo(path)
        }))
    };
    match action {
        "Move to folder" => folder(false),
        "Copy to folder" => folder(true),
        "Delete" => Some(Some(RuleAction::Trash)),
        "Mark read" => Some(Some(RuleAction::MarkRead)),
        "Mark flagged" => Some(Some(RuleAction::Star)),
        "AddTag" if keyword(value) => Some(Some(RuleAction::Label(value.to_owned()))),
        // Thunderbird 1's labels, now the tags `$label1`…`$label5`.
        "Label" => value
            .parse::<u8>()
            .ok()
            .filter(|n| (1..=5).contains(n))
            .map(|n| Some(RuleAction::Label(format!("$label{n}")))),
        "JunkScore" if value == "100" => Some(Some(RuleAction::Spam)),
        "Forward" if crate::manage::organize::rule_recipients(value).is_ok() => {
            Some(Some(RuleAction::Forward(value.to_owned())))
        }
        "Delete from Pop3 server" | "Leave on Pop3 server" | "Fetch body from Pop3Server" => {
            Some(None)
        }
        _ => None,
    }
}

/// The rules a filter file's filters make, for a server whose folders'
/// URIs start with `server` (`user@host`), and how many filters couldn't
/// be made rules.
fn rules_of(text: &str, server: &str) -> (Vec<Rule>, usize) {
    let mut rules = Vec::new();
    let mut left_out = 0;
    for f in parse_file(text) {
        let Some((terms, any)) = parse_condition(&f.condition) else {
            left_out += 1;
            continue;
        };
        // Every address (From, To, Cc): the sender's or the recipients',
        // where one test holding is enough (a filter of one test, or of
        // any); Bcc isn't among a message's headers here, so the rule
        // matches no more than the filter did.
        let alone = any || terms.len() == 1;
        let mut any = any;
        let mut expanded: Vec<Term> = Vec::new();
        for term in &terms {
            let every = matches!(
                term.attribute.to_ascii_lowercase().as_str(),
                "all addresses" | "from, to, cc, or bcc"
            );
            let positive = matches!(
                term.op.to_ascii_lowercase().as_str(),
                "contains" | "is" | "begins with" | "ends with" | "matches"
            );
            if every && alone && positive {
                for attribute in ["from", "to or cc"] {
                    expanded.push(Term {
                        attribute: attribute.into(),
                        header: false,
                        ..term.clone()
                    });
                }
                any = true;
            } else {
                expanded.push(term.clone());
            }
        }
        let terms = expanded;
        let conditions: Option<Vec<Condition>> = if terms.is_empty() {
            // ALL: every message (a pattern that matches anything).
            Some(vec![Condition {
                field: RuleField::Subject,
                op: RuleOp::Regex,
                value: "^".into(),
                ..Condition::default()
            }])
        } else {
            terms.iter().map(condition_of).collect()
        };
        let Some(conditions) = conditions else {
            left_out += 1;
            continue;
        };
        let mut actions = Vec::new();
        let mut stop = false;
        for (action, value) in &f.actions {
            if action == "Stop execution" {
                stop = true;
                continue;
            }
            // Nothing to do here (POP3's), or what rules can't do: left out.
            if let Some(Some(a)) = action_of(action, value, server) {
                // A rule moves a message once: the first move stands.
                if a.moves() && actions.iter().any(RuleAction::moves) {
                    continue;
                }
                if !actions.contains(&a) {
                    actions.push(a);
                }
            }
        }
        if actions.is_empty() {
            left_out += 1;
            continue;
        }
        let arriving = f.kind & INBOX != 0;
        let sent = f.kind & POST_OUTGOING != 0;
        let when = if !arriving && sent {
            RuleWhen::Sent
        } else {
            RuleWhen::Arriving
        };
        if when == RuleWhen::Sent {
            actions.retain(RuleAction::after_sending);
            if actions.is_empty() {
                left_out += 1;
                continue;
            }
        }
        rules.push(Rule {
            name: f.name.trim().to_owned(),
            conditions,
            any,
            actions,
            account: String::new(),
            // A filter run only by hand (or periodically) is offered
            // turned off: Apply Rules Now runs the rules that are on.
            enabled: f.enabled && (arriving || sent),
            stop,
            when,
        });
    }
    (rules, left_out)
}

/// The filters of a server's mail folder `dir`, as rules for `emails`
/// (the addresses of the accounts they're for), named `label`; `None`
/// where it has no filter file.
pub(super) fn read(
    dir: &Path,
    label: &str,
    server: &str,
    emails: Vec<String>,
) -> Option<FoundFilters> {
    let file = dir.join("msgFilterRules.dat");
    let meta = crate::sys::fs::symlink_metadata(&file).ok()?;
    if !meta.is_file() || meta.len() > MAX_FILE {
        return None;
    }
    let bytes = crate::sys::fs::read(&file).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let (rules, left_out) = rules_of(&text, &server.to_ascii_lowercase());
    if rules.is_empty() && left_out == 0 {
        return None;
    }
    Some(FoundFilters {
        name: label.to_owned(),
        emails,
        rules,
        left_out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"version="9"
logging="no"
name="Rust lists"
enabled="yes"
type="17"
action="Move to folder"
actionValue="imap://ana%40example.org@imap.example.org/Lists/rust"
action="Mark read"
condition="AND (from,contains,rust-lang.org) AND (subject,begins with,\"[rust, internals]\")"
name="Spam words"
enabled="no"
type="1"
action="Move to folder"
actionValue="imap://ana%40example.org@imap.example.org/Junk"
action="Stop execution"
condition="OR (subject,contains,viagra) OR (\"X-Spam-Flag\",is,YES)"
name="Old stuff"
enabled="yes"
type="17"
action="Delete"
condition="AND (age in days,is greater than,30)"
name="Big ones"
enabled="yes"
type="16"
action="AddTag"
actionValue="$label1"
action="Reply"
actionValue="mailbox-message://nobody@Local%20Folders/Templates#1"
condition="AND (size,is greater than,5000) AND (has attachment status,is,true)"
name="To Local Folders"
enabled="yes"
type="1"
action="Move to folder"
actionValue="mailbox://nobody@Local%20Folders/Saved"
condition="ALL"
name="Anyone from Pinal"
enabled="yes"
type="17"
action="Mark flagged"
condition="AND (all addresses,ends with,@pinal.example)"
name="Not all addresses"
enabled="yes"
type="17"
action="Mark flagged"
condition="AND (all addresses,doesn't contain,x) AND (subject,contains,y)"
name="Sent copies"
enabled="yes"
type="64"
action="Copy to folder"
actionValue="imap://ana%40example.org@imap.example.org/Sent%20Archive"
condition="AND (to,is,boss@example.org)"
"#;

    #[test]
    fn thunderbirds_filters_become_rules() {
        let (rules, left_out) = rules_of(FILE, "ana@example.org@imap.example.org");
        let names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Rust lists",
                "Spam words",
                "Big ones",
                "Anyone from Pinal",
                "Sent copies"
            ]
        );
        // An age test can't be made; moving to another account's folder
        // can't be done; every address not containing, with another test,
        // can't be said.
        assert_eq!(left_out, 3);
        let pinal = &rules[3];
        assert!(pinal.any);
        assert_eq!(
            pinal.conditions.iter().map(|c| c.field).collect::<Vec<_>>(),
            [RuleField::From, RuleField::To]
        );

        let rust = &rules[0];
        assert!(rust.enabled && !rust.any && !rust.stop);
        assert_eq!(rust.when, RuleWhen::Arriving);
        assert_eq!(rust.conditions.len(), 2);
        assert_eq!(rust.conditions[0].field, RuleField::From);
        assert_eq!(rust.conditions[1].op, RuleOp::StartsWith);
        assert_eq!(rust.conditions[1].value, "[rust, internals]");
        assert_eq!(
            rust.actions,
            [
                RuleAction::MoveTo("Lists/rust".into()),
                RuleAction::MarkRead
            ]
        );

        let spam = &rules[1];
        assert!(!spam.enabled && spam.any && spam.stop);
        assert_eq!(spam.actions, [RuleAction::Spam]);
        assert_eq!(spam.conditions[1].field, RuleField::Header);
        assert_eq!(spam.conditions[1].header, "X-Spam-Flag");

        let big = &rules[2];
        // Run by hand only in Thunderbird: offered off.
        assert!(!big.enabled);
        assert_eq!(big.conditions[0].field, RuleField::Size);
        assert_eq!(big.conditions[0].op, RuleOp::Over);
        assert_eq!(big.conditions[1].field, RuleField::Attachment);
        assert!(!big.conditions[1].negate);
        assert_eq!(big.actions, [RuleAction::Label("$label1".into())]);

        let sent = &rules[4];
        assert_eq!(sent.when, RuleWhen::Sent);
        assert_eq!(sent.conditions[0].field, RuleField::Header);
        assert_eq!(sent.conditions[0].header, "to");
        assert_eq!(sent.actions, [RuleAction::CopyTo("Sent Archive".into())]);
        assert!(
            rules
                .iter()
                .all(|r| r.conditions.iter().all(|c| c.problem().is_none()))
        );
    }

    #[test]
    fn conditions_are_read_carefully() {
        assert_eq!(parse_condition("ALL"), Some((Vec::new(), false)));
        assert!(parse_condition("AND (subject,contains,a) OR (from,is,b)").is_none());
        assert!(parse_condition("AND (subject,contains").is_none());
        assert!(parse_condition("NOT (subject,contains,a)").is_none());
        let (terms, any) = parse_condition(r#"OR (body,contains,"a \"quoted\" (word)")"#).unwrap();
        assert!(any);
        assert_eq!(terms[0].value, "a \"quoted\" (word)");
        assert!(keyword("$label1") && keyword("todo"));
        assert!(!keyword("two words") && !keyword("a)b") && !keyword(""));
        assert!(!folder_path(&["a\u{0}b".into()]));
        assert_eq!(
            action_of("AddTag", "bad tag", "x@y"),
            None,
            "a tag no server would take"
        );
        assert_eq!(
            folder_of("imap://a%40b.c@imap.b.c/INBOX/A%20B"),
            Some(("a@b.c@imap.b.c".into(), vec!["INBOX".into(), "A B".into()]))
        );
    }
}
