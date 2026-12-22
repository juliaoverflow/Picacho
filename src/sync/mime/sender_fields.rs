//! What a message's sender says of it in Author (RFC 9057), SIO-Label (RFC
//! 7444) and Message-Context (RFC 3458), for a downloaded message and for
//! the listings of services that give headers apart.
use crate::manage::author;
use crate::manage::message_context::{self, MessageContext};
use crate::manage::model::Mail;
use crate::manage::security_label::{self, SecurityLabel};

/// The fields, by name: every listing that can ask for headers asks for
/// these.
#[cfg(test)]
pub(crate) const NAMES: [&str; 3] = [
    author::HEADER,
    security_label::HEADER,
    message_context::HEADER,
];
/// Exchange lists text properties cut to this many characters (MAPI's
/// table limit): one as long may lack its end, and waits for the message.
const MAX_LISTED_PROPERTY: usize = 255;

/// Sets them on `mail` from `values`, which gives a field's undecoded
/// values by name, topmost first. What a field doesn't say stays as it was:
/// a listing of a message downloaded before may give fewer.
pub(crate) fn set(mail: &mut Mail, values: &dyn Fn(&str) -> Vec<Vec<u8>>) {
    let authors = author::parse(&values(author::HEADER));
    if !authors.is_empty() {
        mail.set_authors(authors);
    }
    if let Some(label) = SecurityLabel::of_message(&values(security_label::HEADER)) {
        mail.set_security_label(Some(label));
    }
    let context = values(message_context::HEADER)
        .first()
        .map(|v| MessageContext::parse(&String::from_utf8_lossy(v)))
        .unwrap_or_default();
    if !context.is_none() {
        mail.set_context(context);
    }
}

/// `set`, from a message's own header section.
pub(crate) fn set_from(mail: &mut Mail, headers: &[mailparse::MailHeader]) {
    use mailparse::MailHeaderMap as _;
    set(mail, &|name| {
        headers
            .get_all_headers(name)
            .iter()
            .map(|h| h.get_value_raw().to_vec())
            .collect()
    });
}

/// `set`, from the named properties Exchange keeps headers in, as listed:
/// (header name, value).
pub(crate) fn set_listed(mail: &mut Mail, listed: &[(String, String)]) {
    set(mail, &|name| {
        listed
            .iter()
            .filter(|(n, v)| n.eq_ignore_ascii_case(name) && v.len() < MAX_LISTED_PROPERTY)
            .map(|(_, v)| v.clone().into_bytes())
            .collect()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::prelude::v1::test;

    const LABEL: &str = "marking=\"EXAMPLE CONFIDENTIAL\"; bgcolor=red";

    fn check(mail: &Mail) {
        assert_eq!(
            mail.security_label().map(|l| l.marking.as_str()),
            Some("EXAMPLE CONFIDENTIAL")
        );
        assert_eq!(mail.context(), MessageContext::Voice);
        assert_eq!(mail.authors()[0].full(), "Ana López <ana@example.org>");
    }

    /// JMAP gives them raw, folds and encoded words kept.
    #[test]
    fn jmap_listings_are_read() {
        let email: crate::sync::jmap::Email = serde_json::from_value(json!({
            "id": "m1",
            "header:Expires:asDate": "2025-12-03T17:22:57Z",
            "header:List-Id:asRaw": " Users\r\n <users.lists.example.net>",
            "header:Author:asRaw:all": [" =?utf-8?q?Ana_L=C3=B3pez?=\r\n <ana@example.org>"],
            "header:SIO-Label:asRaw:all": [" marking=\"EXAMPLE CONFIDENTIAL\";\r\n bgcolor=red"],
            "header:Message-Context:asRaw:all": [" voice-message"],
        }))
        .unwrap();
        let mut mail = Mail::default();
        email.set_sender_fields(&mut mail);
        check(&mail);
        assert_eq!(mail.expires(), 1_764_782_577);
        assert_eq!(mail.list_id(), "users.lists.example.net");
        // Asked for by name, and absent from most mail.
        let bare: crate::sync::jmap::Email =
            serde_json::from_value(json!({ "id": "m2", "header:Author:asRaw:all": [] })).unwrap();
        let mut mail = Mail::default();
        bare.set_sender_fields(&mut mail);
        assert!(!mail.has_sender_fields());
    }

    /// Microsoft Graph names them as properties of internet headers.
    #[test]
    fn graph_listings_are_read() {
        let named = |name: &str, value: &str| json!({ "id": format!("String {{00020386-0000-0000-c000-000000000046}} Name {name}"), "value": value });
        let m = crate::sync::graph::Message::from_json(&json!({
            "id": "m1",
            "singleValueExtendedProperties": [
                named("Author", "=?utf-8?q?Ana_L=C3=B3pez?= <ana@example.org>"),
                named("sio-label", LABEL),
                named("Message-Context", "voice-message"),
                { "id": "String {00020329-0000-0000-c000-000000000046} Name SIO-Label", "value": "marking=OTHER" },
                { "id": "Integer 0xe08", "value": "1234" },
            ],
        }));
        assert_eq!(m.size, 1234);
        let mut mail = Mail::default();
        set_listed(&mut mail, &m.headers);
        check(&mail);
    }

    /// A property as long as Exchange cuts them to may lack its end, where
    /// a label would read as another: it waits for the message itself.
    #[test]
    fn cut_properties_wait_for_the_message() {
        let cut = format!("marking=\"{}", "A".repeat(MAX_LISTED_PROPERTY - 9));
        let mut mail = Mail::default();
        set_listed(&mut mail, &[("SIO-Label".into(), cut)]);
        assert!(!mail.has_sender_fields());
        // Nor does a listing without them take away what the message said.
        set_listed(&mut mail, &[("SIO-Label".into(), LABEL.into())]);
        set_listed(&mut mail, &[]);
        assert!(mail.security_label().is_some());
    }
}
