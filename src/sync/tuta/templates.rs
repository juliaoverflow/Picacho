//! Tuta's email templates and knowledge base (§16.1): template groups (the
//! user's own, or shared with them), each holding templates (a title, a
//! shortcut tag, and a text a language, which may be HTML) and knowledge
//! base entries (a title, a description in rich text, keywords).
//!
//! Everything read is bounded (`MAX_*`), titles and tags kept without
//! control or direction-changing characters. A group shared with the user
//! to read only can't be changed here; deleting one shared with them
//! leaves it, as Tuta's apps do.
use super::calendars::shown_text;
use super::lists::writable;
use super::{Explained, Session, block_on, mail_key, parse_key};
use anyhow::{Context, Result, ensure};
use safe_email_bridge::entity::Entity;
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::keys::GroupType;
use safe_email_bridge::model::TypeModel;
use safe_email_bridge::templates::{EmailTemplate, KnowledgeBaseEntry, TemplateClient};
use std::sync::Arc;

/// The most template groups read.
pub const MAX_GROUPS: usize = 20;
/// The most templates, and knowledge base entries, read from a group.
pub const MAX_ITEMS: usize = 500;
/// The longest title, tag and keyword kept.
pub const MAX_TITLE: usize = 256;
pub const MAX_TAG: usize = 64;
/// The longest template text (a language's) or description kept; longer
/// ones are refused when saved, and left out when read.
pub const MAX_TEXT: usize = 64 * 1024;
/// The most languages a template keeps, and keywords an entry.
pub const MAX_LANGUAGES: usize = 30;
pub const MAX_KEYWORDS: usize = 50;
/// The most text read from every group together (titles, texts and
/// descriptions); what's past it is left out.
pub const MAX_TOTAL: usize = 8 * 1024 * 1024;

/// A template, as read.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Template {
    /// Its id at Tuta (`list/element`).
    pub id: String,
    pub title: String,
    pub tag: String,
    /// `(language code, text)`; the text may be HTML.
    pub contents: Vec<(String, String)>,
}

/// A knowledge base entry, as read.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Entry {
    pub id: String,
    pub title: String,
    /// Rich text (HTML).
    pub description: String,
    pub keywords: Vec<String>,
}

/// A template group with what it holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Group {
    pub group: String,
    pub name: String,
    /// The user may change what it holds.
    pub writable: bool,
    /// The user's own (not one shared with them).
    pub owned: bool,
    /// The user may share it: their own, or shared with them to share on.
    pub shares: bool,
    pub templates: Vec<Template>,
    pub entries: Vec<Entry>,
}

/// A language code as templates keep it: letters, digits, `-` and `_`,
/// 1 to 16 of them, lowercase.
pub fn language(code: &str) -> Option<String> {
    let code = code.trim();
    (!code.is_empty()
        && code.len() <= 16
        && code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
    .then(|| code.to_ascii_lowercase())
}

/// A template as written here, checked: a title, a tag without spaces, and
/// at least one language with text, each language once.
pub fn checked_template(
    title: &str,
    tag: &str,
    contents: &[(String, String)],
) -> Result<EmailTemplate> {
    let title = shown_text(title, MAX_TITLE + 1);
    ensure!(!title.is_empty(), t!("sync-tuta-template-name-it"));
    ensure!(title.len() <= MAX_TITLE, t!("sync-tuta-template-too-long"));
    let tag = shown_text(tag, MAX_TAG + 1);
    ensure!(
        tag.len() <= MAX_TAG && !tag.chars().any(char::is_whitespace),
        t!("sync-tuta-template-tag")
    );
    let mut out: Vec<(String, String)> = Vec::new();
    for (code, text) in contents {
        if text.trim().is_empty() {
            continue;
        }
        let code = language(code).with_context(|| t!("sync-tuta-template-language"))?;
        ensure!(text.len() <= MAX_TEXT, t!("sync-tuta-template-too-long"));
        ensure!(
            !out.iter().any(|(c, _)| *c == code),
            t!("sync-tuta-template-language")
        );
        out.push((code, text.clone()));
    }
    ensure!(!out.is_empty(), t!("sync-tuta-template-write-it"));
    ensure!(
        out.len() <= MAX_LANGUAGES,
        t!("sync-tuta-template-too-long")
    );
    Ok(EmailTemplate {
        title,
        tag,
        contents: out,
    })
}

/// A knowledge base entry as written here, checked: a title, a
/// description, and keywords (blank ones dropped, each once).
pub fn checked_entry(
    title: &str,
    description: &str,
    keywords: &[String],
) -> Result<KnowledgeBaseEntry> {
    let title = shown_text(title, MAX_TITLE + 1);
    ensure!(!title.is_empty(), t!("sync-tuta-template-name-it"));
    ensure!(title.len() <= MAX_TITLE, t!("sync-tuta-template-too-long"));
    ensure!(
        !description.trim().is_empty(),
        t!("sync-tuta-template-write-it")
    );
    ensure!(
        description.len() <= MAX_TEXT,
        t!("sync-tuta-template-too-long")
    );
    let mut words: Vec<String> = Vec::new();
    for k in keywords {
        let k = shown_text(k, MAX_TITLE + 1);
        ensure!(k.len() <= MAX_TITLE, t!("sync-tuta-template-too-long"));
        if !k.is_empty() && !words.iter().any(|w| w.eq_ignore_ascii_case(&k)) {
            words.push(k);
        }
    }
    ensure!(
        words.len() <= MAX_KEYWORDS,
        t!("sync-tuta-template-too-long")
    );
    Ok(KnowledgeBaseEntry {
        title,
        description: description.to_owned(),
        keywords: words,
    })
}

/// A template as read, within the bounds; `None` past `budget` (the text
/// still allowed, lessened by what's kept).
fn read_template(
    id: &safe_email_bridge::ids::IdTuple,
    t: &EmailTemplate,
    budget: &mut usize,
) -> Option<Template> {
    let contents: Vec<(String, String)> = t
        .contents
        .iter()
        .filter(|(_, text)| text.len() <= MAX_TEXT)
        .filter_map(|(code, text)| Some((language(code)?, text.clone())))
        .take(MAX_LANGUAGES)
        .collect();
    let out = Template {
        id: mail_key(id),
        title: shown_text(&t.title, MAX_TITLE),
        tag: shown_text(&t.tag, MAX_TAG),
        contents,
    };
    let size = out.title.len()
        + out.tag.len()
        + out
            .contents
            .iter()
            .map(|(c, t)| c.len() + t.len())
            .sum::<usize>();
    *budget = budget.checked_sub(size)?;
    Some(out)
}

fn read_entry(
    id: &safe_email_bridge::ids::IdTuple,
    e: &KnowledgeBaseEntry,
    budget: &mut usize,
) -> Option<Entry> {
    let out = Entry {
        id: mail_key(id),
        title: shown_text(&e.title, MAX_TITLE),
        description: if e.description.len() <= MAX_TEXT {
            e.description.clone()
        } else {
            String::new()
        },
        keywords: e
            .keywords
            .iter()
            .map(|k| shown_text(k, MAX_TITLE))
            .filter(|k| !k.is_empty())
            .take(MAX_KEYWORDS)
            .collect(),
    };
    let size = out.title.len()
        + out.description.len()
        + out.keywords.iter().map(String::len).sum::<usize>();
    *budget = budget.checked_sub(size)?;
    Some(out)
}

/// What a template group's root ({M}#1181) lists, and the templates
/// ({M}#1158) and knowledge base entries ({M}#1171) with their parts.
const ROOT: u64 = 1181;
const ROOT_TEMPLATES: u64 = 1188;
const ROOT_ENTRIES: u64 = 1189;
const TEMPLATE: u64 = 1158;
const T_TITLE: u64 = 1165;
const T_TAG: u64 = 1166;
const T_CONTENTS: u64 = 1167;
const C_LANGUAGE: u64 = 1157;
const C_TEXT: u64 = 1156;
const ENTRY: u64 = 1171;
const E_TITLE: u64 = 1178;
const E_DESCRIPTION: u64 = 1179;
const E_KEYWORDS: u64 = 1180;
const K_KEYWORD: u64 = 1170;

/// A template as decrypted, at most `MAX_LANGUAGES` + 1 languages read
/// (one past, so too many is seen).
pub(super) fn template_of(e: &Entity) -> EmailTemplate {
    EmailTemplate {
        title: e.string(T_TITLE),
        tag: e.string(T_TAG),
        contents: e
            .aggregates(T_CONTENTS)
            .iter()
            .take(MAX_LANGUAGES + 1)
            .map(|c| (c.string(C_LANGUAGE), c.string(C_TEXT)))
            .collect(),
    }
}

pub(super) fn entry_of(e: &Entity) -> KnowledgeBaseEntry {
    KnowledgeBaseEntry {
        title: e.string(E_TITLE),
        description: e.string(E_DESCRIPTION),
        keywords: e
            .aggregates(E_KEYWORDS)
            .iter()
            .take(MAX_KEYWORDS + 1)
            .map(|k| k.string(K_KEYWORD))
            .collect(),
    }
}

/// Which of a group's lists an id is in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Template,
    Entry,
}

impl Session {
    fn template_client(&self) -> TemplateClient<'_> {
        TemplateClient::new(&self.ctx.entities)
    }
    fn mail_model(&self, type_id: u64) -> Result<Arc<TypeModel>> {
        Ok(self
            .ctx
            .entities
            .models()
            .require(&super::mail_namespace(), type_id)
            .explained()?
            .clone())
    }
    /// Group `group`'s lists of templates and of knowledge base entries.
    fn template_lists(&self, group: &str) -> Result<(String, String)> {
        let model = self.mail_model(ROOT)?;
        let root = block_on(self.ctx.entities.rest().load_root(group, &model)).explained()?;
        Ok((
            root.single_ref(ROOT_TEMPLATES)
                .with_context(|| t!("sync-tuta-template-group-gone"))?,
            root.single_ref(ROOT_ENTRIES)
                .with_context(|| t!("sync-tuta-template-group-gone"))?,
        ))
    }
    /// A template group of the user's they may change.
    fn writable_template_group(&self, group: &str) -> Result<()> {
        let m = self
            .membership_of(group)?
            .with_context(|| t!("sync-tuta-template-group-gone"))?;
        ensure!(
            m.group_type == Some(GroupType::Template),
            t!("sync-tuta-template-group-gone")
        );
        ensure!(writable(&m), t!("sync-tuta-template-read-only"));
        Ok(())
    }
    /// Template or entry `id` of group `group`, one the user may change: an
    /// id of another group's is refused.
    fn item_in(&self, group: &str, kind: Kind, id: &str) -> Result<IdTuple> {
        self.writable_template_group(group)?;
        let key = parse_key(id).with_context(|| t!("sync-tuta-template-gone"))?;
        let (templates, entries) = self.template_lists(group)?;
        let list = if kind == Kind::Template {
            templates
        } else {
            entries
        };
        ensure!(key.list_id == list, t!("sync-tuta-template-gone"));
        Ok(key)
    }
    /// The first `MAX_ITEMS` of list `list` that decrypt whole, parsed.
    fn read_items<T>(
        &self,
        type_id: u64,
        list: &str,
        parse: fn(&Entity) -> T,
    ) -> Result<Vec<(IdTuple, T)>> {
        let model = self.mail_model(type_id)?;
        let read = block_on(super::paged::read_up_to(
            &self.ctx.entities,
            &model,
            list,
            MAX_ITEMS,
        ))
        .explained()?;
        Ok(read
            .into_iter()
            .filter(|(_, d)| !d.has_errors())
            .filter_map(|(wire, d)| Some((wire.id_tuple(&model)?, parse(&d.entity))))
            .collect())
    }
    /// The user's template groups, with their templates and knowledge
    /// base entries.
    pub fn template_groups(&self) -> Result<Vec<Group>> {
        let mut budget = MAX_TOTAL;
        let mut out = Vec::new();
        for (m, name) in self.named_groups(GroupType::Template, MAX_GROUPS)? {
            let (templates_list, entries_list) = self.template_lists(&m.group)?;
            let templates = self
                .read_items(TEMPLATE, &templates_list, template_of)?
                .iter()
                .map_while(|(id, t)| read_template(id, t, &mut budget))
                .collect();
            let entries = self
                .read_items(ENTRY, &entries_list, entry_of)?
                .iter()
                .map_while(|(id, e)| read_entry(id, e, &mut budget))
                .collect();
            out.push(Group {
                writable: writable(&m),
                owned: m.capability.is_none(),
                shares: super::lists::shares(&m),
                group: m.group,
                name,
                templates,
                entries,
            });
        }
        Ok(out)
    }
    /// Checks the user may share template group `group`: their own, or
    /// shared with them to share on.
    pub fn check_template_sharing(&self, group: &str) -> Result<()> {
        let m = self
            .membership_of(group)?
            .with_context(|| t!("sync-tuta-template-group-gone"))?;
        ensure!(
            m.group_type == Some(GroupType::Template),
            t!("sync-tuta-template-group-gone")
        );
        ensure!(
            super::lists::shares(&m),
            t!("sync-tuta-template-not-yours-to-share")
        );
        Ok(())
    }
    /// Makes a template group named `name`; returns its group.
    pub fn create_template_group(&self, name: &str) -> Result<String> {
        let name = shown_text(name, MAX_TITLE);
        ensure!(!name.is_empty(), t!("sync-tuta-template-name-it"));
        block_on(self.template_client().create_group(&name)).explained()
    }
    /// Renames a template group of the user's own.
    pub fn rename_template_group(&self, group: &str, name: &str) -> Result<()> {
        let name = shown_text(name, MAX_TITLE);
        ensure!(!name.is_empty(), t!("sync-tuta-template-name-it"));
        let m = self
            .membership_of(group)?
            .with_context(|| t!("sync-tuta-template-group-gone"))?;
        ensure!(m.capability.is_none(), t!("sync-tuta-template-read-only"));
        self.rename_group(&m, &name)
    }
    /// Deletes a template group of the user's, or leaves one shared with them.
    pub fn delete_template_group(&self, group: &str) -> Result<()> {
        let Some(m) = self.membership_of(group)? else {
            return Ok(());
        };
        ensure!(
            m.group_type == Some(GroupType::Template),
            t!("sync-tuta-template-group-gone")
        );
        if m.capability.is_some() {
            return self.leave_group(group);
        }
        block_on(self.template_client().delete_group(group)).explained()
    }
    /// Writes `plain`'s values over item `key` (read alone by its id),
    /// keeping what Picacho doesn't know of it.
    fn update_item(&self, type_id: u64, key: &IdTuple, plain: Entity) -> Result<()> {
        let model = self.mail_model(type_id)?;
        block_on(async {
            let entities = &self.ctx.entities;
            let wire = entities
                .rest()
                .load(&model, Some(&key.list_id), &key.element_id)
                .await?;
            let mut e = entities.decrypt(&model, &wire).await?.entity;
            for (k, v) in plain.0 {
                e.0.insert(k, v);
            }
            entities.update(&model, &wire, &e).await
        })
        .map_err(|e| {
            if matches!(e.status(), Some(404 | 410)) {
                anyhow::anyhow!(t!("sync-tuta-template-gone"))
            } else {
                super::explain(e)
            }
        })
    }
    /// Saves a template in group `group`: in place of template `id` where
    /// given, else as a new one. Returns its id.
    pub fn save_template(
        &self,
        group: &str,
        id: Option<&str>,
        template: &EmailTemplate,
    ) -> Result<String> {
        match id {
            None => {
                self.writable_template_group(group)?;
                Ok(mail_key(
                    &block_on(self.template_client().create_template(group, template))
                        .explained()?,
                ))
            }
            Some(id) => {
                let key = self.item_in(group, Kind::Template, id)?;
                let mut plain = Entity::new()
                    .with(T_TITLE, template.title.clone())
                    .with(T_TAG, template.tag.clone());
                plain.set_aggregates(
                    T_CONTENTS,
                    template
                        .contents
                        .iter()
                        .map(|(lang, text)| {
                            Entity::new()
                                .with(C_LANGUAGE, lang.clone())
                                .with(C_TEXT, text.clone())
                        })
                        .collect(),
                );
                self.update_item(TEMPLATE, &key, plain)?;
                Ok(id.to_owned())
            }
        }
    }
    pub fn delete_template(&self, group: &str, id: &str) -> Result<()> {
        let key = self.item_in(group, Kind::Template, id)?;
        match block_on(self.template_client().delete_template(&key)) {
            Err(e) if matches!(e.status(), Some(404 | 410)) => Ok(()),
            other => other.explained(),
        }
    }
    /// Saves a knowledge base entry in group `group`: in place of entry
    /// `id` where given, else as a new one. Returns its id.
    pub fn save_entry(
        &self,
        group: &str,
        id: Option<&str>,
        entry: &KnowledgeBaseEntry,
    ) -> Result<String> {
        match id {
            None => {
                self.writable_template_group(group)?;
                Ok(mail_key(
                    &block_on(self.template_client().create_entry(group, entry)).explained()?,
                ))
            }
            Some(id) => {
                let key = self.item_in(group, Kind::Entry, id)?;
                let mut plain = Entity::new()
                    .with(E_TITLE, entry.title.clone())
                    .with(E_DESCRIPTION, entry.description.clone());
                plain.set_aggregates(
                    E_KEYWORDS,
                    entry
                        .keywords
                        .iter()
                        .map(|k| Entity::new().with(K_KEYWORD, k.clone()))
                        .collect(),
                );
                self.update_item(ENTRY, &key, plain)?;
                Ok(id.to_owned())
            }
        }
    }
    pub fn delete_entry(&self, group: &str, id: &str) -> Result<()> {
        let key = self.item_in(group, Kind::Entry, id)?;
        match block_on(self.template_client().delete_entry(&key)) {
            Err(e) if matches!(e.status(), Some(404 | 410)) => Ok(()),
            other => other.explained(),
        }
    }
}

#[cfg(test)]
#[path = "templates_tests.rs"]
mod tests;
