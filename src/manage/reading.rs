//! Application-wide reading defaults. Message overrides use the same value type.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReadingOptions {
    pub html: bool,
    pub block_remote: bool,
    /// Light or dark email bodies. Older saved choices have none: light.
    pub theme: EmailTheme,
}

impl Default for ReadingOptions {
    fn default() -> Self {
        Self {
            html: true,
            block_remote: true,
            theme: EmailTheme::Light,
        }
    }
}

/// How an email body is colored, independent of the app's own appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmailTheme {
    #[default]
    Light,
    Dark,
    /// Follows the app's light or dark appearance.
    App,
}
impl EmailTheme {
    pub fn is_dark(self, app_dark: bool) -> bool {
        match self {
            EmailTheme::Light => false,
            EmailTheme::Dark => true,
            EmailTheme::App => app_dark,
        }
    }
}

/// Where a message's saved choices also say its remote content was chosen
/// for it alone (its remote images switch), which a sender being allowed
/// doesn't override. Choices saved by the other switches don't have it.
pub const REMOTE_CHOSEN: &str = "remote_chosen";

/// The preference holding the senders whose mail loads remote content.
pub const REMOTE_SENDERS_PREFERENCE: &str = "remote_content_senders";

/// Senders whose mail loads remote content (images, stylesheets, fonts)
/// without asking, while it's blocked for everyone else: addresses
/// (`ana@example.org`), or `@example.org` for everyone at a domain and
/// the domains under it. Kept sorted, lowercase.
///
/// Matched against the From address, which anyone can write: a sender
/// who forges an allowed address learns that the message was opened, as
/// with any message whose remote content loads. Nothing else is trusted
/// because of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RemoteSenders(std::collections::BTreeSet<String>);

impl RemoteSenders {
    pub fn from_json(json: &str) -> Self {
        serde_json::from_str(json).unwrap_or_default()
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    /// Whether mail `from` (a From header, `Ana <ana@example.org>`) loads
    /// remote content: its address is listed, or its domain or one it's
    /// under.
    pub fn allows(&self, from: &str) -> bool {
        if self.0.is_empty() {
            return false;
        }
        let Some(address) = crate::manage::categories::addresses_in(from).next() else {
            return false;
        };
        crate::manage::inbox_control::listed(&address, |entry| self.0.contains(entry))
    }
    /// The entry that lets `from`'s mail load remote content, if one does:
    /// its address before its domain's.
    pub fn entry_for(&self, from: &str) -> Option<String> {
        let address = crate::manage::categories::addresses_in(from).next()?;
        if self.0.contains(&address) {
            return Some(address);
        }
        let (_, mut domain) = address.rsplit_once('@')?;
        loop {
            let entry = format!("@{domain}");
            if self.0.contains(&entry) {
                return Some(entry);
            }
            domain = domain.split_once('.')?.1;
        }
    }
    /// Adds an address or `@domain` (also typed as a bare domain); `false`
    /// when it is neither, or already listed.
    pub fn add(&mut self, entry: &str) -> bool {
        let entry = entry.trim();
        let entry = if !entry.contains('@') && entry.contains('.') {
            format!("@{entry}")
        } else {
            entry.to_owned()
        };
        match crate::manage::inbox_control::normalized(&entry) {
            Some(entry) => self.0.insert(entry),
            None => false,
        }
    }
    pub fn remove(&mut self, entry: &str) -> bool {
        self.0.remove(entry)
    }
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.0.iter()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The address and the `@domain` that could be allowed for mail `from`.
pub fn sender_entries(from: &str) -> Option<(String, String)> {
    let address = crate::manage::categories::addresses_in(from).next()?;
    let domain = format!("@{}", address.rsplit_once('@')?.1);
    Some((address, domain))
}

pub fn message_key(account: &str, message: &str) -> String {
    format!(
        "reading:{}",
        serde_json::to_string(&(account, message)).unwrap()
    )
}

/// The preference holding the text encoding a message is read in, where
/// it was chosen in place of the one its parts are labelled with.
pub fn charset_key(account: &str, message: &str) -> String {
    format!(
        "charset:{}",
        serde_json::to_string(&(account, message)).unwrap()
    )
}

/// The preference holding which of a multilingual message's languages
/// (RFC 8255) it's read in, where one was chosen: its place in
/// `Mail::languages`.
pub fn language_key(account: &str, message: &str) -> String {
    format!(
        "language:{}",
        serde_json::to_string(&(account, message)).unwrap()
    )
}

/// What an encoding offered in the reader's Text Encoding menu is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharsetScript {
    Unicode,
    Western,
    CentralEuropean,
    Cyrillic,
    Greek,
    Turkish,
    Hebrew,
    Arabic,
    Baltic,
    Vietnamese,
    Thai,
    Japanese,
    ChineseSimplified,
    ChineseTraditional,
    Korean,
}

/// The encodings a message can be read in instead of its label's, as the
/// WHATWG Encoding Standard names them (what encoding_rs decodes). Its
/// ISO-8859-1 and US-ASCII are windows-1252, as browsers read them.
pub const CHARSETS: &[(CharsetScript, &str)] = &[
    (CharsetScript::Unicode, "UTF-8"),
    (CharsetScript::Unicode, "UTF-16LE"),
    (CharsetScript::Unicode, "UTF-16BE"),
    (CharsetScript::Western, "windows-1252"),
    (CharsetScript::Western, "ISO-8859-15"),
    (CharsetScript::Western, "macintosh"),
    (CharsetScript::CentralEuropean, "windows-1250"),
    (CharsetScript::CentralEuropean, "ISO-8859-2"),
    (CharsetScript::Cyrillic, "windows-1251"),
    (CharsetScript::Cyrillic, "KOI8-R"),
    (CharsetScript::Cyrillic, "KOI8-U"),
    (CharsetScript::Cyrillic, "ISO-8859-5"),
    (CharsetScript::Cyrillic, "IBM866"),
    (CharsetScript::Greek, "windows-1253"),
    (CharsetScript::Greek, "ISO-8859-7"),
    (CharsetScript::Turkish, "windows-1254"),
    (CharsetScript::Hebrew, "windows-1255"),
    (CharsetScript::Hebrew, "ISO-8859-8"),
    (CharsetScript::Arabic, "windows-1256"),
    (CharsetScript::Arabic, "ISO-8859-6"),
    (CharsetScript::Baltic, "windows-1257"),
    (CharsetScript::Baltic, "ISO-8859-13"),
    (CharsetScript::Vietnamese, "windows-1258"),
    (CharsetScript::Thai, "windows-874"),
    (CharsetScript::Japanese, "Shift_JIS"),
    (CharsetScript::Japanese, "EUC-JP"),
    (CharsetScript::Japanese, "ISO-2022-JP"),
    (CharsetScript::ChineseSimplified, "GBK"),
    (CharsetScript::ChineseSimplified, "gb18030"),
    (CharsetScript::ChineseTraditional, "Big5"),
    (CharsetScript::Korean, "EUC-KR"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_offered_charset_decodes() {
        let mut names = std::collections::HashSet::new();
        for (_, label) in CHARSETS {
            let encoding = encoding_rs::Encoding::for_label(label.as_bytes())
                .unwrap_or_else(|| panic!("{label} isn't an encoding"));
            assert!(names.insert(encoding.name()), "{label} is offered twice");
        }
    }

    #[test]
    fn senders_and_domains_allow_remote_content() {
        let mut senders = RemoteSenders::default();
        assert!(!senders.allows("Ana <ana@example.org>"));
        assert!(senders.add("Ana@Example.org"));
        assert!(!senders.add("ana@example.org"), "already listed");
        assert!(senders.add("news.example.com"), "a bare domain");
        assert!(!senders.add("not an address"));
        assert!(senders.allows("Ana <ana@example.org>"));
        assert!(!senders.allows("Bo <bo@example.org>"));
        assert!(senders.allows("x@news.example.com"));
        assert!(senders.allows("x@mail.news.example.com"), "under it");
        assert!(!senders.allows("x@example.com"), "not above it");
        assert!(!senders.allows("x@evilnews.example.com"));
        assert_eq!(
            senders.entry_for("x@mail.news.example.com").as_deref(),
            Some("@news.example.com")
        );
        let again = RemoteSenders::from_json(&senders.to_json());
        assert_eq!(again, senders);
        assert_eq!(
            again.iter().cloned().collect::<Vec<_>>(),
            ["@news.example.com", "ana@example.org"]
        );
        assert!(senders.remove("ana@example.org"));
        assert!(!senders.allows("ana@example.org"));
        assert_eq!(
            sender_entries("Ana <Ana@Mail.Example.org>"),
            Some(("ana@mail.example.org".into(), "@mail.example.org".into()))
        );
    }
}
