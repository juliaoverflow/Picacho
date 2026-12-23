//! KMail's message filters (`akonadi_mailfilter_agentrc`, a `[Filter #n]`
//! group each) as Picacho's rules (`organize::Rule`).
//!
//! A filter's tests are `field<L>`, `func<L>` and `contents<L>` for each
//! letter `L` from A (`rules` of them), joined by its `operator` (`and`,
//! `or`, or `all` for every message); its actions `action-name-<n>` and
//! `action-args-<n>`. Tests Picacho has are translated: From, To, Cc,
//! Subject, the recipients, the text, any header (by name), List-Id, size
//! and attachments, with their "not" forms. A filter with a test it can't
//! make (age, status, tags, address books, the whole message) isn't
//! imported, so no rule matches more than its filter did. Moving and
//! copying (into a folder named by Akonadi's collection id, found in its
//! database where it's SQLite), deleting, marking read, important or
//! spam, forwarding, redirecting and stopping are done; actions it can't
//! do are left out, and a filter left with none isn't imported.
//!
//! A filter is for the accounts it applies to: those it lists where it
//! names accounts, POP3 ones where it skips IMAP's, or all; one moving
//! into an account's folder for that account alone.
use super::*;
use crate::manage::organize::{Condition, Rule, RuleAction, RuleField, RuleOp, RuleWhen};

/// The most filters read.
const MAX_FILTERS: usize = 1_000;
/// The most tests and actions of one filter.
const MAX_PARTS: usize = 26;

/// A test as Picacho's condition; `None` where it can't be one.
fn condition_of(field: &str, func: &str, contents: &str) -> Option<Condition> {
    let func = func.trim().to_ascii_lowercase();
    match func.as_str() {
        "has-attachment" | "has-no-attachment" => {
            return Some(Condition {
                field: RuleField::Attachment,
                negate: func == "has-no-attachment",
                ..Condition::default()
            });
        }
        _ => {}
    }
    let value = contents.trim();
    if field == "<size>" {
        // Bytes, in whole kilobytes that match no more than the filter did.
        let bytes: u64 = value.parse().ok()?;
        let (op, kb) = match func.as_str() {
            "greater" => (RuleOp::Over, bytes.div_ceil(1024)),
            "greater-or-equal" => (RuleOp::Over, bytes.saturating_sub(1).div_ceil(1024)),
            "less" => (RuleOp::Under, bytes / 1024),
            "less-or-equal" => (RuleOp::Under, (bytes + 1) / 1024),
            _ => return None,
        };
        return Some(Condition {
            field: RuleField::Size,
            op,
            value: kb.to_string(),
            ..Condition::default()
        });
    }
    let (op, negate) = match func.as_str() {
        "contains" => (RuleOp::Contains, false),
        "contains-not" => (RuleOp::Contains, true),
        "equals" => (RuleOp::Is, false),
        "not-equal" => (RuleOp::Is, true),
        "regexp" => (RuleOp::Regex, false),
        "not-regexp" => (RuleOp::Regex, true),
        "start-with" => (RuleOp::StartsWith, false),
        "not-start-with" => (RuleOp::StartsWith, true),
        "end-with" => (RuleOp::EndsWith, false),
        "not-end-with" => (RuleOp::EndsWith, true),
        _ => return None,
    };
    if value.is_empty() {
        return None;
    }
    let (field, header) = match field.trim() {
        "From" => (RuleField::From, ""),
        "To" | "Cc" | "<recipients>" => (RuleField::To, ""),
        "Subject" => (RuleField::Subject, ""),
        "<body>" => (RuleField::Body, ""),
        "List-Id" => (RuleField::List, ""),
        f if f.starts_with('<') => return None,
        f if !f.is_empty() && f.chars().all(|c| c.is_ascii_graphic() && c != ':') => {
            (RuleField::Header, f)
        }
        _ => return None,
    };
    Some(Condition {
        field,
        op,
        value: value.to_owned(),
        header: header.to_owned(),
        negate,
    })
}

/// What an action does here, and the resource it's for (moves and copies,
/// by their collection); `None` where it can't be done.
fn action_of(
    name: &str,
    args: &str,
    collections: &HashMap<i64, (String, Vec<String>)>,
) -> Option<(RuleAction, Option<String>)> {
    let args = args.trim();
    match name.trim() {
        "transfer" | "copy" => {
            let id: i64 = args.parse().ok()?;
            let (resource, names) = collections.get(&id)?;
            if names.is_empty() {
                return None;
            }
            let path = names.join("/");
            let copy = name.trim() == "copy";
            let action = match (copy, standard_folder(names.last()?)) {
                (false, Some(Folder::Trash)) => RuleAction::Trash,
                (false, Some(Folder::Junk)) => RuleAction::Spam,
                (false, Some(Folder::Archive)) => RuleAction::Archive,
                (true, _) => RuleAction::CopyTo(path),
                (false, _) => RuleAction::MoveTo(path),
            };
            Some((action, Some(resource.clone())))
        }
        "delete" => Some((RuleAction::Trash, None)),
        "set status" => match args {
            "R" => Some((RuleAction::MarkRead, None)),
            "G" => Some((RuleAction::Star, None)),
            "P" => Some((RuleAction::Spam, None)),
            _ => None,
        },
        "forward" => {
            // Addresses, then the template's name after a tab.
            let to = args.split('\t').next().unwrap_or("").trim();
            to.contains('@')
                .then(|| (RuleAction::Forward(to.to_owned()), None))
        }
        "redirect" => args
            .contains('@')
            .then(|| (RuleAction::Redirect(args.to_owned()), None)),
        _ => None,
    }
}

/// A filter as a rule, with the resource it moves or copies into; `None`
/// where it can't be one.
fn rule_of(
    file: &super::keyfile::KeyFile,
    group: &str,
    collections: &HashMap<i64, (String, Vec<String>)>,
) -> Option<(Rule, Option<String>)> {
    let get = |k: &str| file.text(group, k);
    let operator = get("operator").to_ascii_lowercase();
    let count = (file.number(group, "rules").unwrap_or(0).max(0) as usize).min(MAX_PARTS);
    let mut conditions = Vec::new();
    if operator != "all" {
        for i in 0..count {
            let letter = (b'A' + i as u8) as char;
            conditions.push(condition_of(
                &get(&format!("field{letter}")),
                &get(&format!("func{letter}")),
                &get(&format!("contents{letter}")),
            )?);
        }
    }
    if conditions.is_empty() {
        conditions.push(Condition {
            field: RuleField::Subject,
            op: RuleOp::Regex,
            value: "^".into(),
            ..Condition::default()
        });
    }
    let mut actions: Vec<RuleAction> = Vec::new();
    let mut resource: Option<String> = None;
    let actions_count = (file.number(group, "actions").unwrap_or(0).max(0) as usize).min(MAX_PARTS);
    for i in 0..actions_count {
        let Some((action, for_resource)) = action_of(
            &get(&format!("action-name-{i}")),
            &get(&format!("action-args-{i}")),
            collections,
        ) else {
            continue;
        };
        if let Some(r) = for_resource {
            match &resource {
                Some(existing) if *existing != r => continue,
                _ => resource = Some(r),
            }
        }
        if action.moves() && actions.iter().any(RuleAction::moves) {
            continue;
        }
        if !actions.contains(&action) {
            actions.push(action);
        }
    }
    let apply = get("apply-on").to_ascii_lowercase();
    let arriving = apply.is_empty() || apply.contains("check-mail");
    let sent = apply.contains("sent-mail");
    let when = if !arriving && sent {
        RuleWhen::Sent
    } else {
        RuleWhen::Arriving
    };
    if when == RuleWhen::Sent {
        actions.retain(RuleAction::after_sending);
    }
    if actions.is_empty() {
        return None;
    }
    Some((
        Rule {
            name: get("name").trim().to_owned(),
            conditions,
            any: operator == "or",
            actions,
            account: String::new(),
            enabled: file.flag(group, "Enabled").unwrap_or(true) && (arriving || sent),
            stop: file.flag(group, "StopProcessingHere").unwrap_or(false),
            when,
        },
        resource,
    ))
}

/// The filters in the file at `path`, as rules for the accounts they apply
/// to (`emails`: each account resource's address, and whether it's IMAP),
/// their folders found in Akonadi's database `db`. `None` where there's no
/// file, or nothing in it.
pub(super) fn read(
    path: &Path,
    emails: &HashMap<String, (String, bool)>,
    db: Option<&Path>,
) -> Option<Vec<FoundFilters>> {
    let file = super::keyfile::KeyFile::read(path)?;
    let collections = db
        .and_then(|db| akonadi::collections(db).ok())
        .unwrap_or_default();
    let mut found: Vec<FoundFilters> = Vec::new();
    let mut left_out = 0;
    let addresses = |list: &mut dyn Iterator<Item = &(String, bool)>| -> Vec<String> {
        let mut out: Vec<String> = list.map(|(e, _)| e.clone()).collect();
        out.sort();
        out.dedup();
        out
    };
    let groups: Vec<String> = file
        .groups()
        .filter(|g| g.starts_with("Filter #"))
        .take(MAX_FILTERS)
        .map(str::to_owned)
        .collect();
    for group in groups {
        let Some((rule, resource)) = rule_of(&file, &group, &collections) else {
            left_out += 1;
            continue;
        };
        let targets: Vec<String> = match resource {
            Some(r) => match emails.get(&r) {
                Some((email, _)) => vec![email.clone()],
                None => {
                    left_out += 1;
                    continue;
                }
            },
            None => match file.number(&group, "Applicability").unwrap_or(0) {
                // All but IMAP's.
                1 => addresses(&mut emails.values().filter(|(_, imap)| !imap)),
                // Those it names.
                2 => {
                    let named = file.text(&group, "accounts-set");
                    let named: Vec<&str> = named.split(',').map(str::trim).collect();
                    addresses(
                        &mut emails
                            .iter()
                            .filter(|(r, _)| named.contains(&r.as_str()))
                            .map(|(_, v)| v),
                    )
                }
                _ => addresses(&mut emails.values()),
            },
        };
        match found.iter_mut().find(|f| f.emails == targets) {
            Some(f) => f.rules.push(rule),
            None => found.push(FoundFilters {
                name: if targets.len() == 1 {
                    targets[0].clone()
                } else {
                    "KMail".to_owned()
                },
                emails: targets,
                rules: vec![rule],
                left_out: 0,
            }),
        }
    }
    if found.is_empty() && left_out == 0 {
        return None;
    }
    match found.first_mut() {
        Some(first) => first.left_out = left_out,
        None => found.push(FoundFilters {
            name: "KMail".to_owned(),
            emails: Vec::new(),
            rules: Vec::new(),
            left_out,
        }),
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kmails_filters_become_rules() {
        let file = super::super::keyfile::KeyFile::parse(
            "[General]\nfilters=4\n\n\
             [Filter #0]\nname=Big\nEnabled=true\napply-on=check-mail,manual-filtering\noperator=or\nrules=2\nfieldA=<size>\nfuncA=greater\ncontentsA=1500\nfieldB=X-Spam\nfuncB=contains-not\ncontentsB=no\nactions=2\naction-name-0=set status\naction-args-0=G\naction-name-1=execute\naction-args-1=rm -rf\n\n\
             [Filter #1]\nname=Age\nrules=1\nfieldA=<age in days>\nfuncA=greater\ncontentsA=30\nactions=1\naction-name-0=delete\n\n\
             [Filter #2]\nname=By hand\napply-on=manual-filtering\noperator=all\nactions=1\naction-name-0=forward\naction-args-0=bo@example.org\ttemplate\n\n\
             [Filter #3]\nname=Pop only\nApplicability=1\nrules=1\nfieldA=<recipients>\nfuncA=equals\ncontentsA=me@example.org\nactions=1\naction-name-0=set status\naction-args-0=R\n",
        );
        let none = HashMap::new();
        let (big, _) = rule_of(&file, "Filter #0", &none).unwrap();
        assert!(big.any && big.enabled);
        assert_eq!(big.conditions[0].field, RuleField::Size);
        assert_eq!(
            big.conditions[0].value, "2",
            "no more than the filter matched"
        );
        assert_eq!(big.conditions[1].header, "X-Spam");
        assert!(big.conditions[1].negate);
        assert_eq!(big.actions, [RuleAction::Star]);
        assert!(rule_of(&file, "Filter #1", &none).is_none());
        let (by_hand, _) = rule_of(&file, "Filter #2", &none).unwrap();
        assert!(!by_hand.enabled);
        assert_eq!(
            by_hand.actions,
            [RuleAction::Forward("bo@example.org".into())]
        );
        assert_eq!(by_hand.conditions[0].op, RuleOp::Regex);

        let dir = crate::sys::temp_dir().join(format!("picacho-kmf-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("akonadi_mailfilter_agentrc");
        crate::sys::fs::write(
            &path,
            "[Filter #0]\nname=Pop only\nApplicability=1\nrules=1\nfieldA=Subject\nfuncA=contains\ncontentsA=x\nactions=1\naction-name-0=set status\naction-args-0=R\n\n[Filter #1]\nname=Every\nrules=1\nfieldA=Subject\nfuncA=contains\ncontentsA=y\nactions=1\naction-name-0=delete\n\n[Filter #2]\nname=Status\nrules=1\nfieldA=<status>\nfuncA=contains\ncontentsA=Unread\nactions=1\naction-name-0=delete\n",
        )
        .unwrap();
        let emails = HashMap::from([
            (
                "akonadi_imap_resource_0".to_owned(),
                ("ana@example.org".to_owned(), true),
            ),
            (
                "akonadi_pop3_resource_1".to_owned(),
                ("pop@example.org".to_owned(), false),
            ),
        ]);
        let found = read(&path, &emails, None).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].emails, ["pop@example.org"]);
        assert_eq!(found[0].left_out, 1);
        assert_eq!(found[1].emails, ["ana@example.org", "pop@example.org"]);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }
}
