//! A Tuta account's addresses as its sending addresses, and Settings' work
//! on them at Tuta: aliases, the primary address, sender names, signatures,
//! the mail-account properties and custom domains
//! (`sync::tuta::addresses`).
//!
//! Tuta writes the From of mail Picacho sends as Picacho wrote it, so an
//! alias's sender name only goes out when its identity has it: signing in,
//! reading Settings and the inbox's check (at most every `RECHECK`) copy
//! Tuta's enabled addresses into `Account::identities` with their names,
//! drop those turned off, and take Tuta's default sender and plain-text
//! setting (`Account::default_sender`, `plain_text_only`). A check that
//! changed the account says so (`take_tuta_account_change`), and the
//! window takes those fields from the stored account.
use super::*;
use crate::manage::model::{Delegation, Identity};
use crate::sync::tuta;
use crate::sync::tuta::addresses::{
    self as ta, AccountSettings, Address, PropertyChange, SignatureChoice,
};
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::manage::DomainCheck;
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;
use web_time::Instant;

/// How often the inbox's check reads the addresses again.
const RECHECK: Duration = Duration::from_secs(15 * 60);
/// When each account's addresses were last read by a check.
static CHECKED: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Default::default);
/// Accounts a check changed, until the window takes them.
static CHANGED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);

/// Brings the account's sending addresses in line with Tuta's: each enabled
/// address but the account's own becomes an identity (named with its sender
/// name where it has none), an alias turned off stops being one, and the
/// account takes its own address's sender name when it has no name. Shared
/// mailboxes' addresses (sent as through Settings) and identities Tuta
/// doesn't list are left alone. Whether anything changed.
pub(super) fn merge_identities(a: &mut Account, addresses: &[Address]) -> bool {
    let before = (a.name.clone(), a.identities.clone());
    for address in addresses {
        let email = address.address.trim();
        if email.is_empty() {
            continue;
        }
        if email.eq_ignore_ascii_case(&a.email) {
            if (a.name.trim().is_empty() || a.name == a.email) && !address.sender_name.is_empty() {
                a.name = address.sender_name.clone();
            }
            continue;
        }
        let found = a
            .identities
            .iter()
            .position(|i| i.email.trim().eq_ignore_ascii_case(email));
        match (found, address.enabled) {
            (Some(i), true) => {
                let identity = &mut a.identities[i];
                if identity.name.trim().is_empty() && !address.sender_name.is_empty() {
                    identity.name = address.sender_name.clone();
                }
            }
            (None, true) => {
                if a.identities.len() >= ta::MAX_LISTED {
                    continue;
                }
                let identity = Identity {
                    id: uuid::Uuid::new_v4().to_string(),
                    email: email.to_owned(),
                    name: address.sender_name.clone(),
                    ..Default::default()
                };
                if identity.validate().is_ok() {
                    a.identities.push(identity);
                }
            }
            // An identity with its own outgoing server isn't Tuta's to drop.
            (Some(i), false) => {
                let identity = &a.identities[i];
                if identity.delegation == Delegation::Own && identity.smtp.is_none() {
                    a.identities.remove(i);
                }
            }
            (None, false) => {}
        }
    }
    (a.name.clone(), a.identities.clone()) != before
}

/// The addresses a sign-in found, where Tuta didn't give their state:
/// enabled, the primary one first.
pub(super) fn signed_in_addresses(addresses: &[String]) -> Vec<Address> {
    addresses
        .iter()
        .take(ta::MAX_LISTED)
        .enumerate()
        .map(|(i, address)| Address {
            address: address.clone(),
            primary: i == 0,
            enabled: true,
            sender_name: String::new(),
        })
        .collect()
}

/// Takes Tuta's default sender (where it is one of the account's sending
/// addresses besides its own) and plain-text setting. Whether anything
/// changed.
pub(super) fn apply_properties(a: &mut Account, p: &ta::Properties) -> bool {
    let sender = p
        .default_sender
        .as_deref()
        .filter(|d| !d.eq_ignore_ascii_case(&a.email))
        .and_then(|d| {
            a.identities
                .iter()
                .find(|i| i.email.trim().eq_ignore_ascii_case(d))
        })
        .map(|i| i.email.trim().to_owned())
        .unwrap_or_default();
    let changed = a.default_sender != sender || a.plain_text_only != p.plaintext_only;
    a.default_sender = sender;
    a.plain_text_only = p.plaintext_only;
    changed
}

/// `merge_identities`, then `apply_properties` where Tuta gave them.
pub(super) fn merge_state(
    a: &mut Account,
    addresses: &[Address],
    properties: Option<&ta::Properties>,
) -> bool {
    let merged = merge_identities(a, addresses);
    let applied = properties.is_some_and(|p| apply_properties(a, p));
    // An identity gone takes the default with it.
    let orphaned = !a.default_sender.is_empty()
        && !a
            .identities
            .iter()
            .any(|i| i.email.trim().eq_ignore_ascii_case(&a.default_sender));
    if orphaned {
        a.default_sender.clear();
    }
    merged || applied || orphaned
}

/// Whether Tuta's enabled addresses differ from those a session opened
/// with.
pub(super) fn addresses_moved(opened: &[String], now: &[Address]) -> bool {
    let enabled: HashSet<String> = now
        .iter()
        .filter(|a| a.enabled)
        .map(|a| a.address.trim().to_lowercase())
        .collect();
    let opened: HashSet<String> = opened.iter().map(|a| a.trim().to_lowercase()).collect();
    enabled != opened
}

/// Sets an address's sender name on the account: its own name for its own
/// address, else the identity's (made where it has none). An empty name
/// leaves the account's own as it is.
pub(super) fn name_address(a: &mut Account, address: &str, name: &str) {
    let name = ta::clean_name(name);
    if address.eq_ignore_ascii_case(&a.email) {
        if !name.is_empty() {
            a.name = name;
        }
        return;
    }
    match a
        .identities
        .iter_mut()
        .find(|i| i.email.trim().eq_ignore_ascii_case(address))
    {
        Some(i) => i.name = name,
        None => a.identities.push(Identity {
            id: uuid::Uuid::new_v4().to_string(),
            email: address.to_owned(),
            name,
            ..Default::default()
        }),
    }
}

/// Why Tuta didn't add a domain (its validation result, Appendix A.36),
/// with the TXT record that proves it is the customer's.
pub(super) fn domain_refused(domain: &str, result: u64, record: &str) -> String {
    match result {
        1 => t!(
            "manage-tuta-domain-lookup-failed",
            domain = domain.to_owned()
        ),
        2 | 3 => t!("manage-tuta-domain-not-found", domain = domain.to_owned()),
        4 => t!("manage-tuta-domain-taken", domain = domain.to_owned()),
        _ => t!(
            "manage-tuta-domain-verify",
            domain = domain.to_owned(),
            record = record.to_owned()
        ),
    }
}

impl Backend {
    /// The Tuta account's addresses, signatures, properties and domains,
    /// and the account with Tuta's addresses as its sending addresses.
    pub fn tuta_account_settings(&self, a: &Account) -> Result<(AccountSettings, Account)> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let settings = self.with_tuta(a, |s| s.account_settings())?;
        let saved = self.edit_stored_account(&a.id, |x| {
            merge_state(x, &settings.addresses, Some(&settings.properties))
        })?;
        CHANGED.lock().unwrap().remove(&a.id);
        Ok((settings, saved))
    }

    /// Copies Tuta's addresses and properties into the stored account (its
    /// lock held).
    fn merge_tuta_state(&self, s: &tuta::Session, id: &str) -> Result<Account> {
        let (addresses, properties) = s.account_state()?;
        self.edit_stored_account(id, |a| merge_state(a, &addresses, Some(&properties)))
    }

    /// The inbox's check: reads the addresses again where `RECHECK` has
    /// passed, and opens the session again when they moved (sending from
    /// an alias made elsewhere needs it). Failing isn't the check's
    /// failure: the next one tries again.
    pub(super) fn recheck_tuta_addresses(&self, a: &Account, s: &tuta::Session) {
        {
            let mut checked = CHECKED.lock().unwrap();
            if checked.get(&a.id).is_some_and(|t| t.elapsed() < RECHECK) {
                return;
            }
            checked.insert(a.id.clone(), Instant::now());
        }
        let Ok((addresses, properties)) = s.account_state() else {
            return;
        };
        if addresses_moved(s.own_addresses(), &addresses) {
            self.tuta.lock().unwrap().remove(&a.id);
        }
        let mut changed = false;
        let saved = self.edit_stored_account(&a.id, |x| {
            changed = merge_state(x, &addresses, Some(&properties));
            changed
        });
        if saved.is_ok() && changed {
            CHANGED.lock().unwrap().insert(a.id.clone());
        }
    }

    /// The stored account, where a check changed its sending addresses
    /// since the window last asked.
    pub fn take_tuta_account_change(&self, id: &str) -> Option<Account> {
        if !CHANGED.lock().unwrap().remove(id) {
            return None;
        }
        self.store.accounts().ok()?.into_iter().find(|a| a.id == id)
    }

    /// The stored account, changed by `edit` and saved when it says so.
    fn edit_stored_account(
        &self,
        id: &str,
        edit: impl FnOnce(&mut Account) -> bool,
    ) -> Result<Account> {
        let mut a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == id)
            .with_context(|| t!("manage-backend-the-account-was-removed"))?;
        if edit(&mut a) {
            self.store.save_account(&a)?;
        }
        Ok(a)
    }

    /// Runs an address change at Tuta, then opens the session again (its
    /// mailbox's addresses are read when it opens) and copies them.
    fn tuta_address_change(
        &self,
        a: &Account,
        change: impl FnOnce(&tuta::Session) -> Result<()>,
    ) -> Result<Account> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_tuta(a, change)?;
        self.tuta.lock().unwrap().remove(&a.id);
        self.with_tuta(a, |s| self.merge_tuta_state(s, &a.id))
    }

    /// Adds an alias, `local` at `domain`.
    pub fn tuta_add_alias(&self, a: &Account, local: &str, domain: &str) -> Result<Account> {
        let address = ta::alias_address(local, domain)?;
        self.tuta_address_change(a, |s| {
            ensure!(
                s.address_available(&address)? != Some(false),
                t!("sync-tuta-alias-not-available", address = address.clone())
            );
            s.add_alias(&address)
        })
    }

    /// Turns an alias off, or on again.
    pub fn tuta_set_alias_enabled(
        &self,
        a: &Account,
        address: &str,
        enabled: bool,
    ) -> Result<Account> {
        self.tuta_address_change(a, |s| s.set_alias_enabled(address, enabled))
    }

    /// Makes an address the account's primary one at Tuta. Picacho keeps
    /// signing in as before: any of the account's addresses opens it.
    pub fn tuta_make_primary(&self, a: &Account, address: &str) -> Result<Account> {
        self.tuta_address_change(a, |s| s.make_primary(address))
    }

    /// Sets an address's sender name at Tuta and on the account.
    pub fn tuta_set_sender_name(&self, a: &Account, address: &str, name: &str) -> Result<Account> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_tuta(a, |s| s.set_sender_name(address, name))?;
        self.edit_stored_account(&a.id, |a| {
            let before = (a.name.clone(), a.identities.clone());
            name_address(a, address, name);
            (a.name.clone(), a.identities.clone()) != before
        })
    }

    /// Changes a mail-account property at Tuta; the default sender and
    /// plain text only go on the account too.
    pub fn tuta_set_property(&self, a: &Account, change: &PropertyChange) -> Result<Account> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_tuta(a, |s| s.set_property(change))?;
        self.edit_stored_account(&a.id, |x| {
            let mut p = ta::Properties {
                default_sender: Some(x.default_sender.clone()).filter(|d| !d.is_empty()),
                plaintext_only: x.plain_text_only,
                automatic_contacts: true,
            };
            match change {
                PropertyChange::DefaultSender(d) => {
                    p.default_sender = Some(d.trim().to_lowercase())
                }
                PropertyChange::PlaintextOnly(on) => p.plaintext_only = *on,
                PropertyChange::AutomaticContacts(_) => return false,
            }
            apply_properties(x, &p)
        })
    }

    /// Which signature Tuta's apps write new mail (or replies) with.
    pub fn tuta_choose_signature(
        &self,
        a: &Account,
        reply: bool,
        choice: Option<&SignatureChoice>,
    ) -> Result<()> {
        self.tuta_settings_change(a, |s| s.choose_signature(reply, choice))
    }

    pub fn tuta_create_signature(&self, a: &Account, name: &str, html: &str) -> Result<()> {
        self.tuta_settings_change(a, |s| s.create_signature(name, html).map(|_| ()))
    }

    pub fn tuta_update_signature(
        &self,
        a: &Account,
        id: &IdTuple,
        name: &str,
        html: &str,
    ) -> Result<()> {
        self.tuta_settings_change(a, |s| s.update_signature(id, name, html))
    }

    pub fn tuta_delete_signature(&self, a: &Account, id: &IdTuple) -> Result<()> {
        self.tuta_settings_change(a, |s| s.delete_signature(id))
    }

    /// Adds a custom domain; where Tuta refuses it, says why, with the
    /// record that proves it is the customer's.
    pub fn tuta_add_domain(&self, a: &Account, domain: &str) -> Result<()> {
        let domain = ta::domain_name(domain)?;
        self.tuta_settings_change(a, |s| {
            let (result, _) = s.add_domain(&domain)?;
            if result == 0 {
                return Ok(());
            }
            let customer = s.customer_id()?;
            let record = safe_email_bridge::manage::domain_verification_record(&domain, &customer);
            bail!(domain_refused(&domain, result, &record))
        })
    }

    pub fn tuta_remove_domain(&self, a: &Account, domain: &str) -> Result<()> {
        self.tuta_settings_change(a, |s| s.remove_domain(domain))
    }

    pub fn tuta_catch_all(
        &self,
        a: &Account,
        domain: &str,
        mail_group: Option<&str>,
    ) -> Result<()> {
        self.tuta_settings_change(a, |s| s.set_catch_all(domain, mail_group))
    }

    pub fn tuta_check_domain(&self, a: &Account, domain: &str) -> Result<DomainCheck> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        self.with_tuta_locked(a, |s| s.check_domain(domain))
    }

    fn tuta_settings_change(
        &self,
        a: &Account,
        change: impl FnOnce(&tuta::Session) -> Result<()>,
    ) -> Result<()> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        self.with_tuta_locked(a, change)
    }
}

#[cfg(test)]
#[path = "tuta_addresses_tests.rs"]
mod tests;
