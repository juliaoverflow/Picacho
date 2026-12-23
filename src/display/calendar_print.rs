//! The calendar printed: the period the Calendar view shows as a page of
//! HTML, which the message printer (`html::print`) lays out and prints
//! under the period's name. A month or several weeks are a grid of days
//! with every event in it (none left out for room), a year its twelve
//! months with the days that have events marked, and a day, a week or the
//! agenda a list of each day's events with their times, places and notes.
use super::calendar_views::{CalendarView, day_start, on_day, time_of, weekday_names};
use super::*;
use crate::sync::ical::Event;
use chrono::{Datelike, Duration as Days, Local, NaiveDate, TimeZone};

/// Text for HTML.
fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// The page's styles: black on white, each event marked in its calendar's
/// colour.
const STYLE: &str = "html,body{margin:0;padding:0;background:#fff;color:#111;\
font-family:system-ui,-apple-system,'Segoe UI',sans-serif;font-size:12px;line-height:1.4}\
.grid{display:flex;flex-direction:column;border:1px solid #9aa0a6}\
.row{display:flex;border-top:1px solid #c4c8cc}\
.row.head{border-top:0;background:#f1f3f4}\
.cell{flex:1 1 0;min-width:0;padding:3px 4px;border-left:1px solid #c4c8cc}\
.cell:first-child{border-left:0}\
.days .cell{min-height:84px}\
.days .head .cell{min-height:0}\
.out{background:#f6f7f8;color:#80868b}\
.num{font-size:11px;font-weight:600;margin-bottom:2px}\
.today .num{color:#1a73e8}\
.head .cell{font-size:10px;font-weight:600;color:#5f6368;text-transform:uppercase}\
.chip{font-size:10px;line-height:1.3;margin-top:2px;padding-left:4px;border-left:3px solid #1a73e8;overflow-wrap:anywhere}\
.day{margin:0 0 14px 0}\
.day h2{font-size:13px;margin:0 0 4px 0;padding-bottom:2px;border-bottom:1px solid #c4c8cc}\
.event{display:flex;gap:10px;padding:3px 0}\
.when{width:96px;flex-shrink:0;color:#3c4043;font-variant-numeric:tabular-nums}\
.what{flex:1;min-width:0;border-left:3px solid #1a73e8;padding-left:8px;overflow-wrap:anywhere}\
.what b{font-weight:600}\
.muted{color:#5f6368}\
.notes{color:#3c4043;white-space:pre-wrap;margin-top:2px}\
.cancelled{text-decoration:line-through;color:#80868b}\
.months{display:flex;flex-wrap:wrap;gap:14px}\
.month{width:31%;min-width:0}\
.month h3{font-size:12px;margin:0 0 4px 0}\
.month .cell{padding:1px 0;text-align:center;font-size:10px;border-left:0}\
.month .row{border-top:0}\
.busy{font-weight:700;color:#1a73e8}\
.month .today{text-decoration:underline}\
.empty{color:#5f6368;padding:12px 0}";

/// An event's colour as CSS.
fn css_color(colors: &HashMap<String, u32>, e: &Event) -> String {
    colors
        .get(&e.uid)
        .map(|c| format!("#{c:06x}"))
        .unwrap_or_else(|| "#1a73e8".into())
}

/// The day an event is listed under: its start's.
fn start_day(e: &Event) -> Option<NaiveDate> {
    if e.all_day {
        chrono::DateTime::from_timestamp(e.start, 0).map(|t| t.date_naive())
    } else {
        Local
            .timestamp_opt(e.start, 0)
            .single()
            .map(|t| t.date_naive())
    }
}

/// An event in a day's list: its time, its title, where, and its notes
/// (the first lines of a long one).
fn list_event(e: &Event, colors: &HashMap<String, u32>, notes: bool) -> String {
    let when = if e.all_day {
        esc(t!("calendar-views-all-day"))
    } else {
        format!("{} – {}", time_of(e.start), time_of(e.end))
    };
    let mut what = format!(
        "<b class=\"{}\">{}</b>",
        if e.cancelled { "cancelled" } else { "" },
        esc(&e.summary)
    );
    if !e.location.trim().is_empty() {
        what.push_str(&format!(
            "<div class=\"muted\">{}</div>",
            esc(e.location.trim())
        ));
    }
    if notes && !e.description.trim().is_empty() {
        let mut text: String = e.description.trim().chars().take(600).collect();
        if text.len() < e.description.trim().len() {
            text.push('…');
        }
        what.push_str(&format!("<div class=\"notes\">{}</div>", esc(&text)));
    }
    format!(
        "<div class=\"event\"><div class=\"when\">{when}</div>\
<div class=\"what\" style=\"border-left-color:{}\">{what}</div></div>",
        css_color(colors, e)
    )
}

/// A day's heading and its events, all-day ones first.
fn list_day(
    day: NaiveDate,
    events: &[&Event],
    colors: &HashMap<String, u32>,
    notes: bool,
) -> String {
    let mut sorted: Vec<&&Event> = events.iter().collect();
    sorted.sort_by_key(|e| (!e.all_day, e.start));
    let mut out = format!(
        "<div class=\"day\"><h2>{}</h2>",
        esc(&day.local(t!("dates-long-date")))
    );
    for e in sorted {
        out.push_str(&list_event(e, colors, notes));
    }
    out.push_str("</div>");
    out
}

/// A grid of `days` days from `from` (whole weeks), each with every event
/// on it; days outside `month` (where one is given) shaded.
fn days_grid(
    from: NaiveDate,
    days: usize,
    month: Option<u32>,
    today: NaiveDate,
    events: &[Event],
    colors: &HashMap<String, u32>,
) -> String {
    let mut out = String::from("<div class=\"grid days\"><div class=\"row head\">");
    for (_, name) in weekday_names() {
        out.push_str(&format!("<div class=\"cell\">{}</div>", esc(name)));
    }
    out.push_str("</div>");
    for week in 0..days / 7 {
        out.push_str("<div class=\"row\">");
        for wd in 0..7 {
            let day = from + Days::days((week * 7 + wd) as i64);
            let mut class = String::from("cell");
            if month.is_some_and(|m| day.month() != m) {
                class.push_str(" out");
            }
            if day == today {
                class.push_str(" today");
            }
            let number = if month.is_none() && (day.day() == 1 || week + wd == 0) {
                day.local(t!("dates-month-day"))
            } else {
                day.day().to_string()
            };
            out.push_str(&format!(
                "<div class=\"{class}\"><div class=\"num\">{}</div>",
                esc(&number)
            ));
            let mut todays: Vec<&Event> = events.iter().filter(|e| on_day(e, day)).collect();
            todays.sort_by_key(|e| (!e.all_day, e.start));
            for e in todays {
                let label = if e.all_day {
                    esc(&e.summary)
                } else {
                    format!("{} {}", time_of(e.start), esc(&e.summary))
                };
                out.push_str(&format!(
                    "<div class=\"chip{}\" style=\"border-left-color:{}\">{label}</div>",
                    if e.cancelled { " cancelled" } else { "" },
                    css_color(colors, e)
                ));
            }
            out.push_str("</div>");
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
    out
}

/// The year of `first`: its months, each a small grid of its days, those
/// with events in bold.
fn year_grid(first: NaiveDate, today: NaiveDate, events: &[Event]) -> String {
    let mut busy = std::collections::HashSet::new();
    for e in events {
        let Some(mut day) = start_day(e) else {
            continue;
        };
        let last_ts = e.end.max(e.start + 1) - 1;
        let last = if e.all_day {
            chrono::DateTime::from_timestamp(last_ts, 0).map(|t| t.date_naive())
        } else {
            Local
                .timestamp_opt(last_ts, 0)
                .single()
                .map(|t| t.date_naive())
        }
        .unwrap_or(day)
        .min(day + Days::days(366));
        while day <= last {
            busy.insert(day);
            day += Days::days(1);
        }
    }
    let mut out = String::from("<div class=\"months\">");
    for m in 1..=12 {
        let Some(start) = NaiveDate::from_ymd_opt(first.year(), m, 1) else {
            continue;
        };
        out.push_str(&format!(
            "<div class=\"month\"><h3>{}</h3><div class=\"row head\">",
            esc(&start.local(t!("dates-month-year")))
        ));
        for (_, name) in weekday_names() {
            out.push_str(&format!(
                "<div class=\"cell\">{}</div>",
                esc(&name.chars().take(2).collect::<String>())
            ));
        }
        out.push_str("</div>");
        let lead = start.weekday().num_days_from_monday() as i64;
        for week in 0..6i64 {
            out.push_str("<div class=\"row\">");
            for wd in 0..7i64 {
                let day = start + Days::days(week * 7 + wd - lead);
                if day.month() != m {
                    out.push_str("<div class=\"cell\">&nbsp;</div>");
                    continue;
                }
                let class = match (busy.contains(&day), day == today) {
                    (true, true) => "cell busy today",
                    (false, true) => "cell today",
                    (true, false) => "cell busy",
                    (false, false) => "cell",
                };
                out.push_str(&format!("<div class=\"{class}\">{}</div>", day.day()));
            }
            out.push_str("</div>");
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
    out
}

/// The calendar's period as a printable HTML page: `view` showing `days`
/// days from `from` around `anchor` (the agenda: `events` as they come,
/// from `today`), each event in its calendar's colour (`colors`, by UID).
pub(super) fn calendar_html(
    view: CalendarView,
    from: NaiveDate,
    days: usize,
    anchor: NaiveDate,
    today: NaiveDate,
    events: &[Event],
    colors: &HashMap<String, u32>,
) -> String {
    let body = match view {
        CalendarView::Month => days_grid(from, days, Some(anchor.month()), today, events, colors),
        CalendarView::MultiWeek => days_grid(from, days, None, today, events, colors),
        CalendarView::Year => year_grid(from, today, events),
        CalendarView::Agenda => {
            // By the day each starts on (from today, for those begun).
            let mut by_day: Vec<(NaiveDate, Vec<&Event>)> = Vec::new();
            for e in events {
                let day = start_day(e).unwrap_or(today).max(today);
                match by_day.last_mut() {
                    Some((d, list)) if *d == day => list.push(e),
                    _ => by_day.push((day, vec![e])),
                }
            }
            by_day
                .iter()
                .map(|(day, list)| list_day(*day, list, colors, false))
                .collect()
        }
        CalendarView::Day | CalendarView::Week => (0..days)
            .filter_map(|i| {
                let day = from + Days::days(i as i64);
                let todays: Vec<&Event> = events
                    .iter()
                    .filter(|e| on_day(e, day) && e.end.max(e.start + 1) > day_start(day))
                    .collect();
                (!todays.is_empty() || view == CalendarView::Day)
                    .then(|| list_day(day, &todays, colors, view == CalendarView::Day))
            })
            .collect(),
    };
    let body = if body.is_empty() {
        format!(
            "<div class=\"empty\">{}</div>",
            esc(t!("calendar-nothing-coming-up"))
        )
    } else {
        body
    };
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>{STYLE}</style></head>\
<body>{body}</body></html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    fn event(uid: &str, summary: &str, start: NaiveDate, hour: u32, hours: i64) -> Event {
        let at = Local
            .from_local_datetime(&start.and_hms_opt(hour, 0, 0).unwrap())
            .earliest()
            .unwrap()
            .timestamp();
        Event {
            uid: uid.into(),
            summary: summary.into(),
            start: at,
            end: at + hours * 3600,
            ..Default::default()
        }
    }

    #[test]
    fn a_month_prints_every_event_in_its_days() {
        let anchor = NaiveDate::from_ymd_opt(2027, 3, 10).unwrap();
        let (from, days) = super::super::calendar_views::period(CalendarView::Month, anchor);
        let events: Vec<Event> = (0..6)
            .map(|i| {
                event(
                    &format!("e{i}"),
                    &format!("Meeting <{i}>"),
                    anchor,
                    9 + i,
                    1,
                )
            })
            .collect();
        let colors = HashMap::from([("e0".to_owned(), 0xff0000)]);
        let html = calendar_html(
            CalendarView::Month,
            from,
            days,
            anchor,
            anchor,
            &events,
            &colors,
        );
        // All six, though the screen shows three a day.
        for i in 0..6 {
            assert!(html.contains(&format!("Meeting &lt;{i}&gt;")), "{html}");
        }
        assert!(html.contains("border-left-color:#ff0000"));
        assert_eq!(html.matches("class=\"row\"").count(), 6);
        assert!(html.contains("cell out"), "days of other months are shaded");
    }

    /// The page is laid out and printed as a message is: a vector PDF.
    #[test]
    fn a_printed_month_is_a_pdf() {
        let anchor = NaiveDate::from_ymd_opt(2027, 3, 10).unwrap();
        let (from, days) = super::super::calendar_views::period(CalendarView::Month, anchor);
        let html = calendar_html(
            CalendarView::Month,
            from,
            days,
            anchor,
            anchor,
            &[event("e", "Dentist", anchor, 10, 1)],
            &HashMap::new(),
        );
        let m = Mail {
            subject: "March 2027".into(),
            html: Some(html).into(),
            ..Default::default()
        };
        let pdf = crate::display::html::print::message_pdf(&m, "", "", false).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        if let Ok(out) = std::env::var("PICACHO_CALENDAR_PDF") {
            crate::sys::fs::write(out, &pdf).unwrap();
        }
    }

    #[test]
    fn a_week_prints_as_a_list_by_day() {
        let anchor = NaiveDate::from_ymd_opt(2027, 3, 10).unwrap();
        let (from, days) = super::super::calendar_views::period(CalendarView::Week, anchor);
        let mut lunch = event("l", "Lunch", anchor, 12, 1);
        lunch.location = "Café".into();
        let html = calendar_html(
            CalendarView::Week,
            from,
            days,
            anchor,
            anchor,
            &[lunch],
            &HashMap::new(),
        );
        assert_eq!(
            html.matches("class=\"day\"").count(),
            1,
            "days without events are left out"
        );
        assert!(html.contains("Lunch") && html.contains("Café"));
        // A year marks its busy days; an empty agenda says so.
        let (first, days) = super::super::calendar_views::period(CalendarView::Year, anchor);
        let year = calendar_html(
            CalendarView::Year,
            first,
            days,
            anchor,
            anchor,
            &[event("x", "X", anchor + Days::days(1), 9, 1)],
            &HashMap::new(),
        );
        assert_eq!(year.matches("class=\"month\"").count(), 12);
        assert_eq!(year.matches("cell busy").count(), 1, "{year}");
        let empty = calendar_html(
            CalendarView::Agenda,
            anchor,
            1,
            anchor,
            anchor,
            &[],
            &HashMap::new(),
        );
        assert!(empty.contains("class=\"empty\""));
    }
}
