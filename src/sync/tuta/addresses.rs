//! The account's addresses and what Tuta keeps with them (§11.14, §18.5):
//!
//! - The primary address and its aliases, on the user's group info (sys#14:
//!   the address [22], aliases [687] each with an enabled flag [784]).
//!   Aliases are added, turned off and on again through
//!   `mailaddressaliasservice`, the primary address changed through
//!   `changeprimaryaddressservice` (`AccountManager`).
//! - A sender name per address (the mailbox properties, {M}#1195), which
//!   Tuta's apps write in From. Tuta's server doesn't: the name in the
//!   message's own From is sent, so Picacho keeps them in its identities.
//! - Signatures: the mail-account properties' type for new mail and for
//!   replies, the custom signatures, and the company signature filled in
//!   (§11.15).
//! - The mail-account properties Tuta's apps go by: the default sender, plain
//!   text only, and adding recipients to contacts.
//! - The customer's custom domains (the customer info's domain infos,
//!   sys#696), their catch-all mailbox and DNS check, for administrators.
use super::{Explained, Session, TutaError, block_on, explain};
use anyhow::{Result, anyhow, ensure};
use safe_email_bridge::entity::Entity;
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::mail::settings::MailAccountProperties;
use safe_email_bridge::mail::signatures::{SignatureSettings, SignatureType};
use safe_email_bridge::manage::{AccountManager, AliasCounts, DomainCheck};

/// The user's group info (sys#14) and its parts.
const GROUP_INFO: u64 = 14;
const PRIMARY: u64 = 22;
const ALIASES: u64 = 687;
const ALIAS_ADDRESS: u64 = 686;
const ALIAS_ENABLED: u64 = 784;
/// The customer info's domain infos (sys#148 [726], sys#696).
const DOMAIN_INFOS: u64 = 726;
const DOMAIN_NAME: u64 = 698;
const CATCH_ALL: u64 = 1044;
/// The most addresses, signatures and domains read.
pub const MAX_LISTED: usize = 500;
/// The longest sender name and signature name written.
pub const MAX_NAME: usize = 256;
/// The largest signature written (its HTML).
pub const MAX_SIGNATURE: usize = 64 * 1024;
/// Tuta's own domains, which aliases on paid plans may use.
pub const TUTA_DOMAINS: [&str; 6] = [
    "tuta.com",
    "tutanota.com",
    "tutanota.de",
    "tutamail.com",
    "tuta.io",
    "keemail.me",
];
/// The most domains offered for a new alias.
const MAX_OFFERED: usize = 24;
/// RFC 5321 §4.5.3.1: the longest local part and address.
const MAX_LOCAL: usize = 64;
const MAX_ADDRESS: usize = 254;

/// One of the account's own addresses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub address: String,
    pub primary: bool,
    /// An alias that was turned off: mail to it bounces, and it can't send.
    pub enabled: bool,
    /// The name Tuta's apps send it with; empty where none was set.
    pub sender_name: String,
}

/// Which signature Tuta's apps put in a message (Appendix A.34).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignatureChoice {
    /// The app's own: in Picacho, its Settings' signature.
    Default,
    None,
    Company,
    Custom(IdTuple),
}

/// A custom signature: its name and HTML as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub id: IdTuple,
    pub name: String,
    pub html: String,
}

/// A signature as Picacho uses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolved {
    /// Picacho's own signature.
    Picacho,
    Nothing,
    /// Sanitised HTML.
    Html(String),
}

/// One of the customer's custom domains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Domain {
    pub name: String,
    /// The mail group mail to unknown addresses at it goes to.
    pub catch_all: Option<String>,
    /// The TXT record that proves it is the customer's.
    pub verification: String,
}

/// The mail-account properties Picacho shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Properties {
    pub default_sender: Option<String>,
    pub plaintext_only: bool,
    pub automatic_contacts: bool,
}

/// A change to them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropertyChange {
    DefaultSender(String),
    PlaintextOnly(bool),
    AutomaticContacts(bool),
}

/// What Settings shows of a Tuta account's addresses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountSettings {
    pub addresses: Vec<Address>,
    /// Aliases used and allowed, where this user may read them.
    pub aliases: Option<AliasCounts>,
    pub properties: Properties,
    pub for_new: SignatureChoice,
    /// `None`: as for new mail.
    pub for_replies: Option<SignatureChoice>,
    pub signatures: Vec<Signature>,
    /// The company signature filled in with the user's values, sanitised.
    pub company: Option<String>,
    /// The custom domains, for the customer's administrators only.
    pub domains: Option<Vec<Domain>>,
    /// Mailboxes a domain's catch-all can go to: (mail group, name).
    pub mailboxes: Vec<(String, String)>,
    /// The labels, with their colours (`tuta/labels.rs`).
    pub labels: Vec<super::labels::Label>,
    /// Whether mail moved to Spam is reported (`tuta/reports.rs`).
    pub report_moved: super::reports::ReportMoved,
}

impl AccountSettings {
    /// The domains a new alias may be at: Tuta's, then the account's own
    /// addresses' and the customer's custom domains.
    pub fn offered_domains(&self) -> Vec<String> {
        let mut out: Vec<String> = TUTA_DOMAINS.iter().map(|d| (*d).to_owned()).collect();
        let others = self
            .addresses
            .iter()
            .filter_map(|a| a.address.rsplit_once('@').map(|(_, d)| d.to_lowercase()))
            .chain(self.domains.iter().flatten().map(|d| d.name.clone()));
        for domain in others {
            if out.len() >= MAX_OFFERED {
                break;
            }
            if !domain.is_empty() && !out.contains(&domain) {
                out.push(domain);
            }
        }
        out
    }
    /// The signature Tuta's apps use for new mail, or replies and forwards.
    pub fn resolved(&self, reply: bool) -> Resolved {
        let choice = match (&self.for_replies, reply) {
            (Some(c), true) => c,
            _ => &self.for_new,
        };
        match choice {
            SignatureChoice::Default => Resolved::Picacho,
            SignatureChoice::None => Resolved::Nothing,
            SignatureChoice::Company => match &self.company {
                Some(html) if !html.trim().is_empty() => Resolved::Html(html.clone()),
                _ => Resolved::Nothing,
            },
            SignatureChoice::Custom(id) => match self.signatures.iter().find(|s| s.id == *id) {
                Some(s) => {
                    let html = safe_email_bridge::mime::html::sanitize(&s.html);
                    if html.trim().is_empty() {
                        Resolved::Nothing
                    } else {
                        Resolved::Html(html)
                    }
                }
                None => Resolved::Nothing,
            },
        }
    }
}

pub(crate) fn properties_of(p: &MailAccountProperties) -> Properties {
    Properties {
        default_sender: p
            .default_sender
            .as_deref()
            .map(|a| a.trim().to_lowercase())
            .filter(|a| !a.is_empty()),
        plaintext_only: p.send_plaintext_only,
        automatic_contacts: !p.no_automatic_contacts,
    }
}

/// What a sys#2033 answer says of `address`.
pub(crate) fn availability_of(out: &Entity, address: &str) -> Option<bool> {
    out.aggregates(2035)
        .iter()
        .find(|a| a.string(2028).trim().eq_ignore_ascii_case(address))
        .map(|a| a.bool(2029))
}

fn choice_of(kind: SignatureType, custom: Option<IdTuple>) -> SignatureChoice {
    match kind {
        SignatureType::Default => SignatureChoice::Default,
        SignatureType::None => SignatureChoice::None,
        SignatureType::Company => SignatureChoice::Company,
        SignatureType::Custom => custom.map_or(SignatureChoice::None, SignatureChoice::Custom),
    }
}

fn kind_of(choice: &SignatureChoice) -> (SignatureType, Option<IdTuple>) {
    match choice {
        SignatureChoice::Default => (SignatureType::Default, None),
        SignatureChoice::None => (SignatureType::None, None),
        SignatureChoice::Company => (SignatureType::Company, None),
        SignatureChoice::Custom(id) => (SignatureType::Custom, Some(id.clone())),
    }
}

/// The addresses on a decrypted group info, the primary one first, with
/// their sender names.
pub(crate) fn addresses_of(info: &Entity, names: &[(String, String)]) -> Vec<Address> {
    let name_of = |address: &str| {
        names
            .iter()
            .find(|(a, _)| a.eq_ignore_ascii_case(address))
            .map(|(_, n)| clean_name(n))
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    if let Some(primary) = info.str(PRIMARY).map(str::trim).filter(|a| !a.is_empty()) {
        out.push(Address {
            address: primary.to_owned(),
            primary: true,
            enabled: true,
            sender_name: name_of(primary),
        });
    }
    for alias in info.aggregates(ALIASES) {
        if out.len() >= MAX_LISTED {
            break;
        }
        let address = alias.string(ALIAS_ADDRESS).trim().to_owned();
        if address.is_empty() || out.iter().any(|a| a.address.eq_ignore_ascii_case(&address)) {
            continue;
        }
        out.push(Address {
            sender_name: name_of(&address),
            address,
            primary: false,
            enabled: alias.bool(ALIAS_ENABLED),
        });
    }
    out
}

/// A name as it may go in a From header: one line, trimmed, bounded.
pub(crate) fn clean_name(name: &str) -> String {
    let one_line: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    one_line.trim().chars().take(MAX_NAME).collect()
}

/// The domains on a customer info, with their verification records.
pub(crate) fn domains_of(info: &Entity, customer: &str) -> Vec<Domain> {
    let mut out: Vec<Domain> = info
        .aggregates(DOMAIN_INFOS)
        .iter()
        .take(MAX_LISTED)
        .filter_map(|d| {
            let name = d.string(DOMAIN_NAME).trim().to_lowercase();
            (!name.is_empty()).then(|| Domain {
                verification: safe_email_bridge::manage::domain_verification_record(
                    &name, customer,
                ),
                catch_all: d.single_ref(CATCH_ALL).filter(|g| !g.is_empty()),
                name,
            })
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// A domain name as Tuta takes it: lower case ASCII (international names
/// in their `xn--` form), at least two labels.
pub fn domain_name(input: &str) -> Result<String> {
    let trimmed = input.trim().trim_end_matches('.');
    let ascii = idna::domain_to_ascii(trimmed)
        .map_err(|_| anyhow!(t!("sync-tuta-not-a-domain", domain = trimmed.to_owned())))?;
    let labels: Vec<&str> = ascii.split('.').collect();
    let valid = ascii.len() <= 253
        && labels.len() >= 2
        && labels.iter().all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        });
    ensure!(
        valid,
        t!("sync-tuta-not-a-domain", domain = trimmed.to_owned())
    );
    Ok(ascii)
}

/// An alias as Tuta takes it: `local@domain`, the local part letters,
/// digits, dots, hyphens and underscores, lower case.
pub fn alias_address(local: &str, domain: &str) -> Result<String> {
    let local = local.trim().to_lowercase();
    let bad = || anyhow!(t!("sync-tuta-not-an-alias", local = local.clone()));
    ensure!(
        !local.is_empty()
            && local.len() <= MAX_LOCAL
            && !local.starts_with('.')
            && !local.ends_with('.')
            && !local.contains("..")
            && local
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')),
        bad()
    );
    let address = format!("{local}@{}", domain_name(domain)?);
    ensure!(address.len() <= MAX_ADDRESS, bad());
    Ok(address)
}

fn check_name(name: &str) -> Result<()> {
    ensure!(
        name.chars().count() <= MAX_NAME,
        t!("sync-tuta-name-too-long")
    );
    Ok(())
}

/// Whether Tuta refused this for the user's role or plan, rather than
/// failing: read as "not offered".
fn not_offered(e: &TutaError) -> bool {
    matches!(e.status(), Some(401 | 403 | 404))
}

impl Session {
    /// The account's addresses, signatures, properties and custom domains.
    pub fn account_settings(&self) -> Result<AccountSettings> {
        let entities = &self.ctx.entities;
        let mail = self.ctx.mail();
        let manager = AccountManager::new(entities);
        let mailbox = &self.mailbox;
        let (info, names, aliases, properties, signatures, custom, company, domains) =
            block_on(async {
                futures::join!(
                    self.user_group_info(),
                    mail.sender_names(&mailbox.mailbox),
                    manager.alias_counts(&mailbox.mail_group),
                    mail.account_properties(),
                    mail.signature_settings(),
                    mail.custom_signatures(),
                    mail.company_signature_template(),
                    self.custom_domains(),
                )
            });
        let names = names.explained()?;
        let info = info?;
        let properties = properties.explained()?;
        let settings: SignatureSettings = signatures.explained()?;
        let signatures = match custom {
            Ok(list) => list
                .into_iter()
                .take(MAX_LISTED)
                .map(|s| Signature {
                    id: s.id,
                    name: s.name,
                    html: s.value,
                })
                .collect(),
            Err(e) if not_offered(&e) => Vec::new(),
            Err(e) => return Err(explain(e)),
        };
        let company = match company {
            Ok(template) => safe_email_bridge::mail::signatures::fill_company_template(
                template.as_deref(),
                settings.company_values.as_ref(),
            ),
            // Not a business customer, or no company signature to read.
            Err(_) => None,
        };
        let aliases = match aliases {
            Ok(counts) => Some(counts),
            Err(e) if not_offered(&e) => None,
            Err(e) => return Err(explain(e)),
        };
        // Read again: Tuta's apps may have changed them.
        *self.report_moved.lock().unwrap() = None;
        let report_moved = self.report_moved().unwrap_or_default();
        let _ = self.reload_folders();
        let mut mailboxes = vec![(mailbox.mail_group.clone(), own_name(mailbox))];
        mailboxes.extend(
            self.shared
                .iter()
                .map(|m| (m.mail_group.clone(), self.shared_listed_name(m))),
        );
        Ok(AccountSettings {
            addresses: addresses_of(&info, &names),
            aliases,
            properties: properties_of(&properties),
            for_new: choice_of(settings.for_new, settings.default_custom_for_new.clone()),
            for_replies: settings
                .for_replies
                .map(|k| choice_of(k, settings.default_custom_for_replies.clone())),
            signatures,
            company,
            domains: domains?,
            mailboxes,
            labels: self.labels().into_iter().take(MAX_LISTED).collect(),
            report_moved,
        })
    }

    async fn user_group_info(&self) -> Result<Entity> {
        let entities = &self.ctx.entities;
        let id = entities
            .keys()
            .user_group_membership()
            .group_info
            .clone()
            .ok_or_else(|| anyhow!(t!("sync-tuta-this-tuta-account-has-no")))?;
        let model = entities
            .models()
            .require("sys", GROUP_INFO)
            .map_err(explain)?
            .clone();
        Ok(entities
            .load(&model, Some(&id.list_id), &id.element_id)
            .await
            .map_err(explain)?
            .entity)
    }

    /// `None` where this user isn't the customer's administrator.
    async fn custom_domains(&self) -> Result<Option<Vec<Domain>>> {
        let keys = self.ctx.entities.keys();
        if keys
            .membership_of_type(safe_email_bridge::keys::GroupType::Admin)
            .is_none()
        {
            return Ok(None);
        }
        let billing = safe_email_bridge::billing::BillingClient::new(&self.ctx.entities);
        let read = async {
            let customer = billing.customer().await?;
            let info = billing.customer_info(&customer).await?;
            Ok::<_, TutaError>(domains_of(&info.wire, &customer.id))
        };
        match read.await {
            Ok(domains) => Ok(Some(domains)),
            Err(e) if not_offered(&e) => Ok(None),
            Err(e) => Err(explain(e)),
        }
    }

    /// The addresses with their sender names, and the mail-account
    /// properties: what the account's sending addresses follow.
    pub fn account_state(&self) -> Result<(Vec<Address>, Properties)> {
        let mail = self.ctx.mail();
        let (info, names, properties) = block_on(async {
            futures::join!(
                self.user_group_info(),
                mail.sender_names(&self.mailbox.mailbox),
                mail.account_properties(),
            )
        });
        Ok((
            addresses_of(&info?, &names.explained()?),
            properties_of(&properties.explained()?),
        ))
    }

    /// The addresses this session's mailbox was opened with: sending from
    /// another needs the session opened again.
    pub fn own_addresses(&self) -> &[String] {
        &self.mailbox.addresses
    }

    /// Whether an address is free to be added as an alias; `None` where
    /// Tuta won't say (adding it then is Tuta's check).
    pub fn address_available(&self, address: &str) -> Result<Option<bool>> {
        use safe_email_bridge::rest::http::Method;
        let address = address.trim().to_lowercase();
        let domain = address.rsplit_once('@').map(|(_, d)| d).unwrap_or_default();
        let read = if TUTA_DOMAINS.contains(&domain) {
            let rest = self.ctx.entities.rest();
            block_on(async {
                // Signed in, the signup token is left out (sys#2030 [2612]).
                let mut get = Entity::new();
                get.set_null(2612)
                    .set_aggregates(2032, vec![Entity::new().with(730, address.clone())]);
                let body = rest.dto("sys", 2030, get)?;
                let req = rest.service_request(
                    Method::Get,
                    "sys",
                    "multiplemailaddressavailabilityservice",
                    Some(2030),
                    Some(2033),
                );
                let out = rest.service(req, Some(body)).await?.unwrap_or_default();
                Ok::<_, TutaError>(availability_of(&out, &address))
            })
        } else {
            block_on(AccountManager::new(&self.ctx.entities).domain_address_available(&address))
                .map(Some)
        };
        match read {
            Ok(available) => Ok(available),
            // Not asked of this user, or too often.
            Err(e) if matches!(e.status(), Some(400 | 401 | 403 | 404 | 429 | 473)) => Ok(None),
            Err(e) => Err(explain(e)),
        }
    }

    /// Adds an alias to the account's mailbox.
    pub fn add_alias(&self, address: &str) -> Result<()> {
        block_on(
            AccountManager::new(&self.ctx.entities).add_alias(&self.mailbox.mail_group, address),
        )
        .map_err(|e| match e.status() {
            // Tuta's InvalidData and PreconditionFailed: taken, or not
            // a domain this account may use.
            Some(400 | 409 | 412) => anyhow!(t!(
                "sync-tuta-alias-not-available",
                address = address.to_owned()
            )),
            // Forbidden (the plan has none) and LimitReached.
            Some(403 | 473) => anyhow!(t!("sync-tuta-no-more-aliases")),
            _ => explain(e),
        })
    }

    /// Turns an alias off (mail to it bounces) or on again.
    pub fn set_alias_enabled(&self, address: &str, enabled: bool) -> Result<()> {
        ensure!(
            !self
                .mailbox
                .addresses
                .first()
                .is_some_and(|p| p.eq_ignore_ascii_case(address)),
            t!("sync-tuta-primary-stays")
        );
        block_on(AccountManager::new(&self.ctx.entities).set_alias_enabled(
            &self.mailbox.mail_group,
            address,
            enabled,
        ))
        .explained()
    }

    /// Makes one of the account's enabled addresses its primary one.
    pub fn make_primary(&self, address: &str) -> Result<()> {
        block_on(AccountManager::new(&self.ctx.entities).change_primary_address(address))
            .explained()
    }

    /// The name an address sends with in Tuta's apps.
    pub fn set_sender_name(&self, address: &str, name: &str) -> Result<()> {
        check_name(name)?;
        let name = clean_name(name);
        block_on(
            self.ctx
                .mail()
                .set_sender_name(&self.mailbox.mailbox, address, &name),
        )
        .explained()
    }

    /// Changes one of the mail-account properties.
    pub fn set_property(&self, change: &PropertyChange) -> Result<()> {
        let mail = self.ctx.mail();
        block_on(async {
            let mut p = mail.account_properties().await?;
            match change {
                PropertyChange::DefaultSender(a) => {
                    p.default_sender = Some(a.trim().to_lowercase())
                }
                PropertyChange::PlaintextOnly(on) => p.send_plaintext_only = *on,
                PropertyChange::AutomaticContacts(on) => p.no_automatic_contacts = !on,
            }
            mail.save_account_properties(&p).await
        })
        .explained()
    }

    /// Which signature new mail (or, with `reply`, replies and forwards;
    /// `None` there: as new mail) is written with.
    pub fn choose_signature(&self, reply: bool, choice: Option<&SignatureChoice>) -> Result<()> {
        ensure!(
            choice.is_some() || reply,
            t!("sync-tuta-choose-a-signature")
        );
        let mail = self.ctx.mail();
        block_on(async {
            let mut s = mail.signature_settings().await?;
            let chosen = choice.map(kind_of);
            if reply {
                s.for_replies = chosen.as_ref().map(|(k, _)| *k);
                s.default_custom_for_replies = chosen.and_then(|(_, id)| id);
            } else if let Some((kind, id)) = chosen {
                s.for_new = kind;
                s.default_custom_for_new = id;
            }
            mail.save_signature_settings(&s).await
        })
        .explained()
    }

    /// Adds a custom signature; its id.
    pub fn create_signature(&self, name: &str, html: &str) -> Result<IdTuple> {
        check_signature(name, html)?;
        block_on(self.ctx.mail().create_custom_signature(name.trim(), html)).explained()
    }

    pub fn update_signature(&self, id: &IdTuple, name: &str, html: &str) -> Result<()> {
        check_signature(name, html)?;
        let mail = self.ctx.mail();
        block_on(async {
            let stored = mail
                .custom_signatures()
                .await?
                .into_iter()
                .find(|s| s.id == *id)
                .ok_or_else(|| safe_email_bridge::Error::NotFound("signature".into()))?;
            mail.update_custom_signature(&stored, name.trim(), html)
                .await
        })
        .explained()
    }

    /// Deletes a custom signature; one chosen for new mail or replies
    /// leaves Tuta's apps with none.
    pub fn delete_signature(&self, id: &IdTuple) -> Result<()> {
        let mail = self.ctx.mail();
        block_on(async {
            let mut s = mail.signature_settings().await?;
            let mut changed = false;
            if s.default_custom_for_new.as_ref() == Some(id) {
                (s.for_new, s.default_custom_for_new) = (SignatureType::None, None);
                changed = true;
            }
            if s.default_custom_for_replies.as_ref() == Some(id) {
                (s.for_replies, s.default_custom_for_replies) = (Some(SignatureType::None), None);
                changed = true;
            }
            if changed {
                mail.save_signature_settings(&s).await?;
            }
            mail.delete_custom_signature(id).await
        })
        .explained()
    }

    /// Adds a custom domain: Tuta's validation result (0 when added) and
    /// the DNS records it misses.
    pub fn add_domain(&self, domain: &str) -> Result<(u64, Vec<String>)> {
        let domain = domain_name(domain)?;
        block_on(AccountManager::new(&self.ctx.entities).add_custom_domain(&domain)).explained()
    }

    pub fn remove_domain(&self, domain: &str) -> Result<()> {
        block_on(AccountManager::new(&self.ctx.entities).remove_custom_domain(domain)).explained()
    }

    /// Where mail to unknown addresses at the domain goes: a mailbox's mail
    /// group, or nowhere (it bounces).
    pub fn set_catch_all(&self, domain: &str, mail_group: Option<&str>) -> Result<()> {
        block_on(AccountManager::new(&self.ctx.entities).set_catch_all(domain, mail_group))
            .explained()
    }

    pub fn check_domain(&self, domain: &str) -> Result<DomainCheck> {
        block_on(AccountManager::new(&self.ctx.entities).check_custom_domain(domain, None))
            .explained()
    }

    /// The customer's id, which a new domain's verification record names.
    pub fn customer_id(&self) -> Result<String> {
        let billing = safe_email_bridge::billing::BillingClient::new(&self.ctx.entities);
        Ok(block_on(billing.customer()).explained()?.id)
    }
}

fn own_name(m: &safe_email_bridge::gateway::MailboxContext) -> String {
    let name = m.display_name.trim();
    if name.is_empty() {
        m.addresses.first().cloned().unwrap_or_default()
    } else {
        name.to_owned()
    }
}

fn check_signature(name: &str, html: &str) -> Result<()> {
    ensure!(!name.trim().is_empty(), t!("sync-tuta-name-the-signature"));
    check_name(name)?;
    ensure!(
        html.len() <= MAX_SIGNATURE,
        t!("sync-tuta-signature-too-long")
    );
    Ok(())
}

#[cfg(test)]
#[path = "addresses_tests.rs"]
mod tests;
