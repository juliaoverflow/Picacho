//! multipart/multilingual (RFC 8255): one message carrying the same text
//! in several languages. Its first part is a preface for mail apps that
//! don't know the type; then come the language parts, each with a
//! Content-Language and usually a message/rfc822 of its own; last may come
//! a language-independent part (`zxx`). The reader shows the one part in
//! the person's language (§4), with that part's Subject (§7).
use super::{Content, MAX_LEAVES, ReadAs, is_nested, nested_part, read_content};
use crate::manage::model::LanguageVersion;
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use mailparse::{MailHeaderMap, ParsedMail};
use unic_langid::LanguageIdentifier;

/// The most parts of a multipart/multilingual looked at: a message in more
/// languages than this is made to cost work, not to be read.
const MAX_LANGUAGE_PARTS: usize = 64;
/// The most tags read from one Content-Language field.
const MAX_TAGS: usize = 8;
/// The most levels searched for the multilingual part: it is the message
/// itself, or a part of a list's or signature's wrapping around it.
const MAX_DEPTH: usize = 4;

/// The multipart/multilingual part of `p`'s tree, where it has one: the
/// message itself or one a few levels in (a list's footer, a signature
/// around it).
pub(super) fn find<'a>(p: &'a ParsedMail<'a>) -> Option<&'a ParsedMail<'a>> {
    fn walk<'a>(p: &'a ParsedMail<'a>, depth: usize) -> Option<&'a ParsedMail<'a>> {
        if is_multilingual(p) {
            return Some(p);
        }
        if depth >= MAX_DEPTH || !p.ctype.mimetype.starts_with("multipart/") {
            return None;
        }
        p.subparts.iter().find_map(|s| walk(s, depth + 1))
    }
    walk(p, 0)
}

fn is_multilingual(p: &ParsedMail<'_>) -> bool {
    p.ctype
        .mimetype
        .eq_ignore_ascii_case("multipart/multilingual")
}

/// Whether a part holds a message of its own (the language parts' usual
/// form), whose content is read from its body.
pub(super) fn is_message(p: &ParsedMail<'_>) -> bool {
    let m = &p.ctype.mimetype;
    m.eq_ignore_ascii_case("message/rfc822") || m.eq_ignore_ascii_case("message/global")
}

/// A part's language tags (Content-Language, RFC 3282: comma-separated,
/// comments allowed), lowercase.
fn tags(p: &ParsedMail<'_>) -> Vec<String> {
    let Some(value) = p.headers.get_first_value("Content-Language") else {
        return Vec::new();
    };
    let mut plain = String::new();
    let mut depth = 0usize;
    for c in value.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    plain
        .split(',')
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| !t.is_empty())
        .take(MAX_TAGS)
        .collect()
}

/// A part's Content-Translation-Type (§6), lowercase; empty where none.
fn translation(p: &ParsedMail<'_>) -> String {
    p.headers
        .get_first_value("Content-Translation-Type")
        .map(|t| t.trim().to_ascii_lowercase())
        .unwrap_or_default()
}

/// One tagged part of a multilingual message, as `order` weighs it: its
/// language tags (lowercase) and whether a machine translated it.
pub(crate) struct Offered {
    pub(crate) tags: Vec<String>,
    pub(crate) automated: bool,
}

/// The order to try a multilingual message's tagged parts in (§4), as
/// places in `parts`: the one the reader `chosen`, where they chose; the
/// one best matching `wanted` (BCP 47 tags, most preferred first; RFC 4647
/// matching, by way of fluent-langneg); where none matches, the
/// language-independent part (`zxx`), then the first language (the one
/// the sender expected the reader to know, §3.2). The rest follow, for a
/// part that turns out to hold no text.
pub(crate) fn order(parts: &[Offered], wanted: &[String], chosen: Option<usize>) -> Vec<usize> {
    let independent = |o: &Offered| o.tags.iter().any(|t| t == "zxx");
    let mut out: Vec<usize> = Vec::new();
    out.extend(chosen.filter(|&c| c < parts.len()));
    out.extend(best_match(parts, wanted));
    out.extend(parts.iter().position(independent));
    out.extend((0..parts.len()).filter(|&i| !independent(&parts[i])));
    let mut seen = std::collections::HashSet::new();
    out.retain(|i| seen.insert(*i));
    out
}

/// The part for the first of `wanted` that any part matches: the closest
/// match (exact, then by language, script and region), except that a
/// machine's translation gives way to a person's or the original in the
/// same language (§4: an original may be preferred to a translation).
fn best_match(parts: &[Offered], wanted: &[String]) -> Option<usize> {
    let mut available: Vec<(LanguageIdentifier, usize)> = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        for tag in part.tags.iter().filter(|t| *t != "zxx") {
            if let Ok(id) = tag.parse::<LanguageIdentifier>() {
                available.push((id, i));
            }
        }
    }
    let ids: Vec<LanguageIdentifier> = available.iter().map(|(id, _)| id.clone()).collect();
    for w in wanted {
        let Ok(requested) = w.parse::<LanguageIdentifier>() else {
            continue;
        };
        if requested.language.is_empty() {
            continue;
        }
        let matched = negotiate_languages(
            std::slice::from_ref(&requested),
            &ids,
            None,
            NegotiationStrategy::Filtering,
        );
        // Each match in order, as the part it's from.
        let found: Vec<usize> = matched
            .iter()
            .flat_map(|m| {
                available
                    .iter()
                    .filter(move |(id, _)| id == *m)
                    .map(|(_, i)| *i)
            })
            .collect();
        if let Some(&i) = found
            .iter()
            .enumerate()
            .min_by_key(|(order, i)| (parts[**i].automated, *order))
            .map(|(_, i)| i)
        {
            return Some(i);
        }
    }
    None
}

/// `multilingual`'s tagged parts, the language versions, in its order.
fn tagged<'a>(multilingual: &'a ParsedMail<'a>) -> Vec<(&'a ParsedMail<'a>, Vec<String>)> {
    multilingual
        .subparts
        .iter()
        .take(MAX_LANGUAGE_PARTS)
        .map(|p| (p, tags(p)))
        .filter(|(_, tags)| !tags.is_empty())
        .collect()
}

/// The languages `multilingual` comes in (`Mail::languages`), none shown.
pub(super) fn versions(multilingual: &ParsedMail<'_>) -> Vec<LanguageVersion> {
    tagged(multilingual)
        .into_iter()
        .map(|(p, tags)| LanguageVersion {
            tag: original_tag(p).unwrap_or_else(|| tags[0].clone()),
            translation: translation(p),
            shown: false,
        })
        .collect()
}

/// A part's first language tag as its sender wrote it (`en-GB`).
fn original_tag(p: &ParsedMail<'_>) -> Option<String> {
    let value = p.headers.get_first_value("Content-Language")?;
    let first = value.split([',', '(']).next()?.trim();
    (!first.is_empty() && first.len() <= 64).then(|| first.to_owned())
}

/// The language versions of `multilingual` to read, best first (`order`),
/// each with its place among them. Empty when the message has no
/// language parts, to be read as multipart/mixed.
pub(super) fn candidates<'a>(
    multilingual: &'a ParsedMail<'a>,
    wanted: &[String],
    chosen: Option<usize>,
) -> Vec<(usize, &'a ParsedMail<'a>)> {
    let parts = tagged(multilingual);
    let offered: Vec<Offered> = parts
        .iter()
        .map(|(p, tags)| Offered {
            tags: tags.clone(),
            automated: translation(p) == "automated",
        })
        .collect();
    order(&offered, wanted, chosen)
        .into_iter()
        .map(|i| (i, parts[i].0))
        .collect()
}

/// Reads the language version of `m` chosen for the reader into `out`:
/// the best that holds any text (`candidates`), a message of its own (its
/// Subject kept) or plain parts, with its pictures and files. `here`
/// numbers `m`'s leaves as the message lists them; a version's own files
/// are numbered past them (`nested_part`). With no language parts it's
/// read as multipart/mixed (§4).
pub(super) fn read_language(
    m: &ParsedMail<'_>,
    with_inline: bool,
    read: ReadAs,
    depth: usize,
    here: &dyn Fn(&ParsedMail<'_>) -> Option<usize>,
    out: &mut Content,
) {
    let numbered = |leaf: &ParsedMail<'_>, _: usize| here(leaf);
    let wanted = crate::i18n::reading_languages();
    let candidates = candidates(m, &wanted, read.language);
    if candidates.is_empty() {
        for part in m.subparts.iter().take(MAX_LEAVES) {
            read_content(part, with_inline, read, depth + 1, &numbered, out);
        }
        return;
    }
    for (version, part) in candidates {
        let mut found = Content {
            inline: std::mem::take(&mut out.inline),
            unpacked: out.unpacked,
            decoded: out.decoded,
            ..Content::default()
        };
        if is_message(part) {
            let Ok(bytes) = part.get_body_raw() else {
                out.inline = found.inline;
                continue;
            };
            let Ok(inner) = mailparse::parse_mail(&bytes) else {
                out.inline = found.inline;
                continue;
            };
            let outer = here(part).filter(|&o| !is_nested(o));
            let inner_number = |_: &ParsedMail<'_>, i: usize| nested_part(outer?, i);
            read_content(
                &inner,
                with_inline,
                read,
                depth + 1,
                &inner_number,
                &mut found,
            );
            found.subject = subject(&inner);
        } else {
            read_content(part, with_inline, read, depth + 1, &numbered, &mut found);
        }
        out.inline = std::mem::take(&mut found.inline);
        out.unpacked = found.unpacked;
        out.decoded = found.decoded;
        if found.body.trim().is_empty() && found.html.is_none() {
            continue;
        }
        if out.body.is_empty() {
            out.body = found.body;
        } else if !found.body.trim().is_empty() {
            out.body.push_str("\n\n");
            out.body.push_str(found.body.trim_end());
        }
        if out.html.is_none() {
            out.html = found.html;
        }
        if out.subject.is_none() {
            out.subject = found.subject;
        }
        out.attachments.extend(found.attachments);
        if out.languages.is_empty() {
            let mut versions = versions(m);
            if let Some(v) = versions.get_mut(version) {
                v.shown = true;
            }
            out.languages = versions;
        }
        return;
    }
}

/// The Subject of a chosen language part that holds a message (§7), where
/// it has one.
pub(super) fn subject(inner: &ParsedMail<'_>) -> Option<String> {
    inner
        .headers
        .get_first_value("Subject")
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(parts: &[(&str, &str, &str)]) -> Vec<u8> {
        let mut raw = String::from(
            "From: a@example.com\r\nSubject: Top\r\nContent-Type: multipart/multilingual; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nPreface\r\n",
        );
        for (language, translation, text) in parts {
            raw.push_str(&format!(
                "--b\r\nContent-Type: message/rfc822\r\nContent-Language: {language}\r\nContent-Translation-Type: {translation}\r\n\r\nSubject: {text}\r\n\r\n{text}\r\n"
            ));
        }
        raw.push_str("--b--\r\n");
        raw.into_bytes()
    }

    fn chosen(raw: &[u8], wanted: &[&str]) -> String {
        let p = mailparse::parse_mail(raw).unwrap();
        let m = find(&p).unwrap();
        let wanted: Vec<String> = wanted.iter().map(|w| w.to_string()).collect();
        let first = candidates(m, &wanted, None)[0].1;
        String::from_utf8(first.get_body_raw().unwrap()).unwrap()
    }

    #[test]
    fn the_readers_language_is_chosen() {
        let raw = message(&[("en-GB", "original", "Hello"), ("es", "human", "Hola")]);
        assert!(chosen(&raw, &["es-MX", "en"]).contains("Hola"));
        assert!(chosen(&raw, &["en-US"]).contains("Hello"));
        assert!(chosen(&raw, &["fr", "es"]).contains("Hola"));
    }

    #[test]
    fn without_a_match_the_independent_part_then_the_first_language() {
        let raw = message(&[("de", "original", "Hallo"), ("es", "human", "Hola")]);
        assert!(chosen(&raw, &["ja"]).contains("Hallo"));
        assert!(chosen(&raw, &[]).contains("Hallo"));
        let raw = message(&[("de", "original", "Hallo"), ("zxx", "", "Picture")]);
        assert!(chosen(&raw, &["ja"]).contains("Picture"));
    }

    #[test]
    fn an_original_is_preferred_to_a_machines_translation() {
        let raw = message(&[
            ("fr", "automated", "Bonjour (machine)"),
            ("fr-CA", "original", "Bonjour"),
        ]);
        assert!(!chosen(&raw, &["fr"]).contains("machine"));
        assert!(!chosen(&raw, &["fr-CA"]).contains("machine"));
        let raw = message(&[("en", "original", "Hello"), ("fr", "automated", "Bonjour")]);
        assert!(chosen(&raw, &["fr", "en"]).contains("Bonjour"));
    }

    #[test]
    fn languages_are_read_with_comments_and_several_tags() {
        let raw = message(&[
            ("en", "original", "Hello"),
            ("es-MX, fr (both)", "human", "Hola"),
        ]);
        assert!(chosen(&raw, &["fr-FR"]).contains("Hola"));
    }

    #[test]
    fn script_decides_between_chinese_parts() {
        let raw = message(&[
            ("zh-Hans", "original", "Simplified"),
            ("zh-Hant", "human", "Traditional"),
        ]);
        assert!(chosen(&raw, &["zh-Hant-TW"]).contains("Traditional"));
        assert!(chosen(&raw, &["zh-Hans"]).contains("Simplified"));
    }

    /// RFC 8255 §8.3's example, read whole: the reader's language's text,
    /// HTML and Subject; neither the preface nor the other language; the
    /// language-independent picture listed as the message's own file.
    #[test]
    fn a_multilingual_message_is_read_in_one_language() -> anyhow::Result<()> {
        let raw = concat!(
            "From: Nik@example.com\r\nSubject: Example of a message in Spanish and English\r\n",
            "MIME-Version: 1.0\r\nContent-Type: multipart/multilingual; boundary=\"0118\"\r\n\r\n",
            "--0118\r\nContent-Type: text/plain; charset=UTF-8\r\nContent-Disposition: inline\r\n\r\n",
            "This is a message in multiple languages.\r\n",
            "--0118\r\nContent-Type: message/rfc822\r\nContent-Language: es\r\n",
            "Content-Translation-Type: human\r\nContent-Disposition: inline\r\n\r\n",
            "Subject: =?UTF-8?Q?Ejemplo_pr=C3=A1ctico?=\r\n",
            "Content-Type: multipart/alternative; boundary=\"5301\"\r\nMIME-Version: 1.0\r\n\r\n",
            "--5301\r\nContent-Type: text/plain\r\n\r\nHola, en su idioma.\r\n",
            "--5301\r\nContent-Type: text/html\r\n\r\n<b>Hola</b>\r\n--5301--\r\n",
            "--0118\r\nContent-Type: message/rfc822\r\nContent-Language: en\r\n",
            "Content-Translation-Type: original\r\nContent-Disposition: inline\r\n\r\n",
            "Subject: Example\r\nContent-Type: text/plain\r\n\r\nHello, in your language.\r\n",
            "--0118\r\nContent-Type: message/rfc822; name=\"Icon\"\r\nContent-Language: zxx\r\n",
            "Content-Disposition: inline\r\n\r\nContent-Type: image/png; name=\"icon.png\"\r\n\r\nPNG\r\n",
            "--0118--\r\n",
        );
        let a = crate::manage::model::Account::new(crate::manage::model::Provider::Imap);
        let m = crate::sync::mime::parse_message(
            raw.as_bytes(),
            &a,
            "x:INBOX:1:1",
            crate::manage::model::Folder::Inbox,
            "INBOX",
            1,
        )?;
        // Tests read in English.
        assert_eq!(m.subject, "Example");
        assert_eq!(m.body.as_deref(), Some("Hello, in your language."));
        assert!(m.html.is_none());
        assert_eq!(m.snippet, "Hello, in your language.");
        // The other versions' parts, the picture among them, aren't this one's.
        assert!(m.attachments().is_empty());
        let shown: Vec<_> = m
            .languages()
            .iter()
            .map(|v| (v.tag.as_str(), v.translation.as_str(), v.shown))
            .collect();
        assert_eq!(
            shown,
            [
                ("es", "human", false),
                ("en", "original", true),
                ("zxx", "", false)
            ]
        );
        // Read in another of its languages, as the reader can choose.
        let read = crate::sync::mime::ReadAs {
            charset: None,
            language: Some(0),
            typed: false,
        };
        let m = crate::sync::mime::parse_message_as(
            raw.as_bytes(),
            &a,
            "x:INBOX:1:1",
            crate::manage::model::Folder::Inbox,
            "INBOX",
            1,
            read,
        )?;
        assert_eq!(m.subject, "Ejemplo práctico");
        assert_eq!(m.body.as_deref(), Some("Hola, en su idioma."));
        assert_eq!(m.html.as_deref(), Some("<b>Hola</b>"));
        assert!(m.languages()[0].shown && !m.languages()[1].shown);
        Ok(())
    }

    /// The shown version's own files are listed, numbered past the
    /// message's leaves, and found again by that number; the other
    /// version's aren't listed.
    #[test]
    fn the_shown_versions_files_are_listed_and_found_again() -> anyhow::Result<()> {
        let version = |language: &str, text: &str, file: &str| {
            format!(
                "--0118\r\nContent-Type: message/rfc822\r\nContent-Language: {language}\r\n\r\n\
                 Subject: {text}\r\nContent-Type: multipart/mixed; boundary=in\r\n\r\n\
                 --in\r\nContent-Type: text/plain\r\n\r\n{text}\r\n\
                 --in\r\nContent-Type: application/pdf; name={file}\r\n\
                 Content-Disposition: attachment; filename={file}\r\n\r\n%PDF {file}\r\n--in--\r\n"
            )
        };
        let raw = format!(
            "Subject: S\r\nContent-Type: multipart/mixed; boundary=out\r\n\r\n\
             --out\r\nContent-Type: multipart/multilingual; boundary=0118\r\n\r\n\
             --0118\r\nContent-Type: text/plain\r\n\r\nPreface\r\n{}{}--0118--\r\n\
             --out\r\nContent-Type: text/csv\r\nContent-Disposition: attachment; filename=all.csv\r\n\r\na,b\r\n--out--\r\n",
            version("de", "Hallo", "de.pdf"),
            version("en", "Hello", "en.pdf"),
        );
        let a = crate::manage::model::Account::new(crate::manage::model::Provider::Imap);
        let m = crate::sync::mime::parse_message(
            raw.as_bytes(),
            &a,
            "x:INBOX:1:1",
            crate::manage::model::Folder::Inbox,
            "INBOX",
            1,
        )?;
        assert_eq!(m.body.as_deref(), Some("Hello"));
        let files: Vec<_> = m
            .attachments()
            .iter()
            .map(|f| (f.name.as_str(), f.part))
            .collect();
        // Leaves: the preface, German, English, the CSV.
        assert_eq!(files[0].0, "en.pdf");
        assert!(crate::sync::mime::is_nested(files[0].1));
        assert_eq!(files[1], ("all.csv", 3));
        let parsed = mailparse::parse_mail(raw.as_bytes())?;
        assert_eq!(
            crate::sync::mime::part_bytes(&parsed, files[0].1)?,
            b"%PDF en.pdf"
        );
        assert_eq!(crate::sync::mime::part_bytes(&parsed, 3)?, b"a,b");
        // A number past what's there finds nothing.
        assert!(crate::sync::mime::part_bytes(&parsed, files[0].1 + 5).is_err());
        Ok(())
    }

    /// Without the language parts' tags, it's read as multipart/mixed.
    #[test]
    fn untagged_parts_are_read_as_mixed() -> anyhow::Result<()> {
        let raw = "Subject: S\r\nContent-Type: multipart/multilingual; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nFirst\r\n--b\r\nContent-Type: text/plain\r\n\r\nSecond\r\n--b--\r\n";
        let a = crate::manage::model::Account::new(crate::manage::model::Provider::Imap);
        let m = crate::sync::mime::parse_message(
            raw.as_bytes(),
            &a,
            "x:INBOX:1:1",
            crate::manage::model::Folder::Inbox,
            "INBOX",
            1,
        )?;
        assert_eq!(m.subject, "S");
        let body = m.body.as_deref().unwrap_or_default();
        assert!(body.contains("First") && body.contains("Second"), "{body}");
        Ok(())
    }
}
