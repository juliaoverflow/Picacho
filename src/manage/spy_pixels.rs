//! Open-tracking pixels: the addresses of mail-marketing and sales-tracking
//! services that exist only to learn that a message was opened (and when,
//! how often, from where). `manage::tracking` takes tracking out of links;
//! this tells the reader's resource loader (`display/html/resources.rs`)
//! which remote images not to load even while remote content is allowed.
//!
//! Only addresses that are trackers whatever image they return are listed:
//! a service's image hosting (Mailchimp's `mcusercontent.com`, HubSpot's
//! `hubspotusercontent` hosts, SendGrid's image CDN) is not, so the
//! pictures in its mail still show. Images sized or hidden to be unseen
//! (the 1×1 beacons of services listed here or not) are found in the
//! email's markup by the reader, which knows their sizes.
use url::{Host, Url};

/// What part of a host a rule matches.
#[derive(Clone, Copy, Debug)]
enum HostRule {
    /// Any host (the path alone tells the tracker: services' own paths on
    /// the custom tracking domains their customers point at them).
    Any,
    /// This domain or any under it.
    Domain(&'static str),
    /// `t.<name><digits>.<tld>`: services that rotate through numbered
    /// domains (`t.sidekickopen87.com`).
    Numbered(&'static str),
}

/// What part of a path a rule matches, ASCII case aside.
#[derive(Clone, Copy, Debug)]
enum PathRule {
    Any,
    Prefix(&'static str),
    Exact(&'static str),
}

#[derive(Clone, Copy, Debug)]
struct Rule {
    provider: &'static str,
    host: HostRule,
    path: PathRule,
    /// A query parameter the address must have, when the path alone is
    /// shared with addresses that aren't trackers.
    param: Option<&'static str>,
}

const fn rule(provider: &'static str, host: HostRule, path: PathRule) -> Rule {
    Rule {
        provider,
        host,
        path,
        param: None,
    }
}
const fn rule_with(
    provider: &'static str,
    host: HostRule,
    path: PathRule,
    param: &'static str,
) -> Rule {
    Rule {
        provider,
        host,
        path,
        param: Some(param),
    }
}

use HostRule::{Any, Domain, Numbered};
use PathRule::{Any as AnyPath, Exact, Prefix};

/// The known open trackers. Each is a service's open-tracking (or
/// analytics-beacon) endpoint, never its image hosting.
const RULES: &[Rule] = &[
    // HubSpot: marketing mail's open pixels, on its own tracking domains
    // and its customers' (`/e2t/o/`, `/e2t/to/`), and its sales extension
    // (formerly Sidekick), on numbered domains (`/e1t/o/`).
    rule("HubSpot", Domain("hubspotemail.net"), AnyPath),
    rule("HubSpot", Domain("hubspotlinks.com"), AnyPath),
    rule("HubSpot", Domain("hubspotlinksfree.com"), AnyPath),
    rule("HubSpot", Domain("track.hubspot.com"), AnyPath),
    rule("HubSpot", Numbered("sidekickopen"), AnyPath),
    rule("HubSpot", Numbered("sigopn"), AnyPath),
    rule("HubSpot", Numbered("signaux"), AnyPath),
    rule("HubSpot", Numbered("senal"), AnyPath),
    rule("HubSpot", Any, Prefix("/e1t/o/")),
    rule("HubSpot", Any, Prefix("/e2t/o/")),
    rule("HubSpot", Any, Prefix("/e2t/to/")),
    // Mailchimp, and Mandrill (its transactional mail).
    rule(
        "Mailchimp",
        Domain("list-manage.com"),
        Prefix("/track/open"),
    ),
    rule(
        "Mailchimp",
        Domain("mandrillapp.com"),
        Prefix("/track/open"),
    ),
    rule("Mailchimp", Any, Exact("/track/open.php")),
    // SendGrid: its click and open domain, and the open path on the
    // branded link domains its customers set up.
    rule("SendGrid", Domain("ct.sendgrid.net"), AnyPath),
    rule_with("SendGrid", Any, Prefix("/wf/open"), "upn"),
    // Salesforce: Marketing Cloud's open pixel (on `click.`/`view.`
    // subdomains of the sender's own), Account Engagement (Pardot), and
    // Sales Cloud's tracked mail (an ImageServer address with an email
    // status id; without one it's a stored picture).
    rule("Salesforce", Domain("cl.exct.net"), AnyPath),
    rule("Salesforce", Any, Exact("/open.aspx")),
    rule("Salesforce", Domain("pi.pardot.com"), AnyPath),
    rule_with(
        "Salesforce",
        Any,
        Prefix("/servlet/servlet.imageserver"),
        "esid",
    ),
    // Mixmax.
    rule("Mixmax", Domain("track.mixmax.com"), AnyPath),
    rule("Mixmax", Domain("email-tracking.mixmax.com"), AnyPath),
    rule("Mixmax", Domain("trk.mixmax.com"), AnyPath),
    rule("Mixmax", Domain("mixmax.com"), Prefix("/api/track")),
    rule("Mixmax", Domain("mixmax.com"), Prefix("/e/o/")),
    // Other mail services' open pixels.
    rule("Amazon SES", Domain("awstrack.me"), Prefix("/I0/")),
    rule("Mailjet", Domain("mjt.lu"), Prefix("/oo/")),
    rule("Brevo", Any, Prefix("/tr/op/")),
    rule("Constant Contact", Domain("rs6.net"), Prefix("/on.jsp")),
    rule("Oracle Eloqua", Domain("t.eloqua.com"), AnyPath),
    rule_with("Marketo", Any, Exact("/trk"), "mid"),
    rule("Customer.io", Domain("track.customer.io"), Prefix("/e/o/")),
    rule("Klaviyo", Domain("klclick.com"), AnyPath),
    rule("Litmus", Domain("emltrk.com"), AnyPath),
    // Mail trackers people add to the mail they send.
    rule("Mailtrack", Domain("mailtrack.io"), Prefix("/trace")),
    rule("Mailtrack", Domain("mltrk.io"), AnyPath),
    rule("Yesware", Domain("t.yesware.com"), AnyPath),
    rule("Streak", Domain("mailfoogae.appspot.com"), AnyPath),
    rule("Superhuman", Domain("r.superhuman.com"), AnyPath),
    rule("Bananatag", Domain("bl-1.com"), AnyPath),
    // Web analytics beacons written into mail.
    rule("Google Analytics", Domain("google-analytics.com"), AnyPath),
    rule("Google", Domain("doubleclick.net"), AnyPath),
    rule("Meta", Domain("facebook.com"), Exact("/tr")),
];

/// The open-tracking service `url` belongs to, if it is a known one. In
/// time linear in the address's length, however long a sender makes it
/// (padding one doesn't hide it).
pub fn tracker(url: &Url) -> Option<&'static str> {
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    // Names only: an IP address is no service's tracking domain, but its
    // path may still be one's.
    let host = match url.host() {
        Some(Host::Domain(name)) => Some(name.trim_end_matches('.')),
        Some(_) => None,
        None => return None,
    };
    let path = url.path();
    RULES
        .iter()
        .find(|rule| {
            host_matches(rule.host, host)
                && path_matches(rule.path, path)
                && rule.param.is_none_or(|name| has_param(url, name))
        })
        .map(|rule| rule.provider)
}

fn host_matches(rule: HostRule, host: Option<&str>) -> bool {
    match rule {
        Any => true,
        Domain(domain) => host.is_some_and(|host| under(host, domain)),
        Numbered(name) => host.is_some_and(|host| {
            let mut labels = host.split('.');
            match (labels.next(), labels.next(), labels.next(), labels.next()) {
                (Some(first), Some(numbered), Some(_), None) => {
                    first.eq_ignore_ascii_case("t")
                        && numbered
                            .trim_end_matches(|c: char| c.is_ascii_digit())
                            .eq_ignore_ascii_case(name)
                }
                _ => false,
            }
        }),
    }
}

/// Whether `host` is `domain` or a name under it (not one merely ending
/// with the same letters: `evillist-manage.com` isn't `list-manage.com`).
fn under(host: &str, domain: &str) -> bool {
    let (host, domain) = (host.as_bytes(), domain.as_bytes());
    if host.len() < domain.len() {
        return false;
    }
    let at = host.len() - domain.len();
    host[at..].eq_ignore_ascii_case(domain) && (at == 0 || host[at - 1] == b'.')
}

fn path_matches(rule: PathRule, path: &str) -> bool {
    match rule {
        PathRule::Any => true,
        Prefix(prefix) => path
            .as_bytes()
            .get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(prefix.as_bytes())),
        Exact(exact) => path.eq_ignore_ascii_case(exact),
    }
}

fn has_param(url: &Url, name: &str) -> bool {
    url.query().is_some_and(|query| {
        query.split('&').any(|pair| {
            let key = pair.split_once('=').map_or(pair, |(key, _)| key);
            key.eq_ignore_ascii_case(name)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tracker` for an address as written (`src="…"`).
    fn tracker_str(url: &str) -> Option<&'static str> {
        Url::parse(url.trim()).ok().as_ref().and_then(tracker)
    }

    #[test]
    fn known_open_trackers_are_found() {
        for (url, provider) in [
            (
                "https://t.hubspotemail.net/e2t/to/VWhjVg2S5yZ1W3",
                "HubSpot",
            ),
            ("https://track.hubspot.com/__ptq.gif?a=1", "HubSpot"),
            (
                "https://t.sidekickopen87.com/e1t/o/5/f18dQhb0S7lC8",
                "HubSpot",
            ),
            ("https://t.SIGOPN03.com/e1t/o/5/x", "HubSpot"),
            ("https://news.example.com/e2t/o/abc", "HubSpot"),
            (
                "https://example.us12.list-manage.com/track/open.php?u=1&id=2&e=3",
                "Mailchimp",
            ),
            (
                "https://mandrillapp.com/track/open.php?u=1&id=2",
                "Mailchimp",
            ),
            ("https://u123.ct.sendgrid.net/wf/open?upn=abc", "SendGrid"),
            ("https://links.shop.example/wf/open?upn=abc", "SendGrid"),
            (
                "https://click.e.shop.example/open.aspx?ffcb10-fec5",
                "Salesforce",
            ),
            ("https://cl.exct.net/open.aspx?x=1", "Salesforce"),
            ("https://pi.pardot.com/analytics?ver=3", "Salesforce"),
            (
                "https://na1.salesforce.com/servlet/servlet.ImageServer?oid=00D&esid=018",
                "Salesforce",
            ),
            ("https://track.mixmax.com/api/track/v2/abc", "Mixmax"),
            ("https://app.mixmax.com/api/track/v2/abc", "Mixmax"),
            (
                "https://abc.r.us-east-1.awstrack.me/I0/0100/xyz",
                "Amazon SES",
            ),
            ("https://x.mjt.lu/oo/BAAAA/abc.gif", "Mailjet"),
            ("https://r20.rs6.net/on.jsp?ca=1&a=2", "Constant Contact"),
            (
                "https://s123.t.eloqua.com/e/FooterImages/FooterImage1",
                "Oracle Eloqua",
            ),
            ("https://app-ab12.marketo.com/trk?t=1&mid=MTIz", "Marketo"),
            ("https://mailtrack.io/trace/mail/abc.png", "Mailtrack"),
            ("https://mailfoogae.appspot.com/t?sender=x", "Streak"),
            (
                "https://www.google-analytics.com/collect?v=1&t=event",
                "Google Analytics",
            ),
            ("https://www.facebook.com/tr?id=1&ev=PageView", "Meta"),
        ] {
            assert_eq!(tracker_str(url), Some(provider), "{url}");
        }
    }

    #[test]
    fn services_pictures_and_lookalikes_are_not_trackers() {
        for url in [
            // The services' image hosting.
            "https://mcusercontent.com/abc/images/logo.png",
            "https://gallery.mailchimp.com/abc/images/banner.jpg",
            "https://f.hubspotusercontent00.net/hubfs/1/logo.png",
            "https://cdn.mcauto-images-production.sendgrid.net/abc/logo.png",
            "https://image.s7.exct.net/lib/abc/m/1/hero.jpg",
            "https://na1.salesforce.com/servlet/servlet.ImageServer?id=015&oid=00D",
            // Names that only end with a tracker's letters.
            "https://evillist-manage.com/track/open?u=1",
            "https://example.com/track/open.php.png",
            "https://notawstrack.me/I0/x",
            "https://t.sidekickopen.example.com/e1t/x",
            "https://www.senal.com/logo.png",
            // Paths that only start like a tracker's.
            "https://example.com/trk/logo.png",
            "https://example.com/wf/open?id=1",
            "https://www.facebook.com/tracking-is-not-tr.png",
            // Not web addresses.
            "cid:logo@example.com",
            "data:image/gif;base64,R0lGOD",
        ] {
            assert_eq!(tracker_str(url), None, "{url}");
        }
        // Mailchimp's own path on any host, an IP address's included.
        assert_eq!(
            tracker_str("http://93.184.215.14/track/open.php?u=1"),
            Some("Mailchimp")
        );
        // Padding an address doesn't hide it.
        let long = format!("https://ct.sendgrid.net/{}", "a".repeat(64 * 1024));
        assert_eq!(tracker_str(&long), Some("SendGrid"));
    }
}
