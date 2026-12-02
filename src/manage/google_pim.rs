//! Google's calendars and contacts for a Google account signed in with
//! OAuth, through Google's own APIs (`sync/google.rs`): what calendars
//! (`calendar.rs`) and contacts (`contacts.rs`) use when their source is
//! a Google account.
//!
//! A Google Workspace account's directory is searched for people the
//! first time it's asked to be, once Google has given the directory
//! scope (asked for then, in the browser). Where the organization doesn't
//! share its directory (Google refuses), that's remembered: it isn't
//! searched again until contacts are connected again.
use super::*;
use crate::sync::google;
use std::sync::atomic::AtomicBool;

/// The most people one directory search adds.
const DIRECTORY_MOST: usize = 50;

/// Where Google's refusal to search an account's directory is remembered.
pub(super) fn directory_refused_key(account: &str) -> String {
    format!("google_directory_refused:{account}")
}

impl Backend {
    /// Runs `work` with a session of the Google account's APIs, signed in
    /// with its token (renewed as needed), the account's work waiting.
    pub(super) fn with_google<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&google::Session) -> Result<T>,
    ) -> Result<T> {
        let token = self.mail_account_secret(&a.id)?;
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let session = google::Session::open(
            &gmail::api_base(a, google::CALENDAR_BASE),
            &gmail::api_base(a, google::PEOPLE_BASE),
            &token,
            self.tls_connector()?,
        )?;
        work(&session)
    }
    /// Whether Google account `a`'s directory may be searched: a
    /// Workspace account whose directory Google hasn't refused.
    pub(super) fn google_directory_searchable(&self, a: &Account) -> bool {
        super::pim_sharing::google_workspace(a)
            && self
                .store
                .preference(&directory_refused_key(&a.id))
                .is_none()
    }
    /// The people in Google Workspace account `a`'s directory found by
    /// `text`, as directory cards (`google::DIRECTORY_HREF`). The first
    /// time, Google is asked for the directory scope in the browser.
    pub(super) fn google_directory(
        &self,
        a: &Account,
        text: &str,
    ) -> Result<Vec<crate::sync::carddav::Card>> {
        ensure!(
            super::pim_sharing::google_workspace(a),
            t!("manage-contacts-google-directory-workspace-only")
        );
        let text = text.trim();
        ensure!(
            !text.is_empty(),
            t!("sync-caldav-share-type-a-name-or-address")
        );
        self.grant_google(
            a,
            crate::sync::oauth::GOOGLE_DIRECTORY,
            Arc::new(AtomicBool::new(false)),
        )?;
        let found = self.with_google(a, |s| s.search_directory(text, DIRECTORY_MOST));
        if let Err(e) = &found
            && crate::sync::rest::refused_status(e) == Some(403)
        {
            self.store
                .set_preference(&directory_refused_key(&a.id), "1")?;
        }
        found
    }
}
