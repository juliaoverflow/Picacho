//! The address book: people from a CardDAV server, from imported vCard
//! files and added here, offered in the composer's address fields before
//! people seen in mail. Kept in the store's preferences; the CardDAV
//! password is kept in the system keychain.
//!
//! Contacts added or edited here go to the server when one is set up
//! (and the card came from it, or is new), and stay on this computer
//! otherwise.
use super::pim_sources::{self, Pim};
use super::*;
use crate::sync::carddav::{self, Card};

#[path = "ldap_contacts.rs"]
pub(crate) mod ldap_contacts;
#[path = "ldap_password.rs"]
pub(crate) mod ldap_password;
#[path = "ldap_watch.rs"]
pub(crate) mod ldap_watch;
#[path = "tuta_list_shares.rs"]
mod tuta_list_shares;

/// The cards, as JSON.
const CARDS: &str = "contacts";
/// The CardDAV server (address, user name and address book), as JSON.
const SERVER: &str = "contacts_server";
/// When the address book was last read from the server (Unix seconds).
const SYNCED: &str = "contacts_synced";
/// The keychain entry with the CardDAV password.
#[cfg_attr(test, allow(dead_code))]
const PASSWORD: &str = "contacts:carddav";
/// Who the client certificate of the source's own presents names (its
/// subject), where it has one: kept apart from its server, which syncing
/// writes again, and in the keychain under `contacts_certificate_owner`.
const CLIENT_CERTIFICATE: &str = "contacts_client_certificate";

/// Whether a card came from the server (rather than a file or this computer).
pub fn from_server(card: &Card) -> bool {
    !card.href.is_empty()
}

/// An address book contacts can be kept in (`Backend::address_book_list`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddressBook {
    /// The contacts source it's in (`""` for the first).
    pub source: String,
    /// The book; `""`: the source's only one, or this computer.
    pub href: String,
    pub name: String,
    /// The account or server it's on; empty for this computer.
    pub account: String,
    /// New contacts can go to it.
    pub writable: bool,
}

/// Where a JMAP server's ContactCard state is kept in `Server::states`.
const JMAP_STATE_KEY: &str = "jmap";

/// `base`'s key in the contacts source worked within (`pim_sources`).
fn key(base: &str) -> String {
    pim_sources::key(Pim::Contacts, base)
}
/// Whose client certificate the contacts source worked in presents, as
/// `sync::client_tls` keeps it: its password's key (`contacts:carddav`, or
/// `contacts:carddav@<source>`), never an account's id.
pub(super) fn contacts_certificate_owner() -> String {
    key(PASSWORD)
}
/// Whether this thread works within one contacts source, rather than
/// outside all of them (where reading puts them together).
fn within_one() -> bool {
    pim_sources::inside(Pim::Contacts)
}

impl Backend {
    fn card_pref(&self, base: &str) -> Option<String> {
        self.store.preference(&key(base))
    }
    fn set_card_pref(&self, base: &str, value: &str) -> Result<()> {
        self.store.set_preference(&key(base), value)
    }
    /// Runs `work` within contacts source `id`.
    pub fn in_contacts_source<T>(&self, id: &str, work: impl FnOnce() -> T) -> T {
        pim_sources::within(Pim::Contacts, id, work)
    }
    /// Every contacts source's id: the first (""), then the others.
    pub fn contacts_source_ids(&self) -> Vec<String> {
        pim_sources::source_ids(&self.store, Pim::Contacts)
    }
    /// The sources set up besides the first: (id, server, when last read).
    pub fn contacts_sources(&self) -> Vec<(String, carddav::Server, Option<i64>)> {
        pim_sources::extra_sources(&self.store, Pim::Contacts)
            .into_iter()
            .filter_map(|id| {
                let (server, synced) = self
                    .in_contacts_source(&id, || (self.contacts_server(), self.contacts_synced()));
                Some((id, server?, synced))
            })
            .collect()
    }
    /// The first contacts source's server, as Settings shows it.
    pub fn primary_contacts_server(&self) -> Option<carddav::Server> {
        self.in_contacts_source("", || self.contacts_server())
    }
    /// What a contacts source is called: its account's address, or its server.
    pub fn contacts_source_label(&self, id: &str) -> String {
        self.in_contacts_source(id, || {
            let Some(server) = self.contacts_server() else {
                return String::new();
            };
            if let Some(a) = server
                .account()
                .and_then(|id| self.store.accounts().ok()?.into_iter().find(|a| a.id == id))
            {
                return a.email;
            }
            url::Url::parse(&server.url)
                .ok()
                .and_then(|u| u.host_str().map(str::to_owned))
                .unwrap_or(server.url)
        })
    }
    /// Outside any source: the one that has card `uid`, else where new
    /// contacts go. `None` within one already.
    pub(super) fn route_card(&self, uid: &str) -> Option<String> {
        if within_one() {
            return None;
        }
        let holder = (!uid.is_empty())
            .then(|| {
                self.contacts_source_ids().into_iter().find(|id| {
                    self.in_contacts_source(id, || self.contacts().iter().any(|c| c.uid == uid))
                })
            })
            .flatten();
        Some(holder.unwrap_or_else(|| self.default_contacts_source()))
    }
    /// Outside any source: the first one (set up in Settings as always, and
    /// where contacts kept on this computer are).
    fn route_first_book(&self) -> Option<String> {
        (!within_one()).then(String::new)
    }
    /// Where new contacts go: the first source's server where it has one,
    /// else another source's, else this computer.
    /// A directory (LDAP) is read-only: not where new contacts go.
    pub fn default_contacts_source(&self) -> String {
        self.contacts_source_ids()
            .into_iter()
            .find(|id| {
                self.in_contacts_source(id, || {
                    self.contacts_server().is_some_and(|s| s.ldap.is_none())
                })
            })
            .unwrap_or_default()
    }
    /// Adds another contacts source beside those set up, set up by `work`
    /// (one of the `connect_…` functions) within it.
    pub fn add_contacts_source<T>(&self, work: impl FnOnce() -> Result<T>) -> Result<T> {
        self.add_source(Pim::Contacts, work)
    }
    /// Disconnects one of the sources added besides the first.
    pub fn remove_contacts_source(&self, id: &str) -> Result<()> {
        ensure!(
            !id.is_empty(),
            "the first contacts source is disconnected with disconnect_contacts"
        );
        self.in_contacts_source(id, || self.disconnect_contacts())?;
        self.forget_source(Pim::Contacts, id)
    }

    /// Every card, the server's and this computer's (every source's,
    /// outside any).
    pub fn contacts(&self) -> Vec<Card> {
        if !within_one() {
            return self
                .contacts_source_ids()
                .into_iter()
                .flat_map(|id| self.in_contacts_source(&id, || self.contacts()))
                .collect();
        }
        self.card_pref(CARDS)
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }
    /// Every card's addresses, as `contacts` would list them, without
    /// reading the cards (their photos and vCards): for who's known as
    /// mail arrives.
    pub fn contact_emails(&self) -> Vec<String> {
        if !within_one() {
            return self
                .contacts_source_ids()
                .into_iter()
                .flat_map(|id| self.in_contacts_source(&id, || self.contact_emails()))
                .collect();
        }
        self.store.record_emails(&key(CARDS))
    }
    /// Every card of the contacts sources (ids, `""` for the first) that
    /// `shown` keeps.
    pub fn contacts_in(&self, shown: impl Fn(&str) -> bool) -> Vec<Card> {
        self.contacts_source_ids()
            .into_iter()
            .filter(|id| shown(id))
            .flat_map(|id| self.in_contacts_source(&id, || self.contacts()))
            .collect()
    }
    /// Keeps `cards` as the contacts source worked in's (`calendar_edits`).
    pub(super) fn keep_contacts(&self, cards: &[Card]) -> Result<()> {
        self.save_contacts(cards)
    }
    /// Held, never over the network, while the cards, server or password of
    /// the contacts source worked in are read and written back: changes a
    /// directory sends (`ldap_watch`) come at any moment.
    fn kept_lock(&self) -> Arc<Mutex<()>> {
        self.account_lock(&key(CARDS))
    }
    fn save_contacts(&self, cards: &[Card]) -> Result<()> {
        // Outside any source, every source's cards would be read together
        // and written into the first.
        ensure!(
            within_one() || pim_sources::extra_sources(&self.store, Pim::Contacts).is_empty(),
            "contacts were saved outside any contacts source"
        );
        // A row a card, without the whole book as one JSON text.
        self.store.set_records(&key(CARDS), cards)
    }
    /// The CardDAV server address book sync uses, if one is set up
    /// (outside any source, the first one set up).
    pub fn contacts_server(&self) -> Option<carddav::Server> {
        if !within_one() {
            return self
                .contacts_source_ids()
                .into_iter()
                .find_map(|id| self.in_contacts_source(&id, || self.contacts_server()));
        }
        self.card_pref(SERVER)
            .and_then(|json| serde_json::from_str(&json).ok())
            .filter(|s: &carddav::Server| !s.url.is_empty())
    }
    /// How many cards contacts source `id` keeps, without reading them.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub(crate) fn kept_card_count(&self, id: &str) -> usize {
        self.store
            .record_count(&pim_sources::key_in(CARDS, id))
            .unwrap_or(0)
    }
    /// When the address book was last read from the server.
    pub fn contacts_synced(&self) -> Option<i64> {
        self.card_pref(SYNCED)?.parse().ok()
    }
    pub(super) fn contacts_password(&self) -> Result<String> {
        #[cfg(test)]
        if let Some(s) = &self.test_secret {
            return Ok(s.password.clone());
        }
        // Signed in as a mail account is, or in the browser, as for
        // calendars.
        if let Some(server) = self.contacts_server() {
            if !server.mail_account.is_empty() {
                return self.mail_account_secret(&server.mail_account);
            }
            if server.bearer {
                return self.dav_access_token(&key(PASSWORD));
            }
        }
        store::read_secret_text(&key(PASSWORD))?
            .with_context(|| t!("manage-contacts-the-contacts-servers-password-is-missing"))
    }
    /// The TLS settings for `server` (a CardDAV server or directory, of the
    /// contacts source worked in): presenting the client certificate of the
    /// mail account it signs in as, or its own (`Backend::source_tls`).
    pub(super) fn contacts_tls(&self, server: &carddav::Server) -> Result<crate::sync::trust::Tls> {
        self.source_tls(
            &server.mail_account,
            server.mail_account.is_empty() && !self.contacts_client_certificate().is_empty(),
            &contacts_certificate_owner(),
        )
    }
    /// Keeps `server` as the contacts source worked in's.
    #[cfg(test)]
    pub(super) fn keep_contacts_server(&self, server: &carddav::Server) -> Result<()> {
        self.set_card_pref(SERVER, &serde_json::to_string(server)?)
    }
    /// Who the contacts source worked in's own client certificate names;
    /// empty where it has none.
    pub(super) fn contacts_client_certificate(&self) -> String {
        self.card_pref(CLIENT_CERTIFICATE).unwrap_or_default()
    }
    /// Notes (or, empty, forgets) who the contacts source worked in's own
    /// client certificate names.
    pub(super) fn note_contacts_client_certificate(&self, label: &str) -> Result<()> {
        self.stop_directory_watch();
        self.set_card_pref(CLIENT_CERTIFICATE, label)
    }
    /// Signs in to a CardDAV server and reads its address books; the server
    /// and password are kept only once that works.
    pub fn connect_contacts(&self, mut server: carddav::Server, password: &str) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.connect_contacts(server, password));
        }
        // An `ldap://` or `ldaps://` address is a directory.
        if crate::sync::ldap::is_ldap(&server.url) {
            return self.connect_ldap_contacts(&server.url, &server.user, password, false);
        }
        server.bearer = false;
        self.connect_contacts_keeping(server, password, password)
    }
    /// Signs in to a CardDAV server in the browser (OAuth 2.0, as
    /// `connect_calendar_in_browser`), then reads its address books as
    /// `connect_contacts` does, sending the access token as Bearer.
    pub fn connect_contacts_in_browser(
        &self,
        url: &str,
        user: &str,
        client_id: &str,
        cancel: Arc<AtomicBool>,
    ) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || {
                self.connect_contacts_in_browser(url, user, client_id, cancel)
            });
        }
        ensure!(
            !crate::sync::ldap::is_ldap(url),
            t!(
                "sync-oauth-dav-doesnt-offer-browser-sign-in",
                host = url.trim()
            )
        );
        let server = carddav::Server {
            url: url.trim().to_owned(),
            user: user.trim().to_owned(),
            bearer: true,
            ..Default::default()
        };
        let tokens = self.dav_sign_in(
            &server.url,
            "carddav",
            self.contacts_tls(&server)?,
            client_id,
            &server.user,
            cancel,
        )?;
        let access = tokens.access_token.clone();
        self.connect_contacts_keeping(server, &access, &tokens.to_text()?)
    }
    /// `connect_contacts` for a CardDAV server, signing in with `password`
    /// and keeping `kept` in the keychain: the password, or a browser
    /// sign-in's tokens.
    fn connect_contacts_keeping(
        &self,
        mut server: carddav::Server,
        password: &str,
        kept: &str,
    ) -> Result<usize> {
        let fetched = carddav::fetch_changes(&server, password, self.contacts_tls(&server)?, &[])?;
        let cards = fetched.cards;
        server.book = fetched.book;
        server.states = fetched.states;
        server.vcard4 = fetched.vcard4;
        server.max_size = fetched.max_size;
        server.books = fetched.books;
        server.directories = fetched.directories;
        {
            let lock = self.kept_lock();
            let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
            #[cfg(not(test))]
            if server.mail_account.is_empty() {
                store::write_secret_text(&key(PASSWORD), kept)?;
            }
            #[cfg(test)]
            let _ = kept;
            self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        }
        self.replace_server_cards(cards)
    }
    /// Uses the address books of a JMAP account's server (JMAP for
    /// Contacts) instead of a CardDAV server: its sign-in is the account's.
    pub fn connect_jmap_contacts(&self, a: &Account) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.connect_jmap_contacts(a));
        }
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-contacts-only-jmap-accounts-keep-contacts-this")
        );
        self.with_jmap_contacts(a, crate::sync::jscal::ensure_contacts)?;
        let server = carddav::Server {
            url: a.incoming_host.clone(),
            user: a.email.clone(),
            jmap_account: a.id.clone(),
            ..Default::default()
        };
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        self.sync_contacts()
    }
    fn with_jmap_contacts<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&crate::sync::jmap::Session) -> Result<T>,
    ) -> Result<T> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, work)
    }
    /// Uses the Exchange contacts of an Outlook account that reaches
    /// Microsoft 365 through Microsoft Graph, and its organization's
    /// directory for finding people (`search_server_contacts`).
    pub fn connect_graph_contacts(&self, a: &Account) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.connect_graph_contacts(a));
        }
        ensure!(
            a.graph(),
            t!("manage-contacts-only-accounts-that-use-microsoft")
        );
        let server = carddav::Server {
            url: crate::sync::graph::BASE.to_owned(),
            user: a.email.clone(),
            graph_account: a.id.clone(),
            book: "graph:contacts".into(),
            ..Default::default()
        };
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        self.sync_contacts()
    }
    /// Uses the contacts of an Exchange Server account's mailbox (EWS),
    /// and its organization's directory for finding people.
    pub fn connect_ews_contacts(&self, a: &Account) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.connect_ews_contacts(a));
        }
        ensure!(a.ews(), t!("manage-calendar-only-exchange-accounts"));
        let server = carddav::Server {
            url: a.ews_endpoint(),
            user: a.email.clone(),
            ews_account: a.id.clone(),
            book: "ews:contacts".into(),
            ..Default::default()
        };
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        self.sync_contacts()
    }
    /// The Exchange account contacts come from, if they come from one.
    pub(super) fn contacts_ews(&self, server: &carddav::Server) -> Result<Option<Account>> {
        if server.ews_account.is_empty() {
            return Ok(None);
        }
        Ok(Some(
            self.store
                .accounts()?
                .into_iter()
                .find(|a| a.id == server.ews_account)
                .with_context(|| t!("manage-contacts-the-account-your-contacts-come-from"))?,
        ))
    }
    /// The Graph account contacts come from, if they come from one.
    pub(super) fn contacts_graph(&self, server: &carddav::Server) -> Result<Option<Account>> {
        if server.graph_account.is_empty() {
            return Ok(None);
        }
        Ok(Some(
            self.store
                .accounts()?
                .into_iter()
                .find(|a| a.id == server.graph_account)
                .with_context(|| t!("manage-contacts-the-account-your-contacts-come-from"))?,
        ))
    }
    pub(super) fn with_graph_contacts<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&crate::sync::graph::Session) -> Result<T>,
    ) -> Result<T> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_graph(a, work)
    }
    /// The JMAP account contacts come from, if they come from one.
    fn contacts_jmap(&self, server: &carddav::Server) -> Result<Option<Account>> {
        if server.jmap_account.is_empty() {
            return Ok(None);
        }
        Ok(Some(
            self.store
                .accounts()?
                .into_iter()
                .find(|a| a.id == server.jmap_account)
                .with_context(|| t!("manage-contacts-the-account-your-contacts-come-from"))?,
        ))
    }
    /// The mail account `id` names, for contacts that sign in as it.
    fn contacts_account(&self, id: &str) -> Result<Option<Account>> {
        if id.is_empty() {
            return Ok(None);
        }
        Ok(Some(
            self.store
                .accounts()?
                .into_iter()
                .find(|a| a.id == id)
                .with_context(|| t!("manage-contacts-the-account-your-contacts-come-from"))?,
        ))
    }
    /// The Google account contacts come from (People API), if any.
    fn contacts_google(&self, server: &carddav::Server) -> Result<Option<Account>> {
        self.contacts_account(&server.google_account)
    }
    /// The Proton account contacts come from (Proton Contacts), if any.
    fn contacts_proton(&self, server: &carddav::Server) -> Result<Option<Account>> {
        self.contacts_account(&server.proton_account)
    }
    /// The Tuta account contacts come from, if any.
    fn contacts_tuta(&self, server: &carddav::Server) -> Result<Option<Account>> {
        self.contacts_account(&server.tuta_account)
    }
    /// The zero-access Pinal account contacts come from, if any.
    fn contacts_pinal(&self, server: &carddav::Server) -> Result<Option<Account>> {
        self.contacts_account(&server.pinal_account)
    }
    /// Why `server` has one address book only (Exchange's, Google's,
    /// Proton's), if it does.
    fn single_book(&self, server: &carddav::Server) -> Option<()> {
        (!server.graph_account.is_empty()
            || !server.ews_account.is_empty()
            || !server.google_account.is_empty()
            || !server.proton_account.is_empty()
            || !server.tuta_account.is_empty()
            || server.ldap.is_some())
        .then_some(())
    }
    fn with_proton_contacts<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&crate::sync::proton::Session) -> Result<T>,
    ) -> Result<T> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_proton(a, work)
    }
    /// Uses the contacts of a Google account signed in with OAuth, through
    /// the People API: its sign-in is the account's.
    pub fn connect_google_contacts(&self, a: &Account) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.connect_google_contacts(a));
        }
        ensure!(
            crate::manage::backend::dav_accounts::MailProvider::of(a)
                == Some(crate::manage::backend::dav_accounts::MailProvider::Google),
            t!("manage-calendar-only-google-accounts")
        );
        let server = carddav::Server {
            url: crate::sync::google::PEOPLE_BASE.to_owned(),
            user: a.email.clone(),
            google_account: a.id.clone(),
            book: "google:contacts".into(),
            ..Default::default()
        };
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        // Google may allow delegating its contacts, and searching its
        // directory, by now.
        self.store
            .remove_preference(&super::pim_sharing::delegation_refused_key(&a.id))?;
        self.store
            .remove_preference(&super::google_pim::directory_refused_key(&a.id))?;
        self.sync_contacts()
    }
    /// Uses the Proton Contacts of a Proton account signed in without
    /// Bridge: end-to-end encrypted with the account's own keys.
    pub fn connect_proton_contacts(&self, a: &Account) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.connect_proton_contacts(a));
        }
        ensure!(
            a.provider == Provider::Proton,
            t!("manage-calendar-only-proton-accounts")
        );
        let server = carddav::Server {
            url: "https://mail.proton.me".to_owned(),
            user: a.email.clone(),
            proton_account: a.id.clone(),
            book: "proton:contacts".into(),
            ..Default::default()
        };
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        self.sync_contacts()
    }
    /// Uses the contacts of a Tuta account: end-to-end encrypted with the
    /// account's own keys.
    pub fn connect_tuta_contacts(&self, a: &Account) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.connect_tuta_contacts(a));
        }
        ensure!(a.tuta(), t!("manage-contacts-only-tuta-accounts"));
        let server = carddav::Server {
            url: crate::sync::tuta::api_origin(),
            user: a.email.clone(),
            tuta_account: a.id.clone(),
            book: "tuta:contacts".into(),
            ..Default::default()
        };
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        self.sync_contacts()
    }
    /// Uses the contacts of a zero-access Pinal account: kept sealed at
    /// Pinal Mail, opened and sealed here with the account's keys.
    pub fn connect_pinal_contacts(&self, a: &Account) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.connect_pinal_contacts(a));
        }
        ensure!(a.zero_access(), t!("zero-access-only-zero-access-accounts"));
        let server = carddav::Server {
            url: crate::sync::za::api::base(),
            user: a.email.clone(),
            pinal_account: a.id.clone(),
            ..Default::default()
        };
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        self.sync_contacts()
    }
    /// Reads the sealed address books: for each, only what changed since
    /// its last sync token, opened here.
    fn sync_pinal_contacts(&self, a: &Account, mut server: carddav::Server) -> Result<usize> {
        let (s, _, books) = self.za_collections(a, "addressbook")?;
        let mut cards: Vec<Card> = self.contacts().into_iter().filter(from_server).collect();
        let mut states = std::collections::BTreeMap::new();
        let mut names = std::collections::BTreeMap::new();
        for book in &books {
            let href = format!("za:{}", book.id);
            let prefix = format!("{href}/");
            let since: i64 = server
                .states
                .get(&href)
                .and_then(|st| st.sync_token.parse().ok())
                .unwrap_or(0);
            let mut token = since;
            if since == 0 || since != book.sync_token {
                let delta = self.za_dav_changes(&s, book, since)?;
                token = delta.token;
                let replaced: HashSet<String> = delta
                    .changed
                    .iter()
                    .map(|(name, _, _)| format!("{prefix}{name}"))
                    .chain(delta.deleted.iter().map(|name| format!("{prefix}{name}")))
                    .collect();
                cards.retain(|c| {
                    !c.href.starts_with(&prefix) || (!delta.whole && !replaced.contains(&c.href))
                });
                for (name, etag, text) in &delta.changed {
                    for mut card in carddav::parse_vcards(text).into_iter().take(1) {
                        card.href = format!("{prefix}{name}");
                        card.etag = etag.clone();
                        card.vcard = text.clone();
                        cards.push(card);
                    }
                }
            }
            states.insert(
                href.clone(),
                crate::sync::dav::State {
                    sync_token: token.to_string(),
                    ctag: String::new(),
                },
            );
            names.insert(
                href,
                carddav::BookLimits {
                    name: book.name.clone(),
                    writable: book.writable(),
                    shared_by: book.owner_address.clone(),
                    ..Default::default()
                },
            );
        }
        // Address books gone at the server take their cards along.
        cards.retain(|c| {
            !c.href.starts_with("za:") || names.keys().any(|h| c.href.starts_with(&format!("{h}/")))
        });
        if server.book.is_empty() || !names.contains_key(&server.book) {
            server.book = names
                .iter()
                .find(|(_, b)| b.writable && b.shared_by.is_empty())
                .map(|(href, _)| href.clone())
                .unwrap_or_default();
        }
        if server.states != states || server.books != names {
            server.states = states;
            server.books = names;
        }
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        self.za_settle_shares(a, &s);
        self.replace_server_cards(cards)
    }
    /// Saves a contact to a sealed address book (its own, or `book` for a
    /// new one), sealed here.
    fn pinal_save_contact(&self, a: &Account, card: &Card, book: &str) -> Result<Card> {
        let existing = super::zero_access::dav_object(&card.href, ".vcf");
        let (collection, name) = match existing {
            Some(found) => found,
            None => (
                super::zero_access::dav_collection(book)?.to_owned(),
                super::zero_access::new_object_name(".vcf"),
            ),
        };
        let text = carddav::write_vcard(card);
        let (s, _, _) = self.za_collections(a, "addressbook")?;
        let etag = self.za_dav_put(
            &s,
            &collection,
            "addressbook",
            &name,
            &text,
            Some(card.etag.as_str()).filter(|e| !e.is_empty() && !card.href.is_empty()),
        )?;
        Ok(Card {
            href: format!("za:{collection}/{name}"),
            etag,
            vcard: text,
            ..card.clone()
        })
    }
    fn pinal_delete_contact(&self, a: &Account, card: &Card) -> Result<()> {
        let Some((collection, name)) = super::zero_access::dav_object(&card.href, ".vcf") else {
            return Ok(());
        };
        let (s, _, _) = self.za_collections(a, "addressbook")?;
        s.api.delete_object(
            &collection,
            &name,
            Some(card.etag.as_str()).filter(|e| !e.is_empty()),
        )
    }
    /// Makes a new address book on the server (MKCOL, or AddressBook/set),
    /// which new contacts then go to.
    pub fn create_address_book(&self, name: &str) -> Result<()> {
        ensure!(
            !name.trim().is_empty(),
            t!("manage-contacts-give-the-address-book-a-name")
        );
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.create_address_book(name));
        }
        let mut server = self
            .contacts_server()
            .with_context(|| t!("manage-contacts-set-up-a-contacts-server-in"))?;
        ensure!(
            server.ldap.is_none(),
            t!("manage-contacts-a-directory-is-read-only")
        );
        ensure!(
            self.single_book(&server).is_none(),
            t!("manage-contacts-exchange-contacts-have-one-address-book")
        );
        if let Some(a) = self.contacts_pinal(&server)? {
            let (s, _, _) = self.za_collections(&a, "addressbook")?;
            let made = self.za_create_collection(&a, &s, ("addressbook", ""), name.trim(), "")?;
            server.book = format!("za:{}", made.id);
            return self.set_card_pref(SERVER, &serde_json::to_string(&server)?);
        }
        server.book = match self.contacts_jmap(&server)? {
            Some(a) => format!(
                "jmap:{}",
                self.with_jmap_contacts(&a, |s| crate::sync::jscal::create_address_book(
                    s,
                    name.trim()
                ))?
            ),
            None => carddav::create_book(
                &server,
                &self.contacts_password()?,
                self.contacts_tls(&server)?,
                name.trim(),
            )?,
        };
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)
    }
    /// The server's address books: (href, name, whether it can be written).
    pub fn address_books(&self) -> Result<Vec<(String, String, bool)>> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.address_books());
        }
        let server = self
            .contacts_server()
            .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
        if server.ldap.is_some() {
            return Ok(vec![(
                "ldap:directory".into(),
                t!("manage-contacts-directory").into(),
                false,
            )]);
        }
        if let Some(a) = self.contacts_tuta(&server)? {
            return Ok(self.tuta_books(&a));
        }
        if !server.google_account.is_empty()
            || !server.proton_account.is_empty()
            || !server.tuta_account.is_empty()
        {
            return Ok(vec![(
                format!(
                    "{}:contacts",
                    if !server.google_account.is_empty() {
                        "google"
                    } else if !server.tuta_account.is_empty() {
                        "tuta"
                    } else {
                        "proton"
                    }
                ),
                t!("manage-contacts-contacts").into(),
                true,
            )]);
        }
        if self.contacts_graph(&server)?.is_some() || self.contacts_ews(&server)?.is_some() {
            return Ok(vec![(
                "graph:contacts".into(),
                t!("manage-contacts-contacts").into(),
                true,
            )]);
        }
        if let Some(a) = self.contacts_pinal(&server)? {
            let (_, _, books) = self.za_collections(&a, "addressbook")?;
            let books: Vec<(String, String, bool)> = books
                .into_iter()
                .map(|b| (format!("za:{}", b.id), b.writable(), b.name))
                .map(|(href, writable, name)| (href, name, writable))
                .collect();
            self.remember_book_names(&books)?;
            return Ok(books);
        }
        let books = if let Some(a) = self.contacts_jmap(&server)? {
            self.with_jmap_contacts(&a, |s| {
                Ok(crate::sync::jscal::address_books(s)?
                    .into_iter()
                    .map(|b| (format!("jmap:{}", b.id), b.name, b.writable))
                    .collect::<Vec<_>>())
            })?
        } else {
            carddav::books(
                &server,
                &self.contacts_password()?,
                self.contacts_tls(&server)?,
            )?
        };
        self.remember_book_names(&books)?;
        Ok(books)
    }
    /// Keeps the address books' names and whether they take new cards
    /// (`address_book_list`), as just listed: (href, name, writable).
    fn remember_book_names(&self, books: &[(String, String, bool)]) -> Result<()> {
        let Some(mut server) = self.contacts_server() else {
            return Ok(());
        };
        let before = server.books.clone();
        server
            .books
            .retain(|href, _| books.iter().any(|(h, ..)| h == href));
        for (href, name, writable) in books {
            let b = server.books.entry(href.clone()).or_default();
            b.name = name.clone();
            b.writable = *writable;
        }
        if server.books != before {
            self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        }
        Ok(())
    }
    /// Whether `server` can be asked for people beyond the cards read from
    /// it: a CardDAV server's search (RFC 6352 §8.6), a directory (LDAP,
    /// Microsoft's, Exchange's), or a JMAP server's directory of people.
    /// Google's, Proton's and Pinal's cards are all read already.
    fn server_searches(&self, server: &carddav::Server) -> bool {
        // Google's contacts are read whole; a Workspace account's
        // directory is searched.
        if !server.google_account.is_empty() {
            return self
                .contacts_google(server)
                .ok()
                .flatten()
                .is_some_and(|a| self.google_directory_searchable(&a));
        }
        server.proton_account.is_empty()
            && server.tuta_account.is_empty()
            && server.pinal_account.is_empty()
            && (server.jmap_account.is_empty() || self.jmap_has_directory(&server.jmap_account))
    }
    /// Whether any contacts source's server can be searched for more
    /// people (`search_server_contacts`), without asking it.
    pub fn searches_server_contacts(&self) -> bool {
        if !within_one() {
            return self
                .contacts_source_ids()
                .iter()
                .any(|id| self.in_contacts_source(id, || self.searches_server_contacts()));
        }
        self.contacts_server()
            .is_some_and(|s| self.server_searches(&s))
    }
    /// Asks the server for its contacts whose name, nickname or address
    /// contains `text` (RFC 6352 §8.6), at most 50, and adds those not
    /// here yet: for address books and directories that don't list all
    /// they hold, and a JMAP server's directory of people (RFC 9670).
    /// Returns how many were new.
    pub fn search_server_contacts(&self, text: &str) -> Result<usize> {
        if !within_one() {
            // Each source that searches (Proton's is read whole already;
            // Google's are, besides a Workspace account's directory).
            // One that fails (a JMAP server found to have no directory,
            // one out of reach) doesn't keep the others' people back.
            let mut added = 0;
            let mut searched = false;
            let mut failed = None;
            for id in self.contacts_source_ids() {
                if self.in_contacts_source(&id, || self.searches_server_contacts()) {
                    match self.in_contacts_source(&id, || self.search_server_contacts(text)) {
                        Ok(n) => {
                            searched = true;
                            added += n;
                        }
                        Err(e) => failed = failed.or(Some(e)),
                    }
                }
            }
            if !searched && let Some(e) = failed {
                return Err(e);
            }
            ensure!(
                searched,
                t!("manage-contacts-this-servers-contacts-are-all-read")
            );
            return Ok(added);
        }
        let server = self
            .contacts_server()
            .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
        ensure!(
            self.server_searches(&server),
            t!("manage-contacts-this-servers-contacts-are-all-read")
        );
        let found = match self.contacts_graph(&server)? {
            // An LDAP directory: its people by name, user name or address.
            _ if let Some(dir) = &server.ldap => self.ldap_search(&server, dir, text, 50)?,
            // A Google Workspace account's directory: its organization's
            // people and shared contacts.
            _ if let Some(a) = self.contacts_google(&server)? => self.google_directory(&a, text)?,
            // A JMAP server's cards are read whole; its directory of
            // people (RFC 9670) is searched.
            _ if let Some(a) = self.contacts_jmap(&server)? => {
                self.with_jmap_contacts(&a, |s| {
                    crate::sync::jscal::directory_cards(s, text, crate::sync::jscal::DIRECTORY_MOST)
                })?
            }
            // The organization's directory, and people you work with.
            Some(a) => self.with_graph_contacts(&a, |s| s.search_directory(text.trim(), 50))?,
            None if let Some(a) = self.contacts_ews(&server)? => {
                self.ews_directory(&a, text.trim())?
            }
            None => carddav::search(
                &server,
                &self.contacts_password()?,
                self.contacts_tls(&server)?,
                text,
                50,
            )?,
        };
        let lock = self.kept_lock();
        let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = self.contacts();
        let before = all.len();
        // A JMAP directory's person already in the address book isn't
        // added again beside their card.
        let mut known: HashSet<String> = all
            .iter()
            .flat_map(|c| c.emails.iter().map(|e| e.to_lowercase()))
            .collect();
        let mut hrefs: HashSet<String> = all
            .iter()
            .filter(|c| !c.href.is_empty())
            .map(|c| c.href.clone())
            .collect();
        for card in found {
            let listed = (card.href.starts_with(crate::sync::jscal::DIRECTORY_HREF)
                || card.href.starts_with(crate::sync::google::DIRECTORY_HREF)
                || card.href.starts_with(carddav::DIRECTORY_HREF))
                && card
                    .emails
                    .iter()
                    .any(|e| known.contains(&e.to_lowercase()));
            if !listed && (card.href.is_empty() || hrefs.insert(card.href.clone())) {
                known.extend(card.emails.iter().map(|e| e.to_lowercase()));
                all.push(card);
            }
        }
        let added = all.len() - before;
        if added > 0 {
            self.save_contacts(&all)?;
        }
        Ok(added)
    }
    /// The account's storage on the contacts server (used, left), where
    /// it says (RFC 4331); JMAP servers don't.
    pub fn contacts_quota(&self) -> Result<Option<(u64, u64)>> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.contacts_quota());
        }
        let server = self
            .contacts_server()
            .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
        // Only CardDAV servers say (RFC 4331).
        let api = [
            &server.jmap_account,
            &server.graph_account,
            &server.ews_account,
            &server.google_account,
            &server.proton_account,
            &server.tuta_account,
            &server.pinal_account,
        ];
        if api.iter().any(|a| !a.is_empty()) || server.ldap.is_some() {
            return Ok(None);
        }
        carddav::quota(
            &server,
            &self.contacts_password()?,
            self.contacts_tls(&server)?,
        )
    }
    /// Renames an address book on the server.
    pub fn rename_address_book(&self, href: &str, name: &str) -> Result<()> {
        ensure!(
            !name.trim().is_empty(),
            t!("manage-contacts-give-the-address-book-a-name")
        );
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.rename_address_book(href, name));
        }
        let server = self
            .contacts_server()
            .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
        ensure!(
            server.ldap.is_none(),
            t!("manage-contacts-a-directory-is-read-only")
        );
        if let Some(a) = self.contacts_tuta(&server)?
            && crate::sync::tuta::lists::list_group(href).is_some()
        {
            return self.tuta_rename_list(&a, href, name.trim());
        }
        ensure!(
            self.single_book(&server).is_none(),
            t!("manage-contacts-exchange-contacts-have-one-address-book")
        );
        if let Some(a) = self.contacts_pinal(&server)? {
            let id = super::zero_access::dav_collection(href)?;
            let (s, _, _) = self.za_collections(&a, "addressbook")?;
            return self.za_rename_collection(&a, &s, id, name.trim(), None);
        }
        match self.contacts_jmap(&server)? {
            Some(a) => {
                let id = href
                    .strip_prefix("jmap:")
                    .with_context(|| t!("manage-contacts-not-a-jmap-address-book"))?;
                self.with_jmap_contacts(&a, |s| {
                    crate::sync::jscal::rename_address_book(s, id, name.trim())
                })
            }
            None => carddav::rename_book(
                &server,
                &self.contacts_password()?,
                self.contacts_tls(&server)?,
                href,
                name,
            ),
        }
    }
    /// Deletes an address book and its cards from the server, then reads
    /// what's left.
    pub fn delete_address_book(&self, href: &str) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.delete_address_book(href));
        }
        let mut server = self
            .contacts_server()
            .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
        ensure!(
            server.ldap.is_none(),
            t!("manage-contacts-a-directory-is-read-only")
        );
        if let Some(a) = self.contacts_tuta(&server)?
            && crate::sync::tuta::lists::list_group(href).is_some()
        {
            return self.tuta_delete_list(&a, href);
        }
        ensure!(
            self.single_book(&server).is_none(),
            t!("manage-contacts-exchange-contacts-have-one-address-book")
        );
        if let Some(a) = self.contacts_pinal(&server)? {
            let id = super::zero_access::dav_collection(href)?;
            let (s, _, _) = self.za_collections(&a, "addressbook")?;
            self.za_delete_collection(&s, id)?;
            server.states.remove(href);
            if server.book == href {
                server.book.clear();
            }
            self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
            let prefix = format!("{href}/");
            let kept: Vec<Card> = self
                .contacts()
                .into_iter()
                .filter(|c| !c.href.starts_with(&prefix))
                .collect();
            self.save_contacts(&kept)?;
            return self.sync_contacts();
        }
        match self.contacts_jmap(&server)? {
            Some(a) => {
                let id = href
                    .strip_prefix("jmap:")
                    .with_context(|| t!("manage-contacts-not-a-jmap-address-book"))?;
                self.with_jmap_contacts(&a, |s| crate::sync::jscal::delete_address_book(s, id))?;
                server.states.remove(JMAP_STATE_KEY);
            }
            None => {
                carddav::delete_book(
                    &server,
                    &self.contacts_password()?,
                    self.contacts_tls(&server)?,
                    href,
                )?;
                server.states.remove(href);
            }
        }
        if server.book == href {
            server.book.clear();
        }
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        // Its cards go from here too.
        let kept: Vec<Card> = self
            .contacts()
            .into_iter()
            .filter(|c| {
                !(c.href.starts_with(href.trim_end_matches('/')) && !href.starts_with("jmap:"))
            })
            .collect();
        self.save_contacts(&kept)?;
        self.sync_contacts()
    }
    /// Reads the address books again from the server set up before.
    pub fn sync_contacts(&self) -> Result<usize> {
        if !within_one() {
            let results: Vec<(String, Result<usize>)> = self
                .contacts_source_ids()
                .into_iter()
                .filter_map(|id| {
                    self.in_contacts_source(&id, || {
                        self.contacts_server()
                            .is_some()
                            .then(|| self.sync_contacts())
                    })
                    .map(|r| (id, r))
                })
                .collect();
            ensure!(
                !results.is_empty(),
                t!("manage-contacts-no-contacts-server-is-set-up")
            );
            return super::calendar::together(results, |id| self.contacts_source_label(id));
        }
        let server = self
            .contacts_server()
            .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
        // Recorded for Settings → Developer → Sync Diagnostics.
        let source = crate::manage::diagnostics::contacts_source(&server);
        crate::manage::diagnostics::record_pim(&self.store, "contacts", &source, || {
            self.sync_contacts_from(server)
        })
    }
    /// Reads one source's address books again, from `server`.
    fn sync_contacts_from(&self, mut server: carddav::Server) -> Result<usize> {
        if let Some(dir) = &server.ldap {
            return self.ldap_sync(&server, dir);
        }
        // Changes made offline reach the server before it is read.
        self.replay_contacts(&server)?;
        if let Some(a) = self.contacts_google(&server)? {
            let cards = self.with_google(&a, |s| s.contacts())?;
            return self.replace_server_cards(cards);
        }
        if let Some(a) = self.contacts_proton(&server)? {
            let known: Vec<Card> = self.contacts().into_iter().filter(from_server).collect();
            let cards = self.with_proton_contacts(&a, |s| s.contacts(&known))?;
            return self.replace_server_cards(cards);
        }
        if let Some(a) = self.contacts_tuta(&server)? {
            self.read_tuta_list_invitations(&a);
            let (mut cards, lists) =
                self.with_tuta_locked(&a, |s| Ok((s.contacts()?, s.contact_lists())))?;
            // The contact lists as read before where they can't be read now.
            match lists {
                Ok(lists) => cards.extend(lists),
                Err(_) => cards.extend(
                    self.contacts()
                        .into_iter()
                        .filter(|c| crate::sync::tuta::lists::list_group(&c.href).is_some()),
                ),
            }
            let count = self.replace_server_cards(cards.clone())?;
            self.refresh_tuta_birthdays(&a, &cards);
            return Ok(count);
        }
        if let Some(a) = self.contacts_pinal(&server)? {
            return self.sync_pinal_contacts(&a, server);
        }
        if let Some(a) = self.contacts_ews(&server)? {
            let cards = self.ews_contacts(&a)?;
            return self.replace_server_cards(cards);
        }
        if let Some(a) = self.contacts_graph(&server)? {
            let cards = self.with_graph_contacts(&a, |s| s.contacts())?;
            // Found in the directory: kept until the next search.
            return self.replace_server_cards(cards);
        }
        if let Some(a) = self.contacts_jmap(&server)? {
            // Once read, only what changed since (ContactCard/changes).
            let since = server
                .states
                .get(JMAP_STATE_KEY)
                .map(|s| s.sync_token.clone())
                .filter(|t| !t.is_empty());
            // Those found in its directory aren't its cards: let go, as a
            // full read lets them go.
            let known: Vec<Card> = self
                .contacts()
                .into_iter()
                .filter(|c| {
                    from_server(c) && !c.href.starts_with(crate::sync::jscal::DIRECTORY_HREF)
                })
                .collect();
            let (cards, book, state) = self.with_jmap_contacts(&a, |s| {
                if let Some(since) = &since
                    && let Some((changed, gone, state)) =
                        crate::sync::jscal::card_changes(s, since, &known)?
                {
                    let gone: std::collections::HashSet<&str> =
                        gone.iter().map(String::as_str).collect();
                    let replaced: std::collections::HashSet<&str> =
                        changed.iter().map(|c| c.href.as_str()).collect();
                    let mut cards: Vec<Card> = known
                        .into_iter()
                        .filter(|k| {
                            !gone.contains(k.href.as_str()) && !replaced.contains(k.href.as_str())
                        })
                        .collect();
                    cards.extend(changed);
                    return Ok((cards, String::new(), state));
                }
                crate::sync::jscal::cards_in(s, &known)
            })?;
            let mut changed = false;
            if !book.is_empty() && (server.book.is_empty() || !server.book.starts_with("jmap:")) {
                server.book = book;
                changed = true;
            }
            let entry = server.states.entry(JMAP_STATE_KEY.to_owned()).or_default();
            if entry.sync_token != state {
                entry.sync_token = state;
                changed = true;
            }
            // The address books' names, once, for choosing where a new
            // contact goes (and again whenever they're listed).
            if !server.books.keys().any(|k| k.starts_with("jmap:"))
                && let Ok(books) = self.with_jmap_contacts(&a, crate::sync::jscal::address_books)
            {
                for b in books {
                    let entry = server.books.entry(format!("jmap:{}", b.id)).or_default();
                    entry.name = b.name;
                    entry.writable = b.writable;
                }
                changed = true;
            }
            if changed {
                self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
            }
            return self.replace_server_cards(cards);
        }
        // Only what changed since the last sync is downloaded, where the
        // server can say (sync token or ctag).
        let known: Vec<Card> = self.contacts().into_iter().filter(from_server).collect();
        let fetched = carddav::fetch_changes(
            &server,
            &self.contacts_password()?,
            self.contacts_tls(&server)?,
            &known,
        )?;
        if server.book != fetched.book
            || server.states != fetched.states
            || server.vcard4 != fetched.vcard4
            || server.max_size != fetched.max_size
            || server.books != fetched.books
            || server.directories != fetched.directories
        {
            server.book = fetched.book;
            server.states = fetched.states;
            server.vcard4 = fetched.vcard4;
            server.max_size = fetched.max_size;
            server.books = fetched.books;
            server.directories = fetched.directories;
            self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        }
        self.replace_server_cards(fetched.cards)
    }
    fn replace_server_cards(&self, cards: Vec<Card>) -> Result<usize> {
        let lock = self.kept_lock();
        let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
        self.replace_server_cards_held(cards)
    }
    /// `replace_server_cards`, with `kept_lock` held.
    fn replace_server_cards_held(&self, cards: Vec<Card>) -> Result<usize> {
        let count = cards.len();
        let mut all: Vec<Card> = self
            .contacts()
            .into_iter()
            .filter(|c| !from_server(c))
            .collect();
        all.extend(cards);
        self.save_contacts(&all)?;
        let now = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        self.set_card_pref(SYNCED, &now.to_string())?;
        Ok(count)
    }
    /// Stops reading contacts from the server, forgetting its cards.
    pub fn disconnect_contacts(&self) -> Result<()> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.disconnect_contacts());
        }
        self.stop_directory_watch();
        #[cfg(not(test))]
        if self
            .contacts_server()
            .is_some_and(|s| s.bearer && s.mail_account.is_empty())
        {
            self.give_up_dav_tokens(&key(PASSWORD));
        }
        {
            let lock = self.kept_lock();
            let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
            let kept: Vec<Card> = self
                .contacts()
                .into_iter()
                .filter(|c| !from_server(c))
                .collect();
            self.save_contacts(&kept)?;
            self.set_card_pref(SERVER, "")?;
            self.set_card_pref(SYNCED, "")?;
            self.set_card_pref(CLIENT_CERTIFICATE, "")?;
            self.set_card_pref(ldap_contacts::STATE, "")?;
            self.forget_unsaved_password();
            #[cfg(not(test))]
            store::delete_secret(&key(PASSWORD))?;
        }
        // Its own client certificate goes with it; a missing keychain
        // doesn't keep it connected.
        let _ = crate::sync::client_tls::forget(&contacts_certificate_owner());
        // Another source's keys aren't read again: gone.
        let id = pim_sources::current(Pim::Contacts).unwrap_or_default();
        // Its changes waiting are for a server it no longer has.
        self.forget_queue(&offline::contacts_queue_of(&id))?;
        if !id.is_empty() {
            self.clear_source_keys(
                &id,
                &[
                    CARDS,
                    SERVER,
                    SYNCED,
                    CLIENT_CERTIFICATE,
                    ldap_contacts::STATE,
                ],
            )?;
        }
        self.forget_book_invitations(&id);
        Ok(())
    }
    /// Adds a contact, or saves changes to one (found by UID): on the
    /// server when one is set up and can take it, else on this computer.
    /// Returns the card as saved.
    pub fn save_contact(&self, card: Card) -> Result<Card> {
        self.save_contact_to(card, "")
    }
    /// `save_contact`, a new card going to address book `book` of contacts
    /// source `source` (`AddressBook`'s) rather than where new cards go.
    /// A card already kept somewhere stays there.
    pub fn save_contact_in(&self, card: Card, source: &str, book: &str) -> Result<Card> {
        if within_one()
            || !card.uid.is_empty() && self.route_card(&card.uid).is_some_and(|s| s != source)
        {
            return self.save_contact(card);
        }
        self.in_contacts_source(source, || self.save_contact_to(card, book))
    }
    fn save_contact_to(&self, mut card: Card, book: &str) -> Result<Card> {
        card.name = card.name.trim().to_owned();
        card.emails = card
            .emails
            .iter()
            .map(|e| e.trim().to_owned())
            .filter(|e| !e.is_empty())
            .collect();
        card.phones = card
            .phones
            .iter()
            .map(|p| p.trim().to_owned())
            .filter(|p| !p.is_empty())
            .collect();
        ensure!(
            !card.name.is_empty() || !card.emails.is_empty(),
            t!("manage-contacts-give-the-contact-a-name-or")
        );
        for email in &card.emails {
            ensure!(
                crate::sync::smtp::recipients(email).is_ok_and(|r| r.len() == 1),
                t!("manage-contacts-isnt-a-valid-email-address", email = email)
            );
        }
        if let Some(id) = self.route_card(&card.uid) {
            return self.in_contacts_source(&id, || self.save_contact(card));
        }
        if card.uid.is_empty() {
            card.uid = uuid::Uuid::new_v4().to_string();
        }
        // A directory's person, changed: a copy kept on this computer
        // beside them, the directory being read-only.
        if card.href.starts_with("ldap:") {
            card.uid = uuid::Uuid::new_v4().to_string();
            card.href.clear();
            card.etag.clear();
        }
        let card_uid = card.uid.clone();
        // A new card for the book chosen; one already on the server stays
        // in its own.
        let server = self.contacts_server().map(|mut s| {
            if !book.is_empty() && !from_server(&card) {
                s.book = book.to_owned();
            }
            s
        });
        let saved = match server {
            // A directory takes nothing: kept here.
            Some(s) if s.ldap.is_some() => card,
            // Found in the directory: kept here, not written to it.
            Some(_)
                if card.href.starts_with("graph-directory:")
                    || card.href.starts_with("ews-directory:")
                    || card.href.starts_with(crate::sync::google::DIRECTORY_HREF)
                    || card.href.starts_with(crate::sync::jscal::DIRECTORY_HREF)
                    || card.href.starts_with(carddav::DIRECTORY_HREF) =>
            {
                Card {
                    href: String::new(),
                    ..card
                }
            }
            Some(server)
                if from_server(&card)
                    || !server.book.is_empty()
                    || self.waiting_for(&offline::contacts_queue(), &card.uid) =>
            {
                self.contact_save(&server, &card)?
            }
            _ => card,
        };
        let lock = self.kept_lock();
        let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = self.contacts();
        // Google and Proton name a new card themselves.
        all.retain(|c| c.uid != saved.uid && c.uid != card_uid);
        all.push(saved.clone());
        self.save_contacts(&all)?;
        Ok(saved)
    }
    /// Saves a card on the contacts server. Changes made offline go
    /// first; offline, it is kept here as saved and saved on the server
    /// with the next connection (`offline.rs`).
    fn contact_save(&self, server: &carddav::Server, card: &Card) -> Result<Card> {
        let queue = offline::contacts_queue();
        self.with_queue(&queue, |first| {
            // Its saves waiting still are this one's past.
            self.drop_queued(&queue, &card.uid, |a| {
                matches!(a, offline::Action::SaveContact { .. })
            })?;
            let result = if first {
                self.replay_contacts_locked(&queue, server)
            } else {
                Ok(())
            };
            match result.and_then(|()| self.contact_save_now(server, card)) {
                Err(e) if crate::sync::retry::later(&e) => {
                    self.enqueue(
                        &queue,
                        offline::Action::SaveContact {
                            server: server.url.clone(),
                            book: server.book.clone(),
                            card: card.clone(),
                        },
                    )?;
                    Ok(card.clone())
                }
                other => other,
            }
        })
    }
    /// `contact_save`, on the server.
    fn contact_save_now(&self, server: &carddav::Server, card: &Card) -> Result<Card> {
        if let Some(a) = self.contacts_google(server)? {
            return self.with_google(&a, |s| s.save_contact(card));
        }
        if let Some(a) = self.contacts_proton(server)? {
            return self.with_proton_contacts(&a, |s| s.save_contact(card));
        }
        if let Some(a) = self.contacts_tuta(server)? {
            if super::tuta_lists::is_tuta_list(card) {
                let addresses = self.tuta_list_addresses(card);
                return self.with_tuta_locked(&a, |s| s.save_contact_list(card, &addresses));
            }
            return self.with_tuta_locked(&a, |s| s.save_contact(card));
        }
        if let Some(a) = self.contacts_pinal(server)? {
            return self.pinal_save_contact(&a, card, &server.book);
        }
        if let Some(a) = self.contacts_ews(server)? {
            return self.ews_save_contact(&a, card);
        }
        if let Some(a) = self.contacts_graph(server)? {
            return self.with_graph_contacts(&a, |s| s.save_contact(card));
        }
        match self.contacts_jmap(server)? {
            Some(a) => self
                .with_jmap_contacts(&a, |s| crate::sync::jscal::save_card(s, card, &server.book)),
            None => carddav::save(
                server,
                &self.contacts_password()?,
                self.contacts_tls(server)?,
                card,
            ),
        }
    }
    /// Deletes a card from the contacts server; offline, with the next
    /// connection.
    fn contact_delete(&self, server: &carddav::Server, card: &Card) -> Result<()> {
        let queue = offline::contacts_queue();
        self.with_queue(&queue, |first| {
            self.drop_queued(&queue, &card.uid, |a| {
                matches!(a, offline::Action::SaveContact { .. })
            })?;
            let result = if first {
                self.replay_contacts_locked(&queue, server)
            } else {
                Ok(())
            };
            match result.and_then(|()| self.contact_delete_now(server, card)) {
                Err(e) if crate::sync::retry::later(&e) => self.enqueue(
                    &queue,
                    offline::Action::DeleteContact {
                        server: server.url.clone(),
                        card: card.clone(),
                    },
                ),
                other => other,
            }
        })
    }
    /// `contact_delete`, on the server.
    fn contact_delete_now(&self, server: &carddav::Server, card: &Card) -> Result<()> {
        if let Some(a) = self.contacts_google(server)? {
            return self.with_google(&a, |s| s.delete_contact(card));
        }
        if let Some(a) = self.contacts_proton(server)? {
            return self.with_proton_contacts(&a, |s| s.delete_contact(card));
        }
        if let Some(a) = self.contacts_tuta(server)? {
            if super::tuta_lists::is_tuta_list(card) {
                return self.with_tuta_locked(&a, |s| s.delete_contact_list(card));
            }
            return self.with_tuta_locked(&a, |s| s.delete_contact(card));
        }
        if let Some(a) = self.contacts_pinal(server)? {
            return self.pinal_delete_contact(&a, card);
        }
        if let Some(a) = self.contacts_ews(server)? {
            return self.ews_delete_contact(&a, card);
        }
        if let Some(a) = self.contacts_graph(server)? {
            return self.with_graph_contacts(&a, |s| s.delete_contact(card));
        }
        match self.contacts_jmap(server)? {
            Some(a) => self.with_jmap_contacts(&a, |s| crate::sync::jscal::delete_card(s, card)),
            None => carddav::delete(
                server,
                &self.contacts_password()?,
                self.contacts_tls(server)?,
                card,
            ),
        }
    }
    /// Sends the contacts source's changes made offline, oldest first:
    /// before it is read again, so the server has them first.
    fn replay_contacts(&self, server: &carddav::Server) -> Result<()> {
        let queue = offline::contacts_queue();
        self.with_queue(&queue, |first| {
            if first {
                self.replay_contacts_locked(&queue, server)
            } else {
                Ok(())
            }
        })
    }
    /// `replay_contacts`, its queue's lock held.
    fn replay_contacts_locked(&self, queue: &str, server: &carddav::Server) -> Result<()> {
        self.replay_queue(queue, None, |row| {
            let offline::Queued::Action(q) = row else {
                bail!(t!("manage-offline-this-change-isnt-for-this-account"));
            };
            match &q.action {
                offline::Action::SaveContact {
                    server: url,
                    book,
                    card,
                } => {
                    ensure!(
                        *url == server.url,
                        t!("manage-offline-the-server-is-another-now")
                    );
                    let mut to = server.clone();
                    if !book.is_empty() {
                        to.book.clone_from(book);
                    }
                    let saved = self.contact_save_now(&to, card)?;
                    // Google and Proton name a new card themselves.
                    let mut all = self.contacts();
                    all.retain(|c| c.uid != saved.uid && c.uid != card.uid);
                    all.push(saved);
                    self.save_contacts(&all)
                }
                offline::Action::DeleteContact { server: url, card } => {
                    ensure!(
                        *url == server.url,
                        t!("manage-offline-the-server-is-another-now")
                    );
                    self.contact_delete_now(server, card)
                }
                _ => bail!(t!("manage-offline-this-change-isnt-for-this-account")),
            }
        })
    }
    /// How many of the contacts' changes made offline wait for a
    /// connection, every source's.
    pub fn contacts_changes_waiting(&self) -> usize {
        self.contacts_queues()
            .iter()
            .map(|q| self.queued_messages(q))
            .sum()
    }
    /// What couldn't be done of the contacts' changes made offline.
    pub fn contacts_offline_problems(&self) -> Vec<String> {
        self.contacts_queues()
            .iter()
            .flat_map(|q| self.offline_problems(q))
            .collect()
    }
    /// Every address book contacts are kept in, as last read with them:
    /// each source's books, or the source as one book where its service
    /// keeps one (Google, Proton, Exchange) or its books' names aren't
    /// known yet, and this computer where a source has no server.
    pub fn address_book_list(&self) -> Vec<AddressBook> {
        let mut out = Vec::new();
        for id in self.contacts_source_ids() {
            let account = self.contacts_source_label(&id);
            self.in_contacts_source(&id, || {
                let Some(server) = self.contacts_server() else {
                    out.push(AddressBook {
                        source: id.clone(),
                        href: String::new(),
                        name: t!("manage-contacts-on-this-computer").into(),
                        account: String::new(),
                        writable: true,
                    });
                    return;
                };
                let named: Vec<(&String, &carddav::BookLimits)> = server
                    .books_in_order()
                    .into_iter()
                    .filter(|(_, b)| !b.name.is_empty())
                    .collect();
                if self.single_book(&server).is_some() || named.is_empty() {
                    let directory = server.ldap.is_some();
                    out.push(AddressBook {
                        source: id.clone(),
                        href: String::new(),
                        name: if directory {
                            t!("manage-contacts-directory")
                        } else {
                            t!("manage-contacts-contacts")
                        }
                        .into(),
                        account: account.clone(),
                        // A directory is read-only.
                        writable: !directory,
                    });
                    return;
                }
                out.extend(named.into_iter().map(|(href, b)| AddressBook {
                    source: id.clone(),
                    href: href.clone(),
                    name: b.name.clone(),
                    account: account.clone(),
                    writable: b.writable,
                }));
            });
        }
        out
    }
    /// Where a new contact goes unless another book is chosen: the book
    /// new cards go to in `default_contacts_source` (source, href).
    pub fn default_address_book(&self) -> (String, String) {
        let source = self.default_contacts_source();
        let book = self
            .in_contacts_source(&source, || self.contacts_server())
            .map(|s| s.book)
            .unwrap_or_default();
        let books = self.address_book_list();
        let known = books
            .iter()
            .any(|b| b.source == source && b.href == book && b.writable);
        let href = if known {
            book
        } else {
            books
                .iter()
                .find(|b| b.source == source && b.writable)
                .map(|b| b.href.clone())
                .unwrap_or_default()
        };
        (source, href)
    }
    /// Every card, with the id of the contacts source it's in, of the
    /// sources `shown` keeps.
    pub fn contacts_by_source(&self, shown: impl Fn(&str) -> bool) -> Vec<(String, Card)> {
        self.contacts_source_ids()
            .into_iter()
            .filter(|id| shown(id))
            .flat_map(|id| {
                self.in_contacts_source(&id, || self.contacts())
                    .into_iter()
                    .map(move |c| (id.clone(), c))
            })
            .collect()
    }
    /// The address book (of `books`, `address_book_list`'s) card `card` of
    /// source `source` is in: the book whose address its own is under, or
    /// the source's only book. `None` where that isn't known (a JMAP
    /// server's cards, or a card kept here beside a server's).
    pub fn book_of<'a>(
        books: &'a [AddressBook],
        source: &str,
        card: &Card,
    ) -> Option<&'a AddressBook> {
        let mine: Vec<&AddressBook> = books.iter().filter(|b| b.source == source).collect();
        if let [only] = mine.as_slice()
            && (only.href.is_empty() && (from_server(card) || only.account.is_empty()))
        {
            return Some(only);
        }
        mine.into_iter().find(|b| {
            !b.href.is_empty()
                && url::Url::parse(&b.href)
                    .is_ok_and(|u| crate::sync::dav::in_collection(&card.href, &u))
        })
    }
    /// Moves card `uid` to address book `book` of the source worked in,
    /// on its CardDAV server (MOVE), keeping it whole. False where it
    /// can't be moved so (another kind of account, a change waiting to go
    /// out, not on the server): the caller writes it there instead.
    pub(super) fn move_card_to_book(&self, uid: &str, book: &str) -> Result<bool> {
        let Some(server) = self.contacts_server() else {
            return Ok(false);
        };
        let mut all = self.contacts();
        let Some(card) = all.iter().find(|c| c.uid == uid).cloned() else {
            return Ok(false);
        };
        let plain = server.ldap.is_none()
            && self.contacts_google(&server)?.is_none()
            && self.contacts_proton(&server)?.is_none()
            && self.contacts_tuta(&server)?.is_none()
            && self.contacts_pinal(&server)?.is_none()
            && self.contacts_ews(&server)?.is_none()
            && self.contacts_graph(&server)?.is_none()
            && self.contacts_jmap(&server)?.is_none();
        let reachable = |h: &str| h.starts_with("http://") || h.starts_with("https://");
        if !plain
            || !from_server(&card)
            || !reachable(&card.href)
            || !reachable(book)
            || self.waiting_for(&offline::contacts_queue(), uid)
        {
            return Ok(false);
        }
        let moved = carddav::move_card(
            &server,
            &self.contacts_password()?,
            self.contacts_tls(&server)?,
            &card,
            book,
        )?;
        all.retain(|c| c.uid != uid);
        all.push(moved);
        self.save_contacts(&all)?;
        Ok(true)
    }
    /// Removes a contact, from the server too when it's there.
    pub fn delete_contact(&self, uid: &str) -> Result<()> {
        if let Some(id) = self.route_card(uid) {
            return self.in_contacts_source(&id, || self.delete_contact(uid));
        }
        let Some(card) = self.contacts().into_iter().find(|c| c.uid == uid) else {
            return Ok(());
        };
        if from_server(&card)
            && !card.href.starts_with("graph-directory:")
            && !card.href.starts_with("ews-directory:")
            && !card.href.starts_with(crate::sync::google::DIRECTORY_HREF)
            && !card.href.starts_with(crate::sync::jscal::DIRECTORY_HREF)
            && !card.href.starts_with(carddav::DIRECTORY_HREF)
            && !card.href.starts_with("ldap:")
            && let Some(server) = self.contacts_server()
        {
            self.contact_delete(&server, &card)?;
        } else if !from_server(&card) {
            // Saved offline and not on its server yet: its save isn't sent.
            let queue = offline::contacts_queue();
            self.with_queue(&queue, |_| {
                self.drop_queued(&queue, &card.uid, |a| {
                    matches!(a, offline::Action::SaveContact { .. })
                })
            })?;
        }
        let lock = self.kept_lock();
        let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = self.contacts();
        all.retain(|c| c.uid != uid);
        self.save_contacts(&all)
    }
    /// Adds the cards in vCard, CSV or LDIF files; a card with the same UID
    /// is replaced.
    pub fn import_contacts(&self, paths: &[std::path::PathBuf]) -> Result<usize> {
        // Kept on this computer, with the first source's cards.
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.import_contacts(paths));
        }
        let mut added: Vec<Card> = Vec::new();
        for path in paths {
            // Address books are megabytes at most (photos included): a file
            // past this isn't one, and isn't read into memory whole.
            ensure!(
                crate::sys::fs::metadata(path)?.len() <= 256 * 1024 * 1024,
                t!(
                    "manage-contacts-is-too-large-to-be-an",
                    path = path.display()
                )
            );
            let bytes = crate::sys::fs::read(path)?;
            // vCard, CSV or LDIF, by the file's name or else what it holds.
            let format = carddav::files::format_of(path, &bytes);
            added.extend(carddav::files::parse_bytes(&bytes, format));
        }
        self.import_cards(added)
    }
    /// Adds `cards` to the contacts kept on this computer (people with an
    /// address or number, and groups); a card with the same UID is
    /// replaced. Returns how many were added.
    pub fn import_cards(&self, cards: Vec<Card>) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.import_cards(cards));
        }
        let added: Vec<Card> = cards
            .into_iter()
            .filter(|c| !c.emails.is_empty() || !c.phones.is_empty() || c.group)
            .map(|mut c| {
                // Imported cards are this computer's, not the server's.
                c.href.clear();
                c.etag.clear();
                c
            })
            .collect();
        ensure!(
            !added.is_empty(),
            t!("manage-contacts-no-contacts-were-found-in-that")
        );
        let count = added.len();
        let lock = self.kept_lock();
        let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = self.contacts();
        // As if each card in turn replaced any of its uid (the last of a
        // uid imported twice standing): by an index, not by going through
        // every contact again for each card imported.
        let last: HashMap<String, usize> = added
            .iter()
            .enumerate()
            .map(|(i, c)| (c.uid.clone(), i))
            .collect();
        all.retain(|c| !last.contains_key(&c.uid));
        all.extend(
            added
                .into_iter()
                .enumerate()
                .filter(|(i, c)| last.get(&c.uid) == Some(i))
                .map(|(_, c)| c),
        );
        self.save_contacts(&all)?;
        Ok(count)
    }
    /// Writes every card to one file: CSV or LDIF where its name ends so
    /// (`.csv`, `.ldif`), else vCard. Returns how many cards it holds (a
    /// CSV file leaves groups out).
    pub fn export_contacts(&self, path: &std::path::Path) -> Result<usize> {
        let format = carddav::files::Format::of_path(path).unwrap_or(carddav::files::Format::VCard);
        self.export_contacts_as(path, format)
    }
    /// A contact's picture given by address (`carddav::photo`), fetched off
    /// the caller's thread through this computer's trust settings; `None`
    /// where `photo` isn't such an address.
    pub fn fetch_contact_photo(
        self: &std::sync::Arc<Self>,
        photo: &str,
    ) -> Option<futures::channel::oneshot::Receiver<Option<std::sync::Arc<Vec<u8>>>>> {
        let url = carddav::photo::fetchable(photo)?;
        let backend = self.clone();
        Some(carddav::photo::request(url, move || {
            backend.tls_connector_pub()
        }))
    }
    /// Writes every card to one file as `format`, whatever its name.
    pub fn export_contacts_as(
        &self,
        path: &std::path::Path,
        format: carddav::files::Format,
    ) -> Result<usize> {
        let cards = self.contacts();
        crate::sys::fs::write(path, carddav::files::write(&cards, format))?;
        Ok(match format {
            carddav::files::Format::Csv => cards.iter().filter(|c| !c.group).count(),
            _ => cards.len(),
        })
    }
    /// Forgets the contacts kept on this computer (the server's stay).
    pub fn clear_imported_contacts(&self) -> Result<()> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.clear_imported_contacts());
        }
        let lock = self.kept_lock();
        let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
        let kept: Vec<Card> = self.contacts().into_iter().filter(from_server).collect();
        self.save_contacts(&kept)
    }
}

/// What a card `Backend::find_contacts` found has for a photo when it has
/// one: the photo itself is left out.
pub const PHOTO_LEFT_OUT: &str = "left-out";

/// The words of a contacts search, lowercase: at most 16 of them, so a
/// long search costs no more than a short one for each card.
pub fn search_words(query: &str) -> Vec<String> {
    query
        .split_whitespace()
        .take(16)
        .map(str::to_lowercase)
        .collect()
}

/// Whether `card` has each of `words` (lowercase, `search_words`) in its
/// name, nicknames, organization, job title or an address; a word of
/// digits (with `+`, `-`, `.` and parentheses) in a phone number too, as
/// its digits; a whole search written as a number (`+49 (30) 1234`) in a
/// phone number as its digits. Every card has none.
pub fn card_matches(card: &Card, words: &[String]) -> bool {
    let has = |text: &str, word: &str| text.to_lowercase().contains(word);
    let numeric = |w: &str| w.chars().all(|c| c.is_ascii_digit() || "+-().".contains(c));
    let digits_of = |text: &str| -> String { text.chars().filter(char::is_ascii_digit).collect() };
    if !words.is_empty() && words.iter().all(|w| numeric(w)) {
        let digits = digits_of(&words.concat());
        if digits.len() >= 3 && card.phones.iter().any(|p| digits_of(p).contains(&digits)) {
            return true;
        }
    }
    words.iter().all(|word| {
        has(&card.name, word)
            || card.nicknames.iter().any(|n| has(n, word))
            || has(&card.org, word)
            || has(&card.title, word)
            || card.emails.iter().any(|e| has(e, word))
            || {
                let digits = digits_of(word);
                digits.len() >= 3
                    && numeric(word)
                    && card.phones.iter().any(|p| digits_of(p).contains(&digits))
            }
    })
}

/// How a card is put in order by name: its name, else its first address,
/// case aside.
pub fn sort_name(card: &Card) -> String {
    let name = card.name.trim();
    if name.is_empty() {
        card.emails.first().map(String::as_str).unwrap_or_default()
    } else {
        name
    }
    .to_lowercase()
}

impl Backend {
    /// The cards of the contacts sources (ids, `""` for the first) that
    /// `shown` keeps which have every word of `query` (`card_matches`;
    /// every card for an empty one), each with its source, by name. Each
    /// source's cards are read and matched in turn, and only what's found
    /// is kept, without what makes a card large: its photo (`photo` is
    /// `PHOTO_LEFT_OUT` where it had one) and the card as the server had
    /// it (`vcard`).
    pub fn find_contacts(&self, query: &str, shown: impl Fn(&str) -> bool) -> Vec<(String, Card)> {
        let words = search_words(query);
        let mut found: Vec<(String, Card)> = Vec::new();
        for id in self.contacts_source_ids() {
            if !shown(&id) {
                continue;
            }
            let cards = self.in_contacts_source(&id, || self.contacts());
            found.extend(
                cards
                    .into_iter()
                    .filter(|c| card_matches(c, &words))
                    .map(|mut c| {
                        if !c.photo.is_empty() {
                            c.photo = PHOTO_LEFT_OUT.to_owned();
                        }
                        c.photo_blob.clear();
                        c.photo_read.clear();
                        c.vcard.clear();
                        (id.clone(), c)
                    }),
            );
        }
        found.sort_by_cached_key(|(source, c)| (sort_name(c), c.uid.clone(), source.clone()));
        found
    }

    /// The card `uid` names in the first of the contacts sources `shown`
    /// keeps that has it, with its source.
    pub fn contact_in(&self, uid: &str, shown: impl Fn(&str) -> bool) -> Option<(String, Card)> {
        if uid.is_empty() {
            return None;
        }
        self.contacts_source_ids()
            .into_iter()
            .filter(|id| shown(id))
            .find_map(|id| {
                self.in_contacts_source(&id, || self.contacts())
                    .into_iter()
                    .find(|c| c.uid == uid)
                    .map(|c| (id.clone(), c))
            })
    }
}

/// The address book as (name, address) pairs, one per address, for
/// suggestions.
pub fn people<'a>(cards: impl IntoIterator<Item = &'a Card>) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for card in cards {
        for email in &card.emails {
            if seen.insert(email.to_lowercase()) {
                let name = if card.name.is_empty() {
                    email.clone()
                } else {
                    card.name.clone()
                };
                out.push((name, email.clone()));
            }
        }
    }
    out
}

/// Sharing address books with other people on the server, for CardDAV
/// servers (RFC 3744 access control), JMAP servers with a directory
/// (`shareWith`, RFC 9670 §3), Exchange (a contact folder's permissions)
/// and Google Workspace (contact delegation, `pim_sharing.rs`): Settings →
/// Contacts, for the address books listed there (the first source's).
impl Backend {
    /// Where the contacts server's address books are shared: a CardDAV
    /// server signed in with a password or as a mail account is, a JMAP
    /// account's, Exchange's or Google's. Microsoft Graph has no sharing
    /// for contact folders; directories (LDAP), Proton's and Pinal's
    /// sealed ones aren't shared either.
    fn contacts_sharing(&self) -> Result<super::calendar::SharedOn<carddav::Server>> {
        use super::calendar::SharedOn;
        let server = self
            .contacts_server()
            .with_context(|| t!("manage-contacts-these-address-books-arent-shared-from-here"))?;
        if let Some(a) = self.contacts_jmap(&server)? {
            return Ok(SharedOn::Jmap(Box::new(a)));
        }
        if let Some(a) = self.contacts_google(&server)? {
            return Ok(SharedOn::Google(Box::new(a)));
        }
        if let Some(a) = self.contacts_ews(&server)? {
            return Ok(SharedOn::Ews(Box::new(a)));
        }
        if let Some(a) = self.contacts_graph(&server)? {
            return Ok(SharedOn::Graph(Box::new(a)));
        }
        if let Some(a) = self.contacts_pinal(&server)? {
            return Ok(SharedOn::Pinal(Box::new(a)));
        }
        ensure!(
            [&server.proton_account, &server.tuta_account,]
                .iter()
                .all(|a| a.is_empty())
                && server.ldap.is_none(),
            t!("manage-contacts-these-address-books-arent-shared-from-here")
        );
        Ok(SharedOn::Dav(server))
    }
    /// Whether address book `href` is someone else's, shared with the
    /// account by them: it can be left, not renamed, deleted or shared on.
    pub fn joined_book(&self, href: &str) -> bool {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.joined_book(href));
        }
        self.contacts_server()
            .and_then(|s| s.books.get(href).map(|b| !b.shared_by.is_empty()))
            .unwrap_or(false)
    }
    /// Whether address books can be shared here (Settings → Contacts): a
    /// JMAP server is assumed to until it says it has no directory, and a
    /// Google Workspace account until Google refuses.
    pub fn shares_address_books(&self) -> bool {
        use super::calendar::SharedOn;
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.shares_address_books());
        }
        // Its contact lists, not its contacts (`tuta_list_shares`).
        if self
            .contacts_server()
            .is_some_and(|s| !s.tuta_account.is_empty())
        {
            return true;
        }
        match self.contacts_sharing() {
            Ok(SharedOn::Jmap(a)) => self.jmap_has_directory(&a.id),
            Ok(SharedOn::Google(a)) => self.google_delegates_contacts(&a),
            Ok(SharedOn::Dav(_) | SharedOn::Ews(_) | SharedOn::Pinal(_)) => true,
            Ok(SharedOn::Graph(_)) | Err(_) => false,
        }
    }
    /// The access address books may be given here: Google delegates
    /// contacts whole (read & write); Tuta's lists may also be shared on;
    /// others read, or read and write.
    pub fn address_book_access(&self) -> Vec<crate::sync::dav::Access> {
        use crate::sync::dav::Access;
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.address_book_access());
        }
        if self
            .contacts_server()
            .is_some_and(|s| !s.tuta_account.is_empty())
        {
            return vec![Access::Read, Access::ReadWrite, Access::Share];
        }
        match self.contacts_sharing() {
            Ok(super::calendar::SharedOn::Google(_)) => vec![Access::ReadWrite],
            _ => vec![Access::Read, Access::ReadWrite],
        }
    }
    /// People on the contacts server matching `text`, to share with: its
    /// principals, a JMAP server's directory, or for Google and Exchange
    /// the address typed and the people they (and the contacts here) know
    /// by it.
    pub fn find_contacts_people(
        &self,
        text: &str,
    ) -> Result<Vec<crate::sync::dav::FoundPrincipal>> {
        use super::calendar::SharedOn;
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.find_contacts_people(text));
        }
        if let Some(a) = self.tuta_book_account()? {
            return self.tuta_list_people(&a, text);
        }
        match self.contacts_sharing()? {
            SharedOn::Jmap(a) => {
                self.with_jmap_contacts(&a, |s| crate::sync::jscal::find_people(s, text))
            }
            SharedOn::Google(a) => self.google_people(&a, text, false),
            SharedOn::Ews(a) => self.ews_people(&a, text),
            SharedOn::Pinal(a) => self.za_people(&a, text),
            SharedOn::Graph(_) => {
                bail!(t!(
                    "manage-contacts-microsoft-365-doesnt-share-address-books"
                ))
            }
            SharedOn::Dav(server) => carddav::find_people(
                &server,
                &self.contacts_password()?,
                self.contacts_tls(&server)?,
                text,
            ),
        }
    }
    /// Who address book `href` is shared with.
    pub fn address_book_shares(&self, href: &str) -> Result<Vec<crate::sync::caldav::Share>> {
        use super::calendar::SharedOn;
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.address_book_shares(href));
        }
        if let Some(a) = self.tuta_book_account()? {
            return self.tuta_list_shares(&a, href);
        }
        match self.contacts_sharing()? {
            SharedOn::Jmap(a) => {
                let id = jmap_book_id(href)?;
                self.with_jmap_contacts(&a, |s| crate::sync::jscal::shares(s, "AddressBook", id))
            }
            SharedOn::Google(a) => {
                google_book(href)?;
                self.google_contact_shares(&a)
            }
            SharedOn::Ews(a) => {
                self.ews_folder_shares(&a, super::pim_sharing::ews_book_folder(href)?)
            }
            SharedOn::Pinal(a) => self.za_shares(&a, "addressbook", href),
            SharedOn::Graph(_) => {
                bail!(t!(
                    "manage-contacts-microsoft-365-doesnt-share-address-books"
                ))
            }
            SharedOn::Dav(server) => carddav::book_shares(
                &server,
                &self.contacts_password()?,
                self.contacts_tls(&server)?,
                href,
            ),
        }
    }
    /// Shares address book `href` with `principal`, to read or to read and
    /// write; `None` stops sharing it with them.
    pub fn share_address_book(
        &self,
        href: &str,
        principal: &str,
        access: Option<crate::sync::dav::Access>,
    ) -> Result<()> {
        use super::calendar::SharedOn;
        if let Some(id) = self.route_first_book() {
            return self
                .in_contacts_source(&id, || self.share_address_book(href, principal, access));
        }
        // An address book has no free-busy: never taken as "stop sharing".
        ensure!(
            access != Some(crate::sync::dav::Access::FreeBusy),
            t!("sync-jscal-address-books-have-no-free-busy")
        );
        ensure!(
            !principal.is_empty() && principal.len() <= super::calendar::MOST_PRINCIPAL,
            t!("manage-calendar-not-someone-to-share-with")
        );
        if let Some(a) = self.tuta_book_account()? {
            return self.tuta_share_list(&a, href, principal, access);
        }
        match self.contacts_sharing()? {
            SharedOn::Jmap(a) => {
                let id = jmap_book_id(href)?;
                self.with_jmap_contacts(&a, |s| {
                    crate::sync::jscal::share_one(s, "AddressBook", id, principal, access)
                })
            }
            SharedOn::Google(a) => {
                google_book(href)?;
                self.google_share_contacts(&a, principal, access)
            }
            SharedOn::Ews(a) => self.ews_share_folder(
                &a,
                super::pim_sharing::ews_book_folder(href)?,
                principal,
                access,
            ),
            SharedOn::Pinal(a) => self.za_share(&a, "addressbook", href, principal, access),
            SharedOn::Graph(_) => {
                bail!(t!(
                    "manage-contacts-microsoft-365-doesnt-share-address-books"
                ))
            }
            SharedOn::Dav(server) => carddav::share_book(
                &server,
                &self.contacts_password()?,
                self.contacts_tls(&server)?,
                href,
                principal,
                access,
            ),
        }
    }
}

/// Checks that `href` is a Google account's single address book.
fn google_book(href: &str) -> Result<()> {
    ensure!(
        href == "google:contacts",
        t!("manage-contacts-these-address-books-arent-shared-from-here")
    );
    Ok(())
}

/// The id at the JMAP server of address book `href` (`jmap:<id>`).
fn jmap_book_id(href: &str) -> Result<&str> {
    href.strip_prefix("jmap:")
        .filter(|id| !id.is_empty())
        .with_context(|| t!("manage-contacts-not-a-jmap-address-book"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imported_added_and_server_cards_are_kept_apart() -> Result<()> {
        let path =
            crate::sys::temp_dir().join(format!("picacho-contacts-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        let file = path.join("people.vcf");
        crate::sys::fs::write(
            &file,
            "BEGIN:VCARD\nFN:Ana\nEMAIL:ana@example.org\nEMAIL:ANA@example.org\nUID:a\nEND:VCARD\n",
        )?;
        assert_eq!(b.import_contacts(std::slice::from_ref(&file))?, 1);
        assert_eq!(b.import_contacts(std::slice::from_ref(&file))?, 1);
        b.replace_server_cards(vec![Card {
            uid: "1".into(),
            name: "Bo".into(),
            emails: vec!["bo@example.se".into()],
            href: "https://dav.example/1.vcf".into(),
            ..Default::default()
        }])?;
        // Added here without a server: kept on this computer.
        let cy = b.save_contact(Card {
            name: " Cy ".into(),
            emails: vec!["cy@x.net".into(), " ".into()],
            ..Default::default()
        })?;
        assert_eq!(cy.name, "Cy");
        assert!(!cy.uid.is_empty() && cy.href.is_empty());
        assert!(
            b.save_contact(Card {
                emails: vec!["not an address".into()],
                ..Default::default()
            })
            .is_err()
        );
        assert!(b.save_contact(Card::default()).is_err());
        let mut edited = cy.clone();
        edited.phones = vec!["555".into()];
        b.save_contact(edited)?;
        assert_eq!(b.contacts().len(), 3);
        assert_eq!(
            b.contacts()
                .iter()
                .find(|c| c.uid == cy.uid)
                .unwrap()
                .phones,
            ["555"]
        );
        assert_eq!(people(&b.contacts()).len(), 3);
        let out = path.join("out.vcf");
        assert_eq!(b.export_contacts(&out)?, 3);
        b.delete_contact(&cy.uid)?;
        b.disconnect_contacts()?;
        assert_eq!(b.contacts().len(), 1);
        b.clear_imported_contacts()?;
        assert!(b.contacts().is_empty());
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// A vCard 2.1 file from a phone: each value in its CHARSET, kept as
    /// 3.0; and every card written back out as 2.1.
    #[test]
    fn vcard21_files_are_imported_and_exported() -> Result<()> {
        let path =
            crate::sys::temp_dir().join(format!("picacho-contacts-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        // No `.vcf`: found by what it holds.
        let file = path.join("phone-backup");
        let mut bytes =
            b"BEGIN:VCARD\r\nVERSION:2.1\r\nN;CHARSET=ISO-8859-1:Mu\xF1oz;Jos\xE9\r\n".to_vec();
        bytes.extend(b"TEL;CELL;PREF:+34 600\r\nEMAIL;INTERNET:jose@example.es\r\nEND:VCARD\r\n");
        crate::sys::fs::write(&file, bytes)?;
        assert_eq!(b.import_contacts(std::slice::from_ref(&file))?, 1);
        let card = b.contacts().remove(0);
        assert_eq!(card.name, "José Muñoz");
        assert!(
            card.vcard.contains("TEL;TYPE=CELL,PREF:+34 600"),
            "{}",
            card.vcard
        );
        let out = path.join("old-phone.vcf");
        assert_eq!(
            b.export_contacts_as(&out, carddav::files::Format::VCard21)?,
            1
        );
        let written = crate::sys::fs::read_to_string(&out)?;
        assert!(written.contains("VERSION:2.1\r\n"), "{written}");
        assert!(written.contains("TEL;CELL;PREF:+34 600\r\n"), "{written}");
        assert!(
            written.contains("N;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Mu=C3=B1oz;Jos=C3=A9"),
            "{written}"
        );
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "contacts_tests.rs"]
mod search_tests;
