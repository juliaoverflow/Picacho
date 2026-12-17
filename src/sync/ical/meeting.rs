//! Video meetings an event can be joined at: Zoom, Google Meet, Microsoft
//! Teams, Jitsi Meet, Webex, BigBlueButton and Proton Meet links, found where calendars
//! and invitations put them. In order: CONFERENCE (RFC 7986 §5.11), the
//! properties Google, Microsoft and Proton add (`X-GOOGLE-CONFERENCE`…),
//! then links in LOCATION, URL, DESCRIPTION and its HTML (`X-ALT-DESC`).
//!
//! Only `https` links are offered; a CONFERENCE (which says it is a way
//! to join) may name another service, the text only one of those known,
//! so a link to anything else in the notes is never taken for a meeting.
use super::{Event, param, split_line, unescape, unfold};

/// The services Picacho tells apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    Zoom,
    GoogleMeet,
    Teams,
    Jitsi,
    Webex,
    BigBlueButton,
    ProtonMeet,
}

impl Service {
    /// Its name, as its maker writes it (not translated).
    pub fn name(self) -> &'static str {
        match self {
            Service::Zoom => "Zoom",
            Service::GoogleMeet => "Google Meet",
            Service::Teams => "Microsoft Teams",
            Service::Jitsi => "Jitsi Meet",
            Service::Webex => "Webex",
            Service::BigBlueButton => "BigBlueButton",
            Service::ProtonMeet => "Proton Meet",
        }
    }
}

/// A meeting to join: where, and on which service (None: a CONFERENCE on
/// one Picacho doesn't know).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meeting {
    pub url: String,
    pub service: Option<Service>,
}

impl Meeting {
    /// What its button says: "Join Zoom", or "Join Meeting".
    pub fn label(&self) -> String {
        join_label(self.service.map_or("", Service::name))
    }
}

/// What a Join button says for a meeting on `service` (its name, as
/// `Service::name` gives it; empty for one Picacho doesn't know).
pub fn join_label(service: &str) -> String {
    if service.is_empty() {
        t!("sync-ical-join-meeting").to_owned()
    } else {
        t!("sync-ical-join-service", service = service)
    }
}

/// The longest link offered: meeting links are far shorter, and one
/// travels in notifications' targets and widget links.
const MOST_URL: usize = 2048;

/// Properties that name the meeting outright, as some calendars write
/// them besides (or instead of) CONFERENCE.
const MEETING_PROPERTIES: [&str; 4] = [
    "X-GOOGLE-CONFERENCE",
    "X-MICROSOFT-SKYPETEAMSMEETINGURL",
    "X-PM-CONFERENCE-URL",
    "X-ZOOM-MEETING-URL",
];

/// `url` if it is a link that may be opened as a meeting's: `https`, a
/// host, no user name or password (`https://zoom.us@elsewhere`), bounded,
/// with nothing but the link's own characters. As the URL crate writes it.
pub fn joinable(url: &str) -> Option<String> {
    let url = url.trim();
    if url.is_empty()
        || url.len() > MOST_URL
        || url.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    let parsed = url::Url::parse(url).ok()?;
    (parsed.scheme() == "https"
        && parsed.host_str().is_some_and(|h| !h.is_empty())
        && parsed.username().is_empty()
        && parsed.password().is_none())
    .then(|| parsed.to_string())
    .filter(|u| u.len() <= MOST_URL)
}

/// The meeting `url` is a link to, if it's one of a known service.
/// Outlook's Safe Links and Google's redirects are looked through.
pub fn meeting_at(url: &str) -> Option<Meeting> {
    let url = unwrapped(&joinable(url)?)?;
    let parsed = url::Url::parse(&url).ok()?;
    Some(Meeting {
        service: Some(service_of(&parsed)?),
        url,
    })
}

/// The link a redirector hides (`…safelinks.protection.outlook.com/?url=`,
/// `google.com/url?q=`), else `url` itself.
fn unwrapped(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    let host = parsed.host_str().unwrap_or("");
    let key = if under(host, "safelinks.protection.outlook.com") {
        "url"
    } else if (host == "www.google.com" || host == "google.com") && parsed.path() == "/url" {
        "q"
    } else {
        return Some(url.to_owned());
    };
    let inner = parsed.query_pairs().find(|(k, _)| k == key)?.1.into_owned();
    joinable(&inner)
}

/// Whether `host` is `domain` or one of its subdomains.
fn under(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|rest| rest.ends_with('.'))
}

/// `aaa-bbbb-ccc`: lowercase letters in groups of `sizes`, joined by
/// dashes, as Google Meet's codes and BigBlueButton's room ids are.
fn code(s: &str, sizes: &[usize], digits: bool) -> bool {
    let groups: Vec<&str> = s.split('-').collect();
    groups.len() == sizes.len()
        && groups.iter().zip(sizes).all(|(g, n)| {
            g.len() == *n
                && g.chars()
                    .all(|c| c.is_ascii_lowercase() || (digits && c.is_ascii_digit()))
        })
}

/// Which service an `https` link is a meeting on, by its host and path.
fn service_of(url: &url::Url) -> Option<Service> {
    let host = url.host_str()?.to_ascii_lowercase();
    let host = host.as_str();
    let segments: Vec<String> = url
        .path_segments()
        .map(|s| {
            s.filter(|s| !s.is_empty())
                .map(str::to_ascii_lowercase)
                .collect()
        })
        .unwrap_or_default();
    let first = segments.first().map(String::as_str).unwrap_or("");
    let second = segments.get(1).map(String::as_str).unwrap_or("");
    if under(host, "zoom.us") || under(host, "zoomgov.com") {
        // Meetings (j), personal links (my), webinars (w, s), the web
        // client (wc); not the site's own pages.
        return (matches!(first, "j" | "my" | "w" | "s" | "wc") && !second.is_empty())
            .then_some(Service::Zoom);
    }
    if host == "meet.proton.me" {
        let join = |s: &str| s.starts_with("id-") && s.len() > 3;
        let meeting = match (first, second) {
            ("join", id) => join(id),
            ("guest", "join") => segments.get(2).is_some_and(|id| join(id)),
            _ => false,
        };
        return meeting.then_some(Service::ProtonMeet);
    }
    if host == "meet.google.com" {
        return (code(first, &[3, 4, 3], false) || (first == "lookup" && !second.is_empty()))
            .then_some(Service::GoogleMeet);
    }
    if under(host, "teams.microsoft.com")
        || under(host, "teams.live.com")
        || under(host, "teams.microsoft.us")
        || host == "teams.cloud.microsoft"
    {
        let meeting = match (first, second) {
            ("l", "meetup-join" | "meet") => segments.len() > 2,
            ("meet", id) => !id.is_empty(),
            _ => false,
        };
        return meeting.then_some(Service::Teams);
    }
    if host == "meet.jit.si"
        || under(host, "8x8.vc")
        || host.starts_with("jitsi.")
        || host.starts_with("meet.jitsi.")
        || host.contains(".jitsi.")
    {
        // A room's name, not one of the server's files.
        return (!first.is_empty() && !segments.iter().any(|s| s.contains('.')))
            .then_some(Service::Jitsi);
    }
    if under(host, "webex.com") {
        let site = !matches!(
            host,
            "webex.com" | "www.webex.com" | "help.webex.com" | "blog.webex.com"
        );
        let meeting = matches!(
            first,
            "meet" | "join" | "j.php" | "m" | "wbxmjs" | "webappng"
        ) || segments.iter().any(|s| s == "j.php" || s == "meet");
        return (meeting && (site || matches!(first, "meet" | "join"))).then_some(Service::Webex);
    }
    // BigBlueButton runs on servers of its own: told by its API's path,
    // Greenlight's room links (`/b/abc-def-ghi`, `/rooms/abc-def-ghi/join`),
    // or a server named for it.
    let room = |s: &str| code(s, &[3, 3, 3], true) || code(s, &[3, 3, 3, 3], true);
    let bbb_host = host
        .split('.')
        .next()
        .is_some_and(|label| matches!(label, "bbb" | "bigbluebutton"));
    let greenlight = segments
        .windows(2)
        .any(|w| (w[0] == "b" || w[0] == "rooms") && room(&w[1]));
    if segments.iter().any(|s| s == "bigbluebutton")
        || greenlight
        || (bbb_host && !first.is_empty())
    {
        return Some(Service::BigBlueButton);
    }
    None
}

/// Each `https` link written in `text`, as written: up to a space, a
/// quote or an angle bracket, less the punctuation of the sentence around
/// it (a trailing full stop, an unmatched closing bracket).
fn links_in(text: &str) -> impl Iterator<Item = String> + '_ {
    let lower = text.to_ascii_lowercase();
    let starts: Vec<usize> = lower.match_indices("https://").map(|(i, _)| i).collect();
    starts.into_iter().filter_map(move |i| {
        let rest = &text[i..];
        let end = rest
            .find(|c: char| {
                c.is_whitespace()
                    || c.is_control()
                    || matches!(
                        c,
                        '<' | '>' | '"' | '\'' | '`' | '|' | '\\' | '^' | '{' | '}'
                    )
            })
            .unwrap_or(rest.len());
        let mut link = &rest[..end];
        loop {
            let trimmed = link.trim_end_matches(['.', ',', ';', ':', '!', '?', '*']);
            let trimmed = match trimmed.chars().last() {
                Some(')') if trimmed.matches('(').count() < trimmed.matches(')').count() => {
                    &trimmed[..trimmed.len() - 1]
                }
                Some(']') if trimmed.matches('[').count() < trimmed.matches(']').count() => {
                    &trimmed[..trimmed.len() - 1]
                }
                _ => trimmed,
            };
            if trimmed.len() == link.len() {
                break;
            }
            link = trimmed;
        }
        (link.len() > "https://".len()).then(|| link.to_owned())
    })
}

/// The first meeting of a known service linked to in `text`.
fn meeting_in(text: &str) -> Option<Meeting> {
    links_in(text).find_map(|l| meeting_at(&l))
}

impl Event {
    /// The video meeting the event is joined at, if it names one (see the
    /// module's documentation for where it's looked for).
    pub fn meeting(&self) -> Option<Meeting> {
        // Ways to join it, said outright: video ones first.
        let mut said: Vec<&str> = Vec::new();
        let video = |features: &[String]| features.iter().any(|f| f == "VIDEO");
        said.extend(
            self.conferences
                .iter()
                .filter(|c| video(&c.features))
                .map(|c| c.uri.as_str()),
        );
        said.extend(
            self.conferences
                .iter()
                .filter(|c| !video(&c.features))
                .map(|c| c.uri.as_str()),
        );
        let mut properties = Vec::new();
        let mut html = Vec::new();
        let mut depth = 0;
        for line in unfold(&self.kept) {
            let upper = line.to_ascii_uppercase();
            if upper.starts_with("BEGIN:") {
                depth += 1;
            } else if upper.starts_with("END:") {
                depth -= 1;
            } else if depth == 0
                && let Some((name, params, value)) = split_line(&line)
            {
                if MEETING_PROPERTIES.contains(&name.as_str()) {
                    properties.push(value.trim().to_owned());
                } else if name == "X-ALT-DESC"
                    && param(&params, "FMTTYPE")
                        .is_some_and(|t| t.eq_ignore_ascii_case("text/html"))
                {
                    html.push(unescape(&value).replace("&amp;", "&"));
                }
            }
        }
        said.extend(properties.iter().map(String::as_str));
        if let Some(m) = said.iter().find_map(|u| meeting_at(u)) {
            return Some(m);
        }
        // A conference on a service Picacho doesn't know is still one; a
        // phone number or chat (`tel:`, `sip:`, `xmpp:`) isn't joined here.
        if let Some(url) = said.iter().find_map(|u| joinable(u)) {
            return Some(Meeting { url, service: None });
        }
        [&self.location, &self.url, &self.description]
            .into_iter()
            .chain(html.iter())
            .find_map(|text| meeting_in(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::ical::Conference;

    fn found(text: &str) -> Option<(Option<Service>, String)> {
        meeting_in(text).map(|m| (m.service, m.url))
    }

    #[test]
    fn every_service_is_told_by_its_links() {
        for (link, service) in [
            (
                "https://us02web.zoom.us/j/81234567890?pwd=abcDEF123",
                Service::Zoom,
            ),
            ("https://zoom.us/my/ana.lopez", Service::Zoom),
            ("https://agency.zoomgov.com/j/1601234567", Service::Zoom),
            ("https://meet.google.com/abc-defg-hij", Service::GoogleMeet),
            (
                "https://meet.google.com/lookup/teamsync",
                Service::GoogleMeet,
            ),
            (
                "https://teams.microsoft.com/l/meetup-join/19%3ameeting_NjA%40thread.v2/0?context=%7b%7d",
                Service::Teams,
            ),
            (
                "https://teams.microsoft.com/meet/23456789012?p=Ab12Cd",
                Service::Teams,
            ),
            ("https://teams.live.com/meet/9876543210", Service::Teams),
            ("https://meet.jit.si/PicachoWeeklyPlanning", Service::Jitsi),
            ("https://jitsi.example.org/standup", Service::Jitsi),
            ("https://8x8.vc/vpaas-magic-cookie-1/Room", Service::Jitsi),
            (
                "https://acme.webex.com/acme/j.php?MTID=m1234",
                Service::Webex,
            ),
            ("https://acme.webex.com/meet/ana", Service::Webex),
            (
                "https://meet.proton.me/join/id-Ab3dE5gH9k#pwd-Q7wErT9yUi0p",
                Service::ProtonMeet,
            ),
            (
                "https://meet.proton.me/guest/join/id-Ab3dE5gH9k#pwd-Q7wErT9yUi0p",
                Service::ProtonMeet,
            ),
            (
                "https://bbb.example.edu/b/ana-x7k-q2p",
                Service::BigBlueButton,
            ),
            (
                "https://greenlight.example.org/rooms/abc-123-def/join",
                Service::BigBlueButton,
            ),
            (
                "https://conf.example.org/bigbluebutton/api/join?meetingID=1&checksum=2",
                Service::BigBlueButton,
            ),
        ] {
            assert_eq!(
                meeting_at(link).and_then(|m| m.service),
                Some(service),
                "{link}"
            );
        }
        for link in [
            "https://zoom.us/pricing",
            "https://zoom.us/",
            "https://meet.google.com/",
            "https://meet.google.com/new",
            "https://teams.microsoft.com/downloads",
            "https://www.webex.com/pricing.html",
            "https://meet.jit.si/",
            "https://meet.jit.si/static/close.html",
            "https://example.com/j/123",
            "https://zoom.us.example.com/j/123",
            "https://notzoom.us/j/123",
            "http://zoom.us/j/81234567890",
            "https://zoom.us@evil.example/j/1",
            "https://user:pass@zoom.us/j/1",
            "zoommtg://zoom.us/join?confno=1",
        ] {
            assert_eq!(meeting_at(link), None, "{link}");
        }
    }

    #[test]
    fn links_are_cut_from_the_text_around_them() {
        let text = "Join Zoom Meeting\nhttps://us02web.zoom.us/j/812?pwd=x.\nMeeting ID: 812";
        assert_eq!(
            found(text),
            Some((
                Some(Service::Zoom),
                "https://us02web.zoom.us/j/812?pwd=x".into()
            ))
        );
        // Outlook's text form of a Teams invitation.
        let text = "Microsoft Teams meeting\nClick here to join the meeting<https://teams.microsoft.com/l/meetup-join/19%3a1/0?context=x>\n";
        assert_eq!(
            found(text).map(|f| f.1),
            Some("https://teams.microsoft.com/l/meetup-join/19%3a1/0?context=x".into())
        );
        assert_eq!(
            found("(on Meet: https://meet.google.com/abc-defg-hij)").map(|f| f.1),
            Some("https://meet.google.com/abc-defg-hij".into())
        );
        assert_eq!(
            found("HTTPS://MEET.JIT.SI/Room, then lunch").map(|f| f.1),
            Some("https://meet.jit.si/Room".into())
        );
        // The meeting, not the first link.
        assert_eq!(
            found("Agenda: https://docs.example.com/a — call: https://meet.jit.si/Room")
                .map(|f| f.1),
            Some("https://meet.jit.si/Room".into())
        );
        assert_eq!(found("See https://example.com/notes and zoom.us/j/1"), None);
        // Safe Links rewritten by Outlook.
        let safe = "https://nam12.safelinks.protection.outlook.com/?url=https%3A%2F%2Fzoom.us%2Fj%2F555%3Fpwd%3Dq&data=x";
        assert_eq!(
            found(safe).map(|f| f.1),
            Some("https://zoom.us/j/555?pwd=q".into())
        );
    }

    #[test]
    fn conference_comes_first_then_the_place_then_the_notes() {
        let mut e = Event {
            location: "Room 4 / https://meet.jit.si/FromLocation".into(),
            description: "Zoom: https://zoom.us/j/1234".into(),
            ..Default::default()
        };
        assert_eq!(e.meeting().unwrap().url, "https://meet.jit.si/FromLocation");
        e.location = "Room 4".into();
        assert_eq!(e.meeting().unwrap().service, Some(Service::Zoom));
        // Google's events from its API carry the link as URL.
        e.url = "https://meet.google.com/abc-defg-hij".into();
        assert_eq!(e.meeting().unwrap().service, Some(Service::GoogleMeet));
        // A CONFERENCE, video first, even on a service Picacho doesn't know.
        e.conferences = vec![
            Conference {
                uri: "tel:+1-555-0100".into(),
                features: vec!["PHONE".into()],
                ..Default::default()
            },
            Conference {
                uri: "https://video.example.net/r/42".into(),
                features: vec!["AUDIO".into(), "VIDEO".into()],
                ..Default::default()
            },
        ];
        let m = e.meeting().unwrap();
        assert_eq!(
            (m.service, m.url.as_str()),
            (None, "https://video.example.net/r/42")
        );
        assert_eq!(m.label(), t!("sync-ical-join-meeting"));
        e.conferences[0].uri = "https://acme.webex.com/meet/ana".into();
        assert_eq!(e.meeting().unwrap().service, Some(Service::Webex));
        // Only phones: the notes' link.
        e.conferences.clear();
        e.conferences.push(Conference {
            uri: "tel:+1-555-0100".into(),
            ..Default::default()
        });
        assert_eq!(e.meeting().unwrap().service, Some(Service::GoogleMeet));
    }

    #[test]
    fn calendars_own_properties_and_html_notes_are_read() {
        let e = Event {
            kept: "X-GOOGLE-CONFERENCE:https://meet.google.com/xyz-abcd-efg\r\n".into(),
            ..Default::default()
        };
        assert_eq!(
            e.meeting().unwrap().url,
            "https://meet.google.com/xyz-abcd-efg"
        );
        let e = Event {
            kept: "X-ALT-DESC;FMTTYPE=text/html:<a href=\"https://acme.webex.com/acme/j.php?MTID=1&amp;a=2\">Join</a>\r\n".into(),
            ..Default::default()
        };
        assert_eq!(
            e.meeting().unwrap().url,
            "https://acme.webex.com/acme/j.php?MTID=1&a=2"
        );
        // An alarm's description isn't the event's.
        let e = Event {
            kept: "BEGIN:VALARM\r\nX-GOOGLE-CONFERENCE:https://meet.google.com/xyz-abcd-efg\r\nEND:VALARM\r\n".into(),
            ..Default::default()
        };
        assert_eq!(e.meeting(), None);
    }

    #[test]
    fn only_plain_https_links_are_joinable() {
        assert!(joinable("https://video.example.net/r/42").is_some());
        for bad in [
            "",
            "http://video.example.net/r/42",
            "javascript:alert(1)",
            "https://a b.example/",
            "https://x.example/a\nb",
            "https://u@x.example/",
            "file:///etc/passwd",
        ] {
            assert_eq!(joinable(bad), None, "{bad:?}");
        }
        assert_eq!(
            joinable(&format!("https://x.example/{}", "a".repeat(MOST_URL))),
            None
        );
    }
}
