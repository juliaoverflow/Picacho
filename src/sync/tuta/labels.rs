//! Labels and folders changed in place (§11.2):
//!
//! - A label's name and colour go through `managelabelservice` with a label
//!   transfer aggregate that reuses the label's key material
//!   (`MailClient::update_label`); Tuta's apps keep a colour as `#rrggbb`.
//! - A folder moves under another of its mailbox, or to the mailbox's top,
//!   through `mailfolderservice` PUT (`MailClient::move_folder`); the
//!   folders inside it go with it and its mail stays in it.
use super::{Explained, MAIL_SET_TYPE, Session, block_on, mail_namespace};
use anyhow::{Context, Result, anyhow, ensure};
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::mail::{MailSet, MailSetKind};

/// The longest label name written, in characters.
pub const MAX_LABEL_NAME: usize = 256;
/// Bounds the walk up a folder's parents: sets that loop can't keep it going.
const MAX_DEPTH: usize = 32;

/// One of the account's labels, as Settings shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub id: IdTuple,
    /// Its name as the folder list shows it (inside a shared mailbox's
    /// folder for that mailbox's labels).
    pub path: String,
    /// Its colour as `0xrrggbb`, where it has one.
    pub color: Option<u32>,
}

/// A colour as Tuta keeps it (`#rrggbb`, any case, the `#` optional).
pub fn parse_color(text: &str) -> Option<u32> {
    let hex = text.trim();
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

/// A colour as Tuta's apps write it.
pub fn color_text(color: u32) -> String {
    format!("#{:06x}", color & 0x00ff_ffff)
}

/// A label name as it can be written: one line, trimmed, not empty, without
/// the `/` the folder list puts between levels, bounded.
pub fn label_name(input: &str) -> Result<String> {
    let name: String = input
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let name = name.trim();
    ensure!(
        !name.is_empty() && !name.contains('/'),
        t!("sync-tuta-label-name")
    );
    ensure!(
        name.chars().count() <= MAX_LABEL_NAME,
        t!("sync-tuta-name-too-long")
    );
    Ok(name.to_owned())
}

/// Whether `candidate` is `folder` or inside it, going up `candidate`'s
/// parents among `sets` (by element id).
pub(crate) fn inside_or_same(
    sets: &std::collections::HashMap<String, MailSet>,
    folder: &IdTuple,
    candidate: &IdTuple,
) -> bool {
    let mut at = Some(candidate.clone());
    for _ in 0..MAX_DEPTH {
        let Some(id) = at else {
            return false;
        };
        if id.element_id == folder.element_id {
            return true;
        }
        at = sets.get(&id.element_id).and_then(|s| s.parent.clone());
    }
    // Deeper than any real tree: taken as inside, so it isn't moved.
    true
}

impl Session {
    /// The labels of the account's mailbox and its shared mailboxes, with
    /// their colours, as last read.
    pub fn labels(&self) -> Vec<Label> {
        self.folders()
            .into_iter()
            .filter(|f| !f.exclusive())
            .map(|f| {
                let color = self
                    .mailbox_with(&f.id.element_id)
                    .and_then(|m| m.set(&f.id.element_id))
                    .and_then(|s| s.color.as_deref().and_then(parse_color));
                Label {
                    id: f.id,
                    path: f.path,
                    color,
                }
            })
            .collect()
    }

    /// Changes a label's name, its colour (`Some(None)`: none), or both,
    /// keeping what isn't changed as Tuta has it now.
    pub fn update_label(
        &self,
        label: &IdTuple,
        name: Option<&str>,
        color: Option<Option<u32>>,
    ) -> Result<()> {
        let name = name.map(label_name).transpose()?;
        let set = self.set(label)?;
        ensure!(
            set.kind == Some(MailSetKind::Label),
            t!("sync-tuta-not-a-label")
        );
        block_on(async {
            let client = self.ctx.mail();
            let model = client
                .entities
                .models()
                .require(&mail_namespace(), MAIL_SET_TYPE)?
                .clone();
            let wire = client
                .entities
                .rest()
                .load(&model, Some(&label.list_id), &label.element_id)
                .await?;
            let now = MailSet::from_entity(&client.entities.decrypt(&model, &wire).await?.entity)?;
            let name = name.unwrap_or(now.name);
            let color = match color {
                Some(c) => c.map(color_text),
                None => now.color,
            };
            client.update_label(&wire, &name, color.as_deref()).await
        })
        .explained()
    }

    /// Moves one of the account's folders inside another of the same
    /// mailbox, or (`None`) to that mailbox's top. Tuta's own folders, and
    /// a shared mailbox's, stay where they are.
    pub fn move_folder(&self, folder: &IdTuple, parent: Option<&IdTuple>) -> Result<()> {
        let mailbox = self
            .mailbox_with(&folder.element_id)
            .with_context(|| t!("sync-tuta-that-folder-no-longer-exists"))?;
        let sets = mailbox.sets();
        let moved = sets
            .get(&folder.element_id)
            .with_context(|| t!("sync-tuta-that-folder-no-longer-exists"))?;
        ensure!(
            moved.kind == Some(MailSetKind::Custom),
            t!("sync-tuta-shared-folder-fixed")
        );
        if let Some(p) = parent {
            let target = sets
                .get(&p.element_id)
                .ok_or_else(|| anyhow!(t!("sync-tuta-other-mailbox")))?;
            ensure!(
                target.kind == Some(MailSetKind::Custom),
                t!("sync-tuta-folder-holds-no-folders")
            );
            ensure!(
                !inside_or_same(&sets, folder, p),
                t!("manage-jmap-a-folder-cant-go-inside-itself")
            );
        }
        if moved.parent.as_ref().map(|p| &p.element_id) == parent.map(|p| &p.element_id) {
            return Ok(());
        }
        block_on(self.ctx.mail().move_folder(folder, parent)).explained()
    }
}

#[cfg(test)]
#[path = "labels_tests.rs"]
mod tests;
