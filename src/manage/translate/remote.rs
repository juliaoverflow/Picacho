//! Translation services reached over the network: DeepL and LibreTranslate.
//! Used only once set up (`keys`: DeepL's key; LibreTranslate's key, or a
//! server of one's own that asks for none) and once the person agreed to
//! send mail to them (`super::consented`); never for encrypted mail.
use super::{Service, keys};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Pieces sent in one request: DeepL takes 50 texts and 128 KiB a request.
const BATCH: usize = 50;
const BATCH_BYTES: usize = 100 * 1024;

/// The languages DeepL translates from (and, with English and Portuguese's
/// variants, into): developers.deepl.com/docs/getting-started/supported-languages.
const DEEPL: &[&str] = &[
    "ar", "bg", "cs", "da", "de", "el", "en", "es", "et", "fi", "fr", "he", "hu", "id", "it", "ja",
    "ko", "lt", "lv", "nb", "nl", "pl", "pt", "ro", "ru", "sk", "sl", "sv", "th", "tr", "uk", "vi",
    "zh",
];

/// A language LibreTranslate translates from, and those it translates it into.
type Languages = Vec<(String, Vec<String>)>;

/// A LibreTranslate server's languages, as last asked.
struct Known {
    /// The server asked, and whether with a key: naming another (in
    /// Settings → Developer) asks again.
    server: (String, bool),
    /// `None` when asking failed.
    languages: Option<Languages>,
    /// When it was asked.
    at: Instant,
}

/// LibreTranslate's languages, asked of its server once (again after a
/// failure, at most every `RETRY`).
static LIBRE_LANGUAGES: Mutex<Option<Known>> = Mutex::new(None);

/// How long a failure to list a server's languages is kept, so a server
/// that's down isn't asked for each message.
const RETRY: Duration = Duration::from_secs(5 * 60);

/// The most read of a language list (LibreTranslate's is some 10 KB).
const MAX_LANGUAGES_BYTES: u64 = 1 << 20;
/// The most languages kept from a list, and targets for each.
const MAX_LANGUAGES: usize = 500;
/// The most read of an error's answer.
const MAX_ERROR_BYTES: u64 = 64 * 1024;
/// The least read of a translation's answer; more for a larger request
/// (JSON's escapes can make the text several times longer).
const MIN_ANSWER_BYTES: u64 = 16 << 20;

pub(super) fn client(timeout: Duration) -> Result<reqwest::blocking::Client> {
    Ok(crate::sync::proxy::http_client()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

/// A response's JSON body, read up to `limit` bytes.
fn bounded_json<T: serde::de::DeserializeOwned>(
    response: reqwest::blocking::Response,
    limit: u64,
) -> Result<T> {
    let text = crate::sync::public_net::bounded_text(response, limit)?;
    Ok(serde_json::from_str(&text)?)
}

/// Whether `service` translates `from` into `to`.
pub fn supports(service: Service, from: &str, to: &str) -> bool {
    match service {
        Service::DeepL => from != to && DEEPL.contains(&from) && DEEPL.contains(&to),
        Service::LibreTranslate => from != to && libre_supports(from, to),
        _ => false,
    }
}

fn libre_supports(from: &str, to: &str) -> bool {
    let Some(server) = keys::libretranslate() else {
        return false;
    };
    let asked = (server.url.clone(), server.key.is_some());
    // Held while asking, so the server is asked once however many wait.
    let mut known = LIBRE_LANGUAGES.lock().unwrap_or_else(|e| e.into_inner());
    let fresh = known
        .as_ref()
        .is_some_and(|k| k.server == asked && (k.languages.is_some() || k.at.elapsed() < RETRY));
    if !fresh {
        // Only the language list is asked for: no mail is sent.
        *known = Some(Known {
            server: asked,
            languages: libre_languages(&server).ok(),
            at: Instant::now(),
        });
    }
    known
        .as_ref()
        .and_then(|k| k.languages.as_ref())
        .is_some_and(|all| languages_include(all, from, to))
}

fn languages_include(all: &Languages, from: &str, to: &str) -> bool {
    all.iter()
        .any(|(code, targets)| code == from && targets.iter().any(|t| t == to))
}

fn libre_languages(server: &keys::LibreTranslate) -> Result<Languages> {
    let response = client(Duration::from_secs(20))?
        .get(server.endpoint("/languages"))
        .send()?
        .error_for_status()?;
    parse_languages(&crate::sync::public_net::bounded_text(
        response,
        MAX_LANGUAGES_BYTES,
    )?)
}

/// A `/languages` answer: each language's base code, and its targets'.
/// A language without `targets` (servers before 1.3) translates into every
/// other language listed.
pub(super) fn parse_languages(text: &str) -> Result<Languages> {
    #[derive(Deserialize)]
    struct Language {
        code: String,
        #[serde(default)]
        targets: Option<Vec<String>>,
    }
    let list: Vec<Language> = serde_json::from_str(text)?;
    let codes: Vec<String> = list
        .iter()
        .take(MAX_LANGUAGES)
        .map(|l| super::base(&l.code))
        .collect();
    Ok(list
        .into_iter()
        .take(MAX_LANGUAGES)
        .zip(&codes)
        .filter(|(_, code)| !code.is_empty())
        .map(|(l, code)| {
            let targets = match l.targets {
                Some(targets) => targets
                    .iter()
                    .take(MAX_LANGUAGES)
                    .map(|t| super::base(t))
                    .collect(),
                None => codes.iter().filter(|c| *c != code).cloned().collect(),
            };
            (code.clone(), targets)
        })
        .collect())
}

/// `segments` in batches small enough for one request each.
fn batches(segments: &[String]) -> Vec<&[String]> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut bytes = 0;
    for (i, s) in segments.iter().enumerate() {
        if i > start && (i - start >= BATCH || bytes + s.len() > BATCH_BYTES) {
            out.push(&segments[start..i]);
            start = i;
            bytes = 0;
        }
        bytes += s.len();
    }
    if start < segments.len() {
        out.push(&segments[start..]);
    }
    out
}

/// `segments` translated by `service`, one for each.
pub fn translate(
    service: Service,
    from: &str,
    to: &str,
    segments: &[String],
) -> Result<Vec<String>> {
    // Where it goes is read once: every batch goes to the same server.
    enum Server {
        DeepL(keys::DeepL),
        Libre(keys::LibreTranslate),
    }
    let unavailable = || t!("manage-translate-unavailable");
    let server = match service {
        Service::DeepL => Server::DeepL(keys::deepl().with_context(unavailable)?),
        Service::LibreTranslate => Server::Libre(keys::libretranslate().with_context(unavailable)?),
        _ => bail!(unavailable()),
    };
    let client = client(Duration::from_secs(60))?;
    let mut out = Vec::with_capacity(segments.len());
    for batch in batches(segments) {
        let translated = match &server {
            Server::DeepL(k) => deepl(&client, k, from, to, batch)?,
            Server::Libre(k) => libre(&client, k, from, to, batch)?,
        };
        ensure!(
            translated.len() == batch.len(),
            t!("manage-translate-incomplete", service = service.label())
        );
        out.extend(translated);
    }
    Ok(out)
}

/// DeepL's code for translating into `to`: English and Portuguese need a
/// variant, taken from the system's region where it names one.
fn deepl_target(to: &str) -> String {
    let region = sys_locale::get_locale()
        .and_then(|l| {
            let mut parts = l.split(['-', '_']);
            (super::base(parts.next()?) == to).then(|| parts.next().map(str::to_ascii_uppercase))?
        })
        .unwrap_or_default();
    match (to, region.as_str()) {
        ("en", "GB" | "IE" | "AU" | "NZ" | "ZA" | "IN") => "EN-GB".into(),
        ("en", _) => "EN-US".into(),
        ("pt", "PT" | "AO" | "MZ") => "PT-PT".into(),
        ("pt", _) => "PT-BR".into(),
        ("zh", "TW" | "HK" | "MO") => "ZH-HANT".into(),
        ("zh", _) => "ZH-HANS".into(),
        _ => to.to_ascii_uppercase(),
    }
}

fn deepl(
    client: &reqwest::blocking::Client,
    k: &keys::DeepL,
    from: &str,
    to: &str,
    texts: &[String],
) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Translation {
        text: String,
    }
    #[derive(Deserialize)]
    struct Answer {
        translations: Vec<Translation>,
    }
    let response = client
        .post(format!("{}/v2/translate", k.base()))
        .header("Authorization", format!("DeepL-Auth-Key {}", k.key))
        .json(&serde_json::json!({
            "text": texts,
            "source_lang": from.to_ascii_uppercase(),
            "target_lang": deepl_target(to),
            "preserve_formatting": true,
        }))
        .send()
        .with_context(|| t!("manage-translate-couldnt-reach", service = "DeepL"))?;
    let status = response.status();
    ensure!(
        status.is_success(),
        match status.as_u16() {
            403 => t!("manage-translate-key-refused", service = "DeepL"),
            456 => t!("manage-translate-quota", service = "DeepL"),
            _ => t!(
                "manage-translate-answered",
                service = "DeepL",
                status = status.as_u16()
            ),
        }
    );
    let answer: Answer = bounded_json(response, answer_limit(texts))?;
    Ok(answer.translations.into_iter().map(|t| t.text).collect())
}

pub(super) fn libre(
    client: &reqwest::blocking::Client,
    server: &keys::LibreTranslate,
    from: &str,
    to: &str,
    texts: &[String],
) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Answer {
        #[serde(rename = "translatedText")]
        translated: Vec<String>,
    }
    let mut body = serde_json::json!({
        "q": texts,
        "source": from,
        "target": to,
        "format": "text",
    });
    // A server of one's own may ask for no key: none is sent.
    if let Some(key) = &server.key {
        body["api_key"] = key.as_str().into();
    }
    let response = client
        .post(server.endpoint("/translate"))
        .json(&body)
        .send()
        .with_context(|| t!("manage-translate-couldnt-reach", service = "LibreTranslate"))?;
    let status = response.status();
    if !status.is_success() {
        let said = crate::sync::public_net::bounded_text(response, MAX_ERROR_BYTES)
            .ok()
            .and_then(|text| libre_error(&text));
        bail!(libre_failure(
            status.as_u16(),
            said.as_deref(),
            server.key.is_some()
        ));
    }
    let answer: Answer = bounded_json(response, answer_limit(texts))?;
    Ok(answer.translated)
}

/// The most read of a translation's answer to `texts`.
fn answer_limit(texts: &[String]) -> u64 {
    let sent: u64 = texts.iter().map(|t| t.len() as u64).sum();
    MIN_ANSWER_BYTES.max(sent.saturating_mul(8))
}

/// The `error` of a LibreTranslate error's answer, made safe to show: one
/// line of at most 200 characters, without control characters.
pub(super) fn libre_error(text: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Failure {
        error: String,
    }
    let failure: Failure = serde_json::from_str(text).ok()?;
    let mut said: String = failure
        .error
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if said.is_empty() {
        return None;
    }
    if let Some((cut, _)) = said.char_indices().nth(200) {
        said.truncate(cut);
        said.push('…');
    }
    Some(said)
}

/// What a LibreTranslate server's refusal (`status`, with its `error`)
/// means for the person. A 403, or a 400 about the key, is the key:
/// turned down, or (sent without one) wanted.
pub(super) fn libre_failure(status: u16, said: Option<&str>, with_key: bool) -> String {
    const SERVICE: &str = "LibreTranslate";
    let about_key = said.is_some_and(|s| {
        let s = s.to_ascii_lowercase();
        s.contains("api key") || s.contains("api_key") || s.contains("apikey")
    });
    if status == 403 || (status == 400 && about_key) {
        return if with_key {
            t!("manage-translate-key-refused", service = SERVICE)
        } else {
            t!(
                "manage-translate-key-needed",
                service = SERVICE,
                variable = "PICACHO_LIBRETRANSLATE_API_KEY"
            )
        };
    }
    match status {
        429 if with_key => t!("manage-translate-quota", service = SERVICE),
        429 => t!("manage-translate-busy", service = SERVICE),
        _ => match said {
            Some(said) => t!(
                "manage-translate-answered-with",
                service = SERVICE,
                status = status,
                message = said
            ),
            None => t!(
                "manage-translate-answered",
                service = SERVICE,
                status = status
            ),
        },
    }
}

#[cfg(test)]
pub(super) fn batch_sizes(segments: &[String]) -> Vec<usize> {
    batches(segments).iter().map(|b| b.len()).collect()
}
