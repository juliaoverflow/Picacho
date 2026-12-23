//! The interface's text, in the reader's language (i18n).
//!
//! Every sentence Picacho shows is a Fluent message (projectfluent.org) in
//! `locales/<language>/*.ftl`, named by an id: `t!("settings-section-general")`
//! is its text, and `t!("notify-new-messages", count = n)` fills in its
//! variables (and picks its plural form, by the language's own rules).
//! English (`locales/en`) is the source and the fallback: a message a
//! translation lacks is shown in English, never as its id.
//!
//! The language is the system's, unless Settings → General → Language
//! chooses one (`set_preference`, the `language` preference). Mail Picacho
//! writes (quotes, invitations, read receipts) is in the interface's
//! language too, unless Settings chooses another for it (`in_outgoing`, the
//! `outgoing-language` preference). Text without
//! variables is kept once per language, so `t!("id")` is a `&'static str`
//! and fits wherever a literal did.
//!
//! Picacho is translated throughout into Spanish (`locales/es`), German
//! (`locales/de`), Japanese and Traditional Chinese: with English, the
//! languages of `catalog::COMPLETE`, the only ones chosen from the system's.
//! French, Brazilian Portuguese, Simplified Chinese, Arabic and Hebrew are
//! community translations
//! under way (translated on Weblate, see docs/TRANSLATING.md): Settings
//! offers them with how much is translated (`translated_percent`), and
//! English shows where they lack a message. Adding a language: a folder in
//! `locales/` with every file English has (each may start with only its
//! header), a `files!` constant for it in `catalog.rs` listed in
//! `catalog::LANGUAGES` with its name in `catalog::NAMES`, and the
//! platforms' lists of languages (`the_platforms_list_the_languages_picacho_has`).
//! A translation joins `catalog::COMPLETE` once it has every message and
//! the platforms' own words (`every_complete_language_has_the_platforms_own_words`).
//! The tests check that every id the code names exists in English, that
//! every English message is used, and that each translation has only
//! English's messages (every one, where complete), with no variable
//! English lacks, the same variant keys where they aren't plural forms,
//! and dates chrono can write. `scripts/l10n/coverage.py` reports each
//! language's coverage, and CI runs it.
//!
//! Right-to-left languages (Arabic, Hebrew, Persian, Urdu…) lay the whole
//! interface out mirrored: `direction` is the shown language's, unless
//! Settings → General → Layout direction chooses one (`set_direction`, the
//! `layout-direction` preference), and the window follows it (GPUI's
//! `App::set_layout_direction`). A message's variables are isolated from the
//! text around them (Unicode's FSI…PDI, as Fluent does), so a sender's
//! Hebrew name keeps its place in an English sentence and an email address
//! keeps its own in an Arabic one; text that reads left to right
//! throughout loses the marks again (`settle_isolation`), so it's exactly
//! what it was before, and text Picacho writes for others (`in_outgoing`,
//! `in_language`, `in_source`) never carries them.

/// The text of message `id`, or, with `name = value` pairs, the message
/// with its variables filled in (a `String`).
macro_rules! t {
    ($id:literal) => {
        $crate::i18n::text($id)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::format(
            $id,
            &[$((stringify!($name), $crate::i18n::Arg::arg(&$value))),+],
        )
    };
}

mod catalog;
pub mod dates;
pub mod regions;
#[cfg(test)]
mod tests;

use fluent_bundle::{FluentArgs, FluentResource, FluentValue, concurrent::FluentBundle};
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex, RwLock},
};
use unic_langid::LanguageIdentifier;

/// The preference naming the chosen language ("" or none: the system's).
pub const PREFERENCE: &str = "language";

/// The preference naming the language of mail Picacho writes ("" or none:
/// the interface's).
pub const OUTGOING_PREFERENCE: &str = "outgoing-language";

/// The preference choosing the interface's layout direction: "ltr", "rtl",
/// or "" (or none) for the shown language's.
pub const DIRECTION_PREFERENCE: &str = "layout-direction";

/// The direction the interface is laid out in, and its text reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    LeftToRight,
    RightToLeft,
}

impl Direction {
    pub fn is_rtl(self) -> bool {
        self == Self::RightToLeft
    }
}

/// What Settings chose for the layout direction: 0 the language's, 1 left
/// to right, 2 right to left.
#[cfg(not(test))]
static DIRECTION_CHOICE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

#[cfg(test)]
thread_local! {
    /// Tests run side by side, each with windows of its own: each test's
    /// choice is its thread's.
    static DIRECTION_CHOICE: Cell<u8> = const { Cell::new(0) };
}

fn chosen_direction() -> u8 {
    #[cfg(not(test))]
    return DIRECTION_CHOICE.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    return DIRECTION_CHOICE.get();
}

fn choose_direction(choice: u8) {
    #[cfg(not(test))]
    DIRECTION_CHOICE.store(choice, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    DIRECTION_CHOICE.set(choice);
}

/// One language's messages, with English behind them.
struct Catalog {
    /// The language shown.
    language: &'static str,
    bundle: FluentBundle<FluentResource>,
    /// English's catalog, for messages the language lacks (`None` when it's
    /// English): shared, so each language doesn't parse English again.
    english: Option<Arc<Catalog>>,
    /// Text without variables, kept for the process's life (one per
    /// message shown, per language chosen).
    kept: Mutex<HashMap<&'static str, &'static str>>,
    /// Loaded for one `in_language` alone, and dropped after it (not in
    /// `LOADED`): its texts are kept in `INTERNED`, once each, rather than
    /// anew each time it is loaded.
    transient: bool,
}

static CURRENT: LazyLock<RwLock<Arc<Catalog>>> =
    LazyLock::new(|| RwLock::new(loaded(system_language())));

/// The language of mail Picacho writes, when Settings chose one.
static OUTGOING: RwLock<Option<&'static str>> = RwLock::new(None);

/// The languages loaded so far, each once for the process's life.
static LOADED: LazyLock<Mutex<HashMap<&'static str, Arc<Catalog>>>> = LazyLock::new(Mutex::default);

/// `language`'s catalog, loaded the first time it's asked for (with
/// English's, which it falls back on).
fn loaded(language: &'static str) -> Arc<Catalog> {
    let mut all = LOADED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(catalog) = all.get(language) {
        return catalog.clone();
    }
    let english = (language != catalog::SOURCE).then(|| {
        all.entry(catalog::SOURCE)
            .or_insert_with(|| Arc::new(Catalog::load(catalog::SOURCE, None)))
            .clone()
    });
    let catalog = Arc::new(Catalog::load(language, english));
    all.insert(language, catalog.clone());
    catalog
}

/// `language`'s catalog: the one loaded, if it is, else one loaded for the
/// caller alone and dropped with it. A language read once (each language's
/// desktop entry, the reply lines `composing` reads back) doesn't keep its
/// whole catalog parsed for the process's life.
fn loaded_or_transient(language: &'static str) -> Arc<Catalog> {
    let all = LOADED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(catalog) = all.get(language) {
        return catalog.clone();
    }
    drop(all);
    let english = (language != catalog::SOURCE).then(|| loaded(catalog::SOURCE));
    let mut catalog = Catalog::load(language, english);
    catalog.transient = true;
    Arc::new(catalog)
}

/// Texts of transient catalogs (`Catalog::transient`), each kept once, with
/// the message each was (for `reword`).
static INTERNED: LazyLock<Mutex<HashMap<&'static str, &'static str>>> =
    LazyLock::new(Mutex::default);

thread_local! {
    /// The language this thread shows instead of the chosen one, inside
    /// `in_source` or `in_language`.
    static OVERRIDE: RefCell<Option<Arc<Catalog>>> = const { RefCell::new(None) };
    /// How deep this thread is in writing text for others to read (mail,
    /// the system's lists): text without isolation marks.
    static PLAIN: Cell<u32> = const { Cell::new(0) };
}

fn current() -> Arc<Catalog> {
    if let Some(catalog) = OVERRIDE.with_borrow(Option::clone) {
        return catalog;
    }
    CURRENT.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// `f`'s result with every message in English (the source), whatever the
/// language shown: for text the system reads in English first, like a
/// desktop entry's keys without a language.
#[cfg_attr(not(any(target_os = "linux", target_os = "freebsd")), allow(dead_code))]
pub fn in_source<R>(f: impl FnOnce() -> R) -> R {
    with_catalog(loaded(catalog::SOURCE), f)
}

/// `f`'s result with every message in `language` (one of `languages()`'
/// codes; English where it lacks one): for text the system shows in its
/// reader's language, like the desktop entry's.
pub fn in_language<R>(language: &'static str, f: impl FnOnce() -> R) -> R {
    with_catalog(loaded_or_transient(language), f)
}

/// `f`'s result in each language Picacho has, English first: for reading
/// back text Picacho may have written in any of them (a reply's
/// "On …, … wrote:" line).
pub fn in_every_language<R>(f: impl Fn() -> R) -> Vec<R> {
    catalog::LANGUAGES
        .iter()
        .map(|&(code, _)| in_language(code, &f))
        .collect()
}

/// `f`'s result with every message in the language of mail Picacho writes:
/// what Settings chose for it, else the interface's.
pub fn in_outgoing<R>(f: impl FnOnce() -> R) -> R {
    let chosen = *OUTGOING.read().unwrap_or_else(|e| e.into_inner());
    match chosen {
        // Kept loaded: mail is written in it again and again.
        Some(language) => with_catalog(loaded(language), f),
        None => plainly(f),
    }
}

/// `f`'s result with messages written without isolation marks: for text
/// others read in software of their own (mail, the system's lists), where
/// the marks could show or get in the way of matching.
fn plainly<R>(f: impl FnOnce() -> R) -> R {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            PLAIN.set(PLAIN.get().saturating_sub(1));
        }
    }
    PLAIN.set(PLAIN.get().saturating_add(1));
    let _restore = Restore;
    f()
}

/// Writes mail in `chosen` (a language code; empty or `None`: the
/// interface's), from now on.
pub fn set_outgoing(chosen: Option<&str>) {
    let language = chosen
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .and_then(|c| negotiate([c], &codes()));
    *OUTGOING.write().unwrap_or_else(|e| e.into_inner()) = language;
}

fn with_catalog<R>(catalog: Arc<Catalog>, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<Arc<Catalog>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OVERRIDE.set(self.0.take());
        }
    }
    let _restore = Restore(OVERRIDE.replace(Some(catalog)));
    plainly(f)
}

/// The language shown: one of `catalog::LANGUAGES`' codes.
pub fn language() -> &'static str {
    current().language
}

/// The languages the person reads, most preferred first, as BCP 47 tags:
/// the system's list, with the interface's language first where Settings
/// chose one other than the system's. For picking among the languages a
/// message comes in (RFC 8255), which needn't be ones Picacho is
/// translated into.
pub fn reading_languages() -> Vec<String> {
    let shown = language();
    let system: Vec<String> = if cfg!(test) {
        Vec::new()
    } else {
        sys_locale::get_locales()
            .filter_map(|l| {
                let tag = l.split(['.', '@']).next()?.trim().replace('_', "-");
                (!tag.is_empty() && tag.len() <= MAX_TAG && tag != "C" && tag != "POSIX")
                    .then_some(tag)
            })
            .collect()
    };
    let mut out = Vec::with_capacity(system.len() + 1);
    if shown != system_language() {
        out.push(shown.to_owned());
    }
    out.extend(system);
    out.push(shown.to_owned());
    out
}

/// The languages Picacho can show: code and name (in that language).
#[allow(dead_code)]
pub fn languages() -> &'static [(&'static str, &'static str)] {
    &catalog::NAMES
}

/// Shows `chosen` (a language code; empty or `None` for the system's), from
/// now on. Views redraw with it at their next frame.
pub fn set_preference(chosen: Option<&str>) {
    let language = chosen
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .and_then(|c| negotiate([c], &codes()))
        .unwrap_or_else(system_language);
    if language == current().language {
        return;
    }
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = loaded(language);
}

/// Lays the interface out in `chosen` ("ltr" or "rtl"; anything else, or
/// `None`: the shown language's direction), from now on. The window
/// follows at `display`'s next `apply_layout_direction`.
pub fn set_direction(chosen: Option<&str>) {
    choose_direction(direction_choice_of(chosen));
}

/// What Settings chose for the layout direction: "ltr", "rtl", or "" for
/// the shown language's.
pub fn direction_choice() -> &'static str {
    direction_choice_name(chosen_direction())
}

/// The direction the interface is laid out in: Settings' choice, else the
/// shown language's.
pub fn direction() -> Direction {
    resolve_direction(chosen_direction(), current().language)
}

/// `DIRECTION_CHOICE`'s value for the preference `chosen`.
fn direction_choice_of(chosen: Option<&str>) -> u8 {
    match chosen.map(str::trim) {
        Some("ltr") => 1,
        Some("rtl") => 2,
        _ => 0,
    }
}

/// The preference's value for `DIRECTION_CHOICE`'s `choice`.
fn direction_choice_name(choice: u8) -> &'static str {
    match choice {
        1 => "ltr",
        2 => "rtl",
        _ => "",
    }
}

/// The direction for `DIRECTION_CHOICE`'s `choice` with `language` shown.
fn resolve_direction(choice: u8, language: &str) -> Direction {
    match choice {
        1 => Direction::LeftToRight,
        2 => Direction::RightToLeft,
        _ => language_direction(language),
    }
}

/// The direction `language` (a BCP 47 tag) is written in.
pub fn language_direction(language: &str) -> Direction {
    if catalog::is_right_to_left(language) {
        Direction::RightToLeft
    } else {
        Direction::LeftToRight
    }
}

/// Whether `text` has anything the Unicode Bidirectional Algorithm lays
/// out right to left: right-to-left letters, Arabic digits, or
/// right-to-left embeddings, overrides and isolates.
pub fn has_right_to_left(text: &str) -> bool {
    use unicode_bidi::BidiClass::*;
    !text.is_ascii()
        && text
            .chars()
            .any(|c| matches!(unicode_bidi::bidi_class(c), R | AL | AN | RLE | RLO | RLI))
}

/// The direction `text` reads in, by its first letter (as HTML's
/// `dir="auto"`, skipping isolated runs), or `None` when it has no letters.
/// Reads at most its first 64 KiB.
pub fn text_direction(text: &str) -> Option<Direction> {
    const SCAN: usize = 64 * 1024;
    let mut end = text.len().min(SCAN);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    match unicode_bidi::get_base_direction_full(&text[..end]) {
        unicode_bidi::Direction::Ltr => Some(Direction::LeftToRight),
        unicode_bidi::Direction::Rtl => Some(Direction::RightToLeft),
        unicode_bidi::Direction::Mixed => None,
    }
}

/// First strong isolate and pop directional isolate: the marks Fluent puts
/// around a message's variables.
const ISOLATE_MARKS: [char; 2] = ['\u{2068}', '\u{2069}'];

/// `text`, a message formatted with isolated variables, as shown: the
/// marks stay where they decide something (a right-to-left language, or
/// right-to-left text), and go where everything reads left to right and
/// they'd change nothing, or where the text is written for others
/// (`plainly`).
fn settle_isolation(text: String, language: &str) -> String {
    if !text.contains(ISOLATE_MARKS) {
        return text;
    }
    let keep =
        PLAIN.get() == 0 && (language_direction(language).is_rtl() || has_right_to_left(&text));
    if keep {
        text
    } else {
        text.replace(ISOLATE_MARKS, "")
    }
}

/// The system's preferred language Picacho is translated into throughout,
/// or English: a community translation under way is shown only when
/// Settings chooses it.
fn system_language() -> &'static str {
    // Tests read English, whatever the machine's language.
    if cfg!(test) {
        return catalog::SOURCE;
    }
    negotiate(sys_locale::get_locales(), catalog::COMPLETE).unwrap_or(catalog::SOURCE)
}

/// Every language's code, in `catalog::LANGUAGES`' order.
fn codes() -> Vec<&'static str> {
    catalog::LANGUAGES.iter().map(|(code, _)| *code).collect()
}

/// Whether `language` (one of `languages()`' codes) is translated
/// throughout, rather than a community translation under way.
pub fn is_complete(language: &str) -> bool {
    catalog::COMPLETE.contains(&language)
}

/// How much of English's messages `language` (one of `languages()`'
/// codes) has, in whole percent: 100 for the complete languages, and at
/// most 99 for one that lacks any, however few.
pub fn translated_percent(language: &str) -> u8 {
    static ALL: LazyLock<Vec<(&'static str, u8)>> = LazyLock::new(|| {
        let english = message_ids(catalog::SOURCE);
        catalog::LANGUAGES
            .iter()
            .map(|&(code, _)| {
                if is_complete(code) {
                    return (code, 100);
                }
                let ours = message_ids(code);
                let have = english.iter().filter(|id| ours.contains(*id)).count();
                (code, percent_of(have, english.len()))
            })
            .collect()
    });
    ALL.iter()
        .find(|(code, _)| *code == language)
        .map_or(0, |(_, percent)| *percent)
}

/// `have` of `all` in whole percent, rounded down so that only all of
/// them is 100.
fn percent_of(have: usize, all: usize) -> u8 {
    if all == 0 || have >= all {
        return 100;
    }
    (have * 100 / all).min(99) as u8
}

/// The ids of the messages in `language`'s files.
fn message_ids(language: &str) -> std::collections::HashSet<String> {
    use fluent_syntax::ast::Entry;
    catalog::files(language)
        .flat_map(|source| {
            let resource = FluentResource::try_new(source.to_owned()).unwrap_or_else(|(r, _)| r);
            resource
                .entries()
                .filter_map(|entry| match entry {
                    Entry::Message(m) if m.value.is_some() => Some(m.id.name.to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The longest language tag `negotiate` reads: BCP 47's longest useful
/// tags are far shorter, and a preference synced from elsewhere could be
/// anything.
const MAX_TAG: usize = 64;

/// The first of `wanted` (BCP 47 tags, or POSIX locales such as
/// `es_ES.UTF-8@euro`; most preferred first) that is `among` Picacho's
/// languages, matching by
/// language with region and script where they decide (es-MX → es, pt-BR,
/// zh-Hant).
fn negotiate<S: AsRef<str>>(
    wanted: impl IntoIterator<Item = S>,
    among: &[&'static str],
) -> Option<&'static str> {
    use fluent_langneg::{NegotiationStrategy, negotiate_languages};
    let wanted: Vec<LanguageIdentifier> = wanted
        .into_iter()
        .filter_map(|w| {
            let tag = w.as_ref().split(['.', '@']).next()?.trim();
            if tag.is_empty() || tag.len() > MAX_TAG {
                return None;
            }
            let mut id: LanguageIdentifier = tag.replace('_', "-").parse().ok()?;
            // Hebrew's old code, which Java's locales still give.
            if id.language.as_str() == "iw" {
                id.language = "he".parse().ok()?;
            }
            // Chinese by its script, where only a region is named: Taiwan's,
            // Hong Kong's and Macau's is Traditional, elsewhere Simplified.
            if id.language.as_str() == "zh" && id.script.is_none() {
                let traditional = matches!(
                    id.region.as_ref().map(|r| r.as_str()),
                    Some("TW" | "HK" | "MO")
                );
                id.script = (if traditional { "Hant" } else { "Hans" }).parse().ok();
            }
            Some(id)
        })
        .collect();
    let available: Vec<LanguageIdentifier> =
        among.iter().filter_map(|code| code.parse().ok()).collect();
    let chosen = negotiate_languages(&wanted, &available, None, NegotiationStrategy::Lookup);
    let chosen = chosen.first()?.to_string();
    among.iter().copied().find(|code| *code == chosen)
}

impl Catalog {
    fn load(language: &'static str, english: Option<Arc<Catalog>>) -> Self {
        Self {
            language,
            bundle: bundle(language),
            english,
            kept: Mutex::default(),
            transient: false,
        }
    }

    /// The bundle that has `id`: the language's, else English's.
    fn having(&self, id: &str) -> Option<&FluentBundle<FluentResource>> {
        std::iter::once(&self.bundle)
            .chain(self.english.as_ref().map(|english| &english.bundle))
            .find(|b| b.has_message(id))
    }

    fn format(&self, id: &str, args: Option<&FluentArgs>) -> String {
        let Some(bundle) = self.having(id) else {
            debug_assert!(false, "no message {id}");
            return id.to_owned();
        };
        let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else {
            return id.to_owned();
        };
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, args, &mut errors);
        if !errors.is_empty() {
            eprintln!("Picacho: message {id} in {}: {errors:?}", self.language);
        }
        settle_isolation(text.into_owned(), self.language)
    }
}

/// One language's bundle, from its files. A file that doesn't parse loses
/// the messages that don't (the tests keep that from shipping).
fn bundle(language: &'static str) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = language.parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    // Variables are isolated from the text around them (FSI…PDI), so text
    // of the other direction keeps its place; `settle_isolation` removes
    // the marks where they change nothing. GPUI lays the marks out without
    // drawing them, in every font.
    bundle.set_use_isolating(true);
    for source in catalog::files(language) {
        let resource = FluentResource::try_new(source.to_owned()).unwrap_or_else(|(r, errors)| {
            eprintln!("Picacho: locales/{language}: {errors:?}");
            r
        });
        if let Err(errors) = bundle.add_resource(resource) {
            eprintln!("Picacho: locales/{language}: {errors:?}");
        }
    }
    bundle
}

thread_local! {
    /// Hears every message shown on this thread, while set (`listen`).
    static LISTENER: std::cell::Cell<Option<fn(&str)>> = const { std::cell::Cell::new(None) };
}

/// Has `listener` hear every message shown on this thread (as shown, with
/// its variables), until set to None: Settings' search gathers the text of
/// its pages this way.
pub fn listen(listener: Option<fn(&str)>) {
    LISTENER.set(listener);
}

fn heard(text: &str) {
    if let Some(listener) = LISTENER.get() {
        listener(text);
    }
}

/// Message `id`'s text, without variables.
pub fn text(id: &'static str) -> &'static str {
    let text = kept_text(id);
    heard(text);
    text
}

fn kept_text(id: &'static str) -> &'static str {
    let catalog = current();
    let mut kept = catalog.kept.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(text) = kept.get(id) {
        return text;
    }
    let formatted = catalog.format(id, None);
    let text: &'static str = if catalog.transient {
        let mut interned = INTERNED.lock().unwrap_or_else(|e| e.into_inner());
        match interned.get_key_value(formatted.as_str()) {
            Some((text, _)) => text,
            None => {
                let text: &'static str = Box::leak(formatted.into_boxed_str());
                interned.insert(text, id);
                text
            }
        }
    } else {
        Box::leak(formatted.into_boxed_str())
    };
    kept.insert(id, text);
    text
}

/// `text` (a message without variables, as a language showed it) in the
/// language shown now: for words set once and kept, like a text field's
/// placeholder, when the language changes. `None` when it isn't such a
/// message (or wasn't shown).
pub fn reword(text: &str) -> Option<&'static str> {
    let catalogs: Vec<Arc<Catalog>> = LOADED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .cloned()
        .collect();
    let id = catalogs
        .iter()
        .find_map(|catalog| {
            let kept = catalog.kept.lock().unwrap_or_else(|e| e.into_inner());
            kept.iter()
                .find(|(_, shown)| **shown == text)
                .map(|(id, _)| *id)
        })
        // Or shown in a language loaded for a moment (`in_language`).
        .or_else(|| {
            INTERNED
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(text)
                .copied()
        })?;
    Some(self::text(id))
}

/// `value` with `places` decimals and the language's decimal mark: "1.5"
/// in English, "1,5" in Spanish.
pub fn decimal(value: f64, places: usize) -> String {
    let text = format!("{value:.places$}");
    match t!("ui-decimal-separator") {
        "." => text,
        mark => text.replacen('.', mark, 1),
    }
}

/// Two sentences, one after the other, as the language writes them.
pub fn sentences(first: &str, second: &str) -> String {
    t!("app-sentences", first = first, second = second)
}

/// Message `id` with its variables (`name`, value) filled in.
pub fn format(id: &'static str, args: &[(&'static str, FluentValue<'static>)]) -> String {
    let mut fluent = FluentArgs::with_capacity(args.len());
    for (name, value) in args {
        fluent.set(*name, value.clone());
    }
    let text = current().format(id, Some(&fluent));
    heard(&text);
    text
}

/// What a message's variable can be: text or a number. Text is copied,
/// so the value needn't outlive the call.
pub trait Arg {
    fn arg(&self) -> FluentValue<'static>;
}
impl Arg for str {
    fn arg(&self) -> FluentValue<'static> {
        FluentValue::from(self.to_owned())
    }
}
impl Arg for String {
    fn arg(&self) -> FluentValue<'static> {
        FluentValue::from(self.clone())
    }
}
impl Arg for Cow<'_, str> {
    fn arg(&self) -> FluentValue<'static> {
        FluentValue::from(self.to_string())
    }
}
impl Arg for crate::manage::shared_str::SharedStr {
    fn arg(&self) -> FluentValue<'static> {
        FluentValue::from(self.to_string())
    }
}
impl Arg for gpui::SharedString {
    fn arg(&self) -> FluentValue<'static> {
        FluentValue::from(self.to_string())
    }
}
impl Arg for char {
    fn arg(&self) -> FluentValue<'static> {
        FluentValue::from(self.to_string())
    }
}
impl<T: Arg + ?Sized> Arg for &T {
    fn arg(&self) -> FluentValue<'static> {
        (**self).arg()
    }
}
macro_rules! number_args {
    ($($t:ty)+) => {
        $(impl Arg for $t {
            fn arg(&self) -> FluentValue<'static> {
                FluentValue::from(*self)
            }
        })+
    };
}
number_args!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize);
number_args!(f32 f64);
/// Displayed values a message often names: shown as the system writes them.
macro_rules! display_args {
    ($($t:ty),+ $(,)?) => {
        $(impl Arg for $t {
            fn arg(&self) -> FluentValue<'static> {
                FluentValue::from(self.to_string())
            }
        })+
    };
}
display_args!(
    std::path::Display<'_>,
    std::io::Error,
    anyhow::Error,
    reqwest::StatusCode,
    url::Url,
    lettre::Address,
);
impl<'a, I> Arg for chrono::format::DelayedFormat<I>
where
    I: Iterator + Clone,
    I::Item: std::borrow::Borrow<chrono::format::Item<'a>>,
{
    fn arg(&self) -> FluentValue<'static> {
        FluentValue::from(self.to_string())
    }
}
