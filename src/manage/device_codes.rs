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
//! A QR code for such a page is enough by itself: scanning it takes the
//! person to their phone, away from what checks links here. Codes are read
//! from pictures the message brings; remote ones aren't fetched for it.
use crate::manage::backend::Backend;
use crate::manage::html_tree::{Dom, NodeData};
use crate::manage::model::{Attachment, InlineParts, Mail};
use crate::manage::qr;
use std::borrow::Cow;
use url::Url;

/// The most text looked through, in bytes, from the start.
const MAX_TEXT: usize = 512 * 1024;
/// The longest address looked at.
const MAX_ADDRESS: usize = 4096;
/// The most pictures searched of each kind (shown, written into the HTML,
/// attached), and the largest, in bytes and decoded: every message opened is
/// searched, so less is allowed than for a picture the person chose.
const MAX_PICTURES: usize = 24;
const MAX_PICTURE: usize = 8 * 1024 * 1024;
const PICTURE_LIMITS: qr::Limits = qr::Limits {
    side: 8192,
    memory: 128 * 1024 * 1024,
};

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
/// address and a code, or a QR code for such a page: the page, as shown to
/// the person. `attached` reads the message's attached pictures, only where
/// nothing else gave it away.
pub fn asked_for(
    subject: &str,
    body: &str,
    html: Option<&str>,
    shown: &InlineParts,
    attached: impl FnOnce() -> Vec<Vec<u8>>,
) -> Option<String> {
    let (html, embedded) = match html.map(without_pictures) {
        Some((html, embedded)) => (Some(html), embedded),
        None => (None, Vec::new()),
    };
    let html = html.as_deref().map(head);
    let body = head(body);
    let from_html = html.map(crate::sync::mime::html_to_text);
    // Either part may be the one shown, and they can differ.
    let texts = [subject, body, from_html.as_deref().unwrap_or_default()];
    let mut page = None;
    let links = html.map(hrefs).unwrap_or_default();
    let written = texts.iter().flat_map(|t| addresses(t));
    for address in links.iter().map(|l| Cow::from(l.as_str())).chain(written) {
        match page_at(&address) {
            Some(Page::WithCode(site)) => return Some(site),
            Some(Page::Asking(site)) => page = page.or(Some(site)),
            None => {}
        }
    }
    if page.is_some() && texts.iter().any(|t| has_code(t)) {
        return page;
    }
    in_pictures(shown.each().map(|p| p.as_slice()), &page)
        .or_else(|| in_pictures(embedded.iter().map(Vec::as_slice), &page))
        .or_else(|| in_pictures(attached().iter().map(Vec::as_slice), &page))
}

/// The page a QR code among `pictures` leads to, whether or not a code is
/// written anywhere: beside a QR code it's often drawn in the picture. Or
/// `page`, which the message names, where the QR code is the code itself.
fn in_pictures<'a>(
    pictures: impl Iterator<Item = &'a [u8]>,
    page: &Option<String>,
) -> Option<String> {
    let mut pictures: Vec<&[u8]> = pictures.filter(|p| p.len() <= MAX_PICTURE).collect();
    // A QR code is a small file; photos come last, if at all.
    pictures.sort_unstable_by_key(|p| p.len());
    pictures
        .into_iter()
        .take(MAX_PICTURES)
        .filter_map(|p| qr::texts(p, PICTURE_LIMITS))
        .flatten()
        .find_map(|text| {
            let leads = addresses(&text).find_map(|a| page_at(&a)).map(|p| match p {
                Page::Asking(site) | Page::WithCode(site) => site,
            });
            leads.or_else(|| page.clone().filter(|_| has_code(&text)))
        })
}

/// `html` without the pictures written into it (`data:` addresses), which
/// would use up `MAX_TEXT`, and those pictures.
fn without_pictures(html: &str) -> (Cow<'_, str>, Vec<Vec<u8>>) {
    const START: &str = "data:image/";
    let lower = html.to_ascii_lowercase();
    let (mut kept, mut pictures, mut at) = (String::new(), Vec::new(), 0);
    while let Some(start) = lower[at..].find(START).map(|i| at + i) {
        let end = lower[start..]
            .find(['"', '\'', ')', '<', '>'])
            .map_or(html.len(), |i| start + i);
        kept.push_str(&html[at..start]);
        if pictures.len() < MAX_PICTURES
            && let Some(data) = lower[start..end].find(";base64,").map(|i| start + i + 8)
            && end - data <= MAX_PICTURE / 3 * 4
        {
            let uri = format!("data:;base64,{}", &html[data..end]);
            pictures.extend(crate::sync::carddav::photo_data(&uri));
        }
        at = end;
    }
    if at == 0 {
        return (html.into(), pictures);
    }
    kept.push_str(&html[at..]);
    (kept.into(), pictures)
}

impl Backend {
    /// `m`'s attached pictures, from its source where that is here as sent:
    /// nothing is downloaded, and nothing decrypted, which could ask for a
    /// security key.
    pub fn attached_pictures(&self, m: &Mail) -> Vec<Vec<u8>> {
        let mut parts = m
            .attachments()
            .iter()
            .filter(|a| a.size <= MAX_PICTURE && is_picture(a))
            .map(|a| a.part)
            .take(MAX_PICTURES)
            .peekable();
        if parts.peek().is_none() {
            return Vec::new();
        }
        let Ok(Some(raw)) = self.store.raw(&m.id) else {
            return Vec::new();
        };
        let Ok(parsed) = mailparse::parse_mail(&raw) else {
            return Vec::new();
        };
        parts
            .filter_map(|part| crate::sync::mime::part_bytes(&parsed, part).ok())
            .collect()
    }
}

fn is_picture(a: &Attachment) -> bool {
    let name = a.name.to_ascii_lowercase();
    a.mime.to_ascii_lowercase().starts_with("image/")
        || [".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"]
            .iter()
            .any(|e| name.ends_with(e))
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
    use crate::manage::qr::testing::picture;
    use std::prelude::v1::test;

    fn asked(subject: &str, body: &str, html: Option<&str>) -> Option<String> {
        asked_for(subject, body, html, &InlineParts::default(), Vec::new)
    }

    fn text(body: &str) -> Option<String> {
        asked("Shared file", body, None)
    }

    fn data_uri(png: &[u8]) -> String {
        use base64::Engine as _;
        let data = base64::engine::general_purpose::STANDARD.encode(png);
        format!("data:image/png;base64,{data}")
    }

    const PAGE: &str = "https://microsoft.com/devicelogin";
    const SITE: &str = "microsoft.com/devicelogin";

    #[test]
    fn qr_codes_are_read_from_shown_embedded_and_attached_pictures() {
        let png = picture(&["https://example.org", PAGE], 4);
        let mut shown = InlineParts::default();
        shown.insert("<logo>", picture(&["https://example.org"], 4));
        assert_eq!(asked_for("Hi", "Scan", None, &shown, Vec::new), None);
        shown.insert("<qr>", png.clone());
        let unasked = || panic!("found already");
        assert_eq!(
            asked_for("Hi", "Scan", None, &shown, unasked).as_deref(),
            Some(SITE)
        );
        let html = format!("<p>Scan</p><img src=\"{}\">", data_uri(&png));
        assert_eq!(asked("Hi", "", Some(&html)).as_deref(), Some(SITE));
        let none = InlineParts::default();
        let attached = || vec![b"not a picture".to_vec(), png];
        assert_eq!(
            asked_for("Hi", "Scan", None, &none, attached).as_deref(),
            Some(SITE)
        );
    }

    #[test]
    fn a_qr_code_can_hold_the_code_alone() {
        let html = |text: &str| {
            let uri = data_uri(&picture(&["WDJB-MJHT"], 4));
            format!("<p>{text}</p><img src='{uri}'>")
        };
        assert_eq!(asked("Hi", "", Some(&html(PAGE))).as_deref(), Some(SITE));
        assert_eq!(asked("Hi", "", Some(&html("Your ticket"))), None);
    }

    #[test]
    fn text_after_a_large_embedded_picture_is_still_read() {
        let html = format!(
            "<img src=\"data:image/png;base64,{}\"><a href=\"{PAGE}\">Join</a> HR7KXQ9TP",
            "A".repeat(2 * MAX_TEXT)
        );
        assert_eq!(asked("Hi", "", Some(&html)).as_deref(), Some(SITE));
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
        let in_subject = asked("Code HR7KXQ9TP", "https://aka.ms/devicelogin", None);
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
        let found = |href: &str| asked("Meeting", "See the invitation.", Some(&html(href)));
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
        assert_eq!(asked("", &long, Some(&long)), None);
        assert_eq!(asked("", "", Some("<a href=<a href='//['>")), None);
    }
}
