//! Sharing calendars and address books kept by Google, Microsoft 365 and
//! Exchange, through their own APIs (`sync/google/share.rs`,
//! `sync/graph/share.rs`, `sync/ews/share.rs`): what `calendar.rs` and
//! `contacts.rs` use where their source is one of those accounts. CalDAV,
//! CardDAV and JMAP sharing stay there.
//!
//! These services share by address, and none has a directory every
//! account may search: people to share with are found by the address
//! typed, among the account's own contacts here, and where the service
//! searches people (Google's contacts and a Workspace account's
//! directory, Microsoft 365's People, Exchange's directory) among those
//! too.
//!
//! Google's contacts are delegated whole (Google Workspace only); the
//! first time, Google is asked for that permission in the browser, as it
//! is for calendars and contacts. Where Google refuses, that's
//! remembered: Share isn't offered for its contacts again until they're
//! connected again. Microsoft Graph has no permissions for contact
//! folders, so Microsoft 365's address books aren't shared from here.
use super::*;
use crate::sync::caldav::Share;
use crate::sync::dav::{Access, FoundPrincipal, plain_address};
use crate::sync::google::share::{self as google_share, Delegation};
use std::sync::atomic::AtomicBool;

/// The most people a search for someone to share with offers.
const MOST_FOUND: usize = 25;
/// The longest text searched for, in characters.
const MOST_SEARCH: usize = 200;

/// Where Google's refusal to delegate an account's contacts is remembered.
pub(super) fn delegation_refused_key(account: &str) -> String {
    format!("google_contact_delegation_refused:{account}")
}

/// Whether `a` is a Google Workspace account, not a personal one: only
/// those may delegate contacts.
pub(super) fn google_workspace(a: &Account) -> bool {
    let domain = a
        .email
        .rsplit_once('@')
        .map(|(_, d)| d.trim().to_ascii_lowercase())
        .unwrap_or_default();
    !domain.is_empty() && !matches!(domain.as_str(), "gmail.com" | "googlemail.com")
}

/// The text searched for, checked.
fn search_text(text: &str) -> Result<&str> {
    let t = text.trim();
    ensure!(
        !t.is_empty(),
        t!("sync-caldav-share-type-a-name-or-address")
    );
    ensure!(
        t.chars().count() <= MOST_SEARCH,
        t!("manage-pim-sharing-thats-too-long-to-search-for")
    );
    Ok(t)
}

/// Those found, as principals named by `principal` (from an address): the
/// address typed first, each address once, never `me`, at most
/// `MOST_FOUND`.
fn found_people(
    text: &str,
    me: &str,
    found: impl IntoIterator<Item = (String, String)>,
    principal: impl Fn(&str) -> String,
) -> Vec<FoundPrincipal> {
    let typed = plain_address(text).map(|a| (String::new(), a));
    let mut out: Vec<FoundPrincipal> = Vec::new();
    for (name, address) in typed.into_iter().chain(found) {
        let Some(address) = plain_address(&address) else {
            continue;
        };
        if address.eq_ignore_ascii_case(me) {
            continue;
        }
        if let Some(seen) = out
            .iter_mut()
            .find(|p| p.addresses[0].eq_ignore_ascii_case(&address))
        {
            // The address typed, named where it's known.
            if seen.name.is_empty() {
                seen.name = name;
            }
            continue;
        }
        if out.len() >= MOST_FOUND {
            break;
        }
        out.push(FoundPrincipal {
            href: principal(&address),
            name,
            addresses: vec![address],
        });
    }
    out
}

impl Backend {
    /// The account's own contacts (every source's) whose name or address
    /// has `text`: (name, address) pairs, at most `MOST_FOUND`.
    fn known_people(&self, text: &str) -> Vec<(String, String)> {
        let needle = text.to_lowercase();
        let mut out = Vec::new();
        for card in self.contacts() {
            let named = card.name.to_lowercase().contains(&needle);
            for email in &card.emails {
                if named || email.to_lowercase().contains(&needle) {
                    out.push((card.name.clone(), email.clone()));
                    if out.len() >= MOST_FOUND {
                        return out;
                    }
                }
            }
        }
        out
    }

    // Google.

    /// Who Google calendar `id` is shared with.
    pub(super) fn google_calendar_shares(&self, a: &Account, id: &str) -> Result<Vec<Share>> {
        self.with_google(a, |s| s.calendar_shares(id, &a.email))
    }
    /// Shares Google calendar `id` with `principal` (`user:…`).
    pub(super) fn google_share_calendar(
        &self,
        a: &Account,
        id: &str,
        principal: &str,
        access: Option<Access>,
    ) -> Result<()> {
        self.with_google(a, |s| s.share_calendar(id, principal, access, &a.email))
    }
    /// People to share with: the address typed, the account's contacts
    /// here, and its contacts at Google where it reads them there; as
    /// calendar rules' principals (`user:…`) or addresses.
    pub(super) fn google_people(
        &self,
        a: &Account,
        text: &str,
        calendar: bool,
    ) -> Result<Vec<FoundPrincipal>> {
        let text = search_text(text)?;
        let mut found = self.known_people(text);
        if self.granted(a, crate::sync::oauth::GOOGLE_PEOPLE) {
            match self.with_google(a, |s| s.search_contacts(text, MOST_FOUND)) {
                Ok(more) => found.extend(more),
                // What's here is still offered.
                Err(e) if !found.is_empty() || plain_address(text).is_some() => {
                    log_error("google contact search", &e)
                }
                Err(e) => return Err(e),
            }
        }
        // The organization's directory, where it was searched before
        // (Google gave its scope then): not asked for here.
        if self.granted(a, crate::sync::oauth::GOOGLE_DIRECTORY)
            && self.google_directory_searchable(a)
        {
            match self.with_google(a, |s| s.search_directory(text, MOST_FOUND)) {
                Ok(cards) => found.extend(cards.into_iter().filter_map(|c| {
                    let email = c.emails.into_iter().next()?;
                    Some((c.name, email))
                })),
                Err(e) => log_error("google directory search", &e),
            }
        }
        Ok(found_people(text, &a.email, found, |address| {
            if calendar {
                format!("user:{address}")
            } else {
                address.to_owned()
            }
        }))
    }
    /// Whether Google account `a`'s contacts may be delegated: a Workspace
    /// account Google hasn't refused it to.
    pub(super) fn google_delegates_contacts(&self, a: &Account) -> bool {
        google_workspace(a)
            && self
                .store
                .preference(&delegation_refused_key(&a.id))
                .is_none()
    }
    /// Runs `work` with Google's Contact Delegation API for account `a`,
    /// asking Google for that permission first if it hasn't been given.
    fn with_contact_delegation<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&Delegation) -> Result<T>,
    ) -> Result<T> {
        ensure!(
            google_workspace(a),
            t!("sync-google-share-contacts-arent-delegated")
        );
        self.grant_google(
            a,
            crate::sync::oauth::GOOGLE_CONTACT_DELEGATION,
            Arc::new(AtomicBool::new(false)),
        )?;
        let token = self.mail_account_secret(&a.id)?;
        let result = {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            let d = Delegation::open(
                &super::gmail::api_base(a, google_share::ADMIN_BASE),
                &token,
                &a.email,
                self.tls_connector()?,
            )?;
            work(&d)
        };
        if let Err(e) = &result
            && crate::sync::rest::refused_status(e) == Some(403)
        {
            self.store
                .set_preference(&delegation_refused_key(&a.id), "1")?;
        }
        result
    }
    /// Who Google account `a`'s contacts are delegated to.
    pub(super) fn google_contact_shares(&self, a: &Account) -> Result<Vec<Share>> {
        Ok(self
            .with_contact_delegation(a, |d| d.delegates())?
            .into_iter()
            .map(|address| Share {
                principal: address.clone(),
                name: String::new(),
                addresses: vec![address],
                access: Access::ReadWrite,
            })
            .collect())
    }
    /// Delegates Google account `a`'s contacts to `address` (read & write,
    /// as all delegates are), or with `None` stops.
    pub(super) fn google_share_contacts(
        &self,
        a: &Account,
        address: &str,
        access: Option<Access>,
    ) -> Result<()> {
        ensure!(
            matches!(access, Some(Access::ReadWrite) | None),
            t!("manage-pim-sharing-google-delegates-contacts-whole")
        );
        self.with_contact_delegation(a, |d| {
            let delegated = d
                .delegates()?
                .iter()
                .any(|x| x.eq_ignore_ascii_case(address));
            match (delegated, access) {
                (false, Some(_)) => d.add(address),
                (true, None) => d.remove(address),
                _ => Ok(()),
            }
        })
    }

    // Microsoft 365 (Graph).

    /// Who Microsoft 365 calendar `id` is shared with.
    pub(super) fn graph_calendar_shares(&self, a: &Account, id: &str) -> Result<Vec<Share>> {
        self.with_graph_locked(a, |s| s.calendar_shares(id, &a.email))
    }
    pub(super) fn graph_share_calendar(
        &self,
        a: &Account,
        id: &str,
        principal: &str,
        access: Option<Access>,
    ) -> Result<()> {
        self.with_graph_locked(a, |s| s.share_calendar(id, principal, access, &a.email))
    }
    /// People to share with: the address typed, the account's contacts
    /// here, and those Microsoft 365 finds (people you work with, and a
    /// work account's directory).
    pub(super) fn graph_people(&self, a: &Account, text: &str) -> Result<Vec<FoundPrincipal>> {
        let text = search_text(text)?;
        let mut found = self.known_people(text);
        match self.with_graph_locked(a, |s| s.search_directory(text, MOST_FOUND)) {
            Ok(cards) => found.extend(cards.into_iter().filter_map(|c| {
                let email = c.emails.into_iter().next()?;
                Some((c.name, email))
            })),
            Err(e) if !found.is_empty() || plain_address(text).is_some() => {
                log_error("microsoft 365 people search", &e)
            }
            Err(e) => return Err(e),
        }
        Ok(found_people(text, &a.email, found, str::to_owned))
    }
    fn with_graph_locked<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&crate::sync::graph::Session) -> Result<T>,
    ) -> Result<T> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_graph(a, work)
    }

    // Exchange (EWS).

    /// Who Exchange folder `folder` (an id, or `calendar`/`contacts`) is
    /// shared with.
    pub(super) fn ews_folder_shares(&self, a: &Account, folder: &str) -> Result<Vec<Share>> {
        self.with_ews_locked(a, |s| s.folder_shares(folder, &a.email))
    }
    pub(super) fn ews_share_folder(
        &self,
        a: &Account,
        folder: &str,
        principal: &str,
        access: Option<Access>,
    ) -> Result<()> {
        self.with_ews_locked(a, |s| s.share_folder(folder, principal, access, &a.email))
    }
    /// People to share with: the address typed, the account's contacts
    /// here, and those the organization's directory finds.
    pub(super) fn ews_people(&self, a: &Account, text: &str) -> Result<Vec<FoundPrincipal>> {
        let text = search_text(text)?;
        let mut found = self.known_people(text);
        match self.ews_directory(a, text) {
            Ok(cards) => found.extend(cards.into_iter().filter_map(|c| {
                let email = c.emails.into_iter().next()?;
                Some((c.name, email))
            })),
            Err(e) if !found.is_empty() || plain_address(text).is_some() => {
                log_error("exchange directory search", &e)
            }
            Err(e) => return Err(e),
        }
        Ok(found_people(text, &a.email, found, str::to_owned))
    }
}

/// The Exchange folder an address book's href names: the mailbox's
/// Contacts folder (`ews:contacts`, and `graph:contacts`, as its single
/// address book is listed), or a folder by id (`ews:<id>`).
pub(super) fn ews_book_folder(href: &str) -> Result<&str> {
    match href {
        "ews:contacts" | "graph:contacts" => Ok("contacts"),
        _ => href
            .strip_prefix("ews:")
            .filter(|id| !id.is_empty())
            .with_context(|| t!("manage-pim-sharing-not-an-exchange-address-book")),
    }
}

/// A search that failed while others' answers are still offered: noted
/// in the log, not shown.
fn log_error(what: &str, e: &anyhow::Error) {
    eprintln!("Picacho: sharing: {what} failed: {e:#}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn found_people_put_the_typed_address_first_once_and_never_yours() {
        let found = found_people(
            " Bo@Example.se ",
            "qa@example.com",
            [
                ("Bo Berg".to_owned(), "bo@example.se".to_owned()),
                ("Me".to_owned(), "QA@example.com".to_owned()),
                ("Cy".to_owned(), "not an address".to_owned()),
                ("Dee".to_owned(), "dee@example.net".to_owned()),
            ],
            |a| format!("user:{a}"),
        );
        let got: Vec<(&str, &str)> = found
            .iter()
            .map(|p| (p.href.as_str(), p.name.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                ("user:Bo@Example.se", "Bo Berg"),
                ("user:dee@example.net", "Dee")
            ]
        );
        let many = (0..100).map(|i| (String::new(), format!("p{i}@example.org")));
        assert_eq!(found_people("p", "", many, str::to_owned).len(), MOST_FOUND);
    }

    #[test]
    fn only_workspace_accounts_delegate_contacts() {
        let mut a = Account::new(Provider::Gmail);
        a.email = "ana@gmail.com".into();
        assert!(!google_workspace(&a));
        a.email = "ana@GoogleMail.com".into();
        assert!(!google_workspace(&a));
        a.email = "ana@example.org".into();
        assert!(google_workspace(&a));
        a.email = String::new();
        assert!(!google_workspace(&a));
    }

    #[test]
    fn searches_are_checked_and_books_named() {
        assert!(search_text("  ").is_err());
        assert!(search_text(&"x".repeat(MOST_SEARCH + 1)).is_err());
        assert_eq!(search_text(" bo ").unwrap(), "bo");
        assert_eq!(ews_book_folder("graph:contacts").unwrap(), "contacts");
        assert_eq!(ews_book_folder("ews:contacts").unwrap(), "contacts");
        assert_eq!(ews_book_folder("ews:AAMk=").unwrap(), "AAMk=");
        assert!(ews_book_folder("ews:").is_err());
        assert!(ews_book_folder("jmap:b1").is_err());
    }
}
