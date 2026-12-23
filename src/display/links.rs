//! Opening links from email.
//!
//! On a phone, a link tapped in an email opens only after a warning
//! (`mobile::link_sheet`): links are how fake sign-in pages are reached, and
//! a phone shows no address before the tap. Sites can be trusted from the
//! warning, so their links open at once from then on; the warning can be
//! turned off, and trusted sites removed, in Settings → Reading (phones).
//!
//! On a desktop links open at once; hovering one shows its address at the
//! bottom left of the mail view (`link_status`), as a browser does.
use super::*;

const WARN_PREFERENCE: &str = "link_warnings";
const TRUSTED_PREFERENCE: &str = "trusted_link_domains";

/// A link waiting for the person's answer to the warning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LinkConfirm {
    pub(super) url: String,
    /// The site it goes to, as it would be trusted (see `site`).
    pub(super) site: String,
    /// Keys the sheet's entrance.
    pub(super) key: u64,
}

/// What the warning's buttons do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LinkChoice {
    Open,
    /// Trust the site, then open.
    TrustAndOpen,
    Copy,
    Cancel,
}

pub(super) struct LinkSafety {
    /// Phones warn before opening a link (Settings).
    pub(super) warn: bool,
    /// Sites whose links open without the warning, sorted.
    pub(super) trusted: Vec<String>,
    pub(super) confirm: Option<LinkConfirm>,
    /// The link under the pointer in the reader's email (desktop).
    pub(super) hovered: Option<String>,
    /// The link being warned about, with the other site its text names
    /// (`shown_elsewhere`).
    pub(super) says: Option<(String, String)>,
    shown: u64,
}

impl LinkSafety {
    pub(super) fn load(store: &Store) -> Self {
        let trusted = store
            .preference(TRUSTED_PREFERENCE)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self {
            warn: store.preference(WARN_PREFERENCE).as_deref() != Some("false"),
            trusted,
            confirm: None,
            hovered: None,
            says: None,
            shown: 0,
        }
    }

    /// The other site the text of the link being warned about names.
    pub(super) fn says_for(&self, url: &str) -> Option<&str> {
        self.says
            .as_ref()
            .filter(|(link, _)| link == url)
            .map(|(_, shown)| shown.as_str())
    }

    /// Whether `url` goes to a trusted site or one under it. Under a
    /// public suffix (a site trusted before it was checked for one), only
    /// the site itself and its `www.` are trusted: the names under it
    /// belong to other people.
    fn trusts(&self, url: &url::Url) -> bool {
        // Over HTTPS only: a trusted site's plain http link can be changed
        // on the way, so it's warned about like any other.
        if url.scheme() != "https" {
            return false;
        }
        let Some(host) = url
            .host_str()
            .map(|h| h.trim_end_matches('.').to_lowercase())
        else {
            return false;
        };
        self.trusted.iter().any(|site| {
            host == *site
                || host.strip_prefix("www.") == Some(site.as_str())
                || (!public_suffix(site) && host.ends_with(&format!(".{site}")))
        })
    }
}

/// The site a link goes to, as it is shown and trusted: its host, without
/// a leading `www.` unless what remains is a public suffix
/// (`www.blogspot.com` stays itself, or trusting it would trust every blog).
pub(super) fn site(url: &url::Url) -> Option<String> {
    let host = url.host_str()?.trim_end_matches('.').to_lowercase();
    Some(match host.strip_prefix("www.") {
        Some(rest) if !public_suffix(rest) => rest.to_owned(),
        _ => host,
    })
}

/// `host` split before the name registered under its public suffix
/// ("login.paypal.com.", "evil.co.uk"): what comes before is anyone's to
/// choose, so link warnings stress only the registered name.
pub(super) fn split_registered(host: &str) -> (&str, &str) {
    match psl::domain_str(host).filter(|d| host.ends_with(d)) {
        Some(d) => host.split_at(host.len() - d.len()),
        None => ("", host),
    }
}

/// Whether `name` is a public suffix (`com`, `co.uk`, `blogspot.com`):
/// a name under which different people register their own.
fn public_suffix(name: &str) -> bool {
    psl::suffix_str(name) == Some(name)
}

/// What about `url` is a known trick, in a few words each.
pub(super) fn link_dangers(url: &url::Url) -> Vec<&'static str> {
    let mut dangers = Vec::new();
    if url.scheme() == "http" {
        dangers.push(t!("links-not-secure-the-page-isnt-encrypted"));
    }
    match url.host() {
        Some(url::Host::Ipv4(_) | url::Host::Ipv6(_)) => {
            dangers.push(t!("links-it-goes-to-a-bare-ip"));
        }
        Some(url::Host::Domain(host)) => {
            if confusable(host) {
                dangers.push(t!("links-its-address-uses-look-alike-letters"));
            }
            if host.split('.').count() > 4 {
                dangers.push(t!("links-its-address-is-unusually-long-the"));
            }
        }
        None => {}
    }
    if !url.username().is_empty() || url.password().is_some() {
        dangers.push(t!("links-its-address-hides-the-real-site"));
    }
    dangers
}

/// A link's address and its content, in an email's HTML.
static ANCHOR: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(
        r#"(?is)<a\b[^>]*?\bhref\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))[^>]*>(.*?)</a\s*>"#,
    )
    .expect("pattern")
});
/// Links looked at per message.
const MAX_ANCHORS: usize = 2000;

/// The site an email's link claims to go to in its text, where that is
/// another site than the one it goes to: `<a href="https://evil.example">
/// https://www.mybank.com</a>`, the oldest trick of fake sign-in mail.
/// `html` is the email's, `url` the link as opened. `None` when the text
/// names no site, or names the one it goes to (or a click-tracking
/// wrapper leads there, as url-sanitize knows it).
pub(super) fn shown_elsewhere(html: &str, url: &url::Url) -> Option<String> {
    let goes = registered(url.host_str()?)?;
    ANCHOR
        .captures_iter(html)
        .take(MAX_ANCHORS)
        .filter_map(|c| {
            let href = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3))?;
            let href = crate::sync::mime::decode_entities(href.as_str().trim());
            let parsed = url::Url::parse(&href).ok()?;
            let cleaned = crate::manage::tracking::clean_url(&href)
                .and_then(|clean| url::Url::parse(&clean).ok());
            // This link, as written or with its tracking taken out.
            (parsed == *url || cleaned.as_ref() == Some(url)).then_some(())?;
            let text = crate::sync::mime::html_to_text(c.get(4).map_or("", |m| m.as_str()));
            let shown = named_site(&text)?;
            let says = registered(&shown)?;
            // Where a wrapper it goes through leads, as well as the wrapper.
            let leads = cleaned
                .as_ref()
                .and_then(|u| u.host_str())
                .and_then(registered);
            (says != goes && leads.as_deref() != Some(says.as_str())).then(|| {
                let (unicode, _) = idna::domain_to_unicode(&shown);
                unicode
            })
        })
        .next()
}

/// The name registered under `host`'s public suffix, lowercase.
fn registered(host: &str) -> Option<String> {
    let host = host.trim_end_matches('.').to_lowercase();
    psl::domain_str(&host).map(str::to_owned)
}

/// The host a link's text names, where the text is an address alone
/// (`https://www.mybank.com/login`, `www.mybank.com`, `mybank.com`): a
/// name under a known public suffix, written as one word. Text such as
/// "Sign in" names none.
fn named_site(text: &str) -> Option<String> {
    let text = text
        .trim()
        .trim_matches(|c: char| matches!(c, '<' | '>' | '(' | ')' | '[' | ']' | '"' | '\''));
    if text.is_empty() || text.contains(char::is_whitespace) || text.contains('@') {
        return None;
    }
    let written = if text.contains("://") {
        text.to_owned()
    } else {
        format!("https://{text}")
    };
    let url = url::Url::parse(&written).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let Some(url::Host::Domain(host)) = url.host() else {
        return None;
    };
    let host = host.trim_end_matches('.').to_lowercase();
    // A dotted word that isn't a name ("v1.2", "e.g") isn't a site.
    psl::suffix(host.as_bytes())
        .is_some_and(|s| s.is_known() && s.as_bytes().len() < host.len())
        .then_some(host)
}

/// A domain as people read it: in its own script, unless that could pass
/// for another name, which shows as its A-labels.
pub(super) fn shown_domain(domain: &str) -> String {
    let ascii = crate::sync::auth::a_labels(domain);
    if confusable(&ascii) {
        return ascii;
    }
    idna::domain_to_unicode(&ascii).0
}

/// Whether an internationalized name could pass for another (in the
/// spirit of UTS #39's checks): a label mixing Latin with Cyrillic or
/// Greek, or one written wholly in Cyrillic or Greek letters that all have
/// Latin twins (`аррӏе`). A name wholly in one other script (`пример.рф`,
/// `例え.jp`) is the site's own language, not a trick.
pub(super) fn confusable(host: &str) -> bool {
    if !host
        .split('.')
        .any(|l| l.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("xn--")))
    {
        return false;
    }
    let (unicode, result) = idna::domain_to_unicode(host);
    if result.is_err() {
        return true;
    }
    // Cyrillic and Greek letters drawn like Latin ones.
    const TWINS: &str = "аеорсухіјѕԁԛԝӏһкмнтвгпьАВЕКМНОРСТХІЈЅԌԚԜαοрνιτκυχАΒΕΖΗΙΚΜΝΟΡΤΥΧ";
    unicode.split('.').any(|label| {
        let latin = label.chars().any(|c| c.is_ascii_alphabetic());
        let cyrillic = label
            .chars()
            .any(|c| ('\u{0400}'..='\u{052F}').contains(&c));
        let greek = label
            .chars()
            .any(|c| ('\u{0370}'..='\u{03FF}').contains(&c));
        let mixed = [latin, cyrillic, greek].iter().filter(|b| **b).count() > 1;
        let disguised = (cyrillic || greek)
            && !latin
            && label
                .chars()
                .filter(|c| c.is_alphabetic())
                .all(|c| TWINS.contains(c));
        mixed || disguised
    })
}

impl MailApp {
    /// Opens a link from an email (clicked, or chosen from its menu): at
    /// once, or after the warning on a phone.
    pub(super) fn open_email_link(&mut self, url: String, cx: &mut Context<Self>) {
        let html = self.selected_mail().and_then(|m| m.html.into_option());
        self.open_email_link_from(url, html.as_deref(), cx)
    }

    /// `open_email_link` for a link in `html` (the email it's in, whose
    /// text for it is checked against where it goes).
    pub(super) fn open_email_link_from(
        &mut self,
        url: String,
        html: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        // An email link writes a message here, not in another app.
        if url
            .get(..7)
            .is_some_and(|p| p.eq_ignore_ascii_case("mailto:"))
        {
            self.menu = None;
            self.pending_link = Some(url);
            cx.notify();
            return;
        }
        // A link to another message (RFC 2392 `mid:`): opened here, where
        // it's in the mailbox.
        if let Some(id) = url
            .get(..4)
            .filter(|p| p.eq_ignore_ascii_case("mid:"))
            .map(|_| &url[4..])
        {
            self.menu = None;
            let id =
                crate::manage::subscriptions::percent_decoded(id.split('/').next().unwrap_or(id));
            let id = format!("<{}>", id.trim_matches(['<', '>']));
            // Looked up off the window's thread: the cache's reader may
            // wait on a sync.
            self.task(
                cx,
                move |b| Ok(b.store.by_message_id(&id).ok().flatten()),
                |this, found: anyhow::Result<Option<Mail>>, cx| match found.ok().flatten() {
                    Some(m) => {
                        if !this.messages.contains(&m.id) {
                            this.messages.push(m.clone().into());
                        }
                        this.pending_link = Some(format!("open:{}", m.id));
                        cx.notify();
                    }
                    None => this.notice(t!("links-that-message-isnt-in-your-mailbox"), true, cx),
                },
            );
            return;
        }
        // A part on an IMAP server another person authorized (RFC 4467,
        // RFC 5092): fetched decoded from that server where it's one of
        // your accounts' (URLFETCH … BINARY, RFC 5524), and saved.
        if url
            .get(..7)
            .is_some_and(|p| p.eq_ignore_ascii_case("imap://"))
        {
            self.menu = None;
            self.open_imap_link(url, cx);
            return;
        }
        self.menu = None;
        let url = if self.clean_links {
            crate::manage::tracking::clean_url(&url).unwrap_or(url)
        } else {
            url
        };
        let Some(parsed) = crate::display::html::openable_url(&url) else {
            self.notice(t!("links-picacho-only-opens-web-and-email"), true, cx);
            return;
        };
        let web = parsed.scheme() != "mailto";
        // The other site the link's text names, as written or once cleaned.
        let says = web
            .then(|| {
                let html = html?;
                url::Url::parse(&url)
                    .ok()
                    .and_then(|written| shown_elsewhere(html, &written))
                    .or_else(|| shown_elsewhere(html, &parsed))
            })
            .flatten();
        self.links.says = says.map(|shown| (parsed.to_string(), shown));
        if web
            && self.mobile.on
            && self.links.warn
            && !self.links.trusts(&parsed)
            && let Some(site) = site(&parsed)
        {
            self.links.shown += 1;
            self.links.confirm = Some(LinkConfirm {
                url: parsed.to_string(),
                site,
                key: self.links.shown,
            });
            cx.notify();
            return;
        }
        // On a desktop, only a link with a known trick is held back.
        if web
            && !self.mobile.on
            && (!link_dangers(&parsed).is_empty() || self.links.says.is_some())
            && !self.links.trusts(&parsed)
        {
            self.modal = Some(Modal::LinkWarning(parsed.to_string()));
            cx.notify();
            return;
        }
        self.open_external(parsed.as_str(), cx);
    }

    /// Fetches the part an authorized IMAP URL names from the account
    /// whose server it's on, then asks where to save it. Nothing is sent
    /// to a server that isn't one of your accounts'.
    fn open_imap_link(&mut self, url: String, cx: &mut Context<Self>) {
        if !crate::sync::transport::fetchable_url(&url) {
            self.notice(t!("manage-extras-not-an-imap-link"), true, cx);
            return;
        }
        let Some(a) = imap_link_account(&self.accounts, &url).cloned() else {
            self.notice(t!("links-imap-link-no-account"), true, cx);
            return;
        };
        let asked = url.clone();
        self.task(
            cx,
            move |b| b.fetch_url_part(&a, &asked),
            move |this, result: anyhow::Result<Option<Vec<u8>>>, cx| match result {
                Ok(Some(bytes)) => this.save_imap_part(&url, bytes, cx),
                Ok(None) => this.notice(t!("links-imap-link-nothing"), true, cx),
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// Asks where to save a part fetched by its IMAP URL, then writes it.
    fn save_imap_part(&mut self, url: &str, bytes: Vec<u8>, cx: &mut Context<Self>) {
        let name = imap_part_name(url, &bytes);
        let start = self.save_start();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            this.task(
                cx,
                move |_| {
                    crate::sys::fs::write(target.path(), &bytes)?;
                    crate::manage::backend::opened::mark_from_internet(target.path());
                    target.commit()?;
                    Ok(())
                },
                |this, result: anyhow::Result<()>, cx| match result {
                    Ok(()) => this.notice(t!("ui-attachment-saved"), false, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            )
        });
    }

    /// Opens an event's video meeting: its link, as `Event::meeting` found
    /// it, if it is still one that may be opened (`meeting::joinable`).
    pub(super) fn join_meeting(&mut self, url: &str, cx: &mut Context<Self>) {
        self.menu = None;
        match crate::sync::ical::meeting::joinable(url) {
            Some(url) => self.open_external(&url, cx),
            None => self.notice(t!("ui-picacho-only-opens-web-and-email"), true, cx),
        }
        cx.notify();
    }

    /// Hands `url` to the system: the browser, or the mail app.
    pub(super) fn open_external(&mut self, url: &str, cx: &mut Context<Self>) {
        // GPUI's `open_url` does nothing on Android.
        #[cfg(target_os = "android")]
        if !crate::android::open_url(url) {
            self.notice(t!("links-no-app-on-this-phone-can"), true, cx);
        }
        #[cfg(not(target_os = "android"))]
        cx.open_url(url);
    }

    /// The warning's answer.
    pub(super) fn choose_link(&mut self, choice: LinkChoice, cx: &mut Context<Self>) {
        let Some(confirm) = self.links.confirm.take() else {
            return;
        };
        match choice {
            LinkChoice::Open => self.open_external(&confirm.url, cx),
            LinkChoice::TrustAndOpen => {
                if !self.links.trusted.contains(&confirm.site) {
                    self.links.trusted.push(confirm.site.clone());
                    self.links.trusted.sort();
                    self.save_trusted();
                }
                self.notice(
                    t!("links-links-to-open-without-asking", site = confirm.site),
                    false,
                    cx,
                );
                self.open_external(&confirm.url, cx);
            }
            LinkChoice::Copy => {
                cx.write_to_clipboard(ClipboardItem::new_string(confirm.url));
                self.notice(t!("links-link-copied"), false, cx);
            }
            LinkChoice::Cancel => {}
        }
        cx.notify();
    }

    pub(super) fn set_link_warnings(&mut self, on: bool, cx: &mut Context<Self>) {
        self.links.warn = on;
        self.backend
            .store
            .set_preference_soon(WARN_PREFERENCE, if on { "true" } else { "false" });
        cx.notify();
    }

    pub(super) fn untrust_site(&mut self, site: &str, cx: &mut Context<Self>) {
        self.links.trusted.retain(|s| s != site);
        self.save_trusted();
        cx.notify();
    }

    fn save_trusted(&self) {
        if let Ok(json) = serde_json::to_string(&self.links.trusted) {
            self.backend
                .store
                .set_preference_soon(TRUSTED_PREFERENCE, &json);
        }
    }

    /// The address of the link under the pointer, at the bottom left of
    /// the mail view, as a browser shows it (desktop).
    pub(super) fn link_status(&self) -> Option<AnyElement> {
        if self.mobile.on {
            return None;
        }
        let url = self.links.hovered.as_deref()?;
        Some(link_status_pill(url, self.colors()))
    }
}

/// The account an IMAP URL's part is fetched through: one whose IMAP
/// server is the URL's host, the one signing in as the URL's user where
/// several are. Its port isn't compared: URLs name a server's IMAP port
/// (143), while accounts often use its TLS port.
pub(super) fn imap_link_account<'a>(accounts: &'a [Account], url: &str) -> Option<&'a Account> {
    let parsed = url::Url::parse(url).ok()?;
    let host = parsed.host_str()?.trim_end_matches('.');
    let user = crate::manage::subscriptions::percent_decoded(parsed.username());
    let user = user.split(';').next().unwrap_or_default();
    let on_host: Vec<&Account> = accounts
        .iter()
        .filter(|a| {
            a.imap()
                && a.incoming_host
                    .trim_end_matches('.')
                    .eq_ignore_ascii_case(host)
        })
        .collect();
    on_host
        .iter()
        .find(|a| !user.is_empty() && a.login().eq_ignore_ascii_case(user))
        .or_else(|| on_host.first())
        .copied()
}

/// A name for a part fetched by its IMAP URL: `part-` and its section
/// (`;SECTION=1.2`), with an extension for what it looks like.
pub(super) fn imap_part_name(url: &str, bytes: &[u8]) -> String {
    let lower = url.to_ascii_lowercase();
    let section = lower
        .find(";section=")
        .map(|at| &url[at + 9..])
        .and_then(|rest| rest.split(['/', ';', '?', '#']).next())
        // Only a section's numbers reach the name.
        .filter(|s| {
            s.len() <= 32
                && s.split('.')
                    .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
    let extension = if bytes.starts_with(b"%PDF-") {
        "pdf"
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "png"
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        "jpg"
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        "gif"
    } else if bytes.starts_with(b"PK\x03\x04") {
        "zip"
    } else if !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok() {
        "txt"
    } else {
        "bin"
    };
    match section {
        Some(section) => format!("part-{section}.{extension}"),
        None => format!("message.{extension}"),
    }
}

/// A link's address over the bottom left of what holds it.
pub(super) fn link_status_pill(url: &str, c: Colors) -> AnyElement {
    let shown = url.strip_prefix("mailto:").unwrap_or(url).to_owned();
    div()
        .id("link-status")
        .debug_selector(|| "link-status".into())
        .absolute()
        .left(px(6.))
        .bottom(px(6.))
        .max_w(relative(0.7))
        .px_2()
        .py(px(3.))
        .rounded(px(radius_sm()))
        .bg(rgb(c.raised))
        .border_1()
        .border_color(rgb(c.border))
        .shadow_md()
        .text_size(c.ts(12.))
        .text_color(rgb(c.muted))
        .truncate()
        .child(shown)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    fn url(s: &str) -> url::Url {
        url::Url::parse(s).unwrap()
    }

    #[test]
    fn link_warnings_stress_the_registered_name() {
        assert_eq!(
            split_registered("paypal.com.evil.co.uk"),
            ("paypal.com.", "evil.co.uk")
        );
        assert_eq!(split_registered("example.com"), ("", "example.com"));
    }

    #[test]
    fn sites_are_hosts_without_www() {
        assert_eq!(
            site(&url("https://www.Example.com/a")).as_deref(),
            Some("example.com")
        );
        assert_eq!(
            site(&url("https://mail.example.com")).as_deref(),
            Some("mail.example.com")
        );
    }

    #[test]
    fn trusting_a_site_trusts_the_sites_under_it() {
        let links = LinkSafety {
            warn: true,
            trusted: vec!["example.com".into()],
            confirm: None,
            hovered: None,
            says: None,
            shown: 0,
        };
        assert!(links.trusts(&url("https://example.com/x")));
        assert!(links.trusts(&url("https://login.example.com/x")));
        assert!(!links.trusts(&url("https://example.com.evil.net/x")));
        assert!(!links.trusts(&url("https://notexample.com/x")));
    }

    #[test]
    fn shared_suffixes_trust_only_themselves() {
        assert_eq!(
            site(&url("https://www.example.com/")).unwrap(),
            "example.com"
        );
        assert_eq!(
            site(&url("https://www.blogspot.com/")).unwrap(),
            "www.blogspot.com"
        );
        let links = LinkSafety {
            warn: true,
            trusted: vec!["blogspot.com".into(), "www.github.io".into()],
            confirm: None,
            hovered: None,
            says: None,
            shown: 0,
        };
        assert!(links.trusts(&url("https://blogspot.com/")));
        assert!(links.trusts(&url("https://www.blogspot.com/")));
        assert!(!links.trusts(&url("https://someone.blogspot.com/")));
        assert!(links.trusts(&url("https://www.github.io/")));
        assert!(!links.trusts(&url("https://attacker.github.io/")));
    }

    #[test]
    fn link_text_naming_another_site_is_caught() {
        let html = r#"<p><a href="https://evil.example.net/login">https://www.mybank.com/login</a>
            <a href='https://login.mybank.com/x'>www.mybank.com</a>
            <a href="https://evil.example.net/b">Sign in to your account</a>
            <a href=https://evil.example.net/c><b>mybank.com</b></a>
            <a href="https://evil.example.net/d">v1.2</a>
            <a href="https://evil.example.net/e">co.uk</a>"#;
        assert_eq!(
            shown_elsewhere(html, &url("https://evil.example.net/login")).as_deref(),
            Some("www.mybank.com")
        );
        // Another name under the same registered one is the same site.
        assert_eq!(
            shown_elsewhere(html, &url("https://login.mybank.com/x")),
            None
        );
        // Text that names no site isn't checked.
        assert_eq!(
            shown_elsewhere(html, &url("https://evil.example.net/b")),
            None
        );
        assert_eq!(
            shown_elsewhere(html, &url("https://evil.example.net/c")).as_deref(),
            Some("mybank.com")
        );
        assert_eq!(
            shown_elsewhere(html, &url("https://evil.example.net/d")),
            None
        );
        assert_eq!(
            shown_elsewhere(html, &url("https://evil.example.net/e")),
            None
        );
        // Links not in the email aren't.
        assert_eq!(shown_elsewhere(html, &url("https://other.example/")), None);
        // Look-alike letters in the text are shown as they read.
        let html = r#"<a href="https://evil.example.net/">https://xn--pple-43d.com</a>"#;
        assert_eq!(
            shown_elsewhere(html, &url("https://evil.example.net/")).as_deref(),
            Some("\u{0430}pple.com")
        );
    }

    #[test]
    fn known_tricks_are_named() {
        assert!(link_dangers(&url("https://example.com/")).is_empty());
        assert_eq!(link_dangers(&url("http://example.com/")).len(), 1);
        assert_eq!(link_dangers(&url("https://192.168.1.1/")).len(), 1);
        assert_eq!(link_dangers(&url("https://xn--pple-43d.com/")).len(), 1);
        // A name in its own language isn't a trick.
        assert!(link_dangers(&url("https://xn--e1afmkfd.xn--p1ai/")).is_empty());
        assert!(link_dangers(&url("https://xn--r8jz45g.jp/")).is_empty());
        assert_eq!(link_dangers(&url("https://bank.com@evil.net/")).len(), 1);
    }
}

/// A `mailto:` link's parts (RFC 6068): recipients and the fields a new
/// message takes from it, percent-decoded.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Mailto {
    pub(super) to: String,
    pub(super) cc: String,
    pub(super) bcc: String,
    pub(super) subject: String,
    pub(super) body: String,
    pub(super) in_reply_to: String,
}
impl Mailto {
    pub(super) fn parse(link: &str) -> Option<Self> {
        let rest = link
            .get(7..)
            .filter(|_| link[..7].eq_ignore_ascii_case("mailto:"))?;
        let (to, query) = rest.split_once('?').unwrap_or((rest, ""));
        let decode = crate::manage::subscriptions::percent_decoded;
        let one_line =
            |s: String| -> String { s.chars().filter(|c| !matches!(c, '\r' | '\n')).collect() };
        let mut out = Self {
            to: one_line(decode(to)),
            ..Self::default()
        };
        let add = |list: &mut String, value: String| {
            if !list.is_empty() {
                list.push_str(", ");
            }
            list.push_str(&one_line(value));
        };
        for pair in query.split('&').filter(|p| !p.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let value = decode(value);
            match key.to_ascii_lowercase().as_str() {
                "to" => add(&mut out.to, value),
                "cc" => add(&mut out.cc, value),
                "bcc" => add(&mut out.bcc, value),
                "subject" => out.subject = one_line(value),
                // CRLF in the body is its line breaks (§2).
                "body" => out.body = value.replace("\r\n", "\n"),
                "in-reply-to" => out.in_reply_to = one_line(value),
                _ => {}
            }
        }
        (!out.to.is_empty() || !out.subject.is_empty() || !out.body.is_empty()).then_some(out)
    }
}

#[cfg(test)]
mod mailto_tests {
    use super::Mailto;
    #[test]
    fn mailto_links_fill_a_new_message() {
        let m = Mailto::parse("mailto:ana@example.org,bo@x.se?cc=cy@x.se&subject=Hi%20there&body=Line%201%0D%0ALine%202&x-evil=1").unwrap();
        assert_eq!(m.to, "ana@example.org,bo@x.se");
        assert_eq!(m.cc, "cy@x.se");
        assert_eq!(m.subject, "Hi there");
        assert_eq!(m.body, "Line 1\nLine 2");
        assert_eq!(
            Mailto::parse("mailto:?subject=x%0D%0ABcc:%20y")
                .unwrap()
                .subject,
            "xBcc: y"
        );
        assert!(Mailto::parse("https://x").is_none());
    }
}

#[cfg(test)]
mod imap_link_tests {
    use super::{imap_link_account, imap_part_name};
    use crate::manage::model::{Account, Provider};

    fn account(id: &str, host: &str, user: &str) -> Account {
        let mut a = Account::new(Provider::Imap);
        a.id = id.into();
        a.email = format!("{user}@example.com");
        a.username = user.into();
        a.incoming_host = host.into();
        a
    }

    #[test]
    fn imap_links_go_to_the_account_on_their_server() {
        let accounts = [
            account("a", "mail.example.com", "joe"),
            account("b", "MAIL.example.com.", "ana"),
            account("c", "imap.other.org", "joe"),
        ];
        let url = |user: &str, host: &str| {
            format!(
                "imap://{user}@{host}/INBOX/;UID=20/;SECTION=1.2;URLAUTH=anonymous:internal:91354a473744909de610943775f92038"
            )
        };
        let found = |u: &str| imap_link_account(&accounts, u).map(|a| a.id.as_str());
        assert_eq!(found(&url("ana", "mail.example.com")), Some("b"));
        assert_eq!(found(&url("joe", "mail.example.com")), Some("a"));
        // Someone else's URL on the same server: the first account there.
        assert_eq!(found(&url("zed", "mail.example.com")), Some("a"));
        assert_eq!(found(&url("joe", "imap.other.org")), Some("c"));
        // A server none of the accounts is on: none of them is asked.
        assert_eq!(found(&url("joe", "evil.example.net")), None);
        assert_eq!(found("imap:///INBOX"), None);
    }

    #[test]
    fn fetched_parts_are_named_by_section_and_content() {
        let url = "imap://joe@x/INBOX/;UID=2/;SECTION=1.2;URLAUTH=anonymous:internal:ab";
        assert_eq!(imap_part_name(url, b"%PDF-1.7"), "part-1.2.pdf");
        assert_eq!(imap_part_name(url, b"hello"), "part-1.2.txt");
        assert_eq!(imap_part_name(url, b"\x00\x01"), "part-1.2.bin");
        assert_eq!(
            imap_part_name(
                "imap://x/INBOX/;UID=2;URLAUTH=a:b:c",
                b"\x89PNG\r\n\x1a\nrest"
            ),
            "message.png"
        );
        // Nothing from the URL but digits and dots reaches the name.
        assert_eq!(
            imap_part_name("imap://x/INBOX/;UID=2/;SECTION=../../etc;URLAUTH=a", b"x"),
            "message.txt"
        );
    }
}
