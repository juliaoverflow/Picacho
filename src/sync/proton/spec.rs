//! Proton Calendar's reference values: names and addresses Proton's own
//! apps use, which Proton Calendar's API and the people on the other end
//! of an invitation expect. Each is taken from Proton's web client
//! (`ProtonMail/WebClients`), where noted; `docs/SYNCHRONIZATION.md`
//! lists them with their sources.
//!
//! Only plain values and the small, pure helpers that go with them are
//! here; the calls that use them are in `calendar.rs`.
use crate::sync::ical::Event;

/// The event JSON property (an IntBool) that says an event is an
/// invitation between two Proton users (`IsProtonProtonInvite`,
/// `packages/shared/lib/interfaces/calendar/Event.ts`).
pub const PROP_INTERNAL_INVITE_FLAG: &str = "IsProtonProtonInvite";

/// The create and update payloads' list of guests who are Proton users,
/// each with the event's session key wrapped to their address key, so
/// the event appears in their calendar at once (`AddedProtonAttendees`,
/// `interfaces/calendar/Api.ts`, `calendar/formatData.ts`).
pub const PROP_ADDED_INTERNAL_ATTENDEES: &str = "AddedProtonAttendees";

/// The property a guest's answer to an invitation between Proton users
/// carries, so the organizer's Proton Calendar takes it as already
/// recorded at Proton (`applications/calendar/.../inviteActions.ts`).
pub const ICAL_INTERNAL_REPLY_PROP: &str = "X-PM-PROTON-REPLY";
/// `ICAL_INTERNAL_REPLY_PROP` as Proton writes it: a boolean, true.
pub const ICAL_INTERNAL_REPLY_LINE: &str = "X-PM-PROTON-REPLY;VALUE=BOOLEAN:TRUE";

/// The domain of the UIDs Proton Calendar gives new events: 21 random
/// bytes in unpadded base64url (28 characters), `@proton.me`
/// (`generateProtonCalendarUID`, `calendar/helper.ts`).
pub const CALENDAR_UID_DOMAIN: &str = "proton.me";
/// The random bytes of a new UID.
const UID_RANDOM_BYTES: usize = 21;

/// Where a calendar's public links point: `<base>/calendar/v1/url/<id>/
/// calendar.ics?CacheKey=…[&PassphraseKey=…]`. Proton writes this host
/// whatever app makes the link (`calendar/sharing/shareUrl/shareUrl.ts`).
pub const CALENDAR_PUBLIC_LINK_BASE_URL: &str = "https://calendar.proton.me/api";

/// The Calendar web app's origin, which hosts booking pages:
/// `<origin>/bookings#<secret>` (`packages/calendar/bookings/store/
/// bookingsOrigin.ts`, `crypto/bookingEncryptionHelpers.ts`).
pub const BOOKING_PAGE_BASE_URL: &str = "https://calendar.proton.me";

/// The key of a booking page's "make a Proton Meet link" flag, the last of
/// the four sorted keys of its encrypted content (`withProtonMeetLink`,
/// `packages/calendar/bookings/crypto/bookingEncryptionHelpers.ts`).
pub const BOOKING_CONFERENCE_FLAG_KEY: &str = "withProtonMeetLink";

/// Proton Meet's origin: meeting links are `<origin>/join/id-<link name>
/// #pwd-<password>` (`getAppHref(…, APPS.PROTONMEET)`,
/// `packages/meet/utils/getMeetingLink.ts`).
pub const MEET_APP_BASE_URL: &str = "https://meet.proton.me";
/// Proton Meet's name, as the block in an event's notes says it
/// (`MEET_APP_NAME`, `packages/shared/lib/constants.ts`).
pub const MEET_APP_NAME: &str = "Proton Meet";
/// The HKDF info deriving a meeting's metadata key from its session key
/// (`deriveEncryptionKeyFromSessionKey`, `packages/meet/utils/cryptoUtils.ts`).
pub const MEET_INFO_METADATA_KEY: &str = "aeskey.link.meet.proton";
/// The associated data of encrypted meeting names and of participants'
/// display names (`encryptMetadataWithKey`, `encryptDisplayNameWithKey`).
pub const MEET_AAD_METADATA: &str = "metadata.meet.proton";
pub const MEET_AAD_DISPLAY_NAME: &str = "displayname.meet.proton";
/// The signature context of a meeting's password escrowed to the user's
/// key (`encryptMeetingPassword`).
pub const MEET_CTX_PASSWORD: &str = "pw.link.meet.proton";
/// The create body's flag saying a meeting was made for a Proton Calendar
/// event (`ProtonCalendar`, `packages/meet/hooks/useSaveMeeting.ts`).
pub const PROP_HOSTED_CALENDAR_FLAG: &str = "ProtonCalendar";
/// `X-PM-PROVIDER` of a Proton Meet conference
/// (`VIDEO_CONFERENCE_PROVIDER.PROTON_MEET`,
/// `packages/shared/lib/interfaces/calendar/Api.ts`).
pub const PROTON_MEET_PROVIDER: &str = "2";
/// What brackets the meeting block in an event's notes
/// (`SEPARATOR_PROTON_EVENTS`, `packages/calendar-video-conferencing/
/// videoConferencing/constants.ts`).
pub const SEPARATOR_PROTON_EVENTS: &str =
    "~-~-~-~-~-~-~%~!~%~!~%~!~%~!~%~!~%~!~%~!~%~!~%~!~%~!~%~!~%~!~%~!~-~-~-~-~-~-~";

/// The API base for calendar paths (`/calendar/…`): each Proton app calls
/// the API under its own subdomain, `/api`, as its app configuration says
/// (`packages/pack/lib/config.ts`); Calendar's is this one.
pub const CALENDAR_API_BASE_URL: &str = "https://calendar.proton.me/api";

/// `ICAL_PRODID`: the PRODID of iCalendar objects a Proton client writes,
/// `-//Proton AG//<clientID> <version>//EN`, its client ID being the
/// `<platform>-<product>` of its `x-pm-appversion`, as Proton's
/// `web-calendar` is (`calendar/vcalConfig.ts`).
pub fn ical_prodid(client_id: &str, version: &str) -> String {
    // A value from settings: no line breaks or slashes that would end the
    // PRODID's own fields.
    let clean = |s: &str| -> String {
        s.chars()
            .filter(|c| !c.is_control() && *c != '/')
            .collect::<String>()
            .trim()
            .to_owned()
    };
    format!("-//Proton AG//{} {}//EN", clean(client_id), clean(version))
}

/// A new event UID as Proton Calendar makes them.
pub fn new_uid() -> String {
    use base64::Engine as _;
    let bytes = rand::random::<[u8; UID_RANDOM_BYTES]>();
    format!(
        "{}@{CALENDAR_UID_DOMAIN}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
    )
}

/// Whether an answer (a REPLY's event) says it came from a Proton user's
/// Proton Calendar, answering an invitation between Proton users.
pub fn is_internal_reply(e: &Event) -> bool {
    e.kept
        .split("\r\n")
        .chain(e.source.split(['\r', '\n']))
        .any(is_internal_reply_line)
}

/// `ICAL_INTERNAL_REPLY_PROP` with a true value, its parameters aside.
fn is_internal_reply_line(line: &str) -> bool {
    let Some((head, value)) = line.split_once(':') else {
        return false;
    };
    let name = head.split(';').next().unwrap_or_default();
    name.trim().eq_ignore_ascii_case(ICAL_INTERNAL_REPLY_PROP)
        && value.trim().eq_ignore_ascii_case("TRUE")
}

/// A REPLY (as `ical::reply` writes it) marked as an answer between
/// Proton users: `ICAL_INTERNAL_REPLY_LINE` in its event.
pub fn with_internal_reply(reply: &str) -> String {
    if reply.lines().any(is_internal_reply_line) {
        return reply.to_owned();
    }
    match reply.find("END:VEVENT") {
        Some(at) => format!(
            "{}{ICAL_INTERNAL_REPLY_LINE}\r\n{}",
            &reply[..at],
            &reply[at..]
        ),
        None => reply.to_owned(),
    }
}

/// What a Proton Calendar address is, of those people paste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtonLink {
    /// A calendar's public link: an iCalendar feed to subscribe to.
    PublicCalendar,
    /// A booking page: for booking a time in a browser, not a calendar.
    BookingPage,
}

/// Which Proton Calendar address `url` is, if it is one.
pub fn classify_link(url: &url::Url) -> Option<ProtonLink> {
    let same_origin = |base: &str| {
        url::Url::parse(base).is_ok_and(|b| {
            b.scheme() == url.scheme()
                && b.host_str()
                    .zip(url.host_str())
                    .is_some_and(|(x, y)| x.eq_ignore_ascii_case(y))
                && b.port_or_known_default() == url.port_or_known_default()
        })
    };
    let public = url::Url::parse(CALENDAR_PUBLIC_LINK_BASE_URL).ok()?;
    let links = format!("{}/calendar/v1/url/", public.path().trim_end_matches('/'));
    if same_origin(CALENDAR_PUBLIC_LINK_BASE_URL) && url.path().starts_with(&links) {
        return Some(ProtonLink::PublicCalendar);
    }
    let path = url.path().trim_end_matches('/');
    // `/bookings`, and a signed-in user's own `/u/<n>/bookings`.
    let booking = path == "/bookings"
        || path
            .strip_prefix("/u/")
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(n, rest)| n.chars().all(|c| c.is_ascii_digit()) && rest == "bookings");
    (same_origin(BOOKING_PAGE_BASE_URL) && booking).then_some(ProtonLink::BookingPage)
}

/// Proton Calendar's colours for calendars (`ACCENT_COLORS`,
/// `packages/shared/lib/colors.ts`); the first is its default.
pub const ACCENT_COLORS: [&str; 20] = [
    "#8080FF", "#DB60D6", "#EC3E7C", "#F78400", "#936D58", "#5252CC", "#A839A4", "#BA1E55",
    "#C44800", "#54473F", "#415DF0", "#179FD9", "#1DA583", "#3CBB3A", "#B4A40E", "#273EB2",
    "#0A77A6", "#0F735A", "#258723", "#807304",
];

/// The red, green and blue of a `#RGB`, `#RRGGBB` or `#RRGGBBAA` colour.
fn rgb(color: &str) -> Option<(i32, i32, i32)> {
    let hex = color.trim().strip_prefix('#')?;
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |s: &str| i32::from_str_radix(s, 16).ok();
    match hex.len() {
        3 => {
            let d: Vec<i32> = hex
                .chars()
                .map(|c| channel(&c.to_string()).map(|v| v * 17))
                .collect::<Option<_>>()?;
            Some((d[0], d[1], d[2]))
        }
        6 | 8 => Some((
            channel(&hex[0..2])?,
            channel(&hex[2..4])?,
            channel(&hex[4..6])?,
        )),
        _ => None,
    }
}

/// The Proton colour nearest `color` (as Proton's `getClosestProtonColor`
/// picks it), or `None` for one that isn't a hex colour.
pub fn closest_color(color: &str) -> Option<&'static str> {
    let (r, g, b) = rgb(color)?;
    ACCENT_COLORS.iter().copied().min_by_key(|c| {
        let (cr, cg, cb) = rgb(c).unwrap_or_default();
        (cr - r).pow(2) + (cg - g).pow(2) + (cb - b).pow(2)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uids_are_protons() {
        let uid = new_uid();
        let (random, domain) = uid.split_once('@').unwrap();
        assert_eq!(domain, CALENDAR_UID_DOMAIN);
        assert_eq!(random.len(), 28, "{uid}");
        assert!(
            random
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
            "{uid}"
        );
        assert_ne!(new_uid(), uid);
    }

    #[test]
    fn prodid_is_protons_form() {
        assert_eq!(
            ical_prodid("web-calendar", "5.0.x"),
            "-//Proton AG//web-calendar 5.0.x//EN"
        );
        assert_eq!(
            ical_prodid("linux-pi/cacho\r\n", "1.0"),
            "-//Proton AG//linux-picacho 1.0//EN"
        );
    }

    #[test]
    fn replies_between_proton_users_are_marked_and_recognized() {
        let reply = "BEGIN:VCALENDAR\r\nMETHOD:REPLY\r\nBEGIN:VEVENT\r\nUID:a@proton.me\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let marked = with_internal_reply(reply);
        assert!(
            marked.contains("X-PM-PROTON-REPLY;VALUE=BOOLEAN:TRUE\r\nEND:VEVENT"),
            "{marked}"
        );
        assert_eq!(with_internal_reply(&marked), marked, "marked once");
        let read = Event {
            kept: "X-PM-PROTON-REPLY;VALUE=BOOLEAN:TRUE\r\n".into(),
            ..Default::default()
        };
        assert!(is_internal_reply(&read));
        let no = Event {
            kept: "X-PM-PROTON-REPLY;VALUE=BOOLEAN:FALSE\r\nX-OTHER:TRUE\r\n".into(),
            ..Default::default()
        };
        assert!(!is_internal_reply(&no));
    }

    #[test]
    fn proton_links_are_told_apart() {
        let link = |s: &str| classify_link(&url::Url::parse(s).unwrap());
        assert_eq!(
            link("https://calendar.proton.me/api/calendar/v1/url/abc/calendar.ics?CacheKey=x"),
            Some(ProtonLink::PublicCalendar)
        );
        assert_eq!(
            link("https://calendar.proton.me/bookings#c2VjcmV0"),
            Some(ProtonLink::BookingPage)
        );
        assert_eq!(
            link("https://calendar.proton.me/u/2/bookings"),
            Some(ProtonLink::BookingPage)
        );
        assert_eq!(link("https://calendar.proton.me/u/x/bookings"), None);
        assert_eq!(
            link("https://calendar.proton.me.evil.example/bookings"),
            None
        );
        assert_eq!(link("http://calendar.proton.me/bookings"), None);
        assert_eq!(link("https://example.org/api/calendar/v1/url/a"), None);
    }

    #[test]
    fn colours_come_from_protons_palette() {
        assert_eq!(closest_color("#8080ff"), Some("#8080FF"));
        assert_eq!(closest_color("#7f80fe80"), Some("#8080FF"));
        assert_eq!(closest_color("#0f0"), Some("#3CBB3A"));
        assert_eq!(closest_color("turquoise"), None);
        assert_eq!(closest_color("#12345"), None);
    }
}
