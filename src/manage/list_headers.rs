//! A mailing list's headers: where to get help, subscribe, post, reach
//! its owner and read its archive (RFC 2369), and the list's identity
//! (List-Id, RFC 2919), and where the archive keeps the message itself
//! (Archived-At, RFC 5064). They are only stored and shown on request; none
//! of these addresses is ever opened or written to by itself.
//! List-Unsubscribe has its own handling, in `subscriptions`.
use serde::{Deserialize, Serialize};

/// What a list header's address is for (RFC 2369 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListLinkKind {
    Help,
    Subscribe,
    Unsubscribe,
    Post,
    Owner,
    Archive,
}
impl ListLinkKind {
    /// Each kind with its header's name.
    pub const HEADERS: [(Self, &'static str); 6] = [
        (Self::Help, "List-Help"),
        (Self::Subscribe, "List-Subscribe"),
        (Self::Unsubscribe, "List-Unsubscribe"),
        (Self::Post, "List-Post"),
        (Self::Owner, "List-Owner"),
        (Self::Archive, "List-Archive"),
    ];

    /// What the reader calls it, beside the list's addresses.
    pub fn label(self) -> &'static str {
        match self {
            Self::Help => t!("reader-list-help"),
            Self::Subscribe => t!("reader-list-subscribe"),
            Self::Unsubscribe => t!("reader-list-unsubscribe"),
            Self::Post => t!("reader-list-post"),
            Self::Owner => t!("reader-list-owner"),
            Self::Archive => t!("reader-list-archive"),
        }
    }
}

/// The most links kept from one message's list headers, and the longest
/// address kept: a header is the sender's to fill, and each message keeps
/// what is read from it.
pub const MOST_LINKS: usize = 16;
const LONGEST_URI: usize = 2048;
/// The most recipients a reply to the list is addressed to.
const MOST_POST_ADDRESSES: usize = 4;

/// One address a list header gives (a `mailto:`, `https:`… URI).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListLink {
    pub kind: ListLinkKind,
    pub uri: String,
}

/// The URIs in a list header, in its order (RFC 2369 §2: each in angle
/// brackets, comma-separated, with comments allowed). List-Post's `NO`
/// (§3.4: posting isn't allowed) gives none.
pub fn uris(header: &str) -> Vec<String> {
    crate::manage::subscriptions::targets(header)
}

/// The links in a message's list headers (except List-Unsubscribe, kept
/// on its own), from `header`, which gives a header's value by name.
pub fn links(header: impl Fn(&str) -> String) -> Vec<ListLink> {
    let mut out = Vec::new();
    for (kind, name) in ListLinkKind::HEADERS {
        if kind == ListLinkKind::Unsubscribe {
            continue;
        }
        for uri in uris(&header(name)) {
            if out.len() >= MOST_LINKS {
                return out;
            }
            // Only addresses a person could use; nothing that would run.
            let lower = uri.to_ascii_lowercase();
            if uri.len() <= LONGEST_URI
                && !uri.chars().any(char::is_control)
                && ["mailto:", "https:", "http:", "ftp:", "news:", "nntp:"]
                    .iter()
                    .any(|s| lower.starts_with(s))
            {
                out.push(ListLink { kind, uri });
            }
        }
    }
    out
}

/// Whether a link is a `mailto:` one (written to rather than opened).
pub fn is_mailto(uri: &str) -> bool {
    uri.get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("mailto:"))
}

/// Where a reply to the list goes: the recipients of List-Post's first
/// `mailto:` address (RFC 2369 §3.4, RFC 6068 §2: the addresses before
/// `?`, then any `to=` field), as an address list for To. None when the
/// list takes no posts (`NO`), only takes them on the web, or its address
/// isn't one mail can be sent to. Other fields the link names (subject,
/// body…) are left out: a reply keeps its own.
pub fn post_address(links: &[ListLink]) -> Option<String> {
    let uri = links
        .iter()
        .find(|l| l.kind == ListLinkKind::Post && is_mailto(&l.uri))?
        .uri
        .get(7..)?;
    let (path, query) = uri.split_once('?').unwrap_or((uri, ""));
    let decode = crate::manage::subscriptions::percent_decoded;
    let mut parts = vec![decode(path)];
    parts.extend(
        query
            .split('&')
            .filter_map(|p| p.split_once('='))
            .filter(|(k, _)| k.eq_ignore_ascii_case("to"))
            .map(|(_, v)| decode(v)),
    );
    let mut out: Vec<String> = Vec::new();
    for part in parts {
        // Line breaks or other controls would be headers of their own.
        if part.chars().any(char::is_control) {
            return None;
        }
        for (_, email) in crate::sync::smtp::recipients(&part).ok()? {
            let email = email.trim();
            let valid = email.len() <= 254
                && email
                    .split_once('@')
                    .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'))
                && !email.contains(|c: char| c.is_whitespace() || "<>,;\"".contains(c));
            if !valid {
                return None;
            }
            if !out.iter().any(|o| o.eq_ignore_ascii_case(email)) {
                out.push(email.to_owned());
            }
            if out.len() >= MOST_POST_ADDRESSES {
                return Some(out.join(", "));
            }
        }
    }
    (!out.is_empty()).then(|| out.join(", "))
}

/// Where an archive keeps this message, from its Archived-At fields
/// (RFC 5064 §2.1: one `<URI>` each, whitespace inside dropped), else its
/// older X-Archived-At ones (§2.5: the bare URI): the first web address
/// among them. A sublist adds its own field on top (§2.2), so the first is
/// the archive of the list the mail came from. Empty where there's none.
pub fn archived_at(fields: &[String], older: &[String]) -> String {
    let bracketed = fields.iter().filter_map(|v| {
        let v = v.trim();
        let inner = v.strip_prefix('<')?;
        Some(&inner[..inner.find('>')?])
    });
    let bare = older
        .iter()
        .map(|v| v.trim().trim_start_matches('<').trim_end_matches('>'));
    bracketed
        .chain(bare)
        .take(MOST_LINKS)
        .find_map(|uri| {
            let uri: String = uri.chars().filter(|c| !c.is_whitespace()).collect();
            if uri.len() > LONGEST_URI || uri.chars().any(char::is_control) {
                return None;
            }
            // §2.4: an IRI where headers carry UTF-8, made a URI here.
            let url = url::Url::parse(&uri).ok()?;
            (matches!(url.scheme(), "https" | "http") && url.host().is_some())
                .then(|| url.to_string())
        })
        .unwrap_or_default()
}

/// The list's identity from List-Id (RFC 2919 §2: an optional phrase,
/// then `<list-id>`, a dot-atom such as `users.example.org`), lowercase.
/// Empty where the header has none.
pub fn list_id(header: &str) -> String {
    let Some(start) = header.rfind('<') else {
        return String::new();
    };
    let Some(end) = header[start..].find('>') else {
        return String::new();
    };
    let id = header[start + 1..start + end].trim();
    let dot_atom = !id.is_empty()
        && !id.starts_with('.')
        && !id.ends_with('.')
        && !id.contains("..")
        && id.contains('.')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_`{|}~.".contains(&b));
    if dot_atom {
        id.to_ascii_lowercase()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archived_at_is_read() {
        let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            archived_at(&s(&[" <https://lists.example.org/\r\n arch/42>"]), &[]),
            "https://lists.example.org/arch/42"
        );
        // Not a web address, then the sublist's, then the parent list's.
        assert_eq!(
            archived_at(
                &s(&[
                    "<javascript:alert(1)>",
                    "<http://sub.example.org/1>",
                    "<https://example.org/1>"
                ]),
                &s(&["https://old.example.org/1"])
            ),
            "http://sub.example.org/1"
        );
        assert_eq!(
            archived_at(
                &s(&["https://no-brackets.example.org/"]),
                &s(&["https://x.example.org/m/1"])
            ),
            "https://x.example.org/m/1"
        );
        assert_eq!(
            archived_at(&s(&["<https://例え.jp/メール>"]), &[]),
            "https://xn--r8jz45g.jp/%E3%83%A1%E3%83%BC%E3%83%AB"
        );
        assert_eq!(
            archived_at(&s(&["<file:///etc/passwd>", "<mailto:a@b.c>"]), &[]),
            ""
        );
        assert_eq!(archived_at(&[], &[]), "");
    }

    #[test]
    fn list_headers_are_read() {
        let headers = |name: &str| {
            match name {
                "List-Help" => "<mailto:list@host.com?subject=help> (List Instructions)",
                "List-Subscribe" => "<https://example.com/sub>,\r\n <mailto:list-request@host.com?subject=subscribe>",
                "List-Post" => "NO (posting not allowed on this list)",
                "List-Owner" => "<mailto:listmom@host.com> (Contact Person for Help)",
                "List-Archive" => "<javascript:alert(1)>, <https://example.com/archive>",
                "List-Unsubscribe" => "<mailto:leave@host.com>",
                _ => "",
            }
            .to_owned()
        };
        assert_eq!(
            links(headers),
            [
                ListLink {
                    kind: ListLinkKind::Help,
                    uri: "mailto:list@host.com?subject=help".into()
                },
                ListLink {
                    kind: ListLinkKind::Subscribe,
                    uri: "https://example.com/sub".into()
                },
                ListLink {
                    kind: ListLinkKind::Subscribe,
                    uri: "mailto:list-request@host.com?subject=subscribe".into()
                },
                ListLink {
                    kind: ListLinkKind::Owner,
                    uri: "mailto:listmom@host.com".into()
                },
                ListLink {
                    kind: ListLinkKind::Archive,
                    uri: "https://example.com/archive".into()
                },
            ]
        );
        assert!(uris("NO").is_empty());
        assert_eq!(
            list_id("List Header Mailing List <List-Header.Example.ORG>"),
            "list-header.example.org"
        );
        assert_eq!(
            list_id("<commonspace-users.list-id.within.com>"),
            "commonspace-users.list-id.within.com"
        );
        assert_eq!(list_id("no brackets.example.org"), "");
        assert_eq!(list_id("<not a dot atom>"), "");
        assert_eq!(list_id("<nodot>"), "");
    }

    fn post(uri: &str) -> Vec<ListLink> {
        vec![
            ListLink {
                kind: ListLinkKind::Help,
                uri: "mailto:help@example.org".into(),
            },
            ListLink {
                kind: ListLinkKind::Post,
                uri: uri.into(),
            },
        ]
    }

    #[test]
    fn replies_to_the_list_go_to_its_post_address() {
        assert_eq!(
            post_address(&post("mailto:users@example.org")).as_deref(),
            Some("users@example.org")
        );
        // Its subject and body are the link's, not the reply's.
        assert_eq!(
            post_address(&post(
                "MAILTO:users%40example.org?subject=post&to=Other%40example.org&body=x"
            ))
            .as_deref(),
            Some("users@example.org, Other@example.org")
        );
        // A list that takes posts only on the web, or not at all.
        assert_eq!(post_address(&post("https://example.org/post")), None);
        assert_eq!(post_address(&post("")), None);
        assert_eq!(post_address(&[]), None);
        // Nothing that would add a header or isn't an address.
        assert_eq!(
            post_address(&post("mailto:users@example.org%0D%0ABcc:evil@x.org")),
            None
        );
        assert_eq!(post_address(&post("mailto:not-an-address")), None);
        assert_eq!(post_address(&post("mailto:a@localhost")), None);
        // A handful of recipients at most.
        let many: Vec<String> = (0..10).map(|i| format!("l{i}@example.org")).collect();
        let many = post_address(&post(&format!("mailto:{}", many.join(",")))).unwrap();
        assert_eq!(many.split(", ").count(), MOST_POST_ADDRESSES);
    }

    #[test]
    fn a_header_gives_a_bounded_number_of_links() {
        let long = format!("<https://example.org/{}>", "a".repeat(LONGEST_URI));
        let many = (0..100)
            .map(|i| format!("<https://example.org/{i}>"))
            .collect::<Vec<_>>()
            .join(", ");
        let header = |name: &str| match name {
            "List-Help" => format!("{long}, {many}"),
            "List-Archive" => many.clone(),
            _ => String::new(),
        };
        let got = links(header);
        assert_eq!(got.len(), MOST_LINKS);
        assert!(got.iter().all(|l| l.uri.len() <= LONGEST_URI));
        assert_eq!(got[0].uri, "https://example.org/0");
    }
}
