//! A reaction's body (`Draft::reaction`, `manage::reactions`), one
//! multipart/alternative read three ways:
//!
//! - RFC 9078 §3: its first part, text/plain in UTF-8 with
//!   `Content-Disposition: reaction`, holds the emoji on one line;
//! - Gmail: its `text/vnd.google.email-reaction+json` part, between the
//!   text and the HTML as Gmail asks (some apps show the first part, some
//!   the last);
//! - any other app: the text or the HTML, the emoji alone.
use anyhow::{Result, ensure};
use lettre::message::header::{self, ContentType, Header, HeaderName, HeaderValue};
use lettre::message::{Message, MessageBuilder, MultiPart, SinglePart};

/// RFC 9078's `Content-Disposition: reaction`, which lettre's own
/// `ContentDisposition` doesn't take.
#[derive(Clone)]
struct ReactionDisposition;
impl Header for ReactionDisposition {
    fn name() -> HeaderName {
        HeaderName::new_from_ascii_str("Content-Disposition")
    }
    fn parse(s: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        if s.trim().eq_ignore_ascii_case("reaction") {
            Ok(Self)
        } else {
            Err("not a reaction".into())
        }
    }
    fn display(&self) -> HeaderValue {
        HeaderValue::new(Self::name(), "reaction".into())
    }
}

/// `builder` (its headers made) with the body reacting with `emoji`.
pub(super) fn message(builder: MessageBuilder, emoji: &str) -> Result<Message> {
    ensure!(
        crate::manage::reactions::is_emoji(emoji),
        t!("manage-reactions-not-an-emoji")
    );
    let kind = |value: &str| ContentType::parse(value).expect("a valid content type");
    let text = SinglePart::builder()
        .header(kind("text/plain; charset=utf-8"))
        .header(ReactionDisposition)
        .body(format!("{emoji}\r\n"));
    let json = serde_json::json!({ "emoji": emoji, "version": 1 }).to_string();
    let gmail = SinglePart::builder()
        .header(kind(&format!(
            "{}; charset=utf-8",
            crate::sync::mime::reaction::GMAIL_TYPE
        )))
        .body(json);
    let html = SinglePart::builder()
        .header(header::ContentType::TEXT_HTML)
        .body(format!(
            "<!DOCTYPE html><html><body><div dir=\"auto\" style=\"font-size:2em\">{emoji}</div></body></html>"
        ));
    Ok(builder.multipart(
        MultiPart::alternative()
            .singlepart(text)
            .singlepart(gmail)
            .singlepart(html),
    )?)
}

#[cfg(test)]
mod tests {
    use crate::manage::model::{Account, Draft, Folder, Provider};

    fn reacting(emoji: &str) -> Draft {
        Draft {
            to: "ana@example.com".into(),
            subject: "Re: Lunch".into(),
            reply_id: "<1@example.com>".into(),
            references: "<0@example.com> <1@example.com>".into(),
            reaction: emoji.into(),
            ..Draft::default()
        }
    }

    /// What's sent reads as a reaction both ways, here and wherever the
    /// message goes.
    #[test]
    fn a_reaction_carries_both_forms() {
        let mut a = Account::new(Provider::Imap);
        a.email = "me@example.com".into();
        let raw = crate::sync::smtp::build(&a, &reacting("👍"), false)
            .unwrap()
            .formatted()
            .unwrap();
        let text = String::from_utf8_lossy(&raw);
        assert!(text.contains("Content-Disposition: reaction"), "{text}");
        assert!(
            text.contains("text/vnd.google.email-reaction+json"),
            "{text}"
        );
        assert!(text.contains("In-Reply-To: <1@example.com>"), "{text}");
        let p = mailparse::parse_mail(&raw).unwrap();
        assert_eq!(p.ctype.mimetype, "multipart/alternative");
        let kinds: Vec<&str> = p
            .subparts
            .iter()
            .map(|s| s.ctype.mimetype.as_str())
            .collect();
        assert_eq!(
            kinds,
            [
                "text/plain",
                crate::sync::mime::reaction::GMAIL_TYPE,
                "text/html"
            ]
        );
        let json: serde_json::Value =
            serde_json::from_slice(&p.subparts[1].get_body_raw().unwrap()).unwrap();
        assert_eq!(json, serde_json::json!({ "emoji": "👍", "version": 1 }));
        let read =
            crate::sync::mime::parse_message(&raw, &a, "a:1", Folder::Inbox, "INBOX", 1).unwrap();
        let r = read.reaction().unwrap();
        assert_eq!(&*r.to, "<1@example.com>");
        assert_eq!(r.emoji.iter().map(|e| &**e).collect::<Vec<_>>(), ["👍"]);
        assert_eq!(read.body.as_deref().map(str::trim), Some("👍"));
    }

    #[test]
    fn only_an_emoji_goes_as_a_reaction() {
        let mut a = Account::new(Provider::Imap);
        a.email = "me@example.com".into();
        assert!(crate::sync::smtp::build(&a, &reacting("🎉"), false).is_ok());
        assert!(crate::sync::smtp::build(&a, &reacting("ok"), false).is_err());
        assert!(crate::sync::smtp::build(&a, &reacting("👍 👍"), false).is_err());
    }
}
