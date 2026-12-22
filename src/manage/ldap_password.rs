//! Changing the password a directory (`ldap_contacts`) is signed in to
//! with (`ldap::change_password`, RFC 3062), and keeping the new one.
//!
//! The keychain has the new password only once the directory has it. Where
//! the keychain then fails, the directory's password is changed all the
//! same: the new one is kept in memory, used, and saved again with each
//! sign-in, and whoever changed it is told.
//!
//! The other contacts sources signed in to the same directory as the same
//! user (`ldap::same_sign_in`) get the new password too, each its own
//! keychain entry, by the same rules.
use super::*;
use crate::sync::ldap;
use zeroize::Zeroizing;

/// Changed passwords the keychain didn't take: (store, the password's
/// key, the password). In memory only, until saved or Picacho quits.
static UNSAVED: Mutex<Vec<(usize, String, Zeroizing<String>)>> = Mutex::new(Vec::new());
/// Passwords are changed one at a time: two sources of one directory each
/// save the password for the other.
static CHANGING: Mutex<()> = Mutex::new(());

/// What came of changing a directory's password.
pub struct PasswordChanged {
    /// The password the directory chose itself: no one knows it yet.
    pub chosen: Option<Zeroizing<String>>,
    /// Why the keychain didn't take the new password, where it didn't.
    pub unsaved: Option<String>,
    /// So for the other contacts sources that sign in with it: which (as
    /// `directory_label` says), and why.
    pub unsaved_for: Vec<(String, String)>,
}

/// Whether the password of `server`'s directory can be changed from here:
/// it's signed in to with one, and lets its users change it.
pub fn changes_password(server: &carddav::Server) -> bool {
    signs_in_with_password(server) && server.ldap.as_ref().is_some_and(|d| d.changes_passwords)
}

fn signs_in_with_password(server: &carddav::Server) -> bool {
    server.ldap.as_ref().is_some_and(|dir| !dir.kerberos) && !server.user.is_empty()
}

/// What tells directories of one server apart: its name, and where in it
/// people are looked for.
fn directory_label(server: &carddav::Server) -> String {
    let host = ldap::url::parse(&server.url).map_or_else(|_| server.url.clone(), |t| t.host);
    let base = server.ldap.as_ref().map_or("", |dir| dir.base.as_str());
    match (host.is_empty(), base.is_empty()) {
        (_, true) => host,
        (true, false) => base.to_owned(),
        (false, false) => format!("{host} ({base})"),
    }
}

/// Saves `password` as the contacts source worked in's.
fn save_password(password: &str) -> Result<()> {
    #[cfg(not(test))]
    store::write_secret_text(&key(PASSWORD), password)?;
    #[cfg(test)]
    let _ = password;
    Ok(())
}

impl Backend {
    /// Changes the password the directory of the contacts source worked in
    /// is signed in to with, from `current` (as typed, so it's checked) to
    /// `new`, for every contacts source that signs in with it.
    pub fn change_directory_password(&self, current: &str, new: &str) -> Result<PasswordChanged> {
        self.change_directory_password_saving(current, new, save_password)
    }

    /// `change_directory_password`, saving the new password with `save`.
    pub(crate) fn change_directory_password_saving(
        &self,
        current: &str,
        new: &str,
        save: impl Fn(&str) -> Result<()>,
    ) -> Result<PasswordChanged> {
        if let Some(id) = self.route_first_book() {
            return self.in_contacts_source(&id, || {
                self.change_directory_password_saving(current, new, save)
            });
        }
        let server = self
            .contacts_server()
            .filter(|s| s.ldap.is_some())
            .with_context(|| t!("manage-contacts-no-directory-is-set-up"))?;
        ensure!(
            changes_password(&server),
            t!("sync-ldap-the-directory-doesnt-change-passwords")
        );
        ensure!(!new.is_empty(), t!("sync-ldap-write-a-new-password"));
        let _changing = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
        // Not while a read signs in with the old one.
        let lock = self.directory_lock();
        let one = lock.lock().unwrap_or_else(|e| e.into_inner());
        let tls = self.contacts_tls(&server)?;
        let login = ldap::Login {
            user: &server.user,
            password: current,
            kerberos: false,
            external: false,
        };
        let chosen = ldap::change_password(&server.url, &login, &tls, new)?;
        let password = chosen.as_deref().map_or(new, String::as_str);
        let unsaved = self
            .keep_changed_password(&server, password, &save)
            .flatten();
        drop(one);
        let own = pim_sources::current(Pim::Contacts).unwrap_or_default();
        let mut unsaved_for = Vec::new();
        for id in self.contacts_source_ids().iter().filter(|id| **id != own) {
            self.in_contacts_source(id, || {
                let failed = self
                    .keep_changed_password(&server, password, &save)
                    .flatten();
                if let (Some(e), Some(other)) = (failed, self.contacts_server()) {
                    unsaved_for.push((directory_label(&other), e));
                }
            });
        }
        Ok(PasswordChanged {
            chosen,
            unsaved,
            unsaved_for,
        })
    }

    /// Keeps `password`, now the one of `changed`'s user, for the contacts
    /// source worked in, if that signs in to the same directory as them:
    /// `None` if it doesn't, else why the keychain didn't take it, where it
    /// didn't. Looked at and saved in one go, so that a source just set up
    /// for another server isn't given it.
    fn keep_changed_password(
        &self,
        changed: &carddav::Server,
        password: &str,
        save: &impl Fn(&str) -> Result<()>,
    ) -> Option<Option<String>> {
        let lock = self.kept_lock();
        let _kept = lock.lock().unwrap_or_else(|e| e.into_inner());
        let server = self.contacts_server().filter(signs_in_with_password)?;
        if !ldap::same_sign_in((&changed.url, &changed.user), (&server.url, &server.user)) {
            return None;
        }
        self.forget_unsaved_password();
        let unsaved = save(password).err().map(|e| {
            self.unsaved_passwords().push((
                self.store_id(),
                key(PASSWORD),
                Zeroizing::new(password.to_owned()),
            ));
            format!("{e:#}")
        });
        // Signed in as before, or refused by now: again, with this one.
        self.stop_directory_watch();
        Some(unsaved)
    }

    fn unsaved_passwords(
        &self,
    ) -> std::sync::MutexGuard<'static, Vec<(usize, String, Zeroizing<String>)>> {
        UNSAVED.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Tells this backend's store from another's (tests run many at once).
    fn store_id(&self) -> usize {
        Arc::as_ptr(&self.store) as usize
    }

    /// The changed password the keychain didn't take, if there's one,
    /// trying again to save it.
    pub(super) fn unsaved_password(&self) -> Option<String> {
        let (store, key) = (self.store_id(), key(PASSWORD));
        let password = self
            .unsaved_passwords()
            .iter()
            .find(|(s, k, _)| *s == store && *k == key)
            .map(|(.., password)| password.clone())?;
        if save_password(&password).is_ok() {
            self.forget_unsaved_password();
        }
        Some(password.to_string())
    }

    /// Lets go of a changed password not saved: it was, or another took
    /// its place.
    pub(super) fn forget_unsaved_password(&self) {
        let (store, key) = (self.store_id(), key(PASSWORD));
        self.unsaved_passwords()
            .retain(|(s, k, _)| *s != store || *k != key);
    }
}
