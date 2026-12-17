//! Proton Meet links for calendar events, as Proton Calendar adds them:
//! a scheduled meeting made for the event (its name the event's title,
//! encrypted with the meeting's own key; marked as made for Proton
//! Calendar), then the event carries it as Proton's apps write it:
//! `X-PM-CONFERENCE-ID;X-PM-PROVIDER=2` (the meeting's link name, in the
//! signed part), `X-PM-CONFERENCE-URL;X-PM-HOST=…` (the link, in the
//! encrypted part) and a block at the end of its notes with the link.
//!
//! A meeting link carries its password after `#`: whoever has it can join,
//! and Proton never sees it. It's kept as the event's other secrets are,
//! and never logged. The meeting's password is escrowed to the account's
//! own key, so Proton's apps can open it again.
//!
//! When the event's title changes, its write carries the new title
//! encrypted for the meeting (`VideoConferencingData.MeetEncryptedTitle`),
//! and Proton renames the meeting. Taking the link off an event leaves the
//! meeting as it is, as Proton's apps do.
use super::{Explained, Session, block_on, spec};
use crate::sync::ical::Event;
use anyhow::{Context, Result};
use protected_email_bridge::config::MeetConfig;
use protected_email_bridge::meet::{MeetClient, MeetingLink, NewMeeting, Schedule, meeting_type};
use std::sync::Arc;

/// A Proton Meet meeting as an event carries it.
#[derive(Clone, PartialEq, Eq)]
pub struct ProtonMeet {
    /// The meeting's link name (`X-PM-CONFERENCE-ID`).
    pub id: String,
    /// Its link, password and all.
    pub url: String,
    /// Who hosts it (the calendar's address).
    pub host: String,
}

impl std::fmt::Debug for ProtonMeet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProtonMeet")
            .field("id", &self.id)
            .field("host", &self.host)
            .finish_non_exhaustive()
    }
}

/// The longest title a meeting is named with, in characters (Proton's
/// event titles).
const MAX_NAME: usize = 255;
/// The longest host address taken.
const MAX_HOST: usize = 254;

/// Proton's deployment of Meet, as Proton's own apps use it.
pub fn meet_config() -> MeetConfig {
    MeetConfig {
        meet_app_base_url: spec::MEET_APP_BASE_URL.into(),
        meet_info_metadata_key: spec::MEET_INFO_METADATA_KEY.into(),
        meet_aad_metadata: spec::MEET_AAD_METADATA.into(),
        meet_aad_display_name: spec::MEET_AAD_DISPLAY_NAME.into(),
        meet_ctx_password: spec::MEET_CTX_PASSWORD.into(),
        prop_hosted_calendar_flag: spec::PROP_HOSTED_CALENDAR_FLAG.into(),
        // Picacho doesn't join meetings, so it has no chat to keep.
        meet_chat_folder_path: Vec::new(),
        sig_context_notation: super::drive::SIG_CONTEXT_NOTATION.into(),
        meet_deep_link_scheme: None,
    }
}

/// A content line's parameters: each name (uppercase) and value.
type Params = Vec<(String, String)>;

/// A content line of `kept`: its name (uppercase), its parameters and
/// its value.
fn line_parts(line: &str) -> Option<(String, Params, String)> {
    let mut quoted = false;
    let colon = line.char_indices().find_map(|(i, c)| {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => return Some(i),
            _ => {}
        }
        None
    })?;
    let mut fields = line[..colon].split(';');
    let name = fields.next()?.trim().to_ascii_uppercase();
    let params = fields
        .filter_map(|p| {
            let (k, v) = p.split_once('=')?;
            Some((
                k.trim().to_ascii_uppercase(),
                v.trim().trim_matches('"').to_owned(),
            ))
        })
        .collect();
    Some((name, params, line[colon + 1..].trim().to_owned()))
}

/// A link Proton Meet would open: its own origin, `/join/id-<name>` (or
/// the guest form) and `#pwd-<password>`, as written.
fn meet_link(url: &str) -> Option<MeetingLink> {
    let parsed = url::Url::parse(url).ok()?;
    let base = url::Url::parse(spec::MEET_APP_BASE_URL).ok()?;
    (parsed.scheme() == "https"
        && parsed.host_str() == base.host_str()
        && parsed.username().is_empty()
        && parsed.port().is_none())
    .then(|| MeetingLink::parse(url).ok())
    .flatten()
}

/// The Proton Meet meeting `e` carries, if it carries one.
pub fn event_meet(e: &Event) -> Option<ProtonMeet> {
    let mut id = None;
    let mut link = None;
    for line in e.kept.split("\r\n") {
        let Some((name, params, value)) = line_parts(line) else {
            continue;
        };
        let param = |k: &str| params.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        match name.as_str() {
            "X-PM-CONFERENCE-ID" if param("X-PM-PROVIDER") == Some(spec::PROTON_MEET_PROVIDER) => {
                id = Some(value);
            }
            "X-PM-CONFERENCE-URL" => {
                let host = param("X-PM-HOST").unwrap_or_default().to_owned();
                link = Some((value, host));
            }
            _ => {}
        }
    }
    let id = id?;
    let (url, host) = link?;
    let parsed = meet_link(&url)?;
    (parsed.link_name == id).then_some(ProtonMeet {
        id,
        url,
        host: host.chars().take(MAX_HOST).collect(),
    })
}

/// `description` without the meeting block Proton's apps add to it.
pub fn without_meet_block(description: &str) -> String {
    let sep = spec::SEPARATOR_PROTON_EVENTS;
    let mut out = description.to_owned();
    while let Some(start) = out.find(sep) {
        let Some(end) = out[start + sep.len()..].find(sep) else {
            break;
        };
        let end = start + sep.len() + end + sep.len();
        // The line break before it goes with it.
        let from = if out[..start].ends_with('\n') {
            start - 1
        } else {
            start
        };
        out.replace_range(from..end, "");
    }
    out
}

/// `description` with `m`'s block at its end, as Proton's apps write it.
fn with_meet_block(description: &str, m: &ProtonMeet) -> String {
    let sep = spec::SEPARATOR_PROTON_EVENTS;
    format!(
        "{description}\n{sep}\nJoin {}: {}\n{sep}",
        spec::MEET_APP_NAME,
        m.url
    )
}

/// `e` carrying `m` (or with `None`, no Proton Meet meeting): its
/// conference lines and the block in its notes, any before taken off.
pub fn set_event_meet(e: &mut Event, m: Option<&ProtonMeet>) {
    let mut kept: Vec<String> = e
        .kept
        .split("\r\n")
        .filter(|l| !l.is_empty())
        .filter(|l| {
            !line_parts(l)
                .is_some_and(|(n, _, _)| n == "X-PM-CONFERENCE-ID" || n == "X-PM-CONFERENCE-URL")
        })
        .map(str::to_owned)
        .collect();
    e.description = without_meet_block(&e.description);
    if let Some(m) = m {
        let host: String = m
            .host
            .chars()
            .filter(|c| !c.is_control() && !matches!(c, '"' | ';' | ':' | ','))
            .collect();
        kept.push(format!(
            "X-PM-CONFERENCE-ID;X-PM-PROVIDER={}:{}",
            spec::PROTON_MEET_PROVIDER,
            m.id
        ));
        if host.is_empty() {
            kept.push(format!("X-PM-CONFERENCE-URL:{}", m.url));
        } else {
            kept.push(format!(
                "X-PM-CONFERENCE-URL;X-PM-HOST=\"{host}\":{}",
                m.url
            ));
        }
        e.description = with_meet_block(&e.description, m);
    }
    e.kept = kept.into_iter().map(|l| format!("{l}\r\n")).collect();
}

impl Session {
    /// The account's Proton Meet client, made on first use and kept (it
    /// keeps what it derived from meetings' passwords).
    fn meet_client(&self) -> Result<Arc<MeetClient>> {
        let mut kept = self.meet.lock().unwrap();
        if let Some(m) = kept.as_ref() {
            return Ok(m.clone());
        }
        let client = Arc::new(MeetClient::new(
            self.mobile_session()?,
            Arc::new(meet_config()),
        ));
        *kept = Some(client.clone());
        Ok(client)
    }

    /// Makes a Proton Meet meeting for an event of `cal` (`title`, from
    /// `start` to `end` in `zone`), hosted by the calendar's address.
    pub fn create_event_meeting(
        &self,
        cal: &super::ProtonCalendar,
        title: &str,
        start: i64,
        end: i64,
        zone: &str,
    ) -> Result<ProtonMeet> {
        let client = self.meet_client()?;
        let name: String = title.trim().chars().take(MAX_NAME).collect();
        let zone = if zone.trim().is_empty() { "UTC" } else { zone };
        let opened = block_on(client.create_meeting(&NewMeeting {
            name,
            kind: meeting_type::SCHEDULED,
            schedule: Some(Schedule::from_unix(start, end.max(start), zone, None)),
            hosted_calendar: true,
            address_id: Some(cal.address.clone()).filter(|a| !a.is_empty()),
            ..Default::default()
        }))
        .explained()
        .context(t!("sync-proton-meet-not-made"))?;
        Ok(ProtonMeet {
            id: opened.link.link_name.clone(),
            url: opened.url(&client.cfg).to_string(),
            host: cal.email.clone(),
        })
    }

    /// `title` encrypted for the meeting `m` links to, to rename it with
    /// the event (`VideoConferencingData.MeetEncryptedTitle`); `None`
    /// where the meeting can't be opened (gone, or not reachable).
    pub(super) fn meet_title(&self, m: &ProtonMeet, title: &str) -> Option<String> {
        let client = self.meet_client().ok()?;
        let name: String = title.trim().chars().take(MAX_NAME).collect();
        let attached = block_on(client.attach_existing(&m.url, &m.host)).ok()?;
        client.encrypted_title(&attached.opened, &name).ok()
    }
}

#[cfg(test)]
#[path = "meet_tests.rs"]
mod tests;
