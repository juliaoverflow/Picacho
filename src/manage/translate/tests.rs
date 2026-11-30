use super::*;
use std::collections::HashMap;

fn store() -> (Store, std::path::PathBuf) {
    let p = std::env::temp_dir().join(format!("picacho-translate-{}", uuid::Uuid::new_v4()));
    (Store::open(&p).unwrap(), p)
}

fn env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let vars: HashMap<String, String> = vars
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |name| vars.get(name).cloned().filter(|v| !v.is_empty())
}

#[test]
fn a_service_without_its_key_is_off() {
    assert_eq!(keys::deepl_from(&env(&[])), None);
    assert_eq!(
        keys::deepl_from(&env(&[("PICACHO_DEEPL_API_KEY", "")])),
        None
    );
    assert_eq!(keys::libretranslate_from(&env(&[])), None);
    // A server without a key is still off.
    assert_eq!(
        keys::libretranslate_from(&env(&[(
            "PICACHO_LIBRETRANSLATE_URL",
            "https://lt.example"
        )])),
        None
    );
}

#[test]
fn deepl_free_and_pro_keys_use_their_own_hosts() {
    let free = keys::deepl_from(&env(&[("PICACHO_DEEPL_API_KEY", "abc:fx")])).unwrap();
    assert_eq!(free.host(), "api-free.deepl.com");
    let pro = keys::deepl_from(&env(&[("PICACHO_DEEPL_API_KEY", "abc")])).unwrap();
    assert_eq!(pro.host(), "api.deepl.com");
}

#[test]
fn libretranslate_is_reached_over_https_or_on_this_computer() {
    let default =
        keys::libretranslate_from(&env(&[("PICACHO_LIBRETRANSLATE_API_KEY", "k")])).unwrap();
    assert_eq!(default.url, keys::LIBRETRANSLATE_URL);
    let own = keys::libretranslate_from(&env(&[
        ("PICACHO_LIBRETRANSLATE_API_KEY", "k"),
        ("PICACHO_LIBRETRANSLATE_URL", "https://lt.example/"),
    ]))
    .unwrap();
    assert_eq!(
        (own.url.as_str(), own.host().as_str()),
        ("https://lt.example", "lt.example")
    );
    let local = keys::libretranslate_from(&env(&[
        ("PICACHO_LIBRETRANSLATE_API_KEY", "k"),
        ("PICACHO_LIBRETRANSLATE_URL", "http://localhost:5000"),
    ]));
    assert!(local.is_some());
    let plain = keys::libretranslate_from(&env(&[
        ("PICACHO_LIBRETRANSLATE_API_KEY", "k"),
        ("PICACHO_LIBRETRANSLATE_URL", "http://lt.example"),
    ]));
    assert_eq!(plain, None);
}

#[test]
fn translation_is_off_until_turned_on() {
    let (store, p) = store();
    assert!(!enabled(&store));
    assert!(!offered(&store, "de"));
    store.set_preference(ENABLED_PREFERENCE, "true").unwrap();
    store.set_preference(TARGET_PREFERENCE, "en-US").unwrap();
    assert_eq!(target(&store), "en");
    assert!(offered(&store, "de"));
    assert!(!offered(&store, "en"));
    set_listed(&store, NEVER_PREFERENCE, "de", true).unwrap();
    assert!(!offered(&store, "de"));
    set_listed(&store, NEVER_PREFERENCE, "de", false).unwrap();
    set_listed(&store, READ_PREFERENCE, "de-AT", true).unwrap();
    assert!(!offered(&store, "de"));
    drop(store);
    let _ = std::fs::remove_dir_all(p);
}

#[test]
fn services_elsewhere_need_consent_and_never_get_encrypted_mail() {
    let (store, p) = store();
    assert!(consented(&store, Service::Apple));
    assert!(consented(&store, Service::Envoy));
    assert!(!consented(&store, Service::DeepL));
    set_consent(&store, Service::DeepL, true).unwrap();
    assert!(consented(&store, Service::DeepL));
    assert!(!consented(&store, Service::LibreTranslate));
    set_consent(&store, Service::DeepL, false).unwrap();
    assert!(!consented(&store, Service::DeepL));
    // Without consent nothing is sent, whatever asks.
    let refused = translate_with(&store, Service::DeepL, "de", "en", &["Hallo".into()]);
    assert!(refused.is_err());
    // Encrypted mail is never planned for a service elsewhere.
    for service in services(&store) {
        if let Plan::Ready(s) | Plan::Consent(s) = plan(&store, "de", "en", true) {
            assert!(s.on_device(), "{service:?}");
        }
    }
    drop(store);
    let _ = std::fs::remove_dir_all(p);
}

#[test]
fn the_language_is_told_from_the_text() {
    assert_eq!(
        detect::language(
            "Hallo Julia, vielen Dank für deine schnelle Antwort. Ich wollte nur kurz bestätigen, \
             dass wir uns am Donnerstag um 15 Uhr im Büro treffen."
        ),
        Some("de")
    );
    assert_eq!(
        detect::language("Merci beaucoup pour votre réponse, nous nous verrons jeudi au bureau."),
        Some("fr")
    );
    assert_eq!(detect::language("OK, thx"), None);
    assert_eq!(detect::name("de"), "German");
    assert_eq!(
        detect::language("你好，谢谢你的快速回复。我想确认一下我们星期四下午三点在办公室见面。"),
        Some("zh")
    );
    assert_eq!(detect::name("zh"), "Chinese");
}

/// A stand-in translator: each piece in capitals, so what was translated
/// shows.
fn upper(pieces: &[String]) -> anyhow::Result<Vec<String>> {
    Ok(pieces.iter().map(|p| p.to_uppercase()).collect())
}

#[test]
fn html_is_translated_in_place() {
    let html = r#"<html><head><title>Rechnung</title><style>p{color:red}</style></head>
<body><p>Hallo <b>Julia</b>, danke!</p><p><a href="https://example.com/rechnung">die Rechnung</a></p>
<pre>code bleibt</pre><p translate="no">Markenname</p><p>https://example.com</p><script>var x = "nein";</script></body></html>"#;
    let out = text::translate_html(html, upper).unwrap();
    assert!(out.contains("<p>HALLO <b>JULIA</b>, DANKE!</p>"), "{out}");
    assert!(
        out.contains(r#"<a href="https://example.com/rechnung">DIE RECHNUNG</a>"#),
        "{out}"
    );
    assert!(out.contains("<pre>code bleibt</pre>"), "{out}");
    assert!(out.contains("Markenname"), "{out}");
    assert!(out.contains("<p>https://example.com</p>"), "{out}");
    assert!(out.contains(r#"var x = "nein";"#), "{out}");
    assert!(out.contains("<title>Rechnung</title>"), "{out}");
    assert!(out.contains("p{color:red}"), "{out}");
    let sample = text::html_sample(html);
    assert!(
        sample.contains("die Rechnung") && !sample.contains("nein"),
        "{sample}"
    );
}

#[test]
fn plain_text_is_translated_paragraph_by_paragraph() {
    let plain = "Hallo Julia,\n\nich wollte nur kurz\nbestätigen, dass wir uns treffen.\n\n- erstens\n- zweitens\n\n> Am Montag schrieb\n> Thomas etwas.\n\n-- \nThomas\n";
    let mut seen = Vec::new();
    let out = text::translate_plain(plain, |pieces| {
        seen = pieces.to_vec();
        upper(pieces)
    })
    .unwrap();
    assert_eq!(
        seen,
        [
            "Hallo Julia,",
            "ich wollte nur kurz bestätigen, dass wir uns treffen.",
            "erstens",
            "zweitens",
            "Am Montag schrieb Thomas etwas.",
            "Thomas",
        ]
    );
    assert!(
        out.starts_with("HALLO JULIA,\n\nICH WOLLTE NUR KURZ BESTÄTIGEN"),
        "{out}"
    );
    assert!(out.contains("\n- ERSTENS\n- ZWEITENS\n"), "{out}");
    assert!(
        out.contains("\n> AM MONTAG SCHRIEB THOMAS ETWAS.\n"),
        "{out}"
    );
    assert!(out.contains("\n-- \n"), "{out}");
    assert_eq!(
        text::plain_sample("Hallo\n> zitiert\n-- \nSignatur"),
        "Hallo"
    );
}

#[test]
fn requests_to_services_are_batched() {
    let many: Vec<String> = (0..120).map(|i| format!("Satz {i}")).collect();
    assert_eq!(remote::batch_sizes(&many), [50, 50, 20]);
    let big = vec!["x".repeat(60 * 1024), "y".repeat(60 * 1024), "z".into()];
    assert_eq!(remote::batch_sizes(&big), [1, 2]);
    assert!(remote::supports(Service::DeepL, "de", "en"));
    assert!(!remote::supports(Service::DeepL, "de", "de"));
    assert!(!remote::supports(Service::DeepL, "eo", "en"));
}

/// Picacho's own German → English model, where it has been packed here
/// (models/translation/tool): installed as the app installs it, then used.
#[cfg(feature = "envoy")]
#[test]
fn own_models_translate_once_installed() {
    use crate::manage::local_ai::{self, marian};
    let Some(pair) = marian::route("de", "en").map(|r| r[0]) else {
        return;
    };
    let packed = local_ai::local_dir(pair.model).join(pair.model.file);
    if !packed.exists() {
        eprintln!("{} isn't packed here; skipped", packed.display());
        return;
    }
    let (store, p) = store();
    store.set_preference(ENABLED_PREFERENCE, "true").unwrap();
    store.set_preference(OWN_MODELS_PREFERENCE, "true").unwrap();
    assert_eq!(
        plan(&store, "de", "en", true),
        Plan::Download(vec![pair.model.id])
    );
    let received = std::sync::atomic::AtomicU64::new(0);
    pair.model.install(&store, &received).unwrap();
    assert_eq!(plan(&store, "de", "en", true), Plan::Ready(Service::Envoy));
    let out = translate_with(
        &store,
        Service::Envoy,
        "de",
        "en",
        &[
            "Vielen Dank für deine schnelle Antwort. Bis Donnerstag!".into(),
            "42".into(),
        ],
    )
    .unwrap();
    assert!(
        out[0].starts_with("Thank you for your quick answer."),
        "{out:?}"
    );
    assert_eq!(out[1], "42");
    // Local AI's switch leaves translation models alone; Translation's
    // deletes them.
    local_ai::remove_all(&store).unwrap();
    local_ai::remove_stale(&store).unwrap();
    assert!(pair.model.is_installed(&store));
    local_ai::remove_translation_models(&store).unwrap();
    assert!(!pair.model.is_installed(&store));
    drop(store);
    let _ = std::fs::remove_dir_all(p);
}

/// Installs Envoy Translate's German → English model from Hugging Face, as
/// the app does, and translates with it. Needs the network:
/// `PICACHO_LOCAL_MODELS=/nonexistent cargo test installs_envoy -- --ignored`
/// (the variable keeps a copy packed here from being used instead).
#[cfg(feature = "envoy")]
#[test]
#[ignore]
fn installs_envoy_translate_from_hugging_face() {
    use crate::manage::local_ai::marian;
    let pair = marian::route("de", "en").unwrap()[0];
    let (store, p) = store();
    let received = std::sync::atomic::AtomicU64::new(0);
    pair.model.install(&store, &received).unwrap();
    assert_eq!(
        received.load(std::sync::atomic::Ordering::Relaxed),
        pair.model.size
    );
    store.set_preference(ENABLED_PREFERENCE, "true").unwrap();
    let out = translate_with(&store, Service::Envoy, "de", "en", &["Vielen Dank!".into()]).unwrap();
    assert!(out[0].to_lowercase().contains("thank"), "{out:?}");
    drop(store);
    let _ = std::fs::remove_dir_all(p);
}
