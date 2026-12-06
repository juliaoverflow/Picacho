//! When a search by meaning says the mail came: "last autumn", "in March",
//! "two weeks ago", "since 2024". A sentence embedding knows what a flight
//! confirmation is, but not when "last autumn" was, so the time is read
//! here, taken out of what the model reads, and becomes a range of dates
//! the mail must be in (`Period`).
//!
//! The words are read in English; in other languages where the date model
//! is installed (Local AI's Understand typed dates, `local_ai::when`), its
//! labels say what each word means (`Reader::labeller`: "pasado" and
//! "letzten" are LAST, "mes" and "Monat" months, "前" ago), so "el otoño
//! pasado", "vor zwei Wochen" and "先月" read as "last autumn", "two weeks
//! ago" and "last month" do; the orders those languages write them in
//! ("month last", "ago two weeks") are read too, as are season names in
//! the languages Picacho is translated into (`season`). Seasons are
//! meteorological, in the hemisphere this computer's time zone is in
//! (`Hemisphere::here`): autumn is September to November in the north,
//! March to May in the south. Words that are also everyday words ("may",
//! "march", "fall", "estate"…) count as dates only beside a word that
//! makes them one ("in May", "last fall", "March 2025"). One period is read
//! (the first); the rest of the words are left as they were.
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone};

/// The most words looked at: a search is a few words, and nothing longer
/// costs more.
const MOST_WORDS: usize = 64;

/// A range of time, in Unix seconds: from `start`, up to (not including)
/// `end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    pub start: i64,
    pub end: i64,
}

impl Period {
    /// Whether `at` (Unix seconds) is within it.
    pub fn contains(&self, at: i64) -> bool {
        self.start <= at && at < self.end
    }
}

/// Which half of the world seasons are told for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hemisphere {
    #[default]
    North,
    South,
}

/// Time zones south of the equator (by name, or by the start of it where
/// it ends in `/`), where seasons fall the other way round. Zones near the
/// equator are left north: their seasons are wet and dry, not these.
const SOUTHERN_ZONES: &[&str] = &[
    "Australia/",
    "Antarctica/",
    "NZ",
    "Pacific/Auckland",
    "Pacific/Chatham",
    "Pacific/Fiji",
    "Pacific/Tongatapu",
    "Pacific/Apia",
    "Pacific/Noumea",
    "Pacific/Norfolk",
    "Pacific/Easter",
    "Pacific/Rarotonga",
    "Pacific/Tahiti",
    "America/Argentina/",
    "America/Buenos_Aires",
    "America/Cordoba",
    "America/Santiago",
    "America/Punta_Arenas",
    "Chile/",
    "America/Sao_Paulo",
    "America/Campo_Grande",
    "America/Cuiaba",
    "Brazil/East",
    "America/Montevideo",
    "America/Asuncion",
    "America/La_Paz",
    "America/Lima",
    "Africa/Johannesburg",
    "Africa/Maseru",
    "Africa/Mbabane",
    "Africa/Windhoek",
    "Africa/Gaborone",
    "Africa/Maputo",
    "Africa/Harare",
    "Africa/Lusaka",
    "Africa/Blantyre",
    "Africa/Lubumbashi",
    "Indian/Antananarivo",
    "Indian/Mauritius",
    "Indian/Reunion",
    "Atlantic/Stanley",
];

impl Hemisphere {
    /// The hemisphere of IANA time zone `zone` ("Australia/Sydney").
    pub fn of_zone(zone: &str) -> Hemisphere {
        let southern = SOUTHERN_ZONES.iter().any(|z| match z.strip_suffix('/') {
            Some(_) => zone.starts_with(z),
            None => zone == *z,
        });
        if southern {
            Hemisphere::South
        } else {
            Hemisphere::North
        }
    }

    /// The hemisphere of this computer's time zone (the north where it
    /// can't be told).
    pub fn here() -> Hemisphere {
        iana_time_zone::get_timezone()
            .map(|zone| Hemisphere::of_zone(&zone))
            .unwrap_or_default()
    }
}

/// A word the date model labelled in a query: where it is (bytes), its
/// text as the model read it (digits of any script as ASCII ones), and
/// what it means (`local_ai::when::LABELS`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labelled {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub label: &'static str,
}

/// The date model's labels for a query (`Reader::labeller`).
pub type Labeller<'a> = dyn Fn(&str) -> Vec<Labelled> + 'a;

/// How a query's words are read.
#[derive(Clone, Copy, Default)]
pub struct Reader<'a> {
    pub hemisphere: Hemisphere,
    /// The date model's labels for a query, where it is installed: words
    /// in any of its languages then mean what their labels say.
    pub labeller: Option<&'a Labeller<'a>>,
}

/// A word of the query: where it is (bytes), what it means as an English
/// word, and whether it is a small word that may stand between the parts
/// of a time in other languages ("el", "der", "个").
#[derive(Clone, Debug)]
struct Word {
    start: usize,
    end: usize,
    meaning: String,
    filler: bool,
}

/// The words of `query`, split at white space (at most `MOST_WORDS`).
fn plain_words(query: &str) -> Vec<Word> {
    let mut out = Vec::new();
    let mut start = None;
    for (at, c) in query
        .char_indices()
        .chain(std::iter::once((query.len(), ' ')))
    {
        match (c.is_whitespace(), start) {
            (true, Some(s)) => {
                out.push(Word {
                    start: s,
                    end: at,
                    meaning: normalize(&query[s..at]),
                    filler: false,
                });
                start = None;
                if out.len() >= MOST_WORDS {
                    break;
                }
            }
            (false, None) => start = Some(at),
            _ => {}
        }
    }
    out
}

/// The English word a date model label stands for, where the period reader
/// reads it (numbers by their digits).
fn label_meaning(label: &str, text: &str) -> Option<String> {
    let word = match label {
        "TODAY" => "today",
        "YESTERDAY" => "yesterday",
        "JAN" => "january",
        "FEB" => "february",
        "MAR" => "march",
        "APR" => "april",
        "MAY" => "may",
        "JUN" => "june",
        "JUL" => "july",
        "AUG" => "august",
        "SEP" => "september",
        "OCT" => "october",
        "NOV" => "november",
        "DEC" => "december",
        "U_DAY" => "day",
        "U_WEEK" => "week",
        "U_MONTH" => "month",
        "U_YEAR" => "year",
        "WEEKEND" => "weekend",
        "A" => "a",
        "NEXT" => "next",
        "THIS" => "this",
        "LAST" => "last",
        "AGO" => "ago",
        "IN" => "in",
        "FROM" => "from",
        "AFTER" => "after",
        "NUM" => return Some(text.to_owned()),
        w if w.starts_with('W') => return w[1..].parse::<u32>().ok().map(|n| n.to_string()),
        _ => return None,
    };
    Some(word.to_owned())
}

/// The words of `query` as the date model labelled them: each labelled
/// token (a run of tokens of one label as one word: "pasado" "mañana",
/// "明" "天") with its meaning, the rest as they are; then whatever it
/// didn't read, split at white space. Labels that don't fall on `query`'s
/// characters, in order, are passed over.
fn labelled_words(query: &str, labels: &[Labelled]) -> Vec<Word> {
    let mut out: Vec<(Word, &'static str)> = Vec::new();
    let mut covered = 0;
    for l in labels {
        if l.start < covered
            || l.start >= l.end
            || l.end > query.len()
            || !query.is_char_boundary(l.start)
            || !query.is_char_boundary(l.end)
        {
            continue;
        }
        covered = l.end;
        let text = l.text.as_str();
        let numeric = l.label == "NUM" || l.label.starts_with('W');
        if let Some((last, label)) = out.last_mut()
            && *label == l.label
            && l.label != "O"
            && !numeric
        {
            last.end = l.end;
            continue;
        }
        let lower = normalize(text);
        let meaning = label_meaning(l.label, text).unwrap_or_else(|| lower.clone());
        let filler = l.label == "O"
            && !understood(&lower)
            && lower.chars().count() <= 3
            && !lower.chars().any(|c| c.is_ascii_digit());
        out.push((
            Word {
                start: l.start,
                end: l.end,
                meaning,
                filler,
            },
            l.label,
        ));
        if out.len() >= MOST_WORDS {
            break;
        }
    }
    let mut words: Vec<Word> = out.into_iter().map(|(w, _)| w).collect();
    let room = MOST_WORDS.saturating_sub(words.len());
    words.extend(
        plain_words(&query[covered..])
            .into_iter()
            .take(room)
            .map(|w| Word {
                start: w.start + covered,
                end: w.end + covered,
                ..w
            }),
    );
    words
}

/// `query` without the time it names, and that time; the query as it was
/// (its words joined by single spaces) where it names none. `now` decides
/// what "last" and "this" mean, in its time zone. English words, and the
/// northern hemisphere's seasons (`split_with` reads others).
#[cfg_attr(not(test), allow(dead_code))]
pub fn split<Tz: TimeZone>(query: &str, now: &DateTime<Tz>) -> (String, Option<Period>) {
    split_with(query, now, &Reader::default())
}

/// `split`, the words read by `reader`.
pub fn split_with<Tz: TimeZone>(
    query: &str,
    now: &DateTime<Tz>,
    reader: &Reader,
) -> (String, Option<Period>) {
    let words = match reader.labeller {
        Some(label) => labelled_words(query, &label(query)),
        None => plain_words(query),
    };
    // What's left, its white space runs one space (at most `MOST_WORDS`).
    let tidy = |text: &str| {
        text.split_whitespace()
            .take(MOST_WORDS)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let today = now.date_naive();
    for start in 0..words.len() {
        if words[start].filler {
            continue;
        }
        // The words from here on, small words between them passed over
        // (remembering where each meaningful one is).
        let at: Vec<usize> = (start..words.len())
            .filter(|&i| !words[i].filler)
            .take(6)
            .collect();
        let meanings: Vec<String> = at.iter().map(|&i| words[i].meaning.clone()).collect();
        let before = (0..start)
            .rev()
            .find(|&i| !words[i].filler)
            .filter(|&i| connector(&words[i].meaning).is_some());
        let since = before.and_then(|i| connector(&words[i].meaning));
        let Some((len, range)) = read_at(&meanings, today, since.is_some(), reader.hemisphere)
        else {
            continue;
        };
        // A connector before it goes with it ("from last autumn").
        let from = before.unwrap_or(start);
        let to = at[len - 1];
        let (first, last) = range;
        let last = if since == Some(true) { today } else { last };
        if first > last {
            continue;
        }
        let tz = now.timezone();
        let period = Period {
            start: day_start(&tz, first),
            end: day_start(&tz, last + Duration::days(1)),
        };
        // The time cut out of the text as written (words of scripts
        // without spaces stay together).
        let rest = format!(
            "{} {}",
            &query[..words[from].start],
            &query[words[to].end..]
        );
        return (tidy(&rest), Some(period));
    }
    (tidy(query), None)
}

/// A word lowercased, without the punctuation around it or a possessive
/// ("yesterday's").
fn normalize(word: &str) -> String {
    let word = word.trim_matches(|c: char| !c.is_alphanumeric());
    let word = word
        .strip_suffix("'s")
        .or_else(|| word.strip_suffix("\u{2019}s"))
        .unwrap_or(word);
    word.to_lowercase()
}

/// Whether the period reader reads `word` (lowercased) as part of a time.
fn understood(word: &str) -> bool {
    count(word).is_some()
        || unit(word).is_some()
        || which(word).is_some()
        || month(word).is_some()
        || season(word).is_some()
        || connector(word).is_some()
        || matches!(word, "ago" | "today" | "yesterday" | "weekend")
}

/// Whether `word` (lowercased) joins a time to a search ("from last
/// autumn", "in May"), and whether it means from then on ("since").
fn connector(word: &str) -> Option<bool> {
    match word {
        // English, then the same in German, Spanish, Portuguese, French,
        // Italian and Russian.
        "since" | "after" | "seit" | "desde" | "depuis" | "dal" | "dalla" => Some(true),
        "from" | "in" | "during" | "around" | "over" | "of" | "on" | "within" | "im" | "en"
        | "em" | "no" | "na" | "dans" | "durante" | "während" | "pendant" | "nel" | "nella"
        | "в" | "во" => Some(false),
        _ => None,
    }
}

/// The start of `day` in `tz` (its first moment that exists, where the
/// clocks change at midnight).
fn day_start<Tz: TimeZone>(tz: &Tz, day: NaiveDate) -> i64 {
    let midnight = day.and_hms_opt(0, 0, 0).unwrap_or_default();
    match tz.from_local_datetime(&midnight).earliest() {
        Some(t) => t.timestamp(),
        None => tz
            .from_local_datetime(&(midnight + Duration::hours(1)))
            .earliest()
            .map_or_else(|| midnight.and_utc().timestamp(), |t| t.timestamp()),
    }
}

/// Which of "last", "this" and the like comes first.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Which {
    /// None: the latest that has begun.
    Latest,
    /// "last", "previous", "past": the latest that has ended.
    Last,
    /// "this", "current": the one now, or this year's.
    This,
}

fn which(word: &str) -> Option<Which> {
    match word {
        "last" | "previous" | "past" | "prior" => Some(Which::Last),
        "this" | "current" => Some(Which::This),
        _ => None,
    }
}

/// A count written as a number or a word (up to twelve).
fn count(word: &str) -> Option<i64> {
    if let Ok(n) = word.parse::<i64>() {
        return (1..=1000).contains(&n).then_some(n);
    }
    let words = [
        "a", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    words
        .iter()
        .position(|w| *w == word)
        .map(|i| (i as i64).max(1))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
    Day,
    Week,
    Month,
    Year,
}

fn unit(word: &str) -> Option<Unit> {
    match word {
        "day" | "days" => Some(Unit::Day),
        "week" | "weeks" => Some(Unit::Week),
        "month" | "months" => Some(Unit::Month),
        "year" | "years" => Some(Unit::Year),
        _ => None,
    }
}

/// A year written out, within what mail could be from.
fn year(word: &str) -> Option<i32> {
    let y: i32 = word.parse().ok().filter(|_| word.len() == 4)?;
    (1970..=2200).contains(&y).then_some(y)
}

/// A month's name or its abbreviation, and whether it is also an everyday
/// word (counted as a month only beside another that makes it one).
fn month(word: &str) -> Option<(u32, bool)> {
    let months: [(&[&str], bool); 12] = [
        (&["january", "jan"], false),
        (&["february", "feb"], false),
        (&["march", "mar"], true),
        (&["april", "apr"], false),
        (&["may"], true),
        (&["june", "jun"], false),
        (&["july", "jul"], false),
        (&["august", "aug"], false),
        (&["september", "sep", "sept"], false),
        (&["october", "oct"], false),
        (&["november", "nov"], false),
        (&["december", "dec"], false),
    ];
    months
        .iter()
        .enumerate()
        .find_map(|(i, (names, everyday))| {
            names.contains(&word).then(|| {
                // Abbreviations are everyday words too ("mar", "dec").
                (
                    i as u32 + 1,
                    *everyday || word.len() <= 4 && names[0] != word,
                )
            })
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

/// A season's name, and whether it is also an everyday word ("fall"): in
/// English, and in the languages Picacho is translated into (German,
/// Spanish, French, Portuguese, Italian, Russian, Japanese, Chinese,
/// Arabic, Hebrew), which count as seasons only beside a word that makes
/// them one, as "fall" does ("estate" is Italian's summer and English's
/// property).
fn season(word: &str) -> Option<(Season, bool)> {
    let found = match word {
        "spring" => (Season::Spring, false),
        "summer" => (Season::Summer, false),
        "autumn" => (Season::Autumn, false),
        "fall" => (Season::Autumn, true),
        "winter" => (Season::Winter, false),
        "frühling" | "frühjahr" | "primavera" | "printemps" | "весна" | "весной" | "весну"
        | "春" | "الربيع" | "ربيع" | "אביב" => (Season::Spring, true),
        "sommer" | "verano" | "verão" | "été" | "estate" | "лето" | "летом" | "夏" | "الصيف"
        | "صيف" | "קיץ" => (Season::Summer, true),
        "herbst" | "otoño" | "outono" | "automne" | "autunno" | "осень" | "осенью" | "秋"
        | "الخريف" | "خريف" | "סתיו" => (Season::Autumn, true),
        "invierno" | "inverno" | "hiver" | "зима" | "зимой" | "зиму" | "冬" | "الشتاء" | "شتاء"
        | "חורף" => (Season::Winter, true),
        _ => return None,
    };
    Some(found)
}

impl Season {
    /// The month it begins in, in `hemisphere` (the south's six months on).
    fn first_month(self, hemisphere: Hemisphere) -> u32 {
        let north = match self {
            Season::Spring => 3,
            Season::Summer => 6,
            Season::Autumn => 9,
            Season::Winter => 12,
        };
        match hemisphere {
            Hemisphere::North => north,
            Hemisphere::South => (north + 5) % 12 + 1,
        }
    }
    /// Its days that begin in `year` (from December, running into the next).
    fn in_year(self, year: i32, hemisphere: Hemisphere) -> Option<(NaiveDate, NaiveDate)> {
        let first = NaiveDate::from_ymd_opt(year, self.first_month(hemisphere), 1)?;
        let next = first.checked_add_months(chrono::Months::new(3))?;
        Some((first, next.pred_opt()?))
    }
}

/// The days of month `m` of `year`.
fn month_days(year: i32, m: u32) -> Option<(NaiveDate, NaiveDate)> {
    let first = NaiveDate::from_ymd_opt(year, m, 1)?;
    let next = first.checked_add_months(chrono::Months::new(1))?;
    Some((first, next.pred_opt()?))
}

/// Of the yearly ranges `of(year)`, the one `which` names, as of `today`.
fn yearly(
    today: NaiveDate,
    which: Which,
    of: impl Fn(i32) -> Option<(NaiveDate, NaiveDate)>,
) -> Option<(NaiveDate, NaiveDate)> {
    let y = today.year();
    match which {
        // The latest begun by today (this one, where it's now).
        Which::Latest => (y - 1..=y + 1)
            .rev()
            .filter_map(&of)
            .find(|(first, _)| *first <= today),
        // The latest over before today.
        Which::Last => (y - 2..=y)
            .rev()
            .filter_map(&of)
            .find(|(_, last)| *last < today),
        // The one now, else this year's.
        Which::This => (y - 1..=y)
            .filter_map(&of)
            .find(|(first, last)| *first <= today && today <= *last)
            .or_else(|| of(y)),
    }
}

/// The period at the start of `words` (their meanings, lowercased): how
/// many words it takes, and its first and last day. `connected`: a
/// connector comes before it, which makes everyday words dates ("in
/// May"). Read in English's order, and in the orders other languages
/// write the same: "month last" ("el mes pasado"), "ago two weeks" ("vor
/// zwei Wochen", "hace dos semanas").
fn read_at(
    words: &[String],
    today: NaiveDate,
    connected: bool,
    hemisphere: Hemisphere,
) -> Option<(usize, (NaiveDate, NaiveDate))> {
    let w = |i: usize| words.get(i).map(String::as_str).unwrap_or("");
    // Another language's order, read as English's.
    let reordered = |order: &[usize]| {
        let swapped: Vec<String> = order.iter().map(|&i| w(i).to_owned()).collect();
        read_english(&swapped, today, connected, hemisphere).filter(|(n, _)| *n == order.len())
    };
    let named = |word: &str| {
        unit(word).is_some_and(|_| !word.ends_with('s'))
            || season(word).is_some()
            || month(word).is_some()
            || word == "weekend"
    };
    if which(w(1)).is_some() && named(w(0)) {
        return reordered(&[1, 0]);
    }
    if w(0) == "ago" && count(w(1)).is_some() && unit(w(2)).is_some() {
        return reordered(&[1, 2, 0]);
    }
    // "2 weeks before" (Japanese and Chinese 前, which the date model may
    // call LAST): ago. English never writes "2 weeks last".
    if count(w(0)).is_some() && unit(w(1)).is_some() && which(w(2)) == Some(Which::Last) {
        let ago: Vec<String> = vec![w(0).to_owned(), w(1).to_owned(), "ago".to_owned()];
        return read_english(&ago, today, connected, hemisphere).filter(|(n, _)| *n == 3);
    }
    read_english(words, today, connected, hemisphere)
}

/// `read_at` in English's order.
fn read_english(
    words: &[String],
    today: NaiveDate,
    connected: bool,
    hemisphere: Hemisphere,
) -> Option<(usize, (NaiveDate, NaiveDate))> {
    let w = |i: usize| words.get(i).map(String::as_str).unwrap_or("");
    match w(0) {
        "today" => return Some((1, (today, today))),
        "yesterday" => {
            let d = today.pred_opt()?;
            return Some((1, (d, d)));
        }
        _ => {}
    }
    // "last week", "this month", "past year", "last weekend".
    if let Some(which) = which(w(0)) {
        if w(1) == "weekend" {
            let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
            let saturday = match which {
                Which::This => monday + Duration::days(5),
                _ => monday - Duration::days(2),
            };
            return Some((2, (saturday, saturday + Duration::days(1))));
        }
        if let Some(u) = unit(w(1)).filter(|_| !w(1).ends_with('s')) {
            return Some((2, calendar_unit(today, u, which)?));
        }
        // "last 3 weeks", "past two months".
        if which == Which::Last
            && let (Some(n), Some(u)) = (count(w(1)), unit(w(2)))
        {
            return Some((3, (back(today, u, n)?, today)));
        }
    }
    // "3 weeks ago", "a month ago".
    if let (Some(n), Some(u), "ago") = (count(w(0)), unit(w(1)), w(2)) {
        let at = back(today, u, n)?;
        let range = match u {
            Unit::Day => (at, at),
            Unit::Week => calendar_unit(at, u, Which::This)?,
            Unit::Month => month_days(at.year(), at.month())?,
            Unit::Year => (
                NaiveDate::from_ymd_opt(at.year(), 1, 1)?,
                NaiveDate::from_ymd_opt(at.year(), 12, 31)?,
            ),
        };
        return Some((3, range));
    }
    // A season or a month: "last autumn", "this summer", "winter 2025",
    // "last march", "october", "may 2024".
    let (qualified, skip) = match which(w(0)) {
        Some(which) => (Some(which), 1),
        None => (None, 0),
    };
    let named = w(skip);
    let after = w(skip + 1);
    let year_after = year(after);
    if let Some((season, everyday)) = season(named) {
        if everyday && qualified.is_none() && year_after.is_none() && !connected {
            return None;
        }
        return Some(match year_after {
            Some(y) => (skip + 2, season.in_year(y, hemisphere)?),
            None => (
                skip + 1,
                yearly(today, qualified.unwrap_or(Which::Latest), |y| {
                    season.in_year(y, hemisphere)
                })?,
            ),
        });
    }
    if let Some((m, everyday)) = month(named) {
        if everyday && qualified.is_none() && year_after.is_none() && !connected {
            return None;
        }
        return Some(match year_after {
            Some(y) => (skip + 2, month_days(y, m)?),
            None => (
                skip + 1,
                yearly(today, qualified.unwrap_or(Which::Latest), |y| {
                    month_days(y, m)
                })?,
            ),
        });
    }
    // A year: "2024".
    if qualified.is_none()
        && let Some(y) = year(named)
    {
        return Some((
            1,
            (
                NaiveDate::from_ymd_opt(y, 1, 1)?,
                NaiveDate::from_ymd_opt(y, 12, 31)?,
            ),
        ));
    }
    None
}

/// The calendar week (from Monday), month or year `which` names, as of
/// `today` (`Which::Latest` is this one; "last week" and "past week" the
/// one before).
fn calendar_unit(today: NaiveDate, u: Unit, which: Which) -> Option<(NaiveDate, NaiveDate)> {
    let this = match u {
        Unit::Day => (today, today),
        Unit::Week => {
            let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
            (monday, monday + Duration::days(6))
        }
        Unit::Month => month_days(today.year(), today.month())?,
        Unit::Year => (
            NaiveDate::from_ymd_opt(today.year(), 1, 1)?,
            NaiveDate::from_ymd_opt(today.year(), 12, 31)?,
        ),
    };
    if which != Which::Last {
        return Some(this);
    }
    Some(match u {
        Unit::Day => (today.pred_opt()?, today.pred_opt()?),
        Unit::Week => (this.0 - Duration::days(7), this.0 - Duration::days(1)),
        Unit::Month => {
            let before = this.0.pred_opt()?;
            month_days(before.year(), before.month())?
        }
        Unit::Year => (
            NaiveDate::from_ymd_opt(today.year() - 1, 1, 1)?,
            NaiveDate::from_ymd_opt(today.year() - 1, 12, 31)?,
        ),
    })
}

/// `n` units before `today`.
fn back(today: NaiveDate, u: Unit, n: i64) -> Option<NaiveDate> {
    let months = |m: i64| u32::try_from(m).ok().map(chrono::Months::new);
    match u {
        Unit::Day => today.checked_sub_signed(Duration::days(n)),
        Unit::Week => today.checked_sub_signed(Duration::weeks(n)),
        Unit::Month => today.checked_sub_months(months(n)?),
        Unit::Year => today.checked_sub_months(months(n.checked_mul(12)?)?),
    }
}

#[cfg(test)]
#[path = "period_tests.rs"]
mod tests;
