//! What Picacho sets on Proton contacts beyond their details: how mail to
//! them is signed and encrypted when it goes through Proton, and in which
//! format (`sync/proton/contact_pgp.rs`), for each of their addresses or
//! all at once. Turning encryption on pins the public key Picacho keeps
//! for each address that has none pinned yet (never a v6 key, which
//! Proton pins only where the account says it takes them), so Proton (and
//! Picacho sending through Proton) encrypts to it. Contact groups need
//! nothing here: they are group cards, saved and deleted as the rest
//! (`sync/proton/pim.rs`).
use super::*;
use crate::sync::carddav::{self, Card};
use crate::sync::proton::contact_pgp::{self, ContactPgp};

/// The book of a Proton account's contacts (`connect_proton_contacts`).
const PROTON_BOOK: &str = "proton:contacts";

/// A Proton contact's sending preferences as the editor changes them:
/// each address's, and what was set for all of them at once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContactPgpEdit {
    /// Each address's settings, as read (lowercase addresses).
    pub each: Vec<(String, ContactPgp)>,
    /// Set for every address, those added in the editor too.
    pub all: Option<ContactPgp>,
    /// The address being changed (its place in `each`); `None`: all.
    pub chosen: Option<usize>,
    /// Something was chosen: the card is written with it.
    pub changed: bool,
}

impl ContactPgpEdit {
    pub fn of(each: Vec<(String, ContactPgp)>) -> Self {
        Self {
            each,
            ..Default::default()
        }
    }
    /// What the editor shows: the address chosen's, else what was set for
    /// all, else the first address's.
    pub fn shown(&self) -> ContactPgp {
        match self.chosen.and_then(|i| self.each.get(i)) {
            Some((_, p)) => *p,
            None => self
                .all
                .or_else(|| self.each.first().map(|(_, p)| *p))
                .unwrap_or_default(),
        }
    }
    /// Changes the address chosen's settings, or every address's.
    pub fn change(&mut self, f: impl Fn(&mut ContactPgp)) {
        self.changed = true;
        match self.chosen.filter(|i| *i < self.each.len()) {
            Some(i) => f(&mut self.each[i].1),
            None => {
                let mut all = self.shown();
                f(&mut all);
                self.all = Some(all);
                for (_, p) in &mut self.each {
                    f(p);
                }
            }
        }
    }
    /// The settings to write for a card with `emails`, or `None` where
    /// nothing was chosen (the card is saved as it was).
    pub fn for_save(&self, emails: &[String]) -> Option<Vec<(String, ContactPgp)>> {
        if !self.changed {
            return None;
        }
        Some(
            emails
                .iter()
                .map(|e| e.trim().to_lowercase())
                .filter(|e| !e.is_empty())
                .filter_map(|e| {
                    let p = self
                        .each
                        .iter()
                        .find(|(x, _)| *x == e)
                        .map(|(_, p)| *p)
                        .or(self.all)?;
                    Some((e, p))
                })
                .collect(),
        )
    }
}

impl Backend {
    /// The sending preferences of contact `card`, where it's kept by
    /// Proton (or, new, goes to the book of `book`, a Proton one);
    /// `None` for one kept elsewhere, or a group.
    pub fn proton_contact_pgp(&self, card: &Card, book: &str) -> Option<ContactPgpEdit> {
        if card.group {
            return None;
        }
        if card.href.starts_with("proton:") {
            return Some(ContactPgpEdit::of(contact_pgp::read_each(&card.vcard)));
        }
        (card.href.is_empty() && book == PROTON_BOOK).then(ContactPgpEdit::default)
    }

    /// `card` with each address's settings of `each` written in its vCard,
    /// and the key Picacho keeps for each address that's encrypted to
    /// pinned where none is pinned yet. Its details are written first, so
    /// saving it keeps the settings with them.
    pub fn with_contact_pgp(&self, mut card: Card, each: &[(String, ContactPgp)]) -> Result<Card> {
        use pgp::ser::Serialize as _;
        use pgp::types::{KeyDetails as _, KeyVersion};
        let written = carddav::to_vcard4(&carddav::write_vcard(&card));
        let mut pins = Vec::new();
        let ring = self.keyring();
        for (email, _) in each.iter().filter(|(_, p)| p.encrypt == Some(true)) {
            if contact_pgp::pinned(&written, email) || ring.own_key(email).is_some() {
                continue;
            }
            if let Some(bytes) = ring
                .key_for(email)
                .filter(|k| k.version() != KeyVersion::V6)
                .and_then(crate::manage::openpgp::v5::without_v5)
                .and_then(|k| k.to_bytes().ok())
                && bytes.len() <= contact_pgp::MAX_KEY
            {
                pins.push((email.clone(), bytes));
            }
        }
        card.vcard = contact_pgp::apply(&written, each, &pins);
        Ok(card)
    }
}

#[cfg(test)]
#[path = "proton_contacts_tests.rs"]
mod tests;
