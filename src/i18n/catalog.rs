//! The languages Picacho has, and their messages, built into the app.

/// The language messages are written in first, and shown where a
/// translation lacks one.
pub const SOURCE: &str = "en";

/// Each language's code (BCP 47) and its files: name and text, as in
/// `locales/<code>/`. English first, then the complete translations, then
/// the community's.
pub const LANGUAGES: &[(&str, &[(&str, &str)])] = &[
    ("en", EN),
    ("es", ES),
    ("fr", FR),
    ("de", DE),
    ("pt-BR", PT_BR),
    ("ja", JA),
    ("zh-Hans", ZH_HANS),
    ("zh-Hant", ZH_HANT),
    ("ar", AR),
    ("he", HE),
    ("ru", RU),
];

/// Each language's name, in that language, for Settings: in the order of
/// `LANGUAGES`.
pub const NAMES: [(&str, &str); 11] = [
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("pt-BR", "Português (Brasil)"),
    ("ja", "日本語"),
    ("zh-Hans", "简体中文"),
    ("zh-Hant", "繁體中文"),
    ("ar", "العربية"),
    ("he", "עברית"),
    ("ru", "Русский"),
];

/// The languages translated throughout: every English message, and the
/// platforms' own words (Android, Apple, Windows, the app stores). Only
/// these are chosen from the system's languages. The others are community
/// translations under way (docs/TRANSLATING.md): offered in Settings with
/// how much is translated, English showing where they lack a message, and
/// moved here once they have every message and the platforms' words.
pub const COMPLETE: &[&str] = &[
    "en", "es", "fr", "de", "pt-BR", "ja", "zh-Hans", "zh-Hant", "ar", "he", "ru",
];

/// Languages written right to left (ISO 639 codes), whose interface is
/// laid out mirrored: Arabic and the languages written in its script,
/// Hebrew and Yiddish, Syriac, Thaana (Dhivehi) and N'Ko.
const RIGHT_TO_LEFT_LANGUAGES: &[&str] = &[
    "ar", "arc", "arz", "azb", "bal", "bqi", "ckb", "dv", "fa", "glk", "he", "iw", "khw", "ks",
    "lrc", "mzn", "nqo", "pnb", "prs", "ps", "sd", "skr", "syr", "ug", "ur", "yi",
];

/// Scripts written right to left (ISO 15924), which decide where a tag
/// names one (`az-Arab`, `pa-Arab`, `ku-Arab`).
const RIGHT_TO_LEFT_SCRIPTS: &[&str] = &[
    "Adlm", "Arab", "Hebr", "Mand", "Mend", "Nkoo", "Rohg", "Samr", "Syrc", "Thaa", "Yezi",
];

/// Whether `language` (a BCP 47 tag, or a POSIX locale) is written right
/// to left: by its script where it names one, else by its language.
pub fn is_right_to_left(language: &str) -> bool {
    let tag = language.split(['.', '@']).next().unwrap_or_default().trim();
    if tag.is_empty() || tag.len() > 64 {
        return false;
    }
    let Ok(id) = tag
        .replace('_', "-")
        .parse::<unic_langid::LanguageIdentifier>()
    else {
        return false;
    };
    match id.script {
        Some(script) => RIGHT_TO_LEFT_SCRIPTS.contains(&script.as_str()),
        None => RIGHT_TO_LEFT_LANGUAGES.contains(&id.language.as_str()),
    }
}

/// `(name, text)` for each of the files every language has, from
/// `locales/<code>/`: a language missing one doesn't build (a community
/// translation's may hold only its header, or a few messages).
macro_rules! files {
    ($code:literal) => {
        files!(
            $code:
            // (the list below is kept sorted, and is locales/en's)
            "abuse-report.ftl",
            "accounts.ftl",
            "announce.ftl",
            "app-config.ftl",
            "app.ftl",
            "applock.ftl",
            "ask.ftl",
            "attachments.ftl",
            "badge.ftl",
            "bimi.ftl",
            "biometric.ftl",
            "calendar-views.ftl",
            "calendar.ftl",
            "categories.ftl",
            "certificates.ftl",
            "client-tls.ftl",
            "cloud-settings.ftl",
            "compose-rules.ftl",
            "compose.ftl",
            "composer.ftl",
            "contact-panel.ftl",
            "contacts.ftl",
            "dates.ftl",
            "datetime.ftl",
            "desktop.ftl",
            "diagnostics.ftl",
            "dictation.ftl",
            "encryption.ftl",
            "esign.ftl",
            "everywhere.ftl",
            "filters.ftl",
            "follow-up.ftl",
            "forwarding.ftl",
            "html.ftl",
            "inbox-control.ftl",
            "item-editors.ftl",
            "jmap-extras.ftl",
            "junk.ftl",
            "keywords.ftl",
            "label-colors.ftl",
            "languages.ftl",
            "later.ftl",
            "links.ftl",
            "list-sort.ftl",
            "list-table.ftl",
            "local-ai.ftl",
            "local-folders.ftl",
            "mailbox-sharing.ftl",
            "manage.ftl",
            "markup.ftl",
            "masked-email.ftl",
            "meetings.ftl",
            "message-window.ftl",
            "migration.ftl",
            "mobile.ftl",
            "motion.ftl",
            "multi-input.ftl",
            "network.ftl",
            "notes.ftl",
            "notify.ftl",
            "offline-policy.ftl",
            "open-with.ftl",
            "organize.ftl",
            "outbox.ftl",
            "outgoing.ftl",
            "overview.ftl",
            "palette.ftl",
            "panes.ftl",
            "patch-series.ftl",
            "pins.ftl",
            "platform.ftl",
            "preview.ftl",
            "print.ftl",
            "profiles.ftl",
            "proton-login.ftl",
            "quick-filter.ftl",
            "read-aloud.ftl",
            "reader.ftl",
            "reading-choices.ftl",
            "receipts.ftl",
            "recovery.ftl",
            "redirect.ftl",
            "regions.ftl",
            "remote-folders.ftl",
            "retention.ftl",
            "rule-effects.ftl",
            "security-keys.ftl",
            "sender-fields.ftl",
            "server-extras.ftl",
            "settings.ftl",
            "sharing.ftl",
            "shortcuts.ftl",
            "sounds.ftl",
            "storage.ftl",
            "subscriptions.ftl",
            "summarize.ftl",
            "summary.ftl",
            "sync.ftl",
            "tabs.ftl",
            "tasks.ftl",
            "team.ftl",
            "templates.ftl",
            "theme.ftl",
            "threading.ftl",
            "toolbar.ftl",
            "tools.ftl",
            "translate.ftl",
            "tray.ftl",
            "tree.ftl",
            "trips.ftl",
            "ui.ftl",
            "verify.ftl",
            "views.ftl",
            "voice-notes.ftl",
            "widget-window.ftl",
            "widgets.ftl",
            "window.ftl",
            "windows.ftl",
            "workspaces.ftl",
            "zero-access.ftl",
        )
    };
    ($code:literal: $($file:literal,)+) => {
        &[$(($file, include_str!(concat!("../../locales/", $code, "/", $file)))),+]
    };
}

/// English, the source (`locales/en`).
const EN: &[(&str, &str)] = files!("en");

/// Spanish (`locales/es`).
const ES: &[(&str, &str)] = files!("es");

/// French (`locales/fr`), a community translation.
const FR: &[(&str, &str)] = files!("fr");

/// German (`locales/de`).
const DE: &[(&str, &str)] = files!("de");

/// Brazilian Portuguese (`locales/pt-BR`), a community translation.
const PT_BR: &[(&str, &str)] = files!("pt-BR");

/// Japanese (`locales/ja`), a community translation.
const JA: &[(&str, &str)] = files!("ja");

/// Simplified Chinese (`locales/zh-Hans`), a community translation.
const ZH_HANS: &[(&str, &str)] = files!("zh-Hans");

/// Traditional Chinese (`locales/zh-Hant`).
const ZH_HANT: &[(&str, &str)] = files!("zh-Hant");

/// Arabic (`locales/ar`), a community translation, laid out right to left.
const AR: &[(&str, &str)] = files!("ar");

/// Hebrew (`locales/he`), a community translation, laid out right to left.
const HE: &[(&str, &str)] = files!("he");

/// Russian (`locales/ru`).
const RU: &[(&str, &str)] = files!("ru");

/// The text of `language`'s files.
pub fn files(language: &str) -> impl Iterator<Item = &'static str> {
    LANGUAGES
        .iter()
        .find(|(code, _)| *code == language)
        .into_iter()
        .flat_map(|(_, files)| files.iter().map(|(_, text)| *text))
}
