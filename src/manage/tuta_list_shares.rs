//! Sharing for a Tuta contacts source. Tuta can't share the address book
//! itself (its contacts are the user's alone), but it shares contact lists
//! by group invitation, as it does calendars. So Settings → Contacts lists
//! the account's contact lists it may share (its own, and those shared
//! with it with the invite capability) beside its contacts, as
//! `tuta-list:<group>`, each shared to read, to change, or to share on;
//! and invitations to other people's lists are answered there, kept for
//! Settings without their keys as calendars' are.
use super::*;
use crate::manage::backend::calendar::tuta_calendars::CalendarInvitation;
use crate::sync::tuta::lists::list_group;

/// The invitations to contact lists the source's Tuta account hasn't
/// answered, as last read (never their keys).
pub(super) const LIST_INVITATIONS: &str = "contacts_tuta_list_invitations";

impl Backend {
    /// The Tuta account of the contacts source worked within, if it is one.
    pub(super) fn tuta_book_account(&self) -> Result<Option<Account>> {
        match self.contacts_server() {
            Some(s) => self.contacts_tuta(&s),
            None => Ok(None),
        }
    }
    /// The address books of Tuta account `a`, as Settings lists them: its
    /// contacts, then the contact lists it may share. The lists unread
    /// (Tuta out of reach) leave the contacts alone.
    pub(super) fn tuta_books(&self, a: &Account) -> Vec<(String, String, bool)> {
        let mut books = vec![(
            "tuta:contacts".to_owned(),
            t!("manage-contacts-contacts").to_owned(),
            true,
        )];
        match self.with_tuta_locked(a, |s| s.shareable_lists()) {
            Ok(lists) => books.extend(lists.into_iter().map(|(group, name)| {
                (
                    format!("{}{group}", crate::sync::tuta::lists::LIST_HREF),
                    if name.is_empty() {
                        t!("manage-contacts-tuta-list-unnamed").to_owned()
                    } else {
                        name
                    },
                    true,
                )
            })),
            Err(e) => eprintln!("Picacho: Tuta's contact lists weren't read: {e:#}"),
        }
        books
    }
    /// The group of address book `href` of a Tuta source, where it is a
    /// contact list; Tuta's contacts themselves are refused, saying why.
    fn tuta_list_of(href: &str) -> Result<&str> {
        list_group(href).with_context(|| t!("manage-contacts-tuta-shares-lists"))
    }
    /// Who Tuta contact list `href` is shared with.
    pub(super) fn tuta_list_shares(
        &self,
        a: &Account,
        href: &str,
    ) -> Result<Vec<crate::sync::caldav::Share>> {
        let group = Self::tuta_list_of(href)?;
        self.with_tuta_locked(a, |s| {
            crate::manage::backend::calendar::tuta_group_shares(s, group)
        })
    }
    /// Shares Tuta contact list `href` with `principal`, with `access`;
    /// `None` stops sharing it with them.
    pub(super) fn tuta_share_list(
        &self,
        a: &Account,
        href: &str,
        principal: &str,
        access: Option<crate::sync::dav::Access>,
    ) -> Result<()> {
        let group = Self::tuta_list_of(href)?;
        let name = self
            .contacts()
            .into_iter()
            .find(|c| c.href == href)
            .map(|c| c.name)
            .unwrap_or_default();
        self.with_tuta_locked(a, |s| {
            crate::manage::backend::calendar::tuta_share_group(s, group, &name, principal, access)
        })
    }
    /// The address typed, where it's a Tuta user's: Tuta shares with its own
    /// users alone, by address.
    pub(super) fn tuta_list_people(
        &self,
        a: &Account,
        text: &str,
    ) -> Result<Vec<crate::sync::dav::FoundPrincipal>> {
        let Some(address) = crate::sync::dav::plain_address(text) else {
            return Ok(Vec::new());
        };
        let theirs = self.with_tuta_locked(a, |s| s.is_tuta_user(&address))?;
        Ok(theirs
            .then(|| crate::sync::dav::FoundPrincipal {
                href: format!("mailto:{address}"),
                name: address.clone(),
                addresses: vec![address],
            })
            .into_iter()
            .collect())
    }
    /// Renames Tuta contact list `href` (one the account may change).
    pub(super) fn tuta_rename_list(&self, a: &Account, href: &str, name: &str) -> Result<()> {
        let group = Self::tuta_list_of(href)?;
        self.with_tuta_locked(a, |s| s.rename_contact_list(group, name))?;
        self.sync_contacts().map(drop)
    }
    /// Deletes Tuta contact list `href`, or leaves one shared with the
    /// account; then reads the contacts again.
    pub(super) fn tuta_delete_list(&self, a: &Account, href: &str) -> Result<usize> {
        Self::tuta_list_of(href)?;
        let card = crate::sync::carddav::Card {
            href: href.to_owned(),
            ..Default::default()
        };
        self.with_tuta_locked(a, |s| s.delete_contact_list(&card))?;
        self.sync_contacts()
    }
    /// Reads the invitations to contact lists account `a` hasn't answered
    /// and keeps them for Settings. A failure keeps those read before.
    pub(super) fn read_tuta_list_invitations(&self, a: &Account) {
        let Ok(read) = self.with_tuta_locked(a, |s| s.received_list_invitations()) else {
            return;
        };
        let kept: Vec<CalendarInvitation> = read.into_iter().map(Into::into).collect();
        if let Ok(json) = serde_json::to_string(&kept)
            && self.card_pref(LIST_INVITATIONS).as_deref() != Some(json.as_str())
        {
            let _ = self.set_card_pref(LIST_INVITATIONS, &json);
        }
    }
    /// The invitations to other people's Tuta contact lists not answered,
    /// as last read (with the first source's contacts).
    pub fn tuta_list_invitations(&self) -> Vec<CalendarInvitation> {
        let read = || -> Vec<CalendarInvitation> {
            self.card_pref(LIST_INVITATIONS)
                .and_then(|v| serde_json::from_str(&v).ok())
                .unwrap_or_default()
        };
        match self.route_first_book() {
            Some(id) => self.in_contacts_source(&id, read),
            None => read(),
        }
    }
    /// Accepts (`accept`) or declines invitation `id` to a Tuta contact
    /// list; an accepted list is read with the contacts.
    pub fn answer_tuta_list_invitation(&self, id: &str, accept: bool) -> Result<usize> {
        if let Some(source) = self.route_first_book() {
            return self
                .in_contacts_source(&source, || self.answer_tuta_list_invitation(id, accept));
        }
        let parsed = crate::sync::tuta::parse_key(id)
            .filter(|_| id.len() <= 256)
            .with_context(|| t!("manage-calendar-tuta-invitation-gone"))?;
        let a = self
            .tuta_book_account()?
            .with_context(|| t!("manage-contacts-tuta-shares-lists"))?;
        let found = self.with_tuta_locked(&a, |s| s.answer_list_invitation(&parsed, accept))?;
        // Answered, or gone: off the list at once.
        let mut kept = self.tuta_list_invitations();
        kept.retain(|i| i.id != id);
        self.set_card_pref(LIST_INVITATIONS, &serde_json::to_string(&kept)?)?;
        let read = self.sync_contacts();
        ensure!(found, t!("manage-calendar-tuta-invitation-gone"));
        read
    }
}

#[cfg(test)]
#[path = "tuta_list_shares_tests.rs"]
mod tests;
