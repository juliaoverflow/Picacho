//! Events' and tasks' notes: Calendar's event editor (and the note sent
//! with a proposed time), Tasks' editor and Calendar's own task editor.
//!
//! Each is a multi-line field that grows with its text, a few rows when
//! empty and scrolling once it's tall, rather than one line: a one-line
//! field showed only part of the notes and dropped the line breaks of
//! notes written elsewhere (a server's, another app's), so saving an event
//! or task joined its lines. Enter starts a new line; Tab moves on to the
//! next field (the field never indents), and Ctrl+Enter (⌘↩ on macOS)
//! saves, as the form's primary button does.
//!
//! What's typed is cleaned when saved (`clean_notes`): line breaks of any
//! kind become `\n`, control characters (which iCalendar's TEXT can't
//! carry) go, as do trailing blanks, and notes past `MOST_NOTES` are
//! refused rather than sent.
use super::*;
use gpui_component::input::Enter;

/// The rows a notes field shows when empty or short.
pub(super) const NOTES_ROWS: usize = 3;
/// The most rows it grows to before scrolling.
pub(super) const NOTES_MOST_ROWS: usize = 12;
/// The most notes saved, in bytes of UTF-8: far beyond anything typed, and
/// within what calendar and task servers accept.
pub(super) const MOST_NOTES: usize = 1024 * 1024;

/// A multi-line notes field, its placeholder worded again when the
/// language changes.
pub(super) fn notes_area(
    placeholder: &str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextareaState> {
    reworded_area(cx.new(|cx| {
        TextareaState::new(window, cx)
            // Growing, not a fixed height: an auto-growing field leaves Tab
            // to move focus rather than indenting.
            .auto_grow(NOTES_ROWS, NOTES_MOST_ROWS)
            .autocorrect(true)
            .placeholder(placeholder.to_owned())
    }))
}

/// Notes as saved: `\r\n`, `\r` and Unicode's line and paragraph
/// separators become `\n`; other control characters but tabs go (TEXT has
/// no place for them, and a lone `\r` would break an iCalendar line); and
/// trailing blanks go. `None` past `MOST_NOTES`, found without copying
/// more than that.
pub(super) fn clean_notes(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len().min(MOST_NOTES + 4));
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                chars.next_if_eq(&'\n');
                out.push('\n');
            }
            '\n' | '\u{2028}' | '\u{2029}' | '\u{85}' => out.push('\n'),
            '\t' => out.push('\t'),
            c if c.is_control() => {}
            c => out.push(c),
        }
        if out.len() > MOST_NOTES {
            return None;
        }
    }
    out.truncate(out.trim_end().len());
    Some(out)
}

impl MailApp {
    /// A notes field as an editor shows it (`id` its element's), saving
    /// with `submit` on Ctrl+Enter (⌘↩).
    pub(super) fn notes_field(
        &self,
        id: &'static str,
        label: &'static str,
        state: &Entity<TextareaState>,
        submit: Action,
        busy: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(id)
            .debug_selector(move || id.into())
            .w_full()
            // The field lets a secondary Enter through, unhandled.
            .on_action(cx.listener(move |this, a: &Enter, w, cx| {
                if a.secondary {
                    this.handle(submit.clone(), w, cx);
                } else {
                    cx.propagate();
                }
            }))
            .child(textarea_field(
                Textarea::new(state).aria_label(label),
                c,
                busy,
            ))
    }

    /// The text of a notes field, cleaned (`clean_notes`); `None` when too
    /// long.
    pub(super) fn notes_value(state: &Entity<TextareaState>, cx: &App) -> Option<String> {
        clean_notes(&state.read(cx).value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn notes_keep_their_lines_with_one_kind_of_line_break() {
        assert_eq!(
            clean_notes("Milk\r\nEggs\rBread\nTea\u{2028}Jam\u{2029}End").as_deref(),
            Some("Milk\nEggs\nBread\nTea\nJam\nEnd")
        );
        assert_eq!(clean_notes("a\r\n\r\nb").as_deref(), Some("a\n\nb"));
    }

    #[test]
    fn notes_lose_control_characters_and_trailing_blanks_but_keep_tabs() {
        assert_eq!(
            clean_notes("  1.\tCall\u{0}\u{7}\u{1b}[31m Bo\u{7f}\n\n \t\n").as_deref(),
            Some("  1.\tCall[31m Bo")
        );
        assert_eq!(clean_notes("").as_deref(), Some(""));
        assert_eq!(clean_notes("\n\r\n ").as_deref(), Some(""));
        // Not ASCII: kept whole.
        assert_eq!(clean_notes("Café 🎉\nنعم").as_deref(), Some("Café 🎉\nنعم"));
    }

    #[test]
    fn notes_past_the_limit_are_refused() {
        let most = "a".repeat(MOST_NOTES);
        assert_eq!(clean_notes(&most).map(|s| s.len()), Some(MOST_NOTES));
        assert!(clean_notes(&format!("{most}b")).is_none());
        // Line breaks counted as saved: `\r\n` is one byte.
        let halves = "a\r\n".repeat(MOST_NOTES / 2);
        assert_eq!(clean_notes(&halves).map(|s| s.len()), Some(MOST_NOTES - 1));
        // Multi-byte characters: by bytes, never split.
        assert!(clean_notes(&"é".repeat(MOST_NOTES / 2 + 1)).is_none());
    }

    #[test]
    fn cleaned_notes_escape_as_one_icalendar_line() {
        let notes = clean_notes("one\rtwo\r\nthree;, four\u{0}").unwrap();
        let escaped = crate::sync::ical::escape(&notes);
        assert_eq!(escaped, "one\\ntwo\\nthree\\;\\, four");
        assert!(!escaped.contains(['\r', '\n']));
        assert_eq!(crate::sync::ical::unescape(&escaped), notes);
    }
}
