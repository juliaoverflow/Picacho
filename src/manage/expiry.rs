//! When a message loses its validity, as its sender says (RFC 10080's
//! Expires header): an offer that ends, an event that is over.
//!
//! Only shown: expired mail is drawn quieter and found with `is:expired`,
//! never deleted, hidden or judged by it (RFC 10080 §5), as a sender may
//! put any date there (§7). Mail written here can carry one
//! (`Draft::expires_at`).
use chrono::{Datelike, Days, TimeZone, Timelike};

/// The longest header value read: a date is far shorter.
const MAX_VALUE: usize = 256;

/// The time an Expires header names (RFC 5322's date-time), in Unix
/// seconds; 0 where it names none, or one before 1970.
pub fn parse(value: &str) -> i64 {
    let value = value.trim();
    if value.is_empty() || value.len() > MAX_VALUE {
        return 0;
    }
    mailparse::dateparse(value).map_or(0, |at| at.max(0))
}

/// The header's value for `at` (Unix seconds), as RFC 5322 writes dates.
pub fn header_value(at: i64) -> Option<String> {
    chrono::DateTime::from_timestamp(at, 0).map(|t| t.to_rfc2822())
}

/// Whether mail expiring at `at` has expired by `now`.
pub fn expired(at: i64, now: i64) -> bool {
    at > 0 && at <= now
}

/// The composer's quick choices at `now`: (label, when). The end of
/// today while some of it is left, of tomorrow, of this week (Sunday), and
/// a week and a month from now.
pub fn choices<Tz: TimeZone>(now: chrono::DateTime<Tz>) -> Vec<(String, i64)> {
    let end_of = |days: u64| -> Option<i64> {
        let date = now.date_naive().checked_add_days(Days::new(days))?;
        now.timezone()
            .from_local_datetime(&date.and_hms_opt(23, 59, 0)?)
            .latest()
            .map(|t| t.timestamp())
    };
    let mut out = Vec::new();
    if now.hour() < 21 {
        out.extend(end_of(0).map(|t| (t!("manage-expiry-end-of-today").to_owned(), t)));
    }
    out.extend(end_of(1).map(|t| (t!("manage-expiry-end-of-tomorrow").to_owned(), t)));
    let to_sunday = 6 - u64::from(now.weekday().num_days_from_monday());
    if to_sunday > 1 {
        out.extend(end_of(to_sunday).map(|t| (t!("manage-expiry-end-of-the-week").to_owned(), t)));
    }
    out.extend(end_of(7).map(|t| (t!("manage-expiry-in-a-week").to_owned(), t)));
    let month = now
        .date_naive()
        .checked_add_months(chrono::Months::new(1))
        .and_then(|d| {
            d.signed_duration_since(now.date_naive())
                .num_days()
                .try_into()
                .ok()
        })
        .and_then(end_of);
    out.extend(month.map(|t| (t!("manage-expiry-in-a-month").to_owned(), t)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_read_as_rfc_5322_writes_them() {
        assert_eq!(parse("Wed, 3 Dec 2025 17:22:57 +0000"), 1_764_782_577);
        assert_eq!(parse(" Wed, 3 Dec 2025 18:22:57 +0100 "), 1_764_782_577);
        assert_eq!(parse(""), 0);
        assert_eq!(parse("soon"), 0);
        assert_eq!(parse(&"9".repeat(MAX_VALUE + 1)), 0);
        let written = header_value(1_764_782_577).unwrap();
        assert_eq!(written, "Wed, 3 Dec 2025 17:22:57 +0000");
        assert_eq!(parse(&written), 1_764_782_577);
        assert!(expired(10, 10) && !expired(11, 10) && !expired(0, 10));
    }

    /// Read from a message's headers, kept with its row, and sent with
    /// mail that sets one (and its draft's copy, read back as the draft).
    #[test]
    fn messages_keep_when_they_expire() {
        use crate::manage::model::{Account, Draft, Folder, Mail, Provider};
        let mut a = Account::new(Provider::Imap);
        a.id = "a".into();
        a.email = "me@example.com".into();
        let raw = b"From: shop@example.com\r\nTo: me@example.com\r\nSubject: Sale\r\nExpires: Wed, 3 Dec 2025 17:22:57 +0000\r\n\r\nUntil Wednesday.\r\n";
        let m =
            crate::sync::mime::parse_message(raw, &a, "a:1", Folder::Inbox, "INBOX", 1).unwrap();
        assert_eq!(m.expires(), 1_764_782_577);
        assert!(m.expired(1_764_782_577) && !m.expired(1_764_782_576));
        let back: Mail = serde_json::from_str(&m.metadata_json().unwrap()).unwrap();
        assert_eq!(back.expires(), 1_764_782_577);
        let plain = crate::sync::mime::parse_message(
            b"From: a@example.com\r\nSubject: Hi\r\n\r\nHi\r\n",
            &a,
            "a:2",
            Folder::Inbox,
            "INBOX",
            2,
        )
        .unwrap();
        assert_eq!(plain.expires(), 0);
        assert!(!plain.metadata_json().unwrap().contains("expires"));
        // Sent with it.
        let d = Draft {
            account: "a".into(),
            to: "ana@example.com".into(),
            subject: "Offer".into(),
            body: "Until Friday.".into(),
            expires_at: Some(1_764_782_577),
            ..Draft::default()
        };
        let sent = crate::sync::smtp::build(&a, &d, false)
            .unwrap()
            .formatted()
            .unwrap();
        let sent = String::from_utf8_lossy(&sent);
        assert!(
            sent.contains("Expires: Wed, 3 Dec 2025 17:22:57 +0000\r\n"),
            "{sent}"
        );
        let without = Draft {
            expires_at: None,
            ..d
        };
        let sent = crate::sync::smtp::build(&a, &without, false)
            .unwrap()
            .formatted()
            .unwrap();
        assert!(!String::from_utf8_lossy(&sent).contains("Expires:"));
    }

    #[test]
    fn choices_end_on_days_still_ahead() {
        // A Thursday afternoon.
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 12, 17, 15, 0, 0)
            .unwrap();
        let at: Vec<String> = choices(now)
            .into_iter()
            .map(|(_, t)| {
                chrono::DateTime::from_timestamp(t, 0)
                    .unwrap()
                    .format("%a %d %H:%M")
                    .to_string()
            })
            .collect();
        assert_eq!(
            at,
            [
                "Thu 17 23:59",
                "Fri 18 23:59",
                "Sun 20 23:59",
                "Thu 24 23:59",
                "Sun 17 23:59"
            ]
        );
        // Late on a Saturday: not today, and tomorrow is the week's end.
        let late = chrono::Utc
            .with_ymd_and_hms(2026, 12, 19, 22, 0, 0)
            .unwrap();
        assert_eq!(choices(late).len(), 3);
    }
}
