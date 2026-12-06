//! The console shim's messages in the system's language: the `cli-shim-…`
//! messages of each `locales/<language>/platform.ftl`, made into a table by
//! build.rs (`shim_messages`), so the shim needs none of Picacho's Fluent
//! machinery. A language without a message shows English's.

include!(concat!(env!("OUT_DIR"), "/shim_messages.rs"));

/// The most characters of a language tag looked at: real tags are far
/// shorter, and the environment could hold anything.
const MAX_TAG: usize = 64;

/// The text of `id` in the system's language, its `{ $name }` placeables
/// filled in from `args`.
pub fn text(id: &str, args: &[(&str, String)]) -> String {
    let wanted = sys_locale::get_locales();
    let language = choose(wanted, MESSAGES.iter().map(|(code, _)| *code));
    format_in(language, id, args)
}

/// `id` in `language` (else English, else the id itself), filled in.
fn format_in(language: Option<&str>, id: &str, args: &[(&str, String)]) -> String {
    let find = |code: &str| {
        MESSAGES
            .iter()
            .find(|(c, _)| *c == code)
            .and_then(|(_, messages)| messages.iter().find(|(i, _)| *i == id))
            .map(|(_, text)| *text)
    };
    let pattern = language.and_then(find).or_else(|| find("en")).unwrap_or(id);
    fill(pattern, args)
}

/// `pattern` with each `{ $name }` replaced by `args`' value for it (left
/// as it is where none is given). Values are put in as they are, never
/// read as placeables themselves.
fn fill(pattern: &str, args: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(pattern.len());
    let mut rest = pattern;
    while let Some(start) = rest.find('{') {
        let Some(end) = rest[start..].find('}') else {
            break;
        };
        out.push_str(&rest[..start]);
        let inner = rest[start + 1..start + end].trim();
        let value = inner
            .strip_prefix('$')
            .and_then(|name| args.iter().find(|(n, _)| *n == name));
        match value {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[start..start + end + 1]),
        }
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    out
}

/// The language tag `wanted` names (BCP 47, or a POSIX locale such as
/// `es_ES.UTF-8@euro`), normalized: hyphens, the language in lower case,
/// Hebrew's old code `iw` as `he`, and Chinese given its script where only
/// a region is named (Taiwan's, Hong Kong's and Macau's Traditional).
fn normalize(wanted: &str) -> Option<String> {
    let tag = wanted.split(['.', '@']).next()?.trim();
    if tag.is_empty() || tag.len() > MAX_TAG || tag == "C" || tag == "POSIX" {
        return None;
    }
    let mut parts: Vec<String> = tag.split(['-', '_']).map(str::to_owned).collect();
    if parts
        .iter()
        .any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_alphanumeric()))
    {
        return None;
    }
    parts[0].make_ascii_lowercase();
    if parts[0] == "iw" {
        parts[0] = "he".into();
    }
    if parts[0] == "zh" {
        let script = parts.iter().skip(1).find(|p| p.len() == 4).cloned();
        let region = parts.iter().skip(1).find(|p| p.len() == 2 || p.len() == 3);
        let script = script.unwrap_or_else(|| {
            let traditional = region
                .is_some_and(|r| matches!(r.to_ascii_uppercase().as_str(), "TW" | "HK" | "MO"));
            (if traditional { "Hant" } else { "Hans" }).into()
        });
        let mut script = script.to_ascii_lowercase();
        script[..1].make_ascii_uppercase();
        return Some(format!("zh-{script}"));
    }
    Some(parts.join("-"))
}

/// The first of `wanted` (most preferred first) that is `among` the
/// languages there are: by the whole tag (pt-BR, zh-Hant), else by its
/// language alone (es-MX → es; pt-PT → pt-BR, as the only Portuguese).
fn choose<'a, S: AsRef<str>>(
    wanted: impl IntoIterator<Item = S>,
    among: impl Iterator<Item = &'a str> + Clone,
) -> Option<&'a str> {
    for wanted in wanted {
        let Some(tag) = normalize(wanted.as_ref()) else {
            continue;
        };
        if let Some(code) = among.clone().find(|c| c.eq_ignore_ascii_case(&tag)) {
            return Some(code);
        }
        let language = tag.split('-').next().unwrap_or_default();
        let by_language = among.clone().find(|c| {
            c.split('-')
                .next()
                .is_some_and(|l| l.eq_ignore_ascii_case(language))
        });
        if by_language.is_some() {
            return by_language;
        }
    }
    None
}

#[cfg(test)]
#[path = "messages_tests.rs"]
mod tests;
