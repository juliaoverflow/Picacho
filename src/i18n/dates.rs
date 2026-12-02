//! Dates and times as the language shown writes them.
//!
//! A date's shape is a chrono pattern from `locales/<language>/dates.ftl`
//! (`t!("dates-month-day")` is `%b %-d` in English), so each language puts
//! the day, month and year in its own order. Chrono writes names in
//! English; `format` puts the language's own month and weekday names, and
//! its AM and PM, in their place.

use chrono::format::{Item, StrftimeItems};
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, TimeZone, Timelike, Weekday};
use std::fmt::{Display, Write};

/// What `format` writes: a date, with a time of day or without.
pub trait Dated: Datelike {
    /// Chrono's own rendering of `pattern`, or `None` where chrono can't
    /// write it (a time of day asked of a date alone).
    fn chrono(&self, pattern: &str) -> Option<String>;
    /// Whether it's afternoon, when it has a time of day.
    fn pm(&self) -> Option<bool>;
}

/// `shown` written out, or `None` where its `Display` fails (chrono's
/// formatting does for a field the value lacks), instead of panicking as
/// `to_string` would.
fn written(shown: impl Display) -> Option<String> {
    let mut out = String::new();
    write!(out, "{shown}").ok().map(|()| out)
}

impl Dated for NaiveDate {
    fn chrono(&self, pattern: &str) -> Option<String> {
        written(self.format(pattern))
    }
    fn pm(&self) -> Option<bool> {
        None
    }
}

impl Dated for NaiveDateTime {
    fn chrono(&self, pattern: &str) -> Option<String> {
        written(self.format(pattern))
    }
    fn pm(&self) -> Option<bool> {
        Some(self.hour() >= 12)
    }
}

impl<Tz: TimeZone> Dated for DateTime<Tz>
where
    Tz::Offset: Display,
{
    fn chrono(&self, pattern: &str) -> Option<String> {
        written(self.format(pattern))
    }
    fn pm(&self) -> Option<bool> {
        Some(self.hour() >= 12)
    }
}

/// Whether chrono reads every specifier in `pattern`.
pub fn is_pattern(pattern: &str) -> bool {
    !StrftimeItems::new(pattern).any(|item| matches!(item, Item::Error))
}

/// `at` written with `pattern` (a chrono pattern, usually a `dates-…`
/// message), its names (`%a %A %b %h %B %p`) in the language shown.
pub fn format(at: &impl Dated, pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 16);
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        // Padding flags (%-d, %_H, %0e) belong to the specifier after them.
        let mut spec = String::from('%');
        while let Some(&flag) = chars.peek().filter(|f| matches!(f, '-' | '_' | '0')) {
            spec.push(flag);
            chars.next();
        }
        let Some(letter) = chars.next() else {
            out.push_str(&spec);
            break;
        };
        let name = match letter {
            'a' => Some(weekday(at.weekday(), true)),
            'A' => Some(weekday(at.weekday(), false)),
            'b' | 'h' => Some(month(at.month(), true)),
            'B' => Some(month(at.month(), false)),
            'p' => at
                .pm()
                .map(|pm| t!("dates-am-pm", half = if pm { "pm" } else { "am" })),
            _ => None,
        };
        match name {
            // Chrono writes the name as it is.
            Some(name) => out.push_str(&name.replace('%', "%%")),
            None => {
                out.push_str(&spec);
                out.push(letter);
            }
        }
    }
    // A translation's pattern chrono can't read or write (a typo, or a time
    // of day asked of a date) is written as ISO 8601 rather than failing.
    if is_pattern(&out)
        && let Some(written) = at.chrono(&out)
    {
        return written;
    }
    eprintln!("Picacho: the date pattern {pattern:?} can't be written");
    let fallback = if at.pm().is_some() {
        "%Y-%m-%d %H:%M"
    } else {
        "%Y-%m-%d"
    };
    at.chrono(fallback).unwrap_or_default()
}

/// `format` as a method: `at.local(t!("dates-month-day"))`.
pub trait Local: Dated {
    /// This date written with `pattern`, in the language shown.
    fn local(&self, pattern: &str) -> String {
        format(self, pattern)
    }
}
impl<T: Dated> Local for T {}

/// A month's name (1 is January), or its short form.
pub fn month(number: u32, short: bool) -> String {
    if short {
        t!("dates-month-short", month = number)
    } else {
        t!("dates-month", month = number)
    }
}

/// A weekday's name, or its short form.
pub fn weekday(day: Weekday, short: bool) -> String {
    let day = day.number_from_monday();
    if short {
        t!("dates-weekday-short", day = day)
    } else {
        t!("dates-weekday", day = day)
    }
}

#[cfg(test)]
mod tests {
    use super::format;
    use chrono::{NaiveDate, TimeZone, Utc};

    #[test]
    fn english_dates_read_as_chrono_writes_them() {
        let at = Utc.with_ymd_and_hms(2026, 11, 24, 15, 5, 0).unwrap();
        for pattern in [
            "%a, %b %-d %Y at %-H:%M",
            "%A, %B %-d, %Y, %H:%M",
            "%b %-d, %Y · %-I:%M %p",
            "%h %e %%a",
        ] {
            assert_eq!(
                format(&at, pattern),
                at.format(pattern).to_string(),
                "{pattern}"
            );
        }
        let day = NaiveDate::from_ymd_opt(2026, 1, 4).unwrap();
        assert_eq!(format(&day, "%A, %B %-d"), "Sunday, January 4");
        // No time of day: %p stays chrono's (which leaves it out).
        assert_eq!(format(&day, t!("dates-month-day")), "Jan 4");
    }

    #[test]
    fn patterns_chrono_cant_write_fall_back_to_iso_8601() {
        let at = Utc.with_ymd_and_hms(2026, 11, 24, 15, 5, 0).unwrap();
        assert_eq!(format(&at, "%Q %-d"), "2026-11-24 15:05");
        assert_eq!(format(&at, "100%"), "2026-11-24 15:05");
        // A time of day asked of a date alone.
        let day = NaiveDate::from_ymd_opt(2026, 1, 4).unwrap();
        assert_eq!(format(&day, "%-d %H:%M"), "2026-01-04");
    }

    #[test]
    fn spanish_dates_have_spanish_names() {
        let at = Utc.with_ymd_and_hms(2026, 11, 24, 15, 5, 0).unwrap();
        let (long, full, month) = crate::i18n::in_language("es", || {
            (
                format(&at, t!("dates-long-date")),
                format(&at, t!("dates-full")),
                format(&at, t!("dates-month-year")),
            )
        });
        assert_eq!(long, "martes, 24 de noviembre de 2026");
        assert_eq!(full, "24 nov 2026 · 15:05");
        assert_eq!(month, "noviembre de 2026");
    }
}
