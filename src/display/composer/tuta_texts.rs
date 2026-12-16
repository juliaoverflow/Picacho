//! The sending account's Tuta templates and knowledge base entries
//! (`manage::tuta_templates`), offered in the templates menu and the "/"
//! menu beside Picacho's own: a template in the language shown (else
//! English, else its first), an entry's description, each put where the
//! caret is: formatted as Markdown in a formatted message, as plain text
//! in a plain one.
use super::*;
use crate::manage::backend::tuta_templates::{Kept, text_in};

/// A Tuta template or knowledge base entry as the composer offers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::display::ui) struct TutaText {
    pub label: String,
    /// What the menus say beside it: its shortcut or keywords.
    pub detail: String,
    /// More words the "/" menu finds it by.
    pub words: String,
    /// Its text as Tuta keeps it (HTML).
    pub html: String,
    /// A knowledge base entry rather than a template.
    pub entry: bool,
}

/// The texts made, with what they were made from: what's kept and the
/// language shown.
pub(in crate::display::ui) type Made = (Arc<Kept>, &'static str, Rc<Vec<TutaText>>);

/// The templates, then the entries, of what's kept: in `language`, those
/// without text left out.
pub(in crate::display::ui) fn tuta_texts(kept: &Kept, language: &str) -> Vec<TutaText> {
    let mut out = Vec::new();
    for g in &kept.groups {
        for t in &g.templates {
            let Some(text) = text_in(t, language).filter(|t| !t.trim().is_empty()) else {
                continue;
            };
            out.push(TutaText {
                label: t.title.clone(),
                detail: if t.tag.is_empty() {
                    g.name.clone()
                } else {
                    format!("#{}", t.tag)
                },
                words: format!("template tuta {} {}", t.tag, g.name),
                html: text.to_owned(),
                entry: false,
            });
        }
    }
    for g in &kept.groups {
        for e in g
            .entries
            .iter()
            .filter(|e| !e.description.trim().is_empty())
        {
            out.push(TutaText {
                label: e.title.clone(),
                detail: e.keywords.join(", "),
                words: format!("knowledge {} {}", e.keywords.join(" "), g.name),
                html: e.description.clone(),
                entry: true,
            });
        }
    }
    out
}

impl Composer {
    /// The sending account's Tuta templates and entries, made again only
    /// when what's kept or the language changed (the menus ask as they
    /// draw).
    pub(in crate::display::ui) fn tuta_texts(&self) -> Rc<Vec<TutaText>> {
        let kept = self.backend.tuta_templates(&self.draft.account);
        let language = crate::i18n::language();
        let mut made = self.tuta_texts.borrow_mut();
        if let Some((from, lang, texts)) = made.as_ref()
            && Arc::ptr_eq(from, &kept)
            && *lang == language
        {
            return texts.clone();
        }
        let texts = Rc::new(tuta_texts(&kept, language));
        *made = Some((kept, language, texts.clone()));
        texts
    }

    /// Puts Tuta template or entry `i` where the caret is, its placeholders
    /// filled in: formatted in a formatted message.
    pub(in crate::display::ui) fn insert_tuta_text(
        &mut self,
        i: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(t) = self.tuta_texts().get(i).cloned() else {
            return;
        };
        let values = self.placeholders(cx);
        let fill = |text: &str| crate::manage::composing::fill_placeholders(text, &values);
        if !self.draft.formatted && !self.editing_source() {
            let plain = crate::sync::mime::html_to_text(&t.html);
            return self.type_at_caret(&fill(plain.trim()), window, cx);
        }
        // Through Markdown, as snippets are: without scripts, styles or
        // remote pictures.
        let markdown = crate::display::ui::paste::html_to_markdown(&t.html)
            .unwrap_or_else(|| crate::sync::mime::html_to_text(&t.html));
        let text = fill(&markdown);
        if self.editing_source() {
            let html = rhtml::to_html(&rhtml::from_markdown(&text, ""));
            return self.type_at_caret(&html, window, cx);
        }
        self.preview = false;
        let fragment = rhtml::from_markdown(&text, "");
        self.rich.update(cx, |r, cx| {
            r.insert_doc(&fragment, Some(window), cx);
            r.focus(window, cx);
        });
    }
}

#[cfg(test)]
#[path = "tuta_texts_tests.rs"]
mod tests;
