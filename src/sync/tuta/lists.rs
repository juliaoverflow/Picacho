//! Tuta's contact lists (§14.3): groups of the user's own or shared with
//! them, each a name (its group info) and a list of email addresses, kept
//! here as group cards whose members are `mailto:` addresses. Tuta's
//! entries are addresses, not contacts: a list may hold people who aren't
//! in the address book.
//!
//! A list shared with the user to read only can't be changed; deleting
//! one shared with them leaves it (their membership goes), as Tuta's apps
//! do. Their own is deleted with `contactlistgroupservice`.
use super::calendars::{MAX_NAME, shown_text};
use super::{Explained, Session, ShareCapability, TutaError, block_on, capability_of, digest};
use crate::sync::carddav::Card;
use anyhow::{Context, Result, ensure};
use safe_email_bridge::contacts::lists::{ContactListClient, ContactListEntry};
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::keys::{GroupType, Membership};

/// Where a contact list is kept here: `tuta-list:<group>`.
pub const LIST_HREF: &str = "tuta-list:";
/// The most entries a list keeps (read, or saved from here).
pub const MAX_ENTRIES: usize = 5000;
/// The most lists read.
pub const MAX_LISTS: usize = 200;
/// A contact list entry ({M}#1325) and its address.
const ENTRY_TYPE: u64 = 1325;
const ENTRY_ADDRESS: u64 = 1332;
/// The longest address (RFC 5321 §4.5.3.1.3's path, less its brackets).
const MAX_ADDRESS: usize = 254;

/// The group of a list's `href`, where it is one.
pub fn list_group(href: &str) -> Option<&str> {
    href.strip_prefix(LIST_HREF).filter(|g| {
        !g.is_empty()
            && g.len() <= 64
            && g.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}

/// A list as the address book keeps it.
pub fn list_card(group: &str, name: &str, addresses: &[String]) -> Card {
    let members: Vec<String> = addresses.iter().map(|a| format!("mailto:{a}")).collect();
    Card {
        uid: format!("tuta-list-{group}"),
        name: name.to_owned(),
        group: true,
        etag: digest(&format!("{name}\n{}", addresses.join("\n"))),
        members,
        href: format!("{LIST_HREF}{group}"),
        ..Default::default()
    }
}

/// An address as a list keeps it: trimmed, without a `mailto:`, one `@`
/// with something either side, no spaces or control characters, at most
/// `MAX_ADDRESS` bytes.
pub fn clean_address(text: &str) -> Option<String> {
    let a = text.trim();
    let a = a
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map_or(a, |_| &a[7..])
        .trim();
    let (local, domain) = a.split_once('@')?;
    let fine = !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && a.len() <= MAX_ADDRESS
        && !a
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | ','));
    fine.then(|| a.to_owned())
}

/// The addresses a list is to hold: each cleaned, once (ignoring case),
/// in the order given. One that isn't an address is refused.
pub fn wanted_addresses(addresses: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for a in addresses.iter().filter(|a| !a.trim().is_empty()) {
        let clean = clean_address(a).with_context(|| {
            t!(
                "sync-tuta-list-not-an-address",
                address = shown_text(a, MAX_ADDRESS)
            )
        })?;
        if !out.iter().any(|o| o.eq_ignore_ascii_case(&clean)) {
            out.push(clean);
        }
    }
    ensure!(
        out.len() <= MAX_ENTRIES,
        t!("sync-tuta-list-too-long", most = MAX_ENTRIES)
    );
    Ok(out)
}

/// What changes a list's entries (`existing`: id and address) into
/// `wanted`: the entries to remove (and those kept twice), and the
/// addresses to add. Addresses are compared ignoring case.
pub fn entry_changes(
    existing: &[(IdTuple, String)],
    wanted: &[String],
) -> (Vec<IdTuple>, Vec<String>) {
    let mut kept: Vec<&str> = Vec::new();
    let mut remove = Vec::new();
    for (id, address) in existing {
        let still = wanted.iter().any(|w| w.eq_ignore_ascii_case(address));
        if still && !kept.iter().any(|k| k.eq_ignore_ascii_case(address)) {
            kept.push(address);
        } else {
            remove.push(id.clone());
        }
    }
    let add = wanted
        .iter()
        .filter(|w| !kept.iter().any(|k| k.eq_ignore_ascii_case(w)))
        .cloned()
        .collect();
    (remove, add)
}

/// Whether a membership lets the user change the group: their own, or
/// shared with them to change.
pub(super) fn writable(m: &Membership) -> bool {
    m.capability.map(|c| capability_of(Some(c))) != Some(ShareCapability::Read)
}

impl Session {
    fn list_client(&self) -> ContactListClient<'_> {
        ContactListClient::new(&self.ctx.entities)
    }
    /// The first `MAX_ENTRIES` entries of list `group`; one that doesn't
    /// decrypt whole fails the read, so saving never takes it for gone.
    fn list_entries(&self, group: &str) -> Result<Vec<ContactListEntry>> {
        let client = self.list_client();
        block_on(async {
            let list = client.entries_list(group).await?;
            let model = self
                .ctx
                .entities
                .models()
                .require(&super::mail_namespace(), ENTRY_TYPE)?
                .clone();
            let mut out = Vec::new();
            for (wire, d) in
                super::paged::read_up_to(&self.ctx.entities, &model, &list, MAX_ENTRIES).await?
            {
                if d.has_errors() {
                    return Err(TutaError::Crypto(format!(
                        "contact list entry: {}",
                        d.errors.join("; ")
                    )));
                }
                let id = wire
                    .id_tuple(&model)
                    .ok_or_else(|| TutaError::Malformed("entry without ID".into()))?;
                out.push(ContactListEntry {
                    id,
                    address: d.entity.string(ENTRY_ADDRESS),
                    wire,
                });
            }
            Ok(out)
        })
        .explained()
    }
    /// Adds `addresses` to list `group`, a hundred a request.
    fn add_entries(&self, group: &str, addresses: &[String]) -> Result<()> {
        if addresses.is_empty() {
            return Ok(());
        }
        let client = self.list_client();
        block_on(async {
            let list = client.entries_list(group).await?;
            let model = self
                .ctx
                .entities
                .models()
                .require(&super::mail_namespace(), ENTRY_TYPE)?
                .clone();
            let plain = addresses
                .iter()
                .map(|a| safe_email_bridge::entity::Entity::new().with(ENTRY_ADDRESS, a.as_str()))
                .collect();
            super::paged::create_all(&self.ctx.entities, &model, &list, group, plain)
                .await
                .map(drop)
        })
        .explained()
    }
    /// The user's groups of `kind`, each with its name (its group info's;
    /// empty where it can't be read), at most `most`.
    pub(super) fn named_groups(
        &self,
        kind: GroupType,
        most: usize,
    ) -> Result<Vec<(Membership, String)>> {
        let keys = self.ctx.entities.keys();
        block_on(keys.refresh_memberships()).explained()?;
        let model = self
            .ctx
            .entities
            .models()
            .require("sys", 14)
            .explained()?
            .clone();
        Ok(keys
            .memberships()
            .into_iter()
            .filter(|m| m.group_type == Some(kind))
            .take(most)
            .map(|m| {
                let name = self.group_name(&model, &m);
                (m, name)
            })
            .collect())
    }
    fn group_name(&self, model: &safe_email_bridge::model::TypeModel, m: &Membership) -> String {
        match &m.group_info {
            Some(gi) => block_on(
                self.ctx
                    .entities
                    .load(model, Some(&gi.list_id), &gi.element_id),
            )
            .map(|d| shown_text(&d.entity.string(21), MAX_NAME))
            .unwrap_or_default(),
            None => String::new(),
        }
    }
    /// The membership of group `group`, read again where it isn't known.
    pub(super) fn membership_of(&self, group: &str) -> Result<Option<Membership>> {
        let keys = self.ctx.entities.keys();
        if let Some(m) = keys.membership(group) {
            return Ok(Some(m));
        }
        block_on(keys.refresh_memberships()).explained()?;
        Ok(keys.membership(group))
    }
    /// Renames a group of the user's: its group info's name.
    pub(super) fn rename_group(&self, m: &Membership, name: &str) -> Result<()> {
        let info = m
            .group_info
            .clone()
            .with_context(|| t!("sync-tuta-list-gone"))?;
        block_on(async {
            let entities = &self.ctx.entities;
            let model = entities.models().require("sys", 14)?.clone();
            let wire = entities
                .rest()
                .load(&model, Some(&info.list_id), &info.element_id)
                .await?;
            let mut changed = entities.decrypt(&model, &wire).await?.entity;
            changed.set_str(21, name);
            entities.update(&model, &wire, &changed).await
        })
        .explained()
    }
    /// Leaves group `group`, shared with the user: their membership goes.
    pub(super) fn leave_group(&self, group: &str) -> Result<()> {
        let me = self.ctx.entities.keys().user_id().to_owned();
        block_on(async {
            safe_email_bridge::groups::GroupClient::new(&self.ctx.entities)
                .remove_member(&me, group)
                .await?;
            self.ctx
                .entities
                .keys()
                .refresh_memberships()
                .await
                .map(|_| ())
        })
        .explained()
    }
    /// The contact lists the user may share, (group, name): their own, and
    /// those shared with them with the invite capability. Tuta shares
    /// these, not the address book itself.
    pub fn shareable_lists(&self) -> Result<Vec<(String, String)>> {
        Ok(self
            .named_groups(GroupType::ContactList, MAX_LISTS)?
            .into_iter()
            .filter(|(m, _)| shares(m))
            .map(|(m, name)| (m.group, name))
            .collect())
    }
    /// The user's contact lists, as group cards.
    pub fn contact_lists(&self) -> Result<Vec<Card>> {
        let mut out = Vec::new();
        for (m, name) in self.named_groups(GroupType::ContactList, MAX_LISTS)? {
            let entries = self.list_entries(&m.group)?;
            let addresses: Vec<String> = entries
                .iter()
                .filter_map(|e| clean_address(&e.address))
                .take(MAX_ENTRIES)
                .collect();
            out.push(list_card(&m.group, &name, &addresses));
        }
        Ok(out)
    }
    /// Saves a list: named as `card` is, holding `addresses`. A card that
    /// isn't one of Tuta's lists yet makes a new one. Returns it as saved.
    pub fn save_contact_list(&self, card: &Card, addresses: &[String]) -> Result<Card> {
        let name = shown_text(&card.name, MAX_NAME);
        ensure!(!name.is_empty(), t!("sync-tuta-list-name-it"));
        let wanted = wanted_addresses(addresses)?;
        let client = self.list_client();
        let group = match list_group(&card.href) {
            None => {
                let group = block_on(client.create(&name)).explained()?;
                self.add_entries(&group, &wanted)?;
                group
            }
            Some(group) => {
                let m = self
                    .membership_of(group)?
                    .with_context(|| t!("sync-tuta-list-gone"))?;
                ensure!(writable(&m), t!("sync-tuta-list-read-only"));
                let model = self
                    .ctx
                    .entities
                    .models()
                    .require("sys", 14)
                    .explained()?
                    .clone();
                if self.group_name(&model, &m) != name {
                    self.rename_group(&m, &name)?;
                }
                let entries = self.list_entries(group)?;
                let existing: Vec<(IdTuple, String)> =
                    entries.into_iter().map(|e| (e.id, e.address)).collect();
                let (remove, add) = entry_changes(&existing, &wanted);
                if !remove.is_empty() {
                    block_on(client.remove(&remove)).explained()?;
                }
                self.add_entries(group, &add)?;
                group.to_owned()
            }
        };
        Ok(list_card(&group, &name, &wanted))
    }
    /// Renames list `group`, one the user may change: its group info's
    /// name, as other members see it.
    pub fn rename_contact_list(&self, group: &str, name: &str) -> Result<()> {
        let name = shown_text(name, MAX_NAME);
        ensure!(!name.is_empty(), t!("sync-tuta-list-name-it"));
        let m = self
            .membership_of(group)?
            .with_context(|| t!("sync-tuta-list-gone"))?;
        ensure!(writable(&m), t!("sync-tuta-list-read-only"));
        self.rename_group(&m, &name)
    }
    /// Deletes a list of the user's, or leaves one shared with them.
    pub fn delete_contact_list(&self, card: &Card) -> Result<()> {
        let Some(group) = list_group(&card.href) else {
            return Ok(());
        };
        let Some(m) = self.membership_of(group)? else {
            return Ok(());
        };
        if m.capability.is_some() {
            return self.leave_group(group);
        }
        match block_on(self.list_client().delete(group)) {
            Err(e) if matches!(e.status(), Some(404 | 410)) => Ok(()),
            other => other.explained(),
        }
    }
}

/// Whether the user may share the list `m` is the membership of: their
/// own, or shared with them with the invite capability.
pub fn shares(m: &Membership) -> bool {
    m.capability
        .is_none_or(|c| capability_of(Some(c)) == ShareCapability::Invite)
}

#[cfg(test)]
#[path = "lists_tests.rs"]
mod tests;
