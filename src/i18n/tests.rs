use super::*;
use fluent_bundle::FluentResource;
use fluent_syntax::ast;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Every message in `language`'s files: its id and the variables it uses.
fn messages(language: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut all = BTreeMap::new();
    for (name, text) in catalog::LANGUAGES
        .iter()
        .find(|(c, _)| *c == language)
        .unwrap()
        .1
    {
        let resource = FluentResource::try_new((*text).to_owned())
            .unwrap_or_else(|(_, e)| panic!("locales/{language}/{name} doesn't parse: {e:?}"));
        for entry in resource.entries() {
            if let ast::Entry::Message(m) = entry {
                let mut vars = BTreeSet::new();
                if let Some(value) = &m.value {
                    variables(value, &mut vars);
                }
                let id = m.id.name.to_owned();
                assert!(m.value.is_some(), "{language}/{name}: {id} has no text");
                assert!(
                    all.insert(id.clone(), vars).is_none(),
                    "{language}: {id} is defined twice"
                );
            }
        }
    }
    all
}

fn variables(pattern: &ast::Pattern<&str>, out: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            expression_variables(expression, out);
        }
    }
}

fn expression_variables(expression: &ast::Expression<&str>, out: &mut BTreeSet<String>) {
    match expression {
        ast::Expression::Select { selector, variants } => {
            inline_variables(selector, out);
            for v in variants {
                variables(&v.value, out);
            }
        }
        ast::Expression::Inline(inline) => inline_variables(inline, out),
    }
}

fn inline_variables(inline: &ast::InlineExpression<&str>, out: &mut BTreeSet<String>) {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            out.insert(id.name.to_owned());
        }
        ast::InlineExpression::Placeable { expression } => expression_variables(expression, out),
        ast::InlineExpression::FunctionReference { arguments, .. } => {
            for a in &arguments.positional {
                inline_variables(a, out);
            }
        }
        _ => {}
    }
}

/// The plural categories (CLDR) a variant key may be.
const PLURAL_CATEGORIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// A select expression: the variables it selects on, and its variants'
/// keys that are words (`[accepted]`, `[one]`), not numbers.
type Select = (BTreeSet<String>, BTreeSet<String>);

/// Each message's select expressions.
fn selects(language: &str) -> BTreeMap<String, Vec<Select>> {
    fn pattern(p: &ast::Pattern<&str>, out: &mut Vec<Select>) {
        for element in &p.elements {
            if let ast::PatternElement::Placeable { expression } = element {
                expr(expression, out);
            }
        }
    }
    fn expr(e: &ast::Expression<&str>, out: &mut Vec<Select>) {
        match e {
            ast::Expression::Select { selector, variants } => {
                let mut on = BTreeSet::new();
                inline_variables(selector, &mut on);
                let words = variants
                    .iter()
                    .filter_map(|v| match &v.key {
                        ast::VariantKey::Identifier { name } => Some((*name).to_owned()),
                        ast::VariantKey::NumberLiteral { .. } => None,
                    })
                    .collect();
                out.push((on, words));
                for v in variants {
                    pattern(&v.value, out);
                }
            }
            ast::Expression::Inline(ast::InlineExpression::Placeable { expression }) => {
                expr(expression, out)
            }
            ast::Expression::Inline(_) => {}
        }
    }
    let mut all = BTreeMap::new();
    for text in catalog::files(language) {
        let resource = FluentResource::try_new(text.to_owned()).unwrap();
        for entry in resource.entries() {
            if let ast::Entry::Message(m) = entry
                && let Some(value) = &m.value
            {
                let mut found = Vec::new();
                pattern(value, &mut found);
                all.insert(m.id.name.to_owned(), found);
            }
        }
    }
    all
}

/// Every Rust file under `dir`.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in crate::sys::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The message ids the code names (`t!("id"`), and where.
/// Each `t!` call in `text`: where it starts, and what follows the opening
/// quote of its id (which may be on the next line, as rustfmt writes it).
fn t_calls(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.match_indices("t!(").filter_map(|(i, _)| {
        // `t!` itself, not the end of another macro's name (`set!`), nor
        // text in quotes (as here).
        if text[..i]
            .chars()
            .last()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '"')
        {
            return None;
        }
        let rest = text[i + 3..].trim_start();
        Some((i, rest.strip_prefix('"')?))
    })
}

fn used() -> BTreeMap<String, PathBuf> {
    let mut files = Vec::new();
    sources(&root().join("src"), &mut files);
    let mut used = BTreeMap::new();
    for file in files {
        // Comments (examples in documentation) aside.
        let text: String = crate::sys::fs::read_to_string(&file)
            .unwrap()
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .flat_map(|l| [l, "\n"])
            .collect();
        for (_, rest) in t_calls(&text) {
            let id = &rest[..rest.find('"').unwrap()];
            used.entry(id.to_owned()).or_insert_with(|| file.clone());
        }
    }
    used
}

#[test]
fn every_file_in_locales_is_built_in() {
    for (code, files) in catalog::LANGUAGES {
        let mut listed: Vec<&str> = files.iter().map(|(name, _)| *name).collect();
        let mut on_disk: Vec<String> = crate::sys::fs::read_dir(root().join("locales").join(code))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".ftl"))
            .collect();
        listed.sort_unstable();
        on_disk.sort_unstable();
        assert_eq!(
            listed, on_disk,
            "catalog::LANGUAGES lists locales/{code} as it is"
        );
    }
    assert_eq!(catalog::LANGUAGES.len(), catalog::NAMES.len());
}

#[test]
fn every_message_the_code_names_is_in_english_and_every_english_one_is_used() {
    let english = messages(catalog::SOURCE);
    let used = used();
    let missing: Vec<String> = used
        .iter()
        .filter(|(id, _)| !english.contains_key(*id))
        .map(|(id, file)| format!("{id} ({})", file.display()))
        .collect();
    assert!(missing.is_empty(), "not in locales/en: {missing:#?}");
    let unused: Vec<&String> = english
        .keys()
        .filter(|id| !used.contains_key(*id) && *id != "app-name")
        .collect();
    assert!(
        unused.is_empty(),
        "in locales/en but never shown: {unused:#?}"
    );
}

/// The variables each `t!("id", name = value, …)` in `src/` names: id,
/// names, and where.
fn calls() -> Vec<(String, BTreeSet<String>, String)> {
    let mut files = Vec::new();
    sources(&root().join("src"), &mut files);
    let mut out = Vec::new();
    for file in files {
        let text = crate::sys::fs::read_to_string(&file).unwrap();
        for (i, rest) in t_calls(&text) {
            let id = &rest[..rest.find('"').unwrap()];
            // The arguments after the id, split at the commas outside
            // brackets and strings.
            let mut args = vec![String::new()];
            let mut depth = 0;
            let mut chars = rest[id.len() + 1..].chars();
            while let Some(c) = chars.next() {
                match c {
                    '"' => {
                        let current = args.last_mut().unwrap();
                        current.push(c);
                        while let Some(c) = chars.next() {
                            current.push(c);
                            if c == '\\' {
                                current.extend(chars.next());
                            } else if c == '"' {
                                break;
                            }
                        }
                        continue;
                    }
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' if depth == 0 => break,
                    ')' | ']' | '}' => depth -= 1,
                    ',' if depth == 0 => {
                        args.push(String::new());
                        continue;
                    }
                    _ => {}
                }
                args.last_mut().unwrap().push(c);
            }
            let names = args
                .iter()
                .filter_map(|a| {
                    let (name, value) = a.split_once('=')?;
                    let name = name.trim();
                    (!value.starts_with('=')
                        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
                    .then(|| name.to_owned())
                })
                .collect();
            let line = text[..i].lines().count();
            out.push((id.to_owned(), names, format!("{}:{line}", file.display())));
        }
    }
    out
}

#[test]
fn every_call_names_its_messages_variables() {
    let english = messages(catalog::SOURCE);
    let wrong: Vec<String> = calls()
        .into_iter()
        .filter_map(|(id, names, at)| {
            let vars = english.get(&id)?;
            (names != *vars).then(|| format!("{at}: {id} is given {names:?}, has {vars:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn translations_have_only_englishs_messages_and_variables() {
    let english = messages(catalog::SOURCE);
    for (code, _) in catalog::LANGUAGES
        .iter()
        .filter(|(c, _)| *c != catalog::SOURCE)
    {
        for (id, vars) in messages(code) {
            let source = english
                .get(&id)
                .unwrap_or_else(|| panic!("{code}: {id} isn't an English message"));
            assert!(
                vars.is_subset(source),
                "{code}: {id} uses {vars:?}, English has {source:?}"
            );
        }
    }
}

#[test]
fn every_translation_has_every_english_message_with_englishs_variant_words() {
    let english = messages(catalog::SOURCE);
    let english_selects = selects(catalog::SOURCE);
    for (code, _) in catalog::LANGUAGES
        .iter()
        .filter(|(c, _)| *c != catalog::SOURCE)
    {
        let translated = messages(code);
        let missing: Vec<&String> = english
            .keys()
            .filter(|id| !translated.contains_key(*id))
            .collect();
        // A community translation under way may lack messages (English
        // shows instead); a complete one has every one.
        assert!(
            missing.is_empty() || !is_complete(code),
            "locales/{code} lacks {missing:#?}"
        );
        let translated_selects = selects(code);
        for (id, source) in &english_selects {
            let Some(ours) = translated_selects.get(id) else {
                continue;
            };
            // Words that aren't plural forms ([accepted], [week]) are what
            // Picacho passes: each must still have its variant.
            for (on, words) in source {
                let needed: BTreeSet<&String> = words
                    .iter()
                    .filter(|w| !PLURAL_CATEGORIES.contains(&w.as_str()))
                    .collect();
                if needed.is_empty() {
                    continue;
                }
                assert!(
                    ours.iter()
                        .any(|(o, w)| o == on && needed.iter().all(|n| w.contains(*n))),
                    "{code}: {id} needs the variants {needed:?} on {on:?}"
                );
            }
            // Its own words are plural forms, or English's words.
            for (on, words) in ours {
                let english_words: BTreeSet<&String> = source
                    .iter()
                    .filter(|(o, _)| o == on)
                    .flat_map(|(_, w)| w)
                    .collect();
                for word in words {
                    assert!(
                        PLURAL_CATEGORIES.contains(&word.as_str()) || english_words.contains(word),
                        "{code}: {id} has a variant [{word}] English doesn't"
                    );
                }
            }
        }
    }
}

#[test]
fn every_message_formats_without_errors_in_every_language() {
    let english = messages(catalog::SOURCE);
    for &(code, _) in catalog::LANGUAGES {
        let bundle = bundle(code);
        for (id, vars) in &english {
            let Some(message) = bundle.get_message(id) else {
                assert!(!is_complete(code), "{code}: no {id}");
                continue;
            };
            let pattern = message.value().unwrap();
            // Each variable as a number (singular and plural forms) and as
            // text (the default variants of word keys).
            let values: [fn() -> FluentValue<'static>; 3] = [
                || FluentValue::from(1),
                || FluentValue::from(7),
                || FluentValue::from("x"),
            ];
            for value in values {
                let mut args = FluentArgs::new();
                for var in vars {
                    args.set(var.clone(), value());
                }
                let mut errors = Vec::new();
                let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
                assert!(errors.is_empty(), "{code}: {id}: {errors:?}");
                assert!(
                    !text.trim().is_empty() || id == "ui-thousands-separator",
                    "{code}: {id} is empty"
                );
            }
        }
    }
}

#[test]
fn dates_are_patterns_chrono_can_write_in_every_language() {
    use chrono::{NaiveDate, TimeZone, Utc};
    let at = Utc.with_ymd_and_hms(2026, 11, 24, 15, 5, 0).unwrap();
    let day = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
    for &(code, _) in catalog::LANGUAGES {
        let bundle = bundle(code);
        for (id, vars) in messages(code) {
            if !id.starts_with("dates-") || !vars.is_empty() {
                continue;
            }
            let message = bundle.get_message(&id).unwrap();
            let pattern = bundle
                .format_pattern(message.value().unwrap(), None, &mut Vec::new())
                .into_owned();
            assert!(dates::is_pattern(&pattern), "{code}: {id} = {pattern:?}");
            // As chrono writes it, with a time of day: never the fallback.
            let written = in_language(code, || dates::format(&at, &pattern));
            assert!(
                !written.starts_with("2026-11-24"),
                "{code}: {id} = {written:?}"
            );
            // Patterns without a time of day work for a date alone too.
            if !pattern.contains(['H', 'I', 'M', 'p']) {
                let written = in_language(code, || dates::format(&day, &pattern));
                assert!(
                    !written.starts_with("2026-11-24"),
                    "{code}: {id} = {written:?}"
                );
            }
        }
    }
}

#[test]
fn spanish_reads_in_spanish() {
    let (settings, one, many, sentences) = in_language("es", || {
        (
            t!("settings-settings"),
            t!("tray-unread", count = 1),
            t!("tray-unread", count = 3),
            sentences("Uno.", "Dos."),
        )
    });
    assert_eq!(settings, "Ajustes");
    assert_eq!(one, "1 mensaje sin leer");
    assert_eq!(many, "3 mensajes sin leer");
    assert_eq!(sentences, "Uno. Dos.");
    assert_eq!(in_language("es", || decimal(1.5, 1)), "1,5");
    assert_eq!(decimal(1.5, 1), "1.5");
    assert_eq!(in_language("es", || decimal(-12.0, 0)), "-12");
    // Kept apart from English's.
    assert_eq!(t!("settings-settings"), "Settings");
    assert!(!std::ptr::eq(settings, t!("settings-settings")));
    // A word the window keeps, shown again in the language shown now.
    assert_eq!(reword(settings), Some("Settings"));
    // Each language's name, in its own words.
    assert_eq!(&languages()[..2], &[("en", "English"), ("es", "Español")]);
    assert!(languages().contains(&("zh-Hant", "繁體中文")));
}

#[test]
fn simplified_chinese_reads_in_chinese() {
    let (open, unread, settings) = in_language("zh-Hans", || {
        (
            t!("tray-open-picacho"),
            t!("tray-unread", count = 2),
            t!("settings-settings"),
        )
    });
    assert_eq!(open, "打开 Picacho");
    assert_eq!(unread, "2 封未读邮件");
    assert_eq!(settings, "设置");
    // Each language's own plural forms.
    let arabic = |count: u32| in_language("ar", || t!("tray-unread", count = count));
    assert_eq!(arabic(2), "رسالتان غير مقروءتين");
    assert_eq!(arabic(5), "5 رسائل غير مقروءة");
    assert_eq!(arabic(11), "11 رسالة غير مقروءة");
    let hebrew = |count: u32| in_language("he", || t!("tray-unread", count = count));
    assert_eq!(hebrew(1), "הודעה אחת שלא נקראה");
    assert_eq!(hebrew(2), "שתי הודעות שלא נקראו");
    assert_eq!(
        in_language("ja", || sentences("一。", "二。")),
        "一。二。",
        "no space between Japanese sentences"
    );
}

#[test]
fn russian_reads_in_russian_with_its_plural_forms() {
    let unread = |count: u32| in_language("ru", || t!("tray-unread", count = count));
    assert_eq!(unread(1), "1 непрочитанное сообщение");
    assert_eq!(unread(2), "2 непрочитанных сообщения");
    assert_eq!(unread(5), "5 непрочитанных сообщений");
    assert_eq!(unread(21), "21 непрочитанное сообщение");
    assert_eq!(in_language("ru", || t!("settings-settings")), "Настройки");
    assert_eq!(in_language("ru", || decimal(1.5, 1)), "1,5");
    assert_eq!(
        in_language("ru", || {
            use chrono::{TimeZone, Utc};
            dates::format(
                &Utc.with_ymd_and_hms(2026, 11, 24, 15, 5, 0).unwrap(),
                t!("dates-long-date"),
            )
        }),
        "вторник, 24 ноября 2026 г."
    );
    assert_eq!(translated_percent("ru"), 100);
    for wanted in ["ru", "ru-RU", "ru_UA.UTF-8"] {
        assert_eq!(
            super::negotiate([wanted], catalog::COMPLETE),
            Some("ru"),
            "{wanted}"
        );
    }
}

#[test]
fn german_reads_in_german() {
    let (settings, one, many, date) = in_language("de", || {
        (
            t!("settings-settings"),
            t!("tray-unread", count = 1),
            t!("tray-unread", count = 3),
            t!("dates-month-day"),
        )
    });
    assert_eq!(settings, "Einstellungen");
    assert_eq!(one, "1 ungelesene Nachricht");
    assert_eq!(many, "3 ungelesene Nachrichten");
    assert_eq!(date, "%-d. %b");
    assert_eq!(in_language("de", || decimal(1.5, 1)), "1,5");
    assert_eq!(translated_percent("de"), 100);
}

#[test]
fn japanese_reads_in_japanese() {
    let (settings, unread, date, joined) = in_language("ja", || {
        (
            t!("settings-settings"),
            t!("tray-unread", count = 3),
            t!("dates-month-day"),
            sentences("一。", "二。"),
        )
    });
    assert_eq!(settings, "設定");
    assert_eq!(unread, "未読メッセージ 3 件");
    assert_eq!(date, "%-m月%-d日");
    assert_eq!(joined, "一。二。");
    assert_eq!(in_language("ja", || decimal(1.5, 1)), "1.5");
    assert_eq!(translated_percent("ja"), 100);
}

#[test]
fn replies_and_forwards_written_in_spanish_are_read_back() {
    use crate::manage::composing::{introduces_quote, starts_forward};
    let (wrote, forwarded) = in_language("es", || {
        (
            t!("outgoing-wrote", date = "24 nov 2026 · 15:05", name = "Ana"),
            t!("outgoing-forwarded-message").to_owned(),
        )
    });
    assert_eq!(wrote, "El 24 nov 2026 · 15:05, Ana escribió:");
    assert!(introduces_quote(&wrote));
    assert!(starts_forward(&forwarded));
    assert!(introduces_quote("On Nov 24, 2026, Ana wrote:"));
    assert!(!introduces_quote("Ana escribió algo"));
}

#[test]
fn messages_read_in_english_with_their_variables() {
    assert_eq!(language(), "en");
    assert_eq!(t!("app-name"), "Picacho");
    // Kept once: the same text each time.
    assert!(std::ptr::eq(t!("app-name"), t!("app-name")));
    let all = codes();
    let negotiate = |wanted: &[&str]| super::negotiate(wanted.iter(), catalog::COMPLETE);
    assert_eq!(negotiate(&["en-US"]), Some("en"));
    assert_eq!(negotiate(&["en_GB.UTF-8"]), Some("en"));
    assert_eq!(negotiate(&["tlh"]), None);
    // Spanish wherever it's spoken, from BCP 47 tags or POSIX locales.
    for wanted in [
        "es",
        "es-MX",
        "es-419",
        "es_ES.UTF-8",
        "es_ES@euro",
        " es-AR ",
    ] {
        assert_eq!(negotiate(&[wanted]), Some("es"), "{wanted}");
    }
    // German wherever it's spoken.
    for wanted in ["de", "de-AT", "de_CH.UTF-8", "de-DE"] {
        assert_eq!(negotiate(&[wanted]), Some("de"), "{wanted}");
    }
    // French wherever it's spoken.
    for wanted in ["fr", "fr-FR", "fr_CA.UTF-8", "fr-CH"] {
        assert_eq!(negotiate(&[wanted]), Some("fr"), "{wanted}");
    }
    // Japanese.
    for wanted in ["ja", "ja-JP", "ja_JP.UTF-8"] {
        assert_eq!(negotiate(&[wanted]), Some("ja"), "{wanted}");
    }
    // The first Picacho has throughout, in the reader's order.
    assert_eq!(negotiate(&["zh-CN", "es-ES", "en-US"]), Some("zh-Hans"));
    assert_eq!(negotiate(&["zh-TW", "es-ES"]), Some("zh-Hant"));
    assert_eq!(negotiate(&["en-GB", "es"]), Some("en"));
    // Nothing usable.
    assert_eq!(negotiate(&["", "C", "POSIX"]), None);
    let long = format!("es-{}", "x".repeat(100));
    assert_eq!(negotiate(&[long.as_str()]), None);
    // Among every language, as Settings chooses: by region and script.
    for (wanted, code) in [
        ("fr-CA", "fr"),
        ("de_AT.UTF-8", "de"),
        ("pt-BR", "pt-BR"),
        ("pt", "pt-BR"),
        ("pt-PT", "pt-BR"),
        ("ja-JP", "ja"),
        ("zh-Hans", "zh-Hans"),
        ("zh-CN", "zh-Hans"),
        ("zh-SG", "zh-Hans"),
        ("zh-Hant", "zh-Hant"),
        ("zh-TW", "zh-Hant"),
        ("zh-HK", "zh-Hant"),
        ("ar-EG", "ar"),
        ("he-IL", "he"),
        ("iw", "he"),
        ("ru-RU", "ru"),
        ("ru_UA.UTF-8", "ru"),
    ] {
        assert_eq!(super::negotiate([wanted], &all), Some(code), "{wanted}");
    }
    // Plurals and variables, without isolation marks around them.
    let bundle = {
        let mut b = FluentBundle::new_concurrent(vec!["en".parse().unwrap()]);
        b.set_use_isolating(false);
        b.add_resource(
            FluentResource::try_new(
                "n = { $count ->\n [one] One message\n *[other] { $count } messages\n} for { $who }\n"
                    .into(),
            )
            .unwrap(),
        )
        .unwrap();
        b
    };
    let say = |count: usize| {
        let mut args = FluentArgs::new();
        args.set("count", Arg::arg(&count));
        args.set("who", Arg::arg(&"Ana"));
        let m = bundle.get_message("n").unwrap();
        bundle
            .format_pattern(m.value().unwrap(), Some(&args), &mut vec![])
            .into_owned()
    };
    assert_eq!(say(1), "One message for Ana");
    assert_eq!(say(3), "3 messages for Ana");
}

#[test]
fn in_source_and_in_language_last_only_for_their_closure() {
    let outer = current().language;
    let (inner, nested) = in_language("en", || (language(), in_source(language)));
    assert_eq!((inner, nested), ("en", "en"));
    // Back to the chosen language, even after a panic inside.
    assert!(std::panic::catch_unwind(|| in_source(|| panic!("inside"))).is_err());
    assert!(OVERRIDE.with_borrow(Option::is_none));
    assert_eq!(current().language, outer);
}

#[test]
fn the_platforms_list_the_languages_picacho_has() {
    let ours: BTreeSet<String> = catalog::LANGUAGES
        .iter()
        .map(|(code, _)| (*code).to_owned())
        .collect();
    let read = |path: &str| crate::sys::fs::read_to_string(root().join(path)).unwrap();
    let between = |text: &str, start: &str, end: &str| -> String {
        let from = text.find(start).unwrap_or_else(|| panic!("no {start}")) + start.len();
        text[from..][..text[from..].find(end).unwrap()].to_owned()
    };
    // Android 13's per-app language setting.
    let android = read("android/app/src/main/res/xml/locales_config.xml");
    let android: BTreeSet<String> = android
        .split("android:name=\"")
        .skip(1)
        .map(|rest| rest[..rest.find('"').unwrap()].to_owned())
        .collect();
    assert_eq!(android, ours, "res/xml/locales_config.xml");
    // macOS's and iOS's.
    let mac = between(
        &read("packaging/Info.plist"),
        "<key>CFBundleLocalizations</key><array>",
        "</array>",
    );
    let mac: BTreeSet<String> = mac
        .split("<string>")
        .skip(1)
        .map(|rest| rest[..rest.find('<').unwrap()].to_owned())
        .collect();
    assert_eq!(mac, ours, "packaging/Info.plist");
    let ios = between(
        &read("packaging/ios/project.yml"),
        "CFBundleLocalizations: [",
        "]",
    );
    let ios: BTreeSet<String> = ios.split(',').map(|code| code.trim().to_owned()).collect();
    assert_eq!(ios, ours, "packaging/ios/project.yml");
}

/// Windows' culture for a language Picacho has: its installer's and its
/// widgets' manifest resources are named by it.
fn windows_culture(code: &str) -> &'static str {
    match code {
        "en" => "en-US",
        "es" => "es-ES",
        "fr" => "fr-FR",
        "de" => "de-DE",
        "pt-BR" => "pt-BR",
        "ja" => "ja-JP",
        "zh-Hans" => "zh-CN",
        "zh-Hant" => "zh-TW",
        "ar" => "ar-SA",
        "he" => "he-IL",
        "ru" => "ru-RU",
        other => panic!("give {other} a Windows culture (picacho.<culture>.wxl)"),
    }
}

/// Android's resource folder qualifier for a language: `values-es`,
/// `values-pt-rBR`, `values-b+zh+Hans`.
fn android_qualifier(code: &str) -> String {
    match code.split_once('-') {
        None => code.to_owned(),
        Some((language, region)) if region.len() == 2 => format!("{language}-r{region}"),
        Some(_) => format!("b+{}", code.replace('-', "+")),
    }
}

#[test]
fn android_and_windows_name_each_language_as_they_do() {
    assert_eq!(android_qualifier("es"), "es");
    assert_eq!(android_qualifier("pt-BR"), "pt-rBR");
    assert_eq!(android_qualifier("zh-Hant"), "b+zh+Hant");
    for &(code, _) in catalog::LANGUAGES {
        windows_culture(code);
    }
}

#[test]
fn every_locales_folder_is_a_language_picacho_has() {
    let ours: BTreeSet<String> = codes().into_iter().map(str::to_owned).collect();
    let on_disk: BTreeSet<String> = crate::sys::fs::read_dir(root().join("locales"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        on_disk, ours,
        "catalog::LANGUAGES lists every folder in locales/"
    );
    for code in catalog::COMPLETE {
        assert!(ours.contains(*code), "COMPLETE names {code}");
    }
    assert_eq!(catalog::LANGUAGES[0].0, catalog::SOURCE);
    for (&(code, _), &(named, _)) in catalog::LANGUAGES.iter().zip(&catalog::NAMES) {
        assert_eq!(code, named, "NAMES is in LANGUAGES' order");
    }
}

#[test]
fn community_translations_say_how_much_is_done() {
    assert_eq!(percent_of(0, 0), 100);
    assert_eq!(percent_of(10, 10), 100);
    assert_eq!(percent_of(999, 1000), 99);
    assert_eq!(percent_of(1, 1000), 0);
    assert_eq!(percent_of(1, 3), 33);
    for code in catalog::COMPLETE {
        assert_eq!(translated_percent(code), 100, "{code}");
    }
    // Each community translation has started, and isn't complete yet (a
    // finished one moves to COMPLETE).
    for &(code, _) in catalog::LANGUAGES {
        if is_complete(code) {
            continue;
        }
        let percent = translated_percent(code);
        assert!(
            percent < 100,
            "{code} is translated throughout: add it to COMPLETE"
        );
        assert!(
            in_language(code, || t!("tray-open-picacho")) != t!("tray-open-picacho"),
            "{code} has a few messages at least"
        );
    }
    assert_eq!(translated_percent("tlh"), 0);
}

#[test]
fn every_complete_language_has_the_platforms_own_words() {
    let read = |path: &str| {
        crate::sys::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
    };
    let names = |text: &str, start: &str| -> BTreeSet<String> {
        text.split(start)
            .skip(1)
            .map(|rest| rest[..rest.find('"').unwrap()].to_owned())
            .collect()
    };
    let android_source = read("android/app/src/main/res/values/strings.xml");
    let resx_source = read("packaging/windows/widgets/Strings.resx");
    let resw_source = read("packaging/windows/widgets/Strings/en-US/Resources.resw");
    let manifest = read("packaging/windows/widgets/AppxManifest.xml");
    let xcstrings = [
        "packaging/ios/InfoPlist.xcstrings",
        "packaging/ios/Localizable.xcstrings",
        "packaging/ios/Widgets/Localizable.xcstrings",
        "packaging/ios/ShareExtension/Localizable.xcstrings",
        "packaging/ios/NotificationService/Localizable.xcstrings",
    ];
    for code in catalog::COMPLETE {
        let culture = windows_culture(code);
        // The app stores' listing.
        let listing = read(&format!("locales/{code}/store/listing.ftl"));
        for id in [
            "listing-summary",
            "listing-description",
            "listing-caption-compose",
        ] {
            assert!(
                listing.contains(&format!("{id} = ")),
                "{code}: store/listing.ftl lacks {id}"
            );
        }
        // macOS's Info.plist words.
        let lproj = read(&format!("packaging/macos/{code}.lproj/InfoPlist.strings"));
        for key in [
            "\"NSBluetoothAlwaysUsageDescription\" = ",
            "\"Email Message\" = ",
        ] {
            assert!(lproj.contains(key), "{code}.lproj lacks {key}");
        }
        // Windows: the installer, the widgets' text and their manifest's.
        let wxl = read(&format!("packaging/windows/picacho.{culture}.wxl"));
        assert!(
            wxl.contains(&format!("Culture=\"{culture}\"")),
            "picacho.{culture}.wxl"
        );
        assert_eq!(
            names(&wxl, "<String Id=\""),
            names(
                &read("packaging/windows/picacho.en-US.wxl"),
                "<String Id=\""
            ),
            "picacho.{culture}.wxl"
        );
        assert!(
            manifest.contains(&format!(
                "<Resource Language=\"{}\" />",
                culture.to_lowercase()
            )),
            "AppxManifest.xml lacks {culture}"
        );
        let resw = read(&format!(
            "packaging/windows/widgets/Strings/{culture}/Resources.resw"
        ));
        assert_eq!(
            names(&resw, "<data name=\""),
            names(&resw_source, "<data name=\"")
        );
        if *code == catalog::SOURCE {
            continue;
        }
        let resx = read(&format!("packaging/windows/widgets/Strings.{code}.resx"));
        assert_eq!(
            names(&resx, "<data name=\""),
            names(&resx_source, "<data name=\""),
            "Strings.{code}.resx"
        );
        // Android's notifications and widgets.
        let android = read(&format!(
            "android/app/src/main/res/values-{}/strings.xml",
            android_qualifier(code)
        ));
        assert_eq!(
            names(&android, "name=\""),
            names(&android_source, "name=\""),
            "values-{code}/strings.xml"
        );
        // Apple's widgets, extensions and Info.plist.
        for path in xcstrings {
            let json: serde_json::Value = serde_json::from_str(&read(path)).unwrap();
            for (key, entry) in json["strings"].as_object().unwrap() {
                let ours = &entry["localizations"][*code];
                assert!(
                    ours["stringUnit"]["value"].is_string()
                        || ours["variations"]["plural"]["other"]["stringUnit"]["value"].is_string(),
                    "{path}: {key:?} has no {code}"
                );
            }
        }
    }
}

#[test]
fn outgoing_mail_follows_its_own_choice() {
    assert_eq!(in_outgoing(language), "en");
    set_outgoing(Some("en"));
    assert_eq!(in_outgoing(language), "en");
    set_outgoing(Some("tlh"));
    assert_eq!(in_outgoing(language), current().language);
    set_outgoing(None);
    assert_eq!(in_every_language(language), codes());
}

#[test]
fn words_kept_from_before_are_worded_again() {
    let shown = t!("settings-language");
    assert_eq!(reword(shown), Some(shown));
    assert_eq!(reword("Not one of Picacho's messages"), None);
}

#[test]
fn right_to_left_languages_are_told_by_language_and_script() {
    for rtl in [
        "ar",
        "ar-EG",
        "he",
        "he_IL.UTF-8",
        "fa-IR",
        "ur",
        "yi",
        "ckb",
        "az-Arab",
        "pa-Arab",
    ] {
        assert_eq!(language_direction(rtl), Direction::RightToLeft, "{rtl}");
    }
    for ltr in [
        "en",
        "es-MX",
        "az",
        "az-Latn",
        "pa",
        "ja",
        "",
        "C",
        "x".repeat(100).as_str(),
    ] {
        assert_eq!(language_direction(ltr), Direction::LeftToRight, "{ltr}");
    }
    // Picacho's own languages: Arabic and Hebrew right to left.
    for &(code, _) in catalog::LANGUAGES {
        let expected = match code {
            "ar" | "he" => Direction::RightToLeft,
            _ => Direction::LeftToRight,
        };
        assert_eq!(language_direction(code), expected, "{code}");
    }
}

#[test]
fn the_layout_direction_follows_settings_else_the_language() {
    // (The choice itself is the process's: worked out here without it, as
    // other tests lay windows out meanwhile.)
    for (chosen, choice, name) in [
        (None, 0, ""),
        (Some(""), 0, ""),
        (Some("ltr"), 1, "ltr"),
        (Some(" rtl "), 2, "rtl"),
        (Some("sideways"), 0, ""),
    ] {
        assert_eq!(direction_choice_of(chosen), choice, "{chosen:?}");
        assert_eq!(direction_choice_name(choice), name);
    }
    assert_eq!(resolve_direction(0, "en"), Direction::LeftToRight);
    assert_eq!(resolve_direction(0, "ar"), Direction::RightToLeft);
    assert_eq!(resolve_direction(1, "he"), Direction::LeftToRight);
    assert_eq!(resolve_direction(2, "es"), Direction::RightToLeft);
    // Unchosen, as tests run: English's.
    assert_eq!(direction(), Direction::LeftToRight);
}

#[test]
fn text_reads_the_way_its_first_letter_does() {
    assert_eq!(text_direction("שלום, John"), Some(Direction::RightToLeft));
    assert_eq!(text_direction("John: שלום"), Some(Direction::LeftToRight));
    assert_eq!(text_direction("123 — مرحبا"), Some(Direction::RightToLeft));
    assert_eq!(text_direction("1234 !?"), None);
    // An isolated run doesn't decide.
    assert_eq!(
        text_direction("\u{2068}שלום\u{2069} hello"),
        Some(Direction::LeftToRight)
    );
    // Past the first 64 KiB isn't read.
    let long = format!("{}שלום", " ".repeat(70 * 1024));
    assert_eq!(text_direction(&long), None);
    assert!(has_right_to_left("abc שלום"));
    assert!(has_right_to_left("a\u{202B}b"));
    assert!(!has_right_to_left("Ünïcödé, 日本語, \u{2068}x\u{2069}"));
}

#[test]
fn variables_are_isolated_only_where_it_matters() {
    // Left-to-right text throughout: exactly as before, no marks.
    let plain = t!("app-sentences", first = "One.", second = "Two.");
    assert_eq!(plain, "One. Two.");
    // A right-to-left name keeps its place in an English sentence.
    let mixed = t!("app-sentences", first = "שלום.", second = "Two.");
    assert_eq!(mixed, "\u{2068}שלום.\u{2069} \u{2068}Two.\u{2069}");
    // Text written for others never carries them.
    let outgoing = in_outgoing(|| t!("app-sentences", first = "שלום.", second = "Two."));
    assert_eq!(outgoing, "שלום. Two.");
    let in_english = in_language("en", || {
        t!("app-sentences", first = "שלום.", second = "Two.")
    });
    assert_eq!(in_english, "שלום. Two.");
    // Back to isolating after.
    assert!(t!("app-sentences", first = "שלום.", second = "x").contains('\u{2068}'));
    // A right-to-left language keeps them around left-to-right values too.
    assert_eq!(
        settle_isolation("\u{2068}ana@example.com\u{2069} كتب".into(), "ar"),
        "\u{2068}ana@example.com\u{2069} كتب"
    );
    assert_eq!(
        settle_isolation("\u{2068}ana@example.com\u{2069} wrote".into(), "en"),
        "ana@example.com wrote"
    );
    // An override in a value (a spoofed sender name) ends at its isolate's
    // end, rather than reversing the text after it.
    assert_eq!(
        t!("app-sentences", first = "evil\u{202E}gpj", second = "Two."),
        "\u{2068}evil\u{202E}gpj\u{2069} \u{2068}Two.\u{2069}"
    );
    // Selections on a variable's value still match (they see the value,
    // not the marks).
    assert_eq!(t!("app-sentences", first = 1, second = 2), "1 2");
}
