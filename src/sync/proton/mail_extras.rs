//! Proton Mail's own features beyond reading and sending, through the
//! account's session: server filters (Sieve) and the auto-responder, mail
//! settings, addresses (made, ordered, named and signed), custom domains
//! and their catch-all address, label colours, newsletter subscriptions,
//! Easy Switch imports, the Scribe writing assistant, conversations,
//! Proton's own snooze, message expiration, and sending with Proton's
//! options: delivery later, undo, expiration and a password for
//! recipients outside Proton (EO). Opening a password-protected message
//! someone sent through Proton is here too (`open_eo`), without a session.
//!
//! Everything Proton sends is bounded (`MAX_*`); what is decrypted stays in
//! memory.
use super::{Explained, ProtonError, Session, api_client_for, block_on, config};
use anyhow::{Context, Result, anyhow, bail, ensure};
use protected_email_bridge::{
    api::{
        mail::{DraftTemplate, draft_action},
        types::Addr,
    },
    crypto,
    manage::{
        addresses, ai, eo, filters, importer,
        keys::KeyManager,
        mail_settings::{self, AutoResponder, MailSettingChange},
        messages as manage_messages, newsletters,
        org::domains,
    },
    mobile::mail::{api as mapi, send as msend},
    smtp::{parse, pipeline, prefs},
};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use zeroize::Zeroizing;

/// The name of Picacho's own filter at Proton.
pub const FILTER_NAME: &str = "Picacho";
/// The most filters read.
const MAX_FILTERS: usize = 500;
/// The longest Sieve script sent.
const MAX_SIEVE: usize = 256 * 1024;
/// The most addresses, domains, subscriptions, importers and reports read.
const MAX_ADDRESSES: usize = 1000;
const MAX_DOMAINS: usize = 200;
const MAX_NEWSLETTERS: usize = 2000;
const MAX_IMPORTS: usize = 200;
/// The longest auto-responder message and signature kept, in bytes.
const MAX_RESPONDER: usize = 64 * 1024;
const MAX_SIGNATURE: usize = 64 * 1024;
/// The most a Scribe answer is read to, in bytes.
const MAX_SCRIBE: usize = 64 * 1024;
/// The most messages a conversation lists.
const MAX_CONVERSATION: usize = 500;
/// The shortest message password Proton takes, in characters.
pub const MIN_PASSWORD: usize = 8;
/// How far ahead an expiration must be (Proton's 15 minutes).
pub const MIN_EXPIRATION: i64 = 15 * 60;
/// The longest password hint, in characters.
const MAX_HINT: usize = 200;
/// The largest password-protected message opened (body and attachments).
const MAX_EO: usize = 50 * 1024 * 1024;

fn refused(e: ProtonError) -> anyhow::Error {
    match e.api() {
        Some(api) if api.code == 2023 => anyhow!(t!("sync-proton-expiration-too-soon")),
        Some(api) if api.code == 2511 => anyhow!(t!("sync-proton-undo-too-late")),
        Some(api) if api.code == 2500 => anyhow!(t!("sync-proton-already-sent")),
        _ => super::explain(e),
    }
}
trait Refused<T> {
    fn refused(self) -> Result<T>;
}
impl<T> Refused<T> for std::result::Result<T, ProtonError> {
    fn refused(self) -> Result<T> {
        self.map_err(refused)
    }
}

/// One of the account's filters at Proton.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtonFilter {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub sieve: String,
}

/// An address of the account, as its settings show it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProtonAddress {
    pub id: String,
    pub email: String,
    pub display_name: String,
    /// HTML.
    pub signature: String,
    pub enabled: bool,
    pub can_send: bool,
    /// The address's custom domain, where it is at one.
    pub domain_id: String,
    pub catch_all: bool,
}

/// A custom domain and what Proton found of its DNS records.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProtonDomain {
    pub id: String,
    pub name: String,
    /// The TXT record proving the domain is the account's.
    pub verify_code: String,
    pub verified: bool,
    pub mx: bool,
    pub spf: bool,
    pub dkim: bool,
    pub dmarc: bool,
    /// The DKIM records to add: (host, CNAME target).
    pub dkim_records: Vec<(String, String)>,
}

/// A newsletter Proton grouped the account's mail into.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Newsletter {
    pub id: String,
    pub name: String,
    pub sender: String,
    pub received: i64,
    pub unread: i64,
    pub unsubscribed: bool,
    /// Proton can unsubscribe for the person (one click).
    pub one_click: bool,
}

/// An Easy Switch import, as Proton reports it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    pub id: String,
    pub account: String,
    /// 0 queued, 1 running, 2 done, 3 failed, 4 paused, 5 cancelled, 6 delayed.
    pub state: i64,
    pub size: i64,
    pub started: i64,
}

/// An Easy Switch importer still at work.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportRunning {
    pub id: String,
    pub account: String,
}

/// The mail settings Picacho shows for a Proton account.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MailSettingsShown {
    pub sign: bool,
    pub attach_public_key: bool,
    /// PGP/MIME (16) rather than inline (8).
    pub pgp_mime: bool,
    pub html_drafts: bool,
    pub auto_save_contacts: bool,
    pub hide_remote_images: bool,
    pub auto_delete_days: Option<i64>,
    /// Conversations (0) rather than single messages (1).
    pub conversations: bool,
    pub categories: bool,
    pub delay_send_seconds: i64,
    /// Proton's server-side writing assistant is on (Scribe).
    pub scribe: bool,
}

/// How a message is sent through Proton beyond its MIME: delivered later
/// (`delivery_time`), held back for an undo (`delay_seconds`), deleted for
/// every recipient at a time (`expiration_time`), or readable by recipients
/// outside Proton only with a password.
#[derive(Clone, Default)]
pub struct SendOptions {
    pub delay_seconds: Option<i64>,
    pub delivery_time: Option<i64>,
    pub expiration_time: Option<i64>,
    pub password: Option<Zeroizing<String>>,
    pub hint: String,
}
impl std::fmt::Debug for SendOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendOptions")
            .field("delay_seconds", &self.delay_seconds)
            .field("delivery_time", &self.delivery_time)
            .field("expiration_time", &self.expiration_time)
            .field("password", &self.password.as_ref().map(|_| "…"))
            .finish()
    }
}
impl SendOptions {
    /// Nothing beyond a plain send.
    pub fn plain(&self) -> bool {
        self.delay_seconds.unwrap_or(0) <= 0
            && self.delivery_time.is_none()
            && self.expiration_time.is_none()
            && self.password.is_none()
    }
    /// What Proton would refuse, checked before anything is sent.
    pub fn check(&self, now: i64) -> Result<()> {
        if let Some(at) = self.delivery_time {
            ensure!(at > now, t!("sync-proton-schedule-in-the-past"));
        }
        if let Some(at) = self.expiration_time {
            ensure!(
                at >= now + MIN_EXPIRATION,
                t!("sync-proton-expiration-too-soon")
            );
        }
        if let Some(p) = &self.password {
            ensure!(
                p.chars().count() >= MIN_PASSWORD,
                t!("sync-proton-password-too-short", least = MIN_PASSWORD)
            );
        }
        ensure!(
            self.hint.chars().count() <= MAX_HINT,
            t!("sync-proton-hint-too-long", most = MAX_HINT)
        );
        Ok(())
    }
}

/// The Sieve check's first problem, said as Proton said it.
fn sieve_problem(issues: &[filters::SieveIssue]) -> Option<String> {
    let i = issues.first()?;
    Some(t!(
        "sync-proton-sieve-problem",
        line = i.from.line + 1,
        column = i.from.ch + 1,
        message = i.message.chars().take(500).collect::<String>()
    ))
}

/// Proton's EO link's message id: `…/eo/<id>`, on Proton's own hosts.
pub fn eo_id(link: &str) -> Option<String> {
    let url = url::Url::parse(link.trim()).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?.to_ascii_lowercase();
    let proton = ["proton.me", "protonmail.com", "protonmail.ch", "pm.me"]
        .iter()
        .any(|d| host == *d || host.ends_with(&format!(".{d}")));
    if !proton {
        return None;
    }
    let mut segments = url.path_segments()?;
    segments.find(|s| *s == "eo")?;
    let id = segments.next()?;
    let valid = !id.is_empty()
        && id.len() <= 512
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'=' | b'.'));
    valid.then(|| id.to_owned())
}

/// The text a Scribe answer streamed: each event's piece, OpenAI's shape
/// (`choices[].delta.content`) or a plain `content`.
fn scribe_piece(data: &str) -> Option<String> {
    let v: Value = serde_json::from_str(data).ok()?;
    let choice = v.get("choices").and_then(|c| c.get(0));
    choice
        .and_then(|c| {
            c.pointer("/delta/content")
                .or_else(|| c.pointer("/message/content"))
        })
        .or_else(|| v.get("content"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// Easy Switch's mapping of a source's folders: each into the Proton
/// folder Proton suggests (its Inbox, Sent…), else one of the same path.
fn import_mapping(folders: &[Value]) -> Vec<Value> {
    folders
        .iter()
        .filter_map(|f| {
            let source = f.get("Source").and_then(Value::as_str)?;
            let separator = f
                .get("Separator")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or("/");
            let destination = f
                .get("DestinationFolder")
                .and_then(Value::as_str)
                .filter(|d| !d.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| source.split(separator).collect::<Vec<_>>().join("/"));
            Some(json!({
                "Source": source,
                "Destinations": { "FolderPath": destination },
            }))
        })
        .collect()
}

fn address_of(a: &protected_email_bridge::mobile::core::Address) -> ProtonAddress {
    ProtonAddress {
        id: a.id.clone(),
        email: a.email.clone(),
        display_name: a.display_name.clone(),
        signature: a.signature.chars().take(MAX_SIGNATURE).collect(),
        enabled: a.is_enabled(),
        can_send: a.can_send(),
        domain_id: a.domain_id.clone(),
        catch_all: a.catch_all,
    }
}

fn domain_of(d: &domains::Domain) -> ProtonDomain {
    use domains::states;
    let dkim = d.dkim.as_ref();
    let dkim_records = dkim
        .and_then(|k| k.get("Config"))
        .and_then(Value::as_array)
        .map(|records| {
            records
                .iter()
                .take(16)
                .filter_map(|r| {
                    Some((
                        r.get("Hostname")?.as_str()?.to_owned(),
                        r.get("CNAME")?.as_str()?.to_owned(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    ProtonDomain {
        id: d.id.clone(),
        name: d.domain_name.clone(),
        verify_code: d.verify_code.clone(),
        verified: d.verify_state == states::verify::GOOD,
        mx: d.mx_state == states::mx::GOOD,
        spf: d.spf_state == states::spf::GOOD,
        dkim: dkim
            .and_then(|k| k.get("State"))
            .and_then(Value::as_i64)
            .is_some_and(|s| s == states::dkim::GOOD || s == states::dkim::DELEGATED),
        dmarc: matches!(
            d.dmarc_state,
            states::dmarc::GOOD | states::dmarc::GOOD_RELAXED
        ),
        dkim_records,
    }
}

fn report_of(v: &Value) -> Option<ImportReport> {
    Some(ImportReport {
        id: v.get("ID")?.as_str()?.to_owned(),
        account: v
            .get("Account")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .chars()
            .take(320)
            .collect(),
        state: v.get("State").and_then(Value::as_i64).unwrap_or(0),
        size: v.get("TotalSize").and_then(Value::as_i64).unwrap_or(0),
        started: v.get("CreateTime").and_then(Value::as_i64).unwrap_or(0),
    })
}

impl Session {
    /// The account's filters at Proton.
    pub fn proton_filters(&self) -> Result<Vec<ProtonFilter>> {
        let mut list = block_on(filters::list(&self.ctx.client)).explained()?;
        list.truncate(MAX_FILTERS);
        Ok(list
            .into_iter()
            .map(|f| ProtonFilter {
                enabled: f.status == 1,
                id: f.id,
                name: f.name,
                sieve: if f.sieve.len() > MAX_SIEVE {
                    String::new()
                } else {
                    f.sieve
                },
            })
            .collect())
    }
    /// Has Proton check a script without saving it.
    pub fn check_sieve(&self, text: &str) -> Result<()> {
        ensure!(
            text.len() <= MAX_SIEVE,
            t!("sync-sieve-the-script-is-too-long", kb = MAX_SIEVE / 1024)
        );
        let issues = block_on(filters::check(
            &self.ctx.client,
            text,
            protected_email_bridge::config::limits::manage::FILTER_VERSION,
        ))
        .explained()?;
        match sieve_problem(&issues) {
            Some(problem) => bail!(problem),
            None => Ok(()),
        }
    }
    /// Saves Picacho's filter (`id`, else a new one) with `text`, turned
    /// on, once Proton checked it.
    pub fn save_proton_filter(&self, id: Option<&str>, text: &str) -> Result<()> {
        self.check_sieve(text)?;
        let body = json!({
            "Name": FILTER_NAME,
            "Status": 1,
            "Version": protected_email_bridge::config::limits::manage::FILTER_VERSION,
            "Sieve": text,
        });
        let api = &self.ctx.client;
        block_on(async {
            match id {
                Some(id) => {
                    filters::update(api, id, &body).await?;
                    filters::set_enabled(api, id, true).await
                }
                None => filters::create(api, &body, None).await.map(|_| ()),
            }
        })
        .explained()
    }
    pub fn delete_proton_filter(&self, id: &str) -> Result<()> {
        block_on(filters::delete(&self.ctx.client, id)).explained()
    }
    /// The mail settings, all of them, as Proton keeps them.
    fn full_settings(&self) -> Result<protected_email_bridge::mobile::mail::model::MailSettings> {
        block_on(mapi::get_settings(&self.ctx.client)).explained()
    }
    /// The auto-responder; `None` where Proton keeps none (plans without one).
    pub fn auto_responder(&self) -> Result<Option<AutoResponder>> {
        let settings = self.full_settings()?;
        Ok(settings
            .extra
            .get("AutoResponder")
            .filter(|v| !v.is_null())
            .and_then(|v| serde_json::from_value::<AutoResponder>(v.clone()).ok())
            .map(|mut r| {
                r.message = r.message.chars().take(MAX_RESPONDER).collect();
                r.subject = r.subject.chars().take(1000).collect();
                r
            }))
    }
    pub fn set_auto_responder(&self, reply: &AutoResponder) -> Result<()> {
        ensure!(
            reply.message.len() <= MAX_RESPONDER,
            t!("sync-proton-reply-too-long")
        );
        block_on(mail_settings::change(
            &self.ctx.client,
            &MailSettingChange::AutoResponder(reply.clone()),
        ))
        .explained()
        .map(|_| ())
    }
    /// The mail settings Picacho shows.
    pub fn mail_settings_shown(&self) -> Result<MailSettingsShown> {
        let s = self.full_settings()?;
        let scribe = block_on(protected_email_bridge::manage::security::get_settings(
            &self.ctx.client,
        ))
        .map(|u| u.ai_assistant_flags == ai::assistant_flags::SERVER_SIDE)
        .unwrap_or(false);
        Ok(MailSettingsShown {
            sign: s.sign,
            attach_public_key: s.attach_public_key,
            pgp_mime: s.pgp_scheme != 8,
            html_drafts: s.draft_mime_type != "text/plain",
            auto_save_contacts: s.auto_save_contacts,
            hide_remote_images: s.hide_remote_images,
            auto_delete_days: s.auto_delete_spam_and_trash_days.filter(|d| *d > 0),
            conversations: s.view_mode == 0,
            categories: s.mail_category_view,
            delay_send_seconds: s.delay_send_seconds,
            scribe,
        })
    }
    /// Changes one mail setting.
    pub fn change_mail_setting(&self, change: &MailSettingChange) -> Result<()> {
        block_on(mail_settings::change(&self.ctx.client, change))
            .explained()
            .map(|_| ())
    }
    /// Turns Proton's inbox categories (Social, Promotions…) on or off.
    pub fn set_category_view(&self, on: bool) -> Result<()> {
        block_on(mapi::put_mail_category_view(&self.ctx.client, on))
            .explained()
            .map(|_| ())
    }
    /// Turns Proton's server-side writing assistant on, or off.
    pub fn set_scribe(&self, on: bool) -> Result<()> {
        use protected_email_bridge::manage::security::{SettingChange, change_setting};
        let manager = protected_email_bridge::manage::Manager::new(
            self.ctx.client.clone(),
            std::sync::Arc::new(management_config()),
            &self.ctx.user().name,
            None,
        );
        let flags = if on {
            ai::assistant_flags::SERVER_SIDE
        } else {
            ai::assistant_flags::OFF
        };
        block_on(change_setting(
            &manager,
            &SettingChange::AiAssistantFlags(flags),
        ))
        .explained()
        .map(|_| ())
    }
    /// The account's addresses, in Proton's order: the first is the one
    /// mail is sent from by default.
    pub fn proton_address_list(&self) -> Result<Vec<ProtonAddress>> {
        let mut list = block_on(addresses::list(&self.ctx.client)).explained()?;
        list.truncate(MAX_ADDRESSES);
        list.sort_by_key(|a| a.order);
        Ok(list.iter().map(address_of).collect())
    }
    /// The domains a new address may be at: Proton's own, its premium
    /// short ones (pm.me) and the account's verified custom domains.
    pub fn address_domains(&self) -> Result<Vec<String>> {
        let api = &self.ctx.client;
        let mut out: Vec<String> = block_on(domains::available(api, None)).explained()?;
        out.extend(block_on(domains::premium(api)).unwrap_or_default());
        if let Ok(custom) = block_on(domains::list(api)) {
            out.extend(
                custom
                    .iter()
                    .filter(|d| d.verify_state == domains::states::verify::GOOD)
                    .map(|d| d.domain_name.clone()),
            );
        }
        let mut seen = std::collections::HashSet::new();
        out.retain(|d| !d.is_empty() && seen.insert(d.to_ascii_lowercase()));
        out.truncate(MAX_DOMAINS);
        Ok(out)
    }
    /// The premium short domain (pm.me) addresses are activated at, where
    /// the account's plan offers one.
    pub fn premium_domain(&self) -> Result<Option<String>> {
        let premium = block_on(domains::premium(&self.ctx.client)).explained()?;
        Ok(premium.into_iter().find(|d| !d.trim().is_empty()))
    }
    /// Makes an address (`local@domain`) with its key, as Proton's settings
    /// do; the address list is read again for sending.
    pub fn create_proton_address(
        &self,
        local: &str,
        domain: &str,
        display_name: &str,
    ) -> Result<ProtonAddress> {
        let local = local.trim();
        let domain = domain.trim();
        ensure!(
            !local.is_empty()
                && local.len() <= 64
                && !local.contains(['@', ' ', '\r', '\n'])
                && !domain.is_empty()
                && !domain.contains(['@', ' ', '/']),
            t!("sync-proton-address-invalid")
        );
        let api = &self.ctx.client;
        let made = block_on(addresses::create(
            api,
            &addresses::NewAddress {
                local: local.to_owned(),
                domain: domain.to_owned(),
                display_name: Some(display_name.trim().to_owned()).filter(|n| !n.is_empty()),
                ..Default::default()
            },
        ))
        .explained()?;
        let manager = protected_email_bridge::manage::Manager::new(
            api.clone(),
            std::sync::Arc::new(management_config()),
            &self.ctx.user().name,
            None,
        );
        let keys = KeyManager::new(manager, None);
        let ring = self.ctx.user_ring();
        block_on(keys.create_address_key(&made, &[], &ring, 4, None, None)).explained()?;
        self.refresh_addresses();
        Ok(address_of(&made))
    }
    /// Puts the addresses in this order (`ids`): the first sends by default.
    pub fn order_proton_addresses(&self, ids: &[String]) -> Result<()> {
        block_on(addresses::set_order(&self.ctx.client, ids)).explained()?;
        self.refresh_addresses();
        Ok(())
    }
    /// The display name and HTML signature of an address.
    pub fn update_proton_address(
        &self,
        id: &str,
        display_name: &str,
        signature: &str,
    ) -> Result<()> {
        ensure!(
            signature.len() <= MAX_SIGNATURE,
            t!("sync-proton-signature-too-long")
        );
        block_on(protected_email_bridge::mobile::core::update_address(
            &self.ctx.client,
            id,
            Some(display_name.trim()),
            Some(signature),
        ))
        .explained()?;
        self.refresh_addresses();
        Ok(())
    }
    /// The address list read again, so sending knows of a change.
    fn refresh_addresses(&self) {
        if let Ok(addresses) = block_on(self.ctx.client.get_addresses()) {
            self.ctx.set_addresses(addresses);
            self.ctx.unlock_address_rings();
        }
    }
    /// The account's custom domains.
    pub fn proton_domains(&self) -> Result<Vec<ProtonDomain>> {
        let mut list = block_on(domains::list(&self.ctx.client)).explained()?;
        list.truncate(MAX_DOMAINS);
        Ok(list.iter().map(domain_of).collect())
    }
    /// Adds a custom domain; its records are then to be set at its DNS.
    pub fn add_proton_domain(&self, name: &str) -> Result<ProtonDomain> {
        let name = name.trim().trim_end_matches('.').to_ascii_lowercase();
        ensure!(
            name.contains('.')
                && name.len() <= 253
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-'),
            t!("sync-proton-domain-invalid")
        );
        let d = block_on(domains::create(&self.ctx.client, &name, Some(true), None)).explained()?;
        Ok(domain_of(&d))
    }
    /// Has Proton look at a domain's DNS records again.
    pub fn check_proton_domain(&self, id: &str) -> Result<ProtonDomain> {
        let d = block_on(domains::get(&self.ctx.client, id, true)).explained()?;
        Ok(domain_of(&d))
    }
    pub fn remove_proton_domain(&self, id: &str) -> Result<()> {
        block_on(domains::delete(&self.ctx.client, id)).explained()
    }
    /// Makes `address` the domain's catch-all (mail to any address there
    /// that doesn't exist comes to it), or none.
    pub fn set_catch_all(&self, domain: &str, address: Option<&str>) -> Result<()> {
        block_on(domains::set_catch_all(&self.ctx.client, domain, address)).explained()
    }
    /// A label's or folder's colour (`#rrggbb`), by id.
    pub fn set_label_color(&self, id: &str, color: &str) -> Result<()> {
        let color = color.trim();
        ensure!(
            color.len() == 7
                && color.starts_with('#')
                && color[1..].bytes().all(|b| b.is_ascii_hexdigit()),
            t!("sync-proton-color-invalid")
        );
        let old = self
            .ctx
            .label(id)
            .with_context(|| t!("sync-proton-that-folder-no-longer-exists-at"))?;
        let parent = Some(old.parent_id.as_str()).filter(|p| !p.is_empty());
        let label =
            block_on(self.ctx.client.update_label(id, &old.name, color, parent)).explained()?;
        self.ctx.put_label(label);
        Ok(())
    }
    /// Every label's and folder's colour, by id.
    pub fn label_colors(&self) -> Vec<(String, String)> {
        self.ctx
            .labels()
            .into_values()
            .filter(|l| !l.color.is_empty())
            .map(|l| (l.id, l.color))
            .collect()
    }
    /// The newsletters Proton found in the account's mail.
    pub fn newsletters(&self) -> Result<Vec<Newsletter>> {
        let q = newsletters::Query {
            page_size: Some(100),
            sort: vec![(newsletters::SortField::LastReceivedTime, false)],
            ..Default::default()
        };
        let mut list = block_on(newsletters::list_all(&self.ctx.client, &q)).explained()?;
        list.truncate(MAX_NEWSLETTERS);
        Ok(list
            .into_iter()
            .map(|n| Newsletter {
                one_click: n.unsubscribe_methods.one_click.is_some(),
                id: n.id,
                name: n.name.chars().take(200).collect(),
                sender: n.sender_address.chars().take(320).collect(),
                received: n.received_message_count,
                unread: n.unread_message_count,
                unsubscribed: n.unsubscribed,
            })
            .collect())
    }
    /// Has Proton unsubscribe from a newsletter, from its own servers.
    pub fn unsubscribe_newsletter(&self, id: &str) -> Result<()> {
        block_on(newsletters::unsubscribe(&self.ctx.client, id)).explained()
    }
    /// Moves a newsletter's mail, past and to come, to Archive, read.
    pub fn archive_newsletter(&self, id: &str) -> Result<()> {
        block_on(newsletters::filter(
            &self.ctx.client,
            id,
            newsletters::ApplyTo::All,
            Some(protected_email_bridge::api::types::label_id::ARCHIVE),
            Some(true),
        ))
        .explained()
        .map(|_| ())
    }
    pub fn forget_newsletter(&self, id: &str) -> Result<()> {
        block_on(newsletters::delete(&self.ctx.client, id)).explained()
    }
    /// One-click unsubscribing from the newsletter a message came from,
    /// done by Proton's servers, so the device isn't seen by the sender.
    pub fn unsubscribe_message(&self, message: &str) -> Result<()> {
        block_on(manage_messages::unsubscribe(&self.ctx.client, message)).explained()
    }
    /// Where Easy Switch would read `email`'s mail: its IMAP host and port.
    pub fn import_source(&self, email: &str) -> Result<(String, u16)> {
        let info =
            block_on(importer::mail_auth_info(&self.ctx.client, email.trim())).explained()?;
        let host = info
            .get("ImapHost")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let port = info
            .get("ImapPort")
            .and_then(Value::as_u64)
            .and_then(|p| u16::try_from(p).ok())
            .unwrap_or(993);
        Ok((host, port))
    }
    /// Starts an Easy Switch import of `email`'s mail over IMAP (its
    /// password or app password sent to Proton, which reads it), every
    /// folder into its Proton counterpart, labelled with where it came
    /// from, for the address `to`.
    pub fn start_import(
        &self,
        email: &str,
        password: &str,
        host: &str,
        port: u16,
        to: &str,
    ) -> Result<()> {
        let email = email.trim();
        let host = host.trim();
        ensure!(
            email.contains('@') && !email.contains([' ', '\r', '\n']),
            t!("sync-proton-address-invalid")
        );
        ensure!(
            !host.is_empty() && !host.contains(['/', ' ', '\r', '\n']),
            t!("sync-proton-import-host-invalid")
        );
        let address = self
            .ctx
            .owned_address(to)
            .with_context(|| t!("sync-proton-isnt-one-of-this-proton-accounts", from = to))?;
        let api = &self.ctx.client;
        let request = importer::ImporterRequest {
            mail: Some(importer::MailImporter {
                account: email.to_owned(),
                imap_host: Some(host.to_owned()),
                imap_port: Some(port),
                sasl: "PLAIN".into(),
                code: Some(password.to_owned()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let id = block_on(importer::create_importer(api, &request)).explained()?;
        ensure!(!id.is_empty(), t!("sync-proton-import-refused"));
        let mut folders = block_on(importer::mail_folders(api, &id, None)).explained()?;
        folders.truncate(MAX_IMPORTS * 10);
        let mapping = import_mapping(&folders);
        let label: String = email.chars().take(100).collect();
        let products = json!({
            "Mail": {
                "AddressID": address.id,
                "ImportLabel": {
                    "Name": label,
                    "Color": protected_email_bridge::config::limits::NEW_LABEL_COLOR,
                    "Type": 1,
                },
                "Mapping": mapping,
            }
        });
        block_on(importer::start(api, &id, &products)).explained()
    }
    /// Easy Switch's imports, newest first, and those still running.
    pub fn imports(&self) -> Result<(Vec<ImportReport>, Vec<ImportRunning>)> {
        let api = &self.ctx.client;
        let mut reports: Vec<ImportReport> = block_on(importer::reports(api))
            .explained()?
            .iter()
            .take(MAX_IMPORTS)
            .filter_map(report_of)
            .collect();
        reports.sort_by_key(|r| std::cmp::Reverse(r.started));
        let running = block_on(importer::importers(api))
            .explained()?
            .iter()
            .take(MAX_IMPORTS)
            .filter(|i| i.get("Active").and_then(Value::as_bool).unwrap_or(true))
            .filter_map(|i| {
                Some(ImportRunning {
                    id: i.get("ID")?.as_str()?.to_owned(),
                    account: i
                        .get("Account")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .chars()
                        .take(320)
                        .collect(),
                })
            })
            .collect();
        Ok((reports, running))
    }
    pub fn cancel_import(&self, id: &str) -> Result<()> {
        block_on(importer::cancel_or_resume(
            &self.ctx.client,
            id,
            &["Mail".to_owned()],
            false,
        ))
        .explained()
    }
    /// Asks Proton's Scribe to write: `instructions` as the system's words,
    /// `text` as the person's. Stops at `cancel`.
    pub fn scribe(&self, instructions: &str, text: &str, cancel: &AtomicBool) -> Result<String> {
        use futures::StreamExt;
        let api = &self.ctx.client;
        block_on(async {
            let model = ai::models(api)
                .await
                .ok()
                .and_then(|models| {
                    models.iter().find_map(|m| {
                        m.get("id")
                            .or_else(|| m.get("ModelID"))
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    })
                })
                .unwrap_or_else(|| "default".into());
            let request = ai::CompletionRequest {
                model,
                messages: vec![
                    ai::ChatMessage {
                        role: "system".into(),
                        content: instructions.to_owned(),
                        encrypted: None,
                    },
                    ai::ChatMessage {
                        role: "user".into(),
                        content: text.to_owned(),
                        encrypted: None,
                    },
                ],
                stream: true,
                lumo: Some(ai::LumoOptions {
                    client_type: "lumo_mail".into(),
                    ..Default::default()
                }),
                ..Default::default()
            };
            let mut events = Box::pin(ai::complete(api, &request, None).await.explained()?);
            let mut out = String::new();
            while let Some(event) = events.next().await {
                if cancel.load(Ordering::Relaxed) {
                    return Err(crate::manage::summarize::Stopped.into());
                }
                let (_, data) = event.explained()?;
                if data.trim() == "[DONE]" {
                    break;
                }
                if let Some(piece) = scribe_piece(&data) {
                    out.push_str(&piece);
                    if out.len() > MAX_SCRIBE {
                        break;
                    }
                }
            }
            Ok(out)
        })
    }
    /// The messages of a conversation, by Proton's conversation API.
    pub fn conversation_ids(&self, conversation: &str) -> Result<Vec<String>> {
        let (_, messages) =
            block_on(mapi::get_conversation(&self.ctx.client, conversation)).explained()?;
        Ok(messages
            .into_iter()
            .take(MAX_CONVERSATION)
            .map(|m| m.id)
            .collect())
    }
    /// Snoozes conversations until `until` (Unix seconds) with Proton's own
    /// snooze: they leave the inbox for Proton's Snoozed, and Proton brings
    /// them back. Returns those Proton refused.
    pub fn snooze_conversations(&self, ids: &[String], until: i64) -> Result<Vec<String>> {
        let r = block_on(mapi::conversations::snooze(&self.ctx.client, ids, until)).explained()?;
        Ok(r.failed(&[]))
    }
    pub fn unsnooze_conversations(&self, ids: &[String]) -> Result<()> {
        block_on(mapi::conversations::unsnooze(&self.ctx.client, ids))
            .explained()
            .map(|_| ())
    }
    /// When messages delete themselves (Unix seconds; none for 0), and
    /// their conversations, by message id.
    pub fn message_details(&self, ids: &[String]) -> Result<Vec<(String, i64, String)>> {
        let found = block_on(mapi::messages_by_id(&self.ctx.client, ids)).explained()?;
        Ok(found
            .into_iter()
            .map(|m| (m.id, m.expiration_time, m.conversation_id))
            .collect())
    }
    /// Sets or clears (`None`) when messages delete themselves.
    pub fn set_expiration(&self, ids: &[String], at: Option<i64>) -> Result<()> {
        if let Some(at) = at {
            ensure!(
                at > chrono::Utc::now().timestamp(),
                t!("sync-proton-expiration-too-soon")
            );
        }
        block_on(manage_messages::set_expiration(&self.ctx.client, ids, at)).refused()
    }
    /// Takes back a message sent with an undo delay, or one scheduled:
    /// it is a draft again. Returns its id, now a draft's.
    pub fn cancel_send(&self, id: &str) -> Result<String> {
        let m = block_on(mapi::messages::cancel_send(&self.ctx.client, id)).refused()?;
        Ok(m.id)
    }
    /// Sends a finished MIME message with Proton's options (`send` where
    /// there are none): the draft made and its attachments uploaded as
    /// Proton Mail Bridge does, each recipient's package built with the
    /// message password where they can't be reached encrypted otherwise.
    /// Returns the sent message's id.
    pub fn send_with(
        &self,
        from: &str,
        recipients: &[String],
        raw: &[u8],
        options: &SendOptions,
    ) -> Result<String> {
        if options.plain() {
            return self.send(from, recipients, raw);
        }
        options.check(chrono::Utc::now().timestamp())?;
        let ctx = &self.ctx;
        let sender = ctx
            .owned_address(from)
            .filter(|a| a.send && a.is_enabled())
            .with_context(|| t!("sync-proton-isnt-one-of-this-proton-accounts", from = from))?;
        let recipients: Vec<String> = recipients
            .iter()
            .map(|r| r.trim().to_owned())
            .filter(|r| !r.is_empty())
            .collect();
        ensure!(
            !recipients.is_empty(),
            t!("manage-proton-add-at-least-one-recipient")
        );
        self.refuse_contradicted(&recipients)?;
        block_on(async {
            let settings = ctx.mail_settings().await.explained()?;
            let auto_save = mapi::get_settings(&ctx.client)
                .await
                .map(|s| s.auto_save_contacts)
                .unwrap_or(true);
            let ring = ctx.keyring(&sender.id).explained()?;
            let parsed = parse::parse_message(raw, false).explained()?;
            let mut root = parsed.root;
            parse::ensure_text_part(&mut root);
            if settings.attach_public_key {
                let pk = ring.first().explained()?.public_key();
                parse::attach_public_key(
                    &mut root,
                    &crypto::armored_public_key(&pk).explained()?,
                    &crypto::first_identity_name(&pk),
                    &crypto::fingerprint_hex(&pk),
                );
            }
            let model = parse::finish_model(root, false).explained()?;
            let (parent, replaced) = pipeline::resolve_parent(ctx, &model, &sender.id).await;
            let mut from_addr = model
                .from
                .clone()
                .unwrap_or_else(|| Addr::new(sender.display_name.clone(), sender.email.clone()));
            from_addr.address = pipeline::canonical_sender(&from_addr.address, &sender);
            let listed = |a: &Addr| {
                recipients
                    .iter()
                    .any(|r| r.eq_ignore_ascii_case(&a.address))
            };
            let to: Vec<Addr> = model.to.iter().filter(|a| listed(a)).cloned().collect();
            let cc = model.cc.clone();
            let mut bcc = model.bcc.clone();
            for r in &recipients {
                let present = to
                    .iter()
                    .chain(&cc)
                    .chain(&bcc)
                    .any(|a| a.address.eq_ignore_ascii_case(r));
                if !present {
                    bcc.push(Addr::new("", r.clone()));
                }
            }
            let body = match model.mime_type.as_str() {
                "text/plain" => &model.plain_body,
                _ => &model.rich_body,
            };
            let action = match (&model.in_reply_to, &model.forward_id) {
                (Some(irt), Some(fwd)) if irt == fwd => draft_action::FORWARD,
                (Some(_), _) => draft_action::REPLY,
                _ => draft_action::FORWARD,
            };
            let template = DraftTemplate {
                subject: model.subject.clone(),
                sender: from_addr,
                to_list: to,
                cc_list: cc,
                bcc_list: bcc,
                body: ring.encrypt_armored(body.as_bytes(), false).explained()?,
                mime_type: model.mime_type.clone(),
                unread: false,
                external_id: model.external_id.clone(),
            };
            let draft = ctx
                .client
                .create_draft(&template, parent.as_deref(), action)
                .await
                .refused()?;
            let draft_id = draft.metadata.id.clone();
            let first = ring.first().explained()?;
            let mut attachments = Vec::with_capacity(model.attachments.len());
            for a in &model.attachments {
                let (id, session_key) = pipeline::upload_attachment(ctx, &draft_id, a, &ring)
                    .await
                    .explained()?;
                attachments.push(msend::PackAttachment {
                    id,
                    session_key,
                    signature: first.sign_detached(&a.data).ok(),
                });
            }
            let mut everyone: Vec<String> = Vec::new();
            for a in draft
                .metadata
                .to_list
                .iter()
                .chain(&draft.metadata.cc_list)
                .chain(&draft.metadata.bcc_list)
            {
                if !everyone.iter().any(|x| x.eq_ignore_ascii_case(&a.address)) {
                    everyone.push(a.address.clone());
                }
            }
            let password = options.password.as_ref();
            let mut prefs_of = Vec::with_capacity(everyone.len());
            for email in &everyone {
                let p = prefs::resolve(ctx, email, &model.mime_type, &settings)
                    .await
                    .map_err(|e| match &e {
                        ProtonError::NotFound(s) if s.starts_with("recipient:") => {
                            anyhow!(t!("sync-proton-no-such-recipient", address = email.clone()))
                        }
                        _ => super::explain(e),
                    })?;
                prefs_of.push((
                    email.clone(),
                    recipient_prefs(p, password.is_some(), &model.mime_type),
                ));
            }
            let eo = match password {
                Some(pw)
                    if prefs_of
                        .iter()
                        .any(|(_, p)| p.scheme == prefs::scheme::ENCRYPTED_OUTSIDE) =>
                {
                    let (signed, modulus_id) = ctx.client.auth_modulus().await.explained()?;
                    let deployment = config();
                    let key = crypto::parse_public_key(deployment.modulus_signing_key.as_bytes())
                        .explained()?;
                    Some(msend::EoContext {
                        password: pw.as_bytes().to_vec(),
                        hint: options.hint.trim().to_owned(),
                        modulus: protected_email_bridge::srp::verify_modulus(&signed, &key)
                            .explained()?,
                        modulus_id,
                        salt_suffix: deployment.srp_salt_suffix,
                    })
                }
                _ => None,
            };
            let bodies = msend::Bodies {
                html: model.rich_body.clone(),
                plain: model.plain_body.clone(),
                mime: model.mime_body.clone(),
            };
            let packages =
                msend::build_packages(&ring, &prefs_of, &bodies, &attachments, true, eo.as_ref())
                    .explained()?;
            let sent = mapi::send_draft(
                &ctx.client,
                &draft_id,
                &packages,
                &mapi::SendOptions {
                    auto_save_contacts: auto_save,
                    delay_seconds: options
                        .delay_seconds
                        .filter(|d| *d > 0 && options.delivery_time.is_none()),
                    delivery_time: options.delivery_time,
                    expiration_time: options.expiration_time,
                    expires_in: None,
                    source: None,
                },
            )
            .await
            .refused()?;
            if !replaced.is_empty() {
                let _ = ctx.client.delete_messages(&replaced).await;
            }
            Ok(sent.sent.map(|m| m.metadata.id).unwrap_or(draft_id))
        })
    }
}

/// A recipient's preferences as the package builder takes them: Proton's
/// own adjustments (no PGP/inline; signed clear mail as PGP/MIME), and the
/// message password for one who can't otherwise be written to encrypted.
fn recipient_prefs(
    p: prefs::SendPreferences,
    password: bool,
    draft_mime: &str,
) -> msend::RecipientPrefs {
    let mut scheme = p.scheme;
    if scheme == prefs::scheme::PGP_INLINE {
        scheme = prefs::scheme::PGP_MIME;
    }
    if scheme == prefs::scheme::CLEAR && p.sign && !p.internal {
        scheme = prefs::scheme::CLEAR_MIME;
    }
    let (mut encrypt, mut sign) = (p.encrypt, p.sign);
    if password && !p.internal && !encrypt {
        scheme = prefs::scheme::ENCRYPTED_OUTSIDE;
        encrypt = true;
        sign = true;
    }
    msend::RecipientPrefs {
        encrypt,
        sign,
        scheme,
        mime_type: msend::mime_for(scheme, draft_mime, Some(&p.mime_type)),
        key: p.pub_key,
        pinned: false,
        encryption_disabled: false,
        internal: p.internal,
        warnings: Vec::new(),
        kt: None,
    }
}

/// What managing the account's keys needs of the deployment.
pub(super) fn management_config() -> protected_email_bridge::config::ManagementConfig {
    protected_email_bridge::config::ManagementConfig {
        sig_context_notation: super::drive::SIG_CONTEXT_NOTATION.into(),
        ..Default::default()
    }
}

/// A password-protected message someone sent through Proton, opened with
/// its password (the link's id, `eo_id`): as a whole MIME message, its
/// attachments in it. Nothing is kept: the caller shows it.
pub fn open_eo(id: &str, password: &str) -> Result<Vec<u8>> {
    ensure!(
        !password.is_empty() && password.len() <= 1024,
        t!("sync-proton-wrong-password")
    );
    let api = api_client_for(config(), crate::sync::proxy::Route::ambient()).explained()?;
    block_on(async {
        let session = eo::EoSession::open(&api, id, password.as_bytes())
            .await
            .map_err(|e| match e {
                ProtonError::Auth(_) => anyhow!(t!("sync-proton-wrong-password")),
                e => super::explain(e),
            })?;
        let opened = session.message().await.explained()?;
        let mut total = opened.body.len();
        ensure!(total <= MAX_EO, t!("sync-proton-eo-too-large"));
        let mut files = Vec::new();
        for a in opened.message.attachments.iter().take(100) {
            let size = usize::try_from(a.size).unwrap_or(usize::MAX);
            total = total.saturating_add(size);
            ensure!(total <= MAX_EO, t!("sync-proton-eo-too-large"));
            let data = session.attachment(a).await.explained()?;
            ensure!(
                data.len() <= size.max(1) * 2 + 1024,
                t!("sync-proton-eo-too-large")
            );
            files.push((a.name.clone(), a.mime_type.clone(), data));
        }
        eo_message(&opened.message, &opened.body, &files)
    })
}

/// The longest reply to a password-protected message, in bytes.
const MAX_EO_REPLY: usize = 64 * 1024;

/// Plain text as the HTML of a reply: escaped, line breaks kept.
fn reply_html(text: &str) -> String {
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace("\r\n", "\n");
    format!("<div>{}</div>", escaped.replace('\n', "<br>"))
}

/// Answers a password-protected message sent through Proton (its link's
/// id, `eo_id`) with `text`, as Proton's page for it does: encrypted to
/// the sender's key as Proton serves it (Proton's page checks it no
/// further), and with the password, so it shows among the message's
/// replies. Proton takes at most five replies a message, each with at
/// most ten `files`, encrypted to the sender's key; files alone are a
/// reply.
pub fn reply_eo(
    id: &str,
    password: &str,
    text: &str,
    files: &[crate::sync::mime::ReplyFile],
) -> Result<()> {
    ensure!(
        !password.is_empty() && password.len() <= 1024,
        t!("sync-proton-wrong-password")
    );
    ensure!(
        !text.trim().is_empty() || !files.is_empty(),
        t!("sync-proton-eo-reply-empty")
    );
    ensure!(
        text.len() <= MAX_EO_REPLY,
        t!("sync-proton-eo-reply-too-long")
    );
    crate::sync::mime::reply_files_fit(files)?;
    let attachments: Vec<eo::ReplyAttachment> = files
        .iter()
        .map(|f| eo::ReplyAttachment {
            filename: f.name.clone(),
            mime_type: f.mime_type.clone(),
            content_id: None,
            data: f.data.clone(),
        })
        .collect();
    let api = api_client_for(config(), crate::sync::proxy::Route::ambient()).explained()?;
    block_on(async {
        let session = eo::EoSession::open(&api, id, password.as_bytes())
            .await
            .map_err(|e| match e {
                ProtonError::Auth(_) => anyhow!(t!("sync-proton-wrong-password")),
                e => super::explain(e),
            })?;
        let opened = session.message().await.explained()?;
        session
            .reply(&opened, &reply_html(text), &attachments)
            .await
            .map_err(|e| match e {
                ProtonError::Limit(_) => anyhow!(t!("sync-proton-eo-too-many-replies")),
                e => super::explain(e),
            })?;
        Ok(())
    })
}

/// An opened EO message as MIME.
fn eo_message(
    m: &eo::EoMessage,
    body: &[u8],
    files: &[(String, String, Vec<u8>)],
) -> Result<Vec<u8>> {
    use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart, header::ContentType};
    let mailbox = |name: &str, address: &str| -> Option<Mailbox> {
        let address = address.trim().parse().ok()?;
        Some(Mailbox::new(
            Some(name.trim().to_owned()).filter(|n| !n.is_empty()),
            address,
        ))
    };
    let sender = m
        .sender
        .as_ref()
        .and_then(|s| mailbox(&s.name, &s.address))
        .or_else(|| mailbox(&m.sender_name, &m.sender_address))
        .context(t!("sync-proton-eo-unreadable"))?;
    let mut builder = lettre::Message::builder()
        .from(sender)
        .subject(m.subject.chars().take(1000).collect::<String>());
    for to in m.to_list.iter().take(500) {
        if let Some(b) = mailbox(&to.name, &to.address) {
            builder = builder.to(b);
        }
    }
    for cc in m.cc_list.iter().take(500) {
        if let Some(b) = mailbox(&cc.name, &cc.address) {
            builder = builder.cc(b);
        }
    }
    if m.time > 0 {
        builder =
            builder.date(std::time::UNIX_EPOCH + std::time::Duration::from_secs(m.time as u64));
    }
    let text = String::from_utf8_lossy(body).into_owned();
    let body = if m.mime_type.eq_ignore_ascii_case("text/plain") {
        SinglePart::plain(text)
    } else {
        SinglePart::html(text)
    };
    let mut parts = MultiPart::mixed().singlepart(body);
    for (name, mime, data) in files {
        let kind = ContentType::parse(mime)
            .unwrap_or_else(|_| ContentType::parse("application/octet-stream").expect("valid"));
        parts = parts.singlepart(Attachment::new(name.clone()).body(data.clone(), kind));
    }
    let message = builder
        .multipart(parts)
        .map_err(|_| anyhow!(t!("sync-proton-eo-unreadable")))?;
    Ok(message.formatted())
}

#[cfg(test)]
#[path = "mail_extras_tests.rs"]
mod tests;
