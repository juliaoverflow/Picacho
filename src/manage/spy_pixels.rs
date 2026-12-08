//! Open-tracking pixels: addresses that exist to learn that a message was
//! opened (and when, how often, from where). `manage::tracking` takes
//! tracking out of links; this tells the reader's resource loader
//! (`display/html/resources.rs`) which remote content not to load, even
//! while remote content is allowed (`TrackerPolicy::classify`):
//!
//! - Known services' tracking endpoints (`assets/spy-pixels/rules.json`,
//!   data rather than code: a service is added there, with an example
//!   address the tests check). Only addresses that are trackers whatever
//!   image they return are listed: a service's image hosting (Mailchimp's
//!   `mcusercontent.com`, HubSpot's `hubspotusercontent` hosts) is not,
//!   so the pictures in its mail still show.
//! - The sites the person blocked themselves (`TrackerList`, Settings →
//!   Reading, or an image's menu in the reader), synced with their other
//!   reading settings.
//! - Anything whose address carries one of the person's own addresses:
//!   as written or percent-encoded, in base64 (either alphabet, at any
//!   alignment inside a longer value), or as its MD5, SHA-1 or SHA-256
//!   (`RecipientMarks`). Such an address names who opened the message,
//!   whatever its size or host, so loading it tells whoever serves it.
//!
//! Images sized or hidden to be unseen (the 1×1 beacons of services listed
//! here or not) are found in the email's markup by the reader, which knows
//! their sizes. A per-recipient token that is random rather than derived
//! from the address can't be told from a picture's own name in a single
//! message, and isn't looked for.
use aho_corasick::AhoCorasick;
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, OnceLock};
use url::{Host, Url};

/// The built-in rules, kept as data (see the file's `_about`).
const RULES_JSON: &str = include_str!("../../assets/spy-pixels/rules.json");

/// What part of a host a rule matches.
#[derive(Clone, Debug, PartialEq, Eq)]
enum HostRule {
    /// Any host (the path alone tells the tracker: services' own paths on
    /// the custom tracking domains their customers point at them).
    Any,
    /// This domain or any under it.
    Domain(String),
    /// `t.<name><digits>.<tld>`: services that rotate through numbered
    /// domains (`t.sidekickopen87.com`).
    Numbered(String),
}

/// What part of a path a rule matches, ASCII case aside.
#[derive(Clone, Debug, PartialEq, Eq)]
enum PathRule {
    Any,
    Prefix(String),
    Exact(String),
}

#[derive(Clone, Debug)]
struct Rule {
    provider: String,
    host: HostRule,
    path: PathRule,
    /// A query parameter the address must have, when the path alone is
    /// shared with addresses that aren't trackers.
    param: Option<String>,
}

/// A rule as `rules.json` writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleSpec {
    provider: String,
    #[serde(default)]
    host: Option<String>,
    #[serde(default)]
    numbered_host: Option<String>,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    path_prefix: Option<String>,
    #[serde(default)]
    param: Option<String>,
    /// An address the rule must match: checked by the tests.
    #[serde(rename = "example")]
    _example: String,
    #[serde(default, rename = "note")]
    _note: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleFile {
    #[serde(rename = "_about")]
    _about: String,
    rules: Vec<RuleSpec>,
}

impl RuleSpec {
    /// The rule, or why it can't be one.
    fn compile(self) -> Result<Rule, String> {
        let lowercase_ascii = |s: &str| {
            !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-._*".contains(&b))
        };
        if self.provider.trim().is_empty() {
            return Err("a rule without a provider".into());
        }
        let host = match (self.host.as_deref(), self.numbered_host.as_deref()) {
            (Some("*"), None) => HostRule::Any,
            (Some(domain), None) if lowercase_ascii(domain) && !domain.contains('*') => {
                HostRule::Domain(domain.to_owned())
            }
            (None, Some(name)) if lowercase_ascii(name) && !name.contains(['.', '*']) => {
                HostRule::Numbered(name.to_owned())
            }
            _ => {
                return Err(format!(
                    "{}: give one lowercase host or numbered_host",
                    self.provider
                ));
            }
        };
        let path = match (self.path, self.path_prefix) {
            (None, None) => PathRule::Any,
            (Some(path), None) if path.starts_with('/') => PathRule::Exact(path),
            (None, Some(prefix)) if prefix.starts_with('/') => PathRule::Prefix(prefix),
            _ => {
                return Err(format!(
                    "{}: give path or path_prefix, starting with /",
                    self.provider
                ));
            }
        };
        if host == HostRule::Any && path == PathRule::Any {
            return Err(format!("{}: a rule for every address", self.provider));
        }
        if self.param.as_deref().is_some_and(str::is_empty) {
            return Err(format!("{}: an empty param", self.provider));
        }
        Ok(Rule {
            provider: self.provider,
            host,
            path,
            param: self.param,
        })
    }
}

/// The built-in rules, read on first use.
fn rules() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let file: RuleFile =
            serde_json::from_str(RULES_JSON).expect("the embedded tracker rules parse");
        file.rules
            .into_iter()
            .map(|spec| spec.compile().expect("each embedded tracker rule is sound"))
            .collect()
    })
}

/// The open-tracking service `url` belongs to, if it is a known one. In
/// time linear in the address's length, however long a sender makes it
/// (padding one doesn't hide it).
pub fn tracker(url: &Url) -> Option<&'static str> {
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    // Names only: an IP address is no service's tracking domain, but its
    // path may still be one's.
    url.host()?;
    let host = domain_of(url);
    let path = url.path();
    rules()
        .iter()
        .find(|rule| {
            host_matches(&rule.host, host)
                && path_matches(&rule.path, path)
                && rule
                    .param
                    .as_deref()
                    .is_none_or(|name| has_param(url, name))
        })
        .map(|rule| rule.provider.as_str())
}

/// `url`'s host when it's a name (not an IP address), without a final dot.
fn domain_of(url: &Url) -> Option<&str> {
    match url.host() {
        Some(Host::Domain(name)) => Some(name.trim_end_matches('.')),
        _ => None,
    }
}

fn host_matches(rule: &HostRule, host: Option<&str>) -> bool {
    match rule {
        HostRule::Any => true,
        HostRule::Domain(domain) => host.is_some_and(|host| under(host, domain)),
        HostRule::Numbered(name) => host.is_some_and(|host| {
            let mut labels = host.split('.');
            match (labels.next(), labels.next(), labels.next(), labels.next()) {
                (Some(first), Some(numbered), Some(_), None) => {
                    first.eq_ignore_ascii_case("t")
                        && numbered
                            .trim_end_matches(|c: char| c.is_ascii_digit())
                            .eq_ignore_ascii_case(name)
                }
                _ => false,
            }
        }),
    }
}

/// Whether `host` is `domain` or a name under it (not one merely ending
/// with the same letters: `evillist-manage.com` isn't `list-manage.com`).
fn under(host: &str, domain: &str) -> bool {
    let (host, domain) = (host.as_bytes(), domain.as_bytes());
    if host.len() < domain.len() {
        return false;
    }
    let at = host.len() - domain.len();
    host[at..].eq_ignore_ascii_case(domain) && (at == 0 || host[at - 1] == b'.')
}

fn starts_with_ignoring_case(text: &str, prefix: &str) -> bool {
    text.as_bytes()
        .get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix.as_bytes()))
}

fn path_matches(rule: &PathRule, path: &str) -> bool {
    match rule {
        PathRule::Any => true,
        PathRule::Prefix(prefix) => starts_with_ignoring_case(path, prefix),
        PathRule::Exact(exact) => path.eq_ignore_ascii_case(exact),
    }
}

fn has_param(url: &Url, name: &str) -> bool {
    url.query().is_some_and(|query| {
        query.split('&').any(|pair| {
            let key = pair.split_once('=').map_or(pair, |(key, _)| key);
            key.eq_ignore_ascii_case(name)
        })
    })
}

/// The preference holding the sites whose content never loads.
pub const BLOCKED_PREFERENCE: &str = "blocked_trackers";
/// The most sites listed.
const MAX_LISTED: usize = 1000;
/// The longest entry: a host (253 at most) and a path.
const MAX_ENTRY: usize = 512;

/// Sites whose content never loads in mail, remote content allowed or not:
/// a host (`track.example.com`, and the names under it), or a host and a
/// path it starts with (`example.com/open`). Kept sorted, lowercase.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, Deserialize)]
#[serde(transparent)]
pub struct TrackerList(BTreeSet<String>);

impl TrackerList {
    /// The list saved as `json`; entries that aren't sites (an older or
    /// hand-edited preference) are left out.
    pub fn from_json(json: &str) -> Self {
        let saved: BTreeSet<String> = serde_json::from_str(json).unwrap_or_default();
        Self(
            saved
                .iter()
                .filter_map(|entry| normalized(entry))
                .take(MAX_LISTED)
                .collect(),
        )
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    /// Adds a site as typed (`https://Track.Example.com/open?x` is
    /// `track.example.com/open`); `false` when it isn't one, is listed
    /// already, or the list is full.
    pub fn add(&mut self, entry: &str) -> bool {
        match normalized(entry) {
            Some(entry) if self.0.len() < MAX_LISTED => self.0.insert(entry),
            _ => false,
        }
    }
    pub fn remove(&mut self, entry: &str) -> bool {
        self.0.remove(entry)
    }
    pub fn contains(&self, entry: &str) -> bool {
        self.0.contains(entry)
    }
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.0.iter()
    }
}

/// The entry an image's menu offers to block for `url`: its host.
pub fn entry_for(url: &str) -> Option<String> {
    let url = Url::parse(url.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    normalized(url.host_str()?)
}

/// `entry` as listed: a lowercase host (IDNA, as the address would be
/// looked up), and a path when it names one. `None` when it is no site.
fn normalized(entry: &str) -> Option<String> {
    let entry = entry.trim();
    if entry.is_empty() || entry.len() > MAX_ENTRY || entry.contains(char::is_whitespace) {
        return None;
    }
    let lower = entry.to_ascii_lowercase();
    let bare = ["https://", "http://"]
        .iter()
        .find_map(|scheme| lower.starts_with(scheme).then(|| &entry[scheme.len()..]))
        .unwrap_or(entry);
    let bare = bare.strip_prefix("*.").unwrap_or(bare);
    let url = Url::parse(&format!("https://{bare}")).ok()?;
    if !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    let host = match url.host()? {
        Host::Domain(name) => {
            let name = name.trim_end_matches('.');
            // A name with a dot (not `localhost`, nor a whole top-level
            // domain), made only of what names are.
            if !name.contains('.')
                || name.starts_with('.')
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
            {
                return None;
            }
            name.to_owned()
        }
        Host::Ipv4(ip) => ip.to_string(),
        Host::Ipv6(ip) => format!("[{ip}]"),
    };
    let path = url.path().trim_end_matches('/');
    Some(if path.is_empty() {
        host
    } else {
        format!("{host}{}", path.to_ascii_lowercase())
    })
}

/// The most of the person's addresses looked for in an email's addresses.
const MAX_ADDRESSES: usize = 64;
/// The shortest base64 fragment looked for: shorter ones could be found
/// by chance.
const MIN_FRAGMENT: usize = 8;

/// The forms the person's own addresses take inside a tracker's address
/// (see the module's documentation), found in one pass over it.
struct RecipientMarks {
    /// Addresses as written, and hex digests: ASCII case aside.
    loose: AhoCorasick,
    /// Base64 fragments, whose case matters.
    exact: Option<AhoCorasick>,
}

impl RecipientMarks {
    fn new(addresses: &[String]) -> Option<Self> {
        use md5::Digest as _;
        let mut loose = Vec::new();
        let mut exact = BTreeSet::new();
        for address in addresses {
            let bytes = address.as_bytes();
            loose.push(address.clone());
            loose.push(hex(&md5::Md5::digest(bytes)));
            loose.push(hex(&sha1::Sha1::digest(bytes)));
            loose.push(hex(&sha2::Sha256::digest(bytes)));
            exact.extend(base64_fragments(bytes));
        }
        if loose.is_empty() {
            return None;
        }
        let loose = AhoCorasick::builder()
            .ascii_case_insensitive(true)
            .build(&loose)
            .ok()?;
        let exact = (!exact.is_empty())
            .then(|| AhoCorasick::new(&exact).ok())
            .flatten();
        Some(Self { loose, exact })
    }
    /// Whether `url` carries one of the addresses: as it is, and percent-
    /// decoded once and twice (`%40`, and `%2540` from encoding it again).
    fn identifies(&self, url: &Url) -> bool {
        let found = |text: &str| {
            self.loose.is_match(text) || self.exact.as_ref().is_some_and(|e| e.is_match(text))
        };
        let raw = url.as_str();
        if found(raw) {
            return true;
        }
        if !raw.contains('%') {
            return false;
        }
        let once = percent_encoding::percent_decode_str(raw).decode_utf8_lossy();
        if found(&once) {
            return true;
        }
        once.contains('%')
            && found(&percent_encoding::percent_decode_str(&once).decode_utf8_lossy())
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// The base64 text that `address` becomes inside any longer value, in the
/// standard and URL-safe alphabets: for each of the three places it can
/// start within a 3-byte group, the characters that depend on its bytes
/// alone (those straddling what's before or after it vary).
fn base64_fragments(address: &[u8]) -> Vec<String> {
    use base64::Engine as _;
    let mut out = Vec::new();
    for offset in 0..3usize {
        let mut buffer = vec![0u8; offset];
        buffer.extend_from_slice(address);
        buffer.extend_from_slice(&[0, 0]);
        let encoded = base64::engine::general_purpose::STANDARD_NO_PAD.encode(&buffer);
        // Character j holds bits 6j..6j+6: the address's bits are
        // 8·offset..8·(offset + len).
        let start = (8 * offset).div_ceil(6);
        let end = 8 * (offset + address.len()) / 6;
        let Some(fragment) = encoded.get(start..end).filter(|f| f.len() >= MIN_FRAGMENT) else {
            continue;
        };
        let url_safe = fragment.replace('+', "-").replace('/', "_");
        if url_safe != fragment {
            out.push(url_safe);
        }
        out.push(fragment.to_owned());
    }
    out
}

/// Why an address isn't loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tracker {
    /// A known service's tracking endpoint (`rules.json`), by its name.
    Known(&'static str),
    /// A site the person blocked (`TrackerList`).
    Listed,
    /// It carries one of the person's own addresses.
    Identifying,
}

/// What a reader doesn't load (see the module's documentation): the
/// built-in rules, the person's list, and the addresses that are theirs.
/// Made once for the app's settings and shared by every email shown.
#[derive(Default)]
pub struct TrackerPolicy {
    /// What it was made from, which tells two apart.
    list: TrackerList,
    addresses: Vec<String>,
    /// `list` by host: the paths blocked under each ("" for all of it).
    listed: HashMap<String, Vec<String>>,
    marks: Option<RecipientMarks>,
}

impl PartialEq for TrackerPolicy {
    fn eq(&self, other: &Self) -> bool {
        self.list == other.list && self.addresses == other.addresses
    }
}

impl std::fmt::Debug for TrackerPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The addresses aren't written out where it is.
        f.debug_struct("TrackerPolicy")
            .field("listed", &self.list.0.len())
            .field("addresses", &self.addresses.len())
            .finish()
    }
}

impl TrackerPolicy {
    /// The policy for the sites in `list` and the person's `addresses`
    /// (any case; up to `MAX_ADDRESSES` of them, the rest left out).
    pub fn new<'a>(list: &TrackerList, addresses: impl IntoIterator<Item = &'a str>) -> Self {
        let addresses: Vec<String> = addresses
            .into_iter()
            .map(|a| a.trim().to_lowercase())
            // An address, long enough not to be found by chance.
            .filter(|a| a.len() >= 6 && a.contains('@') && !a.contains(char::is_whitespace))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .take(MAX_ADDRESSES)
            .collect();
        let mut listed: HashMap<String, Vec<String>> = HashMap::new();
        for entry in list.iter() {
            let (host, path) = match entry.find('/') {
                Some(at) => entry.split_at(at),
                None => (entry.as_str(), ""),
            };
            listed
                .entry(host.to_owned())
                .or_default()
                .push(path.to_owned());
        }
        Self {
            list: list.clone(),
            marks: RecipientMarks::new(&addresses),
            addresses,
            listed,
        }
    }
    /// Why `url` mustn't be loaded, if it mustn't: a known service's
    /// tracker first, then a site listed, then an address naming the person.
    pub fn classify(&self, url: &Url) -> Option<Tracker> {
        if !matches!(url.scheme(), "http" | "https") {
            return None;
        }
        if let Some(provider) = tracker(url) {
            return Some(Tracker::Known(provider));
        }
        if self.is_listed(url) {
            return Some(Tracker::Listed);
        }
        self.marks
            .as_ref()
            .is_some_and(|marks| marks.identifies(url))
            .then_some(Tracker::Identifying)
    }
    /// Whether `url`'s host, or one it's under, is listed for its path.
    fn is_listed(&self, url: &Url) -> bool {
        if self.listed.is_empty() {
            return false;
        }
        let path = url.path();
        let blocks = |host: &str| {
            self.listed.get(host).is_some_and(|paths| {
                paths.iter().any(|prefix| {
                    prefix.is_empty()
                        || starts_with_ignoring_case(path, prefix)
                            && matches!(path.as_bytes().get(prefix.len()), None | Some(b'/'))
                })
            })
        };
        match url.host() {
            Some(Host::Domain(name)) => {
                let mut name = name.trim_end_matches('.').to_ascii_lowercase();
                loop {
                    if blocks(&name) {
                        return true;
                    }
                    match name.split_once('.') {
                        Some((_, rest)) if rest.contains('.') => name = rest.to_owned(),
                        _ => return false,
                    }
                }
            }
            Some(Host::Ipv4(ip)) => blocks(&ip.to_string()),
            Some(Host::Ipv6(ip)) => blocks(&format!("[{ip}]")),
            None => false,
        }
    }
}

/// The policy with the built-in rules alone, for what has no settings
/// of the person's (tests, a print of a file).
pub fn built_in() -> Arc<TrackerPolicy> {
    static BUILT_IN: OnceLock<Arc<TrackerPolicy>> = OnceLock::new();
    BUILT_IN.get_or_init(Arc::default).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tracker` for an address as written (`src="…"`).
    fn tracker_str(url: &str) -> Option<&'static str> {
        Url::parse(url.trim()).ok().as_ref().and_then(tracker)
    }

    /// Every rule in `rules.json` is sound, and matches its example as its
    /// own provider (the first rule matching it may be another of the same
    /// provider's).
    #[test]
    fn every_built_in_rule_matches_its_example() {
        let file: RuleFile = serde_json::from_str(RULES_JSON).unwrap();
        assert!(!file.rules.is_empty());
        for spec in file.rules {
            let example = spec._example.clone();
            let provider = spec.provider.clone();
            let rule = spec.compile().unwrap();
            let url = Url::parse(&example).unwrap();
            assert!(
                host_matches(&rule.host, domain_of(&url))
                    && path_matches(&rule.path, url.path())
                    && rule.param.as_deref().is_none_or(|p| has_param(&url, p)),
                "{provider}'s rule doesn't match its example {example}"
            );
            assert_eq!(tracker(&url), Some(provider.as_str()), "{example}");
        }
        assert!(!rules().is_empty());
    }

    #[test]
    fn unsound_rules_are_refused() {
        let spec = |json: &str| serde_json::from_str::<RuleSpec>(json).unwrap().compile();
        for bad in [
            r#"{"provider":"X","host":"*","example":"https://a.example/"}"#,
            r#"{"provider":"X","host":"Upper.example","example":"https://a.example/"}"#,
            r#"{"provider":"X","host":"a.example","numbered_host":"t","example":"https://a.example/"}"#,
            r#"{"provider":"X","host":"*","path":"no-slash","example":"https://a.example/"}"#,
            r#"{"provider":"","host":"a.example","example":"https://a.example/"}"#,
        ] {
            assert!(spec(bad).is_err(), "{bad}");
        }
        assert!(
            serde_json::from_str::<RuleSpec>(
                r#"{"provider":"X","hots":"a.example","example":"https://a.example/"}"#
            )
            .is_err(),
            "a misspelt field"
        );
    }

    #[test]
    fn services_pictures_and_lookalikes_are_not_trackers() {
        for url in [
            // The services' image hosting.
            "https://mcusercontent.com/abc/images/logo.png",
            "https://gallery.mailchimp.com/abc/images/banner.jpg",
            "https://f.hubspotusercontent00.net/hubfs/1/logo.png",
            "https://cdn.mcauto-images-production.sendgrid.net/abc/logo.png",
            "https://image.s7.exct.net/lib/abc/m/1/hero.jpg",
            "https://na1.salesforce.com/servlet/servlet.ImageServer?id=015&oid=00D",
            // Names that only end with a tracker's letters.
            "https://evillist-manage.com/track/open?u=1",
            "https://example.com/track/open.php.png",
            "https://notawstrack.me/I0/x",
            "https://t.sidekickopen.example.com/e1t/x",
            "https://www.senal.com/logo.png",
            // Paths that only start like a tracker's.
            "https://example.com/trk/logo.png",
            "https://example.com/wf/open?id=1",
            "https://www.facebook.com/tracking-is-not-tr.png",
            // Not web addresses.
            "cid:logo@example.com",
            "data:image/gif;base64,R0lGOD",
        ] {
            assert_eq!(tracker_str(url), None, "{url}");
        }
        // Padding an address doesn't hide it.
        let long = format!("https://ct.sendgrid.net/{}", "a".repeat(64 * 1024));
        assert_eq!(tracker_str(&long), Some("SendGrid"));
    }

    #[test]
    fn the_list_takes_sites_as_typed() {
        let mut list = TrackerList::default();
        assert!(list.add("https://Track.Example.com/open/?x=1#y"));
        assert!(list.add("pixels.example.net"));
        assert!(list.add("*.beacons.example.org/"));
        assert!(!list.add("pixels.example.net/"), "already listed");
        for bad in [
            "",
            "localhost",
            "com",
            "not a site",
            "user:pw@example.com",
            "ftp://example.com",
            "exa mple.com",
        ] {
            assert!(!list.add(bad), "{bad:?}");
        }
        assert_eq!(
            list.iter().cloned().collect::<Vec<_>>(),
            [
                "beacons.example.org",
                "pixels.example.net",
                "track.example.com/open"
            ]
        );
        assert_eq!(TrackerList::from_json(&list.to_json()), list);
        // A hand-edited preference keeps only its sites.
        assert_eq!(
            TrackerList::from_json(r#"["ok.example.com", "not a site"]"#)
                .iter()
                .collect::<Vec<_>>(),
            ["ok.example.com"]
        );
        assert_eq!(
            entry_for("https://IMG.News.Example.com/a.png?x").as_deref(),
            Some("img.news.example.com")
        );
        assert_eq!(entry_for("cid:a@b"), None);
        assert!(list.remove("pixels.example.net"));
        assert!(!list.contains("pixels.example.net"));
    }

    #[test]
    fn listed_sites_and_the_names_under_them_are_blocked() {
        let mut list = TrackerList::default();
        list.add("pixels.example.net");
        list.add("example.com/open");
        list.add("93.184.215.14");
        let policy = TrackerPolicy::new(&list, []);
        let classify = |u: &str| policy.classify(&Url::parse(u).unwrap());
        for blocked in [
            "https://pixels.example.net/a.gif",
            "https://a.b.PIXELS.example.net./a.gif",
            "https://example.com/open",
            "https://example.com/open/123.gif",
            "https://www.example.com/OPEN/1",
            "http://93.184.215.14/x.png",
        ] {
            assert_eq!(classify(blocked), Some(Tracker::Listed), "{blocked}");
        }
        for loaded in [
            "https://example.net/a.gif",
            "https://notpixels.example.net/a.gif",
            "https://example.com/opener.png",
            "https://example.com/logo.png",
            "http://93.184.215.15/x.png",
        ] {
            assert_eq!(classify(loaded), None, "{loaded}");
        }
        // A known service's is said to be its, listed or not.
        assert_eq!(
            classify("https://u1.ct.sendgrid.net/wf/open?upn=1"),
            Some(Tracker::Known("SendGrid"))
        );
    }

    #[test]
    fn addresses_naming_the_reader_are_found_in_any_form() {
        use base64::Engine as _;
        let me = "Ana.Lima+news@Example.org";
        let policy = TrackerPolicy::new(&TrackerList::default(), [me, "x@y"]);
        let classify = |u: &str| policy.classify(&Url::parse(u).unwrap());
        let lower = me.to_lowercase();
        let b64 = |bytes: &[u8]| base64::engine::general_purpose::STANDARD.encode(bytes);
        let b64url = |bytes: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
        let mut forms = vec![
            format!("https://img.shop.example/p.png?e={lower}"),
            format!(
                "https://img.shop.example/p.png?e={}",
                lower.replace('@', "%40")
            ),
            format!(
                "https://img.shop.example/p.png?e={}",
                lower.replace('@', "%2540")
            ),
            format!(
                "https://img.shop.example/{}/banner.jpg",
                lower.to_uppercase()
            ),
        ];
        {
            use md5::Digest as _;
            forms.push(format!(
                "https://ads.example/i.png?m={}",
                hex(&md5::Md5::digest(lower.as_bytes()))
            ));
            forms.push(format!(
                "https://ads.example/i.png?s={}",
                hex(&sha1::Sha1::digest(lower.as_bytes())).to_uppercase()
            ));
            forms.push(format!(
                "https://ads.example/{}.png",
                hex(&sha2::Sha256::digest(lower.as_bytes()))
            ));
        }
        // In base64, alone or inside a longer value at each alignment, in
        // either alphabet, and percent-encoded.
        for before in ["", "x", "xy", "{\"id\":7,\"e\":\""] {
            let value = format!("{before}{lower}\",\"c\":3}}");
            forms.push(format!(
                "https://img.shop.example/o.gif?d={}",
                b64(value.as_bytes())
            ));
            forms.push(format!(
                "https://img.shop.example/o/{}.gif",
                b64url(value.as_bytes())
            ));
            forms.push(format!(
                "https://img.shop.example/o.gif?d={}",
                percent_encoding::utf8_percent_encode(
                    &b64(value.as_bytes()),
                    percent_encoding::NON_ALPHANUMERIC
                )
            ));
        }
        for form in &forms {
            assert_eq!(classify(form), Some(Tracker::Identifying), "{form}");
        }
        for other in [
            "https://img.shop.example/p.png?e=bo%40example.org",
            "https://img.shop.example/logo.png",
            "https://img.shop.example/p.png?e=ana.lima@example.org",
            // Too short an address to look for.
            "https://img.shop.example/x@y.png",
        ] {
            assert_eq!(classify(other), None, "{other}");
        }
        // Nothing of the person's to look for.
        assert_eq!(built_in().classify(&Url::parse(&forms[0]).unwrap()), None);
        assert_eq!(
            TrackerPolicy::new(&TrackerList::default(), [me]),
            TrackerPolicy::new(&TrackerList::default(), [lower.as_str()]),
        );
        assert!(!format!("{policy:?}").contains("example.org"));
    }

    /// A policy with many addresses and sites looks at an address once:
    /// a long one, as a sender may write, is quick.
    #[test]
    fn long_addresses_are_looked_at_quickly() {
        let addresses: Vec<String> = (0..200).map(|i| format!("person{i}@example.org")).collect();
        let mut list = TrackerList::default();
        for i in 0..2000 {
            list.add(&format!("t{i}.example.net"));
        }
        let policy = TrackerPolicy::new(&list, addresses.iter().map(String::as_str));
        assert_eq!(policy.addresses.len(), MAX_ADDRESSES);
        assert_eq!(policy.list.iter().count(), MAX_LISTED);
        let long = format!(
            "https://img.example.com/a.png?x={}",
            "%25ab".repeat(200_000)
        );
        let url = Url::parse(&long).unwrap();
        let started = std::time::Instant::now();
        assert_eq!(policy.classify(&url), None);
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }
}
