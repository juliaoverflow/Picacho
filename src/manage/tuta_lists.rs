//! Tuta's contact lists in the address book (`sync/tuta/lists.rs`): group
//! cards whose members are `mailto:` addresses. A group saved to a Tuta
//! account's address book becomes a list of its members' addresses: an
//! address as it is, a contact by its first address (one without an
//! address can't be on a list).
use super::*;
use crate::sync::carddav::Card;
use crate::sync::tuta::lists::list_group;

/// Whether `card` is kept as one of Tuta's contact lists.
pub(super) fn is_tuta_list(card: &Card) -> bool {
    card.group || list_group(&card.href).is_some()
}

/// A `mailto:` member's address.
fn mailto(member: &str) -> Option<&str> {
    member
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map(|_| member[7..].trim())
}

/// The addresses of a group's `members` (by `mailto:` address, or the UID
/// of a contact among `contacts`), each once, in order.
pub(super) fn member_addresses(members: &[String], contacts: &[Card]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in members {
        let address = match mailto(m) {
            Some(a) => Some(a.to_owned()),
            None => contacts
                .iter()
                .find(|c| !c.group && c.uid == *m)
                .and_then(|c| c.emails.first().cloned()),
        };
        if let Some(a) = address.filter(|a| !a.is_empty())
            && !out.iter().any(|o| o.eq_ignore_ascii_case(&a))
        {
            out.push(a);
        }
    }
    out
}

impl Backend {
    /// The addresses list `card` is to hold.
    pub(super) fn tuta_list_addresses(&self, card: &Card) -> Vec<String> {
        // Contacts are read only where a member is one.
        if card.members.iter().all(|m| mailto(m).is_some()) {
            return member_addresses(&card.members, &[]);
        }
        member_addresses(&card.members, &self.contacts())
    }
}

#[cfg(test)]
#[path = "tuta_lists_tests.rs"]
mod tests;
