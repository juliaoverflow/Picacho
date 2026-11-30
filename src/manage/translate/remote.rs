//! Translation services reached over the network: DeepL and LibreTranslate.
//! Used only with their API key set (`keys`) and once the person agreed to
//! send mail to them (`super::consented`); never for encrypted mail.
use super::{Service, keys};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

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

/// LibreTranslate's languages, asked of its server once.
static LIBRE_LANGUAGES: LazyLock<Mutex<Option<Languages>>> = LazyLock::new(Mutex::default);

fn client() -> Result<reqwest::blocking::Client> {
    Ok(crate::sync::proxy::http_client()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .timeout(Duration::from_secs(60))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
        .build()?)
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
    let mut known = LIBRE_LANGUAGES.lock().unwrap_or_else(|e| e.into_inner());
    if known.is_none() {
        // Only the language list is asked for: no mail is sent.
        *known = libre_languages().ok();
    }
    known.as_ref().is_some_and(|all| {
        all.iter()
            .any(|(code, targets)| code == from && targets.iter().any(|t| t == to))
    })
}

fn libre_languages() -> Result<Languages> {
    #[derive(Deserialize)]
    struct Language {
        code: String,
        #[serde(default)]
        targets: Vec<String>,
    }
    let k = keys::libretranslate().context("no key")?;
    let list: Vec<Language> = client()?
        .get(format!("{}/languages", k.url))
        .send()?
        .error_for_status()?
        .json()?;
    Ok(list
        .into_iter()
        .map(|l| {
            let base = super::base(&l.code);
            let targets = l.targets.iter().map(|t| super::base(t)).collect();
            (base, targets)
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
    let client = client()?;
    let mut out = Vec::with_capacity(segments.len());
    for batch in batches(segments) {
        let translated = match service {
            Service::DeepL => deepl(&client, from, to, batch)?,
            Service::LibreTranslate => libre(&client, from, to, batch)?,
            _ => bail!(t!("manage-translate-unavailable")),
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
    let k = keys::deepl().with_context(|| t!("manage-translate-unavailable"))?;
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
    let answer: Answer = response.json()?;
    Ok(answer.translations.into_iter().map(|t| t.text).collect())
}

fn libre(
    client: &reqwest::blocking::Client,
    from: &str,
    to: &str,
    texts: &[String],
) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Answer {
        #[serde(rename = "translatedText")]
        translated: Vec<String>,
    }
    let k = keys::libretranslate().with_context(|| t!("manage-translate-unavailable"))?;
    let response = client
        .post(format!("{}/translate", k.url))
        .json(&serde_json::json!({
            "q": texts,
            "source": from,
            "target": to,
            "format": "text",
            "api_key": k.key,
        }))
        .send()
        .with_context(|| t!("manage-translate-couldnt-reach", service = "LibreTranslate"))?;
    let status = response.status();
    ensure!(
        status.is_success(),
        match status.as_u16() {
            400 | 403 => t!("manage-translate-key-refused", service = "LibreTranslate"),
            429 => t!("manage-translate-quota", service = "LibreTranslate"),
            _ => t!(
                "manage-translate-answered",
                service = "LibreTranslate",
                status = status.as_u16()
            ),
        }
    );
    let answer: Answer = response.json()?;
    Ok(answer.translated)
}

#[cfg(test)]
pub(super) fn batch_sizes(segments: &[String]) -> Vec<usize> {
    batches(segments).iter().map(|b| b.len()).collect()
}
