//! The user's own reminders on Tuta events. An event ({M}#933) names its
//! alarm infos by id only; each user's are elements of that user's alarm
//! info list (sys#1541, through the user's sys#1552), holding a trigger such
//! as `15M`. Events are read without them, so their reminders are filled in
//! here, all of a calendar's read together, before the events are exported:
//! otherwise every event read here has no reminders, and saving it back
//! (which replaces the user's alarms with the ones written) removes them.
use super::Session;
use safe_email_bridge::calendar::Trigger;
use safe_email_bridge::calendar::store::StoredEvent;
use safe_email_bridge::entity::Entity;
use safe_email_bridge::ids::IdTuple;
use std::collections::{BTreeSet, HashMap};

/// The user's alarm info list in the user record (sys#1552), and its list id.
const LIST_OF_USER: u64 = safe_email_bridge::keys::user_attr::ALARM_INFO_LIST;
const LIST: u64 = 1551;
/// A user alarm info (sys#1541), its alarm info (sys#1548) and trigger.
const USER_ALARM_INFO: u64 = 1541;
const ALARM_INFO: u64 = 1548;
const TRIGGER: u64 = 1538;
/// The most reminders kept on one event: Tuta's apps offer a handful, and
/// an event naming thousands isn't loaded whole.
pub(super) const MAX_EVENT_ALARMS: usize = 32;
/// The most alarm infos read for one calendar's events.
pub(super) const MAX_ALARMS_READ: usize = 20_000;

/// The trigger of a user alarm info, where it has one Tuta understands.
pub(super) fn trigger_of(info: &Entity) -> Option<Trigger> {
    info.aggregate(ALARM_INFO)?
        .str(TRIGGER)
        .filter(|t| !t.is_empty() && t.len() <= 16)
        .and_then(|t| Trigger::parse(t).ok())
}

/// The reminders of an event from its alarm infos: those in the user's
/// `list`, by `triggers` (element id → trigger), each once, in order.
pub(super) fn triggers_for(
    infos: &[IdTuple],
    list: &str,
    triggers: &HashMap<String, Trigger>,
) -> Vec<Trigger> {
    let mut out: Vec<Trigger> = Vec::new();
    for info in infos.iter().filter(|i| i.list_id == list) {
        if let Some(t) = triggers.get(&info.element_id)
            && !out.contains(t)
        {
            out.push(*t);
            if out.len() == MAX_EVENT_ALARMS {
                break;
            }
        }
    }
    out
}

/// The element ids of the user's alarm infos `events` name, each once.
pub(super) fn own_ids(events: &[StoredEvent], list: &str) -> Vec<String> {
    let ids: BTreeSet<&str> = events
        .iter()
        .flat_map(|e| e.alarm_infos.iter())
        .filter(|i| i.list_id == list)
        .map(|i| i.element_id.as_str())
        .collect();
    ids.into_iter()
        .take(MAX_ALARMS_READ)
        .map(str::to_owned)
        .collect()
}

impl Session {
    /// Fills in each event's reminders: the user's own, read in batches.
    pub(super) async fn fill_alarms(
        &self,
        events: &mut [StoredEvent],
    ) -> safe_email_bridge::Result<()> {
        if events.iter().all(|e| e.alarm_infos.is_empty()) {
            return Ok(());
        }
        let entities = &self.ctx.entities;
        let user = entities.keys().load_user().await?;
        // Without a list the user has no alarms of their own.
        let Some(list) = user
            .aggregate(LIST_OF_USER)
            .and_then(|l| l.single_ref(LIST))
        else {
            return Ok(());
        };
        let ids = own_ids(events, &list);
        if ids.is_empty() {
            return Ok(());
        }
        let model = entities.models().require("sys", USER_ALARM_INFO)?.clone();
        let mut triggers = HashMap::with_capacity(ids.len());
        for d in entities.load_multiple(&model, Some(&list), &ids).await? {
            if let (Some(id), Some(t)) = (d.entity.id_tuple(&model), trigger_of(&d.entity)) {
                triggers.insert(id.element_id, t);
            }
        }
        for e in events.iter_mut() {
            e.event.alarms = triggers_for(&e.alarm_infos, &list, &triggers);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "alarms_tests.rs"]
mod tests;
