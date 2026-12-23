//! An LDAP directory as a contacts source (`sync::ldap`): set up from
//! Settings → Contacts with its `ldap://` or `ldaps://` address (or one
//! without a host, found in DNS), read-only. It signs in with a password,
//! the system's Kerberos ticket, or not at all. Its people with an address
//! are kept here for suggestions as you type, up to `Directory::offline`
//! of them; anyone else is found by searching (`search_server_contacts`)
//! and, while a recipient is typed, asked for (`directory_suggestions`).
//! Where the server can say what changed since the last read, only that is
//! read (`ldap::refresh`; `STATE` is where it left off), and on a desktop
//! heard of as it changes (`ldap_watch`).
//! A card from it edited here becomes a copy kept on this computer; the
//! directory itself is never written to. A CardDAV server's directories
//! (`carddav::directory`) are asked while typing the same way.
use super::*;
use crate::sync::ldap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use web_time::Instant;

/// Where the last read of a directory left off (`ldap::State`), as JSON.
/// By its name it stays out of backups, as `contacts_synced` does.
pub(in crate::manage) const STATE: &str = "contacts_synced_ldap";

/// How long an answer to a lookup while typing is reused, and how many
/// are kept.
const SUGGESTIONS_KEPT_FOR: Duration = Duration::from_secs(5 * 60);
const SUGGESTIONS_KEPT: usize = 64;
/// The most people a lookup while typing asks each directory for.
const SUGGESTIONS: usize = 8;

/// Answers to lookups while typing: (directory and text, when, people).
type Kept = std::collections::VecDeque<(String, Instant, Vec<(String, String)>)>;
static KEPT: Mutex<Kept> = Mutex::new(Kept::new());
/// The latest lookup asked for: one still waiting when a newer one comes
/// (a key typed since) isn't made.
static LATEST: AtomicU64 = AtomicU64::new(0);
/// Lookups go one at a time.
static LOOKING: Mutex<()> = Mutex::new(());

impl Backend {
    /// Signs in to the directory at `url` and reads its people: as `user`
    /// (a DN, or `user@domain` for Active Directory) with `password`; with
    /// `kerberos`, with the system's Kerberos ticket instead; with neither,
    /// without signing in. The directory and password are kept only once
    /// that works.
    pub fn connect_ldap_contacts(
        &self,
        url: &str,
        user: &str,
        password: &str,
        kerberos: bool,
    ) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || {
                self.connect_ldap_contacts(url, user, password, kerberos)
            });
        }
        let (url, user) = (url.trim(), user.trim());
        // A ticket signs in; no password is used or kept.
        let password = if kerberos { "" } else { password };
        let mut server = carddav::Server {
            url: url.to_owned(),
            user: user.to_owned(),
            ..Default::default()
        };
        let tls = self.contacts_tls(&server)?;
        let login = ldap::Login {
            user,
            password,
            kerberos,
            external: tls.presents(),
        };
        let dir = ldap::connect(url, &login, &tls)?;
        let lock = self.directory_lock();
        let _one = lock.lock().unwrap_or_else(|e| e.into_inner());
        let known = self.directory_cards();
        let read = ldap::refresh(url, &dir, &login, &tls, &known, &ldap::State::default())?;
        server.ldap = Some(dir);
        self.stop_directory_watch();
        let kept = self.kept_lock();
        let _kept = kept.lock().unwrap_or_else(|e| e.into_inner());
        #[cfg(not(test))]
        if password.is_empty() {
            store::delete_secret(&key(PASSWORD))?;
        } else {
            store::write_secret_text(&key(PASSWORD), password)?;
        }
        self.forget_unsaved_password();
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
        self.keep_directory(read)
    }

    /// Held while the directory of the contacts source worked in is read
    /// and what came of it saved, or its password changed: one at a time.
    pub(super) fn directory_lock(&self) -> Arc<Mutex<()>> {
        self.account_lock(&key(STATE))
    }

    /// The directory's people kept here.
    pub(super) fn directory_cards(&self) -> Vec<Card> {
        self.contacts().into_iter().filter(from_server).collect()
    }

    /// Where the last read of the directory left off.
    pub(super) fn directory_state(&self) -> ldap::State {
        self.card_pref(STATE)
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }

    /// Saves what was read of the directory, and what it said of itself, if
    /// the contacts source worked in is still the one read: `same` as it is
    /// now.
    pub(super) fn keep_directory_read(
        &self,
        read: ldap::Reading,
        same: impl FnOnce(&carddav::Server) -> bool,
    ) -> Result<usize> {
        let lock = self.kept_lock();
        let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut server = self
            .contacts_server()
            .filter(same)
            .with_context(|| t!("manage-contacts-no-directory-is-set-up"))?;
        let identity = read.identity.clone();
        let changes_passwords = read.changes_passwords;
        let count = self.keep_directory(read)?;
        if let Some(dir) = &mut server.ldap {
            let before = dir.clone();
            dir.identity = identity.or_else(|| dir.identity.take());
            dir.changes_passwords = changes_passwords.unwrap_or(dir.changes_passwords);
            if *dir != before {
                self.set_card_pref(SERVER, &serde_json::to_string(&server)?)?;
            }
        }
        Ok(count)
    }

    /// Saves what was read of the directory, with `kept_lock` held. The
    /// people before the cookie: cut short, the next read gets again what
    /// it already has. Where they weren't built from those kept before, the
    /// old cookie goes first, so it's never beside people it doesn't
    /// describe.
    fn keep_directory(&self, read: ldap::Reading) -> Result<usize> {
        if !read.continued {
            self.set_card_pref(STATE, "")?;
        }
        let count = self.replace_server_cards_held(read.cards)?;
        self.keep_directory_state(&read.state)?;
        Ok(count)
    }

    pub(super) fn keep_directory_state(&self, state: &ldap::State) -> Result<()> {
        self.set_card_pref(STATE, &serde_json::to_string(state)?)
    }

    /// The password `server` (a directory) signs in with: none with
    /// Kerberos or when it reads without signing in.
    fn ldap_password(&self, server: &carddav::Server, dir: &ldap::Directory) -> Result<String> {
        if dir.kerberos || server.user.is_empty() {
            Ok(String::new())
        } else if let Some(password) = self.unsaved_password() {
            Ok(password)
        } else {
            self.contacts_password()
        }
    }

    /// Runs `work` signed in to `server`'s directory as it's set up.
    pub(crate) fn with_ldap_login<T>(
        &self,
        server: &carddav::Server,
        dir: &ldap::Directory,
        work: impl FnOnce(&ldap::Login<'_>, &crate::sync::trust::Tls) -> Result<T>,
    ) -> Result<T> {
        let tls = self.contacts_tls(server)?;
        self.with_ldap_login_as(server, dir, tls, work)
    }

    /// `with_ldap_login`, connecting with `tls`: where a client certificate
    /// is presented and no user signs in, it signs in (SASL EXTERNAL).
    pub(crate) fn with_ldap_login_as<T>(
        &self,
        server: &carddav::Server,
        dir: &ldap::Directory,
        tls: crate::sync::trust::Tls,
        work: impl FnOnce(&ldap::Login<'_>, &crate::sync::trust::Tls) -> Result<T>,
    ) -> Result<T> {
        let mut password = {
            let lock = self.kept_lock();
            let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
            // Another directory set up here since has another password.
            ensure!(
                self.contacts_server()
                    .is_some_and(|now| now.url == server.url && now.user == server.user),
                t!("manage-contacts-no-directory-is-set-up")
            );
            self.ldap_password(server, dir)?
        };
        let login = ldap::Login {
            user: &server.user,
            password: &password,
            kerberos: dir.kerberos,
            external: tls.presents(),
        };
        let result = work(&login, &tls);
        zeroize::Zeroize::zeroize(&mut password);
        result
    }

    /// Reads the directory's people again: what changed since the last
    /// read where the server can say, else all of them, replacing those
    /// kept before.
    pub(super) fn ldap_sync(
        &self,
        server: &carddav::Server,
        dir: &ldap::Directory,
    ) -> Result<usize> {
        let lock = self.directory_lock();
        let _one = lock.lock().unwrap_or_else(|e| e.into_inner());
        let same = |now: &carddav::Server| {
            now.url == server.url && now.user == server.user && now.ldap.is_some()
        };
        let known = self.directory_cards();
        if dir.offline == 0 && !known.is_empty() {
            // Gone at once, whether or not the server can be reached.
            let none = ldap::Reading::default();
            self.keep_directory_read(none, same)?;
        }
        let state = self.directory_state();
        let read = self.with_ldap_login(server, dir, |login, tls| {
            ldap::refresh(&server.url, dir, login, tls, &known, &state)
        });
        let read = match read {
            // Such as a password the keychain won't give: searching says so.
            Err(_) if dir.offline == 0 => ldap::Reading::default(),
            read => read?,
        };
        let synchronizes = read.state.continues();
        let count = self.keep_directory_read(read, same)?;
        self.directory_answered(synchronizes);
        Ok(count)
    }

    /// The directory's people matching `text`, at most `most`.
    pub(crate) fn ldap_search(
        &self,
        server: &carddav::Server,
        dir: &ldap::Directory,
        text: &str,
        most: usize,
    ) -> Result<Vec<Card>> {
        self.with_ldap_login(server, dir, |login, tls| {
            ldap::search(&server.url, dir, login, tls, text, most)
        })
    }

    /// Changes the settings of the directory of the contacts source worked
    /// in, with `change`.
    pub(super) fn change_directory(&self, change: impl FnOnce(&mut ldap::Directory)) -> Result<()> {
        let lock = self.kept_lock();
        let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut server = self
            .contacts_server()
            .filter(|s| s.ldap.is_some())
            .with_context(|| t!("manage-contacts-no-directory-is-set-up"))?;
        if let Some(dir) = &mut server.ldap {
            change(dir);
        }
        self.set_card_pref(SERVER, &serde_json::to_string(&server)?)
    }

    /// How many of a directory's people are kept for offline use (0 to
    /// only search it), within the contacts source worked in; read again
    /// with that many.
    pub fn set_ldap_offline(&self, count: u32) -> Result<usize> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.set_ldap_offline(count));
        }
        self.stop_directory_watch();
        self.change_directory(|dir| dir.offline = count.min(ldap::MAX_OFFLINE))?;
        self.sync_contacts()
    }

    /// Whether a directory (LDAP, or a CardDAV server's) is asked for
    /// people as recipients are typed.
    pub fn set_ldap_live(&self, live: bool) -> Result<()> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || self.set_ldap_live(live));
        }
        if let Some(mut server) = self
            .contacts_server()
            .filter(|s| s.ldap.is_none() && !s.directories.is_empty())
        {
            server.directory_quiet = !live;
            return self.set_card_pref(SERVER, &serde_json::to_string(&server)?);
        }
        self.change_directory(|dir| dir.live = live)
    }

    /// The contacts sources `shown` keeps whose directories are asked as
    /// recipients are typed.
    pub fn live_directory_sources(&self, shown: impl Fn(&str) -> bool) -> Vec<String> {
        self.contacts_source_ids()
            .into_iter()
            .filter(|id| {
                shown(id)
                    && self.in_contacts_source(id, || {
                        self.contacts_server().is_some_and(|s| asked_as_typed(&s))
                    })
            })
            .collect()
    }

    /// The people of the directories (of the contacts sources `shown`
    /// keeps, that are asked while typing) whose names, user names or
    /// addresses start with the words of `text`: (name, address), one per
    /// address, at most a few from each. Answers are reused for a few
    /// minutes. A lookup that a newer one overtook while it waited returns
    /// nothing, without asking.
    pub fn directory_suggestions(
        &self,
        text: &str,
        shown: impl Fn(&str) -> bool,
    ) -> Result<Vec<(String, String)>> {
        let text = text.trim().to_lowercase();
        if text.chars().count() < 2 {
            return Ok(Vec::new());
        }
        let me = LATEST.fetch_add(1, Ordering::SeqCst) + 1;
        let _one = LOOKING.lock().unwrap_or_else(|e| e.into_inner());
        if LATEST.load(Ordering::SeqCst) != me {
            return Ok(Vec::new());
        }
        let mut out: Vec<(String, String)> = Vec::new();
        let mut failed = None;
        for id in self
            .contacts_source_ids()
            .into_iter()
            .filter(|id| shown(id))
        {
            let found = self.in_contacts_source(&id, || -> Result<Vec<(String, String)>> {
                let Some(server) = self.contacts_server().filter(asked_as_typed) else {
                    return Ok(Vec::new());
                };
                let base = server.ldap.as_ref().map_or("", |d| d.base.as_str());
                let key = format!("{}\n{}\n{}\n{}", server.url, base, server.user, text);
                {
                    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
                    kept.retain(|(_, when, _)| when.elapsed() < SUGGESTIONS_KEPT_FOR);
                    if let Some((.., people)) = kept.iter().find(|(k, ..)| *k == key) {
                        return Ok(people.clone());
                    }
                }
                let cards = match &server.ldap {
                    Some(dir) => self.with_ldap_login(&server, dir, |login, tls| {
                        ldap::suggest(&server.url, dir, login, tls, &text, SUGGESTIONS)
                    })?,
                    // A CardDAV server's directories, by the start of a
                    // name or address.
                    None => carddav::suggest(
                        &server,
                        &self.contacts_password()?,
                        self.contacts_tls(&server)?,
                        &text,
                        SUGGESTIONS as u32,
                    )?,
                };
                let people = super::people(&cards);
                let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
                if kept.len() >= SUGGESTIONS_KEPT {
                    kept.pop_front();
                }
                kept.push_back((key, Instant::now(), people.clone()));
                Ok(people)
            });
            match found {
                Ok(people) => {
                    for (name, email) in people {
                        if !out.iter().any(|(_, e)| e.eq_ignore_ascii_case(&email)) {
                            out.push((name, email));
                        }
                    }
                }
                // One directory failing doesn't hide another's people.
                Err(e) => failed = Some(e),
            }
        }
        match failed {
            Some(e) if out.is_empty() => Err(e),
            _ => Ok(out),
        }
    }
}

/// Whether `server`'s directory is asked as recipients are typed: an
/// LDAP directory set to be, or a CardDAV server's directories unless
/// turned off.
fn asked_as_typed(server: &carddav::Server) -> bool {
    match &server.ldap {
        Some(dir) => dir.live,
        None => !server.directories.is_empty() && !server.directory_quiet,
    }
}

/// Forgets the answers to lookups while typing (tests start afresh).
#[cfg(test)]
pub(crate) fn forget_suggestions() {
    KEPT.lock().unwrap_or_else(|e| e.into_inner()).clear();
}
