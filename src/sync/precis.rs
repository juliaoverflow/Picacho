//! Passwords as sign-in mechanisms hash them: PRECIS's OpaqueString profile
//! (RFC 8265 §4.2), and SASLprep (RFC 4013), which it replaces.
//!
//! SCRAM hashes the password here, so the server must have hashed the same
//! characters. OpaqueString keeps what was typed (NFC, any space as a
//! space); SASLprep folds compatibility characters too (NFKC: "½" to
//! "1⁄2", "ﬁ" to "fi") and drops invisible ones. Servers that followed RFC
//! 5802 to the letter stored that, so `Passwords` keeps both where they
//! differ and `sasl::signing_in` tries one, then the other.
//!
//! Sign-in names aren't prepared: RFC 5802 §5.1 has the server do that, and
//! PLAIN, LOGIN and HTTP send what was typed.
use anyhow::{Result, bail, ensure};
use icu_properties::props::{
    BinaryProperty as _, CanonicalCombiningClass, DefaultIgnorableCodePoint,
    EnumeratedProperty as _, GeneralCategory, HangulSyllableType, JoiningType, Script,
};
use unicode_normalization::UnicodeNormalization as _;
use zeroize::Zeroizing;

/// RFC 8265 §5: the rules are applied again until nothing changes, at most
/// this often after the first time.
const MAX_REAPPLIED: usize = 3;

/// How a password is prepared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    OpaqueString,
    SaslPrep,
}

impl Form {
    pub(crate) fn other(self) -> Self {
        match self {
            Self::OpaqueString => Self::SaslPrep,
            Self::SaslPrep => Self::OpaqueString,
        }
    }
}

/// A password prepared both ways.
pub(crate) struct Passwords {
    opaque: Option<Zeroizing<String>>,
    saslprep: Option<Zeroizing<String>>,
}

impl Passwords {
    /// An error where neither way takes it.
    pub(crate) fn of(password: &str) -> Result<Self> {
        let saslprep = saslprep(password).map(Zeroizing::new);
        let opaque = opaque_string(password).map(Zeroizing::new);
        if let (None, Err(e)) = (&opaque, saslprep.as_ref()) {
            bail!("{e}");
        }
        Ok(Self {
            opaque,
            saslprep: saslprep.ok(),
        })
    }
    /// Whether the two ways give different passwords.
    pub(crate) fn differ(&self) -> bool {
        matches!((&self.opaque, &self.saslprep), (Some(a), Some(b)) if a != b)
    }
    /// The password prepared as `form`, or the way that takes it.
    pub(crate) fn get(&self, form: Form) -> &str {
        let (first, second) = match form {
            Form::OpaqueString => (&self.opaque, &self.saslprep),
            Form::SaslPrep => (&self.saslprep, &self.opaque),
        };
        first
            .as_ref()
            .or(second.as_ref())
            .map(|p| p.as_str())
            .unwrap_or_default()
    }
}

/// OpaqueString's enforcement (RFC 8265 §4.2.2); `None` for a password it
/// doesn't allow: an empty one, or one with a character outside PRECIS's
/// FreeformClass.
fn opaque_string(text: &str) -> Option<String> {
    let mut current = Zeroizing::new(text.to_owned());
    for _ in 0..=MAX_REAPPLIED {
        if !freeform(&current) {
            return None;
        }
        let next: String = current
            .chars()
            .map(|c| {
                if GeneralCategory::for_char(c) == GeneralCategory::SpaceSeparator {
                    ' '
                } else {
                    c
                }
            })
            .nfc()
            .collect();
        if next == *current {
            return (!next.is_empty()).then_some(next);
        }
        *current = next;
    }
    None
}

/// Whether PRECIS's FreeformClass allows every character of `text`
/// (RFC 8264 §4.3).
fn freeform(text: &str) -> bool {
    let chars = Zeroizing::new(text.chars().collect::<Vec<char>>());
    (0..chars.len()).all(|at| match derived(chars[at]) {
        Derived::Valid => true,
        Derived::Contextual => in_context(&chars, at),
        Derived::Disallowed => false,
    })
}

/// A character's derived property for the FreeformClass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Derived {
    /// PVALID or FREE_PVAL.
    Valid,
    /// CONTEXTJ or CONTEXTO.
    Contextual,
    /// DISALLOWED or UNASSIGNED.
    Disallowed,
}

/// RFC 8264 §8's algorithm. The order matters.
fn derived(c: char) -> Derived {
    use GeneralCategory as Gc;
    // RFC 5892 §2.6, included by RFC 8264 §9.6.
    match c {
        '\u{DF}' | '\u{3C2}' | '\u{6FD}' | '\u{6FE}' | '\u{F0B}' | '\u{3007}' => {
            return Derived::Valid;
        }
        '\u{B7}'
        | '\u{375}'
        | '\u{5F3}'
        | '\u{5F4}'
        | '\u{30FB}'
        | '\u{660}'..='\u{669}'
        | '\u{6F0}'..='\u{6F9}' => return Derived::Contextual,
        '\u{640}' | '\u{7FA}' | '\u{302E}' | '\u{302F}' | '\u{3031}'..='\u{3035}' | '\u{303B}' => {
            return Derived::Disallowed;
        }
        _ => {}
    }
    let category = GeneralCategory::for_char(c);
    // Noncharacters are Unassigned too.
    if category == Gc::Unassigned {
        return Derived::Disallowed;
    }
    if c.is_ascii_graphic() {
        return Derived::Valid;
    }
    if matches!(c, '\u{200C}' | '\u{200D}') {
        return Derived::Contextual;
    }
    let old_jamo = matches!(
        HangulSyllableType::for_char(c),
        HangulSyllableType::LeadingJamo
            | HangulSyllableType::VowelJamo
            | HangulSyllableType::TrailingJamo
    );
    if old_jamo || DefaultIgnorableCodePoint::for_char(c) || category == Gc::Control {
        return Derived::Disallowed;
    }
    // HasCompat (§9.17) makes a character FREE_PVAL whatever its category.
    if std::iter::once(c).nfkc().ne(std::iter::once(c)) {
        return Derived::Valid;
    }
    match category {
        Gc::Format | Gc::LineSeparator | Gc::ParagraphSeparator => Derived::Disallowed,
        Gc::PrivateUse | Gc::Surrogate => Derived::Disallowed,
        // Letters, marks, digits, spaces, symbols and punctuation.
        _ => Derived::Valid,
    }
}

/// Whether a character that needs a context has it (RFC 5892 Appendix A).
fn in_context(chars: &[char], at: usize) -> bool {
    let before = at.checked_sub(1).map(|i| chars[i]);
    let after = chars.get(at + 1).copied();
    let is = |c: Option<char>, script| c.is_some_and(|c| Script::for_char(c) == script);
    let after_virama = || before.is_some_and(|c| CanonicalCombiningClass::for_char(c).0 == VIRAMA);
    match chars[at] {
        '\u{200C}' => after_virama() || between_joined(chars, at),
        '\u{200D}' => after_virama(),
        '\u{B7}' => before == Some('l') && after == Some('l'),
        '\u{375}' => is(after, Script::Greek),
        '\u{5F3}' | '\u{5F4}' => is(before, Script::Hebrew),
        '\u{30FB}' => chars.iter().any(|c| {
            [Script::Hiragana, Script::Katakana, Script::Han].contains(&Script::for_char(*c))
        }),
        '\u{660}'..='\u{669}' => !chars.iter().any(|c| ('\u{6F0}'..='\u{6F9}').contains(c)),
        '\u{6F0}'..='\u{6F9}' => !chars.iter().any(|c| ('\u{660}'..='\u{669}').contains(c)),
        _ => false,
    }
}

/// The canonical combining class of viramas.
const VIRAMA: u8 = 9;

/// RFC 5892 Appendix A.1: a non-joiner between letters that would join.
fn between_joined(chars: &[char], at: usize) -> bool {
    let first_joining = |mut around: &mut dyn Iterator<Item = &char>| {
        (&mut around)
            .map(|c| JoiningType::for_char(*c))
            .find(|j| *j != JoiningType::Transparent)
    };
    let left = first_joining(&mut chars[..at].iter().rev());
    let right = first_joining(&mut chars[at + 1..].iter());
    matches!(
        left,
        Some(JoiningType::LeftJoining | JoiningType::DualJoining)
    ) && matches!(
        right,
        Some(JoiningType::RightJoining | JoiningType::DualJoining)
    )
}

/// SASLprep (RFC 4013 §2) of a password: mapping, NFKC, and the
/// prohibited characters refused.
fn saslprep(text: &str) -> Result<String> {
    let mapped: String = text
        .chars()
        // B.1: mapped to nothing.
        .filter(|c| !matches!(*c, '\u{00AD}' | '\u{034F}' | '\u{1806}' | '\u{180B}'..='\u{180D}' | '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}'))
        // C.1.2: non-ASCII spaces as a space.
        .map(|c| if c != ' ' && c.is_whitespace() && !c.is_ascii() { ' ' } else { c })
        .collect();
    let normalized: String = Zeroizing::new(mapped).nfkc().collect();
    ensure!(
        !normalized.chars().any(|c| c.is_control()
            || ('\u{E000}'..='\u{F8FF}').contains(&c)
            || ('\u{FFF9}'..='\u{FFFD}').contains(&c)),
        t!("sync-sasl-the-password-has-a-character-scram")
    );
    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// RFC 8265 §4.3's examples.
    #[test]
    fn opaque_strings_are_as_rfc_8265_has_them() {
        for (given, prepared) in [
            (
                "correct horse battery staple",
                "correct horse battery staple",
            ),
            (
                "Correct Horse Battery Staple",
                "Correct Horse Battery Staple",
            ),
            ("πßå", "πßå"),
            ("Jack of ♦s", "Jack of ♦s"),
            ("foo\u{1680}bar", "foo bar"),
        ] {
            assert_eq!(opaque_string(given).as_deref(), Some(prepared));
        }
        assert_eq!(opaque_string(""), None);
        assert_eq!(opaque_string("my cat is a \tby"), None);
    }

    /// §6.2's differences: compatibility characters are kept, and
    /// invisible ones refused, not dropped.
    #[test]
    fn opaque_strings_and_saslprep_differ_as_the_rfc_says() {
        for (given, folded) in [
            ("ſecret", "secret"),
            ("henryⅣ", "henryIV"),
            ("ﬁsh", "fish"),
            ("ｐａｓｓ", "pass"),
            ("½ price", "1⁄2 price"),
        ] {
            let both = Passwords::of(given).unwrap();
            assert!(both.differ(), "{given}");
            assert_eq!(both.get(Form::OpaqueString), given);
            assert_eq!(both.get(Form::SaslPrep), folded);
        }
        // Decomposed, or with a no-break space: the same either way.
        for (given, prepared) in [("e\u{301}te\u{301}", "été"), ("a\u{A0}b", "a b")] {
            let both = Passwords::of(given).unwrap();
            assert!(!both.differ());
            assert_eq!(both.get(Form::OpaqueString), prepared);
        }
        // A soft hyphen: SASLprep's alone, as before.
        let hidden = Passwords::of("pass\u{AD}word").unwrap();
        assert!(!hidden.differ());
        assert_eq!(hidden.get(Form::OpaqueString), "password");
        // Neither takes a control character.
        assert!(Passwords::of("pass\u{7}word").is_err());
        // An empty password goes as it did.
        assert_eq!(Passwords::of("").unwrap().get(Form::OpaqueString), "");
    }

    /// RFC 8264 §8's categories.
    #[test]
    fn characters_are_classed_in_the_rfcs_order() {
        for c in [
            '~', 'é', 'Σ', '漢', 'ǅ', 'Ⅳ', '①', '∞', '€', '«', '\u{3000}',
        ] {
            assert_eq!(derived(c), Derived::Valid, "{c:?}");
        }
        for c in [
            '\0',
            '\t',
            '\u{85}',
            '\u{AD}',
            '\u{640}',
            '\u{1100}',
            '\u{2028}',
            '\u{202E}',
            '\u{FE0F}',
            '\u{E000}',
            '\u{FDD0}',
            '\u{FFFF}',
            '\u{378}',
            '\u{E0041}',
        ] {
            assert_eq!(derived(c), Derived::Disallowed, "{c:?}");
        }
    }

    /// RFC 5892 Appendix A.
    #[test]
    fn some_characters_need_their_context() {
        for ok in [
            "col·lecció",
            "\u{375}α",
            "א\u{5F3}",
            "ア・イ",
            "نامه\u{200C}ای",
            "क\u{94D}\u{200D}ष",
            "٣٤",
            "۳۴",
        ] {
            assert!(freeform(ok), "{ok:?}");
        }
        for bad in [
            "a·b",
            "\u{375}a",
            "a\u{5F3}",
            "a・b",
            "a\u{200C}b",
            "a\u{200D}b",
            "٣۴",
        ] {
            assert!(!freeform(bad), "{bad:?}");
        }
    }
}
