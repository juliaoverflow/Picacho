//! Mail that carries someone else's sign-in code (RFC 10027 §6.1.5).
//!
//! Signing in on another device (RFC 8628) shows a code to enter at the
//! sign-in service's own page. Someone after an account can start such a
//! sign-in themselves and mail the code with a pretext: the page is the real
//! one, so nothing about the link gives it away, and whoever enters the code
//! signs the attacker in. So a message with both such a page's address and
//! something shaped like its code is pointed out, whoever sent it: a
//! colleague's account already taken is the usual sender.
//!
//! Pictures (a QR code) aren't read.
use crate::manage::html_tree::{Dom, NodeData};
use std::borrow::Cow;
use url::Url;

/// The most text looked through, in bytes, from the start.
const MAX_TEXT: usize = 512 * 1024;
/// The longest address looked at.
const MAX_ADDRESS: usize = 4096;

/// Pages that take a code, by host (without `www.`) and path.
const PAGES: &[(&str, &str)] = &[
    ("microsoft.com", "/devicelogin"),
    ("microsoft.com", "/link"),
    ("aka.ms", "/devicelogin"),
    ("login.microsoft.com", "/device"),
    ("login.microsoftonline.com", "/common/oauth2/deviceauth"),
    ("google.com", "/device"),
    ("github.com", "/login/device"),
    ("gitlab.com", "/oauth/device"),
    ("facebook.com", "/device"),
];
/// The same for services that give each organization a host of its own.
const HOSTED_PAGES: &[(&str, &str)] = &[
    (".okta.com", "/activate"),
    (".oktapreview.com", "/activate"),
    (".okta-emea.com", "/activate"),
];

/// Where a message asks for a sign-in code to be entered, if it has both the
/// address and a code: the page, as shown to the person.
pub fn asked_for(subject: &str, body: &str, html: Option<&str>) -> Option<String> {
    let body = head(body);
    let from_html = html.map(|h| crate::sync::mime::html_to_text(head(h)));
    // Either part may be the one shown, and they can differ.
    let texts = [subject, body, from_html.as_deref().unwrap_or_default()];
    let mut page = None;
    let links = html.map(|h| hrefs(head(h))).unwrap_or_default();
    let written = texts.iter().flat_map(|t| addresses(t));
    for address in links.iter().map(|l| Cow::from(l.as_str())).chain(written) {
        match page_at(&address) {
            Some(Page::WithCode(site)) => return Some(site),
            Some(Page::Asking(site)) => page = page.or(Some(site)),
            None => {}
        }
    }
    page.filter(|_| texts.iter().any(|t| has_code(t)))
}

fn head(text: &str) -> &str {
    &text[..text.floor_char_boundary(MAX_TEXT)]
}

enum Page {
    /// A known page, where a code is typed.
    Asking(String),
    /// An address with the code already in it (RFC 8628 §3.3.1).
    WithCode(String),
}

fn page_at(address: &str) -> Option<Page> {
    let url = web_url(address)?;
    // Mail filters wrap links in their own (`?url=https%3A%2F%2F…`).
    page(&url).or_else(|| {
        url.query_pairs()
            .filter(|(_, v)| v.starts_with("https://") || v.starts_with("http://"))
            .find_map(|(_, v)| page(&web_url(&v)?))
    })
}

fn web_url(address: &str) -> Option<Url> {
    if address.len() > MAX_ADDRESS {
        return None;
    }
    Url::parse(address)
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
}

fn page(url: &Url) -> Option<Page> {
    let host = url.host_str()?;
    let host = host.strip_prefix("www.").unwrap_or(host);
    if url
        .query_pairs()
        .any(|(k, v)| k == "user_code" && !v.is_empty())
    {
        return Some(Page::WithCode(host.to_owned()));
    }
    let path = url.path().trim_end_matches('/');
    let known = PAGES
        .iter()
        .any(|(h, p)| host == *h && path.eq_ignore_ascii_case(p))
        || HOSTED_PAGES
            .iter()
            .any(|(h, p)| host.ends_with(h) && path.eq_ignore_ascii_case(p));
    known.then(|| Page::Asking(format!("{host}{path}")))
}

/// The links' addresses in `html`.
fn hrefs(html: &str) -> Vec<String> {
    let dom = Dom::parse(html);
    let mut found = Vec::new();
    let mut left = vec![dom.document()];
    while let Some(node) = left.pop() {
        if let NodeData::Element { attrs, .. } = node.data() {
            found.extend(
                attrs
                    .iter()
                    .filter(|a| &*a.name.local == "href")
                    .map(|a| a.value.trim().to_owned()),
            );
        }
        left.extend(node.children());
    }
    found
}

/// The web addresses written in `text`, with or without `https://`.
fn addresses(text: &str) -> impl Iterator<Item = Cow<'_, str>> {
    words(text)
        .filter(|w| w.contains('/') && w.contains('.'))
        .map(|w| {
            if w.contains("://") {
                w.into()
            } else {
                format!("https://{w}").into()
            }
        })
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c.is_whitespace() || "<>()[]{}\"'«»“”„‘’`*|".contains(c))
        .map(|w| w.trim_matches(|c: char| ".,;:!?…。，、：；！？".contains(c)))
        .filter(|w| !w.is_empty())
}

/// Whether `text` has something shaped like a code: two groups of four
/// capitals and digits with a hyphen (Google, GitHub, AWS), or eight or nine
/// of them together (Okta, Microsoft). A word in capitals isn't one: codes
/// have digits, or leave vowels out so as not to spell anything (RFC 8628
/// §6.1).
fn has_code(text: &str) -> bool {
    let of_code = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    };
    words(text).any(|word| match word.split_once('-') {
        Some((a, b)) => {
            a.len() == 4
                && b.len() == 4
                && of_code(a)
                && of_code(b)
                && word.bytes().any(|c| c.is_ascii_uppercase())
        }
        None => {
            matches!(word.len(), 8 | 9)
                && of_code(word)
                && word.bytes().any(|c| c.is_ascii_uppercase())
                && (word.bytes().any(|c| c.is_ascii_digit())
                    || !word.bytes().any(|c| b"AEIOU".contains(&c)))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    fn text(body: &str) -> Option<String> {
        asked_for("Shared file", body, None)
    }

    #[test]
    fn a_page_and_a_code_together_are_found() {
        for (body, site) in [
            (
                "Go to https://microsoft.com/devicelogin and enter HR7KXQ9TP.",
                "microsoft.com/devicelogin",
            ),
            (
                "Open www.microsoft.com/devicelogin, code: BCDFGHJKL",
                "microsoft.com/devicelogin",
            ),
            (
                "Visit (google.com/device) and type “GQVQ-JKEC”",
                "google.com/device",
            ),
            (
                "https://github.com/login/device\n\nWDJB-MJHT",
                "github.com/login/device",
            ),
            (
                "https://corp.okta.com/activate\nB7DFGHJK",
                "corp.okta.com/activate",
            ),
        ] {
            assert_eq!(text(body).as_deref(), Some(site), "{body}");
        }
        let in_subject = asked_for("Code HR7KXQ9TP", "https://aka.ms/devicelogin", None);
        assert_eq!(in_subject.as_deref(), Some("aka.ms/devicelogin"));
    }

    #[test]
    fn an_address_with_the_code_in_it_is_enough() {
        assert_eq!(
            text("https://login.example.org/device?user_code=WDJB-MJHT").as_deref(),
            Some("login.example.org")
        );
        assert_eq!(text("https://login.example.org/device?user_code="), None);
    }

    #[test]
    fn links_behind_other_words_and_mail_filters_are_followed() {
        let html = |href: &str| {
            format!(
                "<p>Your invitation is <b>HR7K</b><b>XQ9TP</b></p><a href=\"{href}\">Join the meeting</a>"
            )
        };
        let found = |href: &str| asked_for("Meeting", "See the invitation.", Some(&html(href)));
        let site = Some("microsoft.com/devicelogin".to_owned());
        assert_eq!(found("https://microsoft.com/devicelogin"), site);
        assert_eq!(
            found(
                "https://eur01.safelinks.protection.outlook.com/?url=https%3A%2F%2Fmicrosoft.com%2Fdevicelogin&amp;data=05"
            ),
            site
        );
        assert_eq!(found("https://example.org/meeting"), None);
    }

    #[test]
    fn a_page_or_a_code_alone_is_left_alone() {
        for body in [
            "Your code is WDJB-MJHT.",
            "Enter codes at https://github.com/login/device only when you asked.",
            "https://microsoft.com/devicelogin MICROSOFT IMPORTANT 20261221 2026-2027",
            "https://google.com/devices and https://github.com/login WDJB-MJHT",
            "https://microsoft.com.example.org/devicelogin WDJB-MJHT",
            "",
        ] {
            assert_eq!(text(body), None, "{body}");
        }
    }

    #[test]
    fn odd_mail_is_no_trouble() {
        let long = format!("https://google.com/device?{}", "é".repeat(MAX_TEXT));
        assert_eq!(asked_for("", &long, Some(&long)), None);
        assert_eq!(asked_for("", "", Some("<a href=<a href='//['>")), None);
    }
}
