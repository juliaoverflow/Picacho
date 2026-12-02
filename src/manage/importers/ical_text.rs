//! iCalendar (RFC 5545) and vCard (RFC 6350) text written from what other
//! apps keep in fields of their own (Thunderbird's calendar database,
//! Outlook's MAPI properties), so Picacho's own readers (`sync::ical`,
//! `sync::carddav`) read it as they read any calendar or card: one way in,
//! whatever the app.
//!
//! Values are escaped and lines folded as the RFCs ask; what another app
//! keeps without bound (a note, a description) is cut to `MOST_TEXT`.
use chrono::{NaiveDate, NaiveDateTime};

/// The most of a text value (a description, a note) kept, in bytes.
pub(super) const MOST_TEXT: usize = 64 * 1024;
/// The most text a calendar of another app's is written to, in bytes:
/// items past it are left out (and counted).
pub(super) const MOST_CALENDAR: usize = 64 * 1024 * 1024;

/// `text` cut to at most `most` bytes, at a character's edge.
pub(super) fn cut(text: &str, most: usize) -> &str {
    if text.len() <= most {
        return text;
    }
    let mut end = most;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Content lines being written: each folded, CRLF-ended.
#[derive(Default)]
pub(super) struct Lines(String);

impl Lines {
    pub(super) fn new() -> Self {
        Self::default()
    }
    /// A whole line as given (its name, parameters and value), folded.
    /// Line breaks and NULs in it are dropped: they'd end the line early.
    pub(super) fn raw(&mut self, line: &str) {
        self.0.push_str(&crate::sync::ical::fold(line));
    }
    /// `name:value`, the value escaped as iCalendar and vCard text are;
    /// nothing for an empty value.
    pub(super) fn text(&mut self, name: &str, value: &str) {
        let value = cut(value.trim(), MOST_TEXT);
        if value.is_empty() {
            return;
        }
        self.raw(&format!("{name}:{}", crate::sync::ical::escape(value)));
    }
    /// A component's or card's lines written by another `Lines`.
    pub(super) fn append(&mut self, other: Lines) {
        self.0.push_str(&other.0);
    }
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }
    pub(super) fn into_string(self) -> String {
        self.0
    }
}

/// A VCALENDAR holding `components` (VEVENTs, VTODOs, written whole).
pub(super) fn calendar(components: &str) -> String {
    let mut out = String::with_capacity(components.len() + 128);
    out.push_str("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
    out.push_str(concat!(
        "PRODID:-//Pinal Technologies//Picacho ",
        env!("CARGO_PKG_VERSION"),
        " import//EN\r\n"
    ));
    out.push_str(components);
    out.push_str("END:VCALENDAR\r\n");
    out
}

/// A time in UTC as iCalendar writes one (`20240101T090000Z`).
pub(super) fn utc(at: NaiveDateTime) -> String {
    at.format("%Y%m%dT%H%M%SZ").to_string()
}

/// A local (wall clock) time as iCalendar writes one, without a zone.
pub(super) fn local(at: NaiveDateTime) -> String {
    at.format("%Y%m%dT%H%M%S").to_string()
}

/// A date as iCalendar writes one (`20240101`).
pub(super) fn date(day: NaiveDate) -> String {
    day.format("%Y%m%d").to_string()
}

/// A parameter's value, quoted where it holds what a bare one can't
/// (RFC 5545 §3.2: `:`, `;` or `,`); quotes and line breaks dropped.
pub(super) fn param(value: &str) -> String {
    let value: String = value
        .chars()
        .filter(|c| !matches!(c, '"' | '\r' | '\n' | '\0'))
        .collect();
    if value.contains([':', ';', ',']) {
        format!("\"{value}\"")
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_escaped_folded_and_cut() {
        let mut lines = Lines::new();
        lines.text("SUMMARY", "Lunch; with Ana, Bo\nand Cy");
        lines.text("LOCATION", "  ");
        let long = "é".repeat(100);
        lines.text("DESCRIPTION", &long);
        let text = lines.into_string();
        assert!(text.starts_with("SUMMARY:Lunch\\; with Ana\\, Bo\\nand Cy\r\n"));
        assert!(!text.contains("LOCATION"));
        assert!(text.lines().all(|l| l.len() <= 75), "{text}");
        assert_eq!(cut("aé", 2), "a");
        assert_eq!(param("Ana: \"the\" boss"), "\"Ana: the boss\"");
        assert_eq!(param("Ana"), "Ana");
    }
}
