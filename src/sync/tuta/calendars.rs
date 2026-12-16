//! What Tuta keeps of each calendar in the user's settings ({M}#972's
//! group settings, {M}#968), beyond its colour, and the calendars' sharing
//! invitations:
//!
//! - A name of the user's own for a calendar someone shared with them
//!   ({M}#1020), which only they see.
//! - Default reminders ({M}#1449, Default Alarm Info {M}#1446, each a
//!   trigger such as `10M`, `1H`, `1D` or `1W`), which new events in the
//!   calendar start with.
//! - A subscribed calendar: a calendar of the user's whose events come
//!   from an iCalendar address ({M}#1468, its source URL). Tuta's servers
//!   don't read it: each app does, copying its events into the calendar
//!   (`sync_external`), which is otherwise read-only.
//! - Invitations sent and not yet answered (sys#195, listed from the
//!   calendar group's sys#228), each taken back as Tuta's apps cancel them
//!   (`groupinvitationservice` DELETE of the receiver's invitation).
//! - Invitations received (sys#1602, from the user group root's list),
//!   accepted (`groupinvitationservice` PUT) or declined (DELETE), and
//!   calendars shared with the user left (`membershipservice` DELETE of
//!   their own membership), as Tuta's apps do: never `calendarservice`
//!   DELETE, which is the owner's and deletes the calendar.
use super::{Explained, Session, ShareCapability, TutaError, block_on, capability_of};
use anyhow::{Context, Result, ensure};
use safe_email_bridge::entity::Entity;
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::keys::GroupType;

/// Group settings and their parts ({M}).
const GROUP_SETTINGS: u64 = 979;
const GROUP: u64 = 970;
const COLOR: u64 = 971;
const NAME: u64 = 1020;
const SOURCE_URL: u64 = 1468;
const DEFAULT_ALARMS: u64 = 1449;
const ALARM_TRIGGER: u64 = 1448;
/// A group's invitations sent (sys#5's list of sys#195).
const GROUP_INVITATIONS: u64 = 228;
const SENT_INVITATION: u64 = 195;
const SHARED_GROUP: u64 = 203;
const INVITEE: u64 = 1600;
const CAPABILITY: u64 = 1601;
const RECEIVED_INVITATION: u64 = 1617;
/// Invitations received: the user group root (sys#1618) lists them
/// (sys#1602), each with its shared group, the group's key and its version,
/// names, capability and group type.
const USER_GROUP_ROOT: u64 = 1618;
const ROOT_INVITATIONS: u64 = 1624;
const RECEIVED_TYPE: u64 = 1602;
const R_SHARED_GROUP: u64 = 1615;
const R_GROUP_KEY: u64 = 1609;
const R_GROUP_KEY_VERSION: u64 = 2280;
const R_GROUP_NAME: u64 = 1610;
const R_INVITER_ADDRESS: u64 = 1611;
const R_INVITER_NAME: u64 = 1612;
const R_INVITEE_ADDRESS: u64 = 1613;
const R_CAPABILITY: u64 = 1614;
const R_GROUP_TYPE: u64 = 1868;
/// The most default reminders a calendar keeps, and invitations listed.
pub const MAX_DEFAULT_ALARMS: usize = 10;
pub const MAX_INVITATIONS: usize = 200;
/// The longest name and address kept.
pub const MAX_NAME: usize = 256;
const MAX_URL: usize = 4096;
/// The most events a subscribed calendar copies.
pub const MAX_EXTERNAL_EVENTS: usize = 5000;

/// What the user's settings keep of one calendar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupSetting {
    pub group: String,
    /// `#rrggbb`.
    pub color: Option<String>,
    /// The user's own name for it.
    pub name: Option<String>,
    /// Where its events come from (a subscribed calendar).
    pub source_url: Option<String>,
    /// Default reminders, seconds before the start.
    pub default_alarms: Vec<i64>,
}

/// An invitation to a calendar, sent and not answered yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentInvitation {
    pub id: IdTuple,
    pub address: String,
    pub capability: ShareCapability,
}

/// An invitation to someone else's calendar, received and not answered.
/// Its key stays in the session: answering reads it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceivedInvitation {
    pub id: IdTuple,
    /// The calendar's group.
    pub group: String,
    /// The calendar's name, as its owner gave it.
    pub name: String,
    pub inviter_address: String,
    pub inviter_name: String,
    pub capability: ShareCapability,
}

/// Text another Tuta user wrote, as shown here: without control or
/// direction-changing characters (which could make a name read as
/// another), trimmed, at most `most` bytes cut at a character.
pub fn shown_text(text: &str, most: usize) -> String {
    let clean: String = text
        .chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
        })
        .collect();
    let clean = clean.trim();
    let mut end = clean.len().min(most);
    while !clean.is_char_boundary(end) {
        end -= 1;
    }
    clean[..end].trim_end().to_owned()
}

/// An invitation to a group of `kind` (calendars, contact lists; templates
/// are shared the same way).
fn to_a(i: &safe_email_bridge::groups::ReceivedInvitation, kind: GroupType) -> bool {
    i.group_type == Some(kind) && !i.shared_group.is_empty()
}

fn received_of(
    i: safe_email_bridge::groups::ReceivedInvitation,
    kind: GroupType,
) -> Option<ReceivedInvitation> {
    if !to_a(&i, kind) {
        return None;
    }
    Some(ReceivedInvitation {
        id: i.id,
        group: i.shared_group,
        name: shown_text(&i.shared_group_name, MAX_NAME),
        inviter_address: shown_text(&i.inviter_address, MAX_NAME),
        inviter_name: shown_text(&i.inviter_name, MAX_NAME),
        capability: i.capability.unwrap_or(ShareCapability::Read),
    })
}

/// A reminder (seconds before) as Tuta writes it: the largest whole unit.
pub fn trigger_of(seconds: i64) -> Option<String> {
    if seconds < 0 || seconds % 60 != 0 {
        return None;
    }
    let minutes = seconds / 60;
    Some(match minutes {
        0 => "0M".into(),
        m if m % (7 * 24 * 60) == 0 => format!("{}W", m / (7 * 24 * 60)),
        m if m % (24 * 60) == 0 => format!("{}D", m / (24 * 60)),
        m if m % 60 == 0 => format!("{}H", m / 60),
        m => format!("{m}M"),
    })
}

/// A Tuta trigger (`(-?\d+)(M|H|D|W)`) as seconds before the start;
/// `None` for one Picacho can't read, or after the start.
pub fn seconds_of(trigger: &str) -> Option<i64> {
    let t = trigger.trim();
    let unit = t.chars().last()?;
    let amount: i64 = t.get(..t.len() - 1)?.parse().ok()?;
    let per = match unit {
        'M' => 60,
        'H' => 3600,
        'D' => 86_400,
        'W' => 7 * 86_400,
        _ => return None,
    };
    (0..=(52 * 7 * 86_400))
        .contains(&(amount.checked_mul(per)?))
        .then(|| amount * per)
}

fn kept_text(e: &Entity, attr: u64, most: usize) -> Option<String> {
    e.str(attr)
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= most)
        .map(str::to_owned)
}

fn setting_of(g: &Entity) -> Option<GroupSetting> {
    let group = g.single_ref(GROUP)?;
    let hex = g.string(COLOR);
    let hex = hex.trim().trim_start_matches('#');
    let mut alarms: Vec<i64> = g
        .aggregates(DEFAULT_ALARMS)
        .iter()
        .filter_map(|a| seconds_of(&a.string(ALARM_TRIGGER)))
        .take(MAX_DEFAULT_ALARMS)
        .collect();
    alarms.dedup();
    Some(GroupSetting {
        group,
        color: (hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()))
            .then(|| format!("#{}", hex.to_ascii_lowercase())),
        name: kept_text(g, NAME, MAX_NAME),
        source_url: kept_text(g, SOURCE_URL, MAX_URL),
        default_alarms: alarms,
    })
}

/// A subscribed calendar's address, as kept: http(s) or webcal, with a host.
pub fn source_address(url: &str) -> Result<String> {
    let url = url.trim();
    ensure!(url.len() <= MAX_URL, t!("sync-tuta-bad-calendar-address"));
    crate::sync::feed::address(url).context(t!("sync-tuta-bad-calendar-address"))?;
    Ok(url.to_owned())
}

impl Session {
    /// The user's settings of every calendar that has any.
    pub fn group_settings(&self) -> Result<Vec<GroupSetting>> {
        block_on(async {
            let (model, wire) = self.settings_root().await?;
            let root = self.ctx.entities.decrypt(&model, &wire).await?.entity;
            Ok::<_, TutaError>(
                root.aggregates(GROUP_SETTINGS)
                    .iter()
                    .filter_map(setting_of)
                    .collect(),
            )
        })
        .explained()
    }
    /// Changes calendar `group`'s settings (made where it has none).
    fn change_group_setting(&self, group: &str, change: impl FnOnce(&mut Entity)) -> Result<()> {
        block_on(async {
            let entities = &self.ctx.entities;
            let (model, wire) = self.settings_root().await?;
            let mut root = entities.decrypt(&model, &wire).await?.entity;
            let mut settings = root.aggregates(GROUP_SETTINGS);
            let at = match settings
                .iter()
                .position(|g| g.single_ref(GROUP).as_deref() == Some(group))
            {
                Some(at) => at,
                None => {
                    let mut g = Entity::new().with(COLOR, "");
                    g.set_refs(GROUP, &[group.to_owned()]);
                    settings.push(g);
                    settings.len() - 1
                }
            };
            change(&mut settings[at]);
            root.set_aggregates(GROUP_SETTINGS, settings);
            entities.update(&model, &wire, &root).await
        })
        .explained()
    }
    /// The user's own name for a calendar shared with them (`None`: the
    /// owner's).
    pub fn set_calendar_name(&self, group: &str, name: Option<&str>) -> Result<()> {
        let name = name.map(str::trim).filter(|n| !n.is_empty());
        ensure!(
            name.is_none_or(|n| n.len() <= MAX_NAME),
            t!("sync-tuta-calendar-name-too-long")
        );
        self.change_group_setting(group, |g| {
            g.set_opt_str(NAME, name);
        })
    }
    /// A calendar's default reminders (seconds before the start).
    pub fn set_default_alarms(&self, group: &str, alarms: &[i64]) -> Result<()> {
        ensure!(
            alarms.len() <= MAX_DEFAULT_ALARMS,
            t!("sync-tuta-too-many-reminders")
        );
        let mut triggers: Vec<String> = Vec::new();
        for a in alarms {
            let t = trigger_of(*a).with_context(|| t!("sync-tuta-bad-reminder"))?;
            if !triggers.contains(&t) {
                triggers.push(t);
            }
        }
        self.change_group_setting(group, |g| {
            g.set_aggregates(
                DEFAULT_ALARMS,
                triggers
                    .into_iter()
                    .map(|t| Entity::new().with(ALARM_TRIGGER, t))
                    .collect(),
            );
        })
    }
    /// Subscribes to the calendar at `url`: a calendar of the user's named
    /// `name`, its events copied from there (`sync_external`).
    pub fn subscribe_calendar(&self, url: &str, name: &str) -> Result<super::TutaCalendar> {
        let url = source_address(url)?;
        let name = name.trim();
        ensure!(
            !name.is_empty() && name.len() <= MAX_NAME,
            t!("sync-tuta-calendar-name-too-long")
        );
        let made = self.create_calendar(name)?;
        let kept = self.change_group_setting(&made.group, |g| {
            g.set_str(SOURCE_URL, url.as_str());
        });
        if let Err(e) = kept {
            let _ = self.delete_calendar(&made.group);
            return Err(e);
        }
        Ok(made)
    }
    /// The invitations to calendar `group` sent and not answered.
    pub fn sent_invitations(&self, group: &str) -> Result<Vec<SentInvitation>> {
        block_on(async {
            let rest = self.ctx.entities.rest();
            let models = self.ctx.entities.models();
            let group_wire = rest
                .load(&models.require("sys", 5)?.clone(), None, group)
                .await?;
            let Some(list) = group_wire.single_ref(GROUP_INVITATIONS) else {
                return Ok(Vec::new());
            };
            let model = models.require("sys", SENT_INVITATION)?.clone();
            Ok::<_, TutaError>(
                rest.load_all(&model, &list)
                    .await?
                    .iter()
                    .filter_map(|i| {
                        let id = i.id_tuple(&model)?;
                        let address = kept_text(i, INVITEE, MAX_NAME)?;
                        Some(SentInvitation {
                            id,
                            address,
                            capability: capability_of(i.unsigned(CAPABILITY)),
                        })
                    })
                    .take(MAX_INVITATIONS)
                    .collect(),
            )
        })
        .explained()
    }
    /// Takes back an invitation to calendar `group` (`id`, a sent one).
    pub fn cancel_invitation(&self, group: &str, id: &IdTuple) -> Result<()> {
        block_on(async {
            let rest = self.ctx.entities.rest();
            let model = self
                .ctx
                .entities
                .models()
                .require("sys", SENT_INVITATION)?
                .clone();
            let sent = match rest.load(&model, Some(&id.list_id), &id.element_id).await {
                Ok(s) => s,
                // Answered or taken back already.
                Err(e) if matches!(e.status(), Some(404 | 410)) => return Ok(()),
                Err(e) => return Err(e),
            };
            // Only one of this calendar's.
            if sent.single_ref(SHARED_GROUP).as_deref() != Some(group) {
                return Err(TutaError::NotFound(
                    "not an invitation to this calendar".into(),
                ));
            }
            let Some(received) = sent.single_ref_tuple(RECEIVED_INVITATION) else {
                return Ok(());
            };
            safe_email_bridge::groups::GroupClient::new(&self.ctx.entities)
                .decline(&received)
                .await
        })
        .explained()
    }
    /// The invitations to other people's calendars the user hasn't
    /// answered, at most `MAX_INVITATIONS`.
    pub fn received_invitations(&self) -> Result<Vec<ReceivedInvitation>> {
        self.received_of_kind(GroupType::Calendar)
    }
    /// The invitations to other people's contact lists the user hasn't
    /// answered, at most `MAX_INVITATIONS`.
    pub fn received_list_invitations(&self) -> Result<Vec<ReceivedInvitation>> {
        self.received_of_kind(GroupType::ContactList)
    }
    fn received_of_kind(&self, kind: GroupType) -> Result<Vec<ReceivedInvitation>> {
        Ok(self
            .received()?
            .into_iter()
            .filter_map(|i| received_of(i, kind))
            .take(MAX_INVITATIONS)
            .collect())
    }
    /// As `GroupClient::received_invitations` reads them, but one that
    /// can't be decrypted or lacks a part is left out rather than failing
    /// the rest.
    fn received(&self) -> Result<Vec<safe_email_bridge::groups::ReceivedInvitation>> {
        use safe_email_bridge::crypto::AesKey;
        block_on(async {
            let entities = &self.ctx.entities;
            let models = entities.models();
            let root_model = models.require("sys", USER_GROUP_ROOT)?.clone();
            let root = entities
                .rest()
                .load_root(entities.keys().user_group_id(), &root_model)
                .await?;
            let Some(list) = root.single_ref(ROOT_INVITATIONS) else {
                return Ok(Vec::new());
            };
            let model = models.require("sys", RECEIVED_TYPE)?.clone();
            let mut out = Vec::new();
            for d in entities.load_all(&model, &list).await? {
                if d.has_errors() {
                    continue;
                }
                let e = d.entity;
                let (Some(id), Some(shared_group)) =
                    (e.id_tuple(&model), e.single_ref(R_SHARED_GROUP))
                else {
                    continue;
                };
                let Some(key) = e
                    .bytes(R_GROUP_KEY)
                    .ok()
                    .flatten()
                    .and_then(|k| AesKey::from_bytes(&k).ok())
                else {
                    continue;
                };
                out.push(safe_email_bridge::groups::ReceivedInvitation {
                    id,
                    shared_group,
                    shared_group_key: key,
                    shared_group_key_version: e.unsigned(R_GROUP_KEY_VERSION).unwrap_or(0),
                    shared_group_name: e.string(R_GROUP_NAME),
                    inviter_address: e.string(R_INVITER_ADDRESS),
                    inviter_name: e.string(R_INVITER_NAME),
                    invitee_address: e.string(R_INVITEE_ADDRESS),
                    capability: e
                        .unsigned(R_CAPABILITY)
                        .and_then(ShareCapability::from_number),
                    group_type: e.unsigned(R_GROUP_TYPE).and_then(GroupType::from_number),
                });
            }
            Ok::<_, TutaError>(out)
        })
        .explained()
    }
    /// Accepts (`accept`) or declines received invitation `id`, one to a
    /// calendar. `false` where there's no such invitation (answered
    /// already, or taken back).
    pub fn answer_invitation(&self, id: &IdTuple, accept: bool) -> Result<bool> {
        self.answer_of_kind(id, accept, GroupType::Calendar)
    }
    /// `answer_invitation`, for an invitation to a contact list.
    pub fn answer_list_invitation(&self, id: &IdTuple, accept: bool) -> Result<bool> {
        self.answer_of_kind(id, accept, GroupType::ContactList)
    }
    fn answer_of_kind(&self, id: &IdTuple, accept: bool, kind: GroupType) -> Result<bool> {
        let Some(invitation) = self
            .received()?
            .into_iter()
            .find(|i| &i.id == id && to_a(i, kind))
        else {
            return Ok(false);
        };
        let client = safe_email_bridge::groups::GroupClient::new(&self.ctx.entities);
        let answered = if accept {
            if self
                .ctx
                .entities
                .keys()
                .membership(&invitation.shared_group)
                .is_some()
            {
                // A member already: only the invitation goes.
                return block_on(client.decline(&invitation.id))
                    .explained()
                    .map(|_| true);
            }
            block_on(async {
                client.accept(&invitation).await?;
                self.ctx
                    .entities
                    .keys()
                    .refresh_memberships()
                    .await
                    .map(|_| ())
            })
            .explained()
        } else {
            block_on(client.decline(&invitation.id)).explained()
        };
        answered.map(|_| true)
    }
    /// Whether calendar `group` is the user's own (else shared with them).
    pub fn owns_calendar(&self, group: &str) -> Result<bool> {
        let keys = self.ctx.entities.keys();
        let membership = match keys.membership(group) {
            Some(m) => m,
            None => {
                block_on(keys.refresh_memberships()).explained()?;
                keys.membership(group)
                    .with_context(|| t!("sync-tuta-that-calendar-no-longer-exists"))?
            }
        };
        Ok(membership.capability.is_none())
    }
    /// Leaves calendar `group`, shared with the user: their membership
    /// goes, the calendar stays its owner's. Their own can't be left.
    pub fn leave_calendar(&self, group: &str) -> Result<()> {
        ensure!(
            !self.owns_calendar(group)?,
            t!("sync-tuta-cant-leave-own-calendar")
        );
        let me = self.ctx.entities.keys().user_id().to_owned();
        block_on(async {
            safe_email_bridge::groups::GroupClient::new(&self.ctx.entities)
                .remove_member(&me, group)
                .await?;
            self.ctx
                .entities
                .keys()
                .refresh_memberships()
                .await
                .map(|_| ())
        })
        .explained()
    }
    /// Copies a subscribed calendar's events (`text`, the iCalendar it
    /// published) into calendar `group`: events new or changed since
    /// `known` (each UID's digest as last copied) written, those gone
    /// deleted. Returns each UID's digest now.
    pub fn sync_external(
        &self,
        group: &str,
        text: &str,
        known: &std::collections::BTreeMap<String, String>,
    ) -> Result<std::collections::BTreeMap<String, String>> {
        use std::collections::BTreeMap;
        let parsed = safe_email_bridge::calendar::ics::parse(text).explained()?;
        let mut by_uid: BTreeMap<String, Vec<safe_email_bridge::calendar::CalendarEvent>> =
            BTreeMap::new();
        for e in parsed.events {
            let Some(uid) = e
                .uid
                .clone()
                .filter(|u| !u.trim().is_empty() && u.len() <= 1024)
            else {
                continue;
            };
            if by_uid.len() >= MAX_EXTERNAL_EVENTS && !by_uid.contains_key(&uid) {
                continue;
            }
            by_uid.entry(uid).or_default().push(e);
        }
        let now = chrono::Utc::now().timestamp_millis();
        let digests: BTreeMap<String, (String, String)> = by_uid
            .into_iter()
            .map(|(uid, mut events)| {
                events.sort_by_key(|e| e.recurrence_id.is_some());
                let ics = safe_email_bridge::calendar::ics::export(&events, 0, super::PRODID, now);
                let digest = super::digest(&super::strip_stamps(&ics));
                (uid, (digest, ics))
            })
            .collect();
        // What the calendar has now, by UID.
        let stored = self.events(group, 0, 4_102_444_800)?;
        let mut present: BTreeMap<String, IdTuple> = BTreeMap::new();
        for e in &stored {
            let parsed = crate::sync::ical::parse(&e.ics);
            if let Some(uid) = parsed.events.first().map(|ev| ev.uid.clone()) {
                present.insert(uid, e.id.clone());
            }
        }
        let mut out = BTreeMap::new();
        for (uid, (digest, ics)) in &digests {
            let existing = present.get(uid);
            if existing.is_some() && known.get(uid) == Some(digest) {
                out.insert(uid.clone(), digest.clone());
                continue;
            }
            self.save_event(group, ics, existing.map(|id| (group, id)))?;
            out.insert(uid.clone(), digest.clone());
        }
        for (uid, id) in &present {
            if !digests.contains_key(uid) {
                self.delete_event(group, id)?;
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "calendars_tests.rs"]
mod tests;
