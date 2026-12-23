//! LDAP and LDAPS directories (RFC 4511) as an address book: OpenLDAP,
//! 389 Directory Server, FreeIPA, Active Directory and the like. Picacho
//! speaks the protocol itself, over the same bounded, proxied connections
//! as mail (`imap::tcp`, `wire::Wire`) and always over TLS, implicit
//! (`ldaps://`) or by StartTLS (`ldap://`), except to this computer.
//!
//! A directory is read-only here. Signing in is a simple bind (RFC 4513
//! §5.1.3) as a DN or, for Active Directory, `user@domain`; Kerberos with
//! the system's ticket (SASL GSSAPI, RFC 4752, bound to the TLS channel);
//! or none at all for directories open to anyone. People with an address
//! are kept for offline use, up to `Directory::offline` of them, read a
//! page at a time (RFC 2696); anyone else is found by searching (`search`,
//! and `suggest` as recipients are typed).
//!
//! An address without a host (`ldap:///dc=example,dc=com`) is found in
//! DNS (`discover`): the `_ldap._tcp` SRV records of the domain its base
//! DN or sign-in name names, only targets within that domain (DNS answers
//! aren't authenticated; the certificate must still match the target).
//!
//! Search references and referrals aren't followed: a directory can't
//! send Picacho, or the password, to another server.
mod ber;
pub mod filter;
pub mod url;

use crate::sync::carddav::Card;
use anyhow::{Context, Result, bail, ensure};
use std::io::{Read, Write};
use zeroize::Zeroize;

pub use url::{Security, Target, is_ldap};

/// How far below the base DN entries are looked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    /// The base entry only.
    Base,
    /// The entries right below it.
    One,
    /// Every entry below it.
    #[default]
    Sub,
}

impl Scope {
    fn code(self) -> i64 {
        match self {
            Self::Base => 0,
            Self::One => 1,
            Self::Sub => 2,
        }
    }
}

/// How many people are kept for offline use unless set otherwise, and at
/// most: suggestions as you type come from them.
pub const DEFAULT_OFFLINE: u32 = 1000;
pub const MAX_OFFLINE: u32 = 10_000;
/// The most people one search returns.
pub const MAX_SEARCH: usize = 200;

/// A directory's settings, beside its URL and the DN it signs in as
/// (`carddav::Server::url`, `user`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Directory {
    /// Where people are looked for: the URL's, or else the one the server
    /// names (its default naming context).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub base: String,
    #[serde(default)]
    pub scope: Scope,
    /// Which entries are people, as a filter (RFC 4515); empty for the
    /// usual object classes (`PEOPLE`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub filter: String,
    /// How many people are kept for offline use; 0 to only search.
    #[serde(default = "default_offline")]
    pub offline: u32,
    /// Signs in with the system's Kerberos ticket (SASL GSSAPI), not a
    /// password.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kerberos: bool,
    /// Asked for people as recipients are typed in the composer, beside
    /// those kept here.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub live: bool,
}

fn default_offline() -> u32 {
    DEFAULT_OFFLINE
}
fn yes() -> bool {
    true
}
fn is_yes(b: &bool) -> bool {
    *b
}

impl Default for Directory {
    fn default() -> Self {
        Self {
            base: String::new(),
            scope: Scope::Sub,
            filter: String::new(),
            offline: DEFAULT_OFFLINE,
            kerberos: false,
            live: true,
        }
    }
}

/// How a directory is signed in to.
#[derive(Clone, Copy, Debug, Default)]
pub struct Login<'a> {
    /// A DN, or `user@domain` for Active Directory. Empty, with an empty
    /// password and no Kerberos: read without signing in.
    pub user: &'a str,
    pub password: &'a str,
    /// With the system's Kerberos ticket instead of a password.
    pub kerberos: bool,
    /// With the TLS client certificate presented (SASL EXTERNAL, RFC 4513
    /// §5.2.3), where there's no user, password or Kerberos: a directory
    /// that doesn't take it is read without signing in, as it would be
    /// without the certificate.
    pub external: bool,
}

/// The entries taken to be people (and mailing lists) unless a directory
/// says otherwise: those of the person classes, and groups with an address.
const PEOPLE: &str = "(|(objectClass=person)(objectClass=group)(objectClass=groupOfNames)(objectClass=groupOfUniqueNames))";

/// What is read of each entry.
const ATTRIBUTES: &[&str] = &[
    "cn",
    "displayName",
    "givenName",
    "sn",
    "mail",
    "proxyAddresses",
    "telephoneNumber",
    "mobile",
    "homePhone",
    "o",
    "company",
    "title",
    "description",
    "postalAddress",
    "street",
    "l",
    "st",
    "postalCode",
    "c",
    "labeledURI",
    "wWWHomePage",
];
/// Their photos too, for people found by searching (a few at a time).
const PHOTOS: &[&str] = &["jpegPhoto", "thumbnailPhoto"];
/// The largest photo kept with a card.
const MAX_PHOTO: usize = 256 * 1024;
/// Of each entry read: the most attributes and values per attribute kept,
/// and the largest value (photos aside, nothing a card shows is longer).
const MAX_ATTRIBUTES: usize = 64;
const MAX_VALUES: usize = 32;
const MAX_VALUE: usize = 1024 * 1024;
/// Entries asked for in each page while reading people.
const PAGE: usize = 250;
/// How long the server may take on one search, in seconds; on one
/// made while a recipient is typed, which is no use once late.
const TIME_LIMIT: i64 = 60;
const SUGGEST_TIME_LIMIT: i64 = 5;

// Protocol operations (RFC 4511 §4), as their [APPLICATION n] tags.
const BIND_REQUEST: u8 = 0x60;
const BIND_RESPONSE: u8 = 0x61;
/// A bind's SaslCredentials (RFC 4511 §4.2), and the server's answer to
/// one (`serverSaslCreds`, §4.2.2).
const SASL_CREDENTIALS: u8 = 0xa3;
const SERVER_SASL_CREDS: u8 = 0x87;
const UNBIND_REQUEST: u8 = 0x42;
const SEARCH_REQUEST: u8 = 0x63;
const SEARCH_ENTRY: u8 = 0x64;
const SEARCH_DONE: u8 = 0x65;
const SEARCH_REFERENCE: u8 = 0x73;
const EXTENDED_REQUEST: u8 = 0x77;
const EXTENDED_RESPONSE: u8 = 0x78;
const CONTROLS: u8 = 0xa0;

const START_TLS: &str = "1.3.6.1.4.1.1466.20037";
const PAGED_RESULTS: &str = "1.2.840.113556.1.4.319";

// Result codes (RFC 4511 Appendix A) handled apart.
const SUCCESS: i64 = 0;
const AUTH_METHOD_NOT_SUPPORTED: i64 = 7;
const SASL_BIND_IN_PROGRESS: i64 = 14;
const TIME_LIMIT_EXCEEDED: i64 = 3;
const SIZE_LIMIT_EXCEEDED: i64 = 4;
const STRONGER_AUTH_REQUIRED: i64 = 8;
const REFERRAL: i64 = 10;
const ADMIN_LIMIT_EXCEEDED: i64 = 11;
const CONFIDENTIALITY_REQUIRED: i64 = 13;
const NO_SUCH_OBJECT: i64 = 32;
const INVALID_CREDENTIALS: i64 = 49;
const INSUFFICIENT_ACCESS: i64 = 50;
const BUSY: i64 = 51;
const UNAVAILABLE: i64 = 52;

fn malformed() -> anyhow::Error {
    anyhow::anyhow!(t!("sync-ldap-the-directory-sent-an-answer"))
}

/// Text a server sent, fit to show: no control characters or bidi
/// overrides (which could make it read as something else), not too long.
fn shown(text: &str) -> String {
    let clean: String = text
        .chars()
        .map(|c| {
            let bidi = matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
            if c.is_control() || bidi { ' ' } else { c }
        })
        .take(300)
        .collect();
    clean.trim().to_owned()
}

/// The result an operation ended with (LDAPResult).
#[derive(Debug)]
struct Outcome {
    code: i64,
    message: String,
    referrals: Vec<String>,
}

impl Outcome {
    fn read(r: &mut ber::Reader<'_>) -> Result<Self> {
        let code = r.expect(ber::ENUMERATED)?.integer()?;
        let _matched = r.expect(ber::OCTET_STRING)?;
        let message = r.expect(ber::OCTET_STRING)?.text();
        let mut referrals = Vec::new();
        if let Some(list) = r.optional(0xa3)? {
            let mut urls = list.children();
            while let Some(u) = urls.next()? {
                referrals.push(u.text());
            }
        }
        Ok(Self {
            code,
            message,
            referrals,
        })
    }
    /// Why the operation failed, put for people (`base` is what was
    /// searched).
    fn error(&self, base: &str) -> anyhow::Error {
        let message = shown(&self.message);
        match self.code {
            INVALID_CREDENTIALS => {
                anyhow::anyhow!(t!("sync-ldap-the-directory-didnt-accept-the-user"))
            }
            STRONGER_AUTH_REQUIRED | CONFIDENTIALITY_REQUIRED => {
                anyhow::anyhow!(t!("sync-ldap-the-directory-wants-a-stronger-sign"))
            }
            NO_SUCH_OBJECT => anyhow::anyhow!(t!(
                "sync-ldap-the-directory-has-no-entry",
                base = shown(base)
            )),
            INSUFFICIENT_ACCESS => {
                anyhow::anyhow!(t!("sync-ldap-the-directory-doesnt-let-this-user"))
            }
            REFERRAL => anyhow::anyhow!(t!(
                "sync-ldap-the-directory-sent-picacho-to-another",
                to = shown(self.referrals.first().map_or("", String::as_str))
            )),
            BUSY | UNAVAILABLE => super::retry::Unreachable(t!(
                "sync-ldap-the-directory-is-busy-or-unavailable",
                message = message
            ))
            .into(),
            code => anyhow::anyhow!(t!(
                "sync-ldap-the-directory-answered",
                code = code,
                message = message
            )),
        }
    }
}

/// One message received: its id, operation (tag and content) and controls.
struct Message {
    id: i64,
    op: u8,
    body: Vec<u8>,
    controls: Vec<(String, Vec<u8>)>,
}

impl Message {
    fn read(stream: &mut impl Read) -> Result<Self> {
        let raw = ber::read_message(stream)?;
        let mut r = ber::Reader::new(&raw);
        let id = r.expect(ber::INTEGER)?.integer()?;
        let op = r.next()?.ok_or_else(malformed)?;
        let mut controls = Vec::new();
        if let Some(list) = r.optional(CONTROLS)? {
            let mut each = list.children();
            while let Some(control) = each.next()? {
                ensure!(control.tag == ber::SEQUENCE, malformed());
                let mut c = control.children();
                let kind = c.expect(ber::OCTET_STRING)?.text();
                let _critical = c.optional(ber::BOOLEAN)?;
                let value = c
                    .optional(ber::OCTET_STRING)?
                    .map(|v| v.body.to_vec())
                    .unwrap_or_default();
                controls.push((kind, value));
            }
        }
        Ok(Self {
            id,
            op: op.tag,
            body: op.body.to_vec(),
            controls,
        })
    }
    /// The server is closing the connection (Notice of Disconnection,
    /// RFC 4511 §4.4.1), which is all an id of 0 can be.
    fn disconnection(&self) -> Option<anyhow::Error> {
        (self.id == 0).then(|| {
            let mut r = ber::Reader::new(&self.body);
            let why = Outcome::read(&mut r)
                .map(|o| shown(&o.message))
                .unwrap_or_default();
            anyhow::anyhow!(t!(
                "sync-ldap-the-directory-closed-the-connection",
                message = why
            ))
        })
    }
}

/// Writes an LDAPMessage holding `op` (already encoded) and `controls`.
fn send(stream: &mut impl Write, id: i64, op: &[u8], controls: &[u8]) -> Result<()> {
    let mut message = Vec::with_capacity(op.len() + controls.len() + 16);
    ber::constructed(&mut message, ber::SEQUENCE, |m| {
        ber::integer(m, ber::INTEGER, id);
        m.extend_from_slice(op);
        if !controls.is_empty() {
            ber::tlv(m, CONTROLS, controls);
        }
    });
    let sent = stream.write_all(&message).and_then(|()| stream.flush());
    // A bind's password is in it: not left in freed memory.
    message.zeroize();
    sent.map_err(Into::into)
}

/// The connection, before or after TLS.
enum Conn {
    Plain(super::wire::Wire),
    Tls(Box<native_tls::TlsStream<super::wire::Wire>>),
}

impl Read for Conn {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(s) => s.read(buf),
            Self::Tls(s) => s.read(buf),
        }
    }
}

impl Write for Conn {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(s) => s.write(buf),
            Self::Tls(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Plain(s) => s.flush(),
            Self::Tls(s) => s.flush(),
        }
    }
}

/// One entry found: its DN and attributes (descriptions as sent).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub dn: String,
    pub attributes: Vec<(String, Vec<Vec<u8>>)>,
}

impl Entry {
    fn read(body: &[u8]) -> Result<Self> {
        let mut r = ber::Reader::new(body);
        let dn = r.expect(ber::OCTET_STRING)?.text();
        let list = r.expect(ber::SEQUENCE)?;
        let mut attributes = Vec::new();
        let mut each = list.children();
        while let Some(attribute) = each.next()? {
            ensure!(attribute.tag == ber::SEQUENCE, malformed());
            let mut a = attribute.children();
            let kind = a.expect(ber::OCTET_STRING)?.text();
            let set = a.expect(ber::SET)?;
            if attributes.len() >= MAX_ATTRIBUTES {
                continue;
            }
            let mut values = Vec::new();
            let mut vals = set.children();
            while let Some(v) = vals.next()? {
                ensure!(v.tag == ber::OCTET_STRING, malformed());
                if values.len() < MAX_VALUES && v.body.len() <= MAX_VALUE {
                    values.push(v.body.to_vec());
                }
            }
            attributes.push((kind, values));
        }
        Ok(Self { dn, attributes })
    }
    /// The values of attribute `name`, whatever options it was sent with
    /// (`jpegPhoto;binary`), compared as LDAP compares names: ignoring case.
    pub fn values<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a [u8]> + 'a {
        self.attributes
            .iter()
            .filter(move |(kind, _)| {
                kind.split(';')
                    .next()
                    .is_some_and(|base| base.eq_ignore_ascii_case(name))
            })
            .flat_map(|(_, values)| values.iter().map(Vec::as_slice))
    }
    /// Attribute `name`'s values as text, trimmed, empty ones left out.
    fn texts<'a>(&'a self, name: &'a str) -> impl Iterator<Item = String> + 'a {
        self.values(name)
            .map(|v| String::from_utf8_lossy(v).trim().to_owned())
            .filter(|v| !v.is_empty())
    }
    fn text(&self, name: &str) -> Option<String> {
        self.texts(name).next()
    }
}

/// What a search asks for.
struct Query<'a> {
    base: &'a str,
    scope: Scope,
    filter: &'a [u8],
    attributes: &'a [&'a str],
    /// The most entries wanted.
    limit: usize,
    /// Entries per page (RFC 2696); 0 for no paging.
    page: usize,
    /// How long the server may take, in seconds.
    seconds: i64,
}

/// A signed-in connection to a directory.
pub struct Session {
    conn: Conn,
    next_id: i64,
    /// The server's name, as Kerberos names its service (`ldap@host`).
    host: String,
    /// The TLS channel's binding (`tls-server-end-point:` and the hash of
    /// the server's certificate, RFC 5929), for Kerberos; empty without TLS.
    binding: Vec<u8>,
}

impl Session {
    /// Connects to the directory at `target`, protected as it says.
    pub fn open(target: &Target, tls: &crate::sync::trust::Tls) -> Result<Self> {
        let mut wire = super::imap::tcp(super::proxy::Service::Ldap, &target.host, target.port)?;
        let name = target.host.trim_matches(['[', ']']);
        let upgrade = match target.security {
            Security::StartTls => super::trust::Upgrade::Ldap,
            Security::Plain | Security::Tls => super::trust::Upgrade::None,
        };
        let handshake = |wire| {
            tls.connect(name, target.port, upgrade, wire).map_err(|e| {
                anyhow::anyhow!(t!(
                    "sync-ldap-couldnt-connect-securely-to-the-directory",
                    error = e.to_string()
                ))
            })
        };
        let (conn, next_id) = match target.security {
            Security::Plain => (Conn::Plain(wire), 1),
            Security::Tls => (Conn::Tls(Box::new(handshake(wire)?)), 1),
            Security::StartTls => {
                let mut op = Vec::new();
                ber::constructed(&mut op, EXTENDED_REQUEST, |c| {
                    ber::tlv(c, 0x80, START_TLS.as_bytes());
                });
                send(&mut wire, 1, &op, &[])?;
                let reply = Message::read(&mut wire)?;
                if let Some(e) = reply.disconnection() {
                    return Err(e);
                }
                ensure!(reply.id == 1 && reply.op == EXTENDED_RESPONSE, malformed());
                let outcome = Outcome::read(&mut ber::Reader::new(&reply.body))?;
                ensure!(
                    outcome.code == SUCCESS,
                    t!(
                        "sync-ldap-the-directory-doesnt-offer-starttls",
                        message = shown(&outcome.message)
                    )
                );
                (Conn::Tls(Box::new(handshake(wire)?)), 2)
            }
        };
        let binding = match &conn {
            Conn::Tls(tls) => {
                let binding = super::sasl::binding(tls);
                match binding.end_point() {
                    [] => Vec::new(),
                    hash => [b"tls-server-end-point:".as_slice(), hash].concat(),
                }
            }
            Conn::Plain(_) => Vec::new(),
        };
        Ok(Self {
            conn,
            next_id,
            host: name.to_owned(),
            binding,
        })
    }

    /// Connects to the first of `targets` that answers (a directory's
    /// servers, as `discover` found them). Nothing is signed in yet, so
    /// trying the next after a failure gives nothing away.
    pub fn open_any(targets: &[Target], tls: &crate::sync::trust::Tls) -> Result<Self> {
        let mut last = None;
        for target in targets {
            match Self::open(target, tls) {
                Ok(session) => return Ok(session),
                Err(e) => last = Some(e),
            }
        }
        Err(last.unwrap_or_else(|| anyhow::anyhow!(t!("sync-ldap-no-directory-server-was-found"))))
    }

    /// The channel binding Kerberos would use (tests).
    #[cfg(test)]
    pub(crate) fn channel_binding(&self) -> &[u8] {
        &self.binding
    }

    /// Signs in as `login` says.
    pub fn sign_in(&mut self, login: &Login<'_>) -> Result<()> {
        if login.kerberos {
            self.bind_kerberos(None)
        } else if login.external && login.user.is_empty() && login.password.is_empty() {
            self.bind_external()
        } else {
            self.bind(login.user, login.password)
        }
    }

    /// Signs in with the TLS client certificate (SASL EXTERNAL, RFC 4513
    /// §5.2.3; RFC 4422 Appendix A): no authorization identity, so the
    /// server takes the one the certificate names. Only over TLS, where
    /// the certificate was presented. A directory that doesn't offer
    /// EXTERNAL (`authMethodNotSupported`) leaves the connection anonymous
    /// (RFC 4513 §5.1: a failed bind does), as it was asked to read without
    /// a user; any other refusal is an error.
    pub(crate) fn bind_external(&mut self) -> Result<()> {
        ensure!(
            matches!(self.conn, Conn::Tls(_)),
            t!("sync-ldap-a-client-certificate-needs-tls")
        );
        let mut op = Vec::with_capacity(32);
        ber::constructed(&mut op, BIND_REQUEST, |c| {
            ber::integer(c, ber::INTEGER, 3);
            ber::tlv(c, ber::OCTET_STRING, b"");
            ber::constructed(c, SASL_CREDENTIALS, |s| {
                ber::tlv(s, ber::OCTET_STRING, b"EXTERNAL");
            });
        });
        let id = self.send(&op, &[])?;
        let reply = self.receive(id)?;
        ensure!(reply.op == BIND_RESPONSE, malformed());
        let outcome = Outcome::read(&mut ber::Reader::new(&reply.body))?;
        match outcome.code {
            SUCCESS | AUTH_METHOD_NOT_SUPPORTED => Ok(()),
            _ => Err(outcome.error("")),
        }
    }

    /// Signs in with the system's Kerberos ticket (SASL GSSAPI, RFC 4752,
    /// as RFC 4513 §5.2 carries SASL): the service `ldap@host`, the ticket
    /// bound to the TLS channel, and mutual authentication, so the server
    /// must prove it is that service. No security layer: TLS protects the
    /// connection. `context` replaces the system's Kerberos in tests.
    pub(crate) fn bind_kerberos(
        &mut self,
        context: Option<Box<dyn super::gss::Context>>,
    ) -> Result<()> {
        let context = match context {
            Some(context) => context,
            None => {
                let target = format!("ldap@{}", self.host);
                if self.binding.is_empty() {
                    super::gss::start(&target)?
                } else {
                    super::gss::start_bound(&target, self.binding.clone())?
                }
            }
        };
        let mut exchange = super::sasl::Exchange::new(
            super::sasl::Mechanism::Gssapi,
            super::sasl::Credentials {
                user: String::new(),
                secret: String::new(),
                host: self.host.clone(),
                port: 0,
                binding: super::sasl::Binding::default(),
                service: "ldap",
            },
        )
        .with_context(context);
        let mut answer = exchange.step(&[])?;
        loop {
            let mut op = Vec::with_capacity(answer.len() + 32);
            ber::constructed(&mut op, BIND_REQUEST, |c| {
                ber::integer(c, ber::INTEGER, 3);
                ber::tlv(c, ber::OCTET_STRING, b"");
                ber::constructed(c, SASL_CREDENTIALS, |s| {
                    ber::tlv(s, ber::OCTET_STRING, b"GSSAPI");
                    ber::tlv(s, ber::OCTET_STRING, &answer);
                });
            });
            let id = self.send(&op, &[])?;
            let reply = self.receive(id)?;
            ensure!(reply.op == BIND_RESPONSE, malformed());
            let mut r = ber::Reader::new(&reply.body);
            let outcome = Outcome::read(&mut r)?;
            let creds = r.optional(SERVER_SASL_CREDS)?.map(|c| c.body.to_vec());
            match outcome.code {
                // Only once the server has proved itself (`finish`).
                SUCCESS => return exchange.finish(creds.as_deref()),
                SASL_BIND_IN_PROGRESS => answer = exchange.step(&creds.unwrap_or_default())?,
                _ => return Err(outcome.error("")),
            }
        }
    }

    fn send(&mut self, op: &[u8], controls: &[u8]) -> Result<i64> {
        let id = self.next_id;
        // Ids stay positive and within a 32-bit INTEGER (RFC 4511 §4.1.1).
        self.next_id = if id >= i64::from(i32::MAX) { 1 } else { id + 1 };
        send(&mut self.conn, id, op, controls)?;
        Ok(id)
    }

    /// The next message answering `id`.
    fn receive(&mut self, id: i64) -> Result<Message> {
        loop {
            let message = Message::read(&mut self.conn)?;
            if let Some(e) = message.disconnection() {
                return Err(e);
            }
            // Nothing else is outstanding; a stray answer is skipped.
            if message.id == id {
                return Ok(message);
            }
        }
    }

    /// Signs in as `dn` with `password` (a simple bind); with neither,
    /// stays anonymous.
    pub fn bind(&mut self, dn: &str, password: &str) -> Result<()> {
        if dn.is_empty() && password.is_empty() {
            return Ok(());
        }
        // A DN without a password is an "unauthenticated bind" (RFC 4513
        // §5.1.2), which many servers let through as anonymous: it would
        // look like a sign-in that worked.
        ensure!(
            !dn.is_empty() && !password.is_empty(),
            t!("sync-ldap-sign-in-with-both-a-user-and")
        );
        let mut op = Vec::with_capacity(dn.len() + password.len() + 16);
        ber::constructed(&mut op, BIND_REQUEST, |c| {
            ber::integer(c, ber::INTEGER, 3);
            ber::tlv(c, ber::OCTET_STRING, dn.as_bytes());
            ber::tlv(c, 0x80, password.as_bytes());
        });
        let sent = self.send(&op, &[]);
        op.zeroize();
        let id = sent?;
        let reply = self.receive(id)?;
        ensure!(reply.op == BIND_RESPONSE, malformed());
        let outcome = Outcome::read(&mut ber::Reader::new(&reply.body))?;
        if outcome.code != SUCCESS {
            return Err(outcome.error(""));
        }
        Ok(())
    }

    /// Searches as `q` asks, reading page after page where it pages.
    /// Returns the entries found and whether there were more than kept.
    fn search(&mut self, q: &Query<'_>) -> Result<(Vec<Entry>, bool)> {
        let mut found = Vec::new();
        let mut cookie: Vec<u8> = Vec::new();
        let size_limit = i64::try_from(q.limit).unwrap_or(i64::from(i32::MAX));
        let mut request = Vec::new();
        ber::constructed(&mut request, SEARCH_REQUEST, |c| {
            ber::tlv(c, ber::OCTET_STRING, q.base.as_bytes());
            ber::integer(c, ber::ENUMERATED, q.scope.code());
            // derefAliases: never; aliases may point outside the base.
            ber::integer(c, ber::ENUMERATED, 0);
            ber::integer(c, ber::INTEGER, size_limit.min(i64::from(i32::MAX)));
            ber::integer(c, ber::INTEGER, q.seconds);
            ber::boolean(c, ber::BOOLEAN, false);
            c.extend_from_slice(q.filter);
            ber::constructed(c, ber::SEQUENCE, |a| {
                for attribute in q.attributes {
                    ber::tlv(a, ber::OCTET_STRING, attribute.as_bytes());
                }
            });
        });
        // A server that keeps answering with a cookie but no entries would
        // otherwise be asked forever.
        let most_pages = match q.page {
            0 => 1,
            page => q.limit.div_ceil(page) + 4,
        };
        for _ in 0..most_pages {
            let mut controls = Vec::new();
            if q.page > 0 {
                ber::constructed(&mut controls, ber::SEQUENCE, |c| {
                    ber::tlv(c, ber::OCTET_STRING, PAGED_RESULTS.as_bytes());
                    // Not critical: a server without paging answers whole.
                    let mut value = Vec::new();
                    ber::constructed(&mut value, ber::SEQUENCE, |v| {
                        ber::integer(v, ber::INTEGER, q.page as i64);
                        ber::tlv(v, ber::OCTET_STRING, &cookie);
                    });
                    ber::tlv(c, ber::OCTET_STRING, &value);
                });
            }
            let id = self.send(&request, &controls)?;
            let done = loop {
                let message = self.receive(id)?;
                match message.op {
                    SEARCH_ENTRY => {
                        if found.len() < q.limit {
                            found.push(Entry::read(&message.body)?);
                        }
                    }
                    // Not followed (see the module comment).
                    SEARCH_REFERENCE => {}
                    SEARCH_DONE => break message,
                    _ => bail!(malformed()),
                }
            };
            let outcome = Outcome::read(&mut ber::Reader::new(&done.body))?;
            match outcome.code {
                SUCCESS => {}
                // Limits the server or this search set: what came is kept.
                SIZE_LIMIT_EXCEEDED | TIME_LIMIT_EXCEEDED | ADMIN_LIMIT_EXCEEDED => {
                    return Ok((found, true));
                }
                _ => return Err(outcome.error(q.base)),
            }
            cookie = done
                .controls
                .iter()
                .find(|(kind, _)| kind == PAGED_RESULTS)
                .map(|(_, value)| paged_cookie(value))
                .transpose()?
                .unwrap_or_default();
            if cookie.is_empty() {
                return Ok((found, false));
            }
            if found.len() >= q.limit {
                return Ok((found, true));
            }
        }
        Ok((found, true))
    }

    /// The base DN the server names for searching: Active Directory's
    /// default naming context, or the first of its naming contexts.
    fn naming_context(&mut self) -> Result<Option<String>> {
        let filter = filter::encode("(objectClass=*)")?;
        let (entries, _) = self.search(&Query {
            base: "",
            scope: Scope::Base,
            filter: &filter,
            attributes: &["defaultNamingContext", "namingContexts"],
            limit: 1,
            page: 0,
            seconds: TIME_LIMIT,
        })?;
        let Some(root) = entries.first() else {
            return Ok(None);
        };
        Ok(root
            .text("defaultNamingContext")
            .or_else(|| root.text("namingContexts")))
    }

    /// Whether entry `base` is there (and readable): fails saying why if not.
    fn check_base(&mut self, base: &str) -> Result<()> {
        let filter = filter::encode("(objectClass=*)")?;
        self.search(&Query {
            base,
            scope: Scope::Base,
            filter: &filter,
            // "1.1": no attributes (RFC 4511 §4.5.1.8).
            attributes: &["1.1"],
            limit: 1,
            page: 0,
            seconds: TIME_LIMIT,
        })?;
        Ok(())
    }

    /// Says goodbye; the connection closes as the session is dropped.
    pub fn close(mut self) {
        let _ = self.send(&[UNBIND_REQUEST, 0], &[]);
    }
}

/// The cookie in a paged results control's value.
fn paged_cookie(value: &[u8]) -> Result<Vec<u8>> {
    let mut r = ber::Reader::new(value);
    let seq = r.expect(ber::SEQUENCE)?;
    let mut s = seq.children();
    let _estimate = s.expect(ber::INTEGER)?;
    Ok(s.expect(ber::OCTET_STRING)?.body.to_vec())
}

/// The filter that finds people in `dir`, with `more` (already a filter,
/// or empty) as well.
fn people_filter(dir: &Directory, more: &str) -> String {
    let kinds = if dir.filter.trim().is_empty() {
        PEOPLE.to_owned()
    } else {
        let f = dir.filter.trim();
        if f.starts_with('(') {
            f.to_owned()
        } else {
            format!("({f})")
        }
    };
    format!("(&(mail=*){kinds}{more})")
}

/// The filter matching people by what was typed: each word the start of a
/// name, user name or address (or, in Active Directory, its ambiguous name
/// resolution), every word matching.
fn typed_filter(text: &str) -> Option<String> {
    let words: Vec<String> = text
        .split_whitespace()
        .take(6)
        .map(|w| filter::escape(&w.chars().take(64).collect::<String>()))
        .collect();
    if words.is_empty() {
        return None;
    }
    Some(
        words
            .iter()
            .map(|w| {
                format!(
                    "(|(cn={w}*)(displayName={w}*)(givenName={w}*)(sn={w}*)(mail={w}*)(uid={w}*)(sAMAccountName={w}*)(anr={w}))"
                )
            })
            .collect(),
    )
}

/// The domain a DN names by its `dc=` parts (RFC 2247):
/// `ou=People,dc=corp,dc=example` is `corp.example`.
fn dn_domain(dn: &str) -> Option<String> {
    let parts: Vec<String> = dn
        .split(',')
        .map(str::trim)
        .filter_map(|rdn| {
            let (kind, value) = rdn.split_once('=')?;
            kind.trim()
                .eq_ignore_ascii_case("dc")
                .then(|| value.trim().to_ascii_lowercase())
        })
        .collect();
    let domain = parts.join(".");
    valid_domain(&domain).then_some(domain)
}

/// Whether `d` reads as a DNS name with at least one dot.
fn valid_domain(d: &str) -> bool {
    d.contains('.')
        && d.len() <= 253
        && d.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// Whether `host` is `domain` or a name under it.
fn in_domain(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

/// The servers to try for `target`: itself where it names a host; else
/// found in DNS (see the module comment) with `srv` looking up SRV
/// records, by the domain of its base DN or of the sign-in name `user`
/// (`ana@corp.example`). Without SRV records, the domain's own name, which
/// in Active Directory finds its domain controllers.
pub fn discover(
    target: &Target,
    user: &str,
    srv: impl Fn(&str) -> Result<Vec<(String, u16)>>,
) -> Result<Vec<Target>> {
    if !target.host.is_empty() {
        return Ok(vec![target.clone()]);
    }
    let domain = dn_domain(&target.base)
        .or_else(|| {
            let (_, d) = user.rsplit_once('@')?;
            let d = d.trim().trim_end_matches('.').to_ascii_lowercase();
            valid_domain(&d).then_some(d)
        })
        .with_context(|| t!("sync-ldap-name-the-directorys-server-or-its"))?;
    let mut targets: Vec<Target> = Vec::new();
    // A lookup that fails is as good as none: the domain's name is tried.
    for (host, port) in srv(&format!("_ldap._tcp.{domain}")).unwrap_or_default() {
        if !in_domain(&host, &domain) || targets.iter().any(|t| t.host == host) {
            continue;
        }
        targets.push(Target {
            host,
            // `_ldap` records name the plain port; LDAPS is on 636.
            port: if target.security == Security::Tls {
                636
            } else {
                port
            },
            ..target.clone()
        });
        if targets.len() == 8 {
            break;
        }
    }
    if targets.is_empty() {
        targets.push(Target {
            host: domain,
            ..target.clone()
        });
    }
    Ok(targets)
}

/// The servers for the directory at `url`, signing in as `login`.
fn servers(url: &str, login: &Login<'_>) -> Result<Vec<Target>> {
    let target = url::parse(url)?;
    discover(&target, login.user, super::auth::srv)
}

/// Signs in to the directory at `url` and returns its settings: the base
/// DN the URL names or the server's own, checked to be there.
pub fn connect(url: &str, login: &Login<'_>, tls: &crate::sync::trust::Tls) -> Result<Directory> {
    let target = url::parse(url)?;
    let dir = Directory {
        base: target.base.clone(),
        scope: target.scope.unwrap_or_default(),
        filter: target.filter.trim().to_owned(),
        kerberos: login.kerberos,
        ..Default::default()
    };
    // A filter that doesn't read is refused now rather than at each search.
    filter::encode(&people_filter(&dir, ""))?;
    let mut session = Session::open_any(&servers(url, login)?, tls)?;
    session.sign_in(login)?;
    let base = if dir.base.trim().is_empty() {
        session
            .naming_context()?
            .filter(|b| !b.is_empty())
            .with_context(|| t!("sync-ldap-the-directory-didnt-say-where-its"))?
    } else {
        dir.base.trim().to_owned()
    };
    session.check_base(&base)?;
    session.close();
    Ok(Directory { base, ..dir })
}

/// Opens, signs in, runs `work`, says goodbye.
fn with_session<T>(
    url: &str,
    login: &Login<'_>,
    tls: &crate::sync::trust::Tls,
    work: impl FnOnce(&mut Session) -> Result<T>,
) -> Result<T> {
    let mut session = Session::open_any(&servers(url, login)?, tls)?;
    session.sign_in(login)?;
    let result = work(&mut session)?;
    session.close();
    Ok(result)
}

/// The people kept for offline use: up to `dir.offline` of them, without
/// photos. Also returns whether the directory had more.
pub fn people(
    url: &str,
    dir: &Directory,
    login: &Login<'_>,
    tls: &crate::sync::trust::Tls,
) -> Result<(Vec<Card>, bool)> {
    let limit = dir.offline.min(MAX_OFFLINE) as usize;
    if limit == 0 {
        return Ok((Vec::new(), true));
    }
    let filter = filter::encode(&people_filter(dir, ""))?;
    let (entries, more) = with_session(url, login, tls, |s| {
        s.search(&Query {
            base: &dir.base,
            scope: dir.scope,
            filter: &filter,
            attributes: ATTRIBUTES,
            limit,
            page: PAGE.min(limit),
            seconds: TIME_LIMIT,
        })
    })?;
    Ok((cards(&entries, false), more))
}

/// The people whose names, user names or addresses start with the words
/// of `text`, at most `most` (and `MAX_SEARCH`), with their photos.
pub fn search(
    url: &str,
    dir: &Directory,
    login: &Login<'_>,
    tls: &crate::sync::trust::Tls,
    text: &str,
    most: usize,
) -> Result<Vec<Card>> {
    find(url, dir, login, tls, text, most, true)
}

/// As `search`, without photos and with a shorter time limit, for
/// suggestions as recipients are typed.
pub fn suggest(
    url: &str,
    dir: &Directory,
    login: &Login<'_>,
    tls: &crate::sync::trust::Tls,
    text: &str,
    most: usize,
) -> Result<Vec<Card>> {
    find(url, dir, login, tls, text, most, false)
}

fn find(
    url: &str,
    dir: &Directory,
    login: &Login<'_>,
    tls: &crate::sync::trust::Tls,
    text: &str,
    most: usize,
    photos: bool,
) -> Result<Vec<Card>> {
    let typed =
        typed_filter(text).with_context(|| t!("sync-ldap-type-part-of-a-name-or-address"))?;
    let filter = filter::encode(&people_filter(dir, &typed))?;
    let attributes: Vec<&str> = if photos {
        ATTRIBUTES.iter().chain(PHOTOS).copied().collect()
    } else {
        ATTRIBUTES.to_vec()
    };
    let (entries, _) = with_session(url, login, tls, |s| {
        s.search(&Query {
            base: &dir.base,
            scope: dir.scope,
            filter: &filter,
            attributes: &attributes,
            limit: most.clamp(1, MAX_SEARCH),
            page: 0,
            seconds: if photos {
                TIME_LIMIT
            } else {
                SUGGEST_TIME_LIMIT
            },
        })
    })?;
    Ok(cards(&entries, photos))
}

/// Entries as cards, each person once (by DN).
fn cards(entries: &[Entry], photos: bool) -> Vec<Card> {
    let mut seen = std::collections::HashSet::new();
    entries
        .iter()
        .filter_map(|e| card(e, photos))
        .filter(|c| seen.insert(c.uid.clone()))
        .collect()
}

/// Whether `email` reads as one address: something before and after a
/// single `@`, nothing that would make it several or none.
fn plausible_email(email: &str) -> bool {
    let Some((local, domain)) = email.rsplit_once('@') else {
        return false;
    };
    (3..=254).contains(&email.len())
        && !local.is_empty()
        && !domain.is_empty()
        && !local.contains('@')
        && !email
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "<>,;:\"()[]\\".contains(c))
}

/// A postal address value (RFC 4517 §3.3.28: lines split at `$`, with
/// `\24` and `\5C` for `$` and `\`) on one line.
fn postal(value: &str) -> String {
    value
        .split('$')
        .map(|line| {
            line.replace("\\24", "$")
                .replace("\\5C", "\\")
                .replace("\\5c", "\\")
                .trim()
                .to_owned()
        })
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// A photo as a `data:` URI, where it's an image of a kind shown.
fn photo_uri(bytes: &[u8]) -> Option<String> {
    use base64::Engine as _;
    if bytes.is_empty() || bytes.len() > MAX_PHOTO {
        return None;
    }
    let mime = if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        "image/jpeg"
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if bytes.starts_with(b"GIF8") {
        "image/gif"
    } else {
        return None;
    };
    Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// A stable UID for the entry at `dn`, whatever case it's written in.
fn uid_of(dn: &str) -> String {
    use sha2::Digest as _;
    let digest = sha2::Sha256::digest(dn.trim().to_lowercase().as_bytes());
    let hex: String = digest[..16].iter().map(|b| format!("{b:02x}")).collect();
    format!("ldap-{hex}")
}

fn clip(text: String, most: usize) -> String {
    if text.chars().count() <= most {
        text
    } else {
        text.chars().take(most).collect()
    }
}

/// An entry as a card: its name, addresses, numbers, organization, title,
/// postal addresses, web pages and (with `photos`) photo. `None` for one
/// with no address or number.
pub fn card(e: &Entry, photos: bool) -> Option<Card> {
    let mut emails: Vec<String> = Vec::new();
    // Active Directory's primary address is `SMTP:`, others `smtp:`.
    let mut proxies: Vec<(bool, String)> = e
        .texts("proxyAddresses")
        .filter_map(|p| {
            let (kind, address) = p.split_once(':')?;
            kind.eq_ignore_ascii_case("smtp")
                .then(|| (kind == "SMTP", address.trim().to_owned()))
        })
        .collect();
    proxies.sort_by_key(|(primary, _)| !primary);
    for email in e.texts("mail").chain(proxies.into_iter().map(|(_, a)| a)) {
        if emails.len() < 10
            && plausible_email(&email)
            && !emails
                .iter()
                .any(|known| known.eq_ignore_ascii_case(&email))
        {
            emails.push(email);
        }
    }
    let mut phones: Vec<String> = Vec::new();
    for phone in ["telephoneNumber", "mobile", "homePhone"]
        .iter()
        .flat_map(|a| e.texts(a))
    {
        if phones.len() < 10 && phone.len() <= 64 && !phones.contains(&phone) {
            phones.push(phone);
        }
    }
    if emails.is_empty() && phones.is_empty() {
        return None;
    }
    let name = e
        .text("displayName")
        .or_else(|| e.text("cn"))
        .or_else(|| {
            let full = [e.text("givenName"), e.text("sn")]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");
            (!full.is_empty()).then_some(full)
        })
        .unwrap_or_default();
    let mut addresses: Vec<String> = e
        .texts("postalAddress")
        .map(|a| postal(&a))
        .filter(|a| !a.is_empty())
        .take(5)
        .map(|a| clip(a, 512))
        .collect();
    if addresses.is_empty() {
        let city = [e.text("st"), e.text("postalCode")]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        let parts: Vec<String> = [e.text("street"), e.text("l"), Some(city), e.text("c")]
            .into_iter()
            .flatten()
            .filter(|p| !p.is_empty())
            .collect();
        if !parts.is_empty() {
            addresses.push(clip(parts.join(", "), 512));
        }
    }
    let mut urls: Vec<String> = Vec::new();
    // labeledURI: the URI, then a space and its label (RFC 2079).
    for u in e
        .texts("labeledURI")
        .filter_map(|u| u.split_whitespace().next().map(str::to_owned))
        .chain(e.texts("wWWHomePage"))
    {
        let web = ["http://", "https://"].iter().any(|s| {
            u.get(..s.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(s))
        });
        if web && u.len() <= 2048 && urls.len() < 5 && !urls.contains(&u) {
            urls.push(u);
        }
    }
    let photo = if photos {
        PHOTOS
            .iter()
            .flat_map(|a| e.values(a))
            .find_map(photo_uri)
            .unwrap_or_default()
    } else {
        String::new()
    };
    Some(Card {
        uid: uid_of(&e.dn),
        href: format!("ldap:{}", e.dn),
        name: clip(name, 256),
        emails,
        phones,
        org: clip(
            e.text("company")
                .or_else(|| e.text("o"))
                .unwrap_or_default(),
            256,
        ),
        title: clip(e.text("title").unwrap_or_default(), 256),
        note: clip(e.text("description").unwrap_or_default(), 4096),
        addresses,
        urls,
        photo,
        ..Default::default()
    })
}

#[cfg(test)]
pub(crate) mod tests;
