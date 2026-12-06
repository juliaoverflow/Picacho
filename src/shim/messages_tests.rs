use super::*;

const AMONG: [&str; 6] = ["en", "es", "pt-BR", "zh-Hans", "zh-Hant", "he"];

fn chosen(wanted: &[&str]) -> Option<&'static str> {
    choose(wanted.iter().copied(), AMONG.iter().copied())
}

#[test]
fn chooses_by_tag_then_language() {
    assert_eq!(chosen(&["es-MX"]), Some("es"));
    assert_eq!(chosen(&["es_ES.UTF-8@euro"]), Some("es"));
    assert_eq!(chosen(&["pt-BR"]), Some("pt-BR"));
    assert_eq!(chosen(&["pt_PT"]), Some("pt-BR"));
    assert_eq!(chosen(&["zh-TW"]), Some("zh-Hant"));
    assert_eq!(chosen(&["zh_HK.UTF-8"]), Some("zh-Hant"));
    assert_eq!(chosen(&["zh-CN"]), Some("zh-Hans"));
    assert_eq!(chosen(&["zh-hant"]), Some("zh-Hant"));
    assert_eq!(chosen(&["zh"]), Some("zh-Hans"));
    assert_eq!(chosen(&["iw-IL"]), Some("he"));
    // The first that is there wins.
    assert_eq!(chosen(&["fr-FR", "es"]), Some("es"));
}

#[test]
fn chooses_nothing_for_what_isnt_a_language() {
    assert_eq!(chosen(&[]), None);
    assert_eq!(chosen(&["C", "POSIX", "", "fr"]), None);
    assert_eq!(chosen(&["e s", "es;rm -rf", "-es", "es--MX"]), None);
    assert_eq!(chosen(&[&"e".repeat(100)]), None);
}

#[test]
fn fills_variables_and_only_them() {
    let args = [
        ("path", "C:\\{ $error }".to_owned()),
        ("error", "gone".to_owned()),
    ];
    assert_eq!(
        fill("Couldn't start { $path }: {$error}", &args),
        "Couldn't start C:\\{ $error }: gone"
    );
    assert_eq!(fill("{ $missing } stays", &args), "{ $missing } stays");
    assert_eq!(fill("unclosed { $path", &args), "unclosed { $path");
}

#[test]
fn every_message_is_in_english_and_translations_fall_back_to_it() {
    let english = MESSAGES.iter().find(|(c, _)| *c == "en").unwrap().1;
    let ids = [
        "cli-shim-no-location",
        "cli-shim-not-found",
        "cli-shim-cannot-start",
        "cli-shim-lost",
        "cli-shim-started-by-itself",
    ];
    for id in ids {
        assert!(english.iter().any(|(i, _)| *i == id), "{id}");
    }
    let args = [("dir", "/opt".to_owned())];
    let text = format_in(Some("xx-none"), "cli-shim-not-found", &args);
    assert!(text.contains("/opt") && !text.contains('{'), "{text}");
    assert_eq!(
        format_in(None, "cli-shim-no-such-id", &[]),
        "cli-shim-no-such-id"
    );
    // Translations hold only the ids English has.
    for (code, messages) in MESSAGES {
        for (id, _) in *messages {
            assert!(english.iter().any(|(i, _)| i == id), "{code}: {id}");
        }
    }
}
