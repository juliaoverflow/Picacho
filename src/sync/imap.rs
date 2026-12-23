//! Verified IMAP connections, stable identities, and remote folder resolution.
pub(crate) use super::imap_session::{Fetch, IdleOutcome, ImapError, ImapResult, ImapSession};
use super::{
    sasl::{self, Mechanism},
    stream::ImapStream,
    wire::Wire,
};
use crate::manage::model::*;
use anyhow::{Context, Result, bail, ensure};
use imap_codec::imap_types::response::Response;
use std::{borrow::Cow, time::Duration};
/// A mail server's connection (`service` on `host`:`port`), through the
/// proxy Settings → Network names for it (for the work on this thread:
/// `proxy::Route`), under the bounded `Wire`.
pub(crate) fn tcp(service: super::proxy::Service, host: &str, port: u16) -> Result<Wire> {
    tcp_for(&super::proxy::Route::ambient(), service, host, port)
}
/// `tcp` for `route`'s work.
pub(crate) fn tcp_for(
    route: &super::proxy::Route,
    service: super::proxy::Service,
    host: &str,
    port: u16,
) -> Result<Wire> {
    let s = super::proxy::connect_for(route, service, host, port, super::proxy::Patience::MAIL)
        .map_err(super::proxy::ConnectError::into_anyhow)?;
    s.set_read_timeout(Some(Duration::from_secs(30)))?;
    s.set_write_timeout(Some(Duration::from_secs(30)))?;
    Ok(Wire::new(s))
}
pub(crate) fn imap_login(
    a: &Account,
    s: &Secret,
    tls: &native_tls::TlsConnector,
) -> Result<ImapSession> {
    imap_login_interruptible(a, s, tls).map(|(session, ..)| session)
}
/// Signs in, also returning a copy of what the server sends when asked
/// (see `Tap`), for response codes in a tagged OK (COPYUID, APPENDUID).
pub(crate) fn imap_login_tapped(
    a: &Account,
    s: &Secret,
    tls: &native_tls::TlsConnector,
) -> Result<(ImapSession, super::stream::Tap)> {
    imap_login_interruptible(a, s, tls).map(|(session, _, tap)| (session, tap))
}
/// What each response code `name` (uppercase) in `text` carries: `7 11` of
/// `[APPENDUID 7 11]`. Codes are case-insensitive (RFC 9051 §9).
fn code_data<'a>(text: &'a str, name: &str) -> impl Iterator<Item = &'a str> {
    let open = format!("[{name} ");
    // ASCII case alone: every byte keeps its place.
    let upper = text.to_ascii_uppercase();
    let starts: Vec<usize> = upper
        .match_indices(&open)
        .map(|(at, _)| at + open.len())
        .collect();
    starts.into_iter().filter_map(move |start| {
        let rest = &text[start..];
        rest.find(']').map(|end| &rest[..end])
    })
}
/// The new UIDs a server gave copied or moved messages (UIDPLUS's
/// `[COPYUID validity from to]`): the target's UIDVALIDITY, and each
/// source UID with its new one.
pub(crate) fn copy_uids(heard: &[u8]) -> Option<(u32, Vec<(u32, u32)>)> {
    let text = String::from_utf8_lossy(heard);
    let mut words = code_data(&text, "COPYUID").next()?.split_ascii_whitespace();
    let validity = words.next()?.parse().ok()?;
    let from = uid_set_list(words.next()?)?;
    let to = uid_set_list(words.next()?)?;
    (from.len() == to.len()).then(|| (validity, from.into_iter().zip(to).collect()))
}
/// The UID a server gave an appended message (`[APPENDUID validity uid]`).
pub(crate) fn append_uid(heard: &[u8]) -> Option<(u32, u32)> {
    let text = String::from_utf8_lossy(heard);
    let mut words = code_data(&text, "APPENDUID")
        .next()?
        .split_ascii_whitespace();
    let validity = words.next()?.parse().ok()?;
    let uid = words.next()?;
    // One message appended: one UID (`append_uids` reads several).
    uid.parse().ok().map(|uid| (validity, uid))
}
/// The UIDs a server gave messages appended together (MULTIAPPEND's
/// `[APPENDUID validity 4:6]`), in order.
pub(crate) fn append_uids(heard: &[u8]) -> Option<(u32, Vec<u32>)> {
    let text = String::from_utf8_lossy(heard);
    let mut words = code_data(&text, "APPENDUID")
        .last()?
        .split_ascii_whitespace();
    let validity = words.next()?.parse().ok()?;
    Some((validity, uid_set_list(words.next()?)?))
}
/// A UID set ("4,7:9") in order, as COPYUID pairs them: a range counts
/// from its first number to its second, either way.
fn uid_set_list(set: &str) -> Option<Vec<u32>> {
    // At most this many in all, not only in each range: a short reply of
    // ranges repeated ("1:100000,1:100000,…") asked for gigabytes.
    const MOST: u64 = 1_000_000;
    let mut out = Vec::new();
    for part in set.split(',') {
        match part.split_once(':') {
            Some((a, b)) => {
                let (a, b): (u32, u32) = (a.parse().ok()?, b.parse().ok()?);
                if out.len() as u64 + u64::from(b.abs_diff(a)) >= MOST {
                    return None;
                }
                if a <= b {
                    out.extend(a..=b);
                } else {
                    out.extend((b..=a).rev());
                }
            }
            None => out.push(part.parse().ok()?),
        }
    }
    Some(out)
}
/// Signs in, also returning a handle that ends a wait in IDLE from another
/// thread (`ImapSession::sign_off` then says goodbye), and one that copies
/// what the server sends (to see what woke an IDLE).
pub(crate) fn imap_login_interruptible(
    a: &Account,
    s: &Secret,
    tls: &native_tls::TlsConnector,
) -> Result<(ImapSession, super::wire::Interrupter, super::stream::Tap)> {
    sasl::signing_in(|| imap_login_once(a, s, tls))
}
fn imap_login_once(
    a: &Account,
    s: &Secret,
    tls: &native_tls::TlsConnector,
) -> Result<(ImapSession, super::wire::Interrupter, super::stream::Tap)> {
    // The account's network (its own settings, if any), for the connection
    // and everything signing in asks for (Kerberos).
    let _route = super::proxy::scope(&a.id);
    let mut socket = tcp(
        super::proxy::Service::Imap,
        &a.incoming_host,
        a.incoming_port,
    )?;
    if a.incoming_starttls {
        // The plaintext upgrade, on the bounded wire as everything after.
        starttls(&mut socket)?;
    }
    let upgrade = if a.incoming_starttls {
        super::trust::Upgrade::Imap
    } else {
        super::trust::Upgrade::None
    };
    // The account's client certificate, where it has one.
    let certificate = super::client_tls::of(&a.id, !a.client_certificate.is_empty())?;
    let secured = super::trust::connect_as(
        tls,
        certificate.as_deref(),
        &a.incoming_host,
        a.incoming_port,
        upgrade,
        socket,
    );
    let secured = secured.map_err(|e| {
        let message = t!("sync-imap-imap-tls-handshake-failed", error = e.to_string());
        e.into_anyhow(message)
    })?;
    let mut stream = ImapStream::new(secured, &a.incoming_host, a.incoming_port);
    let compressing = stream.compression_switch();
    let interrupter = stream.interrupter()?;
    let tap = stream.tap();
    // What the server offers for signing in, read before the session
    // starts. IMAP sends no second greeting after STARTTLS (and `starttls`
    // refuses PREAUTH).
    let hello = pre_auth_capabilities(&mut stream, !a.incoming_starttls, &a.id)?;
    let (caps, greeting) = (hello.caps, hello.greeting);
    let binding = stream.binding();
    let mut session = ImapSession::new(stream);
    session.alerts_for(&a.id);
    // RFC 9051 §7.1.4: signed in already by other means (often the TLS
    // client certificate). Nothing is sent: no password, no token.
    if hello.preauth {
        let heard = Heard {
            host: &a.incoming_host,
            port: a.incoming_port,
            before_login: &caps,
            greeting: greeting.as_deref(),
        };
        prepare(&mut session, &compressing, &heard)?;
        return Ok((session, interrupter, tap));
    }
    let offered = auth_mechanisms(&caps);
    let initial_response = initial_response_allowed(&caps);
    let credentials = |user: &str, secret: &str| sasl::Credentials {
        user: user.to_owned(),
        secret: secret.to_owned(),
        host: a.incoming_host.clone(),
        port: a.incoming_port,
        binding: binding.clone(),
        service: "imap",
    };
    // The identity acted as (a shared mailbox), where the account sets
    // one: only mechanisms that carry it are used.
    let authzid = a.authzid();
    let acting = !authzid.is_empty();
    let cant_act = || {
        anyhow::anyhow!(t!(
            "sync-sasl-no-sign-in-can-act-as",
            host = a.incoming_host.as_str(),
            name = authzid
        ))
    };
    // What the server answers signing in, for a referral elsewhere (RFC
    // 2221 `[REFERRAL imap://…]`).
    tap.start();
    let signed_in = if certificate.is_some()
        && Mechanism::choose(&[Mechanism::External], offered.iter().map(String::as_str)).is_some()
    {
        // The client certificate signs in (RFC 4422 Appendix A), as
        // itself (or the identity acted as), and no password.
        authenticate(
            &mut session,
            Mechanism::External,
            credentials("", ""),
            authzid,
            initial_response,
        )
    } else if a.kerberos {
        // Kerberos only: never a password, and never another mechanism.
        // Bound to the TLS channel (GS2-KRB5-PLUS) where there is one, as
        // SMTP and ManageSieve do.
        match Mechanism::choose_bound(
            &Mechanism::acting_order(&sasl::KERBEROS_ORDER, acting),
            offered.iter().map(String::as_str),
            !binding.is_empty(),
        ) {
            Some(mechanism) => authenticate(
                &mut session,
                mechanism,
                credentials(a.login(), ""),
                authzid,
                initial_response,
            ),
            None => {
                session.sign_off();
                bail!(t!(
                    "sync-imap-doesnt-offer-kerberos-sign-in-auth",
                    host = a.incoming_host
                ))
            }
        }
    } else if a.oauth {
        // XOAUTH2 when the server lists neither: Gmail and Outlook take it.
        // Acting as another identity needs OAUTHBEARER, which carries it.
        let mechanism = match Mechanism::choose(
            &Mechanism::acting_order(&sasl::TOKEN_ORDER, acting),
            offered.iter().map(String::as_str),
        ) {
            Some(mechanism) => mechanism,
            None if acting => {
                session.sign_off();
                return Err(cant_act());
            }
            None => Mechanism::XOAuth2,
        };
        // An organization's servers may know people by a user name.
        let user = if a.sso.is_some() { a.login() } else { &a.email };
        authenticate(
            &mut session,
            mechanism,
            credentials(user, &s.access_token),
            authzid,
            initial_response,
        )
    } else {
        match password_sign_in(a.login(), &caps, !binding.is_empty(), acting) {
            Some(PasswordSignIn::Login) => session
                .login(a.login(), &s.password)
                .map_err(anyhow::Error::new),
            Some(PasswordSignIn::Sasl(mechanism)) => authenticate(
                &mut session,
                mechanism,
                credentials(a.login(), &s.password),
                authzid,
                initial_response,
            ),
            None => {
                session.sign_off();
                if acting {
                    return Err(cant_act());
                }
                bail!(t!(
                    "sync-imap-offers-no-sign-in-method-picacho",
                    host = a.incoming_host
                ))
            }
        }
    };
    let heard = tap.take().unwrap_or_default();
    if signed_in.is_err() {
        session.sign_off();
    }
    // RFC 2221: the account is on another server. Followed, once, within
    // the same domain (the password goes along); elsewhere, said.
    if signed_in.is_err()
        && let Some(to) = super::imap_extra::referral(&String::from_utf8_lossy(&heard))
    {
        let host = to.host_str().unwrap_or_default().to_owned();
        if super::imap_extra::may_follow(&a.incoming_host, &to)
            && !host.eq_ignore_ascii_case(&a.incoming_host)
        {
            let mut there = a.clone();
            there.incoming_host = host;
            if let Some(port) = to.port() {
                there.incoming_port = port;
            }
            return imap_login_interruptible(&there, s, tls);
        }
        bail!(t!("sync-imap-this-accounts-mail-is-on", host = host));
    }
    signed_in.map_err(|e| {
        let rejected = e
            .downcast_ref::<ImapError>()
            .is_some_and(|e| matches!(e, ImapError::No(_) | ImapError::Bad(_)));
        let error = e.context(t!("sync-imap-imap-authentication-failed"));
        if rejected {
            error.context(crate::manage::status::AccessFailure::Authentication)
        } else {
            error
        }
    })?;
    let heard = Heard {
        host: &a.incoming_host,
        port: a.incoming_port,
        before_login: &caps,
        greeting: greeting.as_deref(),
    };
    prepare(&mut session, &compressing, &heard)?;
    Ok((session, interrupter, tap))
}
/// What the app tells servers that ask who is connecting (ID, RFC 2971).
const CLIENT_ID: &str = concat!(
    "ID (\"name\" \"Picacho\" \"version\" \"",
    env!("CARGO_PKG_VERSION"),
    "\" \"vendor\" \"Pinal\")"
);
/// What the server said before signing in, for Settings → Developer → Sync Diagnostics.
struct Heard<'a> {
    host: &'a str,
    port: u16,
    /// Its capabilities before signing in (uppercase).
    before_login: &'a [String],
    /// Its greeting's text, past `* OK` and any capability list.
    greeting: Option<&'a str>,
}
/// After signing in: says who is connecting where the server asks (ID),
/// and compresses the session where it can (COMPRESS=DEFLATE). Neither is
/// required; a server that refuses one is used without it. What it can do
/// once signed in is noted for Settings → Developer → Sync Diagnostics (`health`), with the
/// SASL mechanisms it offered before.
fn prepare(
    session: &mut ImapSession,
    compressing: &std::sync::atomic::AtomicBool,
    heard: &Heard<'_>,
) -> Result<()> {
    let caps = session.capabilities()?;
    let (id, deflate) = (caps.has_str("ID"), caps.has_str("COMPRESS=DEFLATE"));
    let (language, comparator) = (caps.has_str("LANGUAGE"), caps.has_str("I18NLEVEL=2"));
    // Only while Settings → Developer → Sync Diagnostics records.
    let listed: Option<Vec<String>> =
        super::health::enabled().then(|| caps.iter().map(str::to_owned).collect());
    if let Some(listed) = listed {
        note_imap(heard, &listed);
    }
    if id {
        optional(session.run_command_and_check_ok(CLIENT_ID))?;
    }
    speak_the_language(session, language, comparator)?;
    if deflate && optional(session.run_command_and_check_ok("COMPRESS DEFLATE"))? {
        // Both directions are compressed from the next byte on.
        compressing.store(true, std::sync::atomic::Ordering::Release);
    }
    Ok(())
}
/// RFC 5255: the server's alerts and refusals, which Picacho shows as
/// they come, in the interface's language where it has it (`language`),
/// and searches comparing text as Unicode, without case (`comparator`,
/// §4.7).
pub(crate) fn speak_the_language(
    session: &mut ImapSession,
    language: bool,
    comparator: bool,
) -> Result<()> {
    if language {
        super::imap_extra::set_language(session, crate::i18n::language())?;
    }
    if comparator {
        super::imap_extra::use_unicode_comparator(session)?;
    }
    Ok(())
}
/// Notes what an IMAP server says it can do once signed in (`listed`),
/// with what it said before (`heard`), for Settings → Developer → Sync Diagnostics.
fn note_imap(heard: &Heard<'_>, listed: &[String]) {
    let mut server = super::health::Server::new(
        super::health::Protocol::Imap,
        heard.host,
        heard.port,
        listed,
        auth_mechanisms(heard.before_login),
    );
    if let Some(greeting) = heard.greeting {
        server = server.detail("greeting", greeting);
    }
    // What it listed only before signing in (STARTTLS, LOGINDISABLED…).
    let only_before: Vec<&str> = heard
        .before_login
        .iter()
        .filter(|c| !c.starts_with("AUTH=") && !listed.iter().any(|l| l.eq_ignore_ascii_case(c)))
        .map(String::as_str)
        .collect();
    if !only_before.is_empty() {
        server = server.detail("before sign-in", only_before.join(" "));
    }
    super::health::note_server(server);
}
/// What the server answers `command`, `None` where it refuses.
pub(super) fn optional_reply(session: &mut ImapSession, command: &str) -> Result<Option<Vec<u8>>> {
    let mut reply = Vec::new();
    let answered = optional(
        session
            .run_command_and_read_response(command)
            .map(|data| reply = data),
    )?;
    Ok(answered.then_some(reply))
}
/// An optional command's result: whether the server accepted it. A refusal
/// is no error; a broken connection is.
pub(crate) fn optional(result: ImapResult<()>) -> Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(ImapError::No(_) | ImapError::Bad(_)) => Ok(false),
        Err(e) => Err(e.into()),
    }
}
/// A SASL exchange as the session drives it: each challenge in, each
/// answer out. A failed step cancels the exchange; its own error is kept
/// to say why.
struct Sasl {
    exchange: std::cell::RefCell<sasl::Exchange>,
    failed: std::cell::RefCell<Option<anyhow::Error>>,
}
impl Sasl {
    fn process(&self, challenge: &[u8]) -> Option<Vec<u8>> {
        match self.exchange.borrow_mut().step(challenge) {
            Ok(answer) => Some(answer),
            Err(e) => {
                *self.failed.borrow_mut() = Some(e);
                None
            }
        }
    }
}
/// How a password account signs in, of what a server offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PasswordSignIn {
    Sasl(Mechanism),
    /// IMAP's own LOGIN command.
    Login,
}
/// How an account signing in as `login` with a password does, of what
/// a server listing `caps` (uppercase) offers; `bound` where the TLS
/// channel's binding is known (for the -PLUS forms). ANONYMOUS (RFC 4505)
/// for the user `anonymous` where offered; then SCRAM; then PLAIN, which
/// RFC 9051 §6.2.3 prefers to the LOGIN command; then that command
/// unless the server disables it; then LOGIN, NTLM and CRAM-MD5. `acting`
/// for another identity (`Account::act_as`): SCRAM, then PLAIN, the ones
/// that carry it (IMAP's LOGIN can't). `None` where nothing offered can
/// be used.
pub(crate) fn password_sign_in(
    login: &str,
    caps: &[String],
    bound: bool,
    acting: bool,
) -> Option<PasswordSignIn> {
    let offered = auth_mechanisms(caps);
    let offered = || offered.iter().map(String::as_str);
    if acting {
        return Mechanism::choose_bound(&sasl::SCRAM_ORDER, offered(), bound)
            .or_else(|| Mechanism::choose(&[Mechanism::Plain], offered()))
            .map(PasswordSignIn::Sasl);
    }
    if login.trim().eq_ignore_ascii_case("anonymous")
        && let Some(m) = Mechanism::choose(&[Mechanism::Anonymous], offered())
    {
        return Some(PasswordSignIn::Sasl(m));
    }
    if let Some(m) = Mechanism::choose_bound(&sasl::SCRAM_ORDER, offered(), bound) {
        return Some(PasswordSignIn::Sasl(m));
    }
    if let Some(m) = Mechanism::choose(&[Mechanism::Plain], offered()) {
        return Some(PasswordSignIn::Sasl(m));
    }
    if !caps.iter().any(|c| c == "LOGINDISABLED") {
        return Some(PasswordSignIn::Login);
    }
    Mechanism::choose(
        &[Mechanism::Login, Mechanism::Ntlm, Mechanism::CramMd5],
        offered(),
    )
    .map(PasswordSignIn::Sasl)
}
/// A SASL exchange for `mechanism` ready to go: the authenticator, and
/// with SASL-IR (`initial_response`), its first message.
fn sasl_start(
    mechanism: Mechanism,
    credentials: sasl::Credentials,
    authzid: &str,
    initial_response: bool,
) -> Result<(Sasl, Option<Vec<u8>>)> {
    let auth = Sasl {
        exchange: std::cell::RefCell::new(
            sasl::Exchange::new(mechanism, credentials).acting_as(authzid),
        ),
        failed: std::cell::RefCell::new(None),
    };
    let first = if initial_response {
        let first = auth.exchange.borrow_mut().initial();
        first.map_err(|e| e.context(crate::manage::status::AccessFailure::Authentication))?
    } else {
        None
    };
    Ok((auth, first))
}
/// How a SASL exchange the server answered (`result`) came out: a step
/// that failed here, the server's refusal (with a token's reason), or
/// accepted, which SCRAM's server must also have proved itself in.
fn sasl_end(auth: &Sasl, result: ImapResult<()>) -> Result<()> {
    if let Some(e) = auth.failed.borrow_mut().take() {
        return Err(e.context(crate::manage::status::AccessFailure::Authentication));
    }
    if let Err(e) = result {
        let reason = auth.exchange.borrow().refusal().map(str::to_owned);
        let e = anyhow::Error::new(e);
        return Err(match reason {
            Some(reason) => e.context(t!(
                "sync-imap-the-server-refused-the-token",
                reason = reason
            )),
            None => e,
        });
    }
    auth.exchange
        .borrow_mut()
        .finish(None)
        .map_err(|e| e.context(crate::manage::status::AccessFailure::Authentication))
}
/// Signs in with AUTHENTICATE and a SASL mechanism, acting as `authzid`
/// where it isn't empty.
fn authenticate(
    session: &mut ImapSession,
    mechanism: Mechanism,
    credentials: sasl::Credentials,
    authzid: &str,
    initial_response: bool,
) -> Result<()> {
    let (auth, first) = sasl_start(mechanism, credentials, authzid, initial_response)?;
    let result = session.authenticate(mechanism.name(), first, |challenge| auth.process(challenge));
    let accepted = result.is_ok();
    if let Err(e) = sasl_end(&auth, result) {
        if accepted {
            session.sign_off();
        }
        return Err(e);
    }
    Ok(())
}
/// Signs a session in again after UNAUTHENTICATE (RFC 8437 §3) as a
/// new connection would: what the server offers now (CAPABILITY, which
/// may differ once signed out), the same choice of mechanism
/// (`password_sign_in`), SASL-IR where offered, and the connection's own
/// server and channel binding for SCRAM-PLUS and NTLM; acting as
/// `authzid` where it isn't empty.
pub(crate) fn sign_in_session(
    session: &mut ImapSession,
    user: &str,
    authzid: &str,
    password: &str,
) -> Result<()> {
    let caps: Vec<String> = session
        .capabilities()?
        .iter()
        .map(str::to_ascii_uppercase)
        .collect();
    let binding = session.get_ref().binding().for_another_sign_in();
    // The server signed in to, a login referral's where one was followed:
    // NTLM's target, not the account's setting.
    let (host, port) = session.get_ref().server();
    let (host, port) = (host.to_owned(), port);
    let host = host.as_str();
    let sign_in = password_sign_in(user, &caps, !binding.is_empty(), !authzid.is_empty())
        .with_context(|| {
            if authzid.is_empty() {
                t!("sync-imap-offers-no-sign-in-method-picacho", host = host)
            } else {
                t!(
                    "sync-sasl-no-sign-in-can-act-as",
                    host = host,
                    name = authzid
                )
            }
        })?;
    let result = match sign_in {
        PasswordSignIn::Login => session.login(user, password).map_err(anyhow::Error::new),
        PasswordSignIn::Sasl(mechanism) => {
            let credentials = sasl::Credentials {
                user: user.to_owned(),
                secret: password.to_owned(),
                host: host.to_owned(),
                port,
                binding,
                service: "imap",
            };
            let (auth, first) = sasl_start(
                mechanism,
                credentials,
                authzid,
                initial_response_allowed(&caps),
            )?;
            let result =
                session.authenticate(mechanism.name(), first, |challenge| auth.process(challenge));
            sasl_end(&auth, result)
        }
    };
    result.map_err(|e| {
        e.context(crate::manage::status::AccessFailure::Authentication)
            .context(t!("sync-imap-imap-authentication-failed"))
    })
}
/// What a server said before signing in.
#[derive(Debug, Default, PartialEq, Eq)]
struct Hello {
    /// Its capabilities (uppercase).
    caps: Vec<String>,
    /// Its greeting's text, where it sent one.
    greeting: Option<String>,
    /// It greeted with PREAUTH: the session is signed in already.
    preauth: bool,
}
/// How a server greets a new connection (RFC 9051 §7.1): ready to sign in
/// (`* OK`), signed in already (`* PREAUTH`, `Some(true)`), or neither
/// (`* BYE`, or anything else).
fn greeting_kind(hello: &str) -> Option<bool> {
    let word = |w: &str| {
        hello
            .get(2..2 + w.len())
            .is_some_and(|g| g.eq_ignore_ascii_case(w))
            && hello
                .as_bytes()
                .get(2 + w.len())
                .is_none_or(|b| matches!(b, b' ' | b'\r' | b'\n'))
    };
    if !hello.starts_with("* ") {
        return None;
    }
    if word("OK") {
        Some(false)
    } else if word("PREAUTH") {
        Some(true)
    } else {
        None
    }
}
/// The greeting (unless already read, after STARTTLS) and CAPABILITY,
/// before signing in, read straight from the stream, a line at a time, so
/// nothing past them is read before the session starts. `[ALERT]`s among
/// them are `account`'s.
fn pre_auth_capabilities(stream: &mut ImapStream, greeting: bool, account: &str) -> Result<Hello> {
    use std::io::Write;
    let words = |text: &str| -> Vec<String> {
        text.split_ascii_whitespace()
            .map(str::to_ascii_uppercase)
            .collect()
    };
    let mut out = Hello::default();
    if greeting {
        let hello = read_line(stream)?;
        super::imap_alerts::note(account, hello.as_bytes());
        out.preauth = greeting_kind(&hello)
            .with_context(|| t!("sync-imap-imap-server-rejected-connection"))?;
        out.greeting = Some(greeting_text(&hello));
        // Servers often list their capabilities in the greeting.
        if let Some((listed, _)) = hello
            .split_once("[CAPABILITY ")
            .and_then(|(_, rest)| rest.split_once(']'))
        {
            out.caps = words(listed);
            return Ok(out);
        }
    }
    stream.write_all(b"p0 CAPABILITY\r\n")?;
    stream.flush()?;
    loop {
        let reply = read_line(stream)?;
        super::imap_alerts::note(account, reply.as_bytes());
        if let Some(rest) = reply.strip_prefix("p0 ") {
            ensure!(
                rest.starts_with("OK"),
                t!("sync-imap-the-imap-server-refused-capability")
            );
            return Ok(out);
        }
        if let Some(listed) = reply.strip_prefix("* CAPABILITY ") {
            out.caps.extend(words(listed));
        }
    }
}
/// A greeting's text: past `* OK` (or `* PREAUTH`) and a response code
/// (`[CAPABILITY …]`).
fn greeting_text(hello: &str) -> String {
    let rest = hello.strip_prefix("* ").unwrap_or(hello);
    let rest = match rest.split_once(' ') {
        Some((word, after))
            if word.eq_ignore_ascii_case("OK") || word.eq_ignore_ascii_case("PREAUTH") =>
        {
            after
        }
        None if rest.eq_ignore_ascii_case("OK") || rest.eq_ignore_ascii_case("PREAUTH") => "",
        _ => rest,
    }
    .trim_start();
    let rest = match rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
        Some((_, after)) => after,
        None => rest,
    };
    super::health::clip(rest, super::health::MAX_TEXT)
}
/// One line from the server, a byte at a time so nothing past it is read.
fn read_line(stream: &mut impl std::io::Read) -> Result<String> {
    let mut bytes = Vec::new();
    let mut byte = [0u8; 1];
    while !bytes.ends_with(b"\r\n") {
        ensure!(
            bytes.len() <= 8192,
            t!("sync-imap-the-imap-servers-reply-is-too")
        );
        let n = stream.read(&mut byte)?;
        ensure!(
            n == 1,
            t!("sync-imap-the-imap-server-closed-the-connection")
        );
        bytes.push(byte[0]);
    }
    Ok(String::from_utf8_lossy(&bytes).trim_end().to_owned())
}
/// Whether the first SASL message may go with AUTHENTICATE, saving a
/// round trip (SASL-IR, RFC 4959). IMAP4rev2 has it built in (RFC 9051
/// §6.2.2: rev2 servers accept an initial response), so a server listing
/// IMAP4rev2 takes it even where it doesn't list SASL-IR.
fn initial_response_allowed(caps: &[String]) -> bool {
    caps.iter().any(|c| c == "SASL-IR" || c == "IMAP4REV2")
}
/// The SASL mechanisms in a capability list ("AUTH=PLAIN"…).
fn auth_mechanisms(caps: &[String]) -> Vec<String> {
    caps.iter()
        .filter_map(|c| c.strip_prefix("AUTH="))
        .map(str::to_owned)
        .collect()
}
pub(crate) fn same_validity(a: &Mail, b: &Mail) -> bool {
    a.id.rsplit(':').nth(1) == b.id.rsplit(':').nth(1)
}
pub(crate) fn uid_set(uids: &[u32]) -> String {
    uids.iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}
#[derive(Clone)]
pub(crate) struct Name {
    pub(crate) name: String,
    attributes: Vec<String>,
    delimiter: Option<String>,
}
impl Name {
    /// Whether the server gave this mailbox `attribute`. Attributes are
    /// case-insensitive (\\Noselect, \\NoSelect…).
    pub(crate) fn has(&self, attribute: &str) -> bool {
        // Whole attributes only: `\Sent` is not `\SentArchive`.
        let attribute = attribute.trim_start_matches('\\');
        self.attributes
            .iter()
            .any(|a| a.trim_start_matches('\\').eq_ignore_ascii_case(attribute))
    }
    /// Whether it can be opened: not a placeholder in the hierarchy
    /// (\\Noselect, and \\NonExistent from servers with LIST-EXTENDED).
    pub(crate) fn selectable(&self) -> bool {
        !self.has("NoSelect") && !self.has("NonExistent")
    }
    pub(crate) fn delimiter(&self) -> Option<&str> {
        self.delimiter.as_deref().filter(|d| !d.is_empty())
    }
    /// A mailbox as LIST would give it, for tests elsewhere.
    #[cfg(test)]
    pub(crate) fn for_test(name: &str, delimiter: &str, attributes: &[&str]) -> Self {
        Self {
            name: name.to_owned(),
            attributes: attributes.iter().map(|a| (*a).to_owned()).collect(),
            delimiter: Some(delimiter.to_owned()),
        }
    }
    /// Whether folders can be made inside this one: the server has a
    /// hierarchy and has not marked it \Noinferiors.
    fn nestable(&self) -> bool {
        self.delimiter().is_some() && !self.has("NoInferiors") && !self.has("Noinferiors")
    }
}
/// What a listing asks for besides the names.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ListOptions {
    /// Standard folders by role (SPECIAL-USE).
    pub(crate) special_use: bool,
    /// Each folder's counters in the same reply (LIST-STATUS, RFC 5819),
    /// with HIGHESTMODSEQ where the server has CONDSTORE.
    pub(crate) list_status: bool,
    pub(crate) condstore: bool,
    /// With `list_status`, each folder's MAILBOXID too (OBJECTID, RFC 8474
    /// §4.1), so a rename made elsewhere shows in the listing.
    pub(crate) objectid: bool,
    /// OBJECTID+ is on: its OBJECTID is asked for instead.
    pub(crate) objectid_plus: bool,
    /// Only subscribed folders are shown: the others get `HIDDEN`, unless
    /// none of the account's own folders is subscribed (a server or person
    /// that doesn't use subscriptions).
    pub(crate) subscribed_only: bool,
    /// RETURN options may be used (LIST-EXTENDED, RFC 5258).
    pub(crate) list_extended: bool,
    /// Mailboxes kept on other servers are listed too (MAILBOX-REFERRALS,
    /// RFC 2193): with LIST-EXTENDED's REMOTE selection option (RFC 5258
    /// §3.1), else RLIST and RLSUB. They're marked `\\Remote` where the
    /// server says; opening one names its server.
    pub(crate) mailbox_referrals: bool,
}

/// A folder's counters from the listing (LIST-STATUS).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FolderStatus {
    pub(crate) validity: u32,
    pub(crate) uid_next: u32,
    pub(crate) messages: u32,
    pub(crate) modseq: Option<u64>,
    /// RFC 8474 §4.1: the folder's permanent id (MAILBOXID), which a
    /// rename keeps; `None` where the server has no OBJECTID.
    pub(crate) mailbox_id: Option<String>,
}

/// Picacho's own mark on a listed folder that isn't shown (an
/// unsubscribed one): never an attribute a server sends.
const HIDDEN: &str = "\\PicachoHidden";
/// Picacho's own mark on every folder of a listing that said which are
/// subscribed to (`\Subscribed`): without it, nothing is known of them.
const SUBSCRIPTIONS_KNOWN: &str = "\\PicachoSubscriptionsKnown";

/// Every mailbox on the server, also in the namespaces `others` names
/// (other users' and shared folders, where the server doesn't list them
/// with the rest), with what `options` asks for. Names as the cache keeps
/// them; counters by name too.
pub(crate) fn list_full(
    session: &mut ImapSession,
    options: &ListOptions,
    others: &[String],
    utf8: bool,
) -> Result<(Vec<Name>, std::collections::HashMap<String, FolderStatus>)> {
    // RETURN options are LIST-EXTENDED syntax (RFC 5258), which LIST-STATUS
    // implies (RFC 5819). Without it, SPECIAL-USE attributes come in the
    // plain LIST reply (RFC 6154 §2) and subscriptions from LSUB, asked
    // only for Only Subscribed Folders (elsewhere they're asked when shown:
    // `subscribed_names`).
    let extended = options.list_extended || options.list_status;
    let mut base = Vec::new();
    if options.special_use && extended {
        base.push("SPECIAL-USE".to_owned());
    }
    // Free with the listing: each folder's Subscribed check is right.
    if extended {
        base.push("SUBSCRIBED".to_owned());
    }
    let status_items = |mailbox_id: bool| {
        format!(
            "STATUS (UIDVALIDITY UIDNEXT MESSAGES{}{})",
            if options.condstore {
                " HIGHESTMODSEQ"
            } else {
                ""
            },
            match (mailbox_id, options.objectid_plus) {
                (true, true) => " OBJECTID",
                (true, false) => " MAILBOXID",
                (false, _) => "",
            }
        )
    };
    let returns_with = |mailbox_id: bool| {
        let mut all = base.clone();
        if options.list_status {
            all.push(status_items(mailbox_id));
        }
        all.join(" ")
    };
    let remote = Remote::of(options);
    let mut returns = returns_with(options.objectid);
    let (mut names, mut status) = match list_pattern(session, "*", &returns, remote) {
        // A server listing OBJECTID should take MAILBOXID in a STATUS
        // (RFC 8474 §4.1); one that refuses it in LIST-STATUS is asked
        // again without it, as servers without OBJECTID are.
        Err(e) if options.list_status && options.objectid && refused(&e) => {
            returns = returns_with(false);
            list_pattern(session, "*", &returns, remote)?
        }
        result => result?,
    };
    for prefix in others {
        let prefix = super::imap_ext::wire_name(prefix, utf8);
        if prefix.is_empty() || names.iter().any(|n| n.name.starts_with(prefix.as_str())) {
            continue;
        }
        // A namespace the server lists apart; one it refuses is skipped.
        let pattern = format!("{prefix}*");
        let Ok((more, counted)) = list_pattern(session, &pattern, &returns, remote) else {
            continue;
        };
        for n in more {
            if !names.iter().any(|m| m.name == n.name) {
                names.push(n);
            }
        }
        status.extend(counted);
    }
    if extended || options.subscribed_only {
        let subscribed: std::collections::HashSet<String> = if extended {
            names
                .iter()
                .filter(|n| n.has("\\Subscribed"))
                .map(|n| n.name.clone())
                .collect()
        } else {
            // Never rev2 here: rev2 has LIST-EXTENDED.
            subscribed_names(session, false, options.mailbox_referrals)?
                .into_iter()
                .collect()
        };
        mark_subscribed(&mut names, &subscribed);
    }
    if options.subscribed_only {
        let subscribed: std::collections::HashSet<String> = names
            .iter()
            .filter(|n| n.has("\\Subscribed"))
            .map(|n| n.name.clone())
            .collect();
        let any = custom_folders(&names)
            .iter()
            .any(|f| subscribed.contains(&f.name));
        if any {
            // A folder holding subscribed ones stays, to hold them
            // (RECURSIVEMATCH's CHILDINFO, RFC 5258 §3.5), as the server
            // says where it can.
            let holding = if extended {
                children_subscribed(session, options.mailbox_referrals).unwrap_or_default()
            } else {
                Default::default()
            };
            for n in &mut names {
                if !subscribed.contains(&n.name)
                    && !holding.contains(&n.name)
                    && !n.name.eq_ignore_ascii_case("INBOX")
                {
                    n.attributes.push(HIDDEN.to_owned());
                }
            }
        }
    }
    let cache = |name: &str| super::imap_ext::cache_name(name, utf8);
    Ok((
        names
            .into_iter()
            .map(|n| Name {
                name: cache(&n.name),
                ..n
            })
            .collect(),
        status.into_iter().map(|(k, v)| (cache(&k), v)).collect(),
    ))
}

/// The mailboxes subscribed to (LSUB), as the server names them on the
/// wire. LSUB is IMAP4rev1's; a session in IMAP4rev2 (`rev2`) asks
/// `LIST (SUBSCRIBED)` instead (RFC 9051 dropped LSUB). With `remote`
/// (MAILBOX-REFERRALS, RFC 2193), those on other servers too: `LIST
/// (SUBSCRIBED REMOTE)` (RFC 5258 §3.1), else RLSUB.
pub(crate) fn subscribed_names(
    session: &mut ImapSession,
    rev2: bool,
    remote: bool,
) -> Result<Vec<String>> {
    if rev2 {
        let selection = if remote {
            "SUBSCRIBED REMOTE"
        } else {
            "SUBSCRIBED"
        };
        let (names, _) = list_selected(session, selection)?;
        return Ok(names
            .into_iter()
            .filter(|n| !n.has("NonExistent"))
            .map(|n| n.name)
            .collect());
    }
    if remote {
        let data = session.run_command_and_read_response("RLSUB \"\" \"*\"")?;
        let (names, _) = list_reply(&data)?;
        return Ok(names.into_iter().map(|n| n.name).collect());
    }
    let data = session.run_command_and_read_response("LSUB \"\" \"*\"")?;
    let (names, _) = list_reply(&data)?;
    Ok(names.into_iter().map(|n| n.name).collect())
}
/// The folders that aren't subscribed to but hold ones that are (LIST
/// `(SUBSCRIBED RECURSIVEMATCH)`, RFC 5258 §3.5: such a folder comes
/// without `\\Subscribed`, with `("CHILDINFO" ("SUBSCRIBED"))`), as the
/// server names them on the wire. With `remote`, also on other servers.
fn children_subscribed(
    session: &mut ImapSession,
    remote: bool,
) -> Result<std::collections::HashSet<String>> {
    let selection = if remote {
        "SUBSCRIBED REMOTE RECURSIVEMATCH"
    } else {
        "SUBSCRIBED RECURSIVEMATCH"
    };
    let data = session.run_command_and_read_response(format!("LIST ({selection}) \"\" \"*\""))?;
    Ok(list_children_subscribed(&data))
}
/// The names a LIST reply gives CHILDINFO's SUBSCRIBED (RFC 5258 §3.5).
/// Read from the reply's text: the parser passes LIST-EXTENDED's data
/// over (Picacho-Patches' imap-codec 0006).
fn list_children_subscribed(data: &[u8]) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for reply in untagged_replies(data) {
        let Some(rest) = reply
            .get(..5)
            .filter(|w| w.eq_ignore_ascii_case("LIST "))
            .map(|_| &reply[5..])
        else {
            continue;
        };
        let words = tokens(rest);
        // `(attributes)`, the delimiter, the name, then the extended data.
        let Some(close) = words.iter().position(|t| *t == Token::Close) else {
            continue;
        };
        let Some(Token::Text(name)) = words.get(close + 2) else {
            continue;
        };
        let extended = &words[(close + 3).min(words.len())..];
        let childinfo = extended.windows(3).any(|w| {
            matches!(&w[0], Token::Text(t) if t.eq_ignore_ascii_case("CHILDINFO"))
                && w[1] == Token::Open
                && matches!(&w[2], Token::Text(t) if t.eq_ignore_ascii_case("SUBSCRIBED"))
        });
        if childinfo {
            out.insert(name.clone());
        }
    }
    out
}
/// How a listing finds mailboxes on other servers (`ListOptions::
/// mailbox_referrals`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Remote {
    /// They aren't asked for.
    No,
    /// LIST-EXTENDED's REMOTE selection option (RFC 5258 §3.1).
    Selection,
    /// RLIST (RFC 2193 §4.1), without LIST-EXTENDED.
    Rlist,
}
impl Remote {
    fn of(options: &ListOptions) -> Self {
        if !options.mailbox_referrals {
            Self::No
        } else if options.list_extended || options.list_status {
            Self::Selection
        } else {
            Self::Rlist
        }
    }
}
/// Marks `names` as a listing that says which are subscribed to: those in
/// `subscribed` get `\Subscribed` (LSUB's, where the listing lacks it).
fn mark_subscribed(names: &mut [Name], subscribed: &std::collections::HashSet<String>) {
    for n in names {
        if subscribed.contains(&n.name) && !n.has("Subscribed") {
            n.attributes.push("\\Subscribed".to_owned());
        }
        n.attributes.push(SUBSCRIPTIONS_KNOWN.to_owned());
    }
}
/// Whether `error` is the server answering NO or BAD to the command,
/// rather than the connection failing: the session can still be used.
pub(crate) fn refused(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<ImapError>()
        .is_some_and(|e| matches!(e, ImapError::No(_) | ImapError::Bad(_)))
}
/// The mailboxes `pattern` matches, with `returns` (RETURN options, empty
/// for none) and the counters LIST-STATUS sends with them; those on other
/// servers too as `remote` says. Wire names.
fn list_pattern(
    session: &mut ImapSession,
    pattern: &str,
    returns: &str,
    remote: Remote,
) -> Result<(Vec<Name>, std::collections::HashMap<String, FolderStatus>)> {
    let status = std::collections::HashMap::new();
    if remote == Remote::Rlist {
        let data =
            session.run_command_and_read_response(format!("RLIST \"\" {}", quote(pattern)?))?;
        return list_reply(&data);
    }
    if remote == Remote::Selection {
        let returns = if returns.is_empty() {
            String::new()
        } else {
            format!(" RETURN ({returns})")
        };
        let data = session.run_command_and_read_response(format!(
            "LIST (REMOTE) \"\" {}{returns}",
            quote(pattern)?
        ))?;
        return list_reply(&data);
    }
    if returns.is_empty() {
        let data =
            session.run_command_and_read_response(format!("LIST \"\" {}", quote(pattern)?))?;
        let (names, _) = list_reply(&data)?;
        return Ok((names, status));
    }
    let data = session.run_command_and_read_response(format!(
        "LIST \"\" {} RETURN ({returns})",
        quote(pattern)?
    ))?;
    list_reply(&data)
}
/// Only the mailboxes with a special use (LIST's SPECIAL-USE selection
/// option, RFC 6154 §3, with LIST-EXTENDED), with their attributes, as the
/// cache names them: the standard folders without listing every folder.
pub(crate) fn special_use_names(session: &mut ImapSession, utf8: bool) -> Result<Vec<Name>> {
    let data = session
        .run_command_and_read_response("LIST (SPECIAL-USE) \"\" \"*\" RETURN (SPECIAL-USE)")?;
    let (names, _) = list_reply(&data)?;
    Ok(names
        .into_iter()
        .map(|n| Name {
            name: super::imap_ext::cache_name(&n.name, utf8),
            ..n
        })
        .collect())
}
/// Every mailbox the LIST-EXTENDED selection option `selection` picks
/// (`LIST (SUBSCRIBED) "" "*"`, RFC 5258 §3.1). Wire names.
fn list_selected(
    session: &mut ImapSession,
    selection: &str,
) -> Result<(Vec<Name>, std::collections::HashMap<String, FolderStatus>)> {
    let data = session.run_command_and_read_response(format!("LIST ({selection}) \"\" \"*\""))?;
    list_reply(&data)
}
/// The mailboxes and counters of a LIST (or LSUB) reply.
pub(crate) fn list_reply(
    data: &[u8],
) -> Result<(Vec<Name>, std::collections::HashMap<String, FolderStatus>)> {
    use imap_codec::imap_types::{response::Data, status::StatusDataItem};
    let mut status = std::collections::HashMap::new();
    let mut names = Vec::new();
    for response in responses(data)? {
        match response {
            Response::Data(
                Data::List {
                    items,
                    delimiter,
                    mailbox,
                }
                | Data::Lsub {
                    items,
                    delimiter,
                    mailbox,
                },
            ) => names.push(Name {
                name: mailbox_name(&mailbox),
                attributes: items.iter().map(ToString::to_string).collect(),
                delimiter: delimiter.map(|d| d.inner().to_string()),
            }),
            Response::Data(Data::Status { mailbox, items }) => {
                let mut s = FolderStatus::default();
                for item in items.iter() {
                    match item {
                        StatusDataItem::UidValidity(v) => s.validity = v.get(),
                        StatusDataItem::UidNext(v) => s.uid_next = v.get(),
                        StatusDataItem::Messages(v) => s.messages = *v,
                        StatusDataItem::HighestModSeq(v) => s.modseq = Some(*v),
                        StatusDataItem::MailboxId(id) => s.mailbox_id = Some(id.to_string()),
                        _ => {}
                    }
                }
                status.insert(mailbox_name(&mailbox), s);
            }
            _ => {}
        }
    }
    Ok((names, status))
}
/// A mailbox's name as the server sent it (a quoted string's escapes
/// undone; `INBOX` in any case is `INBOX`).
pub(crate) fn mailbox_name(mailbox: &imap_codec::imap_types::mailbox::Mailbox<'_>) -> String {
    use imap_codec::imap_types::mailbox::Mailbox;
    match mailbox {
        Mailbox::Inbox => "INBOX".to_owned(),
        Mailbox::Other(other) => String::from_utf8_lossy(other.as_ref()).into_owned(),
    }
}
const STANDARD_ATTRIBUTES: [&str; 8] = [
    "Sent",
    "Drafts",
    "Trash",
    "Junk",
    "All",
    "Archive",
    "Flagged",
    "Important",
];
const STANDARD_NAMES: [&str; 14] = [
    "INBOX",
    "Sent",
    "Sent Items",
    "Sent Mail",
    "Drafts",
    "Trash",
    "Deleted Items",
    "Deleted",
    "Junk",
    "Junk Email",
    "Spam",
    "Archive",
    "Archives",
    "Outbox",
];
/// The mailbox the server marks with RFC 9979's mailbox attribute
/// `attribute` (`manage::keywords::attributes`), if any.
pub(crate) fn marked_folder(names: &[Name], attribute: &str) -> Option<String> {
    names
        .iter()
        .find(|n| n.has(attribute) && n.selectable())
        .map(|n| n.name.clone())
}
/// `custom_folders` without those Only Subscribed Folders leaves out: the
/// folders checked and searched with the rest.
pub(crate) fn shown_folders(names: &[Name]) -> Vec<RemoteFolder> {
    let hidden: std::collections::HashSet<&str> = names
        .iter()
        .filter(|n| n.has(HIDDEN))
        .map(|n| n.name.as_str())
        .collect();
    let mut out = custom_folders(names);
    if !hidden.is_empty() {
        out.retain(|f| !hidden.contains(f.name.as_str()));
    }
    out
}
/// Folders shown beneath the inbox: everything selectable that is not one of
/// the standard mailboxes, nested by the server's hierarchy delimiter,
/// with whether each is subscribed to where the listing said. Folders
/// Only Subscribed Folders leaves out are here too, for the window to
/// leave out (and Settings to offer), as JMAP's are.
pub(crate) fn custom_folders(names: &[Name]) -> Vec<RemoteFolder> {
    let mut out: Vec<RemoteFolder> = names
        .iter()
        .filter(|n| n.selectable())
        .filter(|n| !STANDARD_ATTRIBUTES.iter().any(|a| n.has(a)))
        // RFC 9979 §8.3: memos are shown on the messages they annotate,
        // never as a mailbox of mail.
        .filter(|n| !n.has(crate::manage::keywords::attributes::MEMOS))
        .filter(|n| !gmail_system(&n.name))
        .filter_map(|n| {
            let delimiter = n.delimiter.as_deref().filter(|d| !d.is_empty());
            let mut parts: Vec<&str> = match delimiter {
                Some(d) => n.name.split(d).collect(),
                None => vec![n.name.as_str()],
            };
            if parts.len() > 1 && parts[0].eq_ignore_ascii_case("INBOX") {
                parts.remove(0);
            }
            let leaf = parts.last()?;
            if parts.len() == 1 && STANDARD_NAMES.iter().any(|s| s.eq_ignore_ascii_case(leaf)) {
                return None;
            }
            Some(RemoteFolder {
                name: n.name.clone(),
                label: decode_name(leaf),
                depth: parts.len() - 1,
                nestable: n.nestable(),
                subscribed: n.has(SUBSCRIPTIONS_KNOWN).then(|| n.has("Subscribed")),
            })
        })
        .collect();
    out.sort_by_key(|f| f.name.to_lowercase());
    // A folder whose parents aren't listed (another user's or a shared
    // folder, under a namespace that can't be opened, or one inside a
    // hidden folder) sits under the nearest one that is, its label naming
    // the path between: "alice/Projects" rather than an orphan "Projects".
    let delimiters: std::collections::HashMap<&str, &str> = names
        .iter()
        .filter_map(|n| Some((n.name.as_str(), n.delimiter()?)))
        .collect();
    let mut placed: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut by_length: Vec<usize> = (0..out.len()).collect();
    by_length.sort_by_key(|&i| out[i].name.len());
    for i in by_length {
        let name = out[i].name.clone();
        let Some(d) = delimiters.get(name.as_str()).copied() else {
            placed.insert(name, out[i].depth);
            continue;
        };
        let parts: Vec<&str> = name.split(d).collect();
        let first = usize::from(parts.len() > 1 && parts[0].eq_ignore_ascii_case("INBOX"));
        let parent = (first + 1..parts.len()).rev().find_map(|end| {
            let ancestor = parts[..end].join(d);
            placed.get(&ancestor).map(|&depth| (end, depth))
        });
        let (from, depth) = match parent {
            Some((end, depth)) => (end, depth + 1),
            None => (first, 0),
        };
        if from + 1 < parts.len() || depth != out[i].depth {
            out[i].depth = depth;
            out[i].label = parts[from..]
                .iter()
                .map(|p| decode_name(p))
                .collect::<Vec<_>>()
                .join("/");
        }
        placed.insert(name, depth);
    }
    out
}
/// Whether `name` is Gmail's system container ("[Gmail]", or "[Google
/// Mail]" in some countries) or a mailbox inside it. The container can't be
/// opened, everything in it is a standard mailbox, and Gmail allows no
/// labels of one's own there, so none of it is listed as a folder.
pub(crate) fn gmail_system(name: &str) -> bool {
    ["[Gmail]", "[Google Mail]"].iter().any(|root| {
        name.get(..root.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(root))
            && matches!(name.as_bytes().get(root.len()), None | Some(b'/' | b'.'))
    })
}
/// Whether a server folder may be deleted: one of the account's own
/// folders (not the inbox, a standard mailbox, or Gmail's system labels)
/// without subfolders, which servers treat differently (some refuse, some
/// leave them behind).
pub(crate) fn deletable(names: &[Name], provider: Provider, name: &str) -> Result<()> {
    let Some(folder) = names.iter().find(|n| n.name == name) else {
        bail!(t!("sync-imap-is-no-longer-on-the-server", name = name));
    };
    ensure!(
        custom_folders(names).iter().any(|f| f.name == name)
            && !(provider == Provider::Gmail && name.starts_with("[Gmail]")),
        t!("sync-imap-is-one-of-the-mailboxs-standard", name = name)
    );
    let delimiter = folder.delimiter.as_deref().filter(|d| !d.is_empty());
    if let Some(d) = delimiter {
        let prefix = format!("{name}{d}");
        ensure!(
            !names.iter().any(|n| n.name.starts_with(&prefix)),
            t!("sync-imap-has-folders-inside-it-delete-those", name = name)
        );
    }
    Ok(())
}
/// The server's hierarchy delimiter, as the inbox (or else any folder) reports it.
fn hierarchy(names: &[Name]) -> Option<&str> {
    names
        .iter()
        .find(|n| n.name.eq_ignore_ascii_case("INBOX"))
        .and_then(Name::delimiter)
        .or_else(|| names.iter().find_map(Name::delimiter))
}
/// Where top-level folders go. Some servers (Courier, older Cyrus) keep
/// every folder inside the inbox ("INBOX.Receipts"); new ones follow suit.
fn top_prefix(names: &[Name]) -> String {
    let Some(d) = hierarchy(names) else {
        return String::new();
    };
    let prefix = format!("INBOX{d}");
    let mut others = names
        .iter()
        .filter(|n| !n.name.eq_ignore_ascii_case("INBOX"))
        .peekable();
    let inside = others.peek().is_some()
        && others.all(|n| {
            n.name.len() > prefix.len()
                && n.name.is_char_boundary(prefix.len())
                && n.name[..prefix.len()].eq_ignore_ascii_case(&prefix)
        });
    if inside {
        names
            .iter()
            .find(|n| n.name.eq_ignore_ascii_case("INBOX"))
            .map_or(prefix, |n| format!("{}{d}", n.name))
    } else {
        String::new()
    }
}
/// A folder name as typed, checked for what servers refuse or would
/// misread (wildcards, the hierarchy delimiter), and encoded for IMAP.
fn leaf_name(leaf: &str, delimiter: Option<&str>) -> Result<String> {
    let leaf = leaf.trim();
    ensure!(
        !leaf.is_empty(),
        t!("sync-imap-enter-a-name-for-the-folder")
    );
    ensure!(
        !leaf.chars().any(char::is_control),
        t!("sync-imap-folder-names-cant-contain-line-breaks")
    );
    ensure!(
        !leaf.contains(['*', '%']),
        t!("sync-imap-folder-names-cant-contain-or")
    );
    if let Some(d) = delimiter {
        ensure!(
            !leaf.contains(d),
            t!("sync-imap-folder-names-cant-contain", delimiter = d)
        );
    }
    let encoded = encode_name(leaf);
    ensure!(
        encoded.len() <= 200,
        t!("sync-imap-that-folder-name-is-too-long")
    );
    Ok(encoded)
}
/// Whether `prefix` puts folders at the top of the folder list: nothing,
/// the inbox's own (on servers that keep everything inside it), or the
/// personal namespace's.
fn at_top(prefix: &str, namespace: Option<&str>) -> bool {
    prefix.is_empty()
        || namespace == Some(prefix)
        || (prefix.chars().count() == 6
            && prefix
                .get(..5)
                .is_some_and(|p| p.eq_ignore_ascii_case("INBOX")))
}
/// Refuses a full folder name that the server already has, or that would
/// be taken for one of the standard mailboxes.
fn check_new_name(
    names: &[Name],
    provider: Provider,
    prefix: &str,
    leaf: &str,
    top: bool,
) -> Result<String> {
    let name = format!("{prefix}{leaf}");
    let label = decode_name(leaf);
    ensure!(
        !(top
            && (leaf.eq_ignore_ascii_case("INBOX")
                || STANDARD_NAMES.iter().any(|s| s.eq_ignore_ascii_case(leaf))
                || (provider == Provider::Gmail && leaf.eq_ignore_ascii_case("[Gmail]")))),
        t!("sync-imap-is-the-name-of-a-standard", label = label)
    );
    ensure!(
        !names.iter().any(|n| n.name == name
            || (n.name.eq_ignore_ascii_case("INBOX") && name.eq_ignore_ascii_case("INBOX"))),
        t!(
            "sync-imap-theres-already-a-folder-named-there",
            label = label
        )
    );
    Ok(name)
}
/// The server name for a new folder called `leaf`: inside `parent` (one of
/// the account's own folders) or at the top level, which is the personal
/// namespace's prefix where the server reports one (NAMESPACE, RFC 2342).
pub(crate) fn new_folder_name(
    names: &[Name],
    provider: Provider,
    parent: Option<&str>,
    leaf: &str,
    namespace: Option<&str>,
) -> Result<String> {
    let prefix = match parent {
        None => namespace.map_or_else(|| top_prefix(names), str::to_owned),
        Some(parent) => {
            let Some(folder) = names.iter().find(|n| n.name == parent) else {
                bail!(t!(
                    "sync-imap-is-no-longer-on-the-server-2",
                    folder = decode_name(parent)
                ));
            };
            ensure!(
                custom_folders(names).iter().any(|f| f.name == parent)
                    && !(provider == Provider::Gmail && parent.starts_with("[Gmail]")),
                t!(
                    "sync-imap-folders-cant-be-made-inside",
                    folder = decode_name(parent)
                )
            );
            let Some(d) = folder.delimiter().filter(|_| folder.nestable()) else {
                bail!(t!(
                    "sync-imap-the-server-doesnt-allow-folders-inside",
                    folder = decode_name(parent)
                ));
            };
            format!("{parent}{d}")
        }
    };
    // The delimiter of where it goes: its parent's, or that of the
    // folders already in the prefix's namespace (RFC 2342 §5: each
    // namespace has its own), else the server's.
    let delimiter = match parent {
        Some(parent) => names
            .iter()
            .find(|n| n.name == parent)
            .and_then(Name::delimiter),
        None if !prefix.is_empty() => names
            .iter()
            .filter(|n| n.name.starts_with(prefix.as_str()))
            .find_map(Name::delimiter),
        None => None,
    };
    let leaf = leaf_name(leaf, delimiter.or_else(|| hierarchy(names)))?;
    let top = at_top(&prefix, namespace);
    check_new_name(names, provider, &prefix, &leaf, top)
}
/// The server name of folder `leaf` inside `parent`, which may be one of
/// the standard mailboxes (the Archive folder holds dated archives, as
/// other mail apps file them), or at the top level. Unlike
/// `new_folder_name`, a name the server already has is no error: it is
/// the folder wanted.
pub(crate) fn child_folder_name(
    names: &[Name],
    parent: Option<&str>,
    leaf: &str,
    namespace: Option<&str>,
) -> Result<String> {
    let (prefix, delimiter) = match parent {
        None => (
            namespace.map_or_else(|| top_prefix(names), str::to_owned),
            hierarchy(names),
        ),
        Some(parent) => {
            let Some(folder) = names.iter().find(|n| n.name == parent) else {
                bail!(t!(
                    "sync-imap-is-no-longer-on-the-server-2",
                    folder = decode_name(parent)
                ));
            };
            ensure!(
                !gmail_system(parent) && !parent.eq_ignore_ascii_case("INBOX"),
                t!(
                    "sync-imap-folders-cant-be-made-inside",
                    folder = decode_name(parent)
                )
            );
            let Some(d) = folder.delimiter().filter(|_| folder.nestable()) else {
                bail!(t!(
                    "sync-imap-the-server-doesnt-allow-folders-inside",
                    folder = decode_name(parent)
                ));
            };
            (format!("{parent}{d}"), Some(d))
        }
    };
    let leaf = leaf_name(leaf, delimiter)?;
    Ok(format!("{prefix}{leaf}"))
}
/// The server name a folder would have as `leaf`, in the same parent, if
/// it may be renamed: one of the account's own folders, as for deleting.
/// The folder's own subfolders move with it.
pub(crate) fn renamed_folder_name(
    names: &[Name],
    provider: Provider,
    name: &str,
    leaf: &str,
    namespace: Option<&str>,
) -> Result<String> {
    let Some(folder) = names.iter().find(|n| n.name == name) else {
        bail!(t!(
            "sync-imap-is-no-longer-on-the-server-2",
            folder = decode_name(name)
        ));
    };
    ensure!(
        custom_folders(names).iter().any(|f| f.name == name)
            && !(provider == Provider::Gmail && name.starts_with("[Gmail]")),
        t!(
            "sync-imap-is-one-of-the-mailboxs-standard-2",
            folder = decode_name(name)
        )
    );
    let delimiter = folder.delimiter().or_else(|| hierarchy(names));
    let prefix = delimiter
        .and_then(|d| name.rfind(d).map(|i| &name[..i + d.len()]))
        .unwrap_or_default();
    let leaf = leaf_name(leaf, delimiter)?;
    if format!("{prefix}{leaf}") == name {
        return Ok(name.into());
    }
    let top = at_top(prefix, namespace);
    check_new_name(names, provider, prefix, &leaf, top)
}
/// How the server names folders, kept from its listing so folders made or
/// renamed offline can be named as it will name them: its hierarchy
/// delimiter, and the prefix top-level folders take (the personal
/// namespace's, or the inbox's on servers that keep everything inside it).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FolderLayout {
    pub separator: String,
    pub top: String,
}
/// The layout of the folders `names` lists, top-level folders going after
/// `namespace` where the server has one (NAMESPACE).
pub(crate) fn folder_layout(names: &[Name], namespace: Option<&str>) -> FolderLayout {
    FolderLayout {
        separator: hierarchy(names).unwrap_or_default().to_owned(),
        top: namespace.map_or_else(|| top_prefix(names), str::to_owned),
    }
}
/// The name a new folder `leaf` will have on an IMAP server, worked out
/// offline from the folders last listed (`folders`) and the server's
/// `layout`: checked as `new_folder_name` checks it, against what is known.
pub(crate) fn offline_folder_name(
    folders: &[RemoteFolder],
    layout: &FolderLayout,
    provider: Provider,
    parent: Option<&str>,
    leaf: &str,
) -> Result<String> {
    let separator = Some(layout.separator.as_str()).filter(|s| !s.is_empty());
    let prefix = match parent {
        None => layout.top.clone(),
        Some(parent) => {
            let Some(folder) = folders.iter().find(|f| f.name == parent) else {
                bail!(t!(
                    "sync-imap-is-no-longer-on-the-server-2",
                    folder = decode_name(parent)
                ));
            };
            ensure!(
                !(provider == Provider::Gmail && parent.starts_with("[Gmail]")),
                t!(
                    "sync-imap-folders-cant-be-made-inside",
                    folder = decode_name(parent)
                )
            );
            let Some(d) = separator.filter(|_| folder.nestable) else {
                bail!(t!(
                    "sync-imap-the-server-doesnt-allow-folders-inside",
                    folder = decode_name(parent)
                ));
            };
            format!("{parent}{d}")
        }
    };
    let leaf = leaf_name(leaf, separator)?;
    let top = parent.is_none();
    let label = decode_name(&leaf);
    ensure!(
        !(top
            && (leaf.eq_ignore_ascii_case("INBOX")
                || STANDARD_NAMES.iter().any(|s| s.eq_ignore_ascii_case(&leaf))
                || (provider == Provider::Gmail && leaf.eq_ignore_ascii_case("[Gmail]")))),
        t!("sync-imap-is-the-name-of-a-standard", label = label)
    );
    let name = format!("{prefix}{leaf}");
    ensure!(
        !folders.iter().any(|f| f.name == name),
        t!(
            "sync-imap-theres-already-a-folder-named-there",
            label = label
        )
    );
    Ok(name)
}
/// The name folder `name` will have on an IMAP server renamed `leaf`, in
/// the same parent, worked out offline as `offline_folder_name` does.
pub(crate) fn offline_renamed_name(
    folders: &[RemoteFolder],
    layout: &FolderLayout,
    provider: Provider,
    name: &str,
    leaf: &str,
) -> Result<String> {
    ensure!(
        folders.iter().any(|f| f.name == name)
            && !(provider == Provider::Gmail && name.starts_with("[Gmail]")),
        t!(
            "sync-imap-is-one-of-the-mailboxs-standard-2",
            folder = decode_name(name)
        )
    );
    let separator = Some(layout.separator.as_str()).filter(|s| !s.is_empty());
    let prefix = separator
        .and_then(|d| name.rfind(d).map(|i| &name[..i + d.len()]))
        .unwrap_or_default();
    let leaf = leaf_name(leaf, separator)?;
    let next = format!("{prefix}{leaf}");
    if next == name {
        return Ok(next);
    }
    let label = decode_name(&leaf);
    ensure!(
        !(prefix.is_empty() || prefix == layout.top)
            || !(leaf.eq_ignore_ascii_case("INBOX")
                || STANDARD_NAMES.iter().any(|s| s.eq_ignore_ascii_case(&leaf))),
        t!("sync-imap-is-the-name-of-a-standard", label = label)
    );
    ensure!(
        !folders.iter().any(|f| f.name == next),
        t!(
            "sync-imap-theres-already-a-folder-named-there",
            label = label
        )
    );
    Ok(next)
}
/// A folder and the folders inside it, which move or go with it.
pub(crate) fn folder_and_inside(names: &[Name], name: &str) -> Vec<String> {
    let delimiter = names
        .iter()
        .find(|n| n.name == name)
        .and_then(Name::delimiter)
        .or_else(|| hierarchy(names));
    let mut out = vec![name.to_owned()];
    if let Some(d) = delimiter {
        let prefix = format!("{name}{d}");
        out.extend(
            names
                .iter()
                .filter(|n| n.name.starts_with(&prefix))
                .map(|n| n.name.clone()),
        );
    }
    out
}
/// A mailbox name as people read it. IMAP sends names in modified UTF-7
/// (RFC 3501, 5.1.3); a name that isn't valid is shown as it is.
pub(crate) fn decode_name(name: &str) -> String {
    use base64::Engine as _;
    if !name.contains('&') {
        return name.into();
    }
    let mut out = String::new();
    let mut rest = name;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('-') else {
            return name.into();
        };
        let encoded = &after[..end];
        if encoded.is_empty() {
            out.push('&');
        } else {
            let Ok(bytes) =
                base64::engine::general_purpose::STANDARD_NO_PAD.decode(encoded.replace(',', "/"))
            else {
                return name.into();
            };
            if bytes.len() % 2 != 0 {
                return name.into();
            }
            let units: Vec<u16> = bytes
                .chunks(2)
                .map(|p| u16::from_be_bytes([p[0], p[1]]))
                .collect();
            let Ok(text) = String::from_utf16(&units) else {
                return name.into();
            };
            out.push_str(&text);
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}
/// A name as IMAP's modified UTF-7, the form servers expect in commands.
pub(crate) fn encode_name(name: &str) -> String {
    use base64::Engine as _;
    let mut out = String::new();
    let mut pending: Vec<u16> = Vec::new();
    let flush = |pending: &mut Vec<u16>, out: &mut String| {
        if pending.is_empty() {
            return;
        }
        let bytes: Vec<u8> = pending.iter().flat_map(|u| u.to_be_bytes()).collect();
        out.push('&');
        out.push_str(
            &base64::engine::general_purpose::STANDARD_NO_PAD
                .encode(bytes)
                .replace('/', ","),
        );
        out.push('-');
        pending.clear();
    };
    for c in name.chars() {
        if (' '..='~').contains(&c) {
            flush(&mut pending, &mut out);
            if c == '&' {
                out.push_str("&-");
            } else {
                out.push(c);
            }
        } else {
            let mut units = [0u16; 2];
            pending.extend_from_slice(c.encode_utf16(&mut units));
        }
    }
    flush(&mut pending, &mut out);
    out
}
/// The folder among `names` marked with `folder`'s special use (RFC
/// 6154: `\\Sent`, `\\Drafts`, `\\Trash`, `\\Junk`, `\\Archive`, Gmail's
/// `\\All`), not looked for by name. One that can't be opened isn't it.
pub(crate) fn resolve_marked(names: &[Name], provider: Provider, folder: Folder) -> Option<String> {
    let special = special_use_of(provider, folder)?;
    names
        .iter()
        .find(|n| n.has(special) && n.selectable())
        .map(|n| n.name.clone())
}
/// The special-use attribute marking `folder`, without its backslash.
fn special_use_of(provider: Provider, folder: Folder) -> Option<&'static str> {
    Some(match folder {
        Folder::Sent => "Sent",
        Folder::Drafts => "Drafts",
        Folder::Trash => "Trash",
        Folder::Junk => "Junk",
        Folder::Archive if provider == Provider::Gmail => "All",
        Folder::Archive => "Archive",
        _ => return None,
    })
}
pub(crate) fn resolve_in(names: &[Name], provider: Provider, folder: Folder) -> Result<String> {
    // All Mail is every mailbox at once, not a server folder.
    ensure!(
        folder != Folder::All,
        t!("sync-imap-all-mail-is-not-a-folder")
    );
    if folder == Folder::Inbox {
        return Ok("INBOX".into());
    }
    if let Some(name) = resolve_marked(names, provider, folder) {
        return Ok(name);
    }
    let candidates: &[&str] = match folder {
        Folder::Sent => &["[Gmail]/Sent Mail", "Sent", "Sent Items", "INBOX.Sent"],
        Folder::Drafts => &["[Gmail]/Drafts", "Drafts", "INBOX.Drafts"],
        Folder::Trash => &[
            "[Gmail]/Trash",
            "Trash",
            "Deleted Items",
            "Deleted",
            "INBOX.Trash",
        ],
        Folder::Junk => &["[Gmail]/Spam", "Junk", "Junk Email", "Spam", "INBOX.Junk"],
        Folder::Archive => &["[Gmail]/All Mail", "Archive", "Archives", "INBOX.Archive"],
        _ => &["INBOX"],
    };
    for c in candidates {
        if let Some(n) = names
            .iter()
            .find(|n| n.name.eq_ignore_ascii_case(c) && n.selectable())
        {
            return Ok(n.name.clone());
        }
    }
    bail!(t!(
        "sync-imap-the-server-has-no-folder",
        label = folder.label()
    ))
}

fn starttls(socket: &mut Wire) -> Result<()> {
    use std::io::{BufRead, BufReader, Read, Write};
    let mut reader = BufReader::new(socket);
    let line = |reader: &mut BufReader<&mut Wire>| -> Result<String> {
        let mut line = String::new();
        reader.take(8193).read_line(&mut line)?;
        ensure!(
            line.len() <= 8192 && line.ends_with("\r\n"),
            t!("sync-imap-invalid-imap-starttls-response")
        );
        Ok(line)
    };
    let greeting = line(&mut reader)?;
    // RFC 9051 §7.1.4: PREAUTH leaves no way to STARTTLS, and a client
    // that requires it must close the connection. Nothing was sent.
    match greeting_kind(&greeting) {
        Some(false) => {}
        Some(true) => bail!(t!("sync-imap-preauth-before-starttls")),
        None => bail!(t!("sync-imap-imap-server-rejected-connection")),
    }
    reader.get_mut().write_all(b"p1 STARTTLS\r\n")?;
    reader.get_mut().flush()?;
    loop {
        let response = line(&mut reader)?;
        if response.starts_with("p1 ") {
            ensure!(
                response.starts_with("p1 OK ") || response == "p1 OK\r\n",
                t!("sync-imap-imap-starttls-was-rejected-credentials-were")
            );
            ensure!(
                reader.buffer().is_empty(),
                t!("sync-imap-unexpected-data-following-starttls")
            );
            return Ok(());
        }
        ensure!(
            response.starts_with("* ") && !response.starts_with("* BYE"),
            t!("sync-imap-invalid-imap-starttls-response")
        );
    }
}

/// Header fields the message list shows. Full headers carry Received, DKIM
/// and ARC chains that are often several times larger, and are only needed
/// once a message is opened (its whole source is downloaded then). Reply-To
/// and Cc are small and let the list be searched by them (`reply-to:`);
/// References and In-Reply-To join conversations before bodies download,
/// and Disposition-Notification-To says the sender asks for a read receipt.
/// Auto-Submitted, X-Autoreply, X-Autorespond and Precedence tell automatic
/// answers from people's (a follow-up reminder waits on a person's).
/// X-Priority, Importance, Priority, X-MSMail-Priority and MT-Priority say
/// how urgent it is (`mime::PRIORITY_HEADERS`), for sorting by priority.
/// Expires says when it loses its validity (RFC 10080). Author, SIO-Label and
/// Message-Context are what its sender says of it (`mime::sender_fields`).
/// The spam filter's headers (`junk::headers::NAMES`) give the server's
/// verdict, for the junk filter's trust rules, before the body downloads.
pub(crate) const LIST_HEADERS: &str = "BODY.PEEK[HEADER.FIELDS (FROM REPLY-TO TO CC BCC SUBJECT DATE MESSAGE-ID REFERENCES IN-REPLY-TO CONTENT-TYPE LIST-UNSUBSCRIBE LIST-UNSUBSCRIBE-POST DISPOSITION-NOTIFICATION-TO LIST-ID LIST-HELP LIST-SUBSCRIBE LIST-POST LIST-OWNER LIST-ARCHIVE AUTO-SUBMITTED X-AUTOREPLY X-AUTORESPOND PRECEDENCE X-PRIORITY IMPORTANCE PRIORITY X-MSMAIL-PRIORITY MT-PRIORITY EXPIRES AUTHOR SIO-LABEL MESSAGE-CONTEXT DELIVERED-TO DOWNGRADED-MESSAGE-ID DOWNGRADED-IN-REPLY-TO DOWNGRADED-REFERENCES X-SPAM-STATUS X-SPAM-FLAG X-SPAM-SCORE X-SPAM-LEVEL X-SPAM X-SPAMD-RESULT X-RSPAMD-SCORE X-RSPAMD-ACTION X-MS-EXCHANGE-ORGANIZATION-SCL X-FOREFRONT-ANTISPAM-REPORT X-SPAM-VERDICT AUTHENTICATION-RESULTS)]";

/// Extensions beyond IMAP4rev1 that the app uses where a server has them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Extensions {
    /// RFC 7162: per-message change counters (MODSEQ) and CHANGEDSINCE.
    pub(crate) condstore: bool,
    /// Gmail's X-GM-EXT-1, including permanent message ids and labels.
    pub(crate) gmail: bool,
    /// RFC 6851: atomic moves (UID MOVE).
    pub(crate) moves: bool,
    /// RFC 4315: UID EXPUNGE, removing only the messages named.
    pub(crate) uidplus: bool,
    /// RFC 2177: the server tells the session about new mail (IDLE).
    pub(crate) idle: bool,
    /// RFC 2342: where personal folders go (NAMESPACE).
    pub(crate) namespace: bool,
    /// RFC 9208 (2087): storage limits (GETQUOTAROOT).
    pub(crate) quota: bool,
    /// RFC 9208 §4.1: limits may be set (SETQUOTA), by those allowed
    /// (QUOTASET).
    pub(crate) quota_set: bool,
    /// RFC 9208 §4.2: how many messages are marked \\Deleted (STATUS
    /// DELETED: with QUOTA=RES-MESSAGE, and in IMAP4rev2's base) and the
    /// storage they take (DELETED-STORAGE: with QUOTA=RES-STORAGE).
    pub(crate) status_deleted: bool,
    pub(crate) status_deleted_storage: bool,
    /// RFC 4314 (2086): access rights (MYRIGHTS).
    pub(crate) acl: bool,
    /// RFC 6154: standard folders marked by role in LIST.
    pub(crate) special_use: bool,
    /// RFC 7889: the largest message the server accepts (APPENDLIMIT).
    pub(crate) append_limit: Option<u64>,
    /// RFC 7889 §3: APPENDLIMIT listed without a number: each mailbox says
    /// its own, in STATUS.
    pub(crate) append_limit_status: bool,
    /// RFC 7162: removed UIDs reported on SELECT (VANISHED), QRESYNC.
    pub(crate) qresync: bool,
    /// RFC 4731: compact search results (ESEARCH, `RETURN (ALL)`).
    pub(crate) esearch: bool,
    /// RFC 5256: server-side ordering (SORT), and the best of the threading
    /// algorithms the server lists (`THREAD=REFS`, `THREAD=REFERENCES`,
    /// `THREAD=ORDEREDSUBJECT`).
    pub(crate) sort: bool,
    pub(crate) thread: Option<super::imap_ext::Threading>,
    /// RFC 6855: UTF-8 mailbox names and headers (UTF8=ACCEPT).
    pub(crate) utf8_accept: bool,
    /// RFC 5161: ENABLE, needed for QRESYNC and UTF8=ACCEPT.
    pub(crate) enable: bool,
    /// RFC 5465: changes in every mailbox over one connection (NOTIFY).
    pub(crate) notify: bool,
    /// RFC 5464: annotations on mailboxes and the server (METADATA).
    pub(crate) metadata: bool,
    /// RFC 8474: permanent message and thread ids (OBJECTID).
    pub(crate) objectid: bool,
    /// OBJECTID+ (draft-ietf-mailmaint-imap-objectid-bis) without
    /// OBJECTID, and whether it was turned on (`imap_objectid`), which
    /// gives what `objectid` says too.
    pub(crate) offers_objectid_plus: bool,
    pub(crate) objectid_plus: bool,
    /// RFC 8970: a short preview of each message (PREVIEW).
    pub(crate) preview: bool,
    /// RFC 8514: when a message was saved in its mailbox (SAVEDATE).
    pub(crate) savedate: bool,
    /// RFC 3516: parts decoded by the server (BINARY).
    pub(crate) binary: bool,
    /// RFC 7888: literals that need no go-ahead (LITERAL+ or LITERAL-).
    pub(crate) literal_plus: bool,
    /// Only LITERAL- (RFC 7888 §5, and IMAP4rev2's base): such literals
    /// may be at most 4096 bytes.
    pub(crate) literal_minus: bool,
    /// RFC 6855 §7: the server takes only UTF-8 (UTF8=ONLY).
    pub(crate) utf8_only: bool,
    /// RFC 5464: server annotations (METADATA-SERVER), which needn't come
    /// with mailbox ones (`metadata`).
    pub(crate) metadata_server: bool,
    /// RFC 5258: LIST with selection and RETURN options (LIST-EXTENDED).
    pub(crate) list_extended: bool,
    /// RFC 9051: the server speaks only IMAP4rev2, whose base protocol has
    /// MOVE, UIDPLUS, ESEARCH, NAMESPACE, SPECIAL-USE, LIST-STATUS… without
    /// listing them (they are set here too), and answers SEARCH with
    /// ESEARCH.
    pub(crate) rev2: bool,
    /// RFC 5819: folder counts in the listing (LIST … RETURN (STATUS)).
    pub(crate) list_status: bool,
    /// RFC 9394: results a page at a time (PARTIAL).
    pub(crate) partial: bool,
    /// RFC 9586: messages named by UID alone, once enabled (UIDONLY).
    pub(crate) uidonly: bool,
    /// RFC 10022: the UID ranges of a mailbox's batches of messages, its
    /// newest first (UIDBATCHES).
    pub(crate) uid_batches: bool,
    /// RFC 3691: leaving a mailbox without expunging it (UNSELECT).
    pub(crate) unselect: bool,
    /// RFC 8508: a message replaced by a new version in one step (REPLACE).
    pub(crate) replace: bool,
    /// RFC 3502: several messages in one APPEND (MULTIAPPEND).
    pub(crate) multiappend: bool,
    /// RFC 4469: a message put together from parts of others (CATENATE).
    pub(crate) catenate: bool,
    /// RFC 4467: URLs that let another server read a message (URLAUTH).
    pub(crate) urlauth: bool,
    /// RFC 6154: making a folder for a role (CREATE … (USE (\\Sent))).
    pub(crate) create_special_use: bool,
    /// RFC 8438: mailbox sizes in STATUS (STATUS=SIZE).
    pub(crate) status_size: bool,
    /// RFC 5182: a search's result kept for the next command ($).
    pub(crate) searchres: bool,
    /// RFC 7889's APPENDLIMIT and others aside: Gmail's own search language
    /// (X-GM-RAW), from X-GM-EXT-1.
    pub(crate) gmail_raw: bool,
    /// The server lists IMAP4rev2 beside IMAP4rev1: a session may ENABLE
    /// rev2 (RFC 9051 §6.3.1), and then has its folded-in extensions.
    pub(crate) offers_rev2: bool,
    /// RFC 5032: YOUNGER and OLDER search keys (WITHIN).
    pub(crate) within: bool,
    /// RFC 6203: approximate matching (SEARCH=FUZZY).
    pub(crate) fuzzy: bool,
    /// RFC 5267: SORT with ESEARCH's RETURN (ESORT), so a sorted search can
    /// ask for one page (PARTIAL) and a count.
    pub(crate) esort: bool,
    /// RFC 5267: searches (CONTEXT=SEARCH) and sorts (CONTEXT=SORT) whose
    /// results the server keeps current with ADDTO and REMOVEFROM
    /// (`RETURN (UPDATE)`, ended by CANCELUPDATE).
    pub(crate) context_search: bool,
    pub(crate) context_sort: bool,
    /// RFC 5259: body parts converted by the server (CONVERT), on a server
    /// that also has BINARY, as RFC 5259 §3 requires.
    pub(crate) convert: bool,
    /// RFC 7377: one ESEARCH across several mailboxes (MULTISEARCH).
    pub(crate) multisearch: bool,
    /// RFC 9585: progress reports for long commands (INPROGRESS), kept
    /// alive rather than timed out.
    pub(crate) inprogress: bool,
    /// RFC 9698: the server says which JMAP server has the same mail
    /// (JMAPACCESS).
    pub(crate) jmapaccess: bool,
    /// The server snoozes mail itself (UID SNOOZE,
    /// draft-ietf-extra-email-snooze §3).
    pub(crate) snooze: bool,
    /// RFC 9738: the most messages one command may name (MESSAGELIMIT=),
    /// or one COPY or APPEND (SAVELIMIT=).
    pub(crate) message_limit: Option<u32>,
    pub(crate) save_limit: Option<u32>,
    /// RFC 8440: each folder's rights with the listing (LIST-MYRIGHTS).
    pub(crate) list_myrights: bool,
    /// RFC 9590: annotations with the listing (LIST-METADATA).
    pub(crate) list_metadata: bool,
    /// RFC 8437: signing out without disconnecting (UNAUTHENTICATE).
    pub(crate) unauthenticate: bool,
    /// RFC 5957: sorting by the names shown (SORT=DISPLAY).
    pub(crate) sort_display: bool,
    /// RFC 5255: replies in the person's language (LANGUAGE), and the
    /// Unicode comparator for searches (I18NLEVEL=2).
    pub(crate) language: bool,
    pub(crate) i18n_comparator: bool,
    /// RFC 5466: named searches kept on the server (FILTERS).
    pub(crate) filters: bool,
    /// RFC 5524: URLFETCH of decoded parts (URLAUTH=BINARY).
    pub(crate) urlauth_binary: bool,
    /// RFC 2193: mailboxes on other servers (MAILBOX-REFERRALS).
    pub(crate) mailbox_referrals: bool,
    /// RFC 5257: per-message annotations (ANNOTATE-EXPERIMENT-1).
    pub(crate) annotate: bool,
    /// RFC 6785: Sieve scripts run on mailboxes' events (IMAPSIEVE=).
    pub(crate) imapsieve: bool,
}
/// Whether the IMAP parser reads STATUS=SIZE replies. Picacho reads
/// replies itself, so one it can't read fails only the command that asked.
pub(crate) fn reads_status_size() -> bool {
    parses_as_data(b"* STATUS INBOX (SIZE 1)\r\n")
}
/// Whether the IMAP parser reads APPENDLIMIT in STATUS replies (RFC 7889
/// §4; Picacho-Patches' imap-codec 0005).
pub(crate) fn reads_status_appendlimit() -> bool {
    parses_as_data(b"* STATUS INBOX (APPENDLIMIT 1)\r\n")
}
fn parses_as_data(response: &[u8]) -> bool {
    use imap_codec::{ResponseCodec, decode::Decoder};
    matches!(
        ResponseCodec::new().decode(response),
        Ok((rest, Response::Data(_))) if rest.is_empty()
    )
}
/// APPENDLIMIT in a STATUS reply: `* STATUS "Sent" (APPENDLIMIT 1048576)`.
/// `Some(None)` where it says NIL (no limit there), `None` where it
/// doesn't say.
pub(crate) fn status_append_limit(heard: &[u8]) -> Option<Option<u64>> {
    let text = String::from_utf8_lossy(heard);
    text.lines().find_map(|line| {
        let rest = line.strip_prefix("* ")?;
        if !rest.get(..7)?.eq_ignore_ascii_case("STATUS ") {
            return None;
        }
        // The list is the line's last parenthesized group.
        let open = rest.rfind('(')?;
        let list = rest[open + 1..].trim_end().strip_suffix(')')?;
        let words: Vec<&str> = list.split_ascii_whitespace().collect();
        let value = words
            .chunks(2)
            .find(|c| c.len() == 2 && c[0].eq_ignore_ascii_case("APPENDLIMIT"))?[1];
        if value.eq_ignore_ascii_case("NIL") {
            Some(None)
        } else {
            value.parse().ok().map(Some)
        }
    })
}
/// Whether the IMAP parser reads STATUS's DELETED and DELETED-STORAGE
/// (RFC 9208 §4.2).
pub(crate) fn reads_status_deleted() -> bool {
    parses_as_data(b"* STATUS INBOX (DELETED 1 DELETED-STORAGE 2)\r\n")
}
/// Whether GENURLAUTH replies are read. They are, as text
/// (`other_lines`), whatever the parser makes of them.
pub(crate) fn reads_urlauth() -> bool {
    true
}
/// Whether CONVERT's replies are read. They are, as text, whatever the
/// parser makes of them.
pub(crate) fn reads_convert() -> bool {
    true
}
pub(crate) fn extensions(session: &mut ImapSession) -> Result<Extensions> {
    let caps = session.capabilities()?;
    let atoms: Vec<&str> = caps.iter().collect();
    let with = |prefix: &str| {
        atoms.iter().find_map(|a| {
            a.get(..prefix.len())
                .filter(|p| p.eq_ignore_ascii_case(prefix))
                .map(|_| &a[prefix.len()..])
        })
    };
    let append_limit = with("APPENDLIMIT=").and_then(|n| n.parse::<u64>().ok());
    // A server that speaks only IMAP4rev2 runs its sessions as rev2 from
    // the start, with its folded-in extensions. One offering IMAP4rev1 too
    // starts rev1, with what it lists, until ENABLE IMAP4rev2 (`enable`,
    // then `Extensions::as_rev2`).
    let rev2 = caps.has_str("IMAP4rev2") && !caps.has_str("IMAP4rev1");
    let offers_rev2 = caps.has_str("IMAP4rev2") && caps.has_str("IMAP4rev1");
    Ok(Extensions {
        condstore: caps.has_str("CONDSTORE"),
        gmail: caps.has_str("X-GM-EXT-1"),
        moves: rev2 || caps.has_str("MOVE"),
        uidplus: rev2 || caps.has_str("UIDPLUS"),
        idle: rev2 || caps.has_str("IDLE"),
        namespace: rev2 || caps.has_str("NAMESPACE"),
        quota: caps.has_str("QUOTA") || with("QUOTA=").is_some(),
        quota_set: caps.has_str("QUOTASET"),
        status_deleted: rev2 || caps.has_str("QUOTA=RES-MESSAGE"),
        status_deleted_storage: caps.has_str("QUOTA=RES-STORAGE"),
        acl: caps.has_str("ACL"),
        special_use: rev2 || caps.has_str("SPECIAL-USE"),
        append_limit,
        append_limit_status: atoms.iter().any(|a| a.eq_ignore_ascii_case("APPENDLIMIT")),
        qresync: caps.has_str("QRESYNC"),
        esearch: rev2 || caps.has_str("ESEARCH"),
        sort: caps.has_str("SORT"),
        thread: super::imap_ext::Threading::best(|name| caps.has_str(name)),
        utf8_accept: caps.has_str("UTF8=ACCEPT") || caps.has_str("UTF8=ONLY"),
        enable: rev2 || caps.has_str("ENABLE"),
        notify: caps.has_str("NOTIFY"),
        metadata: caps.has_str("METADATA"),
        // METADATA has the server's annotations too (RFC 5464 §1).
        metadata_server: caps.has_str("METADATA") || caps.has_str("METADATA-SERVER"),
        list_extended: rev2 || caps.has_str("LIST-EXTENDED"),
        utf8_only: caps.has_str("UTF8=ONLY"),
        literal_minus: !caps.has_str("LITERAL+") && (rev2 || caps.has_str("LITERAL-")),
        objectid: caps.has_str("OBJECTID"),
        offers_objectid_plus: caps.has_str("OBJECTID+") && !caps.has_str("OBJECTID"),
        objectid_plus: false,
        preview: caps.has_str("PREVIEW"),
        savedate: caps.has_str("SAVEDATE"),
        binary: rev2 || caps.has_str("BINARY"),
        literal_plus: rev2 || caps.has_str("LITERAL+") || caps.has_str("LITERAL-"),
        rev2,
        list_status: rev2 || caps.has_str("LIST-STATUS"),
        unselect: rev2 || caps.has_str("UNSELECT"),
        replace: caps.has_str("REPLACE"),
        multiappend: caps.has_str("MULTIAPPEND"),
        catenate: caps.has_str("CATENATE"),
        urlauth: caps.has_str("URLAUTH"),
        create_special_use: caps.has_str("CREATE-SPECIAL-USE"),
        status_size: rev2 || caps.has_str("STATUS=SIZE"),
        searchres: rev2 || caps.has_str("SEARCHRES"),
        gmail_raw: caps.has_str("X-GM-EXT-1"),
        partial: caps.has_str("PARTIAL"),
        uidonly: caps.has_str("UIDONLY"),
        uid_batches: caps.has_str("UIDBATCHES"),
        offers_rev2,
        within: caps.has_str("WITHIN"),
        fuzzy: caps.has_str("SEARCH=FUZZY"),
        esort: caps.has_str("ESORT"),
        // CONTEXT=SORT names SORT's extended syntax (RFC 5267 §4.1).
        context_search: caps.has_str("CONTEXT=SEARCH") && (rev2 || caps.has_str("ESEARCH")),
        context_sort: caps.has_str("CONTEXT=SORT") && caps.has_str("SORT"),
        convert: caps.has_str("CONVERT") && (rev2 || caps.has_str("BINARY")) && reads_convert(),
        multisearch: caps.has_str("MULTISEARCH"),
        inprogress: caps.has_str("INPROGRESS"),
        jmapaccess: caps.has_str("JMAPACCESS"),
        snooze: caps.has_str("SNOOZE"),
        message_limit: with("MESSAGELIMIT=")
            .and_then(|n| n.parse().ok())
            .filter(|n| *n > 0),
        save_limit: with("SAVELIMIT=")
            .or_else(|| with("MESSAGELIMIT="))
            .and_then(|n| n.parse().ok())
            .filter(|n| *n > 0),
        list_myrights: caps.has_str("LIST-MYRIGHTS") && caps.has_str("ACL"),
        list_metadata: caps.has_str("LIST-METADATA"),
        unauthenticate: caps.has_str("UNAUTHENTICATE"),
        sort_display: caps.has_str("SORT=DISPLAY"),
        language: caps.has_str("LANGUAGE"),
        i18n_comparator: caps.has_str("I18NLEVEL=2"),
        filters: caps.has_str("FILTERS"),
        urlauth_binary: caps.has_str("URLAUTH=BINARY"),
        mailbox_referrals: caps.has_str("MAILBOX-REFERRALS"),
        annotate: caps.has_str("ANNOTATE-EXPERIMENT-1"),
        imapsieve: with("IMAPSIEVE=").is_some(),
    })
}
impl Extensions {
    /// What a session has once ENABLE IMAP4rev2 succeeded: rev2's base
    /// protocol folds these in (RFC 9051 Appendix E).
    pub(crate) fn as_rev2(mut self) -> Self {
        self.rev2 = true;
        self.moves = true;
        self.uidplus = true;
        self.idle = true;
        self.namespace = true;
        self.special_use = true;
        self.esearch = true;
        self.enable = true;
        self.binary = true;
        // rev2 has LITERAL- (RFC 9051 §4.3), not unbounded LITERAL+.
        if !self.literal_plus {
            self.literal_minus = true;
        }
        self.literal_plus = true;
        self.list_extended = true;
        self.list_status = true;
        self.unselect = true;
        self.status_size = true;
        self.searchres = true;
        self.status_deleted = true;
        self
    }
}

/// The untagged lines of an extension's reply that start with `name`, as
/// text after it (NAMESPACE, QUOTA…), however the parser reads them. A
/// line's literals are kept whole (`{n}`, CRLF, then n bytes), as
/// [`tokens`] reads them; one whose bytes aren't UTF-8 has them replaced
/// (see [`lossy_reply`]).
pub(crate) fn other_lines<'a>(data: &'a [u8], name: &str) -> Result<Vec<Cow<'a, str>>> {
    let mut out = Vec::new();
    for line in untagged_replies(data) {
        let named = line
            .get(..name.len())
            .is_some_and(|n| n.eq_ignore_ascii_case(name))
            && line[name.len()..].chars().next().is_none_or(|c| c == ' ');
        if !named {
            continue;
        }
        out.push(match line {
            Cow::Borrowed(line) => Cow::Borrowed(line[name.len()..].trim_start()),
            Cow::Owned(line) => Cow::Owned(line[name.len()..].trim_start().to_owned()),
        });
    }
    Ok(out)
}
/// The literal announced at the end of `line` (`{n}`, `{n+}` or literal8's
/// `~{n}`, before its CRLF): where the announcement starts, and the
/// literal's size.
fn announced_literal(line: &[u8]) -> Option<(usize, usize)> {
    let body = line.strip_suffix(b"\r\n")?.strip_suffix(b"}")?;
    let open = body.iter().rposition(|b| *b == b'{')?;
    let digits = &body[open + 1..];
    let digits = digits.strip_suffix(b"+").unwrap_or(digits);
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let n = std::str::from_utf8(digits).ok()?.parse().ok()?;
    let start = if open > 0 && body[open - 1] == b'~' {
        open - 1
    } else {
        open
    };
    Some((start, n))
}
/// A reply as text, where its bytes may not all be UTF-8 (a literal can
/// carry any octet; RFC 9051 §4.3): bad bytes are replaced with U+FFFD, and
/// each literal announced anew with the size of what it became, so
/// [`tokens`] still finds where it ends. Borrowed where nothing changes.
pub(crate) fn lossy_reply(bytes: &[u8]) -> Cow<'_, str> {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(bytes.len() + 16);
    let mut at = 0;
    while at < bytes.len() {
        let end = memchr::memchr(b'\n', &bytes[at..]).map_or(bytes.len(), |p| at + p + 1);
        let line = &bytes[at..end];
        match announced_literal(line) {
            Some((open, n)) if n <= bytes.len() - end => {
                out.push_str(&String::from_utf8_lossy(&line[..open]));
                let data = String::from_utf8_lossy(&bytes[end..end + n]);
                out.push_str(&format!("{{{}}}\r\n", data.len()));
                out.push_str(&data);
                at = end + n;
            }
            _ => {
                out.push_str(&String::from_utf8_lossy(line));
                at = end;
            }
        }
    }
    Cow::Owned(out)
}
/// The untagged responses in a command's reply, each whole with its
/// literals and the lines they span, as text (see [`lossy_reply`]):
/// framed by their literals' sizes, not parsed, for replies the parser
/// has no model of. Tagged and continuation lines are left out.
pub(crate) fn untagged_replies(data: &[u8]) -> Vec<Cow<'_, str>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < data.len() {
        let start = at;
        // A response's lines, each ending with a literal, then its last.
        loop {
            let end = memchr::memchr(b'\n', &data[at..]).map_or(data.len(), |p| at + p + 1);
            match announced_literal(&data[at..end]) {
                Some((_, n)) if data[start..].starts_with(b"* ") => {
                    at = end.saturating_add(n).min(data.len());
                }
                _ => {
                    at = end;
                    break;
                }
            }
            if at >= data.len() {
                break;
            }
        }
        let response = &data[start..at];
        if let Some(rest) = response.strip_prefix(b"* ") {
            let rest = rest
                .strip_suffix(b"\r\n")
                .or_else(|| rest.strip_suffix(b"\n"))
                .unwrap_or(rest);
            out.push(lossy_reply(rest));
        }
    }
    out
}
/// Words, quoted strings, NIL and parentheses in an extension's reply.
#[derive(Debug, PartialEq)]
pub(crate) enum Token {
    Open,
    Close,
    Nil,
    Text(String),
}
pub(crate) fn tokens(line: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            ' ' => {
                chars.next();
            }
            '(' => {
                chars.next();
                out.push(Token::Open);
            }
            ')' => {
                chars.next();
                out.push(Token::Close);
            }
            '"' => {
                chars.next();
                let mut text = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => text.extend(chars.next()),
                        '"' => break,
                        c => text.push(c),
                    }
                }
                out.push(Token::Text(text));
            }
            // literal8's `~{n}` (RFC 3516 §4.2): a literal, read as one.
            '~' if chars.clone().nth(1) == Some('{') => {
                chars.next();
            }
            // A literal (`{n}` then CRLF then n bytes; RFC 9051 §4.3), as
            // the reply's lines keep it: its bytes are the string.
            '{' => {
                let mut digits = String::new();
                let mut probe = chars.clone();
                probe.next();
                while let Some(&d) = probe.peek() {
                    if d.is_ascii_digit() || d == '+' {
                        digits.push(d);
                        probe.next();
                    } else {
                        break;
                    }
                }
                let n = digits.trim_end_matches('+').parse::<usize>().ok();
                if probe.next() == Some('}')
                    && let Some(n) = n
                {
                    // The line break after it, then the literal's bytes.
                    if probe.peek() == Some(&'\r') {
                        probe.next();
                    }
                    if probe.peek() == Some(&'\n') {
                        probe.next();
                    }
                    let mut text = String::new();
                    let mut bytes = 0;
                    while bytes < n {
                        let Some(c) = probe.next() else { break };
                        bytes += c.len_utf8();
                        text.push(c);
                    }
                    chars = probe;
                    out.push(Token::Text(text));
                } else {
                    let mut word = String::new();
                    while let Some(&c) = chars.peek() {
                        if matches!(c, ' ' | '(' | ')') {
                            break;
                        }
                        word.push(c);
                        chars.next();
                    }
                    out.push(Token::Text(word));
                }
            }
            _ => {
                let mut word = String::new();
                while let Some(&c) = chars.peek() {
                    if matches!(c, ' ' | '(' | ')') {
                        break;
                    }
                    word.push(c);
                    chars.next();
                }
                out.push(if word.eq_ignore_ascii_case("NIL") {
                    Token::Nil
                } else {
                    Token::Text(word)
                });
            }
        }
    }
    out
}
/// One namespace from a NAMESPACE reply (RFC 2342 §5): where its
/// mailboxes start, and its own hierarchy delimiter (NIL for a flat one).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Namespace {
    pub(crate) prefix: String,
    pub(crate) delimiter: Option<String>,
}
/// A NAMESPACE reply's three groups: personal, other users', shared.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Namespaces {
    pub(crate) personal: Vec<Namespace>,
    pub(crate) other_users: Vec<Namespace>,
    pub(crate) shared: Vec<Namespace>,
}
impl Namespaces {
    /// Where new folders go: the first personal namespace's prefix (RFC
    /// 2342 §5: the first is the default), if the server says.
    pub(crate) fn default_prefix(&self) -> Option<String> {
        self.personal.first().map(|n| n.prefix.clone())
    }
    /// Its prefixes in the form the cache keeps names, from a session's
    /// (`cache_name`), as `default_prefix` and `listed_apart` give them.
    pub(crate) fn cached(mut self, utf8: bool) -> Self {
        for n in self
            .personal
            .iter_mut()
            .chain(&mut self.other_users)
            .chain(&mut self.shared)
        {
            n.prefix = super::imap_ext::cache_name(&n.prefix, utf8);
        }
        self
    }
    /// The prefixes listed apart from the rest: personal namespaces after
    /// the first, other users' and shared ones.
    pub(crate) fn listed_apart(&self) -> Vec<String> {
        self.personal
            .iter()
            .skip(1)
            .chain(&self.other_users)
            .chain(&self.shared)
            .map(|n| n.prefix.clone())
            .collect()
    }
}
/// A NAMESPACE reply: `(("" "/")("#mh/" "/")) (("~" "/")) NIL`. Each group
/// is NIL or a list of (prefix delimiter extension…).
fn parse_namespaces(line: &str) -> Namespaces {
    let tokens = tokens(line);
    let mut groups: Vec<Vec<Namespace>> = Vec::new();
    let mut i = 0;
    while i < tokens.len() && groups.len() < 3 {
        match &tokens[i] {
            Token::Nil => {
                groups.push(Vec::new());
                i += 1;
            }
            Token::Open => {
                let mut depth = 0;
                let mut group = Vec::new();
                while i < tokens.len() {
                    match &tokens[i] {
                        Token::Open => {
                            depth += 1;
                            if depth == 2
                                && let Some(Token::Text(prefix)) = tokens.get(i + 1)
                            {
                                let delimiter = match tokens.get(i + 2) {
                                    Some(Token::Text(d)) => Some(d.clone()),
                                    _ => None,
                                };
                                // A prefix sent as a literal may hold a
                                // line break or NUL, which no mailbox name
                                // Picacho sends can: such a namespace is
                                // read but can't be used, so it is left out.
                                let unusable = |s: &str| s.contains(['\r', '\n', '\0']);
                                if !unusable(prefix) && !delimiter.as_deref().is_some_and(unusable)
                                {
                                    group.push(Namespace {
                                        prefix: prefix.clone(),
                                        delimiter,
                                    });
                                }
                            }
                        }
                        Token::Close => {
                            depth -= 1;
                            if depth == 0 {
                                i += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                }
                groups.push(group);
            }
            _ => i += 1,
        }
    }
    let mut groups = groups.into_iter();
    Namespaces {
        personal: groups.next().unwrap_or_default(),
        other_users: groups.next().unwrap_or_default(),
        shared: groups.next().unwrap_or_default(),
    }
}
/// The server's namespaces (NAMESPACE, RFC 2342).
pub(crate) fn namespaces(session: &mut ImapSession) -> Result<Namespaces> {
    let data = session.run_command_and_read_response("NAMESPACE")?;
    let lines = other_lines(&data, "NAMESPACE")?;
    Ok(lines
        .first()
        .map(|line| parse_namespaces(line))
        .unwrap_or_default())
}
/// How much of a mailbox's storage is used and allowed, in KiB.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Quota {
    pub used_kib: u64,
    pub limit_kib: u64,
    /// Messages kept and allowed (RFC 9208 §5.2's MESSAGE), where the
    /// server limits their number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messages: Option<(u64, u64)>,
    /// Storage that deleted mail still takes and allows, in KiB (RFC 9208
    /// §5.5's DELETED-STORAGE): what emptying deleted mail would free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_kib: Option<(u64, u64)>,
}
impl Quota {
    /// How full it is, 0 to 1 and more: the fuller of storage and messages.
    pub fn share(&self) -> f64 {
        let storage = self.used_kib as f64 / self.limit_kib.max(1) as f64;
        let messages = self
            .messages
            .map_or(0., |(used, limit)| used as f64 / limit.max(1) as f64);
        if self.limit_kib == 0 {
            messages
        } else {
            storage.max(messages)
        }
    }
}
/// A QUOTA reply's resources (RFC 9208 §5): `"" (STORAGE 10 512 MESSAGE
/// 4 1000 DELETED-STORAGE 2 512)`. STORAGE, MESSAGE and DELETED-STORAGE
/// are kept; others (MAILBOX, ANNOTATION-STORAGE…) aren't about mail.
fn storage_quota(line: &str) -> Option<Quota> {
    let tokens = tokens(line);
    let start = tokens.iter().position(|t| *t == Token::Open)?;
    let words: Vec<&str> = tokens[start + 1..]
        .iter()
        .take_while(|t| **t != Token::Close)
        .filter_map(|t| match t {
            Token::Text(w) => Some(w.as_str()),
            _ => None,
        })
        .collect();
    let mut quota = Quota::default();
    let mut any = false;
    for c in words.chunks(3) {
        let [resource, used, limit] = c else { continue };
        let (Ok(used), Ok(limit)) = (used.parse::<u64>(), limit.parse::<u64>()) else {
            continue;
        };
        match resource.to_ascii_uppercase().as_str() {
            "STORAGE" => (quota.used_kib, quota.limit_kib) = (used, limit),
            "MESSAGE" => quota.messages = Some((used, limit)),
            "DELETED-STORAGE" => quota.deleted_kib = Some((used, limit)),
            _ => continue,
        }
        any = true;
    }
    any.then_some(quota)
}
/// The account's storage quota, if the server limits it. The inbox's
/// quota roots (GETQUOTAROOT) come first; other roots whose STORAGE the
/// server reports for `mailboxes` (a separate archive's limit, say) count
/// too, and the fullest is shown, since that is the one about to refuse
/// mail.
/// `mailboxes` are quoted as the session takes them.
pub(crate) fn quota_of(session: &mut ImapSession, mailboxes: &[String]) -> Result<Option<Quota>> {
    let data = session.run_command_and_read_response("GETQUOTAROOT INBOX")?;
    let mut found: Vec<Quota> = quotas_in(&data)?;
    for mailbox in mailboxes {
        match session.run_command_and_read_response(format!("GETQUOTAROOT {mailbox}")) {
            Ok(data) => found.extend(quotas_in(&data)?),
            // A folder without quotas of its own, or not allowed.
            Err(ImapError::No(_) | ImapError::Bad(_)) => {}
            Err(e) => return Err(e.into()),
        }
    }
    found.dedup();
    Ok(found
        .into_iter()
        .max_by(|a, b| a.share().total_cmp(&b.share())))
}
fn quotas_in(data: &[u8]) -> Result<Vec<Quota>> {
    Ok(named_quotas_in(data)?.into_iter().map(|(_, q)| q).collect())
}
/// The QUOTA lines of a reply, each with its root's name (RFC 9208
/// §5.1: `QUOTA "root" (STORAGE 10 512)`).
fn named_quotas_in(data: &[u8]) -> Result<Vec<(String, Quota)>> {
    Ok(other_lines(data, "QUOTA")?
        .into_iter()
        // QUOTAROOT lines start with "QUOTA" too; they have no list.
        .filter(|line| !line.to_ascii_uppercase().starts_with("ROOT"))
        .filter_map(|line| {
            let name = match tokens(&line).into_iter().next()? {
                Token::Text(name) => name,
                _ => return None,
            };
            Some((name, storage_quota(&line)?))
        })
        .collect())
}
/// The most quota roots read for one mailbox: servers have one or two.
const MAX_QUOTA_ROOTS: usize = 16;
/// A quota root (RFC 9208 §3): a name, and the limits on what the
/// mailboxes under it hold together, where it has any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuotaRoot {
    pub name: String,
    pub quota: Option<Quota>,
}
/// The quota roots of `mailbox` (quoted as the session takes it), each
/// with its limits (GETQUOTAROOT, RFC 9208 §4.3); a root the reply names
/// without its limits is asked for them alone (GETQUOTA, §4.2). At most
/// `MAX_QUOTA_ROOTS`.
pub(crate) fn quota_roots(session: &mut ImapSession, mailbox: &str) -> Result<Vec<QuotaRoot>> {
    ensure!(
        !mailbox.contains(['\r', '\n']),
        t!("sync-imap-invalid-mailbox-name-from-the-server")
    );
    let data = session.run_command_and_read_response(format!("GETQUOTAROOT {mailbox}"))?;
    let quotas = named_quotas_in(&data)?;
    let mut roots: Vec<QuotaRoot> = Vec::new();
    for line in other_lines(&data, "QUOTAROOT")? {
        // The mailbox first, then its roots.
        for name in tokens(&line).into_iter().skip(1) {
            let Token::Text(name) = name else { continue };
            if roots.len() < MAX_QUOTA_ROOTS && !roots.iter().any(|r| r.name == name) {
                roots.push(QuotaRoot { name, quota: None });
            }
        }
    }
    for root in &mut roots {
        root.quota = match quotas.iter().find(|(name, _)| *name == root.name) {
            Some((_, quota)) => Some(*quota),
            None => get_quota(session, &root.name)?,
        };
    }
    Ok(roots)
}
/// The limits of the quota root `root` (GETQUOTA, RFC 9208 §4.2); `None`
/// where it has none of storage or messages, or the server won't say.
pub(crate) fn get_quota(session: &mut ImapSession, root: &str) -> Result<Option<Quota>> {
    let data = match session.run_command_and_read_response(format!("GETQUOTA {}", quote(root)?)) {
        Ok(data) => data,
        Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    Ok(named_quotas_in(&data)?
        .into_iter()
        .find(|(name, _)| name == root)
        .map(|(_, quota)| quota))
}
/// Sets the quota root `root`'s limits (SETQUOTA, RFC 9208 §4.1, which
/// QUOTASET servers take from those allowed): `limits` are resources
/// (`STORAGE` in KiB, `MESSAGE`) and their new limits; any the root had
/// that aren't listed are lifted.
pub(crate) fn set_quota(
    session: &mut ImapSession,
    root: &str,
    limits: &[(&str, u64)],
) -> Result<()> {
    debug_assert!(
        limits
            .iter()
            .all(|(r, _)| !r.is_empty() && r.bytes().all(|b| b.is_ascii_uppercase() || b == b'-'))
    );
    let list: Vec<String> = limits.iter().map(|(r, n)| format!("{r} {n}")).collect();
    session.run_command_and_check_ok(format!("SETQUOTA {} ({})", quote(root)?, list.join(" ")))?;
    Ok(())
}
/// Where the same mail is over JMAP (GETJMAPACCESS, RFC 9698): the
/// session URL, if the server says.
pub(crate) fn jmap_access(session: &mut ImapSession) -> Result<Option<String>> {
    let data = match session.run_command_and_read_response("GETJMAPACCESS") {
        Ok(data) => data,
        Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    Ok(other_lines(&data, "JMAPACCESS")?
        .into_iter()
        .find_map(|line| match tokens(&line).first() {
            Some(Token::Text(url)) if url.starts_with("https://") => Some(url.clone()),
            _ => None,
        }))
}
/// What this sign-in may do in a mailbox (MYRIGHTS), as RFC 4314 letters.
pub(crate) fn my_rights(session: &mut ImapSession, mailbox: &str) -> Result<Option<String>> {
    let data = match session.run_command_and_read_response(format!("MYRIGHTS {}", quote(mailbox)?))
    {
        Ok(data) => data,
        // Not every mailbox answers (shared or virtual ones); no answer is
        // no restriction known.
        Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    Ok(other_lines(&data, "MYRIGHTS")?
        .first()
        .and_then(|line| match tokens(line).as_slice() {
            [_, Token::Text(rights)] => Some(rights.clone()),
            _ => None,
        }))
}
/// Who may do what in a mailbox (GETACL, RFC 4314 §3.3): each identifier
/// ("anyone", a user, or one negated with "-") with its rights' letters.
pub(crate) fn get_acl(session: &mut ImapSession, mailbox: &str) -> Result<Vec<(String, String)>> {
    let data = session.run_command_and_read_response(format!("GETACL {}", quote(mailbox)?))?;
    Ok(other_lines(&data, "ACL")?
        .into_iter()
        .flat_map(|line| acl_entries(&line))
        .collect())
}
/// `"INBOX" Fred rwipslxetad "-Bob" lr`: the mailbox, then pairs.
fn acl_entries(line: &str) -> Vec<(String, String)> {
    let words: Vec<String> = tokens(line)
        .into_iter()
        .filter_map(|t| match t {
            Token::Text(w) => Some(w),
            _ => None,
        })
        .collect();
    words
        .get(1..)
        .unwrap_or_default()
        .chunks(2)
        .filter_map(|c| match c {
            [who, rights] => Some((who.clone(), rights.clone())),
            _ => None,
        })
        .collect()
}
/// Gives `identifier` `rights` in a mailbox (SETACL, RFC 4314 §3.1):
/// letters to set, or with a leading `+` or `-`, to add or take away. A
/// name that isn't ASCII goes as `strings` say (UTF-8 quoted with
/// UTF8=ACCEPT, else a literal).
pub(crate) fn set_acl(
    session: &mut ImapSession,
    strings: &super::imap_ext::Strings<'_>,
    mailbox: &str,
    identifier: &str,
    rights: &str,
) -> Result<()> {
    ensure!(
        rights
            .trim_start_matches(['+', '-'])
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()),
        t!("sync-imap-rights-are-written-as-letters-rfc")
    );
    strings.run(
        session,
        &format!(
            "SETACL {} {} {}",
            quote(mailbox)?,
            strings.string(identifier)?,
            quote(rights)?
        ),
    )?;
    Ok(())
}
/// Takes `identifier`'s entry out of a mailbox's ACL (DELETEACL, RFC 4314
/// §3.2).
pub(crate) fn delete_acl(
    session: &mut ImapSession,
    strings: &super::imap_ext::Strings<'_>,
    mailbox: &str,
    identifier: &str,
) -> Result<()> {
    strings.run(
        session,
        &format!(
            "DELETEACL {} {}",
            quote(mailbox)?,
            strings.string(identifier)?
        ),
    )?;
    Ok(())
}
/// The rights `identifier` may be given in a mailbox (LISTRIGHTS, RFC
/// 4314 §3.4): those it always has, then the groups of letters that can
/// be granted (each group only together).
pub(crate) fn list_rights(
    session: &mut ImapSession,
    strings: &super::imap_ext::Strings<'_>,
    mailbox: &str,
    identifier: &str,
) -> Result<Option<(String, Vec<String>)>> {
    let data = strings.run(
        session,
        &format!(
            "LISTRIGHTS {} {}",
            quote(mailbox)?,
            strings.string(identifier)?
        ),
    )?;
    Ok(other_lines(&data, "LISTRIGHTS")?
        .first()
        .and_then(|line| listed_rights(line)))
}
/// `"~/Mail/saved" smith la r swicdkxte`: mailbox, identifier, required
/// rights, then each optional group.
fn listed_rights(line: &str) -> Option<(String, Vec<String>)> {
    let words: Vec<String> = tokens(line)
        .into_iter()
        .filter_map(|t| match t {
            Token::Text(w) => Some(w),
            Token::Nil => Some(String::new()),
            _ => None,
        })
        .collect();
    let required = words.get(2)?.clone();
    Some((required, words[3..].to_vec()))
}
/// Whether `rights` (from MYRIGHTS) lacks one of `needed`. RFC 2086's
/// older letters count too: c for creating (k), d for deleting (x, t, e).
pub(crate) fn lacks_rights(rights: &str, needed: &str) -> Option<char> {
    needed.chars().find(|r| {
        let older = match r {
            'k' => Some('c'),
            'x' | 't' | 'e' => Some('d'),
            _ => None,
        };
        !rights.contains(*r) && !older.is_some_and(|o| rights.contains(o))
    })
}
/// The keyword that pins a message to the top of its mailbox
/// (`manage::pins`). No registered IMAP keyword says so (RFC 5788's
/// registry); this is Picacho's, kept per mailbox as keywords are, and the
/// JMAP spelling (`$pinned`) is the same keyword in lower case.
pub const PINNED_KEYWORD: &str = "$Pinned";
/// Keywords that mark messages for mail apps and servers, not labels a
/// person set; these aren't shown.
const SYSTEM_KEYWORDS: [&str; 17] = [
    PINNED_KEYWORD,
    "$Forwarded",
    "$MDNSent",
    "$Junk",
    "$NotJunk",
    "Junk",
    "NonJunk",
    "NotJunk",
    "$Phishing",
    "$NotPhishing",
    "$SubmitPending",
    "$Submitted",
    "$HasAttachment",
    "$HasNoAttachment",
    "$AutoJunk",
    "$AutoNotJunk",
    "$Important",
];
/// Whether `k` marks messages for mail apps and servers rather than being
/// a label: one of `SYSTEM_KEYWORDS` or RFC 9979's (`manage::keywords`).
fn system_keyword(k: &str) -> bool {
    SYSTEM_KEYWORDS.iter().any(|s| s.eq_ignore_ascii_case(k))
        || crate::manage::keywords::Keywords::registered(k)
}
/// Whether a JMAP keyword is a label a person set: not IMAP's system flags
/// (`$seen`, `$flagged`, `$answered`, `$draft`, which JMAP spells as
/// keywords) nor a system keyword (`system_keyword`).
pub(crate) fn label_keyword(k: &str) -> bool {
    !["$seen", "$flagged", "$answered", "$draft", "$recent"]
        .iter()
        .any(|s| s.eq_ignore_ascii_case(k))
        && !system_keyword(k)
}
/// A label as an IMAP keyword: an atom, which can't hold spaces or IMAP's
/// special characters.
pub(crate) fn keyword(label: &str) -> Result<String> {
    let label = label.trim();
    ensure!(
        !label.is_empty(),
        t!("sync-imap-enter-a-name-for-the-label")
    );
    ensure!(
        label.bytes().all(|b| b > b' '
            && b < 0x7f
            && !matches!(
                b,
                b'(' | b')' | b'{' | b'}' | b'%' | b'*' | b'"' | b'\\' | b']'
            )),
        t!(
            "sync-imap-labels-on-this-server-cant-contain",
            suggestion = label
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || "-_.$".contains(c) {
                    c
                } else {
                    '_'
                })
                .collect::<String>()
        )
    );
    ensure!(
        !system_keyword(label),
        t!("sync-imap-is-used-by-mail-apps-themselves", label = label)
    );
    Ok(label.into())
}
/// A label for Gmail's X-GM-LABELS, as Gmail names it (modified UTF-7,
/// see `encode_name`), quoted.
pub(crate) fn gmail_label(label: &str) -> Result<String> {
    let label = label.trim();
    ensure!(
        !label.is_empty(),
        t!("sync-imap-enter-a-name-for-the-label")
    );
    ensure!(
        !label.starts_with('\\'),
        t!(
            "sync-imap-is-one-of-gmails-own-labels",
            label = decode_name(label)
        )
    );
    quote(label)
}

/// What SELECT reported about a mailbox.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Selected {
    pub(crate) name: String,
    pub(crate) exists: u32,
    pub(crate) validity: u32,
    pub(crate) uid_next: Option<u32>,
    /// HIGHESTMODSEQ, when the server tracks changes for this mailbox.
    pub(crate) modseq: Option<u64>,
    /// The flags and keywords that stay set here (PERMANENTFLAGS), `\\*`
    /// among them where new keywords may be made. `None` where the server
    /// doesn't say: all of them do (RFC 9051 §7.1).
    pub(crate) permanent: Option<Vec<String>>,
    /// `[UIDNOTSTICKY]` (RFC 4315 §3): UIDs don't outlast the selection, and
    /// UIDVALIDITY is another each time.
    pub(crate) uids_change: bool,
    /// The mailbox was opened read-only ([READ-ONLY]).
    pub(crate) read_only: bool,
    /// RFC 8474 §4.1: the mailbox's permanent id ([MAILBOXID (...)]),
    /// which a rename keeps; empty where the server has no OBJECTID.
    pub(crate) mailbox_id: String,
}

impl Selected {
    /// Whether `keyword` set here stays set.
    pub(crate) fn keeps(&self, keyword: &str) -> bool {
        self.permanent.as_ref().is_none_or(|flags| {
            flags
                .iter()
                .any(|f| f == "\\*" || f.eq_ignore_ascii_case(keyword))
        })
    }
    /// Those of RFC 9979's keywords that stay set here.
    pub(crate) fn kept_keywords(&self) -> crate::manage::keywords::Keywords {
        use crate::manage::keywords::Keywords;
        Keywords::from_names(Keywords::ALL.names().filter(|k| self.keeps(k)))
    }
}

/// A mailbox name as an IMAP quoted string.
pub(crate) fn quote(name: &str) -> Result<String> {
    ensure!(
        !name.contains(['\r', '\n', '\0']),
        t!("sync-imap-invalid-mailbox-name-from-the-server")
    );
    Ok(format!(
        "\"{}\"",
        name.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

/// SELECT, asking for change tracking when the server supports it. The imap
/// crate's own SELECT discards HIGHESTMODSEQ, so this reads the response here.
pub(crate) fn select(
    session: &mut ImapSession,
    name: &str,
    condstore: bool,
    utf8: bool,
) -> Result<Selected> {
    let command = format!(
        "SELECT {}{}",
        quote(&super::imap_ext::wire_name(name, utf8))?,
        if condstore { " (CONDSTORE)" } else { "" }
    );
    let data = session.run_command_and_read_response(command)?;
    selected_from(&data, name, condstore)
}
/// What a SELECT's reply says about the mailbox `name`.
pub(crate) fn selected_from(data: &[u8], name: &str, condstore: bool) -> Result<Selected> {
    let mut selected = Selected {
        name: name.into(),
        ..Default::default()
    };
    let mut validity = None;
    for response in responses(data)? {
        use imap_codec::imap_types::{
            flag::FlagPerm,
            response::{Code, Data, Status, StatusBody},
        };
        match response {
            Response::Status(Status::Untagged(StatusBody {
                code: Some(code), ..
            })) => match code {
                Code::UidNotSticky => selected.uids_change = true,
                Code::ReadOnly => selected.read_only = true,
                Code::UidValidity(v) => validity = Some(v.get()),
                Code::UidNext(n) => selected.uid_next = Some(n.get()),
                // 0 is no mod-sequence (RFC 7162 §3.1.2.1), which the
                // parser doesn't take for one.
                Code::HighestModSeq(m) if condstore => selected.modseq = Some(m.get()),
                Code::PermanentFlags(flags) => {
                    selected.permanent = Some(
                        flags
                            .iter()
                            .map(|f| match f {
                                FlagPerm::Flag(f) => f.to_string(),
                                FlagPerm::Asterisk => "\\*".to_owned(),
                            })
                            .collect(),
                    );
                }
                _ => {}
            },
            Response::Data(Data::Exists(n)) => selected.exists = n,
            _ => {}
        }
    }
    selected.mailbox_id = mailbox_id(data).unwrap_or_default();
    selected.validity = validity
        .filter(|v| *v > 0)
        .with_context(|| t!("sync-imap-the-server-did-not-supply-a"))?;
    // UIDNEXT 0 is not a valid UID; treat it as missing.
    selected.uid_next = selected.uid_next.filter(|n| *n > 0);
    Ok(selected)
}

/// RFC 8474 §4.1: the MAILBOXID response code a SELECT's reply carries
/// (`* OK [MAILBOXID (F2212ea87-6097-4256-9d51-71338625)] Ok`). The IMAP
/// parser passes response codes it doesn't know through as text, so it is
/// read from that text. The id is 1 to 255 characters from objectid's
/// alphabet (letters, digits, '-' and '_', §4).
pub(crate) fn mailbox_id(data: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(data);
    text.lines().find_map(|line| {
        let upper = line.to_ascii_uppercase();
        let at = upper.find("[MAILBOXID (")? + "[MAILBOXID (".len();
        let rest = &line[at..];
        let id = &rest[..rest.find(')')?];
        (!id.is_empty()
            && id.len() <= 255
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .then(|| id.to_owned())
    })
}

/// Whether a SELECT's tagged reply, in `heard` (all the server sent for
/// it), says the mailbox was opened read-only (RFC 9051 §6.3.2:
/// `tag OK [READ-ONLY]`). The last line is the tagged one.
pub(crate) fn opened_read_only(heard: &[u8]) -> bool {
    let text = String::from_utf8_lossy(heard);
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .is_some_and(|tagged| {
            !tagged.starts_with("* ")
                && tagged.split_once(' ').is_some_and(|(_, rest)| {
                    rest.to_ascii_uppercase().starts_with("OK [READ-ONLY]")
                })
        })
}

/// One message from a UID FETCH, with only the attributes that were asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) uid: u32,
    pub(crate) flags: Option<Vec<String>>,
    pub(crate) size: Option<u32>,
    pub(crate) internal_date: Option<i64>,
    pub(crate) header: Option<Vec<u8>>,
    pub(crate) gmail_id: Option<u64>,
    pub(crate) gmail_labels: Option<Vec<String>>,
    /// The server's thread: Gmail's X-GM-THRID or OBJECTID's THREADID.
    pub(crate) thread: Option<String>,
    /// OBJECTID's EMAILID: the same message in every mailbox.
    pub(crate) email_id: Option<String>,
    /// PREVIEW's text.
    pub(crate) preview: Option<String>,
    /// SAVEDATE: when it was put in this mailbox.
    pub(crate) save_date: Option<i64>,
    /// MODSEQ, with CONDSTORE.
    pub(crate) modseq: Option<u64>,
}
impl Row {
    fn flag(&self, name: &str) -> bool {
        self.flags
            .iter()
            .flatten()
            .any(|f| f.eq_ignore_ascii_case(name))
    }
    pub(crate) fn seen(&self) -> bool {
        self.flag("\\Seen")
    }
    pub(crate) fn flagged(&self) -> bool {
        self.flag("\\Flagged")
    }
    /// Replied to (\\Answered).
    pub(crate) fn answered(&self) -> bool {
        self.flag("\\Answered")
    }
    /// Forwarded ($Forwarded, RFC 5550).
    pub(crate) fn forwarded(&self) -> bool {
        self.flag("$Forwarded")
    }
    /// A read receipt was sent or declined ($MDNSent, RFC 3503).
    pub(crate) fn mdn_sent(&self) -> bool {
        self.flag("$MDNSent")
    }
    /// Marked both junk and not (`$Junk`, `$NotJunk`), which says neither:
    /// both are to be taken off (RFC 9051 §2.3.2).
    pub(crate) fn junk_unclear(&self) -> bool {
        self.flag("$Junk") && self.flag("$NotJunk")
    }
    /// Pinned to the top of its mailbox (`PINNED_KEYWORD`).
    pub(crate) fn pinned(&self) -> bool {
        self.flag(PINNED_KEYWORD)
    }
    /// The RFC 9979 keywords among its flags.
    pub(crate) fn keywords(&self) -> crate::manage::keywords::Keywords {
        crate::manage::keywords::Keywords::from_names(
            self.flags.iter().flatten().map(String::as_str),
        )
    }
    /// Whether it has attachments, where the server says (RFC 9979 §4).
    pub(crate) fn attachment_hint(&self) -> Option<bool> {
        crate::manage::keywords::attachment_hint(self.flags.iter().flatten().map(String::as_str))
    }
    /// The labels a person set, when this row says: Gmail's labels (where
    /// asked for, `gmail`), else the keywords among its flags.
    pub(crate) fn labels(&self, gmail: bool) -> Option<Vec<String>> {
        let mut labels: Vec<String> = if gmail {
            self.gmail_labels
                .as_ref()?
                .iter()
                .filter(|l| !l.starts_with('\\'))
                .cloned()
                .collect()
        } else {
            self.flags
                .as_ref()?
                .iter()
                .filter(|f| !f.starts_with('\\') && !system_keyword(f))
                .cloned()
                .collect()
        };
        labels.sort();
        labels.dedup();
        Some(labels)
    }
}
/// UID FETCH that also understands MODSEQ and Gmail's X-GM-MSGID. Rows can
/// include unsolicited updates for other messages; callers filter by UID.
pub(crate) fn uid_fetch_rows(
    session: &mut ImapSession,
    set: &str,
    items: &str,
) -> Result<Vec<Row>> {
    ensure!(
        !set.contains(['\r', '\n']) && !items.contains(['\r', '\n']),
        t!("sync-imap-invalid-imap-fetch")
    );
    let data = session.run_command_and_read_response(format!("UID FETCH {set} {items}"))?;
    rows_from(&data)
}
/// The FETCH rows in a reply (with a UID; others are skipped).
pub(crate) fn rows_from(data: &[u8]) -> Result<Vec<Row>> {
    use imap_codec::imap_types::{
        extensions::gmail::GmailLabel, fetch::MessageDataItem as A, flag::FlagFetch, response::Data,
    };
    let mut rows = Vec::new();
    for response in responses(data)? {
        let Response::Data(Data::Fetch { items, .. }) = response else {
            continue;
        };
        let mut row = Row::default();
        for item in items.into_inner() {
            match item {
                A::Uid(uid) => row.uid = uid.get(),
                A::Flags(flags) => {
                    row.flags = Some(
                        flags
                            .iter()
                            .map(|f| match f {
                                FlagFetch::Flag(f) => f.to_string(),
                                FlagFetch::Recent => "\\Recent".to_owned(),
                            })
                            .collect(),
                    )
                }
                A::Rfc822Size(size) => row.size = Some(size),
                A::InternalDate(date) => row.internal_date = Some(date.as_ref().timestamp()),
                A::GmailMsgId(id) => row.gmail_id = Some(id),
                A::GmailThrId(id) => row.thread = Some(format!("gm:{id}")),
                A::ThreadId(Some(id)) => row.thread = Some(format!("oid:{id}")),
                A::EmailId(id) => row.email_id = Some(id.to_string()),
                A::Preview(text) => {
                    if let Some(text) = text.0 {
                        row.preview = Some(String::from_utf8_lossy(text.as_ref()).trim().to_owned())
                    }
                }
                A::SaveDate(Some(date)) => row.save_date = Some(date.as_ref().timestamp()),
                A::ModSeq(m) => row.modseq = Some(m.get()),
                A::GmailLabels(labels) => {
                    row.gmail_labels = Some(
                        labels
                            .iter()
                            .map(|l| match l {
                                GmailLabel::System(atom) => format!("\\{atom}"),
                                GmailLabel::Label(label) => {
                                    String::from_utf8_lossy(label.as_ref()).into_owned()
                                }
                            })
                            .collect(),
                    )
                }
                A::BodyExt {
                    data: imap_codec::imap_types::core::NString(Some(data)),
                    ..
                }
                | A::Rfc822Header(imap_codec::imap_types::core::NString(Some(data))) => {
                    row.header = Some(data.as_ref().to_vec())
                }
                _ => {}
            }
        }
        if row.uid > 0 {
            rows.push(row);
        }
    }
    Ok(rows)
}
/// A string's bytes (quoted, literal or literal8), `None` for NIL.
pub(crate) fn nstring8_bytes<'a>(
    value: &'a imap_codec::imap_types::core::NString8<'_>,
) -> Option<&'a [u8]> {
    use imap_codec::imap_types::core::NString8;
    match value {
        NString8::NString(n) => n.0.as_ref().map(AsRef::as_ref),
        NString8::Literal8(l) => Some(l.data.as_ref()),
    }
}
/// A command's reply (`run_command_and_read_response`'s bytes) cut into
/// its untagged responses, each whole with its literals.
pub(crate) fn framed(data: &[u8]) -> Vec<&[u8]> {
    let mut fragments = imap_codec::fragmentizer::Fragmentizer::without_max_message_size();
    fragments.enqueue_bytes(data);
    let mut out = Vec::new();
    let mut at = 0;
    while fragments.progress().is_some() {
        if fragments.is_message_complete() {
            let end = at + fragments.message_bytes().len();
            out.push(&data[at..end]);
            at = end;
        }
    }
    if at < data.len() {
        out.push(&data[at..]);
    }
    out
}
/// The untagged responses in a command's reply, read with imap-codec.
/// Those it has no model of are left out (extension replies; see
/// `other_lines`); one that Picacho reads from its model but that doesn't
/// parse (a FETCH, LIST or STATUS…) fails the whole reply.
pub(crate) fn responses(data: &[u8]) -> Result<Vec<Response<'_>>> {
    use imap_codec::{ResponseCodec, decode::Decoder};
    let mut out = Vec::new();
    for response in framed(data) {
        match ResponseCodec::new().decode(response) {
            Ok((_, parsed)) => out.push(parsed),
            Err(_) if super::imap_session::keyword(response).is_some() => {
                bail!(t!("sync-imap-invalid-imap-response"))
            }
            Err(_) => {}
        }
    }
    Ok(out)
}

/// Compact UID set for a command ("1:4,7"), from UIDs in any order.
pub(crate) fn uid_ranges(uids: &[u32]) -> String {
    let mut sorted = uids.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut out = Vec::new();
    let mut i = 0;
    while i < sorted.len() {
        let start = sorted[i];
        while i + 1 < sorted.len() && sorted[i + 1] == sorted[i] + 1 {
            i += 1;
        }
        out.push(if sorted[i] == start {
            start.to_string()
        } else {
            format!("{start}:{}", sorted[i])
        });
        i += 1;
    }
    out.join(",")
}

/// What an IMAP refusal's response code (RFC 5530, RFC 9051 §7.1) means,
/// for the codes a person can do something about. `None` for others.
pub(crate) fn response_code_meaning(error: &anyhow::Error) -> Option<&'static str> {
    let text = format!("{error:#}").to_ascii_uppercase();
    let code = text.split('[').nth(1)?.split([']', ' ']).next()?;
    Some(match code {
        "TOOBIG" => t!("sync-imap-the-message-is-too-large-for"),
        "ALREADYEXISTS" => t!("sync-imap-a-folder-with-that-name-already"),
        "NONEXISTENT" => t!("sync-imap-that-folder-doesnt-exist-on-the"),
        "TRYCREATE" => t!("sync-imap-the-folder-doesnt-exist-on-the"),
        "NOPERM" => t!("sync-imap-this-account-isnt-allowed-to-do"),
        "INUSE" => t!("sync-imap-someone-or-something-else-is-using"),
        "CANNOT" => t!("sync-imap-the-server-cant-do-that-its"),
        "LIMIT" => t!("sync-imap-that-goes-past-one-of-the"),
        "EXPUNGEISSUED" => t!("sync-imap-some-of-those-messages-were-deleted"),
        "CORRUPTION" => t!("sync-imap-the-server-says-that-folder-is"),
        "SERVERBUG" => t!("sync-imap-the-server-failed-try-again-later"),
        "PRIVACYREQUIRED" => t!("sync-imap-the-server-wants-an-encrypted-connection"),
        "CONTACTADMIN" => t!("sync-imap-the-server-asks-you-to-contact"),
        "HASCHILDREN" => t!("sync-imap-delete-the-folders-inside-it-first"),
        "READ-ONLY" => t!("sync-imap-that-folder-can-only-be-read"),
        "UIDNOTSTICKY" => t!("sync-imap-this-folder-cant-keep-message-numbers"),
        "BADCHARSET" => t!("sync-imap-the-server-cant-search-for-text"),
        // RFC 2193: the folder is kept on another server.
        "REFERRAL" => t!("sync-imap-that-folder-is-kept-on-another"),
        // RFC 9738.
        "MESSAGELIMIT" => t!("sync-imap-that-goes-past-one-of-the"),
        _ => return None,
    })
}
/// Whether a refusal says the mailbox or account is full ([OVERQUOTA],
/// RFC 9208 §4.3): no waiting helps; the person must make room.
pub(crate) fn over_quota(error: &anyhow::Error) -> bool {
    format!("{error:#}")
        .to_ascii_lowercase()
        .contains("[overquota]")
}
/// Servers say this when an account is over its bandwidth or connection
/// limits; Gmail uses several of these. Retrying immediately makes it worse.
/// A full mailbox ([OVERQUOTA]) is not a limit on the rate: see
/// `over_quota`.
pub(crate) fn throttled(error: &anyhow::Error) -> bool {
    let text = format!("{error:#}").to_ascii_lowercase();
    if text.contains("[overquota]") {
        return false;
    }
    [
        "[throttled]",
        "[limit]",
        "bandwidth limits",
        "too many simultaneous connections",
        "account exceeded command",
        "[unavailable]",
    ]
    .iter()
    .any(|needle| text.contains(needle))
}

#[cfg(test)]
mod extension_tests {
    use super::*;
    #[test]
    fn the_listing_asks_for_every_priority_header() {
        for name in crate::sync::mime::PRIORITY_HEADERS {
            assert!(
                LIST_HEADERS.contains(&format!(" {} ", name.to_ascii_uppercase())),
                "{name}"
            );
        }
    }
    #[test]
    fn the_listing_asks_for_what_senders_say() {
        for name in crate::sync::mime::sender_fields::NAMES {
            assert!(
                LIST_HEADERS.contains(&format!(" {} ", name.to_ascii_uppercase())),
                "{name}"
            );
        }
    }
    #[test]
    fn the_listing_asks_for_every_spam_header() {
        for name in crate::manage::junk::headers::NAMES {
            assert!(
                LIST_HEADERS.contains(&format!(" {} ", name.to_ascii_uppercase()))
                    || LIST_HEADERS.contains(&format!(" {})", name.to_ascii_uppercase())),
                "{name}"
            );
        }
    }
    #[test]
    fn parses_condstore_and_gmail_fetch_rows() {
        let data = b"* 3 FETCH (X-GM-MSGID 1278455344230334865 UID 77 MODSEQ (12) FLAGS (\\Seen \\Flagged) RFC822.SIZE 420 INTERNALDATE \" 7-Jul-2026 02:44:25 -0700\" BODY[HEADER.FIELDS (SUBJECT)] {15}\r\nSubject: Hi\r\n\r\n)\r\n";
        let rows = rows_from(data).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].uid, 77);
        assert_eq!(rows[0].gmail_id, Some(1278455344230334865));
        assert_eq!(rows[0].modseq, Some(12));
        assert_eq!(rows[0].size, Some(420));
        assert_eq!(rows[0].internal_date, Some(1783417465));
        assert_eq!(rows[0].header.as_deref(), Some(&b"Subject: Hi\r\n\r\n"[..]));
        assert_eq!(
            rows[0].flags.as_deref(),
            Some(&["\\Seen".to_owned(), "\\Flagged".to_owned()][..])
        );
    }
    #[test]
    fn only_own_leaf_folders_can_be_deleted() {
        let name = |name: &str, attributes: &[&str]| Name {
            name: name.into(),
            attributes: attributes.iter().map(|a| (*a).into()).collect(),
            delimiter: Some("/".into()),
        };
        let names = [
            name("INBOX", &[]),
            name("Sent", &["Sent"]),
            name("Receipts", &[]),
            name("Projects", &[]),
            name("Projects/2024", &[]),
            name("[Gmail]", &["NoSelect"]),
            name("[Gmail]/Starred", &[]),
        ];
        // Gmail's container and its mailboxes are never listed as folders,
        // however the server marks them.
        let listed: Vec<String> = custom_folders(&[
            name("[Gmail]", &["\\HasChildren"]),
            name("[Google Mail]/Important", &[]),
            name("Placeholder", &["\\NONEXISTENT"]),
            name("Old", &["\\noselect"]),
            name("[Gmail] Receipts", &[]),
            name("Receipts", &[]),
        ])
        .into_iter()
        .map(|f| f.name)
        .collect();
        assert_eq!(listed, ["[Gmail] Receipts", "Receipts"]);
        assert!(deletable(&names, Provider::Imap, "Receipts").is_ok());
        assert!(deletable(&names, Provider::Imap, "Projects/2024").is_ok());
        let refused = |n: &str, provider| deletable(&names, provider, n).unwrap_err().to_string();
        assert!(refused("INBOX", Provider::Imap).contains("standard"));
        assert!(refused("Sent", Provider::Imap).contains("standard"));
        assert!(refused("Projects", Provider::Imap).contains("folders inside"));
        assert!(refused("[Gmail]/Starred", Provider::Gmail).contains("standard"));
        assert!(refused("Gone", Provider::Imap).contains("no longer"));
    }
    #[test]
    fn folder_names_are_modified_utf7() {
        for (text, wire) in [
            ("Receipts", "Receipts"),
            ("Tom & Jerry", "Tom &- Jerry"),
            ("Café", "Caf&AOk-"),
            ("日本語", "&ZeVnLIqe-"),
            ("~peter/mail/台北/日本語", "~peter/mail/&U,BTFw-/&ZeVnLIqe-"),
        ] {
            assert_eq!(encode_name(text), wire);
            assert_eq!(decode_name(wire), text);
        }
        assert_eq!(decode_name("Broken &AOk"), "Broken &AOk");
    }
    #[test]
    fn new_and_renamed_folders_are_named_like_their_neighbours() {
        let name = |name: &str, attributes: &[&str], d: Option<&str>| Name {
            name: name.into(),
            attributes: attributes.iter().map(|a| (*a).into()).collect(),
            delimiter: d.map(Into::into),
        };
        let slash = [
            name("INBOX", &[], Some("/")),
            name("Sent", &["Sent"], Some("/")),
            name("Receipts", &[], Some("/")),
            name("Projects", &[], Some("/")),
            name("Projects/2024", &[], Some("/")),
            name("Flat", &["NoInferiors"], Some("/")),
        ];
        let new = |parent, leaf: &str| new_folder_name(&slash, Provider::Imap, parent, leaf, None);
        assert_eq!(new(None, " Travel ").unwrap(), "Travel");
        assert_eq!(new(Some("Projects"), "2025").unwrap(), "Projects/2025");
        assert_eq!(new(None, "Café").unwrap(), "Caf&AOk-");
        assert!(
            new(Some("Projects"), "2024")
                .unwrap_err()
                .to_string()
                .contains("already")
        );
        assert!(
            new(None, "sent")
                .unwrap_err()
                .to_string()
                .contains("standard")
        );
        assert!(new(None, "a/b").unwrap_err().to_string().contains("“/”"));
        assert!(new(None, "  ").unwrap_err().to_string().contains("Enter"));
        assert!(
            new(Some("Flat"), "x")
                .unwrap_err()
                .to_string()
                .contains("doesn't allow")
        );
        assert!(new(Some("Sent"), "x").is_err());
        let rename = |n, leaf: &str| renamed_folder_name(&slash, Provider::Imap, n, leaf, None);
        assert_eq!(rename("Projects/2024", "Old").unwrap(), "Projects/Old");
        assert_eq!(rename("Receipts", "Bills").unwrap(), "Bills");
        assert_eq!(rename("Receipts", "Receipts").unwrap(), "Receipts");
        assert!(
            rename("Receipts", "Projects")
                .unwrap_err()
                .to_string()
                .contains("already")
        );
        assert!(
            rename("Sent", "Posted")
                .unwrap_err()
                .to_string()
                .contains("standard")
        );
        assert_eq!(
            folder_and_inside(&slash, "Projects"),
            ["Projects", "Projects/2024"]
        );
        // Servers that keep every folder inside the inbox.
        let dotted = [
            name("INBOX", &[], Some(".")),
            name("INBOX.Sent", &["Sent"], Some(".")),
            name("INBOX.Receipts", &[], Some(".")),
        ];
        assert_eq!(
            new_folder_name(&dotted, Provider::Imap, None, "Travel", None).unwrap(),
            "INBOX.Travel"
        );
        assert!(
            new_folder_name(&dotted, Provider::Imap, None, "Trash", None)
                .unwrap_err()
                .to_string()
                .contains("standard")
        );
        assert_eq!(
            renamed_folder_name(&dotted, Provider::Imap, "INBOX.Receipts", "Bills", None).unwrap(),
            "INBOX.Bills"
        );
        // RFC 2342 §5: a namespace with its own delimiter ("." where the
        // rest has "/"): a new folder there can't hold its "." but may "/".
        let mixed = [
            name("INBOX", &[], Some("/")),
            name("Work", &[], Some("/")),
            name("#news.comp", &[], Some(".")),
        ];
        assert!(new_folder_name(&mixed, Provider::Imap, None, "a.b", Some("#news.")).is_err());
        assert_eq!(
            new_folder_name(&mixed, Provider::Imap, None, "a/b", Some("#news.")).unwrap(),
            "#news.a/b"
        );
        // Without a hierarchy, folders can't be nested.
        let flat = [name("INBOX", &[], None), name("Receipts", &[], None)];
        assert!(new_folder_name(&flat, Provider::Imap, Some("Receipts"), "x", None).is_err());
        assert_eq!(
            new_folder_name(&flat, Provider::Imap, None, "a/b", None).unwrap(),
            "a/b"
        );
    }
    #[test]
    fn extension_replies_are_read() {
        let personal = |line: &str| parse_namespaces(line).default_prefix();
        assert_eq!(
            personal(r#"(("INBOX." ".")) NIL NIL"#).as_deref(),
            Some("INBOX.")
        );
        assert_eq!(
            personal(r#"(("" "/")) (("Other Users/" "/")) NIL"#).as_deref(),
            Some("")
        );
        assert_eq!(personal("NIL NIL NIL"), None);
        // RFC 2342 §5.4: several personal namespaces, each its delimiter.
        let several = parse_namespaces(
            r##"(("" "/")("#mh/" "/" "X-PARAM" ("FLAG1" "FLAG2"))("#news." ".")) (("~" "/")) (("#shared/" "/")("#public/" NIL))"##,
        );
        assert_eq!(several.default_prefix().as_deref(), Some(""));
        assert_eq!(
            several.listed_apart(),
            ["#mh/", "#news.", "~", "#shared/", "#public/"]
        );
        assert_eq!(
            several.personal[2],
            Namespace {
                prefix: "#news.".into(),
                delimiter: Some(".".into())
            }
        );
        assert_eq!(several.shared[1].delimiter, None);
        assert_eq!(
            copy_uids(b"* OK [COPYUID 38505 304,319:320 3956:3958] Done\r\n"),
            Some((38505, vec![(304, 3956), (319, 3957), (320, 3958)]))
        );
        assert_eq!(copy_uids(b"a3 OK [COPYUID 9 1:2 5] Odd\r\n"), None);
        // Codes in any case.
        assert_eq!(
            copy_uids(b"a3 OK [CopyUid 9 1 5] Done\r\n"),
            Some((9, vec![(1, 5)]))
        );
        assert_eq!(append_uid(b"a4 OK [appenduid 9 5] Done\r\n"), Some((9, 5)));
        assert_eq!(
            append_uids(b"* OK [appenduid 9 5] x\r\na4 OK [AppendUID 9 6:7] Done\r\n"),
            Some((9, vec![6, 7]))
        );
        assert_eq!(
            append_uid(b"a4 OK [APPENDUID 38505 3955] APPEND completed\r\n"),
            Some((38505, 3955))
        );
        assert_eq!(
            parse_namespaces(
                r#"(("" "/")) (("Other Users/" "/")) (("Shared/" "/") ("Public/" "/"))"#
            )
            .listed_apart(),
            ["Other Users/", "Shared/", "Public/"]
        );
        assert!(
            parse_namespaces(r#"(("INBOX." ".")) NIL NIL"#)
                .listed_apart()
                .is_empty()
        );
        assert_eq!(
            storage_quota(r#""" (MESSAGE 4 1000 STORAGE 10 512)"#),
            Some(Quota {
                used_kib: 10,
                limit_kib: 512,
                messages: Some((4, 1000)),
                ..Quota::default()
            })
        );
        // RFC 9208: a limit on messages alone, and deleted mail's storage.
        let messages_only = storage_quota(r#""" (MESSAGE 990 1000)"#).unwrap();
        assert_eq!(
            (messages_only.limit_kib, messages_only.messages),
            (0, Some((990, 1000)))
        );
        assert!(messages_only.share() > 0.98);
        let deleted =
            storage_quota(r#""" (STORAGE 100 1000 DELETED-STORAGE 40 1000 MAILBOX 3 10)"#).unwrap();
        assert_eq!(deleted.deleted_kib, Some((40, 1000)));
        assert_eq!(storage_quota(r#""" (MAILBOX 3 10)"#), None);
        // Saved quotas from before read as they were.
        let old: Quota = serde_json::from_str(r#"{"used_kib":1,"limit_kib":2}"#).unwrap();
        assert_eq!(
            old,
            Quota {
                used_kib: 1,
                limit_kib: 2,
                ..Quota::default()
            }
        );
        // RFC 4314 rights, and RFC 2086's older letters.
        assert_eq!(lacks_rights("lrswipkxte", "kxte"), None);
        assert_eq!(lacks_rights("lrswi", "te"), Some('t'));
        assert_eq!(lacks_rights("lrswicd", "kxte"), None);
        // RFC 4314 §3.6–3.7: GETACL's and LISTRIGHTS' replies.
        assert_eq!(
            acl_entries(r#""INBOX" Fred rwipslxetad "-Bob Smith" lr"#),
            [
                ("Fred".to_owned(), "rwipslxetad".to_owned()),
                ("-Bob Smith".to_owned(), "lr".to_owned())
            ]
        );
        assert_eq!(
            listed_rights(r#""~/Mail/saved" smith la r swicdkxte"#),
            Some((
                "la".to_owned(),
                vec!["r".to_owned(), "swicdkxte".to_owned()]
            ))
        );
        assert_eq!(
            listed_rights(r#"INBOX anyone "" l r"#),
            Some((String::new(), vec!["l".to_owned(), "r".to_owned()]))
        );
        // Untagged extension data reaches the client as text.
        let data = b"* NAMESPACE ((\"\" \"/\")) NIL NIL\r\n* MYRIGHTS \"INBOX\" lrswi\r\n";
        assert_eq!(other_lines(data, "MYRIGHTS").unwrap(), [r#""INBOX" lrswi"#]);
    }
    #[test]
    fn labels_are_gmail_labels_or_keywords() {
        let data = b"* 1 FETCH (UID 7 FLAGS (\\Seen $Forwarded Work) X-GM-LABELS (\\Inbox \"Tax \\\"24\\\"\" Caf&AOk-))\r\n";
        assert_eq!(
            rows_from(data).unwrap()[0].gmail_labels.as_deref(),
            Some(
                &[
                    "\\Inbox".to_owned(),
                    "Tax \"24\"".to_owned(),
                    "Caf&AOk-".to_owned()
                ][..]
            )
        );
        let row = Row {
            flags: Some(vec!["\\Seen".into(), "$Forwarded".into(), "Work".into()]),
            gmail_labels: Some(vec!["\\Inbox".into(), "Tax \"24\"".into()]),
            ..Row::default()
        };
        assert_eq!(row.labels(false).unwrap(), ["Work"]);
        assert_eq!(row.labels(true).unwrap(), ["Tax \"24\""]);
        assert_eq!(Row::default().labels(true), None);
        assert_eq!(keyword(" Work ").unwrap(), "Work");
        assert!(keyword("two words").is_err());
        // Each character the message names is refused.
        for refused in [
            "a(b", "a)b", "a{b", "a}b", "a%b", "a*b", "a\"b", "a\\b", "a]b", "café",
        ] {
            assert!(keyword(refused).is_err(), "{refused}");
        }
        assert!(keyword("$MDNSent").is_err());
        assert_eq!(gmail_label("Caf&AOk-").unwrap(), "\"Caf&AOk-\"");
        assert!(gmail_label("\\Starred").is_err());
    }
    #[test]
    fn initial_responses_go_with_sasl_ir_or_rev2() {
        let caps = |list: &str| list.split(' ').map(str::to_owned).collect::<Vec<_>>();
        assert!(initial_response_allowed(&caps(
            "IMAP4REV1 SASL-IR AUTH=PLAIN"
        )));
        assert!(initial_response_allowed(&caps("IMAP4REV2 AUTH=PLAIN")));
        assert!(!initial_response_allowed(&caps("IMAP4REV1 AUTH=PLAIN")));
    }
    #[test]
    fn password_sign_ins_are_chosen_as_for_a_new_connection() {
        let caps = |list: &str| -> Vec<String> { list.split(' ').map(str::to_owned).collect() };
        let choose = |login: &str, list: &str| password_sign_in(login, &caps(list), true, false);
        let sasl = PasswordSignIn::Sasl;
        assert_eq!(
            choose("ana", "IMAP4REV1 AUTH=PLAIN AUTH=SCRAM-SHA-256"),
            Some(sasl(Mechanism::ScramSha256))
        );
        assert_eq!(
            choose("ana", "IMAP4REV1 AUTH=PLAIN"),
            Some(sasl(Mechanism::Plain))
        );
        assert_eq!(
            choose("ana", "IMAP4REV1 AUTH=LOGIN AUTH=CRAM-MD5"),
            Some(PasswordSignIn::Login)
        );
        assert_eq!(
            choose("ana", "IMAP4REV1 LOGINDISABLED AUTH=PLAIN AUTH=NTLM"),
            Some(sasl(Mechanism::Plain))
        );
        // NTLM before CRAM-MD5, only where LOGIN is disabled.
        assert_eq!(
            choose("ana", "IMAP4REV1 LOGINDISABLED AUTH=CRAM-MD5 AUTH=NTLM"),
            Some(sasl(Mechanism::Ntlm))
        );
        assert_eq!(choose("ana", "IMAP4REV1 LOGINDISABLED AUTH=GSSAPI"), None);
        // ANONYMOUS only for the user anonymous, and only where offered.
        assert_eq!(
            choose(" Anonymous ", "IMAP4REV1 AUTH=ANONYMOUS AUTH=PLAIN"),
            Some(sasl(Mechanism::Anonymous))
        );
        assert_eq!(
            choose("ana", "IMAP4REV1 AUTH=ANONYMOUS"),
            Some(PasswordSignIn::Login)
        );
        assert_eq!(
            choose("anonymous", "IMAP4REV1"),
            Some(PasswordSignIn::Login)
        );
        // Acting as another identity: SCRAM, then PLAIN; never LOGIN (the
        // command or the mechanism), NTLM, CRAM-MD5 or ANONYMOUS, which
        // would sign in to the user's own mailbox.
        let acting = |login: &str, list: &str| password_sign_in(login, &caps(list), true, true);
        assert_eq!(
            acting("ana", "IMAP4REV1 AUTH=PLAIN AUTH=SCRAM-SHA-256"),
            Some(sasl(Mechanism::ScramSha256))
        );
        assert_eq!(
            acting("ana", "IMAP4REV1 AUTH=PLAIN"),
            Some(sasl(Mechanism::Plain))
        );
        assert_eq!(acting("ana", "IMAP4REV1 AUTH=LOGIN AUTH=NTLM"), None);
        assert_eq!(acting("anonymous", "IMAP4REV1 AUTH=ANONYMOUS"), None);
    }
    #[test]
    fn folders_holding_subscribed_ones_are_read_from_childinfo() {
        let data = b"* LIST () \"/\" Projects (\"CHILDINFO\" (\"SUBSCRIBED\"))\r\n\
            * LIST (\\Subscribed) \"/\" Projects/2026\r\n\
            * LIST () \".\" {5}\r\nA b.c (\"childinfo\" (\"subscribed\"))\r\n\
            * LIST () \"/\" Other (\"OLDNAME\" (\"Was\"))\r\n";
        let found = list_children_subscribed(data);
        let mut found: Vec<&str> = found.iter().map(String::as_str).collect();
        found.sort_unstable();
        assert_eq!(found, ["A b.c", "Projects"]);
    }
    #[test]
    fn quota_roots_are_named() {
        let data = b"* QUOTAROOT INBOX \"\" \"user/ana\"\r\n\
            * QUOTA \"\" (STORAGE 10 512)\r\n\
            * QUOTA \"user/ana\" (STORAGE 5 100 MESSAGE 3 1000)\r\n";
        let named = named_quotas_in(data).unwrap();
        let names: Vec<&str> = named.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["", "user/ana"]);
        assert_eq!(named[1].1.messages, Some((3, 1000)));
        assert_eq!(quotas_in(data).unwrap().len(), 2);
    }
    #[test]
    fn special_use_marks_alone_name_standard_folders() {
        let names = [
            Name::for_test("Sent", "/", &[]),
            Name::for_test("Outbox/Sent Mail", "/", &["\\Sent"]),
            Name::for_test("[Gmail]/All Mail", "/", &["\\All"]),
        ];
        assert_eq!(
            resolve_marked(&names, Provider::Imap, Folder::Sent).as_deref(),
            Some("Outbox/Sent Mail")
        );
        assert_eq!(resolve_marked(&names, Provider::Imap, Folder::Trash), None);
        assert_eq!(
            resolve_marked(&names, Provider::Imap, Folder::Archive),
            None
        );
        assert_eq!(
            resolve_marked(&names, Provider::Gmail, Folder::Archive).as_deref(),
            Some("[Gmail]/All Mail")
        );
    }
    /// A placeholder is passed over for a folder that opens.
    #[test]
    fn standard_folders_can_be_opened() {
        let names = [
            Name::for_test("Old/Trash", "/", &["\\Trash", "\\NonExistent"]),
            Name::for_test("Trash", "/", &["\\Noselect"]),
            Name::for_test("Deleted Items", "/", &[]),
            Name::for_test("Archive", "/", &["\\NoSelect"]),
        ];
        assert_eq!(resolve_marked(&names, Provider::Imap, Folder::Trash), None);
        assert_eq!(
            resolve_in(&names, Provider::Imap, Folder::Trash).unwrap(),
            "Deleted Items"
        );
        assert!(resolve_in(&names, Provider::Imap, Folder::Archive).is_err());
    }
    /// A UTF8=ACCEPT session names namespaces in UTF-8, where `&` is no
    /// escape; the cache keeps modified UTF-7.
    #[test]
    fn namespace_prefixes_are_kept_as_folder_names_are() {
        let read = |line: &str, utf8| parse_namespaces(line).cached(utf8);
        let utf8 = read(r#"(("Büro & Co/" "/")) NIL (("Años/" "/"))"#, true);
        assert_eq!(utf8.default_prefix().as_deref(), Some("B&APw-ro &- Co/"));
        assert_eq!(utf8.listed_apart(), ["A&APE-os/"]);
        let utf7 = read(r#"(("B&APw-ro/" "/")) NIL NIL"#, false);
        assert_eq!(utf7.default_prefix().as_deref(), Some("B&APw-ro/"));
    }
    #[test]
    fn permanent_flags_say_which_keywords_stay() {
        use crate::manage::keywords::Keywords;
        let select = |flags: &str| {
            let data = format!("* 1 EXISTS\r\n* OK [UIDVALIDITY 4] ok\r\n{flags}");
            selected_from(data.as_bytes(), "INBOX", false).unwrap()
        };
        let silent = select("* FLAGS (\\Seen)\r\n");
        assert!(silent.keeps("Work") && silent.kept_keywords() == Keywords::ALL);
        let any = select("* OK [PERMANENTFLAGS (\\Seen \\*)] ok\r\n");
        assert!(any.keeps("Work") && any.kept_keywords() == Keywords::ALL);
        let listed = select("* OK [PERMANENTFLAGS (\\Seen Work $Muted)] ok\r\n");
        assert!(listed.keeps("work") && !listed.keeps("$Pinned"));
        assert_eq!(listed.kept_keywords(), Keywords::MUTED);
        assert!(!select("* OK [PERMANENTFLAGS ()] none\r\n").keeps("Work"));
        assert!(!silent.uids_change);
        assert!(select("* NO [UIDNOTSTICKY] Non-persistent UIDs\r\n").uids_change);
    }
    /// RFC 9979 §8: the mailboxes marked `\Snoozed` and `\Memos` are
    /// found by their attribute; memos are never a folder of mail, while
    /// snoozed and scheduled mail are.
    #[test]
    fn rfc_9979_mailbox_attributes_are_found() {
        use crate::manage::keywords::attributes::{MEMOS, SNOOZED};
        let names = [
            Name::for_test("INBOX", "/", &[]),
            Name::for_test("Later", "/", &["\\Snoozed"]),
            Name::for_test("Notes to self", "/", &["\\Memos"]),
            Name::for_test("Send later", "/", &["\\Scheduled"]),
        ];
        assert_eq!(marked_folder(&names, SNOOZED).as_deref(), Some("Later"));
        assert_eq!(
            marked_folder(&names, MEMOS).as_deref(),
            Some("Notes to self")
        );
        let shown: Vec<String> = custom_folders(&names).into_iter().map(|f| f.name).collect();
        assert_eq!(shown, ["Later", "Send later"]);
        assert!(!label_keyword("$MailFlagBit0") && !label_keyword("$memo"));
        assert!(keyword("$muted").is_err() && keyword("$NotifyMe").is_ok());
    }
    #[test]
    fn mailbox_append_limits_are_read() {
        // The patched parser reads them (imap-codec 0005), so they are asked.
        assert!(reads_status_appendlimit());
        assert!(reads_status_size());
        assert_eq!(
            status_append_limit(b"* STATUS \"Sent\" (APPENDLIMIT 1048576)\r\na1 OK\r\n"),
            Some(Some(1048576))
        );
        assert_eq!(
            status_append_limit(b"* STATUS Archive (MESSAGES 2 APPENDLIMIT NIL)\r\n"),
            Some(None)
        );
        assert_eq!(
            status_append_limit(b"* STATUS INBOX (MESSAGES 2)\r\n"),
            None
        );
    }
    #[test]
    fn read_only_selects_are_recognized() {
        assert!(opened_read_only(
            b"* 1 EXISTS\r\na3 OK [READ-ONLY] EXAMINE done\r\n"
        ));
        // RFC 8474 §4.1.
        assert_eq!(
            mailbox_id(b"* 2 EXISTS\r\n* OK [MAILBOXID (F2212ea87-6097_x)] Ok\r\na1 OK done\r\n")
                .as_deref(),
            Some("F2212ea87-6097_x")
        );
        assert_eq!(mailbox_id(b"* OK [UIDVALIDITY 3] Ok\r\n"), None);
        assert_eq!(mailbox_id(b"* OK [MAILBOXID (bad id!)] Ok\r\n"), None);
        assert!(opened_read_only(b"a3 ok [read-only] done\r\n"));
        assert!(!opened_read_only(
            b"* OK [READ-ONLY] old\r\na3 OK [READ-WRITE] done\r\n"
        ));
        assert!(!opened_read_only(b""));
    }
    #[test]
    fn uid_ranges_are_compact() {
        assert_eq!(uid_ranges(&[9, 1, 2, 3, 7, 3]), "1:3,7,9");
        assert_eq!(uid_ranges(&[]), "");
    }
    #[test]
    fn gmail_limits_are_recognized() {
        assert!(throttled(&anyhow::anyhow!(
            "NO [ALERT] Account exceeded command or bandwidth limits. (Failure)"
        )));
        assert!(throttled(&anyhow::anyhow!("NO [THROTTLED] slow down")));
        assert!(!throttled(&anyhow::anyhow!(
            "NO [AUTHENTICATIONFAILED] bad"
        )));
    }
}

#[cfg(test)]
mod token_tests {
    use super::*;
    #[test]
    fn tokens_read_literals() {
        assert_eq!(
            tokens("(\"a\" {5}\r\nb c d NIL)"),
            vec![
                Token::Open,
                Token::Text("a".into()),
                Token::Text("b c d".into()),
                Token::Nil,
                Token::Close
            ]
        );
        assert_eq!(tokens("{x}"), vec![Token::Text("{x}".into())]);
    }
    /// Extension replies keep their literals whole,
    /// line breaks too; one whose bytes aren't UTF-8 is still read, its
    /// literals' sizes counted anew.
    #[test]
    fn extension_replies_keep_their_literals() {
        let data = b"* NAMESPACE (({7}\r\nINB\r\nOX \".\")) NIL NIL\r\n* MYRIGHTS INBOX lr\r\n";
        let lines = other_lines(data, "NAMESPACE").unwrap();
        assert_eq!(lines, ["(({7}\r\nINB\r\nOX \".\")) NIL NIL"]);
        assert_eq!(other_lines(data, "MYRIGHTS").unwrap(), ["INBOX lr"]);
        let data = b"* ID (\"name\" {3}\r\n\xffab \"os\" ~{2}\r\nok)\r\n";
        let lines = other_lines(data, "ID").unwrap();
        assert_eq!(lines, ["(\"name\" {5}\r\n\u{fffd}ab \"os\" {2}\r\nok)"]);
        assert_eq!(
            tokens(&lines[0]),
            vec![
                Token::Open,
                Token::Text("name".into()),
                Token::Text("\u{fffd}ab".into()),
                Token::Text("os".into()),
                Token::Text("ok".into()),
                Token::Close
            ]
        );
        assert_eq!(
            tokens("~{2}\r\nab x"),
            vec![Token::Text("ab".into()), Token::Text("x".into())]
        );
    }
    #[test]
    fn untagged_replies_are_framed_by_their_literals() {
        let data = b"* LIST () \"/\" INBOX\r\n* METADATA INBOX (/shared/comment {12}\r\nA\r\n* OK fake /private/comment NIL)\r\na1 OK done\r\n";
        let replies = untagged_replies(data);
        assert_eq!(
            replies,
            [
                "LIST () \"/\" INBOX",
                "METADATA INBOX (/shared/comment {12}\r\nA\r\n* OK fake /private/comment NIL)"
            ]
        );
        // A literal longer than what is there ends with the data.
        assert_eq!(untagged_replies(b"* ID ({99}\r\nab"), ["ID ({99}\r\nab"]);
    }
}

#[cfg(test)]
mod scram_tests {
    use super::*;
    use crate::sync::sasl::ScramServer;
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use std::io::{BufRead, BufReader, Write};

    /// How the mock server ends a SCRAM exchange that checked out.
    #[derive(Clone, Copy)]
    enum Ending {
        /// RFC 9051 §6.2.2: the server-final message as a `+` challenge,
        /// answered with an empty line, then the tagged OK.
        Challenge,
        /// RFC 4959 §4 lets protocols carry the success data in the OK
        /// itself; IMAP does not (RFC 9051 §6.2.2 has it sent as a
        /// challenge), so a client may refuse this.
        OkOnly,
    }
    /// A loopback IMAP server speaking SCRAM-SHA-256 as `server` does.
    fn imap_server(
        mut server: ScramServer,
        sasl_ir: bool,
        ending: Ending,
    ) -> (u16, Vec<u8>, crate::sys::thread::JoinHandle<Vec<String>>) {
        let (cert, acceptor) = crate::manage::backend::protocol_tests_tls().unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = crate::sys::thread::spawn(move || {
            let mut seen = Vec::new();
            let (socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            let mut r = BufReader::new(acceptor.accept(socket).unwrap());
            let ir = if sasl_ir { " SASL-IR" } else { "" };
            write!(
                r.get_mut(),
                "* OK [CAPABILITY IMAP4rev1{ir} AUTH=SCRAM-SHA-256 LOGINDISABLED] ready\r\n"
            )
            .unwrap();
            let read = |r: &mut BufReader<_>| {
                let mut line = String::new();
                // A client that hung up reads as an empty line.
                let _ = r.read_line(&mut line);
                line.trim_end().to_owned()
            };
            let command = read(&mut r);
            seen.push(command.clone());
            let mut words = command.split(' ');
            let tag = words.next().unwrap().to_owned();
            assert_eq!(words.next(), Some("AUTHENTICATE"));
            assert_eq!(words.next(), Some("SCRAM-SHA-256"));
            let client_first = match words.next() {
                Some(initial) => STANDARD.decode(initial).unwrap(),
                None => {
                    write!(r.get_mut(), "+ \r\n").unwrap();
                    STANDARD.decode(read(&mut r)).unwrap()
                }
            };
            let first = server.first(&client_first);
            write!(r.get_mut(), "+ {}\r\n", STANDARD.encode(first)).unwrap();
            let client_final = STANDARD.decode(read(&mut r)).unwrap();
            let Some(last) = server.last(&client_final) else {
                write!(r.get_mut(), "{tag} NO [AUTHENTICATIONFAILED] wrong\r\n").unwrap();
                return seen;
            };
            match ending {
                Ending::Challenge => {
                    write!(r.get_mut(), "+ {}\r\n", STANDARD.encode(last)).unwrap();
                    let empty = read(&mut r);
                    // A client that can't verify the server cancels.
                    if empty == "*" {
                        write!(r.get_mut(), "{tag} BAD cancelled\r\n").unwrap();
                        return seen;
                    }
                    assert_eq!(
                        empty, "",
                        "the server-final challenge is answered with nothing"
                    );
                    write!(r.get_mut(), "{tag} OK signed in\r\n").unwrap();
                }
                Ending::OkOnly => {
                    write!(r.get_mut(), "{tag} OK signed in\r\n").unwrap();
                }
            }
            // ID, COMPRESS, LOGOUT…: whatever follows signing in.
            loop {
                let line = read(&mut r);
                if line.is_empty() {
                    return seen;
                }
                seen.push(line.clone());
                let (tag, command) = line.split_once(' ').unwrap();
                if command.eq_ignore_ascii_case("CAPABILITY") {
                    write!(r.get_mut(), "* CAPABILITY IMAP4rev1\r\n").unwrap();
                }
                let _ = write!(r.get_mut(), "{tag} OK done\r\n");
                if command.eq_ignore_ascii_case("LOGOUT") {
                    return seen;
                }
            }
        });
        (port, cert, handle)
    }
    fn sign_in(port: u16, cert: &[u8], password: &str) -> Result<ImapSession> {
        let mut a = Account::new(Provider::Imap);
        a.email = "user@example.com".into();
        a.incoming_host = "localhost".into();
        a.incoming_port = port;
        let tls = native_tls::TlsConnector::builder()
            .add_root_certificate(native_tls::Certificate::from_pem(cert)?)
            .build()?;
        let secret = Secret {
            password: password.into(),
            ..Default::default()
        };
        imap_login(&a, &secret, &tls)
    }

    /// RFC 5802 §5 and RFC 9051 §6.2.2: the server's signature, sent as the
    /// last challenge, reaches the exchange and is checked, with SASL-IR
    /// (RFC 4959) and without it.
    #[test]
    fn scram_server_signature_is_checked_over_imap() {
        for sasl_ir in [true, false] {
            let (port, cert, server) =
                imap_server(ScramServer::new("pencil"), sasl_ir, Ending::Challenge);
            let mut session = sign_in(port, &cert, "pencil").unwrap_or_else(|e| panic!("{e:#}"));
            session.logout().unwrap();
            let seen = server.join().unwrap();
            assert_eq!(
                seen[0].split(' ').count(),
                if sasl_ir { 4 } else { 3 },
                "the first message goes with the command only with SASL-IR: {}",
                seen[0]
            );
            // A server that doesn't know the password can't sign: not signed
            // in, though it said OK.
            let mut forged = ScramServer::new("pencil");
            forged.forged = Some("guess".into());
            let (port, cert, server) = imap_server(forged, sasl_ir, Ending::Challenge);
            let Err(error) = sign_in(port, &cert, "pencil") else {
                panic!("signed in")
            };
            assert!(
                format!("{error:#}").contains("SCRAM signature mismatch"),
                "{error:#}"
            );
            assert!(
                error
                    .downcast_ref::<crate::manage::status::AccessFailure>()
                    .is_some()
            );
            server.join().unwrap();
        }
        // A server that says OK without ever signing isn't trusted either.
        let (port, cert, server) = imap_server(ScramServer::new("pencil"), true, Ending::OkOnly);
        let Err(error) = sign_in(port, &cert, "pencil") else {
            panic!("signed in")
        };
        assert!(
            format!("{error:#}").contains("no SCRAM signature"),
            "{error:#}"
        );
        server.join().unwrap();
        // A wrong password is the server's refusal.
        let (port, cert, server) = imap_server(ScramServer::new("pencil"), true, Ending::Challenge);
        assert!(sign_in(port, &cert, "wrong").is_err());
        server.join().unwrap();
    }

    /// Signs in to a server that offers SCRAM-SHA-256-PLUS alone and takes
    /// `takes`, over TLS up to `newest`: the bindings given it, one a
    /// connection, each checked against the server's own end.
    fn bound_sign_in(
        takes: &'static str,
        newest: native_tls::Protocol,
        password: &str,
    ) -> (Result<()>, Vec<String>) {
        use openssl::ssl::{SslAcceptor, SslMethod};
        // The usual test acceptor speaks TLS 1.2 at most.
        let made =
            crate::sync::trust::tests::make("localhost", &["localhost"], false, None, -1, 30);
        let cert = made.pem();
        let mut acceptor = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls()).unwrap();
        acceptor.set_private_key(&made.key).unwrap();
        acceptor.set_certificate(&made.cert).unwrap();
        let acceptor = acceptor.build();
        // Its signature is SHA-256's, so the binding is too (RFC 5929 §4.1).
        let end_point = crate::sync::ews::tls_server_end_point(&made.der());
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let (done, stop) = std::sync::mpsc::channel::<()>();
        let server = crate::sys::thread::spawn(move || {
            let mut given = Vec::new();
            loop {
                let socket = match listener.accept() {
                    Ok((socket, _)) => socket,
                    Err(_) if stop.try_recv().is_ok() => return given,
                    Err(_) => {
                        crate::sys::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                };
                socket.set_nonblocking(false).unwrap();
                let tls = acceptor.accept(socket).unwrap();
                let mut exported = [0; 32];
                tls.ssl()
                    .export_keying_material(&mut exported, "EXPORTER-Channel-Binding", Some(b""))
                    .unwrap();
                let mut r = BufReader::new(tls);
                let read = |r: &mut BufReader<_>| {
                    let mut line = String::new();
                    let _ = r.read_line(&mut line);
                    line.trim_end().to_owned()
                };
                write!(
                    r.get_mut(),
                    "* OK [CAPABILITY IMAP4rev1 SASL-IR AUTH=SCRAM-SHA-256-PLUS AUTH=PLAIN] ready\r\n"
                )
                .unwrap();
                let command = read(&mut r);
                let words: Vec<&str> = command.split(' ').collect();
                assert_eq!(words[1..3], ["AUTHENTICATE", "SCRAM-SHA-256-PLUS"]);
                let first = String::from_utf8(STANDARD.decode(words[3]).unwrap()).unwrap();
                let (header, bare) = first.split_once(",,").unwrap();
                let kind = header.strip_prefix("p=").unwrap().to_owned();
                given.push(kind.clone());
                if kind != takes {
                    write!(r.get_mut(), "{} NO unsupported\r\n", words[0]).unwrap();
                    continue;
                }
                let mut scram = ScramServer::new("pencil");
                let challenge = scram.first(format!("n,,{bare}").as_bytes());
                write!(r.get_mut(), "+ {}\r\n", STANDARD.encode(challenge)).unwrap();
                let last = STANDARD.decode(read(&mut r)).unwrap();
                let ours = if kind == "tls-exporter" {
                    &exported[..]
                } else {
                    &end_point
                };
                let bound = [header.as_bytes(), b",,", ours].concat();
                let bound = format!("c={},", STANDARD.encode(bound));
                assert!(last.starts_with(bound.as_bytes()), "another connection's");
                let Some(proof) = scram.last(&last) else {
                    write!(r.get_mut(), "{} NO wrong\r\n", words[0]).unwrap();
                    continue;
                };
                write!(r.get_mut(), "+ {}\r\n", STANDARD.encode(proof)).unwrap();
                read(&mut r);
                write!(r.get_mut(), "{} OK signed in\r\n", words[0]).unwrap();
                loop {
                    let line = read(&mut r);
                    let Some((tag, command)) = line.split_once(' ') else {
                        break;
                    };
                    if command.eq_ignore_ascii_case("CAPABILITY") {
                        write!(r.get_mut(), "* CAPABILITY IMAP4rev1\r\n").unwrap();
                    }
                    let _ = write!(r.get_mut(), "{tag} OK done\r\n");
                }
            }
        });
        let mut a = Account::new(Provider::Imap);
        a.email = "user@example.com".into();
        a.incoming_host = "localhost".into();
        a.incoming_port = port;
        let tls = native_tls::TlsConnector::builder()
            .add_root_certificate(native_tls::Certificate::from_pem(&cert).unwrap())
            .max_protocol_version(Some(newest))
            .build()
            .unwrap();
        let secret = Secret {
            password: password.into(),
            ..Default::default()
        };
        let signed_in = imap_login(&a, &secret, &tls).map(drop);
        done.send(()).unwrap();
        (signed_in, server.join().unwrap())
    }

    /// RFC 9266 over TLS 1.3, `tls-server-end-point` over 1.2, and the other
    /// on a new connection where the server doesn't know the first; never
    /// AUTH=PLAIN, which the server offers too.
    #[test]
    fn sign_ins_are_bound_as_the_server_takes_them() {
        use native_tls::Protocol::{Tlsv12, Tlsv13};
        let (exporter, end_point) = ("tls-exporter", "tls-server-end-point");
        // Secure Transport and SChannel can't export.
        let exports = cfg!(not(any(windows, target_vendor = "apple")));
        let first = if exports { exporter } else { end_point };
        let (result, given) = bound_sign_in(first, Tlsv13, "pencil");
        result.unwrap_or_else(|e| panic!("{e:#}"));
        assert_eq!(given, [first]);
        let (result, given) = bound_sign_in(end_point, Tlsv12, "pencil");
        result.unwrap_or_else(|e| panic!("{e:#}"));
        assert_eq!(given, [end_point]);
        if exports {
            let (result, given) = bound_sign_in(end_point, Tlsv13, "pencil");
            result.unwrap_or_else(|e| panic!("{e:#}"));
            assert_eq!(given, [exporter, end_point]);
            let (result, given) = bound_sign_in("tls-unique", Tlsv13, "pencil");
            assert!(result.is_err());
            assert_eq!(given, [exporter, end_point]);
        }
        let (result, _) = bound_sign_in(end_point, Tlsv12, "wrong");
        assert!(result.is_err());
    }
}

#[cfg(test)]
mod preauth_tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};

    #[test]
    fn greetings_are_told_apart() {
        assert_eq!(greeting_kind("* OK ready"), Some(false));
        assert_eq!(greeting_kind("* OK"), Some(false));
        assert_eq!(greeting_kind("* ok [CAPABILITY IMAP4rev1] hi"), Some(false));
        assert_eq!(greeting_kind("* PREAUTH signed in"), Some(true));
        assert_eq!(greeting_kind("* preauth\r\n"), Some(true));
        assert_eq!(greeting_kind("* OKAY"), None);
        assert_eq!(greeting_kind("* PREAUTHX"), None);
        assert_eq!(greeting_kind("* BYE go away"), None);
        assert_eq!(greeting_kind("+ OK"), None);
        assert_eq!(
            greeting_text("* PREAUTH [CAPABILITY IMAP4rev2] Logged in as joe"),
            "Logged in as joe"
        );
        assert_eq!(greeting_text("* OK [ALERT] ready"), "ready");
    }

    /// RFC 9051 §7.1.4: over STARTTLS, a PREAUTH greeting closes the
    /// connection before anything is sent.
    #[test]
    fn preauth_before_starttls_is_refused() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = crate::sys::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            socket.write_all(b"* PREAUTH welcome\r\n").unwrap();
            let mut heard = String::new();
            let _ = BufReader::new(socket).read_line(&mut heard);
            heard
        });
        let socket = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        let mut wire = Wire::new(socket);
        let error = starttls(&mut wire).unwrap_err();
        assert!(format!("{error:#}").contains("PREAUTH"), "{error:#}");
        drop(wire);
        assert_eq!(server.join().unwrap(), "", "nothing was sent");
    }

    /// Over implicit TLS, a PREAUTH greeting is a session signed in already:
    /// neither LOGIN nor AUTHENTICATE is sent, and it works as any other.
    #[test]
    fn preauth_over_tls_signs_in_without_credentials() {
        let (cert, acceptor) = crate::manage::backend::protocol_tests_tls().unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = crate::sys::thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            let mut r = BufReader::new(acceptor.accept(socket).unwrap());
            write!(
                r.get_mut(),
                "* PREAUTH [CAPABILITY IMAP4rev1 IDLE] signed in by certificate\r\n"
            )
            .unwrap();
            let mut seen = Vec::new();
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap_or(0) == 0 {
                    return seen;
                }
                let line = line.trim_end().to_owned();
                seen.push(line.clone());
                let (tag, command) = line.split_once(' ').unwrap();
                if command.eq_ignore_ascii_case("CAPABILITY") {
                    write!(r.get_mut(), "* CAPABILITY IMAP4rev1 IDLE\r\n").unwrap();
                }
                if command.eq_ignore_ascii_case("LOGOUT") {
                    write!(r.get_mut(), "* BYE logging out\r\n").unwrap();
                }
                write!(r.get_mut(), "{tag} OK done\r\n").unwrap();
                if command.eq_ignore_ascii_case("LOGOUT") {
                    return seen;
                }
            }
        });
        let mut a = Account::new(Provider::Imap);
        a.email = "user@example.com".into();
        a.incoming_host = "localhost".into();
        a.incoming_port = port;
        let tls = native_tls::TlsConnector::builder()
            .add_root_certificate(native_tls::Certificate::from_pem(&cert).unwrap())
            .build()
            .unwrap();
        let secret = Secret {
            password: "never sent".into(),
            ..Default::default()
        };
        let mut session = imap_login(&a, &secret, &tls).unwrap_or_else(|e| panic!("{e:#}"));
        assert!(session.capabilities().unwrap().has_str("IDLE"));
        session.logout().unwrap();
        let seen = server.join().unwrap();
        assert!(
            !seen.iter().any(|l| {
                let upper = l.to_ascii_uppercase();
                upper.contains("LOGIN") || upper.contains("AUTHENTICATE")
            }),
            "{seen:?}"
        );
        assert!(!seen.iter().any(|l| l.contains("never sent")), "{seen:?}");
    }
}
