//! A filter that has the server tell another address of mail it matched:
//! Sieve's `notify` (`enotify`, RFC 5435) by mail (`mailto:`, RFC 5436).
//! The server writes the notification, marks it `Auto-Submitted` and guards
//! against loops; the message itself is kept as it would be.
use crate::sync::auth;
use anyhow::{Result, ensure};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use serde::{Deserialize, Serialize};

/// The longest subject written.
const MAX_TEXT: usize = 200;
/// What a mailto URI's local part keeps as it is (RFC 6068 §2).
const LOCAL: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b'+');

/// Whom a filter notifies.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub to: String,
    /// The notification's subject (`:message`); the message's own where
    /// empty (RFC 5436 §2.6).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}

/// One address: a mailto URI could name several, or headers of its own.
fn is_address(to: &str) -> bool {
    to.rsplit_once('@')
        .is_some_and(|(local, domain)| !local.is_empty() && !domain.is_empty())
        && !to
            .contains(|c: char| c.is_whitespace() || c.is_control() || matches!(c, ',' | '<' | '>'))
}

impl Notice {
    /// The `mailto:` URI notifying `to`.
    pub(super) fn method(&self) -> Result<String> {
        let to = self.to.trim();
        ensure!(is_address(to), t!("sync-sieve-enter-the-address-notified"));
        let (local, domain) = to.rsplit_once('@').unwrap_or_default();
        Ok(format!(
            "mailto:{}@{}",
            utf8_percent_encode(local, LOCAL),
            auth::a_labels(domain)
        ))
    }
    /// The subject as written: one line, none where empty.
    pub(super) fn subject(&self) -> Option<String> {
        let line: String = self
            .text
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(MAX_TEXT)
            .collect();
        let line = line.trim();
        (!line.is_empty()).then(|| line.to_owned())
    }
    /// The notice `method` and `text` make, where the URI names one address
    /// and nothing else.
    pub(super) fn read(method: &str, text: &str) -> Option<Self> {
        let rest = method
            .get(..7)
            .filter(|s| s.eq_ignore_ascii_case("mailto:"))
            .map(|_| &method[7..])
            .filter(|rest| !rest.contains(['?', ',']))?;
        let to = percent_decode_str(rest).decode_utf8().ok()?.into_owned();
        is_address(&to).then(|| Self {
            to,
            text: text.to_owned(),
        })
    }
}

/// Whether a server whose notification methods are `methods` (URI schemes;
/// `None` where it didn't say) notifies by mail.
pub(super) fn by_mail(methods: Option<&[String]>) -> bool {
    methods.is_none_or(|m| m.iter().any(|m| m.eq_ignore_ascii_case("mailto")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::sieve::{Act, Field, Filters, Rule, State, read_script, script};

    fn notifying(to: &str, text: &str) -> Filters {
        Filters {
            rules: vec![Rule {
                field: Field::From,
                value: "boss@example.com".into(),
                act: Act::Notify(Notice {
                    to: to.into(),
                    text: text.into(),
                }),
                ..Rule::default()
            }],
            ..Filters::default()
        }
    }

    #[test]
    fn filters_notify_by_mail() {
        let ext = ["enotify".to_owned()];
        for (to, text, line) in [
            (
                "0123456789@sms.example.net",
                "",
                "notify \"mailto:0123456789@sms.example.net\";",
            ),
            (
                "me+mail@example.org",
                "From the \"boss\"",
                "notify :message \"From the \\\"boss\\\"\" \"mailto:me+mail@example.org\";",
            ),
            (
                "a?b&c%@example.org",
                "",
                "notify \"mailto:a%3Fb%26c%25@example.org\";",
            ),
        ] {
            let filters = notifying(to, text);
            let written = script(&filters, &ext, &[]).unwrap();
            assert!(written.contains(line), "{written}");
            assert!(written.contains("require [\"enotify\"];"), "{written}");
            assert_eq!(read_script(&written), Some(filters.clone()));
            let read = crate::sync::sieve_parse::read(&written).unwrap();
            assert_eq!((read.filters.rules, read.left_out), (filters.rules, 0));
        }
        let international = script(&notifying("ana@bücher.example", ""), &ext, &[]).unwrap();
        assert!(
            international.contains("\"mailto:ana@xn--bcher-kva.example\""),
            "{international}"
        );
        assert!(script(&notifying("me@example.org", ""), &[], &[]).is_err());
        for bad in ["", "me", "a@x.example,b@x.example", "a b@x.example", "@x"] {
            assert!(script(&notifying(bad, ""), &ext, &[]).is_err(), "{bad:?}");
        }
    }

    /// Notifications that say more than a rule can, or go another way, are
    /// left as the script has them.
    #[test]
    fn other_notifications_arent_rules() {
        for action in [
            "notify \"xmpp:me@x.example\";",
            "notify \"mailto:a@x.example?to=b@x.example\";",
            "notify \"mailto:a@x.example,b@x.example\";",
            "notify :importance \"1\" \"mailto:a@x.example\";",
            "notify :from \"b@x.example\" \"mailto:a@x.example\";",
            "notify :message \"From ${1}\" \"mailto:a@x.example\";",
            "notify :method \"mailto\" :options \"a@x.example\";",
            "notify;",
        ] {
            let read = crate::sync::sieve_parse::read(&format!(
                "if header :contains \"from\" \"boss\" {{ {action} }}"
            ))
            .unwrap();
            assert!(read.filters.rules.is_empty(), "{action}");
            assert_eq!(read.left_out, 1, "{action}");
        }
    }

    #[test]
    fn servers_say_how_they_notify() {
        let state = |extension: &str, methods: Option<&[&str]>| State {
            extensions: vec![extension.into()],
            notify_methods: methods.map(|m| m.iter().map(|s| s.to_string()).collect()),
            ..State::default()
        };
        assert!(state("enotify", None).notifies_by_mail());
        assert!(state("enotify", Some(&["xmpp", "MAILTO"])).notifies_by_mail());
        assert!(!state("enotify", Some(&["xmpp"])).notifies_by_mail());
        assert!(!state("fileinto", None).notifies_by_mail());
    }
}
