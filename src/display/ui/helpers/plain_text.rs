//! Plain text (an email's, or what stands around a patch in one) in the
//! Markdown view the reader draws it with, which selects it and opens its
//! links. That view is made for Markdown: it joins lines, folds spaces and
//! reads what looks like Markdown as such, so the text is written as
//! Markdown that shows as the text itself does (`plain_markdown`), and what
//! is copied from it is turned back into the text (`copied`).
use gpui::{AnyElement, Div, InteractiveElement as _, ParentElement as _, SharedString, div};
use gpui_component::input::Copy;

/// A space of the text's that the view would drop, one it has as it is, and
/// the first and further columns of a tab. All show as the same space;
/// `copied` tells them apart. (No letters: the reader takes the text's
/// direction from its first.)
const SPACE: &str = "\u{a0}";
const NO_BREAK_SPACE: &str = "&#0160;";
const TAB: &str = "&#00160;";
const FILLER: &str = "&#160;";

/// What Markdown may take for itself, wherever it stands: a colon too,
/// which makes a bare address a link.
const MARKS: &str = "\\`*_{}[]<>()#+-.!|=~&$^:";

/// Plain text as Markdown that shows as the text does: its own lines, each
/// ended by a hard break; its spaces, those at a line's ends and in runs
/// kept; and nothing in it read as Markdown.
pub(in crate::display) fn plain_markdown(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    for (i, line) in text
        .trim_end_matches(['\n', ' ', '\t'])
        .split('\n')
        .enumerate()
    {
        if i > 0 {
            out.push_str("\\\n");
        }
        if line.is_empty() {
            out.push_str(FILLER);
        } else {
            markdown_line(line, &mut out);
        }
    }
    out
}

fn markdown_line(line: &str, out: &mut String) {
    let mut column = 0;
    // Links go out as autolinks in angle brackets, which Markdown takes
    // literally: escaped, a bare link would keep the backslashes in its
    // address (GFM's literal autolinks don't read escapes).
    let mut rest = line;
    while let Some((start, end)) = plain_link(rest) {
        words(&rest[..start], &mut column, false, out);
        let link = &rest[start..end];
        if !link.contains(':')
            || link
                .get(..4)
                .is_some_and(|s| s.eq_ignore_ascii_case("www."))
        {
            out.push('[');
            words(link, &mut column, false, out);
            out.push_str("](<http://");
            // In an address given so, these are still Markdown's.
            for ch in link.chars() {
                match ch {
                    '\\' => out.push_str("%5C"),
                    '&' => out.push_str("\\&"),
                    _ => out.push(ch),
                }
            }
            out.push_str(">)");
        } else {
            out.push('<');
            out.push_str(link);
            out.push('>');
            column += link.chars().count();
        }
        rest = &rest[end..];
    }
    words(rest, &mut column, true, out);
}

/// Words from column `column` of their line on, without links; `last`, up
/// to the line's end.
fn words(text: &str, column: &mut usize, last: bool, out: &mut String) {
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        let start = *column;
        *column += 1;
        match ch {
            // One between words is as it is: a line may be wrapped there.
            ' ' if start > 0
                && match chars.peek() {
                    Some(next) => !matches!(next, ' ' | '\t'),
                    None => !last,
                } =>
            {
                out.push(' ');
            }
            ' ' => out.push_str(SPACE),
            '\t' => {
                *column = (start / 8 + 1) * 8;
                out.push_str(TAB);
                (start + 1..*column).for_each(|_| out.push_str(FILLER));
            }
            '\u{a0}' => out.push_str(NO_BREAK_SPACE),
            _ => {
                if MARKS.contains(ch) {
                    out.push('\\');
                }
                out.push(ch);
            }
        }
    }
}

/// What was copied from the view showing `markdown` (`plain_markdown`'s),
/// as the text has it: `selected`, without the spaces that only stand for
/// others.
fn copied(markdown: &str, selected: &str) -> String {
    let (shown, places) = written(markdown);
    let Some(start) = shown.find(selected).filter(|_| !selected.is_empty()) else {
        // Of more than this text (a patch around it).
        return selected.replace(SPACE, " ");
    };
    let end = start + selected.len();
    places
        .iter()
        .filter(|(at, _)| (start..end).contains(at))
        .map(|(_, text)| *text)
        .collect()
}

/// The text `markdown` shows, and piece by piece, by where each starts in
/// it, what it stands for in the original.
fn written(markdown: &str) -> (String, Vec<(usize, &str)>) {
    let mut shown = String::with_capacity(markdown.len());
    let mut places = Vec::with_capacity(markdown.len());
    let mut rest = markdown;
    while let Some(ch) = rest.chars().next() {
        let one = |s: &'_ str| s.chars().next().map_or(0, char::len_utf8);
        let (taken, seen, text) = if let Some(escaped) = rest.strip_prefix('\\') {
            let len = one(escaped);
            (1 + len, &escaped[..len], &escaped[..len])
        } else if rest.starts_with(SPACE) {
            (SPACE.len(), SPACE, " ")
        } else if rest.starts_with(NO_BREAK_SPACE) {
            (NO_BREAK_SPACE.len(), SPACE, SPACE)
        } else if rest.starts_with(TAB) {
            (TAB.len(), SPACE, "\t")
        } else if rest.starts_with(FILLER) {
            (FILLER.len(), SPACE, "")
        } else if let Some(link) = rest.strip_prefix('<') {
            let end = link.find('>').unwrap_or(link.len());
            for (i, ch) in link[..end].char_indices() {
                places.push((shown.len(), &link[i..i + ch.len_utf8()]));
                shown.push(ch);
            }
            rest = link.get(end + 1..).unwrap_or_default();
            continue;
        } else if ch == '[' {
            // A link's name; its address comes after, unshown.
            (1, "", "")
        } else if let Some(address) = rest.strip_prefix("](<") {
            let end = address.find(">)").map_or(address.len(), |n| n + 2);
            (3 + end, "", "")
        } else {
            let len = ch.len_utf8();
            (len, &rest[..len], &rest[..len])
        };
        if !seen.is_empty() {
            places.push((shown.len(), text));
            shown.push_str(seen);
        }
        rest = &rest[taken..];
    }
    (shown, places)
}

/// `view`, showing `markdown` (`plain_markdown`'s), copying the text as it
/// was written.
pub(in crate::display) fn copying_plain_text(markdown: SharedString, view: AnyElement) -> Div {
    div()
        .capture_action(move |_: &Copy, window, cx| {
            let selected = gpui_base::TextSelection::selected_text(window, cx);
            // The first line's indentation is of the text.
            let selected = selected.trim_matches(['\n', '\r']);
            if selected.trim().is_empty() {
                return;
            }
            let text = copied(&markdown, selected);
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
            cx.stop_propagation();
        })
        .child(view)
}

/// The first link in plain text, as byte offsets: from a scheme
/// (`https://`, `mailto:`…) or `www.` at the start of a word, to the next
/// space, without the punctuation that ends a sentence or an unmatched
/// closing bracket.
pub(super) fn plain_link(text: &str) -> Option<(usize, usize)> {
    const STARTS: [&str; 6] = [
        "https://", "http://", "ftp://", "mailto:", "www.", "ftps://",
    ];
    // ASCII lowercasing keeps byte offsets.
    let lower = text.to_ascii_lowercase();
    let mut from = 0;
    while from < text.len() {
        let (offset, prefix) = STARTS
            .iter()
            .filter_map(|p| lower[from..].find(p).map(|i| (from + i, *p)))
            .min_by_key(|(i, _)| *i)?;
        let after_word = text[..offset].chars().next_back().is_none_or(|c| {
            !c.is_alphanumeric() && !matches!(c, '@' | '.' | '/' | ':' | '-' | '_')
        });
        let tail = &text[offset..];
        let mut end = tail
            .find(|c: char| {
                c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | '"' | '`')
            })
            .unwrap_or(tail.len());
        // Trailing punctuation, and closing brackets the link didn't open.
        loop {
            let link = &tail[..end];
            let Some(last) = link.chars().next_back() else {
                break;
            };
            let unmatched = |open: char, close: char| {
                last == close && link.matches(close).count() > link.matches(open).count()
            };
            if matches!(
                last,
                '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '*' | '_' | '~'
            ) || unmatched('(', ')')
                || unmatched('[', ']')
                || unmatched('{', '}')
            {
                end -= last.len_utf8();
            } else {
                break;
            }
        }
        // A scheme or `www.` alone isn't a link.
        if after_word && end > prefix.len() && !tail[prefix.len()..end].starts_with(['.', '/']) {
            return Some((offset, offset + end));
        }
        from = offset + prefix.len();
    }
    None
}

#[cfg(test)]
#[path = "plain_text_tests.rs"]
mod tests;
