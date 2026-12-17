//! Travel time before an event, as Apple's Calendar writes it:
//! `X-APPLE-TRAVEL-DURATION;VALUE=DURATION:PT30M`, with where the trip
//! starts (`X-APPLE-TRAVEL-START`) and whether it's worked out by traffic
//! (`X-APPLE-TRAVEL-ADVISORY-BEHAVIOR`) beside it. They stay in the
//! event's kept lines (`Event::kept`), read and changed there.
use super::{Event, parse_duration, split_line};

const DURATION: &str = "X-APPLE-TRAVEL-DURATION";
/// The lines that go with the travel time, dropped with it.
const WITH_IT: [&str; 3] = [
    DURATION,
    "X-APPLE-TRAVEL-START",
    "X-APPLE-TRAVEL-ADVISORY-BEHAVIOR",
];
/// The longest travel time taken, in seconds: a day.
pub const MOST_TRAVEL: i64 = 86_400;

/// Each of `kept`'s own lines (not those of its alarms), with whether it's
/// the component's.
fn own_lines(kept: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut depth = 0usize;
    kept.split("\r\n")
        .filter(|l| !l.is_empty())
        .map(move |line| {
            let upper = line.get(..6).unwrap_or("").to_ascii_uppercase();
            if upper.starts_with("BEGIN:") {
                depth += 1;
                (line, false)
            } else if upper.starts_with("END:") {
                depth = depth.saturating_sub(1);
                (line, false)
            } else {
                (line, depth == 0)
            }
        })
}

impl Event {
    /// The time it takes to get there, in seconds before the start, where
    /// the event says (`X-APPLE-TRAVEL-DURATION`).
    pub fn travel_time(&self) -> Option<i64> {
        // Asked for each event as calendars draw: most never say it.
        const NAME: &[u8] = b"TRAVEL-DURATION";
        if !self
            .kept
            .as_bytes()
            .windows(NAME.len())
            .any(|w| w.eq_ignore_ascii_case(NAME))
        {
            return None;
        }
        own_lines(&self.kept)
            .filter(|(_, own)| *own)
            .filter_map(|(line, _)| split_line(line))
            .find(|(name, ..)| name == DURATION)
            .and_then(|(_, _, value)| parse_duration(&value))
            .filter(|&d| d > 0 && d <= MOST_TRAVEL)
    }
    /// Sets the travel time (seconds, at most `MOST_TRAVEL`), or takes it
    /// off with where the trip starts. Where the trip starts stays when
    /// only the time changes.
    pub fn set_travel_time(&mut self, seconds: Option<i64>) {
        let seconds = seconds.filter(|&s| s > 0).map(|s| s.min(MOST_TRAVEL));
        let mut out = String::with_capacity(self.kept.len() + 48);
        if let Some(s) = seconds {
            out.push_str(&format!(
                "{DURATION};VALUE=DURATION:{}\r\n",
                duration_text(s)
            ));
        }
        for (line, own) in own_lines(&self.kept) {
            let drop = own
                && split_line(line).is_some_and(|(name, ..)| {
                    if seconds.is_some() {
                        name == DURATION
                    } else {
                        WITH_IT.contains(&name.as_str())
                    }
                });
            if !drop {
                out.push_str(line);
                out.push_str("\r\n");
            }
        }
        self.kept = out;
    }
}

/// Seconds as an RFC 5545 DURATION (`PT1H30M`).
fn duration_text(seconds: i64) -> String {
    let (h, m, s) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    let mut out = String::from("PT");
    if h > 0 {
        out.push_str(&format!("{h}H"));
    }
    if m > 0 {
        out.push_str(&format!("{m}M"));
    }
    if s > 0 || out == "PT" {
        out.push_str(&format!("{s}S"));
    }
    out
}

#[cfg(test)]
#[path = "travel_tests.rs"]
mod tests;
