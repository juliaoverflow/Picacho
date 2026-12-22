//! What a Proton account (without Bridge) does beyond reading and sending,
//! through Proton's API (`sync/proton/mail_extras.rs`):
//!
//! - Server filters: Picacho's rules as one Sieve filter of Proton's
//!   ("Picacho"), Proton's other filters left running beside it and
//!   counted; the away reply as Proton's auto-responder.
//! - Settings → the account → Proton: its addresses (made, the pm.me one
//!   activated, ordered, named and signed, turned on and off), custom
//!   domains and their catch-all, mail settings, folder and label colours,
//!   Proton's newsletter subscriptions, Easy Switch imports and Scribe.
//! - Messages: when they delete themselves (expiration), scheduled sending
//!   taken back, Proton's undo send, password-protected messages opened.
use super::*;
use crate::sync::proton::mail_extras::{
    self as px, FILTER_NAME, ImportReport, ImportRunning, MailSettingsShown, Newsletter,
    ProtonAddress, ProtonDomain,
};
use crate::sync::sieve::{Act, Field, Filters, Match, State, Test, Vacation};
use crate::sync::sieve_lists;
use protected_email_bridge::manage::mail_settings::{AutoResponder, MailSettingChange, repeat};

/// What the filter editor offers for Proton (as Sieve extensions). Folders
/// and labels are filed into; the away reply is the auto-responder.
const PROTON_SIEVE: &[&str] = &[
    "fileinto",
    "imap4flags",
    "reject",
    "vacation",
    "date",
    "relational",
    "comparator-i;ascii-numeric",
    "spamtest",
    "variables",
    "environment",
    "extlists",
];
/// The most messages relabelled after a label is renamed or deleted.
const MAX_RELABELLED: usize = 20_000;

/// What Settings shows of a Proton account, read at once.
#[derive(Clone, Debug, Default)]
pub struct ProtonExtras {
    pub addresses: Vec<ProtonAddress>,
    /// Where a new address may be.
    pub domains_offered: Vec<String>,
    /// The premium short domain an address can be activated at (pm.me).
    pub premium: Option<String>,
    pub domains: Vec<ProtonDomain>,
    pub settings: MailSettingsShown,
    pub newsletters: Vec<Newsletter>,
    pub imports: Vec<ImportReport>,
    pub importing: Vec<ImportRunning>,
    /// Folders and labels: (path, a folder, its colour `#rrggbb`).
    pub labels: Vec<(String, bool, String)>,
    /// What couldn't be read, by part.
    pub problems: Vec<String>,
}

/// A mail setting Picacho changes at Proton.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtonSetting {
    Sign(bool),
    AttachPublicKey(bool),
    PgpMime(bool),
    HtmlDrafts(bool),
    AutoSaveContacts(bool),
    HideRemoteImages(bool),
    /// Spam and Trash emptied after this many days; `None` never.
    AutoDelete(Option<i64>),
    Conversations(bool),
    Categories(bool),
    Scribe(bool),
}

/// Picacho's filters in Proton's terms: what Proton's Sieve files into is
/// a label or folder's name (`fileinto "Receipts"`, its standard folders
/// `"archive"`, `"spam"`, `"trash"`), its contacts are the address book
/// `:addrbook:personal`, and the away reply is kept apart.
pub(super) fn proton_run(filters: &Filters) -> Result<Filters> {
    let act = |a: &Act| -> Result<Act> {
        Ok(match a {
            Act::Label(name) => Act::Folder(name.clone()),
            Act::Folder(name) => Act::Folder(
                match name.as_str() {
                    "\\Archive" => "archive",
                    "\\Junk" => "spam",
                    "\\Trash" => "trash",
                    "INBOX" => "inbox",
                    "\\Sent" => bail!(t!(
                        "sync-sieve-isnt-a-folder-filters-can-use",
                        folder = "Sent"
                    )),
                    other => other,
                }
                .to_owned(),
            ),
            other => other.clone(),
        })
    };
    let mut run = Filters {
        vacation: Vacation::default(),
        server_reply_off: false,
        ..filters.clone()
    };
    for rule in &mut run.rules {
        let acts = rule.acts().map(act).collect::<Result<Vec<_>>>()?;
        rule.set_acts(acts);
        let tests = rule.tests().into_iter().map(proton_test).collect();
        rule.set_tests(tests);
    }
    Ok(run)
}

/// A test in Proton's terms: it has no `:addrbook:default`, and documents
/// lists for `header` tests alone.
fn proton_test(mut test: Test) -> Test {
    if test.matching != Match::List {
        return test;
    }
    if sieve_lists::is_default_book(&test.value) {
        test.value = sieve_lists::PROTON_BOOK.to_owned();
    }
    let header = match test.field {
        Field::From => "From",
        Field::To => "To",
        Field::Cc => "Cc",
        Field::Bcc => "Bcc",
        _ => return test,
    };
    test.field = Field::Header;
    test.header = header.to_owned();
    test
}

/// Whether `filters` have nothing for Proton's filter to run.
fn no_rules(filters: &Filters) -> bool {
    match &filters.raw {
        Some(_) => Filters {
            vacation: Vacation::default(),
            ..filters.clone()
        }
        .is_empty(),
        None => filters.rules.is_empty(),
    }
}

/// A day (YYYY-MM-DD) at its start in `zone` (IANA), as Unix seconds.
fn day_start(day: &str, zone: chrono_tz::Tz) -> Option<i64> {
    use chrono::TimeZone;
    let midnight = chrono::NaiveDate::parse_from_str(day.trim(), "%Y-%m-%d")
        .ok()?
        .and_hms_opt(0, 0, 0)?;
    Some(zone.from_local_datetime(&midnight).earliest()?.timestamp())
}
fn day_of(at: i64, zone: chrono_tz::Tz) -> Option<String> {
    Some(
        chrono::DateTime::from_timestamp(at, 0)?
            .with_timezone(&zone)
            .format("%Y-%m-%d")
            .to_string(),
    )
}
/// This computer's time zone, as IANA names it.
fn local_zone() -> String {
    iana_time_zone::get_timezone().unwrap_or_else(|_| "UTC".into())
}

/// Proton's auto-responder as the away reply. A reply on a weekly or
/// monthly schedule (set in Proton's own settings) shows as on, without
/// dates, and stays as it is unless changed here.
pub(super) fn vacation_of(reply: Option<&AutoResponder>) -> Vacation {
    let Some(r) = reply else {
        return Vacation {
            days: 7,
            ..Vacation::default()
        };
    };
    let zone: chrono_tz::Tz = r.zone.parse().unwrap_or(chrono_tz::UTC);
    let (from, until) = if r.repeat == repeat::FIXED {
        (
            (r.start_time > 0)
                .then(|| day_of(r.start_time, zone))
                .flatten(),
            (r.end_time > 0)
                .then(|| day_of(r.end_time - 1, zone))
                .flatten(),
        )
    } else {
        (None, None)
    };
    let body = crate::manage::translate::text::html_text(&r.message, 64 * 1024, |_| {
        crate::manage::translate::text::Visit::Read
    });
    Vacation {
        on: r.is_enabled,
        subject: r.subject.clone(),
        days: 7,
        from,
        until,
        html_for: if r.message.trim().is_empty() {
            String::new()
        } else {
            body.clone()
        },
        html: Some(r.message.clone()).filter(|m| !m.trim().is_empty()),
        body,
        ..Vacation::default()
    }
}

/// The away reply as Proton's auto-responder: between its dates (in this
/// computer's time zone), else until it is turned off.
pub(super) fn responder_of(v: &Vacation, before: Option<&AutoResponder>) -> Result<AutoResponder> {
    if v.on {
        ensure!(
            !v.body.trim().is_empty(),
            t!("sync-sieve-write-the-vacation-replys-message")
        );
    }
    let zone_name = before
        .map(|b| b.zone.clone())
        .filter(|z| z.parse::<chrono_tz::Tz>().is_ok())
        .unwrap_or_else(local_zone);
    let zone: chrono_tz::Tz = zone_name.parse().unwrap_or(chrono_tz::UTC);
    let date = |d: &Option<String>| -> Result<Option<String>> {
        match d.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
            None => Ok(None),
            Some(d) => {
                ensure!(
                    chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok(),
                    t!("sync-sieve-enter-dates-like-2026-12-24")
                );
                Ok(Some(d.to_owned()))
            }
        }
    };
    let from = date(&v.from)?;
    let until = date(&v.until)?;
    let message = match &v.html {
        Some(html) if v.body == v.html_for => html.clone(),
        _ => super::jmap::html_of_text(&v.body),
    };
    let (repeat, start, end) = if from.is_none() && until.is_none() {
        (repeat::PERMANENT, 0, 0)
    } else {
        let start = from
            .and_then(|d| day_start(&d, zone))
            .unwrap_or_else(|| chrono::Utc::now().timestamp());
        // Until the end of the last day: the next day's start.
        let end = until
            .and_then(|d| {
                let next = chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d")
                    .ok()?
                    .succ_opt()?;
                day_start(&next.format("%Y-%m-%d").to_string(), zone)
            })
            .unwrap_or(start + 365 * 86_400);
        ensure!(end > start, t!("sync-sieve-enter-dates-like-2026-12-24"));
        (repeat::FIXED, start, end)
    };
    Ok(AutoResponder {
        is_enabled: v.on,
        subject: v.subject.trim().to_owned(),
        message,
        repeat,
        days_selected: before.map(|b| b.days_selected.clone()).unwrap_or_default(),
        zone: zone_name,
        start_time: start,
        end_time: end,
    })
}

/// What a Proton account's filters are: Picacho's filter, the others,
/// and the auto-responder.
pub(super) fn proton_state(filters: &[px::ProtonFilter], reply: Option<&AutoResponder>) -> State {
    let ours = filters.iter().find(|f| f.name == FILTER_NAME);
    let mut shown = ours
        .and_then(|f| crate::sync::sieve::read_script(&f.sieve))
        .unwrap_or_default();
    shown.vacation = vacation_of(reply);
    State {
        filters: shown,
        extensions: PROTON_SIEVE.iter().map(|s| (*s).to_owned()).collect(),
        active: ours.is_some_and(|f| f.enabled),
        kept_elsewhere: filters
            .iter()
            .filter(|f| f.name != FILTER_NAME && f.enabled)
            .count(),
        scripted: true,
        reply_apart: true,
        ..State::default()
    }
}

impl Backend {
    pub(super) fn filters_proton(&self, a: &Account) -> Result<State> {
        self.with_proton(a, |s| {
            let filters = s.proton_filters()?;
            // Plans without an auto-responder still have filters.
            let reply = s.auto_responder().unwrap_or(None);
            Ok(proton_state(&filters, reply.as_ref()))
        })
    }
    /// Saves Picacho's filter at Proton (made, changed, or deleted when
    /// there are no rules) and the auto-responder, where it changed.
    pub(super) fn save_filters_proton(
        &self,
        a: &Account,
        filters: &Filters,
        addresses: &[String],
    ) -> Result<State> {
        let extensions: Vec<String> = PROTON_SIEVE.iter().map(|s| (*s).to_owned()).collect();
        let shown = Filters {
            vacation: Vacation::default(),
            server_reply_off: false,
            ..filters.clone()
        };
        let text = if no_rules(filters) {
            None
        } else {
            Some(crate::sync::sieve::script_showing(
                &proton_run(filters)?,
                &shown,
                &extensions,
                addresses,
            )?)
        };
        self.with_proton(a, |s| {
            let existing = s.proton_filters()?;
            let ours = existing.iter().find(|f| f.name == FILTER_NAME);
            match (&text, ours) {
                (Some(text), ours) => s.save_proton_filter(ours.map(|f| f.id.as_str()), text)?,
                (None, Some(f)) => s.delete_proton_filter(&f.id)?,
                (None, None) => {}
            }
            let before = s.auto_responder().unwrap_or(None);
            let had = vacation_of(before.as_ref());
            if !super::tuta_filters::same_reply(&had, &filters.vacation) {
                s.set_auto_responder(&responder_of(&filters.vacation, before.as_ref())?)?;
            }
            let reply = s.auto_responder().unwrap_or(None);
            Ok(proton_state(&s.proton_filters()?, reply.as_ref()))
        })
    }
    /// Has Proton check Picacho's script for `filters` without saving it.
    pub(super) fn check_filters_proton(
        &self,
        a: &Account,
        filters: &Filters,
        addresses: &[String],
    ) -> Result<crate::sync::sieve::Checked> {
        let extensions: Vec<String> = PROTON_SIEVE.iter().map(|s| (*s).to_owned()).collect();
        let text = crate::sync::sieve::script(&proton_run(filters)?, &extensions, addresses)?;
        self.with_proton(a, |s| s.check_sieve(&text))?;
        Ok(crate::sync::sieve::Checked {
            warnings: None,
            by_server: true,
        })
    }

    /// Everything Settings shows of a Proton account. A part that can't be
    /// read (a plan without it) is left empty and named in `problems`.
    pub fn proton_extras(&self, a: &Account) -> Result<ProtonExtras> {
        ensure!(
            a.provider == Provider::Proton,
            t!("manage-proton-extras-proton-only")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_proton(a, |s| {
            let mut out = ProtonExtras {
                addresses: s.proton_address_list()?,
                ..Default::default()
            };
            let mut problem = |part: &str, e: anyhow::Error| {
                out.problems.push(format!("{part}: {e:#}"));
            };
            match s.address_domains() {
                Ok(d) => out.domains_offered = d,
                Err(e) => problem(t!("proton-extras-addresses"), e),
            }
            out.premium = s.premium_domain().unwrap_or(None);
            match s.proton_domains() {
                Ok(d) => out.domains = d,
                Err(e) => problem(t!("proton-extras-domains"), e),
            }
            match s.mail_settings_shown() {
                Ok(m) => out.settings = m,
                Err(e) => problem(t!("proton-extras-settings"), e),
            }
            match s.newsletters() {
                Ok(n) => out.newsletters = n,
                Err(e) => problem(t!("proton-extras-newsletters"), e),
            }
            match s.imports() {
                Ok((reports, running)) => {
                    out.imports = reports;
                    out.importing = running;
                }
                Err(e) => problem(t!("proton-extras-imports"), e),
            }
            let colors: std::collections::HashMap<String, String> =
                s.label_colors().into_iter().collect();
            out.labels = s
                .folders()
                .into_iter()
                .map(|f| {
                    let color = colors.get(&f.id).cloned().unwrap_or_default();
                    (f.path, f.exclusive, color)
                })
                .collect();
            Ok(out)
        })
    }
    /// Runs `work` on the account's Proton session under its lock.
    fn proton_locked<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&crate::sync::proton::Session) -> Result<T>,
    ) -> Result<T> {
        ensure!(
            a.provider == Provider::Proton,
            t!("manage-proton-extras-proton-only")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_proton(a, work)
    }
    /// Makes an address at Proton; the pm.me one with `domain` its premium
    /// domain and `local` the account's own name.
    pub fn proton_create_address(
        &self,
        a: &Account,
        local: &str,
        domain: &str,
        name: &str,
    ) -> Result<ProtonAddress> {
        self.proton_locked(a, |s| s.create_proton_address(local, domain, name))
    }
    /// Activates the account's address at Proton's short domain (pm.me):
    /// its own name there.
    pub fn proton_activate_premium(&self, a: &Account) -> Result<ProtonAddress> {
        self.proton_locked(a, |s| {
            let domain = s
                .premium_domain()?
                .with_context(|| t!("manage-proton-extras-no-premium"))?;
            let local = a.email.split('@').next().unwrap_or_default();
            s.create_proton_address(local, &domain, &a.name)
        })
    }
    /// Puts the addresses in this order; the first sends by default.
    pub fn proton_order_addresses(&self, a: &Account, ids: &[String]) -> Result<()> {
        self.proton_locked(a, |s| s.order_proton_addresses(ids))
    }
    pub fn proton_update_address(
        &self,
        a: &Account,
        id: &str,
        name: &str,
        signature: &str,
    ) -> Result<()> {
        self.proton_locked(a, |s| s.update_proton_address(id, name, signature))
    }
    pub fn proton_add_domain(&self, a: &Account, name: &str) -> Result<ProtonDomain> {
        self.proton_locked(a, |s| s.add_proton_domain(name))
    }
    pub fn proton_check_domain(&self, a: &Account, id: &str) -> Result<ProtonDomain> {
        self.proton_locked(a, |s| s.check_proton_domain(id))
    }
    pub fn proton_remove_domain(&self, a: &Account, id: &str) -> Result<()> {
        self.proton_locked(a, |s| s.remove_proton_domain(id))
    }
    pub fn proton_catch_all(&self, a: &Account, domain: &str, address: Option<&str>) -> Result<()> {
        self.proton_locked(a, |s| s.set_catch_all(domain, address))
    }
    /// Changes a mail setting at Proton.
    pub fn proton_setting(&self, a: &Account, setting: ProtonSetting) -> Result<()> {
        self.proton_locked(a, |s| {
            let change = match setting {
                ProtonSetting::Sign(on) => MailSettingChange::Sign(on),
                ProtonSetting::AttachPublicKey(on) => MailSettingChange::AttachPublicKey(on),
                ProtonSetting::PgpMime(on) => MailSettingChange::PgpScheme(if on { 16 } else { 8 }),
                ProtonSetting::HtmlDrafts(on) => MailSettingChange::DraftMimeType(
                    if on { "text/html" } else { "text/plain" }.into(),
                ),
                ProtonSetting::AutoSaveContacts(on) => MailSettingChange::AutoSaveContacts(on),
                ProtonSetting::HideRemoteImages(on) => {
                    MailSettingChange::HideRemoteImages(i64::from(on))
                }
                ProtonSetting::AutoDelete(days) => {
                    MailSettingChange::AutoDeleteSpamAndTrashDays(days.filter(|d| *d > 0))
                }
                ProtonSetting::Conversations(on) => {
                    MailSettingChange::ViewMode(if on { 0 } else { 1 })
                }
                ProtonSetting::Categories(on) => return s.set_category_view(on),
                ProtonSetting::Scribe(on) => {
                    s.set_scribe(on)?;
                    return self
                        .store
                        .set_preference(&scribe_preference(&a.id), if on { "true" } else { "" });
                }
            };
            s.change_mail_setting(&change)
        })
    }
    /// Gives the Proton label or folder at `path` a colour.
    pub fn proton_label_color(&self, a: &Account, path: &str, color: u32) -> Result<bool> {
        self.proton_locked(a, |s| {
            let Some(f) = s
                .folders()
                .into_iter()
                .find(|f| f.path.eq_ignore_ascii_case(path))
            else {
                return Ok(false);
            };
            s.set_label_color(&f.id, &format!("#{color:06x}"))?;
            Ok(true)
        })
    }
    /// Renames a Proton label (not a folder); its messages here show the
    /// new name.
    pub fn proton_rename_label(&self, a: &Account, path: &str, leaf: &str) -> Result<()> {
        let leaf = leaf.trim();
        ensure!(
            !leaf.is_empty() && !leaf.contains('/'),
            t!("manage-proton-extras-label-name")
        );
        self.proton_locked(a, |s| {
            let f = s
                .folders()
                .into_iter()
                .find(|f| !f.exclusive && f.path == path)
                .with_context(|| t!("sync-proton-that-folder-no-longer-exists-at"))?;
            s.rename_label(&f.id, leaf)?;
            s.reload_folders()?;
            Ok(())
        })?;
        self.relabel_proton(a, path)
    }
    /// Deletes a Proton label (not a folder): its messages lose it.
    pub fn proton_delete_label(&self, a: &Account, path: &str) -> Result<()> {
        self.proton_locked(a, |s| {
            let f = s
                .folders()
                .into_iter()
                .find(|f| !f.exclusive && f.path == path)
                .with_context(|| t!("sync-proton-that-folder-no-longer-exists-at"))?;
            s.delete_label(&f.id)?;
            s.reload_folders()?;
            Ok(())
        })?;
        self.relabel_proton(a, path)
    }
    /// Reads again the messages here labelled `old`, so they show what
    /// Proton now says of their labels.
    fn relabel_proton(&self, a: &Account, old: &str) -> Result<()> {
        let rows = self.store.ids_labelled(&a.id, old, MAX_RELABELLED)?;
        let ids: Vec<String> = rows
            .iter()
            .filter_map(|r| r.strip_prefix(&format!("{}:proton:", a.id)))
            .map(str::to_owned)
            .collect();
        if ids.is_empty() {
            return Ok(());
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_proton(a, |s| {
            let folders = s.folders();
            for chunk in ids.chunks(150) {
                let listed = s.metadata(chunk)?;
                let mut out = Vec::with_capacity(listed.len());
                for m in &listed {
                    out.push(self.proton_mail(a, &folders, s, m, None)?);
                }
                self.store.save_messages(&out)?;
            }
            Ok(())
        })
    }
    pub fn proton_unsubscribe_newsletter(&self, a: &Account, id: &str) -> Result<()> {
        self.proton_locked(a, |s| s.unsubscribe_newsletter(id))
    }
    pub fn proton_archive_newsletter(&self, a: &Account, id: &str) -> Result<()> {
        self.proton_locked(a, |s| s.archive_newsletter(id))
    }
    pub fn proton_forget_newsletter(&self, a: &Account, id: &str) -> Result<()> {
        self.proton_locked(a, |s| s.forget_newsletter(id))
    }
    /// Where Easy Switch would read an address's mail (IMAP host, port).
    pub fn proton_import_source(&self, a: &Account, email: &str) -> Result<(String, u16)> {
        self.proton_locked(a, |s| s.import_source(email))
    }
    /// Starts an Easy Switch import into the account's address `to`.
    pub fn proton_start_import(
        &self,
        a: &Account,
        email: &str,
        password: &str,
        host: &str,
        port: u16,
        to: &str,
    ) -> Result<()> {
        self.proton_locked(a, |s| s.start_import(email, password, host, port, to))
    }
    pub fn proton_cancel_import(&self, a: &Account, id: &str) -> Result<()> {
        self.proton_locked(a, |s| s.cancel_import(id))
    }
    /// Asks Proton's Scribe to write, for the composer's writing help.
    pub fn proton_scribe(
        &self,
        account: &str,
        instructions: &str,
        text: &str,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<String> {
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == account && a.provider == Provider::Proton)
            .with_context(|| t!("manage-proton-extras-proton-only"))?;
        self.with_proton(&a, |s| s.scribe(instructions, text, cancel))
    }
    /// When Proton messages delete themselves (Unix seconds), by row id;
    /// those that don't are left out.
    pub fn proton_expirations(&self, a: &Account, mails: &[Mail]) -> Result<Vec<(String, i64)>> {
        let ids: Vec<String> = mails
            .iter()
            .filter_map(|m| super::proton::proton_id(a, m).map(str::to_owned))
            .collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let found = self.with_proton(a, |s| s.message_details(&ids))?;
        Ok(found
            .into_iter()
            .filter(|(_, at, _)| *at > 0)
            .map(|(id, at, _)| (super::proton::row_id(a, &id), at))
            .collect())
    }
    /// Has Proton messages delete themselves at `at`, or not (`None`).
    pub fn proton_set_expiration(
        &self,
        a: &Account,
        mails: &[Mail],
        at: Option<i64>,
    ) -> Result<()> {
        let ids: Vec<String> = mails
            .iter()
            .filter_map(|m| super::proton::proton_id(a, m).map(str::to_owned))
            .collect();
        ensure!(!ids.is_empty(), t!("manage-proton-extras-proton-only"));
        self.proton_locked(a, |s| s.set_expiration(&ids, at))
    }
    /// Takes back a message Proton holds (scheduled, or in its undo
    /// window): it is a draft again, in Drafts. Returns the draft's id
    /// (Proton's).
    pub fn proton_cancel_send(&self, a: &Account, message: &str) -> Result<String> {
        let id = self.proton_locked(a, |s| s.cancel_send(message))?;
        // Its row leaves Scheduled or Sent; Drafts brings it back.
        let _ = self
            .store
            .delete_ids(&a.id, &[super::proton::row_id(a, message)]);
        let _ = self.sync_drafts(a);
        Ok(id)
    }
    /// Takes back the message Proton holds that was sent from `draft`
    /// (Undo): it is that draft again. Returns its id at Proton.
    pub fn proton_undo_send(&self, draft: &str) -> Result<String> {
        let (account, id) = held(draft).with_context(|| t!("sync-proton-undo-too-late"))?;
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == account)
            .with_context(|| t!("manage-proton-extras-proton-only"))?;
        // The composer has the message again: Proton's draft of it goes,
        // so it isn't in Drafts twice.
        let back = self.proton_locked(&a, |s| {
            let back = s.cancel_send(&id)?;
            let _ = s.delete(std::slice::from_ref(&back));
            Ok(back)
        })?;
        forget_held(draft);
        let _ = self
            .store
            .delete_ids(&a.id, &[super::proton::row_id(&a, &id)]);
        Ok(back)
    }
    /// Takes back a message Proton holds, as a row of the list.
    pub fn proton_cancel_scheduled(&self, a: &Account, m: &Mail) -> Result<()> {
        let id = super::proton::proton_id(a, m)
            .with_context(|| t!("manage-proton-extras-proton-only"))?
            .to_owned();
        self.proton_cancel_send(a, &id).map(|_| ())
    }
    /// Opens a password-protected message sent through Proton (its link,
    /// and the password the sender gave): as MIME, kept in memory.
    pub fn open_proton_eo(link: &str, password: &str) -> Result<Vec<u8>> {
        let id = px::eo_id(link).with_context(|| t!("manage-proton-extras-not-eo"))?;
        px::open_eo(&id, password)
    }
    /// Answers a password-protected message sent through Proton (its
    /// link, the password the sender gave) with `text` and the files at
    /// `files`.
    pub fn reply_proton_eo(
        link: &str,
        password: &str,
        text: &str,
        files: &[std::path::PathBuf],
    ) -> Result<()> {
        let id = px::eo_id(link).with_context(|| t!("manage-proton-extras-not-eo"))?;
        let files = super::reply_files::read_reply_files(files)?;
        px::reply_eo(&id, password, text, &files)
    }
    /// One-click unsubscribing done by Proton for a message's sender (its
    /// Proton id).
    pub(super) fn proton_unsubscribe(&self, a: &Account, message: &str) -> Result<()> {
        self.with_proton(a, |s| s.unsubscribe_message(message))
    }
}

/// The most messages Proton holds that are remembered here for taking
/// back (sent with an undo delay, or scheduled), newest kept.
const MAX_HELD: usize = 64;

/// Messages Proton holds, by the draft they were sent from: (account,
/// Proton's id). In memory: an undo is only offered while the window that
/// sent it is open.
static HELD: std::sync::LazyLock<Mutex<Vec<(String, String, String)>>> =
    std::sync::LazyLock::new(|| Mutex::new(Vec::new()));

pub(super) fn note_held(draft: &str, account: &str, id: &str) {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    held.retain(|(d, _, _)| d != draft);
    held.push((draft.to_owned(), account.to_owned(), id.to_owned()));
    if held.len() > MAX_HELD {
        let extra = held.len() - MAX_HELD;
        held.drain(..extra);
    }
}
/// The message Proton holds that was sent from `draft`: (account, id).
pub fn held(draft: &str) -> Option<(String, String)> {
    HELD.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(d, _, _)| d == draft)
        .map(|(_, a, id)| (a.clone(), id.clone()))
}
fn forget_held(draft: &str) {
    HELD.lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|(d, _, _)| d != draft);
}

/// One-click unsubscribe addresses planned for Proton and Tuta accounts,
/// with the message (Proton's id, Tuta's `list/element` key) that offered
/// each: (address, account, message).
static ONE_CLICK: std::sync::LazyLock<Mutex<Vec<(String, String, String)>>> =
    std::sync::LazyLock::new(|| Mutex::new(Vec::new()));

pub(super) fn note_one_click(url: &str, account: &str, message: &str) {
    let mut kept = ONE_CLICK.lock().unwrap_or_else(|e| e.into_inner());
    kept.retain(|(u, a, _)| !(u == url && a == account));
    kept.push((url.to_owned(), account.to_owned(), message.to_owned()));
    if kept.len() > MAX_HELD {
        kept.remove(0);
    }
}
pub(super) fn one_click_message(url: &str, account: &str) -> Option<String> {
    ONE_CLICK
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(u, a, _)| u == url && a == account)
        .map(|(_, _, m)| m.clone())
}

/// Where a draft's message password waits while it is to be sent later.
fn password_entry(draft: &str) -> String {
    format!("proton-message-password:{draft}")
}
#[cfg(test)]
static TEST_PASSWORDS: std::sync::LazyLock<Mutex<HashMap<String, String>>> =
    std::sync::LazyLock::new(Default::default);
/// Keeps a draft's message password in the keychain while it waits to be
/// sent later (Send Later reads the draft back without it); none is
/// removed.
pub fn keep_message_password(d: &Draft) {
    let entry = password_entry(&d.id);
    match d.message_password.get() {
        #[cfg(test)]
        Some(p) => {
            TEST_PASSWORDS.lock().unwrap().insert(entry, p.to_owned());
        }
        #[cfg(not(test))]
        Some(p) => {
            let _ = store::write_secret_text(&entry, p);
        }
        None => forget_message_password(&d.id),
    }
}
/// The message password kept for `draft`, if any.
pub fn kept_message_password(draft: &str) -> MessagePassword {
    let entry = password_entry(draft);
    #[cfg(test)]
    let text = TEST_PASSWORDS.lock().unwrap().get(&entry).cloned();
    #[cfg(not(test))]
    let text = store::read_secret_text(&entry).ok().flatten();
    text.map(|t| MessagePassword(Some(zeroize::Zeroizing::new(t))))
        .unwrap_or_default()
}
pub fn forget_message_password(draft: &str) {
    let entry = password_entry(draft);
    #[cfg(test)]
    TEST_PASSWORDS.lock().unwrap().remove(&entry);
    #[cfg(not(test))]
    let _ = store::delete_secret(&entry);
}

/// How a draft goes through Proton: at `hold_until` (Proton holds it),
/// else after its undo delay; deleting itself `expires_after` its
/// delivery; with its password for outside recipients (the one kept for a
/// message sent later, where the draft was read back without it).
pub(super) fn send_options(d: &Draft, hold_until: Option<i64>) -> Result<px::SendOptions> {
    let password = match d.message_password.get() {
        Some(p) => Some(p.to_owned()),
        None => kept_message_password(&d.id).get().map(str::to_owned),
    };
    let delivered = hold_until.unwrap_or_else(|| chrono::Utc::now().timestamp());
    let options = px::SendOptions {
        delay_seconds: (d.server_undo > 0 && hold_until.is_none())
            .then_some(i64::from(d.server_undo)),
        delivery_time: hold_until,
        expiration_time: d
            .expires_after
            .filter(|s| *s > 0)
            .map(|s| delivered.saturating_add(s)),
        password: password.map(zeroize::Zeroizing::new),
        hint: d.password_hint.clone(),
    };
    options.check(chrono::Utc::now().timestamp())?;
    Ok(options)
}

/// Preference: writing help in this Proton account's drafts asks Proton's
/// Scribe first ("true"; off when unset), by account.
fn scribe_preference(account: &str) -> String {
    format!("proton_scribe:{account}")
}
/// Whether writing help asks Proton's Scribe for drafts from `account`.
pub fn scribe_on(store: &Store, account: &str) -> bool {
    store.preference(&scribe_preference(account)).as_deref() == Some("true")
}

/// A Proton link in a message's text or HTML that opens a password-
/// protected message, if it has one.
pub fn eo_link(text: &str) -> Option<String> {
    const MAX_SCANNED: usize = 512 * 1024;
    let text = match text.char_indices().nth(MAX_SCANNED) {
        Some((at, _)) => &text[..at],
        None => text,
    };
    text.match_indices("https://")
        .filter_map(|(at, _)| {
            let rest = &text[at..];
            let end = rest
                .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | ')'))
                .unwrap_or(rest.len());
            let link = &rest[..end];
            px::eo_id(link).map(|_| link.to_owned())
        })
        .next()
}

#[cfg(test)]
#[path = "proton_extras_tests.rs"]
mod tests;
