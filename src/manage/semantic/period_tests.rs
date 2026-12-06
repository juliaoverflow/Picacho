use super::*;
use chrono::{FixedOffset, Utc};

/// 2026-12-04 (a Friday), noon, in UTC.
fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 4, 12, 0, 0).unwrap()
}

fn day(y: i32, m: u32, d: u32) -> i64 {
    Utc.with_ymd_and_hms(y, m, d, 0, 0, 0).unwrap().timestamp()
}

/// The words left and the days named, first and last (inclusive).
fn read(query: &str) -> (String, Option<(i64, i64)>) {
    let (rest, period) = split(query, &now());
    (rest, period.map(|p| (p.start, p.end - 86_400)))
}

#[test]
fn seasons_are_the_latest_one_named() {
    // Autumn 2026 ended three days ago.
    assert_eq!(
        read("flight confirmation from last autumn"),
        (
            "flight confirmation".into(),
            Some((day(2026, 9, 1), day(2026, 11, 30)))
        )
    );
    assert_eq!(read("autumn invoices").1, read("last autumn invoices").1);
    assert_eq!(
        read("last fall").1,
        Some((day(2026, 9, 1), day(2026, 11, 30)))
    );
    // Winter has begun: "this winter" is the one now, "last winter" the
    // one before, and "winter" alone the one now.
    let this_winter = Some((day(2026, 12, 1), day(2027, 2, 28)));
    assert_eq!(read("this winter").1, this_winter);
    assert_eq!(read("winter").1, this_winter);
    assert_eq!(
        read("last winter").1,
        Some((day(2025, 12, 1), day(2026, 2, 28)))
    );
    assert_eq!(
        read("summer 2024 photos"),
        ("photos".into(), Some((day(2024, 6, 1), day(2024, 8, 31))))
    );
    // "fall" alone is a word, not a season.
    assert_eq!(read("the prices fall").1, None);
}

#[test]
fn a_season_now_is_this_one_and_last_is_a_year_ago() {
    let october = Utc.with_ymd_and_hms(2026, 10, 15, 9, 0, 0).unwrap();
    let (_, this) = split("this autumn", &october);
    let (_, last) = split("last autumn", &october);
    let (_, plain) = split("in autumn", &october);
    assert_eq!(this.unwrap().start, day(2026, 9, 1));
    assert_eq!(plain, this);
    assert_eq!(last.unwrap().start, day(2025, 9, 1));
    assert_eq!(last.unwrap().end, day(2025, 12, 1));
    // Winter in January began the December before.
    let january = Utc.with_ymd_and_hms(2027, 1, 10, 9, 0, 0).unwrap();
    let (_, winter) = split("this winter", &january);
    assert_eq!(winter.unwrap().start, day(2026, 12, 1));
}

#[test]
fn months_years_and_relative_days() {
    assert_eq!(
        read("receipts in march"),
        ("receipts".into(), Some((day(2026, 3, 1), day(2026, 3, 31))))
    );
    // With a year, that year's.
    assert_eq!(
        read("party december 2025").1,
        Some((day(2025, 12, 1), day(2025, 12, 31)))
    );
    assert_eq!(
        read("december").1,
        Some((day(2026, 12, 1), day(2026, 12, 31)))
    );
    assert_eq!(
        read("last december").1,
        Some((day(2025, 12, 1), day(2025, 12, 31)))
    );
    assert_eq!(
        read("october").1,
        Some((day(2026, 10, 1), day(2026, 10, 31)))
    );
    // Everyday words count only beside one that makes them a month.
    assert_eq!(read("you may need this").1, None);
    assert_eq!(read("march on").1, None);
    assert_eq!(read("in may").1, Some((day(2026, 5, 1), day(2026, 5, 31))));
    assert_eq!(
        read("May 2024").1,
        Some((day(2024, 5, 1), day(2024, 5, 31)))
    );
    assert_eq!(
        read("taxes 2024"),
        ("taxes".into(), Some((day(2024, 1, 1), day(2024, 12, 31))))
    );
    assert_eq!(read("today").1, Some((day(2026, 12, 4), day(2026, 12, 4))));
    assert_eq!(
        read("yesterday's meeting notes"),
        (
            "meeting notes".into(),
            Some((day(2026, 12, 3), day(2026, 12, 3)))
        )
    );
}

#[test]
fn calendar_units_and_spans() {
    // The week of 2026-12-04 began on Monday the 30th of November.
    assert_eq!(
        read("this week").1,
        Some((day(2026, 11, 30), day(2026, 12, 6)))
    );
    assert_eq!(
        read("last week").1,
        Some((day(2026, 11, 23), day(2026, 11, 29)))
    );
    assert_eq!(
        read("last month").1,
        Some((day(2026, 11, 1), day(2026, 11, 30)))
    );
    assert_eq!(
        read("last year").1,
        Some((day(2025, 1, 1), day(2025, 12, 31)))
    );
    assert_eq!(
        read("past 3 weeks").1,
        Some((day(2026, 11, 13), day(2026, 12, 4)))
    );
    assert_eq!(
        read("two months ago").1,
        Some((day(2026, 10, 1), day(2026, 10, 31)))
    );
    assert_eq!(
        read("3 days ago").1,
        Some((day(2026, 12, 1), day(2026, 12, 1)))
    );
    assert_eq!(
        read("last weekend").1,
        Some((day(2026, 11, 28), day(2026, 11, 29)))
    );
    // "since" runs to today.
    assert_eq!(
        read("contracts since march"),
        (
            "contracts".into(),
            Some((day(2026, 3, 1), day(2026, 12, 4)))
        )
    );
}

#[test]
fn nothing_named_leaves_the_words() {
    assert_eq!(
        read("  flight   confirmation "),
        ("flight confirmation".into(), None)
    );
    assert_eq!(read(""), (String::new(), None));
    assert_eq!(read("last"), ("last".into(), None));
    assert_eq!(read("order 12345").1, None);
    // A huge count is no date.
    assert_eq!(read("99999999 years ago").1, None);
    // Hostile input stays bounded.
    let long = "word ".repeat(10_000);
    assert_eq!(read(&long).0.split(' ').count(), MOST_WORDS);
}

#[test]
fn days_begin_in_the_time_zone_given() {
    let tz = FixedOffset::east_opt(9 * 3600).unwrap();
    let now = tz.with_ymd_and_hms(2026, 12, 4, 8, 0, 0).unwrap();
    let (_, p) = split("yesterday", &now);
    let p = p.unwrap();
    assert_eq!(
        p.start,
        tz.with_ymd_and_hms(2026, 12, 3, 0, 0, 0)
            .unwrap()
            .timestamp()
    );
    assert_eq!(p.end - p.start, 86_400);
    assert!(p.contains(p.start) && !p.contains(p.end));
}

#[test]
fn seasons_follow_the_hemisphere_of_the_time_zone() {
    assert_eq!(Hemisphere::of_zone("Australia/Sydney"), Hemisphere::South);
    assert_eq!(
        Hemisphere::of_zone("America/Argentina/Cordoba"),
        Hemisphere::South
    );
    assert_eq!(Hemisphere::of_zone("Pacific/Auckland"), Hemisphere::South);
    assert_eq!(
        Hemisphere::of_zone("Africa/Johannesburg"),
        Hemisphere::South
    );
    assert_eq!(Hemisphere::of_zone("Europe/Lisbon"), Hemisphere::North);
    assert_eq!(Hemisphere::of_zone("America/New_York"), Hemisphere::North);
    // A name that only starts like a southern one is not one.
    assert_eq!(Hemisphere::of_zone("NZX"), Hemisphere::North);
    assert_eq!(Hemisphere::of_zone(""), Hemisphere::North);
    let south = Reader {
        hemisphere: Hemisphere::South,
        labeller: None,
    };
    // In the south, autumn is March to May, and on 2026-12-04 summer has
    // begun.
    let (_, autumn) = split_with("last autumn", &now(), &south);
    let autumn = autumn.unwrap();
    assert_eq!(
        (autumn.start, autumn.end),
        (day(2026, 3, 1), day(2026, 6, 1))
    );
    let (_, summer) = split_with("this summer", &now(), &south);
    assert_eq!(summer.unwrap().start, day(2026, 12, 1));
    let (_, winter) = split_with("winter 2025", &now(), &south);
    let winter = winter.unwrap();
    assert_eq!(
        (winter.start, winter.end),
        (day(2025, 6, 1), day(2025, 9, 1))
    );
}

/// A stand-in for the date model: each white-space word labelled from a
/// small table, as the model labels them in its languages.
fn table_labels(text: &str) -> Vec<Labelled> {
    let table = [
        ("pasado", "LAST"),
        ("pasada", "LAST"),
        ("letzten", "LAST"),
        ("letztes", "LAST"),
        ("mes", "U_MONTH"),
        ("monat", "U_MONTH"),
        ("jahr", "U_YEAR"),
        ("semanas", "U_WEEK"),
        ("wochen", "U_WEEK"),
        ("hace", "AGO"),
        ("vor", "AGO"),
        ("dos", "W2"),
        ("zwei", "W2"),
        ("先", "LAST"),
        ("月", "U_MONTH"),
        ("2", "NUM"),
        ("週間", "U_WEEK"),
        ("前", "AGO"),
        ("marzo", "MAR"),
        ("ayer", "YESTERDAY"),
    ];
    let mut out = Vec::new();
    let mut at = 0;
    // Words, and CJK characters one at a time (a run of kana or kanji
    // that the table has whole stays whole).
    for word in text.split_whitespace() {
        let start = text[at..].find(word).unwrap() + at;
        at = start + word.len();
        let mut pieces: Vec<(usize, &str)> = vec![(start, word)];
        if word.chars().any(|c| ('\u{3040}'..='\u{9fff}').contains(&c))
            && !table.iter().any(|(w, _)| *w == word.to_lowercase())
        {
            pieces.clear();
            let mut i = 0;
            while i < word.len() {
                let rest = &word[i..];
                let len = table
                    .iter()
                    .filter(|(w, _)| rest.starts_with(w))
                    .map(|(w, _)| w.len())
                    .max()
                    .unwrap_or_else(|| rest.chars().next().unwrap().len_utf8());
                pieces.push((start + i, &word[i..i + len]));
                i += len;
            }
        }
        for (s, piece) in pieces {
            let lower = piece.to_lowercase();
            let label = table
                .iter()
                .find(|(w, _)| *w == lower)
                .map_or("O", |(_, l)| *l);
            out.push(Labelled {
                start: s,
                end: s + piece.len(),
                text: piece.to_owned(),
                label,
            });
        }
    }
    out
}

#[test]
fn other_languages_read_through_the_date_models_labels() {
    let reader = Reader {
        hemisphere: Hemisphere::North,
        labeller: Some(&table_labels),
    };
    let read = |q: &str| {
        let (rest, p) = split_with(q, &now(), &reader);
        (rest, p.map(|p| (p.start, p.end - 86_400)))
    };
    // "the month last", the article passed over.
    assert_eq!(
        read("factura del mes pasado"),
        (
            "factura del".into(),
            Some((day(2026, 11, 1), day(2026, 11, 30)))
        )
    );
    assert_eq!(
        read("Rechnung letzten Monat"),
        (
            "Rechnung".into(),
            Some((day(2026, 11, 1), day(2026, 11, 30)))
        )
    );
    assert_eq!(
        read("letztes Jahr").1,
        Some((day(2025, 1, 1), day(2025, 12, 31)))
    );
    // "ago two weeks".
    assert_eq!(
        read("vuelo hace dos semanas"),
        ("vuelo".into(), Some((day(2026, 11, 16), day(2026, 11, 22))))
    );
    assert_eq!(read("vor zwei Wochen").1, read("two weeks ago").1);
    // Seasons in other languages, beside a word that makes them one.
    assert_eq!(
        read("reserva del otoño pasado"),
        (
            "reserva del".into(),
            Some((day(2026, 9, 1), day(2026, 11, 30)))
        )
    );
    assert_eq!(
        read("im Herbst").1,
        Some((day(2026, 9, 1), day(2026, 11, 30)))
    );
    assert_eq!(
        read("Herbst 2024").1,
        Some((day(2024, 9, 1), day(2024, 11, 30)))
    );
    assert_eq!(
        read("Herbst Rechnung").1,
        None,
        "a season alone stays a word"
    );
    assert_eq!(read("estate agent").1, None);
    // Written without spaces: "先月の請求書", "2週間前".
    assert_eq!(
        read("先月の請求書"),
        (
            "の請求書".into(),
            Some((day(2026, 11, 1), day(2026, 11, 30)))
        )
    );
    assert_eq!(read("2週間前").1, read("two weeks ago").1);
    assert_eq!(
        read("en marzo").1,
        Some((day(2026, 3, 1), day(2026, 3, 31)))
    );
    assert_eq!(read("ayer").1, Some((day(2026, 12, 3), day(2026, 12, 3))));
    // English still reads as before.
    assert_eq!(
        read("flight confirmation from last autumn").0,
        "flight confirmation"
    );
    // Labels that don't fall on the query's characters are passed over.
    let broken = |_: &str| {
        vec![Labelled {
            start: 1,
            end: 99,
            text: "x".into(),
            label: "LAST",
        }]
    };
    let reader = Reader {
        hemisphere: Hemisphere::North,
        labeller: Some(&broken),
    };
    assert_eq!(split_with("é last month", &now(), &reader).0, "é");
}

/// The published date model labels the words of other languages as the
/// reader needs: the same periods as in English.
#[test]
fn the_date_model_reads_periods_in_other_languages() {
    use crate::manage::local_ai::{runtime::NativeTagger, test_model, when};
    let parser = when::Parser::new(NativeTagger::load(&test_model("tbs-v1.bin")).unwrap());
    let label = |text: &str| -> Vec<Labelled> {
        parser
            .label(text)
            .into_iter()
            .map(|(t, label, _)| Labelled {
                start: t.start,
                end: t.end,
                text: t.text,
                label,
            })
            .collect()
    };
    let reader = Reader {
        hemisphere: Hemisphere::North,
        labeller: Some(&label),
    };
    let period = |q: &str| split_with(q, &now(), &reader).1;
    let last_month = split("last month", &now()).1;
    let two_weeks_ago = split("two weeks ago", &now()).1;
    let last_year = split("last year", &now()).1;
    let mut misses = Vec::new();
    for (q, want) in [
        ("factura del mes pasado", last_month),
        ("Rechnung letzten Monat", last_month),
        ("facture du mois dernier", last_month),
        ("vuelo hace dos semanas", two_weeks_ago),
        ("Flug vor zwei Wochen", two_weeks_ago),
        ("letztes Jahr", last_year),
        ("el año pasado", last_year),
        ("ayer", split("yesterday", &now()).1),
        ("gestern", split("yesterday", &now()).1),
        ("先月の請求書", last_month),
        ("2週間前のフライト", two_weeks_ago),
        ("去年", last_year),
        ("上个月的发票", last_month),
        ("в прошлом месяце", last_month),
    ] {
        if period(q) != want {
            misses.push(q);
        }
    }
    for q in &misses {
        let labels: Vec<_> = label(q).into_iter().map(|l| (l.text, l.label)).collect();
        eprintln!("not read: {q}: {labels:?}");
    }
    assert!(misses.is_empty(), "{misses:?}");
    // And what it reads is taken out of the words searched for.
    assert_eq!(
        split_with("Rechnung letzten Monat", &now(), &reader).0,
        "Rechnung"
    );
    assert_eq!(
        split_with("2週間前のフライト", &now(), &reader).0,
        "フライト"
    );
    // English is read as without it.
    assert_eq!(
        split_with("flight confirmation from last autumn", &now(), &reader),
        split("flight confirmation from last autumn", &now())
    );
}
