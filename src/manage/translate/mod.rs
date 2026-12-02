//! Translating mail into the reader's language. Off by default (Settings →
//! Reading → Translation); once on, the reader offers to translate a
//! message written in a language the person doesn't read.
//!
//! Who translates, first that can:
//! - The system's own translation, on the device: Apple's Translation
//!   framework on macOS and iOS (26 and later), Google's ML Kit on Android
//!   where Google Play services are installed (the `play` build only).
//! - A translation service (DeepL, LibreTranslate), each only when set up
//!   (`keys`: its API key, or LibreTranslate's server of one's own, which
//!   may take none), only after the person agreed to send mail to it (to
//!   that server), and never for encrypted mail.
//! - Envoy Translate, Picacho's own models (`local_ai::marian`, the
//!   `envoy` feature), on the device, each language pair downloaded when asked
//!   for. Settings can put them first ("Use Picacho's own models").
//!
//! The text is translated where it is: each piece of an HTML message's
//! text in place (links, pictures and layout kept), a plain message
//! paragraph by paragraph (`text`). The language is told from the text
//! itself (`detect`), the same way on every platform.
pub mod detect;
pub mod keys;
pub mod remote;
mod system;
pub mod text;

use crate::manage::store::Store;
use anyhow::{Result, bail};

/// Preference: translation is offered ("true"; off when unset).
pub const ENABLED_PREFERENCE: &str = "translate";
/// Preference: Picacho's own models (OPUS-MT) come before the system's and
/// the services ("true").
pub const OWN_MODELS_PREFERENCE: &str = "translate_own_models";
/// Preference: the language translations are into (a BCP 47 base language
/// like "de"; unset: the system's).
pub const TARGET_PREFERENCE: &str = "translate_to";
/// Preference: languages read without translating, besides the target
/// (comma-separated base languages).
pub const READ_PREFERENCE: &str = "translate_read";
/// Preference: languages translated as soon as a message opens.
pub const ALWAYS_PREFERENCE: &str = "translate_always";
/// Preference: languages never offered for translation.
pub const NEVER_PREFERENCE: &str = "translate_never";
/// Preference: the services the person agreed to send mail to (ids).
pub const CONSENT_PREFERENCE: &str = "translate_consent";

/// Who translates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Service {
    /// Apple's Translation framework (macOS, iOS).
    Apple,
    /// Google's ML Kit (Android, with Google Play services).
    MlKit,
    /// DeepL's API (`PICACHO_DEEPL_API_KEY`).
    DeepL,
    /// A LibreTranslate server (`PICACHO_LIBRETRANSLATE_API_KEY`, or
    /// `PICACHO_LIBRETRANSLATE_URL` alone for one of one's own without keys).
    LibreTranslate,
    /// Envoy Translate: Picacho's own models (OPUS-MT's and HPLT's).
    Envoy,
}

impl Service {
    pub fn id(self) -> &'static str {
        match self {
            Service::Apple => "apple",
            Service::MlKit => "mlkit",
            Service::DeepL => "deepl",
            Service::LibreTranslate => "libretranslate",
            Service::Envoy => "envoy",
        }
    }

    /// Its name, as the reader and Settings show it (a product name).
    pub fn label(self) -> &'static str {
        match self {
            Service::Apple => "Apple Translate",
            Service::MlKit => "ML Kit",
            Service::DeepL => "DeepL",
            Service::LibreTranslate => "LibreTranslate",
            Service::Envoy => "Envoy Translate",
        }
    }

    /// Whether the mail stays on the device.
    pub fn on_device(self) -> bool {
        !matches!(self, Service::DeepL | Service::LibreTranslate)
    }

    /// The server mail is sent to, for a service that isn't on the device
    /// (with its port where that isn't the usual one).
    pub fn host(self) -> Option<String> {
        match self {
            Service::DeepL => keys::deepl().map(|k| k.host()),
            Service::LibreTranslate => keys::libretranslate().map(|k| k.authority()),
            _ => None,
        }
    }
}

/// Whether translation is offered.
pub fn enabled(store: &Store) -> bool {
    store.preference(ENABLED_PREFERENCE).as_deref() == Some("true")
}

/// Whether Picacho's own models come first.
pub fn own_models_first(store: &Store) -> bool {
    store.preference(OWN_MODELS_PREFERENCE).as_deref() == Some("true")
}

/// `tag`'s base language, lowercase: "pt-BR" and "pt_BR.UTF-8" are "pt".
pub fn base(tag: &str) -> String {
    tag.split(['-', '_', '.', '@'])
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

/// The language translations are into: Settings' choice, else the
/// system's, else English.
pub fn target(store: &Store) -> String {
    store
        .preference(TARGET_PREFERENCE)
        .map(|t| base(&t))
        .filter(|t| !t.is_empty())
        .or_else(|| sys_locale::get_locale().map(|l| base(&l)))
        .filter(|t| t.len() >= 2)
        .unwrap_or_else(|| "en".into())
}

/// A comma-separated preference's languages.
fn list(store: &Store, key: &str) -> Vec<String> {
    store
        .preference(key)
        .unwrap_or_default()
        .split(',')
        .map(base)
        .filter(|l| !l.is_empty())
        .collect()
}

/// Adds `language` to (or with `on` false, takes it from) a list preference.
pub fn set_listed(store: &Store, key: &str, language: &str, on: bool) -> Result<()> {
    let language = base(language);
    let mut all = list(store, key);
    all.retain(|l| *l != language);
    if on {
        all.push(language);
    }
    store.set_preference(key, &all.join(","))
}

/// The languages read without translating: the target and Settings' list.
pub fn read(store: &Store) -> Vec<String> {
    let mut all = list(store, READ_PREFERENCE);
    all.insert(0, target(store));
    all
}

pub fn always(store: &Store) -> Vec<String> {
    list(store, ALWAYS_PREFERENCE)
}

pub fn never(store: &Store) -> Vec<String> {
    list(store, NEVER_PREFERENCE)
}

/// What agreeing to send mail to `service` is noted as, in
/// `CONSENT_PREFERENCE`: its id, and for LibreTranslate the server's too
/// ("libretranslate@lt.example"), so naming another server asks again.
/// `None` when it isn't set up.
fn consent_id(service: Service) -> Option<String> {
    match service {
        Service::LibreTranslate => {
            keys::libretranslate().map(|k| libretranslate_consent_id(&k.authority()))
        }
        _ => Some(service.id().to_owned()),
    }
}

fn libretranslate_consent_id(authority: &str) -> String {
    format!(
        "{}@{}",
        Service::LibreTranslate.id(),
        authority.to_ascii_lowercase()
    )
}

/// The consents noted (each as `consent_id` wrote it).
fn consents(store: &Store) -> Vec<String> {
    store
        .preference(CONSENT_PREFERENCE)
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Whether the consents `noted` cover `id`. Before consent named the
/// server, "libretranslate" alone was noted: it stands for the server used
/// then by default, libretranslate.com, and no other.
fn consents_cover(noted: &[String], id: &str) -> bool {
    noted.iter().any(|s| {
        s == id
            || (s == Service::LibreTranslate.id()
                && id
                    == libretranslate_consent_id(
                        keys::LIBRETRANSLATE_URL.trim_start_matches("https://"),
                    ))
    })
}

/// Whether the person agreed to send mail to `service` (for
/// LibreTranslate, to the server now named).
pub fn consented(store: &Store, service: Service) -> bool {
    if service.on_device() {
        return true;
    }
    consent_id(service).is_some_and(|id| consents_cover(&consents(store), &id))
}

/// Notes that the person agreed (or no longer agrees) to send mail to
/// `service` (for LibreTranslate, to the server now named).
pub fn set_consent(store: &Store, service: Service, on: bool) -> Result<()> {
    let Some(id) = consent_id(service) else {
        if on {
            bail!(t!("manage-translate-unavailable"));
        }
        return Ok(());
    };
    store.set_preference(
        CONSENT_PREFERENCE,
        &with_consent(consents(store), &id, on).join(","),
    )
}

/// `noted` with `id` added, or (with `on` false) taken out, along with the
/// older note standing for it.
fn with_consent(mut noted: Vec<String>, id: &str, on: bool) -> Vec<String> {
    noted.retain(|s| s != id && !consents_cover(std::slice::from_ref(s), id));
    if on {
        noted.push(id.to_owned());
    }
    noted
}

/// Whether a message in `language` is offered for translation.
pub fn offered(store: &Store, language: &str) -> bool {
    let language = base(language);
    enabled(store) && !read(store).contains(&language) && !never(store).contains(&language)
}

/// The services this device has, in the order they are tried: the
/// system's, then the configured services, then Picacho's own models (or
/// those first when Settings says so). A service not set up (`keys`) is
/// left out.
pub fn services(store: &Store) -> Vec<Service> {
    let mut out = Vec::new();
    if let Some(native) = system::service() {
        out.push(native);
    }
    if keys::deepl().is_some() {
        out.push(Service::DeepL);
    }
    if keys::libretranslate().is_some() {
        out.push(Service::LibreTranslate);
    }
    if cfg!(feature = "envoy") {
        if own_models_first(store) {
            out.insert(0, Service::Envoy);
        } else {
            out.push(Service::Envoy);
        }
    }
    out
}

/// What translating a message from `from` to `to` takes.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    /// `Service` translates it now.
    Ready(Service),
    /// The service that would, once the person agrees to send mail to it.
    Consent(Service),
    /// Picacho's own models would, once downloaded (their ids, in order).
    Download(Vec<&'static str>),
    /// Nothing here translates between them.
    Unavailable,
}

/// Who would translate `from` into `to`: the first service that can, with
/// what it still needs. `sensitive` (encrypted mail) keeps the mail on the
/// device: services elsewhere are passed over.
pub fn plan(store: &Store, from: &str, to: &str, sensitive: bool) -> Plan {
    let (from, to) = (base(from), base(to));
    let mut fallback = Plan::Unavailable;
    for service in services(store) {
        if sensitive && !service.on_device() {
            continue;
        }
        match service {
            Service::Apple | Service::MlKit => {
                if system::supports(service, &from, &to) {
                    return Plan::Ready(service);
                }
            }
            Service::DeepL | Service::LibreTranslate => {
                if !remote::supports(service, &from, &to) {
                    continue;
                }
                if consented(store, service) {
                    return Plan::Ready(service);
                }
                if fallback == Plan::Unavailable {
                    fallback = Plan::Consent(service);
                }
            }
            Service::Envoy => match missing_models(store, &from, &to) {
                Some(missing) if missing.is_empty() => return Plan::Ready(service),
                Some(missing) if fallback == Plan::Unavailable => {
                    fallback = Plan::Download(missing)
                }
                _ => {}
            },
        }
    }
    fallback
}

/// The OPUS-MT models translating `from` into `to` still takes, by id
/// (empty when they're all here); `None` where there are none for them.
pub fn missing_models(store: &Store, from: &str, to: &str) -> Option<Vec<&'static str>> {
    #[cfg(feature = "envoy")]
    {
        use crate::manage::local_ai::marian;
        let route = marian::route(&base(from), &base(to))?;
        Some(
            route
                .iter()
                .filter(|p| !p.model.is_installed(store))
                .map(|p| p.model.id)
                .collect(),
        )
    }
    #[cfg(not(feature = "envoy"))]
    {
        let _ = (store, from, to);
        None
    }
}

/// `segments` translated from `from` into `to` by `service`, one for each,
/// in order. Blocks; run off the window's thread.
pub fn translate_with(
    store: &Store,
    service: Service,
    from: &str,
    to: &str,
    segments: &[String],
) -> Result<Vec<String>> {
    let (from, to) = (base(from), base(to));
    if segments.is_empty() {
        return Ok(Vec::new());
    }
    let translated = match service {
        Service::Apple | Service::MlKit => system::translate(service, &from, &to, segments)?,
        Service::DeepL | Service::LibreTranslate => {
            if !consented(store, service) {
                bail!(t!("manage-translate-not-agreed", service = service.label()));
            }
            remote::translate(service, &from, &to, segments)?
        }
        #[cfg(feature = "envoy")]
        Service::Envoy => crate::manage::local_ai::marian::translate(store, &from, &to, segments)?,
        #[cfg(not(feature = "envoy"))]
        Service::Envoy => bail!(t!("manage-translate-unavailable")),
    };
    if translated.len() != segments.len() {
        bail!(t!("manage-translate-incomplete", service = service.label()));
    }
    Ok(translated)
}

#[cfg(test)]
mod tests;
