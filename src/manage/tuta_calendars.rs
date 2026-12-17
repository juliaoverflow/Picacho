//! Tuta's calendar settings Picacho keeps up with (`sync/tuta/calendars.rs`):
//! calendars subscribed to by address, copied into Tuta as its apps copy
//! them (every `COPY_EVERY`, only what changed: each event's digest as
//! last copied is kept on this device), each calendar's default
//! reminders, and invitations to other people's calendars, answered here.
use super::*;
use crate::sync::tuta::calendars::{GroupSetting, MAX_DEFAULT_ALARMS, ReceivedInvitation};

/// The invitations to calendars the source's Tuta account hasn't
/// answered, as last read (`CalendarInvitation`s; never their keys).
pub(super) const INVITATIONS: &str = "calendar_tuta_invitations";

/// An invitation to someone else's Tuta calendar, as Settings lists it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CalendarInvitation {
    /// Its id at Tuta (`list/element`).
    pub id: String,
    /// The calendar's name, as its owner gave it.
    pub name: String,
    /// Who invited the account: their name, else their address.
    pub from: String,
    pub address: String,
    /// What accepting gives.
    pub access: crate::sync::dav::Access,
}

impl From<ReceivedInvitation> for CalendarInvitation {
    fn from(i: ReceivedInvitation) -> Self {
        Self {
            id: crate::sync::tuta::mail_key(&i.id),
            from: if i.inviter_name.is_empty() {
                i.inviter_address.clone()
            } else {
                i.inviter_name
            },
            address: i.inviter_address,
            name: i.name,
            access: tuta_access(i.capability),
        }
    }
}

/// Where a subscribed calendar's copying is kept, by account and calendar.
const SUBSCRIPTION: &str = "tuta_subscription:";
/// How often a subscribed calendar is read again (Tuta's apps' own
/// `EXTERNAL_CALENDAR_SYNC_INTERVAL`).
const COPY_EVERY: i64 = 30 * 60;
/// The most subscribed calendars copied in one sync.
const MOST_COPIED: usize = 20;

/// A subscribed calendar's copying, as kept.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Copied {
    /// When it was last read (Unix seconds), whether or not it changed.
    #[serde(default)]
    pub read: i64,
    /// What tells the address's version next time (`feed::fetch`).
    #[serde(default)]
    pub validators: String,
    /// Each event's digest as last copied, by UID.
    #[serde(default)]
    pub digests: std::collections::BTreeMap<String, String>,
    /// Why the last read failed, if it did.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
}

fn subscription_key(account: &str, group: &str) -> String {
    format!("{SUBSCRIPTION}{account}:{group}")
}

impl Backend {
    fn tuta_copied(&self, account: &str, group: &str) -> Copied {
        self.store
            .preference(&subscription_key(account, group))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
    /// How a subscribed Tuta calendar's copying went (calendar `href`).
    pub fn tuta_subscription(&self, href: &str) -> Option<Copied> {
        let server = self.calendar_server()?;
        let group = href.strip_prefix("tuta:")?;
        Some(self.tuta_copied(&server.tuta_account, group)).filter(|c| c.read > 0)
    }
    /// Copies the subscribed calendars among `settings` whose turn it is
    /// (`force`: all of them now). Failures are kept with each, to show.
    pub(crate) fn copy_tuta_subscriptions(&self, a: &Account, settings: &[GroupSetting]) {
        self.copy_subscriptions(a, settings, false);
    }
    fn copy_subscriptions(&self, a: &Account, settings: &[GroupSetting], force: bool) {
        let now = chrono::Utc::now().timestamp();
        let due: Vec<(&GroupSetting, Copied)> = settings
            .iter()
            .filter(|g| g.source_url.is_some())
            .map(|g| (g, self.tuta_copied(&a.id, &g.group)))
            .filter(|(_, copied)| force || !(0..COPY_EVERY).contains(&(now - copied.read)))
            .take(MOST_COPIED)
            .collect();
        if due.is_empty() {
            return;
        }
        // Only the user's own: a calendar shared with them is its owner's
        // to copy into.
        let owned: Vec<String> = self
            .with_tuta_locked(a, |s| s.calendars())
            .map(|c| c.into_iter().filter(|c| c.owned).map(|c| c.group).collect())
            .unwrap_or_default();
        for (g, mut copied) in due.into_iter().filter(|(g, _)| owned.contains(&g.group)) {
            let url = g.source_url.clone().unwrap_or_default();
            let result = (|| -> Result<()> {
                let _route = crate::sync::proxy::scope(&a.id);
                let tls = self.usual_tls()?;
                match crate::sync::feed::fetch(&url, &copied.validators, tls)? {
                    crate::sync::feed::Fetched::Unchanged => Ok(()),
                    crate::sync::feed::Fetched::Changed { text, validators } => {
                        let digests = self.with_tuta_locked(a, |s| {
                            s.sync_external(&g.group, &text, &copied.digests)
                        })?;
                        copied.digests = digests;
                        copied.validators = validators;
                        Ok(())
                    }
                }
            })();
            copied.read = now;
            copied.error = result.err().map(|e| format!("{e:#}")).unwrap_or_default();
            if let Ok(json) = serde_json::to_string(&copied) {
                let _ = self
                    .store
                    .set_preference(&subscription_key(&a.id, &g.group), &json);
            }
        }
    }
    /// Copies the subscribed Tuta calendars whose turn it is, in every
    /// calendar source kept on a Tuta account, then reads those sources
    /// again: for the background monitor, so they're kept up while only it
    /// runs. Which are due is known from what's kept here; nothing is asked
    /// of Tuta while none is. Returns how many were copied.
    pub fn copy_due_tuta_subscriptions(&self) -> usize {
        let now = chrono::Utc::now().timestamp();
        let mut copied = 0;
        for id in self.calendar_source_ids() {
            let work = || -> Option<usize> {
                let server = self.calendar_server()?;
                let a = self.calendar_tuta(&server).ok().flatten()?;
                let due: Vec<GroupSetting> = self
                    .calendars()
                    .into_iter()
                    .filter(|c| !c.subscribed_from.is_empty())
                    .filter_map(|c| {
                        let group = c.href.strip_prefix("tuta:")?.to_owned();
                        let last = self.tuta_copied(&a.id, &group).read;
                        (!(0..COPY_EVERY).contains(&(now - last))).then_some(GroupSetting {
                            group,
                            source_url: Some(c.subscribed_from),
                            ..Default::default()
                        })
                    })
                    .collect();
                if due.is_empty() {
                    return Some(0);
                }
                self.copy_subscriptions(&a, &due, false);
                let _ = self.sync_calendar();
                Some(due.len())
            };
            copied += self.in_calendar_source(&id, work).unwrap_or(0);
        }
        copied
    }
    /// The Tuta account calendars come from, where they do.
    fn tuta_calendar_account(&self) -> Result<Account> {
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        self.calendar_tuta(&server)?
            .with_context(|| t!("manage-tuta-not-tuta"))
    }
    /// Subscribes to the calendar at `url` in Tuta, named `name`: a
    /// calendar of the account's whose events are copied from there.
    pub fn subscribe_tuta_calendar(&self, url: &str, name: &str) -> Result<usize> {
        if let Some(id) = self.route_first() {
            return self.in_calendar_source(&id, || self.subscribe_tuta_calendar(url, name));
        }
        let a = self.tuta_calendar_account()?;
        let name = if name.trim().is_empty() {
            crate::sync::feed::default_name(url)
                .map(str::to_owned)
                .or_else(|| {
                    crate::sync::feed::address(url)
                        .ok()
                        .and_then(|u| u.host_str().map(str::to_owned))
                })
                .unwrap_or_default()
        } else {
            name.trim().to_owned()
        };
        let made = self.with_tuta_locked(&a, |s| s.subscribe_calendar(url, &name))?;
        let settings = self.with_tuta_locked(&a, |s| s.group_settings())?;
        let mine: Vec<GroupSetting> = settings
            .into_iter()
            .filter(|g| g.group == made.group)
            .collect();
        self.copy_subscriptions(&a, &mine, true);
        self.sync_calendar()
    }
    /// Copies subscribed calendar `href` again now.
    pub fn refresh_tuta_subscription(&self, href: &str) -> Result<usize> {
        if let Some(id) = self.route_calendar(href) {
            return self.in_calendar_source(&id, || self.refresh_tuta_subscription(href));
        }
        let a = self.tuta_calendar_account()?;
        let group = href
            .strip_prefix("tuta:")
            .with_context(|| t!("manage-calendar-not-a-tuta-calendar"))?;
        let settings: Vec<GroupSetting> = self
            .with_tuta_locked(&a, |s| s.group_settings())?
            .into_iter()
            .filter(|g| g.group == group)
            .collect();
        self.copy_subscriptions(&a, &settings, true);
        let copied = self.tuta_copied(&a.id, group);
        ensure!(copied.error.is_empty(), "{}", copied.error);
        self.sync_calendar()
    }
    /// Calendar `href`'s default reminders (seconds before the start), where
    /// its server keeps them (Tuta; a CalDAV server's
    /// `default-alarm-vevent-datetime`, for events at a time).
    pub fn set_calendar_default_alarms(&self, href: &str, alarms: &[i64]) -> Result<()> {
        if let Some(id) = self.route_calendar(href) {
            return self.in_calendar_source(&id, || self.set_calendar_default_alarms(href, alarms));
        }
        if let Some(server) = self.calendar_server().filter(|s| s.dav())
            && self
                .calendars()
                .iter()
                .any(|c| c.href == href && c.keeps_default_alarms)
        {
            caldav::set_default_alarms(
                &server,
                &self.calendar_password()?,
                self.calendar_tls(&server)?,
                href,
                alarms,
            )?;
            return self.sync_calendar().map(|_| ());
        }
        ensure!(
            alarms.len() <= MAX_DEFAULT_ALARMS,
            t!("sync-tuta-too-many-reminders")
        );
        let a = self.tuta_calendar_account()?;
        let group = href
            .strip_prefix("tuta:")
            .with_context(|| t!("manage-calendar-not-a-tuta-calendar"))?;
        self.with_tuta_locked(&a, |s| s.set_default_alarms(group, alarms))?;
        self.sync_calendar().map(|_| ())
    }
    /// Calendar `href`'s default reminders for all-day events (seconds
    /// before the day starts), where its CalDAV server keeps them
    /// (`default-alarm-vevent-date`).
    pub fn set_calendar_default_all_day_alarms(&self, href: &str, alarms: &[i64]) -> Result<()> {
        if let Some(id) = self.route_calendar(href) {
            return self.in_calendar_source(&id, || {
                self.set_calendar_default_all_day_alarms(href, alarms)
            });
        }
        let server = self
            .calendar_server()
            .filter(|s| s.dav())
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        ensure!(
            self.calendars()
                .iter()
                .any(|c| c.href == href && c.keeps_default_alarms),
            t!("manage-calendar-this-calendar-keeps-no-default-reminders")
        );
        caldav::set_default_all_day_alarms(
            &server,
            &self.calendar_password()?,
            self.calendar_tls(&server)?,
            href,
            alarms,
        )?;
        self.sync_calendar().map(|_| ())
    }
    /// Calendar `href`'s default reminders for new tasks (seconds before
    /// they're due), those due on a day (`all_day`) or at a time, where
    /// its CalDAV server keeps them (`default-alarm-vtodo-*`).
    pub fn set_calendar_default_task_alarms(
        &self,
        href: &str,
        all_day: bool,
        alarms: &[i64],
    ) -> Result<()> {
        if let Some(id) = self.route_calendar(href) {
            return self.in_calendar_source(&id, || {
                self.set_calendar_default_task_alarms(href, all_day, alarms)
            });
        }
        let server = self
            .calendar_server()
            .filter(|s| s.dav())
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        ensure!(
            self.calendars()
                .iter()
                .any(|c| c.href == href && c.keeps_default_alarms),
            t!("manage-calendar-this-calendar-keeps-no-default-reminders")
        );
        caldav::set_default_task_alarms(
            &server,
            &self.calendar_password()?,
            self.calendar_tls(&server)?,
            href,
            all_day,
            alarms,
        )?;
        self.sync_calendar().map(|_| ())
    }
    /// Reads the invitations to calendars account `a` hasn't answered and
    /// keeps them for Settings. A failure keeps those read before: they
    /// are a nicety beside the calendars.
    pub(super) fn read_tuta_invitations(&self, a: &Account) {
        let Ok(read) = self.with_tuta_locked(a, |s| s.received_invitations()) else {
            return;
        };
        let kept: Vec<CalendarInvitation> = read.into_iter().map(Into::into).collect();
        if let Ok(json) = serde_json::to_string(&kept)
            && self.cal_pref(INVITATIONS).as_deref() != Some(json.as_str())
        {
            let _ = self.set_cal_pref(INVITATIONS, &json);
        }
    }
    /// The invitations to other people's Tuta calendars not answered, as
    /// last read (with the first source's calendars).
    pub fn tuta_calendar_invitations(&self) -> Vec<CalendarInvitation> {
        let read = || -> Vec<CalendarInvitation> {
            self.cal_pref(INVITATIONS)
                .and_then(|v| serde_json::from_str(&v).ok())
                .unwrap_or_default()
        };
        match self.route_first() {
            Some(id) => self.in_calendar_source(&id, read),
            None => read(),
        }
    }
    /// Accepts (`accept`) or declines invitation `id` to a Tuta calendar;
    /// an accepted one's calendar is read with the rest.
    pub fn answer_tuta_calendar_invitation(&self, id: &str, accept: bool) -> Result<usize> {
        if let Some(source) = self.route_first() {
            return self
                .in_calendar_source(&source, || self.answer_tuta_calendar_invitation(id, accept));
        }
        let parsed = crate::sync::tuta::parse_key(id)
            .filter(|_| id.len() <= 256)
            .with_context(|| t!("manage-calendar-tuta-invitation-gone"))?;
        let a = self.tuta_calendar_account()?;
        let found = self.with_tuta_locked(&a, |s| s.answer_invitation(&parsed, accept))?;
        // Answered, or gone: off the list at once, whether or not reading
        // again works.
        let mut kept = self.tuta_calendar_invitations();
        kept.retain(|i| i.id != id);
        self.set_cal_pref(INVITATIONS, &serde_json::to_string(&kept)?)?;
        let read = self.sync_calendar();
        ensure!(found, t!("manage-calendar-tuta-invitation-gone"));
        read
    }
    /// Forgets account `id`'s subscribed calendars' copying (it is removed).
    pub(crate) fn forget_tuta_subscriptions(&self, id: &str) {
        let prefix = format!("{SUBSCRIPTION}{id}:");
        if let Ok(keys) = self.store.database_preference_keys() {
            for key in keys.iter().filter(|k| k.starts_with(&prefix)) {
                let _ = self.store.remove_preference(key);
            }
        }
    }
}

/// The calendars new events may start with reminders from: each one's
/// default reminders (`Calendar::default_alarms`), for the event editor.
pub fn default_alarms_of(calendars: &[caldav::Calendar], href: &str) -> Vec<i64> {
    calendars
        .iter()
        .find(|c| c.href == href)
        .map(|c| c.default_alarms.clone())
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "tuta_calendars_tests.rs"]
mod tests;
