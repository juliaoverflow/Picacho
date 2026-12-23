//! Spelling for the composer (formatted and plain text): the system's
//! spellchecker where there is one (macOS's NSSpellChecker, Windows' spell
//! checking API), and on Linux and the BSDs the Hunspell dictionaries
//! installed for desktop apps (LibreOffice, Firefox), read with `spellbook`.
//! Phones and tablets leave spelling to their keyboards. Words learned are
//! kept in a list of Picacho's own (and, on macOS, in the system's).
//!
//! A message is checked in the languages in use (the interface's and the
//! system's) unless one was chosen for it (`Draft::spell_language`): then
//! in that language only, with a checker made for it on first use, off the
//! window's thread (`Spelling::load`).

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// A spellchecker.
pub trait Speller: Send + Sync {
    /// Whether `word` is spelled right (or known).
    fn correct(&self, word: &str) -> bool;
    /// Spellings `word` may have meant, best first.
    fn suggest(&self, word: &str) -> Vec<String>;
    /// Accepts `word` from now on.
    fn learn(&self, word: &str) {
        let _ = word;
    }
}

/// A checker for one chosen language, made once (`None`: there is no
/// dictionary for it here).
type Chosen = Arc<OnceLock<Option<Arc<dyn Speller>>>>;

/// How many chosen languages' checkers are kept at once: a Hunspell
/// dictionary can take tens of megabytes.
const CHOSEN_KEPT: usize = 4;
/// How many answers are remembered, across languages, before starting over.
const KNOWN_KEPT: usize = 50_000;
/// How many languages are offered at most.
const LANGUAGES_LISTED: usize = 256;
/// The longest word a checker is asked about: longer is not a word.
const LONGEST_WORD: usize = 100;

/// The checker and what it said, shared by every composer.
pub struct Spelling {
    /// The checker for the languages in use, when none is chosen.
    automatic: Option<Arc<dyn Speller>>,
    /// Checkers for the languages chosen for messages, by tag.
    chosen: Mutex<HashMap<String, Chosen>>,
    /// What each checker said, by language ("" for the automatic one).
    known: Mutex<Known>,
    /// Words learned here, and where they are kept: under one lock, so
    /// that reading them and learning one can't each hold half.
    personal: Mutex<Personal>,
    /// Words to let be, this session.
    ignored: Mutex<HashSet<String>>,
    /// The languages there are dictionaries for, listed on first use.
    languages: OnceLock<Vec<String>>,
    /// Counts what changes the answers without an edit (a word learned or
    /// ignored, a language's checker made), so checked text is checked again.
    epoch: AtomicU64,
}

#[derive(Default)]
struct Known {
    by_language: HashMap<String, HashMap<String, bool>>,
    len: usize,
}

#[derive(Default)]
struct Personal {
    words: HashSet<String>,
    path: Option<std::path::PathBuf>,
}

static SPELLING: OnceLock<Spelling> = OnceLock::new();

/// The shared spelling, its checker made on first use.
pub fn spelling() -> &'static Spelling {
    SPELLING.get_or_init(|| Spelling {
        automatic: platform(),
        chosen: Mutex::new(HashMap::new()),
        known: Mutex::new(Known::default()),
        personal: Mutex::new(Personal::default()),
        ignored: Mutex::new(HashSet::new()),
        languages: OnceLock::new(),
        epoch: AtomicU64::new(0),
    })
}

/// Whether `tag` reads as a language tag ("en", "en_US", "pt-BR",
/// "de_DE_frami"): what a draft names is checked before it reaches a
/// checker or a file name is matched against it.
pub fn valid_tag(tag: &str) -> bool {
    let first = tag.split(['_', '-']).next().unwrap_or("");
    (2..=40).contains(&tag.len())
        && (2..=3).contains(&first.len())
        && first.chars().all(|c| c.is_ascii_alphabetic())
        && tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

impl Spelling {
    /// Whether there's a spellchecker for `language` (`None`: the languages
    /// in use) ready here. A chosen language's isn't until it was `load`ed.
    pub fn available(&self, language: Option<&str>) -> bool {
        self.speller(language).is_some()
    }
    /// Whether `language`'s checker was made (or found missing), so asking
    /// it doesn't wait. Always for the languages in use.
    pub fn ready(&self, language: Option<&str>) -> bool {
        match language {
            None => true,
            Some(tag) => self
                .chosen
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(tag)
                .is_some_and(|c| c.get().is_some()),
        }
    }
    /// Makes `language`'s checker, unless it was made: reads its dictionary,
    /// which takes a while, so not on the window's thread. Returns whether
    /// there is one.
    pub fn load(&self, language: &str) -> bool {
        if !valid_tag(language) {
            return false;
        }
        let slot = {
            let mut chosen = self.chosen.lock().unwrap_or_else(|e| e.into_inner());
            if !chosen.contains_key(language) && chosen.len() >= CHOSEN_KEPT {
                // Another language's goes; those using it keep it until done.
                if let Some(old) = chosen.keys().next().cloned() {
                    chosen.remove(&old);
                    self.forget(&old);
                }
            }
            chosen.entry(language.to_owned()).or_default().clone()
        };
        let made = slot.get().is_none();
        // Made outside the lock: another language's checker can be asked
        // meanwhile, and a second load of this one waits for this.
        let speller = slot.get_or_init(|| platform_for(language));
        if made {
            self.epoch.fetch_add(1, Ordering::Relaxed);
        }
        speller.is_some()
    }
    /// What has changed the answers without an edit since: a word learned or
    /// ignored, a language's checker made. Checked text is checked again
    /// when it moves.
    pub fn epoch(&self) -> u64 {
        self.epoch.load(Ordering::Relaxed)
    }
    /// The languages there are dictionaries for, as their checker names
    /// them, sorted by name. Listed once, on first use, which reads folders
    /// (or asks the system), so not on the window's thread at first.
    pub fn languages(&self) -> &[String] {
        self.languages.get_or_init(|| {
            let mut tags: Vec<String> = available_languages()
                .into_iter()
                .filter(|t| valid_tag(t))
                .collect();
            tags.sort_by_key(|t| (language_name(t).to_lowercase(), t.clone()));
            tags.dedup();
            tags.truncate(LANGUAGES_LISTED);
            tags
        })
    }
    /// Whether the languages were listed already (`languages` won't wait).
    pub fn languages_listed(&self) -> bool {
        self.languages.get().is_some()
    }
    fn speller(&self, language: Option<&str>) -> Option<Arc<dyn Speller>> {
        match language {
            None => self.automatic.clone(),
            Some(tag) => self
                .chosen
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(tag)
                .and_then(|c| c.get().cloned().flatten()),
        }
    }
    fn forget(&self, language: &str) {
        let mut known = self.known.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(gone) = known.by_language.remove(language) {
            known.len -= gone.len();
        }
    }
    /// Keeps learned words in `path` (one per line), reading those there.
    pub fn use_personal(&self, path: std::path::PathBuf) {
        let mut personal = self.personal.lock().unwrap_or_else(|e| e.into_inner());
        if personal.path.as_ref() == Some(&path) {
            return;
        }
        // A list grown past reason isn't read whole into memory.
        let readable = crate::sys::fs::metadata(&path).is_ok_and(|m| m.len() <= 8 << 20);
        if readable && let Ok(text) = crate::sys::fs::read_to_string(&path) {
            personal.words.extend(
                text.lines()
                    .map(str::trim)
                    .filter(|w| !w.is_empty() && w.len() <= LONGEST_WORD)
                    .map(str::to_owned),
            );
        }
        personal.path = Some(path);
    }
    /// Whether `word` reads as a mistake in `language` (`None`: the
    /// languages in use): unknown to the checker, and not learned or
    /// ignored. Never for what isn't a word to check (numbers, addresses,
    /// all capitals), nor in a language whose checker isn't ready.
    pub fn misspelled(&self, language: Option<&str>, word: &str) -> bool {
        if !checkable(word) || word.len() > LONGEST_WORD {
            return false;
        }
        let Some(speller) = self.speller(language) else {
            return false;
        };
        if self
            .personal
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .words
            .contains(word)
            || self
                .ignored
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .contains(word)
        {
            return false;
        }
        let key = language.unwrap_or("");
        if let Some(&ok) = self
            .known
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .by_language
            .get(key)
            .and_then(|k| k.get(word))
        {
            return !ok;
        }
        // Asked without the lock: the checker can take a moment.
        let ok = speller.correct(word);
        let mut known = self.known.lock().unwrap_or_else(|e| e.into_inner());
        if known.len >= KNOWN_KEPT {
            *known = Known::default();
        }
        if known
            .by_language
            .entry(key.to_owned())
            .or_default()
            .insert(word.to_owned(), ok)
            .is_none()
        {
            known.len += 1;
        }
        !ok
    }
    /// Spellings `word` may have meant in `language`, best first.
    pub fn suggest(&self, language: Option<&str>, word: &str) -> Vec<String> {
        if word.len() > LONGEST_WORD {
            return vec![];
        }
        let Some(speller) = self.speller(language) else {
            return vec![];
        };
        let mut out: Vec<String> = Vec::new();
        for s in speller.suggest(word) {
            if !out.contains(&s) {
                out.push(s);
            }
            if out.len() == 6 {
                break;
            }
        }
        out
    }
    /// Accepts `word` from now on, in every language, here and in later
    /// sessions.
    pub fn learn(&self, word: &str) {
        if word.is_empty() || word.len() > LONGEST_WORD || word.contains(['\n', '\r']) {
            return;
        }
        if let Some(speller) = &self.automatic {
            speller.learn(word);
        }
        {
            let mut personal = self.personal.lock().unwrap_or_else(|e| e.into_inner());
            let Personal { words, path } = &mut *personal;
            if words.insert(word.to_owned())
                && let Some(path) = path.as_ref()
            {
                let mut words: Vec<&String> = words.iter().collect();
                words.sort();
                let text: String = words.iter().map(|w| format!("{w}\n")).collect();
                if let Err(e) = crate::sys::fs::write(path, text) {
                    eprintln!("The learned word couldn't be kept: {e:#}");
                }
            }
        }
        self.epoch.fetch_add(1, Ordering::Relaxed);
    }
    /// Lets `word` be, until Picacho quits.
    pub fn ignore(&self, word: &str) {
        if word.len() > LONGEST_WORD {
            return;
        }
        self.ignored
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(word.to_owned());
        self.epoch.fetch_add(1, Ordering::Relaxed);
    }
}

/// Whether `word` is something to check: letters (an apostrophe or hyphen
/// inside), not all capitals (acronyms), not one letter.
pub fn checkable(word: &str) -> bool {
    let letters = word.chars().filter(|c| c.is_alphabetic()).count();
    letters > 1
        && word
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, '\'' | '’' | '-'))
        && !(word
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(char::is_uppercase)
            && letters <= 6)
}

/// The words of `text` worth checking, as byte ranges.
pub fn words(text: &str) -> Vec<std::ops::Range<usize>> {
    use unicode_segmentation::UnicodeSegmentation as _;
    let mut out = Vec::new();
    for (i, w) in text.unicode_word_indices() {
        let range = i..i + w.len();
        // Inside an address or a path, it isn't a word.
        let before = text[..i].chars().next_back();
        let after = text[range.end..].chars().next();
        let joined = |c: Option<char>| {
            c.is_some_and(|c| {
                matches!(c, '@' | '/' | '\\' | '.' | '_' | ':' | '#') || c.is_ascii_digit()
            })
        };
        if joined(before) && !matches!(before, Some('.')) || joined(after) && after != Some('.') {
            continue;
        }
        // "e.g." and file names: a dot followed by a letter.
        if after == Some('.')
            && text[range.end + 1..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric)
        {
            continue;
        }
        out.push(range);
    }
    out
}

/// The most of a plain message checked: past it, words go unchecked rather
/// than holding a thread (and the answers' memory) for a book's worth.
const PLAIN_CHECKED: usize = 512 * 1024;
/// The most words of a plain message checked.
const PLAIN_WORDS: usize = 50_000;

/// The misspelled words of a plain message, as byte ranges: not in quoted
/// lines (someone else's words) nor the word the caret is at the end of
/// (still being typed). Asks the checker, so not on the window's thread.
pub fn plain_misspellings(
    text: &str,
    language: Option<&str>,
    caret: Option<usize>,
) -> Vec<std::ops::Range<usize>> {
    let spelling = spelling();
    if !spelling.available(language) {
        return vec![];
    }
    let mut end = text.len().min(PLAIN_CHECKED);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = Vec::new();
    let mut seen = 0;
    let mut start = 0;
    for line in text[..end].split_inclusive('\n') {
        let at = start;
        start += line.len();
        if line.trim_start().starts_with('>') {
            continue;
        }
        for r in words(line) {
            seen += 1;
            if seen > PLAIN_WORDS {
                return out;
            }
            let r = at + r.start..at + r.end;
            if caret == Some(r.end) {
                continue;
            }
            if spelling.misspelled(language, &text[r.clone()]) {
                out.push(r);
            }
        }
    }
    out
}

/// The word of `text` at byte `offset` (inside it or at either end) and its
/// range, if it is one to check.
pub fn word_at(text: &str, offset: usize) -> Option<(std::ops::Range<usize>, &str)> {
    // Only the line around it is looked at.
    let offset = offset.min(text.len());
    if !text.is_char_boundary(offset) {
        return None;
    }
    let line_start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let line_end = text[offset..].find('\n').map_or(text.len(), |i| offset + i);
    let line = &text[line_start..line_end];
    words(line)
        .into_iter()
        .map(|r| line_start + r.start..line_start + r.end)
        .find(|r| offset >= r.start && offset <= r.end)
        .map(|r| (r.clone(), &text[r]))
        .filter(|(_, w)| checkable(w))
}

/// A language's name for the menu: its own name for it, and the region
/// ("English (US)", "Deutsch (CH)"), or the tag as it is.
pub fn language_name(tag: &str) -> String {
    let mut parts = tag.split(['_', '-']);
    let lang = parts.next().unwrap_or("").to_ascii_lowercase();
    let rest: Vec<&str> = parts.collect();
    let Some(name) = NAMES
        .binary_search_by(|(code, _)| code.cmp(&lang.as_str()))
        .ok()
        .map(|i| NAMES[i].1)
    else {
        return tag.to_owned();
    };
    if rest.is_empty() {
        name.to_owned()
    } else {
        format!("{name} ({})", rest.join(" "))
    }
}

/// Languages' names in themselves, by ISO 639-1 code (kept sorted).
const NAMES: &[(&str, &str)] = &[
    ("af", "Afrikaans"),
    ("ar", "العربية"),
    ("az", "Azərbaycan"),
    ("be", "Беларуская"),
    ("bg", "Български"),
    ("bn", "বাংলা"),
    ("br", "Brezhoneg"),
    ("bs", "Bosanski"),
    ("ca", "Català"),
    ("cs", "Čeština"),
    ("cy", "Cymraeg"),
    ("da", "Dansk"),
    ("de", "Deutsch"),
    ("el", "Ελληνικά"),
    ("en", "English"),
    ("eo", "Esperanto"),
    ("es", "Español"),
    ("et", "Eesti"),
    ("eu", "Euskara"),
    ("fa", "فارسی"),
    ("fi", "Suomi"),
    ("fo", "Føroyskt"),
    ("fr", "Français"),
    ("fy", "Frysk"),
    ("ga", "Gaeilge"),
    ("gd", "Gàidhlig"),
    ("gl", "Galego"),
    ("gu", "ગુજરાતી"),
    ("he", "עברית"),
    ("hi", "हिन्दी"),
    ("hr", "Hrvatski"),
    ("hu", "Magyar"),
    ("hy", "Հայերեն"),
    ("id", "Bahasa Indonesia"),
    ("is", "Íslenska"),
    ("it", "Italiano"),
    ("ja", "日本語"),
    ("ka", "ქართული"),
    ("kk", "Қазақ"),
    ("km", "ខ្មែរ"),
    ("kn", "ಕನ್ನಡ"),
    ("ko", "한국어"),
    ("la", "Latina"),
    ("lb", "Lëtzebuergesch"),
    ("lo", "ລາວ"),
    ("lt", "Lietuvių"),
    ("lv", "Latviešu"),
    ("mk", "Македонски"),
    ("ml", "മലയാളം"),
    ("mn", "Монгол"),
    ("mr", "मराठी"),
    ("ms", "Bahasa Melayu"),
    ("mt", "Malti"),
    ("nb", "Norsk bokmål"),
    ("ne", "नेपाली"),
    ("nl", "Nederlands"),
    ("nn", "Norsk nynorsk"),
    ("no", "Norsk"),
    ("oc", "Occitan"),
    ("pa", "ਪੰਜਾਬੀ"),
    ("pl", "Polski"),
    ("pt", "Português"),
    ("ro", "Română"),
    ("ru", "Русский"),
    ("si", "සිංහල"),
    ("sk", "Slovenčina"),
    ("sl", "Slovenščina"),
    ("sq", "Shqip"),
    ("sr", "Српски"),
    ("sv", "Svenska"),
    ("sw", "Kiswahili"),
    ("ta", "தமிழ்"),
    ("te", "తెలుగు"),
    ("th", "ไทย"),
    ("tl", "Tagalog"),
    ("tr", "Türkçe"),
    ("uk", "Українська"),
    ("ur", "اردو"),
    ("uz", "Oʻzbek"),
    ("vi", "Tiếng Việt"),
    ("zu", "isiZulu"),
];

#[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
fn platform() -> Option<Arc<dyn Speller>> {
    None
}
#[cfg(any(target_os = "android", target_os = "ios"))]
fn platform_for(_: &str) -> Option<Arc<dyn Speller>> {
    None
}
#[cfg(any(target_os = "android", target_os = "ios"))]
fn available_languages() -> Vec<String> {
    vec![]
}

/// Tests spell with a checker that knows one mistake ("helo"), so they
/// don't depend on the dictionaries installed; French ("fr_FR") knows
/// "bonjour" and no English.
#[cfg(test)]
struct Test {
    french: bool,
}
#[cfg(test)]
impl Speller for Test {
    fn correct(&self, word: &str) -> bool {
        if self.french {
            !matches!(word, "bonjor" | "hello")
        } else {
            word != "helo"
        }
    }
    fn suggest(&self, _: &str) -> Vec<String> {
        if self.french {
            vec!["bonjour".into()]
        } else {
            vec!["hello".into(), "help".into(), "hello".into()]
        }
    }
}
#[cfg(test)]
fn platform() -> Option<Arc<dyn Speller>> {
    Some(Arc::new(Test { french: false }))
}
#[cfg(test)]
fn platform_for(tag: &str) -> Option<Arc<dyn Speller>> {
    match tag {
        "fr_FR" => Some(Arc::new(Test { french: true })),
        "en_US" => Some(Arc::new(Test { french: false })),
        _ => None,
    }
}
#[cfg(test)]
fn available_languages() -> Vec<String> {
    vec!["fr_FR".into(), "en_US".into(), "../etc".into()]
}

#[cfg(all(target_os = "macos", not(test)))]
fn platform() -> Option<Arc<dyn Speller>> {
    Some(Arc::new(mac::System { language: None }))
}
#[cfg(all(target_os = "macos", not(test)))]
fn platform_for(tag: &str) -> Option<Arc<dyn Speller>> {
    mac::available()
        .iter()
        .any(|l| l == tag)
        .then(|| Arc::new(mac::System::new(tag)) as Arc<dyn Speller>)
}
#[cfg(all(target_os = "macos", not(test)))]
fn available_languages() -> Vec<String> {
    mac::available()
}

#[cfg(all(windows, not(test)))]
fn platform() -> Option<Arc<dyn Speller>> {
    windows_speller::System::new(languages(), true).map(|s| Arc::new(s) as Arc<dyn Speller>)
}
#[cfg(all(windows, not(test)))]
fn platform_for(tag: &str) -> Option<Arc<dyn Speller>> {
    windows_speller::System::new(vec![tag.to_owned()], false)
        .map(|s| Arc::new(s) as Arc<dyn Speller>)
}
#[cfg(all(windows, not(test)))]
fn available_languages() -> Vec<String> {
    windows_speller::supported()
}

#[cfg(all(
    unix,
    not(any(target_os = "macos", target_os = "android", target_os = "ios")),
    not(test)
))]
fn platform() -> Option<Arc<dyn Speller>> {
    hunspell::Dictionaries::installed().map(|d| Arc::new(d) as Arc<dyn Speller>)
}
#[cfg(all(
    unix,
    not(any(target_os = "macos", target_os = "android", target_os = "ios")),
    not(test)
))]
fn platform_for(tag: &str) -> Option<Arc<dyn Speller>> {
    hunspell::Dictionaries::for_language(tag).map(|d| Arc::new(d) as Arc<dyn Speller>)
}
#[cfg(all(
    unix,
    not(any(target_os = "macos", target_os = "android", target_os = "ios")),
    not(test)
))]
fn available_languages() -> Vec<String> {
    hunspell::available()
        .into_iter()
        .map(|(tag, _)| tag)
        .collect()
}

/// macOS's own spellchecker, which follows the languages set in System
/// Settings → Keyboard → Text Input, or checks in one of them.
#[cfg(target_os = "macos")]
mod mac {
    use objc2_app_kit::NSSpellChecker;
    use objc2_foundation::{NSRange, NSString};

    /// NSSpellChecker's shared checker; checking and guessing work from
    /// any thread (its panel is the main thread's, and isn't used). Tests
    /// use a speller of their own (`platform`).
    #[cfg_attr(test, allow(dead_code))]
    pub struct System {
        /// The language to check in; `None` for the system's own choice.
        pub language: Option<String>,
    }

    #[cfg_attr(test, allow(dead_code))]
    impl System {
        pub fn new(tag: &str) -> Self {
            System {
                language: Some(tag.to_owned()),
            }
        }
    }

    /// The languages the system can check.
    #[cfg_attr(test, allow(dead_code))]
    pub fn available() -> Vec<String> {
        let list = NSSpellChecker::sharedSpellChecker().availableLanguages();
        (0..list.count())
            .map(|i| list.objectAtIndex(i).to_string())
            .collect()
    }

    impl super::Speller for System {
        fn correct(&self, word: &str) -> bool {
            let checker = NSSpellChecker::sharedSpellChecker();
            let text = NSString::from_str(word);
            match &self.language {
                None => checker.checkSpellingOfString_startingAt(&text, 0).length == 0,
                Some(tag) => {
                    let language = NSString::from_str(tag);
                    // SAFETY: a null word count is allowed (not counted).
                    unsafe {
                        checker
                            .checkSpellingOfString_startingAt_language_wrap_inSpellDocumentWithTag_wordCount(
                                &text,
                                0,
                                Some(&*language),
                                false,
                                0,
                                std::ptr::null_mut(),
                            )
                    }
                    .length
                        == 0
                }
            }
        }
        fn suggest(&self, word: &str) -> Vec<String> {
            let checker = NSSpellChecker::sharedSpellChecker();
            let text = NSString::from_str(word);
            let range = NSRange::new(0, text.length());
            let language = self.language.as_deref().map(NSString::from_str);
            let Some(guesses) = checker
                .guessesForWordRange_inString_language_inSpellDocumentWithTag(
                    range,
                    &text,
                    language.as_deref(),
                    0,
                )
            else {
                return vec![];
            };
            (0..guesses.count())
                .map(|i| guesses.objectAtIndex(i).to_string())
                .collect()
        }
        fn learn(&self, word: &str) {
            NSSpellChecker::sharedSpellChecker().learnWord(&NSString::from_str(word));
        }
    }
}

/// Windows' spell checking API (Windows 8 and later), in the languages
/// set in Settings → Time & language, or in one chosen.
///
/// The checkers are COM objects made in a single-threaded apartment, which
/// may only be called from the thread that made them: one thread of their
/// own makes them and answers every question, in turn, over a channel. They
/// never leave it, and composers on any thread just wait for its answer.
// Used by `platform`, which tests don't build.
#[cfg(windows)]
#[cfg_attr(test, allow(dead_code))]
mod windows_speller {
    use std::sync::{Mutex, mpsc};
    use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize, IEnumString,
    };
    use windows::core::{HSTRING, PCWSTR};

    enum Ask {
        Correct(String, mpsc::Sender<bool>),
        Suggest(String, mpsc::Sender<Vec<String>>),
        Learn(String),
    }

    pub struct System {
        asks: Mutex<mpsc::Sender<Ask>>,
    }

    impl System {
        /// Checkers for those of `tags` the system has, or for US English
        /// when it has none of them and `fallback`.
        pub fn new(tags: Vec<String>, fallback: bool) -> Option<Self> {
            let (asks, questions) = mpsc::channel::<Ask>();
            let (ready_tx, ready) = mpsc::channel::<bool>();
            crate::sys::thread::Builder::new()
                .name("spelling".into())
                .spawn(move || {
                    // SAFETY: this thread's own apartment, entered once and
                    // left when the thread ends; the checkers are made, used
                    // and dropped here only.
                    let entered = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
                    {
                        let checkers = make_checkers(&tags, fallback);
                        let _ = ready_tx.send(!checkers.is_empty());
                        if !checkers.is_empty() {
                            for ask in questions {
                                match ask {
                                    Ask::Correct(word, answer) => {
                                        let _ = answer.send(correct(&checkers, &word));
                                    }
                                    Ask::Suggest(word, answer) => {
                                        let _ = answer.send(suggest(&checkers, &word));
                                    }
                                    Ask::Learn(word) => learn(&checkers, &word),
                                }
                            }
                        }
                    }
                    if entered {
                        unsafe { CoUninitialize() };
                    }
                })
                .ok()?;
            ready.recv().unwrap_or(false).then(|| System {
                asks: Mutex::new(asks),
            })
        }
        fn ask(&self, ask: Ask) -> bool {
            self.asks
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .send(ask)
                .is_ok()
        }
    }

    fn factory() -> Option<ISpellCheckerFactory> {
        unsafe {
            CoCreateInstance::<_, ISpellCheckerFactory>(
                &SpellCheckerFactory,
                None,
                CLSCTX_INPROC_SERVER,
            )
            .ok()
        }
    }

    fn make_checkers(tags: &[String], fallback: bool) -> Vec<ISpellChecker> {
        let Some(factory) = factory() else {
            return Vec::new();
        };
        unsafe {
            let mut languages = Vec::new();
            for tag in tags {
                let tag = HSTRING::from(tag.replace('_', "-"));
                if factory
                    .IsSupported(PCWSTR(tag.as_ptr()))
                    .is_ok_and(|b| b.as_bool())
                {
                    languages.push(tag);
                }
            }
            if languages.is_empty() && fallback {
                languages.push(HSTRING::from("en-US"));
            }
            languages
                .iter()
                .filter_map(|tag| factory.CreateSpellChecker(PCWSTR(tag.as_ptr())).ok())
                .collect()
        }
    }

    /// The strings of a COM string list, freed as read.
    fn strings(list: &IEnumString) -> Vec<String> {
        let mut out = Vec::new();
        loop {
            let mut item = [windows::core::PWSTR::null()];
            let mut fetched = 0;
            // SAFETY: one string asked for at a time; each fetched is ours
            // to free, with the COM allocator that made it.
            unsafe {
                if list.Next(&mut item, Some(&mut fetched)).is_err() || fetched == 0 {
                    break;
                }
                if let Ok(s) = item[0].to_string() {
                    out.push(s);
                }
                windows::Win32::System::Com::CoTaskMemFree(Some(item[0].0 as _));
            }
            if out.len() > 1024 {
                break;
            }
        }
        out
    }

    /// The languages the system can check, asked on a thread of its own
    /// (an apartment entered and left for it).
    pub fn supported() -> Vec<String> {
        crate::sys::thread::Builder::new()
            .name("spelling-languages".into())
            .spawn(|| {
                let entered = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
                // The factory and list go before the apartment is left.
                let out = factory()
                    .and_then(|f| unsafe { f.SupportedLanguages() }.ok())
                    .map(|list| strings(&list))
                    .unwrap_or_default();
                if entered {
                    unsafe { CoUninitialize() };
                }
                out
            })
            .ok()
            .and_then(|t| t.join().ok())
            .unwrap_or_default()
    }

    fn correct(checkers: &[ISpellChecker], word: &str) -> bool {
        let text = HSTRING::from(word);
        checkers.iter().any(|c| unsafe {
            // No errors listed: right in this language.
            match c.Check(PCWSTR(text.as_ptr())) {
                Ok(errors) => {
                    let mut error = None;
                    errors.Next(&mut error).is_err() || error.is_none()
                }
                Err(_) => true,
            }
        })
    }

    fn suggest(checkers: &[ISpellChecker], word: &str) -> Vec<String> {
        let text = HSTRING::from(word);
        let mut out = Vec::new();
        for c in checkers {
            if let Ok(list) = unsafe { c.Suggest(PCWSTR(text.as_ptr())) } {
                out.extend(strings(&list));
            }
        }
        out
    }

    fn learn(checkers: &[ISpellChecker], word: &str) {
        let text = HSTRING::from(word);
        if let Some(c) = checkers.first() {
            unsafe {
                let _ = c.Add(PCWSTR(text.as_ptr()));
            }
        }
    }

    impl super::Speller for System {
        fn correct(&self, word: &str) -> bool {
            let (tx, rx) = mpsc::channel();
            // Unanswered (the thread gone): not marked as a mistake.
            if !self.ask(Ask::Correct(word.to_owned(), tx)) {
                return true;
            }
            rx.recv().unwrap_or(true)
        }
        fn suggest(&self, word: &str) -> Vec<String> {
            let (tx, rx) = mpsc::channel();
            if !self.ask(Ask::Suggest(word.to_owned(), tx)) {
                return Vec::new();
            }
            rx.recv().unwrap_or_default()
        }
        fn learn(&self, word: &str) {
            self.ask(Ask::Learn(word.to_owned()));
        }
    }
}

/// The languages to check in: the interface's, then the system's.
#[cfg_attr(
    any(test, target_os = "macos", target_os = "android", target_os = "ios"),
    allow(dead_code)
)]
fn languages() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |tag: String| {
        let tag = tag.split(['.', '@']).next().unwrap_or("").replace('-', "_");
        if !tag.is_empty() && tag != "C" && tag != "POSIX" && !out.contains(&tag) {
            out.push(tag);
        }
    };
    push(crate::i18n::language().to_owned());
    for var in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(v) = std::env::var(var) {
            for part in v.split(':') {
                push(part.to_owned());
            }
        }
    }
    if let Some(l) = sys_locale() {
        push(l);
    }
    out
}

#[cfg(windows)]
fn sys_locale() -> Option<String> {
    use windows::Win32::Globalization::GetUserDefaultLocaleName;
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(&mut buf) };
    (n > 1).then(|| String::from_utf16_lossy(&buf[..n as usize - 1]))
}

#[cfg(not(windows))]
#[cfg_attr(
    any(test, target_os = "macos", target_os = "android", target_os = "ios"),
    allow(dead_code)
)]
fn sys_locale() -> Option<String> {
    None
}

/// Hunspell dictionaries (`.aff` and `.dic`), as desktop apps install them.
#[cfg(all(
    unix,
    not(any(target_os = "macos", target_os = "android", target_os = "ios"))
))]
#[cfg_attr(test, allow(dead_code))]
mod hunspell {
    use std::path::{Path, PathBuf};

    /// The largest dictionary file read: anything bigger isn't one.
    const LARGEST: u64 = 64 << 20;

    pub struct Dictionaries {
        dicts: Vec<spellbook::Dictionary>,
    }

    /// Where distributions and Flatpak runtimes put Hunspell dictionaries.
    fn folders() -> Vec<PathBuf> {
        let mut out = Vec::new();
        if let Some(home) = std::env::var_os("HOME") {
            out.push(Path::new(&home).join(".local/share/hunspell"));
        }
        let data =
            std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
        for d in data.split(':').filter(|d| !d.is_empty()) {
            out.push(Path::new(d).join("hunspell"));
            out.push(Path::new(d).join("myspell/dicts"));
            out.push(Path::new(d).join("myspell"));
        }
        for d in [
            "/app/share/hunspell",
            "/usr/share/hunspell",
            "/usr/share/myspell/dicts",
            "/usr/local/share/hunspell",
        ] {
            out.push(d.into());
        }
        let mut seen = std::collections::HashSet::new();
        out.retain(|p| seen.insert(p.clone()));
        out
    }

    /// The installed dictionaries, by name (`en_US`), the first found of
    /// each name.
    pub fn available() -> Vec<(String, PathBuf)> {
        let mut out: Vec<(String, PathBuf)> = Vec::new();
        for folder in folders() {
            let Ok(entries) = crate::sys::fs::read_dir(&folder) else {
                continue;
            };
            for e in entries.flatten().take(4096) {
                let path = e.path();
                if path.extension().is_some_and(|x| x == "dic")
                    && path.with_extension("aff").is_file()
                    && let Some(stem) = path.file_stem().map(|s| s.to_string_lossy().into_owned())
                    && super::valid_tag(&stem)
                    && !out.iter().any(|(s, _)| *s == stem)
                {
                    out.push((stem, path));
                }
            }
        }
        out
    }

    /// The dictionary for `tag` among `available`: its own, or failing that
    /// one for its language ("en_GB" for "en").
    fn find<'a>(available: &'a [(String, PathBuf)], tag: &str) -> Option<&'a PathBuf> {
        let lang = tag.split(['_', '-']).next().unwrap_or(tag);
        available
            .iter()
            .find(|(s, _)| s.eq_ignore_ascii_case(tag) || s.replace('-', "_") == tag)
            .or_else(|| {
                available
                    .iter()
                    .find(|(s, _)| s.split(['_', '-']).next() == Some(lang))
            })
            .map(|(_, p)| p)
    }

    fn read(dic: &Path) -> Option<spellbook::Dictionary> {
        let aff = dic.with_extension("aff");
        let small = |p: &Path| crate::sys::fs::metadata(p).is_ok_and(|m| m.len() <= LARGEST);
        if !small(dic) || !small(&aff) {
            return None;
        }
        let aff = crate::sys::fs::read_to_string(aff).ok()?;
        let words = crate::sys::fs::read_to_string(dic).ok()?;
        spellbook::Dictionary::new(&aff, &words).ok()
    }

    impl Dictionaries {
        /// The installed dictionaries for the languages in use (`en_US` or,
        /// failing that, any `en_*` for "en"), or English's when none is.
        pub fn installed() -> Option<Self> {
            let available = available();
            let mut wanted = super::languages();
            wanted.push("en_US".into());
            let mut chosen: Vec<&PathBuf> = Vec::new();
            for tag in &wanted {
                if let Some(p) = find(&available, tag)
                    && !chosen.contains(&p)
                {
                    chosen.push(p);
                }
                if chosen.len() >= 2 {
                    break;
                }
            }
            let dicts: Vec<spellbook::Dictionary> =
                chosen.into_iter().filter_map(|dic| read(dic)).collect();
            (!dicts.is_empty()).then_some(Dictionaries { dicts })
        }
        /// The dictionary for `tag` alone, if one is installed.
        pub fn for_language(tag: &str) -> Option<Self> {
            let available = available();
            let dic = find(&available, tag)?;
            Some(Dictionaries {
                dicts: vec![read(dic)?],
            })
        }
        #[cfg(test)]
        pub fn from_parts(aff: &str, dic: &str) -> Self {
            Dictionaries {
                dicts: vec![spellbook::Dictionary::new(aff, dic).unwrap()],
            }
        }
    }

    impl super::Speller for Dictionaries {
        fn correct(&self, word: &str) -> bool {
            let word = word.replace('’', "'");
            self.dicts.iter().any(|d| d.check(&word))
        }
        fn suggest(&self, word: &str) -> Vec<String> {
            let mut out = Vec::new();
            for d in &self.dicts {
                d.suggest(word, &mut out);
            }
            out
        }
    }

    #[cfg(test)]
    #[test]
    fn a_language_finds_its_regions_dictionary() {
        let available = vec![
            ("en_GB".to_owned(), PathBuf::from("/d/en_GB.dic")),
            ("de-CH".to_owned(), PathBuf::from("/d/de-CH.dic")),
        ];
        assert_eq!(
            find(&available, "en_US"),
            Some(&PathBuf::from("/d/en_GB.dic"))
        );
        assert_eq!(
            find(&available, "de_CH"),
            Some(&PathBuf::from("/d/de-CH.dic"))
        );
        assert_eq!(find(&available, "fr"), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_words_are_checked() {
        let text = "Helo ana@example.com https://x.org/path NASA e.g. file.txt it's 2024 x";
        let found: Vec<&str> = words(text)
            .into_iter()
            .map(|r| &text[r])
            .filter(|w| checkable(w))
            .collect();
        assert_eq!(found, ["Helo", "it's"]);
    }

    #[test]
    fn plain_text_is_checked_outside_quotes_and_the_word_typed() {
        let text = "Say helo\n> helo from them\nhelo";
        let found: Vec<&str> = plain_misspellings(text, None, Some(text.len()))
            .into_iter()
            .map(|r| &text[r])
            .collect();
        // The quoted line is theirs; the last word is still being typed.
        assert_eq!(found, ["helo"]);
        assert_eq!(plain_misspellings(text, None, None).len(), 2);
        assert_eq!(
            &text[plain_misspellings(text, None, None)[1].clone()],
            "helo"
        );
    }

    #[test]
    fn a_chosen_language_checks_in_it_alone_once_loaded() {
        let s = spelling();
        assert!(s.load("fr_FR"));
        assert!(s.ready(Some("fr_FR")));
        assert!(s.misspelled(Some("fr_FR"), "bonjor"));
        assert!(!s.misspelled(Some("fr_FR"), "helo"));
        assert!(s.misspelled(Some("fr_FR"), "hello"));
        assert!(s.misspelled(None, "helo"));
        assert_eq!(s.suggest(Some("fr_FR"), "bonjor"), ["bonjour"]);
        // Suggestions come once each.
        assert_eq!(s.suggest(None, "helo"), ["hello", "help"]);
        // No dictionary: nothing marked, and a tag that isn't one isn't asked.
        assert!(!s.load("xx_XX"));
        assert!(s.ready(Some("xx_XX")));
        assert!(!s.misspelled(Some("xx_XX"), "helo"));
        assert!(!s.load("../../etc/passwd"));
        assert!(!s.ready(Some("../../etc/passwd")));
    }

    #[test]
    fn languages_are_listed_by_name_and_checked() {
        assert_eq!(spelling().languages(), ["en_US", "fr_FR"]);
        assert_eq!(language_name("en_US"), "English (US)");
        assert_eq!(language_name("pt-BR"), "Português (BR)");
        assert_eq!(language_name("de"), "Deutsch");
        assert_eq!(language_name("qq_ZZ"), "qq_ZZ");
        assert!(valid_tag("de_DE_frami"));
        assert!(!valid_tag("e"));
        assert!(!valid_tag("en/US"));
        assert!(!valid_tag("1234"));
        assert!(NAMES.windows(2).all(|w| w[0].0 < w[1].0), "kept sorted");
    }

    #[test]
    fn the_word_at_an_offset() {
        let text = "one twoo\nthree";
        assert_eq!(word_at(text, 6).map(|(_, w)| w), Some("twoo"));
        assert_eq!(word_at(text, 8).map(|(r, _)| r), Some(4..8));
        assert_eq!(word_at(text, 9).map(|(_, w)| w), Some("three"));
        assert_eq!(word_at("a 2024", 4), None);
        assert_eq!(word_at("x", 99), None);
    }

    #[cfg(all(
        unix,
        not(any(target_os = "macos", target_os = "android", target_os = "ios"))
    ))]
    #[test]
    fn hunspell_dictionaries_check_and_suggest() {
        let aff = "SET UTF-8\nTRY esianrtolcdugmphbyfvkwz\n";
        let dic = "3\nhello\nworld\nhelp\n";
        let d = hunspell::Dictionaries::from_parts(aff, dic);
        assert!(d.correct("hello"));
        assert!(!d.correct("helo"));
        assert!(d.suggest("helo").iter().any(|s| s == "hello"));
    }
}
