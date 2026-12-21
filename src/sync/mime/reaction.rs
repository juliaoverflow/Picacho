//! Reactions in a message's source (`manage::reactions`): RFC 9078's
//! `Content-Disposition: reaction` part and Gmail's
//! `text/vnd.google.email-reaction+json` part. Either makes the message a
//! reaction to the one message its In-Reply-To names; with both, their
//! emoji are taken together.
use crate::manage::reactions::{MOST_EMOJI, Reaction, bracketed, is_emoji};
use crate::manage::shared_str::SharedStr;
use mailparse::{DispositionType, ParsedMail};

/// Gmail's reaction part's type.
pub(crate) const GMAIL_TYPE: &str = "text/vnd.google.email-reaction+json";
/// The largest reaction part read: a line of emoji, or Gmail's JSON.
const MOST_PART_BYTES: usize = 4096;
/// How deep among multiparts Gmail's part is looked for: its own example
/// nests it in multipart/alternative inside multipart/related.
const MOST_DEPTH: usize = 4;
/// The most parts looked at for it.
const MOST_PARTS: usize = 64;

/// The reaction `p` is, where it is one: its In-Reply-To (`in_reply_to`)
/// names one message, and a reaction part holds at least one emoji.
pub(crate) fn find(p: &ParsedMail<'_>, in_reply_to: &str) -> Option<Reaction> {
    let to = single_id(in_reply_to)?;
    let mut emoji: Vec<SharedStr> = Vec::new();
    let mut add = |found: Vec<String>| {
        for e in found {
            if emoji.len() < MOST_EMOJI && !emoji.iter().any(|k| **k == *e) {
                emoji.push(e.into());
            }
        }
    };
    // RFC 9078 §4: the message's own body, or a part of its outermost
    // multipart.
    let outer: &[ParsedMail<'_>] = if p.ctype.mimetype.starts_with("multipart/") {
        &p.subparts
    } else {
        &[]
    };
    if let Some(part) = std::iter::once(p)
        .chain(outer)
        .find(|part| rfc9078_part(part))
    {
        add(utf8_body(part).map(|t| emoji_line(&t)).unwrap_or_default());
    }
    let mut looked = 0;
    if let Some(e) = gmail(p, 0, &mut looked) {
        add(vec![e]);
    }
    (!emoji.is_empty()).then(|| Reaction {
        to: to.into(),
        emoji: emoji.into(),
    })
}

/// The one Message-ID `in_reply_to` names (`<…>`); none where it names
/// none or several (Gmail asks for exactly one).
fn single_id(in_reply_to: &str) -> Option<String> {
    let mut ids =
        crate::manage::conversation::referenced(in_reply_to).filter(|id| id.contains('@'));
    let id = ids.next()?;
    ids.next().is_none().then(|| bracketed(id))
}

/// RFC 9078 §3: a text/plain part whose disposition is `reaction`.
fn rfc9078_part(part: &ParsedMail<'_>) -> bool {
    part.ctype.mimetype.eq_ignore_ascii_case("text/plain")
        && matches!(
            part.get_content_disposition().disposition,
            DispositionType::Extension(d) if d == "reaction"
        )
}

/// A part's decoded content as UTF-8, which both forms are in; none
/// past `MOST_PART_BYTES`.
fn utf8_body(part: &ParsedMail<'_>) -> Option<String> {
    let bytes = part.get_body_raw().ok()?;
    if bytes.len() > MOST_PART_BYTES {
        return None;
    }
    String::from_utf8(bytes).ok()
}

/// RFC 9078's part content: one line of emoji apart by spaces or tabs.
/// Anything not an emoji is left out on its own (§3's note); a second
/// line makes none of it a reaction.
fn emoji_line(text: &str) -> Vec<String> {
    let line = text.trim_matches(|c: char| c == ' ' || c == '\t' || c == '\r' || c == '\n');
    if line.contains(['\r', '\n']) {
        return Vec::new();
    }
    line.split([' ', '\t'])
        .filter(|e| is_emoji(e))
        .map(str::to_owned)
        .collect()
}

/// The emoji of Gmail's part, the first found: `{"emoji": "…",
/// "version": 1}`, the version the integer 1 and the emoji exactly one.
/// Never an attachment.
fn gmail(p: &ParsedMail<'_>, depth: usize, looked: &mut usize) -> Option<String> {
    *looked += 1;
    if *looked > MOST_PARTS {
        return None;
    }
    if p.ctype.mimetype.eq_ignore_ascii_case(GMAIL_TYPE) {
        if p.get_content_disposition().disposition == DispositionType::Attachment {
            return None;
        }
        let v: serde_json::Value = serde_json::from_str(&utf8_body(p)?).ok()?;
        if v["version"].as_u64() != Some(1) || !v["version"].is_u64() {
            return None;
        }
        return v["emoji"]
            .as_str()
            .filter(|e| is_emoji(e))
            .map(str::to_owned);
    }
    if depth >= MOST_DEPTH || !p.ctype.mimetype.starts_with("multipart/") {
        return None;
    }
    p.subparts.iter().find_map(|s| gmail(s, depth + 1, looked))
}

#[cfg(test)]
mod tests {
    use crate::manage::model::{Account, Folder, Provider};

    fn read(raw: &str) -> Option<crate::manage::reactions::Reaction> {
        let raw = raw.replace('\n', "\r\n");
        crate::sync::mime::parse_message(
            raw.as_bytes(),
            &Account::new(Provider::Imap),
            "a:1",
            Folder::Inbox,
            "INBOX",
            1,
        )
        .unwrap()
        .reaction()
        .cloned()
    }
    fn emoji(r: &crate::manage::reactions::Reaction) -> Vec<&str> {
        r.emoji.iter().map(|e| &**e).collect()
    }

    /// RFC 9078 §5.1's example, its In-Reply-To without angle brackets.
    #[test]
    fn rfc9078s_example_is_a_reaction() {
        let r = read(
            "To: author@example.com\nFrom: recipient@example.org\nMessage-ID: 56789@example.org\nIn-Reply-To: 12345@example.com\nSubject: Meeting\nMime-Version: 1.0 (1.0)\nContent-Type: text/plain; charset=utf-8\nContent-Disposition: reaction\n\n\u{1F44D}\n",
        )
        .unwrap();
        assert_eq!(&*r.to, "<12345@example.com>");
        assert_eq!(emoji(&r), ["👍"]);
    }

    #[test]
    fn rfc9078s_line_keeps_only_emoji() {
        let r = read(
            "From: a@example.org\nIn-Reply-To: <1@example.com>\nContent-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain; charset=utf-8\nContent-Disposition: reaction\n\n👍 nope\t🎉 👍\n--b\nContent-Type: text/plain\n\nSee you then.\n--b--\n",
        )
        .unwrap();
        assert_eq!(emoji(&r), ["👍", "🎉"]);
        // Two lines: not a reaction.
        assert!(
            read("From: a@example.org\nIn-Reply-To: <1@example.com>\nContent-Type: text/plain; charset=utf-8\nContent-Disposition: reaction\n\n👍\n🎉\n").is_none()
        );
        // Without the disposition: a reply that says 👍.
        assert!(
            read("From: a@example.org\nIn-Reply-To: <1@example.com>\nContent-Type: text/plain; charset=utf-8\n\n👍\n").is_none()
        );
    }

    /// Gmail's own examples (developers.google.com/workspace/gmail/reactions/examples).
    #[test]
    fn gmails_reactions_are_read() {
        let alternative = "From: test@google.com\nMessage-ID: <884457408.1.1697791227669@mail.google.com>\nSubject: subject\nMIME-Version: 1.0\nIn-Reply-To: <2938749223.1.39847234@mail.google.com>\nContent-Type: multipart/alternative; boundary=\"----=_Part_0_2012232625.1697791227635\"\n\n------=_Part_0_2012232625.1697791227635\nContent-Type: text/plain; charset=us-ascii\nContent-Transfer-Encoding: 7bit\n\nText body content\n------=_Part_0_2012232625.1697791227635\nContent-Type: text/vnd.google.email-reaction+json; charset=UTF-8\nContent-Transfer-Encoding: quoted-printable\n\n{\"emoji\":\"=F0=9F=99=83\",\"version\":1}\n------=_Part_0_2012232625.1697791227635\nContent-Type: text/html; charset=UTF-8\nContent-Transfer-Encoding: quoted-printable\n\n<h1>HTML body content</h1>\n------=_Part_0_2012232625.1697791227635--\n";
        let r = read(alternative).unwrap();
        assert_eq!(&*r.to, "<2938749223.1.39847234@mail.google.com>");
        assert_eq!(emoji(&r), ["🙃"]);
        let single = "From: test+no-reply@google.com\nIn-Reply-To: <2938749223.1.39847234@mail.google.com>\nContent-Type: text/vnd.google.email-reaction+json\nContent-Transfer-Encoding: base64\n\newogICJlbW9qaSI6ICLwn46JIiwKICAidmVyc2lvbiI6IDEKfQ==\n";
        assert_eq!(emoji(&read(single).unwrap()), ["🎉"]);
        let related = "From: test@google.com\nIn-Reply-To: <2938749223.1.39847234@mail.google.com>\nContent-Type: multipart/related; boundary=\"r\"\n\n--r\nContent-Type: multipart/alternative; boundary=\"a\"\n\n--a\nContent-Type: text/plain; charset=us-ascii\n\nText body content\n--a\nContent-Type: text/vnd.google.email-reaction+json\nContent-Transfer-Encoding: base64\n\newogICJlbW9qaSI6ICLwn46JIiwKICAidmVyc2lvbiI6IDEKfQ==\n--a--\n--r\nContent-Type: image/png\nContent-Disposition: attachment; filename=\"1x1.png\"\nContent-Transfer-Encoding: base64\n\niVBORw0KGgo=\n--r--\n";
        assert_eq!(emoji(&read(related).unwrap()), ["🎉"]);
    }

    #[test]
    fn gmails_invalid_reactions_are_not() {
        let with = |json: &str, in_reply_to: &str| {
            read(&format!(
                "From: test@google.com\nIn-Reply-To: {in_reply_to}\nContent-Type: text/vnd.google.email-reaction+json; charset=\"UTF-8\"\n\n{json}\n"
            ))
        };
        let one = "<2938749223.1.39847234@mail.google.com>";
        assert!(with(r#"{"emoji":"🙃","version":1}"#, one).is_some());
        for bad in [
            r#"{"emoji":"🙃","version":1"#,
            r#"{"emoji":"🙃","version":1,}"#,
            r#"{"emoji":"🙃"}"#,
            r#"{"emoji":"🙃","version":2}"#,
            r#"{"emoji":"🙃","version":"1"}"#,
            r#"{"emoji":"🙃","version":1.0}"#,
            r#"{"emoji":"","version":1}"#,
            r#"{"emoji":"A","version":1}"#,
            r#"{"emoji":"👩🏼‍‍👨🏾","version":1}"#,
        ] {
            assert!(with(bad, one).is_none(), "{bad}");
        }
        // In-Reply-To must name one message.
        assert!(with(r#"{"emoji":"🙃","version":1}"#, "").is_none());
        assert!(with(r#"{"emoji":"🙃","version":1}"#, "<a@x> <b@x>").is_none());
        // Never an attachment.
        assert!(
            read("From: a@example.org\nIn-Reply-To: <1@x>\nContent-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain\n\nhi\n--b\nContent-Type: text/vnd.google.email-reaction+json\nContent-Disposition: attachment; filename=r.json\n\n{\"emoji\":\"🙃\",\"version\":1}\n--b--\n").is_none()
        );
    }
}
