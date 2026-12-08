//! Scrubbing what goes into a diagnostic bundle: whatever free text it
//! carries (errors, servers' greetings, log lines) loses credentials and
//! tokens, and the people in it are named by placeholders.
//!
//! - Credentials and tokens: `Authorization:` headers and the schemes they
//!   carry (Bearer, Basic, Negotiate…), `key=value` pairs whose key names a
//!   secret (password, token, code, secret…), JSON Web Tokens, the
//!   arguments of IMAP's LOGIN and AUTHENTICATE and SMTP's AUTH, user names
//!   and passwords in URLs, URLs' query strings, and any long run of
//!   base64 or hex (keys, cookies, opaque tokens).
//! - People: each account's addresses (its own and its sending
//!   addresses'), user names and display names become `<account-1>`,
//!   `<user-1>`, `<name-1>`; any other address keeps only its domain
//!   (`<address-2>@example.com`), as domains are what diagnosing mail
//!   delivery needs. IP addresses other than the accounts' servers' become
//!   `<ip>` (a server's greeting may name this computer's).
//! - Folders: a server folder's name becomes `<folder-1>`; the standard
//!   folders keep theirs (`inbox`).
//!
//! Message content never gets this far: the bundle is built from what
//! Settings → Developer → Sync Diagnostics keeps, which holds none. The same placeholder
//! names the same thing throughout one bundle.
use crate::manage::model::Account;
use regex::{Captures, Regex};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// The longest text kept of any one field or line.
pub const MOST_TEXT: usize = 2000;

struct Patterns {
    authorization: Regex,
    scheme: Regex,
    secret_pair: Regex,
    jwt: Regex,
    login: Regex,
    authenticate: Regex,
    url_user: Regex,
    url_query: Regex,
    path_query: Regex,
    query_param: Regex,
    opaque: Regex,
    email: Regex,
    ipv4: Regex,
    ipv6: Regex,
}

static PATTERNS: LazyLock<Patterns> = LazyLock::new(|| {
    Patterns {
    authorization: Regex::new(r"(?i)\b((?:proxy-)?authorization|cookie|set-cookie)\s*:\s*[^\r\n]*")
        .expect("pattern"),
    scheme: Regex::new(r"(?i)\b(bearer|basic|negotiate|ntlm|digest|xoauth2|oauthbearer)\s+([A-Za-z0-9._~+/=:,-]{8,})")
        .expect("pattern"),
    secret_pair: Regex::new(
        r#"(?i)\b(access_token|refresh_token|id_token|token|auth_token|password|passwd|pwd|secret|client_secret|api_key|apikey|signature|sessionid|session_id|otp)(["']?\s*[=:]\s*)("[^"]*"|'[^']*'|[^\s&;,"'<>]+)"#,
    )
    .expect("pattern"),
    jwt: Regex::new(r"\beyJ[A-Za-z0-9_-]{5,}\.[A-Za-z0-9_-]{5,}(?:\.[A-Za-z0-9_-]*)?").expect("pattern"),
    // Protocol commands as Picacho sends them: uppercase (so "login
    // failed" in an error stays as it is).
    login: Regex::new(r#"\b(LOGIN|USER|PASS|APOP)\s+("[^"]*"|\S+)(\s+("[^"]*"|\S+))?"#).expect("pattern"),
    authenticate: Regex::new(r"\b(AUTHENTICATE|AUTH)\s+([A-Z0-9_-]+)\s+\S+").expect("pattern"),
    url_user: Regex::new(r"(?i)\b([a-z][a-z0-9+.-]*://)[^/\s@:]+(?::[^/\s@]*)?@").expect("pattern"),
    url_query: Regex::new(r#"(?i)\b(https?://[^\s?#"'<>]+)\?[^\s#"'<>]*"#).expect("pattern"),
    // A request's path with its query (`GET /token?code=…`).
    path_query: Regex::new(r#"((?:^|[\s"'(])/[^\s?#"'<>]*)\?[^\s#"'<>]+"#).expect("pattern"),
    // Parameters that carry sign-in codes and tokens, wherever they are.
    query_param: Regex::new(r#"(?i)([?&;#](?:code|state|key|sig|token|access_token|id_token|ticket|password)=)[^\s&#"'<>]+"#)
        .expect("pattern"),
    opaque: Regex::new(r"[A-Za-z0-9+/_-]{40,}={0,2}").expect("pattern"),
    email: Regex::new(r"(?i)\b[A-Z0-9._%+'-]+@((?:[A-Z0-9-]+\.)+[A-Z]{2,63})\b").expect("pattern"),
    ipv4: Regex::new(r"\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b")
        .expect("pattern"),
    // Candidates only: each is parsed to tell addresses from fingerprints
    // and times.
    ipv6: Regex::new(r"[0-9A-Fa-f:]*:[0-9A-Fa-f:]*:[0-9A-Fa-f:]*").expect("pattern"),
}
});

/// Scrubs text for a bundle; see the module's description.
pub struct Redactor {
    /// Known literals (lowercase) and their placeholders, longest first.
    literals: Vec<(String, String)>,
    /// The accounts' servers, kept as they are.
    servers: Vec<String>,
    /// Placeholders given out so far: addresses' local parts, folders.
    given: Mutex<Given>,
}

#[derive(Default)]
struct Given {
    addresses: HashMap<String, String>,
    folders: HashMap<String, String>,
    sources: HashMap<String, String>,
}

/// `text` cut to `most` characters.
fn cut(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

impl Redactor {
    /// One for a bundle of `accounts`.
    pub fn new(accounts: &[Account]) -> Self {
        let mut literals: Vec<(String, String)> = Vec::new();
        let mut add = |value: &str, placeholder: String| {
            let value = value.trim().to_lowercase();
            // Too short to be told from ordinary words.
            if value.chars().count() < 3 || literals.iter().any(|(v, _)| *v == value) {
                return;
            }
            literals.push((value, placeholder));
        };
        let mut servers = Vec::new();
        for (i, a) in accounts.iter().enumerate() {
            let n = i + 1;
            // An address's local part is the person's; its domain stays.
            let local = |email: &str| email.rsplit_once('@').map(|(l, _)| l.to_owned());
            if let Some(l) = local(&a.email) {
                add(&a.email, format!("<account-{n}>@{}", domain_of(&a.email)));
                add(&l, format!("<account-{n}>"));
            }
            add(&a.username, format!("<user-{n}>"));
            add(&a.name, format!("<name-{n}>"));
            add(&a.nickname, format!("<name-{n}>"));
            for (j, identity) in a.identities.iter().enumerate() {
                let tag = format!("{n}.{}", j + 1);
                if local(&identity.email).is_some() {
                    add(
                        &identity.email,
                        format!("<address-{tag}>@{}", domain_of(&identity.email)),
                    );
                }
                add(&identity.name, format!("<name-{tag}>"));
                if let Some(smtp) = &identity.smtp {
                    add(&smtp.username, format!("<user-{tag}>"));
                }
            }
            for list in [&a.reply_to, &a.auto_cc, &a.auto_bcc] {
                for (k, (_, address)) in crate::sync::smtp::recipients(list)
                    .unwrap_or_default()
                    .into_iter()
                    .enumerate()
                {
                    add(
                        &address,
                        format!("<address-{n}.r{}>@{}", k + 1, domain_of(&address)),
                    );
                }
            }
            for host in [&a.incoming_host, &a.smtp_host] {
                let host = host.trim().to_ascii_lowercase();
                if !host.is_empty() {
                    servers.push(host);
                }
            }
        }
        // Longest first, so an address is replaced before its local part.
        literals.sort_by_key(|(v, _)| std::cmp::Reverse(v.len()));
        Self {
            literals,
            servers,
            given: Mutex::new(Given::default()),
        }
    }

    /// Free text, scrubbed and cut to `MOST_TEXT` characters.
    pub fn text(&self, text: &str) -> String {
        let p = &*PATTERNS;
        // Cut first (with room for what replacements add), so a huge input
        // costs no more than a long one.
        let mut s = cut(text, MOST_TEXT * 2);
        s = p
            .authorization
            .replace_all(&s, "$1: <redacted>")
            .into_owned();
        s = p.scheme.replace_all(&s, scheme_value).into_owned();
        s = p.jwt.replace_all(&s, "<token>").into_owned();
        s = p.url_user.replace_all(&s, "$1<redacted>@").into_owned();
        s = p.url_query.replace_all(&s, "$1?<redacted>").into_owned();
        s = p.path_query.replace_all(&s, "$1?<redacted>").into_owned();
        s = p.query_param.replace_all(&s, "$1<redacted>").into_owned();
        s = p.secret_pair.replace_all(&s, "$1$2<redacted>").into_owned();
        s = p
            .authenticate
            .replace_all(&s, "$1 $2 <redacted>")
            .into_owned();
        s = p.login.replace_all(&s, "$1 <redacted>").into_owned();
        s = p.opaque.replace_all(&s, opaque_run).into_owned();
        s = self.replace_literals(&s);
        s = p
            .email
            .replace_all(&s, |c: &Captures<'_>| {
                let address = c[0].to_lowercase();
                let mut given = self.given.lock().unwrap_or_else(|e| e.into_inner());
                let next = given.addresses.len() + 1;
                let placeholder = given
                    .addresses
                    .entry(address)
                    .or_insert_with(|| format!("<address-{next}>"))
                    .clone();
                format!("{placeholder}@{}", c[1].to_ascii_lowercase())
            })
            .into_owned();
        s = p
            .ipv4
            .replace_all(&s, |c: &Captures<'_>| self.ip(&c[0]))
            .into_owned();
        s = p
            .ipv6
            .replace_all(&s, |c: &Captures<'_>| {
                let found = &c[0];
                let Some(m) = c.get(0) else {
                    return found.to_owned();
                };
                // Not inside a word (`anyhow::Error`), and with digits.
                let before = s[..m.start()].chars().next_back();
                let after = s[m.end()..].chars().next();
                if before.is_some_and(char::is_alphanumeric)
                    || after.is_some_and(char::is_alphanumeric)
                    || found.chars().filter(char::is_ascii_hexdigit).count() < 2
                {
                    return found.to_owned();
                }
                // Only what reads as an IPv6 address (not a certificate's
                // fingerprint, nor a time); a sentence's colon after it
                // stays.
                let (address, after) = match found.strip_suffix(':') {
                    Some(trimmed) if !found.ends_with("::") => (trimmed, ":"),
                    _ => (found, ""),
                };
                if address.parse::<std::net::Ipv6Addr>().is_ok() {
                    format!("{}{after}", self.ip(address))
                } else {
                    found.to_owned()
                }
            })
            .into_owned();
        cut(&s, MOST_TEXT)
    }

    fn ip(&self, found: &str) -> String {
        let lower = found.to_ascii_lowercase();
        if self.servers.contains(&lower) || lower == "127.0.0.1" || lower == "::1" {
            found.to_owned()
        } else {
            "<ip>".to_owned()
        }
    }

    /// `text` with the accounts' own details replaced, matched without
    /// regard to case.
    fn replace_literals(&self, text: &str) -> String {
        let mut s = text.to_owned();
        for (value, placeholder) in &self.literals {
            let lower = s.to_lowercase();
            // Lowercasing can change lengths (rare scripts): then matched
            // as written only.
            if lower.len() != s.len() {
                s = s.replace(value.as_str(), placeholder);
                continue;
            }
            let mut out = String::with_capacity(s.len());
            let mut from = 0;
            for (at, _) in lower.match_indices(value.as_str()) {
                if at < from || !s.is_char_boundary(at) || !s.is_char_boundary(at + value.len()) {
                    continue;
                }
                // Whole words only: a name inside a longer word stays.
                let before = s[..at].chars().next_back();
                let after = s[at + value.len()..].chars().next();
                let joined = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
                if joined(before) || joined(after) {
                    continue;
                }
                out.push_str(&s[from..at]);
                out.push_str(placeholder);
                from = at + value.len();
            }
            out.push_str(&s[from..]);
            s = out;
        }
        s
    }

    /// A sync's scope (`Mailbox::key`): the standard folders' keys as they
    /// are, a server folder's name as a placeholder; a calendar or contacts
    /// source's name (`source:`) too.
    pub fn scope(&self, scope: &str) -> String {
        if let Some(name) = scope.strip_prefix("source:") {
            if name.is_empty() {
                return "source:".to_owned();
            }
            let mut given = self.given.lock().unwrap_or_else(|e| e.into_inner());
            let next = given.sources.len() + 1;
            let placeholder = given
                .sources
                .entry(name.to_owned())
                .or_insert_with(|| format!("<source-{next}>"))
                .clone();
            return format!("source:{placeholder}");
        }
        let Some(name) = scope.strip_prefix("remote:") else {
            return cut(scope, 64);
        };
        let mut given = self.given.lock().unwrap_or_else(|e| e.into_inner());
        let next = given.folders.len() + 1;
        let placeholder = given
            .folders
            .entry(name.to_owned())
            .or_insert_with(|| format!("<folder-{next}>"))
            .clone();
        format!("remote:{placeholder}")
    }
}

/// A scheme's credential (`Bearer …`) redacted, but not a word after a
/// scheme's name ("Basic authentication"): a credential has digits or
/// symbols, or is too long to be a word.
fn scheme_value(c: &Captures<'_>) -> String {
    let value = &c[2];
    if value.chars().all(|ch| ch.is_ascii_alphabetic()) && value.len() < 20 {
        c[0].to_owned()
    } else {
        format!("{} <redacted>", &c[1])
    }
}

/// A long run of one alphabet redacted, but not a path: host names and
/// paths have dots and slashes between short parts; a run this long of one
/// alphabet is a key or token.
fn opaque_run(c: &Captures<'_>) -> String {
    let run = &c[0];
    if run.contains('/') && run.split('/').all(|part| part.len() < 40) {
        run.to_owned()
    } else {
        "<redacted>".to_owned()
    }
}

/// `text` with the credentials and secrets it carries redacted, and
/// nothing else changed: `Authorization:` and cookie headers, the schemes'
/// credentials (Bearer, Basic…), JSON Web Tokens, user names and passwords
/// in URLs, parameters that carry codes and tokens (`?code=`, `&token=`),
/// `password: …` and the other `key=value` pairs naming a secret, and long
/// runs of base64 or hex (keys). What hides secrets in mail given to
/// programs (`automation::Guard`); unlike `Redactor::text`, people,
/// addresses, folders and whole query strings stay, and it isn't cut.
/// Borrowed when there's nothing to redact.
pub fn secrets(text: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    let p = &*PATTERNS;
    let mut s: Cow<'_, str> = Cow::Borrowed(text);
    let mut apply = |pattern: &Regex, with: &dyn Fn(&Captures<'_>) -> String| {
        if pattern.is_match(&s) {
            s = Cow::Owned(
                pattern
                    .replace_all(&s, |c: &Captures<'_>| with(c))
                    .into_owned(),
            );
        }
    };
    apply(&p.authorization, &|c| format!("{}: <redacted>", &c[1]));
    apply(&p.scheme, &scheme_value);
    apply(&p.jwt, &|_| "<token>".to_owned());
    apply(&p.url_user, &|c| format!("{}<redacted>@", &c[1]));
    apply(&p.query_param, &|c| format!("{}<redacted>", &c[1]));
    apply(&p.secret_pair, &|c| format!("{}{}<redacted>", &c[1], &c[2]));
    apply(&p.opaque, &opaque_run);
    // A replacement may leave the text as it was (a word after a scheme).
    if s == text {
        return Cow::Borrowed(text);
    }
    s
}

/// An address's domain, lowercase.
fn domain_of(email: &str) -> String {
    email
        .rsplit_once('@')
        .map(|(_, d)| d.trim().to_ascii_lowercase())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::model::{Identity, Provider};

    fn redactor() -> Redactor {
        let mut a = Account::new(Provider::Imap);
        a.email = "Ana.Lima@example.com".into();
        a.name = "Ana Lima".into();
        a.username = "alima".into();
        a.incoming_host = "imap.example.com".into();
        a.identities.push(Identity {
            email: "ana@other.example".into(),
            name: "Ana at Other".into(),
            ..Default::default()
        });
        Redactor::new(&[a])
    }

    #[test]
    fn credentials_and_tokens_are_scrubbed() {
        let r = redactor();
        let cases = [
            ("Authorization: Bearer abc.def.ghi", "<redacted>"),
            ("sent Bearer ya29.a0AfH6SMBx1234567890", "Bearer <redacted>"),
            ("POST /token?code=4/0AY0e-g7abc&state=x", "?<redacted>"),
            ("password=hunter22; next", "password=<redacted>"),
            (
                "{\"refresh_token\": \"1//0gabcdef\"}",
                "refresh_token\": <redacted>",
            ),
            ("a1 LOGIN alima \"s3cr3t pw\"", "LOGIN <redacted>"),
            ("AUTH PLAIN AGFsaW1hAHNlY3JldA==", "AUTH PLAIN <redacted>"),
            (
                "A1 AUTHENTICATE XOAUTH2 dXNlcj1hbGltYQ==",
                "AUTHENTICATE XOAUTH2 <redacted>",
            ),
            (
                "https://alima:pw@dav.example.com/cal/",
                "https://<redacted>@dav.example.com/cal/",
            ),
            (
                "got eyJhbGciOiJSUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.sig",
                "got <token>",
            ),
        ];
        for (input, expected) in cases {
            let out = r.text(input);
            assert!(out.contains(expected), "{input:?} → {out:?}");
            for secret in [
                "hunter22",
                "s3cr3t",
                "ya29",
                "AGFsaW1h",
                "1//0gabcdef",
                "4/0AY0e",
            ] {
                assert!(!out.contains(secret), "{input:?} → {out:?}");
            }
        }
        let opaque = format!("cookie-less blob {}", "Zm9vYmFy".repeat(8));
        assert_eq!(r.text(&opaque), "cookie-less blob <redacted>");
        // A long path is no token.
        let path = "/very/long/path/to/some/where/on/the/server/index.html";
        assert_eq!(r.text(path), path);
    }

    /// What hides secrets in mail given to programs: credentials go, and
    /// everything else (people, addresses, links, words) stays as it was.
    #[test]
    fn secrets_alone_are_taken_out_of_mail() {
        for (input, expected) in [
            (
                "Your password: hunter22 (change it)",
                "Your password: <redacted> (change it)",
            ),
            (
                "Authorization: Bearer ya29.a0AfH6SMB",
                "Authorization: <redacted>",
            ),
            (
                "use Bearer ya29.a0AfH6SMBxyz now",
                "use Bearer <redacted> now",
            ),
            (
                "Reset at https://ex.com/reset?token=abc123&lang=en",
                "Reset at https://ex.com/reset?token=<redacted>&lang=en",
            ),
            (
                "jwt eyJhbGciOiJSUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.sig",
                "jwt <token>",
            ),
            (
                "https://alima:pw@dav.example.com/cal/",
                "https://<redacted>@dav.example.com/cal/",
            ),
            ("api_key=sk_live_51HxYz", "api_key=<redacted>"),
        ] {
            assert_eq!(secrets(input), expected, "{input:?}");
        }
        let key = format!("Your key is {}", "Zm9vYmFy".repeat(8));
        assert_eq!(secrets(&key), "Your key is <redacted>");
        // Nothing to take out: the text itself, not a copy.
        for plain in [
            "Lunch with ana@example.com at 12:30? See https://ex.com/menu",
            "Basic authentication failed",
            "/very/long/path/to/some/where/on/the/server/index.html",
        ] {
            assert!(
                matches!(secrets(plain), std::borrow::Cow::Borrowed(s) if s == plain),
                "{plain:?}"
            );
        }
    }

    #[test]
    fn people_become_placeholders_and_domains_stay() {
        let r = redactor();
        let out =
            r.text("Couldn't sign in as ana.lima@EXAMPLE.com (Ana Lima, alima) from 203.0.113.9");
        assert_eq!(
            out,
            "Couldn't sign in as <account-1>@example.com (<name-1>, <user-1>) from <ip>"
        );
        let out = r.text("Bounce from bob@mail.test, then bob@mail.test and carol@mail.test via ana@other.example");
        assert_eq!(
            out,
            "Bounce from <address-1>@mail.test, then <address-1>@mail.test and <address-2>@mail.test via <address-1.1>@other.example"
        );
        // Whole words only.
        assert_eq!(r.text("palimable"), "palimable");
    }

    #[test]
    fn servers_fingerprints_and_times_stay() {
        let r = redactor();
        let fingerprint = "AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89";
        assert_eq!(r.text(fingerprint), fingerprint);
        assert_eq!(r.text("at 12:30:45"), "at 12:30:45");
        assert_eq!(r.text("connect 127.0.0.1"), "connect 127.0.0.1");
        assert_eq!(r.text("from 2001:db8::1 ok"), "from <ip> ok");
        assert_eq!(
            r.text("* OK imap.example.com ready"),
            "* OK imap.example.com ready"
        );
        assert_eq!(r.text("anyhow::Error at ::"), "anyhow::Error at ::");
        assert_eq!(r.text("login failed: code: 401"), "login failed: code: 401");
        assert_eq!(
            r.text("Basic authentication refused"),
            "Basic authentication refused"
        );
    }

    #[test]
    fn folders_become_placeholders() {
        let r = redactor();
        assert_eq!(r.scope("inbox"), "inbox");
        assert_eq!(r.scope("remote:Divorce lawyer"), "remote:<folder-1>");
        assert_eq!(r.scope("remote:Taxes"), "remote:<folder-2>");
        assert_eq!(r.scope("remote:Divorce lawyer"), "remote:<folder-1>");
        assert_eq!(r.scope("source:Family"), "source:<source-1>");
        assert_eq!(r.scope("source:Family"), "source:<source-1>");
        assert_eq!(r.scope("drafts"), "drafts");
    }

    #[test]
    fn text_is_bounded() {
        let r = redactor();
        let huge = "word ".repeat(100_000);
        assert!(r.text(&huge).chars().count() <= MOST_TEXT + 1);
    }
}
