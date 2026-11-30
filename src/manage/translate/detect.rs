//! The language a message is written in, told from its text: the same on
//! every platform, offline. whatlang's trigrams and scripts, checked against
//! the reply model's common words (`local_ai::replies::language`) for the
//! 37 languages Picacho's models read, which tell apart what whatlang
//! can't (Malay from Indonesian, Norwegian from Danish) and know Swahili,
//! which whatlang doesn't.
use whatlang::Lang;

/// How much text is looked at: the start of a message says its language.
const SAMPLE: usize = 3000;
/// Less than this many letters can't be told reliably.
const FEWEST_LETTERS: usize = 20;
/// whatlang's confidence from which a guess counts. Its own `is_reliable`
/// turns away most single sentences, which are what short mail is.
const CONFIDENT: f64 = 0.3;

/// whatlang's language as a BCP 47 base language ("de").
fn code(lang: Lang) -> Option<&'static str> {
    Some(match lang {
        Lang::Epo => "eo",
        Lang::Eng => "en",
        Lang::Rus => "ru",
        Lang::Cmn => "zh",
        Lang::Spa => "es",
        Lang::Por => "pt",
        Lang::Ita => "it",
        Lang::Ben => "bn",
        Lang::Fra => "fr",
        Lang::Deu => "de",
        Lang::Ukr => "uk",
        Lang::Kat => "ka",
        Lang::Ara => "ar",
        Lang::Hin => "hi",
        Lang::Jpn => "ja",
        Lang::Heb => "he",
        Lang::Yid => "yi",
        Lang::Pol => "pl",
        Lang::Amh => "am",
        Lang::Jav => "jv",
        Lang::Kor => "ko",
        // Norwegian, as Picacho's models name it.
        Lang::Nob => "no",
        Lang::Dan => "da",
        Lang::Swe => "sv",
        Lang::Fin => "fi",
        Lang::Tur => "tr",
        Lang::Nld => "nl",
        Lang::Hun => "hu",
        Lang::Ces => "cs",
        Lang::Ell => "el",
        Lang::Bul => "bg",
        Lang::Bel => "be",
        Lang::Mar => "mr",
        Lang::Kan => "kn",
        Lang::Ron => "ro",
        Lang::Slv => "sl",
        Lang::Hrv => "hr",
        Lang::Srp => "sr",
        Lang::Mkd => "mk",
        Lang::Lit => "lt",
        Lang::Lav => "lv",
        Lang::Est => "et",
        Lang::Tam => "ta",
        Lang::Vie => "vi",
        Lang::Urd => "ur",
        Lang::Tha => "th",
        Lang::Guj => "gu",
        Lang::Uzb => "uz",
        Lang::Pan => "pa",
        Lang::Aze => "az",
        Lang::Ind => "id",
        Lang::Tel => "te",
        Lang::Pes => "fa",
        Lang::Mal => "ml",
        Lang::Ori => "or",
        Lang::Mya => "my",
        Lang::Nep => "ne",
        Lang::Sin => "si",
        Lang::Khm => "km",
        Lang::Tuk => "tk",
        Lang::Aka => "ak",
        Lang::Zul => "zu",
        Lang::Sna => "sn",
        Lang::Afr => "af",
        Lang::Lat => "la",
        Lang::Slk => "sk",
        Lang::Cat => "ca",
        Lang::Tgl => "tl",
        Lang::Hye => "hy",
        Lang::Cym => "cy",
    })
}

/// The 37 languages Picacho's other models read, as `replies::language`
/// names them (Chinese as "zh").
pub const READ: &[&str] = &[
    "ar", "bg", "bn", "ca", "cs", "da", "de", "el", "en", "es", "fa", "fi", "fr", "he", "hi", "hr",
    "hu", "id", "it", "ja", "ko", "ms", "nl", "no", "pl", "pt", "ro", "ru", "sk", "sv", "sw", "th",
    "tl", "tr", "uk", "vi", "zh",
];

/// Languages whatlang mistakes for one another, which the common words
/// tell apart.
fn kin(a: &str, b: &str) -> bool {
    let group = |l: &str| match l {
        "id" | "ms" => 1,
        "no" | "da" | "sv" => 2,
        _ => 0,
    };
    group(a) != 0 && group(a) == group(b)
}

/// The language `text` is written in, when it can be told with confidence.
pub fn language(text: &str) -> Option<&'static str> {
    let sample: String = text.chars().take(SAMPLE).collect();
    if sample.chars().filter(|c| c.is_alphabetic()).count() < FEWEST_LETTERS {
        return None;
    }
    let guessed = whatlang::detect(&sample)
        .filter(|i| i.is_reliable() || i.confidence() >= CONFIDENT)
        .and_then(|i| code(i.lang()));
    let by_words = crate::manage::local_ai::replies::language("", &sample)
        .map(|l| if l == "zh-hant" { "zh" } else { l })
        .and_then(|l| READ.iter().copied().find(|r| *r == l));
    match (guessed, by_words) {
        // whatlang, unless it confuses the two, or names a language outside
        // the 37 for text whose words are one of them (Swahili, which it
        // doesn't know, reads to it as Javanese).
        (Some(g), Some(w)) if READ.contains(&g) && !kin(g, w) => Some(g),
        (_, Some(w)) => Some(w),
        (g, None) => g,
    }
}

/// A language's name in the language shown ("German"), for the reader's
/// "This message is in German" and Settings. Falls back to its code.
pub fn name(code: &str) -> String {
    let name = match code {
        "af" => t!("language-af"),
        "ak" => t!("language-ak"),
        "am" => t!("language-am"),
        "ar" => t!("language-ar"),
        "az" => t!("language-az"),
        "be" => t!("language-be"),
        "bg" => t!("language-bg"),
        "bn" => t!("language-bn"),
        "ca" => t!("language-ca"),
        "cs" => t!("language-cs"),
        "cy" => t!("language-cy"),
        "da" => t!("language-da"),
        "de" => t!("language-de"),
        "el" => t!("language-el"),
        "en" => t!("language-en"),
        "eo" => t!("language-eo"),
        "es" => t!("language-es"),
        "et" => t!("language-et"),
        "fa" => t!("language-fa"),
        "fi" => t!("language-fi"),
        "fr" => t!("language-fr"),
        "gu" => t!("language-gu"),
        "he" => t!("language-he"),
        "hi" => t!("language-hi"),
        "hr" => t!("language-hr"),
        "hu" => t!("language-hu"),
        "hy" => t!("language-hy"),
        "id" => t!("language-id"),
        "it" => t!("language-it"),
        "ja" => t!("language-ja"),
        "jv" => t!("language-jv"),
        "ka" => t!("language-ka"),
        "km" => t!("language-km"),
        "kn" => t!("language-kn"),
        "ko" => t!("language-ko"),
        "la" => t!("language-la"),
        "lt" => t!("language-lt"),
        "lv" => t!("language-lv"),
        "mk" => t!("language-mk"),
        "ml" => t!("language-ml"),
        "mr" => t!("language-mr"),
        "ms" => t!("language-ms"),
        "my" => t!("language-my"),
        "ne" => t!("language-ne"),
        "nl" => t!("language-nl"),
        "no" => t!("language-no"),
        "or" => t!("language-or"),
        "pa" => t!("language-pa"),
        "pl" => t!("language-pl"),
        "pt" => t!("language-pt"),
        "ro" => t!("language-ro"),
        "ru" => t!("language-ru"),
        "si" => t!("language-si"),
        "sk" => t!("language-sk"),
        "sl" => t!("language-sl"),
        "sn" => t!("language-sn"),
        "sr" => t!("language-sr"),
        "sv" => t!("language-sv"),
        "sw" => t!("language-sw"),
        "ta" => t!("language-ta"),
        "te" => t!("language-te"),
        "th" => t!("language-th"),
        "tk" => t!("language-tk"),
        "tl" => t!("language-tl"),
        "tr" => t!("language-tr"),
        "uk" => t!("language-uk"),
        "ur" => t!("language-ur"),
        "uz" => t!("language-uz"),
        "vi" => t!("language-vi"),
        "yi" => t!("language-yi"),
        "zh" => t!("language-zh"),
        "zu" => t!("language-zu"),
        _ => return code.to_owned(),
    };
    name.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every language a translation model or the detector names has a name.
    #[test]
    fn every_language_has_a_name() {
        for lang in whatlang::Lang::all() {
            let code = code(*lang).unwrap();
            assert_ne!(name(code), code, "{lang:?}");
        }
        for code in READ {
            assert_ne!(name(code), *code);
        }
        #[cfg(feature = "envoy")]
        for pair in crate::manage::local_ai::marian::pairs() {
            assert_ne!(name(pair.from), pair.from);
            assert_ne!(name(pair.to), pair.to);
        }
        assert_eq!(name("no"), "Norwegian");
        assert_eq!(name("zh"), "Chinese");
    }

    #[test]
    fn languages_whatlang_mistakes_are_told_by_their_words() {
        for (text, language) in [
            (
                "Asanteni kwa jibu lenu la haraka. Nilitaka tu kuthibitisha kwamba tunakutana \
                 ofisini Alhamisi saa tisa alasiri.",
                "sw",
            ),
            (
                "Terima kasih atas jawapan anda yang pantas. Saya cuma mahu mengesahkan bahawa \
                 kita akan berjumpa di pejabat pada hari Khamis pukul 3 petang.",
                "ms",
            ),
            (
                "Terima kasih atas jawaban cepatmu. Aku hanya ingin memastikan bahwa kita bertemu \
                 di kantor pada hari Kamis jam 3 sore.",
                "id",
            ),
            (
                "Takk for det raske svaret ditt. Jeg ville bare bekrefte at vi møtes på kontoret \
                 torsdag klokka 15.",
                "no",
            ),
            (
                "Tak for dit hurtige svar. Jeg ville bare bekræfte, at vi mødes på kontoret \
                 torsdag klokken 15.",
                "da",
            ),
            (
                "Salamat sa iyong mabilis na sagot. Gusto ko lang kumpirmahin na magkikita tayo \
                 sa opisina sa Huwebes ng alas-tres ng hapon.",
                "tl",
            ),
            (
                "Thanks so much for the quick answer, see you Thursday at the office.",
                "en",
            ),
        ] {
            assert_eq!(super::language(text), Some(language), "{text}");
        }
    }
}
