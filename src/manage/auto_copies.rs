//! Automatic Cc and Bcc: addresses a sending address (an account's own, or
//! one of its `Identity`s) puts in each message written from it.
//!
//! They go into the composer's Cc and Bcc fields as the message is started
//! or its sender is chosen, where they can be seen and taken out like any
//! other recipient; nothing is added out of sight as it is sent. The draft
//! remembers which ones it put in (`Draft::auto_copies`), so choosing
//! another sender takes those out again (unless typed over or already there
//! before) and puts in the new sender's.
//!
//! Messages sent as an alias at a forwarding service get none: an alias
//! exists to keep the mailbox behind it out of sight, and a copy addressed
//! from the mailbox's settings could name it.

use super::model::{Account, Draft};
use serde::{Deserialize, Serialize};

/// The longest automatic Cc or Bcc setting, in bytes.
pub const MAX_LEN: usize = 4096;
/// The most addresses one automatic Cc or Bcc setting names.
pub const MAX_ADDRESSES: usize = 20;

/// The addresses a draft's sender put in Cc and Bcc by itself.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoCopies {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cc: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bcc: Vec<String>,
}
impl AutoCopies {
    pub fn is_empty(&self) -> bool {
        self.cc.is_empty() && self.bcc.is_empty()
    }
}

/// Why an automatic Cc or Bcc setting can't be kept.
#[derive(Debug, PartialEq, Eq)]
pub enum Invalid {
    TooLong,
    TooMany,
    /// Not an address, or a group, or a line break or other control
    /// character in it.
    NotAnAddress,
}

/// Checks an automatic Cc or Bcc setting: empty, or up to `MAX_ADDRESSES`
/// comma-separated addresses (each optionally with a name), no groups.
pub fn validate(list: &str) -> Result<(), Invalid> {
    if list.len() > MAX_LEN {
        return Err(Invalid::TooLong);
    }
    if list.chars().any(char::is_control) {
        return Err(Invalid::NotAnAddress);
    }
    let mut count = 0;
    for part in split(list) {
        if part.trim().is_empty() {
            continue;
        }
        let address = single_address(part).ok_or(Invalid::NotAnAddress)?;
        if address.parse::<lettre::Address>().is_err() {
            return Err(Invalid::NotAnAddress);
        }
        count += 1;
        if count > MAX_ADDRESSES {
            return Err(Invalid::TooMany);
        }
    }
    Ok(())
}

/// The automatic Cc and Bcc of the sender `d` is written as: the account's
/// other address it is sent as (`Draft::identity`), else the account's own;
/// none as an alias.
pub fn of_sender<'a>(account: Option<&'a Account>, d: &Draft) -> (&'a str, &'a str) {
    let Some(a) = account else {
        return ("", "");
    };
    if !d.send_as.trim().is_empty() {
        return ("", "");
    }
    if !d.identity.is_empty()
        && let Some(i) = a.identity(&d.identity)
    {
        return (&i.auto_cc, &i.auto_bcc);
    }
    (&a.auto_cc, &a.auto_bcc)
}

/// Puts the automatic Cc (`cc`) and Bcc (`bcc`) of `d`'s sender in its
/// fields, taking out those of the sender before that are still there.
/// An address already among the recipients isn't added again. Settings
/// that don't pass `validate` add nothing. Returns whether Cc or Bcc
/// changed.
pub fn apply(d: &mut Draft, cc: &str, bcc: &str) -> bool {
    let cc = entries(cc);
    let bcc = entries(bcc);
    let before = (d.cc.clone(), d.bcc.clone());
    let previous = std::mem::take(&mut d.auto_copies);
    // The previous sender's, unless this one puts the same in the same field.
    let gone = |previous: &[String], next: &[(String, String)]| -> Vec<String> {
        previous
            .iter()
            .filter(|p| !next.iter().any(|(a, _)| a.eq_ignore_ascii_case(p)))
            .cloned()
            .collect()
    };
    d.cc = remove(&d.cc, &gone(&previous.cc, &cc));
    d.bcc = remove(&d.bcc, &gone(&previous.bcc, &bcc));
    let mut present: Vec<String> = [&d.to, &d.cc, &d.bcc]
        .into_iter()
        .flat_map(|f| addresses(f))
        .collect();
    let mut next = AutoCopies::default();
    for (field, list, added, kept) in [
        (&mut d.cc, &cc, &mut next.cc, &previous.cc),
        (&mut d.bcc, &bcc, &mut next.bcc, &previous.bcc),
    ] {
        let mut new = vec![];
        for (address, entry) in list {
            let same = |a: &String| a.eq_ignore_ascii_case(address);
            if present.iter().any(same) {
                // Put in by the sender before and left in the same field: still
                // an automatic copy.
                if kept.iter().any(same) && addresses(field).iter().any(same) {
                    added.push(address.clone());
                }
                continue;
            }
            present.push(address.clone());
            added.push(address.clone());
            new.push(entry.as_str());
        }
        append(field, &new);
    }
    d.auto_copies = next;
    (d.cc.as_str(), d.bcc.as_str()) != (before.0.as_str(), before.1.as_str())
}

/// The addresses of a valid setting, each with its text as written
/// (`Name <address>`); none for an invalid one.
fn entries(list: &str) -> Vec<(String, String)> {
    if validate(list).is_err() {
        return vec![];
    }
    split(list)
        .filter_map(|part| {
            let part = part.trim();
            single_address(part).map(|a| (a, part.to_owned()))
        })
        .collect()
}

/// The addresses in a recipient field: the whole field read as a list,
/// else each of its comma-separated parts that reads as an address (while
/// it is being typed).
fn addresses(field: &str) -> Vec<String> {
    match crate::sync::smtp::recipients(field) {
        Ok(list) => list.into_iter().map(|(_, a)| a).collect(),
        Err(_) => split(field).filter_map(single_address).collect(),
    }
}

/// The address `part` names, when it names exactly one.
fn single_address(part: &str) -> Option<String> {
    let part = part.trim();
    if part.is_empty() || (part.contains([':', ';']) && !quoted_only(part)) {
        return None;
    }
    match crate::sync::smtp::recipients(part) {
        Ok(list) if list.len() == 1 => list.into_iter().next().map(|(_, a)| a),
        _ => None,
    }
}

/// Whether every `:` and `;` in `part` is inside a quoted name.
fn quoted_only(part: &str) -> bool {
    let mut quoted = false;
    let mut escaped = false;
    for c in part.chars() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            ':' | ';' if !quoted => return false,
            _ => {}
        }
    }
    true
}

/// `field` without the entries that are just one of `gone`'s addresses;
/// as it was when none are there.
fn remove(field: &str, gone: &[String]) -> String {
    if gone.is_empty() {
        return field.to_owned();
    }
    let parts: Vec<&str> = split(field).collect();
    let kept: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|p| {
            !single_address(p).is_some_and(|a| gone.iter().any(|g| g.eq_ignore_ascii_case(&a)))
        })
        .collect();
    if kept.len() == parts.len() {
        return field.to_owned();
    }
    kept.iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// `entries` at the end of `field`, comma-separated.
fn append(field: &mut String, entries: &[&str]) {
    if entries.is_empty() {
        return;
    }
    let base = field.trim().trim_end_matches(',').trim_end();
    *field = if base.is_empty() {
        entries.join(", ")
    } else {
        format!("{base}, {}", entries.join(", "))
    };
}

/// The comma-separated parts of a recipient field: commas inside quoted
/// names, angle brackets and comments don't separate.
fn split(field: &str) -> impl Iterator<Item = &str> {
    let mut parts = vec![];
    let (mut quoted, mut escaped, mut angle, mut comment) = (false, false, false, 0u32);
    let mut start = 0;
    for (i, c) in field.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' if quoted || comment > 0 => escaped = true,
            '"' if comment == 0 => quoted = !quoted,
            _ if quoted => {}
            '(' => comment = comment.saturating_add(1),
            ')' => comment = comment.saturating_sub(1),
            _ if comment > 0 => {}
            '<' => angle = true,
            '>' => angle = false,
            ',' if !angle => {
                parts.push(&field[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&field[start..]);
    parts.into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::model::{Identity, Provider};

    fn account() -> Account {
        let mut a = Account::new(Provider::Imap);
        a.email = "me@example.com".into();
        a.auto_bcc = "archive@example.com".into();
        a.identities = vec![Identity {
            id: "desk".into(),
            email: "desk@shop.example".into(),
            auto_cc: "\"Shop, Team\" <team@shop.example>".into(),
            auto_bcc: "crm@shop.example".into(),
            ..Default::default()
        }];
        a
    }

    #[test]
    fn settings_are_lists_of_plain_addresses_within_bounds() {
        assert_eq!(validate(""), Ok(()));
        assert_eq!(validate("  "), Ok(()));
        assert_eq!(validate("a@x.org, \"B, b\" <b@x.org>"), Ok(()));
        assert_eq!(validate("a@x.org,"), Ok(()));
        assert_eq!(validate("not an address"), Err(Invalid::NotAnAddress));
        assert_eq!(
            validate("a@x.org\r\nBcc: e@x.org"),
            Err(Invalid::NotAnAddress)
        );
        assert_eq!(
            validate("Team: a@x.org, b@x.org;"),
            Err(Invalid::NotAnAddress)
        );
        let many = (0..=MAX_ADDRESSES)
            .map(|i| format!("p{i}@x.org"))
            .collect::<Vec<_>>()
            .join(", ");
        assert_eq!(validate(&many), Err(Invalid::TooMany));
        assert_eq!(validate(&"a".repeat(MAX_LEN + 1)), Err(Invalid::TooLong));
    }

    #[test]
    fn each_sender_has_its_own_and_aliases_none() {
        let a = account();
        let mut d = Draft::default();
        assert_eq!(of_sender(Some(&a), &d), ("", "archive@example.com"));
        d.identity = "desk".into();
        assert_eq!(
            of_sender(Some(&a), &d),
            ("\"Shop, Team\" <team@shop.example>", "crm@shop.example")
        );
        d.send_as = "masked@alias.example".into();
        assert_eq!(of_sender(Some(&a), &d), ("", ""));
        assert_eq!(of_sender(None, &Draft::default()), ("", ""));
    }

    #[test]
    fn switching_senders_swaps_only_what_was_put_in() {
        let a = account();
        let mut d = Draft {
            to: "ana@example.com".into(),
            cc: "bo@example.com".into(),
            ..Default::default()
        };
        let (cc, bcc) = of_sender(Some(&a), &d);
        assert!(apply(&mut d, cc, bcc));
        assert_eq!(d.cc, "bo@example.com");
        assert_eq!(d.bcc, "archive@example.com");
        assert_eq!(d.auto_copies.bcc, vec!["archive@example.com".to_string()]);

        // As the shop's desk: its own in, the account's out.
        d.identity = "desk".into();
        d.cc.push_str(", carla@example.com");
        let (cc, bcc) = of_sender(Some(&a), &d);
        assert!(apply(&mut d, cc, bcc));
        assert_eq!(
            d.cc,
            "bo@example.com, carla@example.com, \"Shop, Team\" <team@shop.example>"
        );
        assert_eq!(d.bcc, "crm@shop.example");

        // Back again: what was typed stays.
        d.identity.clear();
        let (cc, bcc) = of_sender(Some(&a), &d);
        assert!(apply(&mut d, cc, bcc));
        assert_eq!(d.cc, "bo@example.com, carla@example.com");
        assert_eq!(d.bcc, "archive@example.com");
        assert!(!apply(&mut d, cc, bcc), "applying again changes nothing");
    }

    #[test]
    fn recipients_already_there_are_neither_doubled_nor_taken_out() {
        let a = account();
        let mut d = Draft {
            to: "Archive <ARCHIVE@example.com>".into(),
            ..Default::default()
        };
        let (cc, bcc) = of_sender(Some(&a), &d);
        assert!(!apply(&mut d, cc, bcc));
        assert!(d.bcc.is_empty() && d.auto_copies.is_empty());
        d.identity = "desk".into();
        let (cc, bcc) = of_sender(Some(&a), &d);
        apply(&mut d, cc, bcc);
        assert_eq!(d.to, "Archive <ARCHIVE@example.com>");
    }

    #[test]
    fn a_field_being_typed_is_kept_as_it_is() {
        let mut d = Draft {
            bcc: "half-typed@, ".into(),
            auto_copies: AutoCopies {
                bcc: vec!["old@example.com".into()],
                ..Default::default()
            },
            ..Default::default()
        };
        apply(&mut d, "", "new@example.com");
        assert_eq!(d.bcc, "half-typed@, new@example.com");
        assert_eq!(d.auto_copies.bcc, vec!["new@example.com".to_string()]);
    }

    #[test]
    fn invalid_settings_add_nothing() {
        let mut d = Draft::default();
        assert!(!apply(&mut d, "x@y.org\nBcc: z@y.org", "nope"));
        assert!(d.cc.is_empty() && d.bcc.is_empty());
    }

    #[test]
    fn splitting_respects_quotes_brackets_and_comments() {
        let parts: Vec<&str> = split("\"A, a\" <a@x.org>, b@x.org (B, b), <c,@x.org>").collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(
            remove("\"A, a\" <a@x.org>, b@x.org", &["A@X.ORG".into()]),
            "b@x.org"
        );
    }
}
