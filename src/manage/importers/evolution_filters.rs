//! Evolution's message filters (`~/.config/evolution/mail/filters.xml`) as
//! Picacho's rules (`organize::Rule`).
//!
//! Each `<rule>` has a title, whether it's on, when it runs (`source`:
//! incoming mail, outgoing mail, or by hand), whether all or any of its
//! tests must hold (`grouping`), its tests (`<partset>`) and what it does
//! (`<actionset>`), each a `<part name=…>` with `<value>`s. Tests Picacho
//! has are translated: the sender, recipients, subject, any header, the
//! text, size, attachments and mailing list; with their "not" forms. A
//! rule with a test it can't make (dates, status, labels, scores, regular
//! expressions on the source, programs, junk tests) isn't imported, so no
//! rule matches more than its filter did. Moving and copying into an
//! account's folder (`folder://<account>/<path>`), deleting, marking read,
//! starred or junk, labels, forwarding and stopping are done; a rule that
//! moves into an account's folder is that account's, the others every
//! account's. Actions it can't do (colors, scores, sounds, programs,
//! moves into folders on this computer) are left out of the rule, and a
//! rule left with none isn't imported.
use super::*;
use crate::manage::organize::{Condition, Rule, RuleAction, RuleField, RuleOp, RuleWhen};
use roxmltree::Node;

/// The largest filters file read.
const MAX_FILE: u64 = 4 * 1024 * 1024;
/// The most rules read.
const MAX_RULES: usize = 1_000;
/// The most tests and actions of one rule.
const MAX_PARTS: usize = 64;

/// A part's values by name: an option's value, strings, an integer, a
/// folder's URI, addresses.
#[derive(Debug, Default)]
struct Part {
    name: String,
    values: Vec<(String, Vec<String>)>,
}

impl Part {
    fn of(node: Node<'_, '_>) -> Self {
        let mut values = Vec::new();
        for v in node.children().filter(|n| n.has_tag_name("value")) {
            let name = v.attribute("name").unwrap_or("").to_owned();
            let mut found: Vec<String> = Vec::new();
            for attr in ["value", "integer"] {
                if let Some(x) = v.attribute(attr) {
                    found.push(x.to_owned());
                }
            }
            for child in v.children().filter(Node::is_element) {
                match child.tag_name().name() {
                    "folder" => found.extend(child.attribute("uri").map(str::to_owned)),
                    _ => found.push(child.text().unwrap_or("").to_owned()),
                }
            }
            values.push((name, found));
        }
        Self {
            name: node.attribute("name").unwrap_or("").to_owned(),
            values,
        }
    }
    /// The first value named `name`.
    fn one(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|(_, v)| v.first())
            .map(String::as_str)
    }
    /// Every value named `name`.
    fn all(&self, name: &str) -> Vec<&str> {
        self.values
            .iter()
            .filter(|(n, _)| n == name)
            .flat_map(|(_, v)| v.iter().map(String::as_str))
            .collect()
    }
}

/// A text test's operator: Picacho's, and whether it's the "not" form.
fn op_of(option: &str) -> Option<(RuleOp, bool)> {
    let option = option.trim().to_ascii_lowercase();
    let (negate, rest) = match option
        .strip_prefix("not ")
        .or_else(|| option.strip_prefix("does not "))
    {
        Some(rest) => (true, rest.trim()),
        None => (false, option.as_str()),
    };
    let op = match rest {
        "contains" | "contain" | "has words" | "have words" => RuleOp::Contains,
        "is" => RuleOp::Is,
        "starts with" | "start with" => RuleOp::StartsWith,
        "ends with" | "end with" => RuleOp::EndsWith,
        "matches regex" | "match regex" | "regex" => RuleOp::Regex,
        _ => {
            return match option.as_str() {
                "is not" => Some((RuleOp::Is, true)),
                _ => None,
            };
        }
    };
    Some((op, negate))
}

/// The conditions a test makes (several where it names several strings,
/// any of which holds); `None` where it can't be made.
fn conditions_of(part: &Part) -> Option<Vec<Condition>> {
    let text =
        |field: RuleField, kind: &str, value: &str, header: &str| -> Option<Vec<Condition>> {
            let (op, negate) = op_of(part.one(kind)?)?;
            let values: Vec<&str> = part
                .all(value)
                .into_iter()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .collect();
            if values.is_empty() || values.len() > MAX_PARTS {
                return None;
            }
            Some(
                values
                    .into_iter()
                    .map(|v| Condition {
                        field,
                        op,
                        value: v.to_owned(),
                        header: header.to_owned(),
                        negate,
                    })
                    .collect(),
            )
        };
    match part.name.as_str() {
        "sender" => text(RuleField::From, "sender-type", "sender", ""),
        // To and Cc (Bcc isn't among a message's headers here).
        "to" | "cc" => text(RuleField::To, "recipient-type", "recipient", ""),
        "subject" => text(RuleField::Subject, "subject-type", "subject", ""),
        "header" => {
            let name = part.one("header-field")?.trim().to_owned();
            if name.is_empty() || !name.chars().all(|c| c.is_ascii_graphic() && c != ':') {
                return None;
            }
            if name.eq_ignore_ascii_case("list-id") {
                return text(RuleField::List, "header-type", "word", "");
            }
            text(RuleField::Header, "header-type", "word", &name)
        }
        "body" => text(RuleField::Body, "body-type", "word", ""),
        "mlist" => text(RuleField::List, "mlist-type", "mlist", ""),
        "size" => {
            let op = match part.one("size-type")?.trim() {
                "greater-than" => RuleOp::Over,
                "less-than" => RuleOp::Under,
                _ => return None,
            };
            let kb: u64 = part.one("versus")?.trim().parse().ok()?;
            Some(vec![Condition {
                field: RuleField::Size,
                op,
                value: kb.to_string(),
                ..Condition::default()
            }])
        }
        "attachments" => {
            let negate = match part.one("match-type")?.trim() {
                "exist" => false,
                "not exist" => true,
                _ => return None,
            };
            Some(vec![Condition {
                field: RuleField::Attachment,
                negate,
                ..Condition::default()
            }])
        }
        _ => None,
    }
}

/// A folder's URI as the account's UID and the folder's path (`/` between
/// names); `None` for folders on this computer and other kinds.
fn folder_of(uri: &str) -> Option<(String, String)> {
    let rest = uri.strip_prefix("folder://")?;
    let (account, path) = rest.split_once('/')?;
    if account.is_empty() || account == "local" || account == "vfolder" {
        return None;
    }
    let path = percent_encoding::percent_decode_str(path)
        .decode_utf8_lossy()
        .trim_matches('/')
        .to_owned();
    (!path.is_empty()).then(|| (account.to_owned(), path))
}

/// What an action does here, and the account it's for (moves and copies);
/// `None` where it can't be done.
fn action_of(part: &Part) -> Option<(RuleAction, Option<String>)> {
    match part.name.as_str() {
        "move-to-folder" | "copy-to-folder" => {
            let (account, path) = folder_of(part.one("folder")?)?;
            let leaf = path.rsplit('/').next().unwrap_or(&path);
            let copy = part.name == "copy-to-folder";
            let action = match (copy, standard_folder(leaf)) {
                (false, Some(Folder::Trash)) => RuleAction::Trash,
                (false, Some(Folder::Junk)) => RuleAction::Spam,
                (false, Some(Folder::Archive)) => RuleAction::Archive,
                (true, _) => RuleAction::CopyTo(path),
                (false, _) => RuleAction::MoveTo(path),
            };
            Some((action, Some(account)))
        }
        "delete" => Some((RuleAction::Trash, None)),
        "junk" => Some((RuleAction::Spam, None)),
        "set-status" => match part.one("flag")?.trim() {
            "Seen" => Some((RuleAction::MarkRead, None)),
            "Flagged" => Some((RuleAction::Star, None)),
            "Junk" => Some((RuleAction::Spam, None)),
            "Deleted" => Some((RuleAction::Trash, None)),
            _ => None,
        },
        "set-label" => {
            let label = part.one("label")?.trim();
            (!label.is_empty() && !label.contains(char::is_whitespace))
                .then(|| (RuleAction::Label(label.to_owned()), None))
        }
        "forward" => {
            let to = part.all("address").join(", ");
            to.contains('@').then_some((RuleAction::Forward(to), None))
        }
        _ => None,
    }
}

/// The rules of a filters file's text, each with the account (UID) it's
/// for, where it moves or copies into one; and how many filters couldn't
/// be rules.
fn rules_of(text: &str) -> (Vec<(Rule, Option<String>)>, usize) {
    let mut out = Vec::new();
    let mut left_out = 0;
    let Ok(doc) = roxmltree::Document::parse_with_options(
        text,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 1_000_000,
            ..Default::default()
        },
    ) else {
        return (out, 0);
    };
    for rule in doc
        .descendants()
        .filter(|n| n.has_tag_name("rule"))
        .take(MAX_RULES)
    {
        let title = rule
            .children()
            .find(|n| n.has_tag_name("title"))
            .and_then(|n| n.text())
            .unwrap_or("")
            .trim()
            .to_owned();
        let enabled = rule.attribute("enabled") != Some("false");
        let any = rule.attribute("grouping") == Some("any");
        let (when, on) = match rule.attribute("source").unwrap_or("incoming") {
            "incoming" => (RuleWhen::Arriving, enabled),
            "outgoing" => (RuleWhen::Sent, enabled),
            // Run by hand: offered turned off.
            "demand" => (RuleWhen::Arriving, false),
            _ => {
                left_out += 1;
                continue;
            }
        };
        let parts = |set: &str| -> Vec<Part> {
            rule.children()
                .filter(|n| n.has_tag_name(set))
                .flat_map(|s| s.children().filter(|n| n.has_tag_name("part")))
                .take(MAX_PARTS)
                .map(Part::of)
                .collect()
        };
        let tests = parts("partset");
        let mut conditions: Vec<Condition> = Vec::new();
        let mut any = any;
        let mut ok = true;
        for test in &tests {
            match conditions_of(test) {
                // Several strings in one test: any of them. Only kept where
                // any test holding is enough already, or it's the only one.
                Some(made) if made.len() > 1 && !any && tests.len() > 1 => {
                    ok = false;
                    break;
                }
                Some(made) => {
                    if made.len() > 1 {
                        any = true;
                    }
                    conditions.extend(made);
                }
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            left_out += 1;
            continue;
        }
        if conditions.is_empty() {
            // Every message.
            conditions.push(Condition {
                field: RuleField::Subject,
                op: RuleOp::Regex,
                value: "^".into(),
                ..Condition::default()
            });
        }
        let mut actions: Vec<RuleAction> = Vec::new();
        let mut account: Option<String> = None;
        let mut stop = false;
        for part in parts("actionset") {
            if part.name == "stop" {
                stop = true;
                continue;
            }
            let Some((action, for_account)) = action_of(&part) else {
                continue;
            };
            if let Some(uid) = for_account {
                match &account {
                    // Into another account's folder: can't be done here.
                    Some(a) if *a != uid => continue,
                    _ => account = Some(uid),
                }
            }
            if action.moves() && actions.iter().any(RuleAction::moves) {
                continue;
            }
            if !actions.contains(&action) {
                actions.push(action);
            }
        }
        if when == RuleWhen::Sent {
            actions.retain(RuleAction::after_sending);
        }
        if actions.is_empty() {
            left_out += 1;
            continue;
        }
        out.push((
            Rule {
                name: title,
                conditions,
                any,
                actions,
                account: String::new(),
                enabled: on,
                stop,
                when,
            },
            account,
        ));
    }
    (out, left_out)
}

/// The filters in the file at `path`, as rules: those moving into an
/// account's folders for that account (by its address in `emails`, the
/// accounts' by UID), the rest for every account. `None` where there's no
/// file, or nothing in it.
pub(super) fn read(path: &Path, emails: &HashMap<String, String>) -> Option<Vec<FoundFilters>> {
    let meta = crate::sys::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FILE {
        return None;
    }
    let bytes = crate::sys::fs::read(path).ok()?;
    let (rules, mut left_out) = rules_of(&String::from_utf8_lossy(&bytes));
    if rules.is_empty() && left_out == 0 {
        return None;
    }
    let mut every: Vec<String> = emails.values().cloned().collect();
    every.sort();
    every.dedup();
    let mut found: Vec<FoundFilters> = Vec::new();
    let mut general = FoundFilters {
        name: "Evolution".to_owned(),
        emails: every,
        rules: Vec::new(),
        left_out: 0,
    };
    for (rule, account) in rules {
        match account {
            None => general.rules.push(rule),
            Some(uid) => match emails.get(&uid) {
                Some(email) => match found.iter_mut().find(|f| f.emails == [email.clone()]) {
                    Some(f) => f.rules.push(rule),
                    None => found.push(FoundFilters {
                        name: email.clone(),
                        emails: vec![email.clone()],
                        rules: vec![rule],
                        left_out: 0,
                    }),
                },
                // An account that isn't there any more.
                None => left_out += 1,
            },
        }
    }
    general.left_out = left_out;
    if !general.rules.is_empty() || general.left_out > 0 || found.is_empty() {
        found.insert(0, general);
    } else if let Some(first) = found.first_mut() {
        first.left_out += left_out;
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILTERS: &str = r#"<?xml version="1.0"?>
<filteroptions>
  <ruleset>
    <rule enabled="true" grouping="all" threading="none" source="incoming">
      <title>Lists</title>
      <partset>
        <part name="sender">
          <value name="sender-type" type="option" value="contains"/>
          <value name="sender" type="string"><string>rust-lang.org</string></value>
        </part>
        <part name="size">
          <value name="size-type" type="option" value="greater-than"/>
          <value name="versus" type="integer" integer="100"/>
        </part>
      </partset>
      <actionset>
        <part name="move-to-folder"><value name="folder" type="folder"><folder uri="folder://acc1/INBOX/Lists%20Rust"/></value></part>
        <part name="set-status"><value name="flag" type="option" value="Seen"/></part>
        <part name="move-to-folder"><value name="folder" type="folder"><folder uri="folder://acc2/Other"/></value></part>
        <part name="stop"/>
      </actionset>
    </rule>
    <rule enabled="false" grouping="any" source="incoming">
      <title>Spammy</title>
      <partset>
        <part name="subject">
          <value name="subject-type" type="option" value="does not contain"/>
          <value name="subject" type="string"><string>invoice</string></value>
        </part>
        <part name="header">
          <value name="header-field" type="string"><string>X-Spam</string></value>
          <value name="header-type" type="option" value="is"/>
          <value name="word" type="string"><string>yes</string></value>
        </part>
      </partset>
      <actionset><part name="set-status"><value name="flag" type="option" value="Junk"/></part></actionset>
    </rule>
    <rule enabled="true" source="incoming">
      <title>Old</title>
      <partset><part name="recv-date"><value name="recv-date-type" type="option" value="is-before"/></part></partset>
      <actionset><part name="delete"/></actionset>
    </rule>
    <rule enabled="true" source="incoming">
      <title>Colors only</title>
      <partset/>
      <actionset><part name="set-color"/></actionset>
    </rule>
    <rule enabled="true" source="incoming">
      <title>Local</title>
      <partset/>
      <actionset><part name="move-to-folder"><value name="folder" type="folder"><folder uri="folder://local/Inbox"/></value></part></actionset>
    </rule>
  </ruleset>
</filteroptions>"#;

    #[test]
    fn evolutions_filters_become_rules() {
        let (rules, left_out) = rules_of(FILTERS);
        assert_eq!(left_out, 3, "a date test, nothing to do, a local folder");
        assert_eq!(rules.len(), 2);
        let (lists, account) = &rules[0];
        assert_eq!(account.as_deref(), Some("acc1"));
        assert_eq!(lists.name, "Lists");
        assert_eq!(lists.conditions[0].field, RuleField::From);
        assert_eq!(lists.conditions[1].field, RuleField::Size);
        assert_eq!(lists.conditions[1].op, RuleOp::Over);
        assert_eq!(
            lists.actions,
            [
                RuleAction::MoveTo("INBOX/Lists Rust".into()),
                RuleAction::MarkRead
            ]
        );
        assert!(lists.stop && lists.enabled && !lists.any);
        let (spam, account) = &rules[1];
        assert!(account.is_none());
        assert!(spam.any && !spam.enabled);
        assert!(spam.conditions[0].negate);
        assert_eq!(spam.conditions[1].header, "X-Spam");
        assert_eq!(spam.actions, [RuleAction::Spam]);

        let dir = crate::sys::temp_dir().join(format!("picacho-evof-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("filters.xml");
        crate::sys::fs::write(&file, FILTERS).unwrap();
        let emails = HashMap::from([("acc1".to_owned(), "ana@example.org".to_owned())]);
        let found = read(&file, &emails).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].emails, ["ana@example.org"], "every account's");
        assert_eq!(found[0].rules.len(), 1);
        assert_eq!(found[0].left_out, 3);
        assert_eq!(found[1].name, "ana@example.org");
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn operators_are_read() {
        assert_eq!(op_of("contains"), Some((RuleOp::Contains, false)));
        assert_eq!(op_of("not contains"), Some((RuleOp::Contains, true)));
        assert_eq!(op_of("is not"), Some((RuleOp::Is, true)));
        assert_eq!(op_of("not starts with"), Some((RuleOp::StartsWith, true)));
        assert_eq!(op_of("matches soundex"), None);
        assert_eq!(
            folder_of("folder://acc/a%2Fb/c"),
            Some(("acc".into(), "a/b/c".into()))
        );
        assert_eq!(folder_of("folder://local/Inbox"), None);
    }
}
