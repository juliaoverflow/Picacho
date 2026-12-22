//! Problem details for HTTP APIs (RFC 9457, which replaced RFC 7807): the
//! JSON object (`application/problem+json`) or XML document
//! (`application/problem+xml`, Appendix B) a server explains a refusal
//! with. JMAP's request errors are these (RFC 8620 §3.6.1); other APIs
//! answer with them now and then.
//!
//! Read as §3.1 says: a member of the wrong type is ignored, as if absent;
//! `type` is `about:blank` when absent, and relative URIs in `type` and
//! `instance` are resolved against the address asked. Extension members
//! aren't read here: the caller reads those it knows from the JSON. The
//! HTTP status, not `status`, decides what's done (§5: an intermediary may
//! have changed either). Nothing is ever fetched from `type` (§3.1.1).

/// The type of a problem with no more to it than its HTTP status (§4.2.1).
pub const BLANK: &str = "about:blank";
/// The XML format's namespace (Appendix B).
const XML_NAMESPACE: &str = "urn:ietf:rfc:7807";
/// The largest answer read as problem details.
const MOST_BYTES: usize = 64 * 1024;
/// The most characters kept of each text member: these are shown.
const MOST_CHARS: usize = 500;

/// A server's problem details.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Problem {
    /// The problem type's URI (`type`), resolved; `BLANK` when absent.
    pub kind: String,
    /// A short summary of the problem type (`title`).
    pub title: Option<String>,
    /// The HTTP status the server said it answered with (`status`).
    pub status: Option<u16>,
    /// What went wrong this time (`detail`).
    pub detail: Option<String>,
    /// This occurrence's URI (`instance`), resolved.
    pub instance: Option<String>,
}

impl Problem {
    /// `body` read as problem details, JSON or XML (by its first
    /// character, so a server that labels them `application/json`, as many
    /// do, is still read); `base` is the address asked, for relative URIs.
    /// `None` where it is neither.
    pub fn parse(body: &str, base: Option<&url::Url>) -> Option<Problem> {
        if body.len() > MOST_BYTES {
            return None;
        }
        let body = body.trim_start_matches('\u{FEFF}').trim_start();
        let mut p = if body.starts_with('{') {
            Self::from_json(&serde_json::from_str(body).ok()?)?
        } else if body.starts_with('<') {
            Self::from_xml(body)?
        } else {
            return None;
        };
        p.kind = resolved(&p.kind, base);
        p.instance = p.instance.map(|i| resolved(&i, base));
        Some(p)
    }

    /// From a JSON object (an HTTP answer's, or a JMAP WebSocket's
    /// `RequestError`, RFC 8887 §4.3.4).
    pub fn from_json(v: &serde_json::Value) -> Option<Problem> {
        let v = v.as_object()?;
        let text = |name: &str| v.get(name).and_then(|m| m.as_str()).and_then(shown);
        Some(Problem {
            kind: v
                .get("type")
                .and_then(|t| t.as_str())
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .unwrap_or(BLANK)
                .to_owned(),
            title: text("title"),
            status: v.get("status").and_then(|s| s.as_u64()).and_then(status),
            detail: text("detail"),
            instance: text("instance"),
        })
    }

    /// From the XML format: a `problem` element in `XML_NAMESPACE`. No
    /// DTDs are read (roxmltree's default).
    fn from_xml(body: &str) -> Option<Problem> {
        let doc = roxmltree::Document::parse(body).ok()?;
        let root = doc.root_element();
        if root.tag_name().name() != "problem" || root.tag_name().namespace() != Some(XML_NAMESPACE)
        {
            return None;
        }
        let text = |name: &str| {
            root.children()
                .find(|c| {
                    c.tag_name().name() == name && c.tag_name().namespace() == Some(XML_NAMESPACE)
                })
                .and_then(|c| c.text())
                .and_then(shown)
        };
        Some(Problem {
            kind: text("type").unwrap_or_else(|| BLANK.to_owned()),
            title: text("title"),
            status: text("status").and_then(|s| s.parse().ok()).and_then(status),
            detail: text("detail"),
            instance: text("instance"),
        })
    }

    /// What to tell the person: `detail`, else `title`, else the type
    /// where it says more than the status (not `about:blank`).
    pub fn summary(&self) -> Option<String> {
        self.detail
            .clone()
            .or_else(|| self.title.clone())
            .or_else(|| (self.kind != BLANK).then(|| self.kind.clone()))
    }
}

/// A status (§3.1.2): an HTTP one, 100 to 599.
fn status(n: u64) -> Option<u16> {
    (100..=599).contains(&n).then_some(n as u16)
}

/// A member's text as it may be shown: trimmed, without control
/// characters, at most `MOST_CHARS`; none when empty.
fn shown(text: &str) -> Option<String> {
    let text: String = text
        .trim()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MOST_CHARS)
        .collect();
    (!text.is_empty()).then_some(text)
}

/// `uri` resolved against `base` where it is relative (§3.1.1, §3.1.5);
/// as it is otherwise, or where it can't be.
fn resolved(uri: &str, base: Option<&url::Url>) -> String {
    if url::Url::parse(uri).is_ok() {
        return uri.to_owned();
    }
    base.and_then(|b| b.join(uri).ok())
        .map(|u| u.to_string())
        .unwrap_or_else(|| uri.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 9457 §3's examples.
    #[test]
    fn the_rfcs_examples_are_read() {
        let base = url::Url::parse("https://store.example.com/purchase").unwrap();
        let p = Problem::parse(
            r#"{
             "type": "https://example.com/probs/out-of-credit",
             "title": "You do not have enough credit.",
             "detail": "Your current balance is 30, but that costs 50.",
             "instance": "/account/12345/msgs/abc",
             "balance": 30,
             "accounts": ["/account/12345", "/account/67890"]
            }"#,
            Some(&base),
        )
        .unwrap();
        assert_eq!(p.kind, "https://example.com/probs/out-of-credit");
        assert_eq!(
            p.instance.as_deref(),
            Some("https://store.example.com/account/12345/msgs/abc")
        );
        assert_eq!(
            p.summary().as_deref(),
            Some("Your current balance is 30, but that costs 50.")
        );
        let validation = Problem::parse(
            r##"{"type": "https://example.net/validation-error", "title": "Your request is not valid.",
                "errors": [{"detail": "must be a positive integer", "pointer": "#/age"}]}"##,
            None,
        )
        .unwrap();
        assert_eq!(
            validation.summary().as_deref(),
            Some("Your request is not valid.")
        );
    }

    /// Appendix B's XML form of the same problem.
    #[test]
    fn the_xml_form_is_read() {
        let p = Problem::parse(
            r#"<?xml version="1.0" encoding="UTF-8"?>
            <problem xmlns="urn:ietf:rfc:7807">
              <type>https://example.com/probs/out-of-credit</type>
              <title>You do not have enough credit.</title>
              <detail>Your current balance is 30, but that costs 50.</detail>
              <status>403</status>
              <instance>https://example.net/account/12345/msgs/abc</instance>
              <balance>30</balance>
            </problem>"#,
            None,
        )
        .unwrap();
        assert_eq!(p.status, Some(403));
        assert_eq!(p.title.as_deref(), Some("You do not have enough credit."));
        // Another namespace's `problem` isn't one.
        assert!(Problem::parse("<problem><title>x</title></problem>", None).is_none());
        assert!(
            Problem::parse(
                "<!DOCTYPE x [<!ENTITY e \"y\">]><problem xmlns=\"urn:ietf:rfc:7807\"/>",
                None
            )
            .is_none()
        );
    }

    /// §3.1: members of the wrong type are ignored; `type` defaults to
    /// `about:blank`, which says nothing past the status (§4.2.1).
    #[test]
    fn members_of_the_wrong_type_are_ignored() {
        let p = Problem::parse(
            r#"{"type": 7, "title": ["x"], "status": "404", "detail": {"a": 1}}"#,
            None,
        )
        .unwrap();
        assert_eq!(
            p,
            Problem {
                kind: BLANK.into(),
                ..Problem::default()
            }
        );
        assert_eq!(p.summary(), None);
        let blank = Problem::parse(r#"{"title": "Not Found", "status": 404}"#, None).unwrap();
        assert_eq!(blank.kind, BLANK);
        assert_eq!(blank.status, Some(404));
        assert_eq!(blank.summary().as_deref(), Some("Not Found"));
        assert_eq!(
            Problem::parse(r#"{"status": 99}"#, None).unwrap().status,
            None
        );
        let typed =
            Problem::parse(r#"{"type": "urn:ietf:params:jmap:error:limit"}"#, None).unwrap();
        assert_eq!(
            typed.summary().as_deref(),
            Some("urn:ietf:params:jmap:error:limit")
        );
        assert!(Problem::parse("[]", None).is_none());
        assert!(Problem::parse("Bad Gateway", None).is_none());
    }

    /// A relative type is the server's own (§3.1.1).
    #[test]
    fn relative_types_are_resolved() {
        let base = url::Url::parse("https://api.example.org/foo/bar/123").unwrap();
        let p = Problem::parse(r#"{"type": "example-problem"}"#, Some(&base)).unwrap();
        assert_eq!(p.kind, "https://api.example.org/foo/bar/example-problem");
        let kept = Problem::parse(r#"{"type": "/types/123"}"#, None).unwrap();
        assert_eq!(kept.kind, "/types/123");
    }

    #[test]
    fn shown_text_is_one_bounded_line() {
        let p = Problem::parse(
            &format!(r#"{{"detail": "a\nb\u0007{}"}}"#, "x".repeat(2000)),
            None,
        )
        .unwrap();
        let detail = p.detail.unwrap();
        assert!(detail.starts_with("a b "));
        assert_eq!(detail.chars().count(), MOST_CHARS);
    }
}
