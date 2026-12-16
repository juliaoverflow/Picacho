//! What Picacho sets on Proton contacts beyond their details: how mail to
//! them is signed and encrypted when it goes through Proton
//! (`sync/proton/contact_pgp.rs`), the same for each of their addresses.
//! Turning encryption on pins the public key Picacho keeps for each
//! address that has none pinned yet, so Proton (and Picacho sending
//! through Proton) encrypts to it. Contact groups need nothing here: they
//! are group cards, saved and deleted as the rest (`sync/proton/pim.rs`).
use super::*;
use crate::sync::carddav::{self, Card};
use crate::sync::proton::contact_pgp::{self, ContactPgp};

/// The book of a Proton account's contacts (`connect_proton_contacts`).
const PROTON_BOOK: &str = "proton:contacts";

impl Backend {
    /// The sending preferences of contact `card`, where it's kept by
    /// Proton (or, new, goes to the book of `book`, a Proton one);
    /// `None` for one kept elsewhere, or a group.
    pub fn proton_contact_pgp(&self, card: &Card, book: &str) -> Option<ContactPgp> {
        if card.group {
            return None;
        }
        if card.href.starts_with("proton:") {
            return Some(contact_pgp::read(&card.vcard));
        }
        (card.href.is_empty() && book == PROTON_BOOK).then(ContactPgp::default)
    }

    /// `card` with `pgp` written in its vCard for every address, and the
    /// key Picacho keeps for each address pinned where encryption is on
    /// and none is pinned yet. Its details are written first, so saving it
    /// keeps the settings with them.
    pub fn with_contact_pgp(&self, mut card: Card, pgp: &ContactPgp) -> Result<Card> {
        use pgp::ser::Serialize as _;
        let written = carddav::to_vcard4(&carddav::write_vcard(&card));
        let mut pins = Vec::new();
        if pgp.encrypt == Some(true) {
            let ring = self.keyring();
            for email in &card.emails {
                if contact_pgp::pinned(&written, email) || ring.own_key(email).is_some() {
                    continue;
                }
                if let Some(bytes) = ring.key_for(email).and_then(|k| k.to_bytes().ok())
                    && bytes.len() <= contact_pgp::MAX_KEY
                {
                    pins.push((email.clone(), bytes));
                }
            }
        }
        card.vcard = contact_pgp::apply(&written, pgp, &pins);
        // The keys pinned are the card's own now, as any of its keys.
        card.keys = carddav::parse_vcards(&card.vcard)
            .into_iter()
            .next()
            .map(|c| c.keys)
            .unwrap_or_default();
        Ok(card)
    }
}

#[cfg(test)]
#[path = "proton_contacts_tests.rs"]
mod tests;
