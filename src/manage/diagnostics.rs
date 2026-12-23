//! Settings → Developer → Sync Diagnostics: each account's servers, what they say they can
//! do (and the RFCs that says), how Picacho's connections to them were
//! secured, its recent syncs (how long each took, and each error), and on
//! request, checks of their TLS, DANE and MTA-STS (`checks`). A redacted
//! bundle of it all can be exported for a bug report (`bundle`), with
//! credentials, tokens and personal details scrubbed (`redact`) and no mail
//! in it at all.
//!
//! Nothing is recorded until it is turned on (Settings → Developer →
//! Sync Diagnostics, the `PREFERENCE`): `refresh` mirrors the preference
//! into `sync::health` (whose notes return at once while it is off) as the
//! backend starts and before each sync and send, so the background process
//! follows the window; `record` checks it for each run; turning it off
//! forgets everything recorded (`set_enabled`).
//!
//! What connections learn is noted by Sync as it goes (`sync::health`);
//! the coordinator records each sync and send (`record`), saving what was
//! noted since beside it (`store_diagnostics`), so the window shows what
//! the background process learned too.
use crate::manage::model::{Account, Provider};
use crate::manage::store::{Store, SyncRun};
use crate::sync::health::{self, Handshake, Protocol, Server};
use crate::sync::trust::Upgrade;
use std::time::Duration;

mod blocklists;
pub mod bundle;
pub mod checks;
pub mod redact;

/// How many of an account's runs a report shows.
pub const RUNS_SHOWN: usize = 30;
/// The preference that turns recording on ("1"); off without it.
pub const PREFERENCE: &str = "sync_diagnostics";
/// What runs of calendar and contacts sources that use no mail account
/// (CalDAV, CardDAV, a feed, a directory) are recorded under.
pub const PIM: &str = ":pim";

/// Whether recording is on (`PREFERENCE`).
pub fn enabled(store: &Store) -> bool {
    store.preference(PREFERENCE).as_deref() == Some("1")
}

/// Mirrors `PREFERENCE` into `sync::health` (whose notes go nowhere while
/// it's off), returning it. In tests the notes stay on: tests share the
/// process, and their stores never turn recording on.
pub fn refresh(store: &Store) -> bool {
    let on = enabled(store);
    if !cfg!(test) {
        health::set_enabled(on);
    }
    on
}

/// Turns recording on, or off and forgets everything recorded.
pub fn set_enabled(store: &Store, on: bool) -> anyhow::Result<()> {
    store.set_preference(PREFERENCE, if on { "1" } else { "0" })?;
    if !on {
        store.clear_diagnostics()?;
    }
    if !cfg!(test) {
        health::set_enabled(on);
    }
    Ok(())
}

/// What a server is to an account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    /// Where its mail comes from.
    Incoming,
    /// Where its mail goes out.
    Outgoing,
    /// Its provider's API, for reading and sending alike.
    Api,
    /// Where a sending address (`email`) of its own goes out.
    IdentityOutgoing { email: String },
    /// Another server its connections reached (its filters' ManageSieve
    /// server, its calendars and contacts).
    Other,
}

/// One of an account's servers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub role: Role,
    pub protocol: Protocol,
    /// Normalized, as `trust::normalize_host`.
    pub host: String,
    pub port: u16,
    /// How connections get to TLS.
    pub upgrade: Upgrade,
}

impl Endpoint {
    fn new(role: Role, protocol: Protocol, host: &str, port: u16, upgrade: Upgrade) -> Self {
        Self {
            role,
            protocol,
            host: crate::sync::trust::normalize_host(host),
            port,
            upgrade,
        }
    }
    /// A web API's endpoint, from its address.
    fn web(role: Role, protocol: Protocol, address: &str) -> Option<Self> {
        let url = url::Url::parse(address).ok()?;
        let host = url.host_str()?;
        Some(Self::new(
            role,
            protocol,
            host,
            url.port_or_known_default().unwrap_or(443),
            Upgrade::None,
        ))
    }
}

/// Whether an account sends over SMTP (rather than its API).
pub fn sends_over_smtp(a: &Account) -> bool {
    !a.provider.api_sending() && !a.native_api() && !a.zero_access()
}

/// The protocol an account's mail comes over.
pub fn incoming_protocol(a: &Account) -> Protocol {
    if a.provider == Provider::Pop3 {
        Protocol::Pop3
    } else if a.provider == Provider::Proton {
        Protocol::ProtonApi
    } else if a.tuta() {
        Protocol::TutaApi
    } else if a.zero_access() {
        Protocol::PinalApi
    } else if a.provider == Provider::Jmap {
        Protocol::Jmap
    } else if a.gmail_api() {
        Protocol::GmailApi
    } else if a.graph() {
        Protocol::Graph
    } else if a.ews() {
        Protocol::Ews
    } else {
        Protocol::Imap
    }
}

/// The protocol an account's mail goes out over.
pub fn outgoing_protocol(a: &Account) -> Protocol {
    if sends_over_smtp(a) {
        Protocol::Smtp
    } else {
        incoming_protocol(a)
    }
}

/// An account's servers as its settings name them: where its mail comes
/// from, where it goes out (its own and its sending addresses'), and its
/// API's server. Nothing is looked up.
pub fn endpoints(a: &Account) -> Vec<Endpoint> {
    let mut out = Vec::new();
    let incoming = incoming_protocol(a);
    let starttls = |upgrade| {
        if a.incoming_starttls {
            upgrade
        } else {
            Upgrade::None
        }
    };
    let api = match incoming {
        Protocol::Imap => Some(Endpoint::new(
            Role::Incoming,
            Protocol::Imap,
            &a.incoming_host,
            a.incoming_port,
            starttls(Upgrade::Imap),
        )),
        Protocol::Pop3 => Some(Endpoint::new(
            Role::Incoming,
            Protocol::Pop3,
            &a.incoming_host,
            a.incoming_port,
            starttls(Upgrade::Pop),
        )),
        Protocol::Jmap => Endpoint::web(
            Role::Api,
            Protocol::Jmap,
            &crate::sync::jmap::session_url(&a.incoming_host, a.incoming_port),
        ),
        Protocol::Ews => Endpoint::web(Role::Api, Protocol::Ews, &a.ews_url),
        Protocol::GmailApi => {
            Endpoint::web(Role::Api, Protocol::GmailApi, crate::sync::gmail::BASE)
        }
        Protocol::Graph => Endpoint::web(Role::Api, Protocol::Graph, crate::sync::graph::BASE),
        Protocol::ProtonApi => Endpoint::web(
            Role::Api,
            Protocol::ProtonApi,
            crate::sync::proton::API_BASE_URL,
        ),
        Protocol::TutaApi => Endpoint::web(
            Role::Api,
            Protocol::TutaApi,
            &crate::sync::tuta::api_origin(),
        ),
        Protocol::PinalApi => {
            Endpoint::web(Role::Api, Protocol::PinalApi, &crate::sync::za::api::base())
        }
        _ => None,
    };
    out.extend(api.filter(|e| !e.host.is_empty()));
    if sends_over_smtp(a) && !a.smtp_host.trim().is_empty() {
        let implicit = crate::manage::model::smtp_implicit_tls(a.smtp_tls, a.smtp_port);
        out.push(Endpoint::new(
            Role::Outgoing,
            Protocol::Smtp,
            &a.smtp_host,
            a.smtp_port,
            if implicit {
                Upgrade::None
            } else {
                Upgrade::Smtp
            },
        ));
    }
    for identity in &a.identities {
        let Some(smtp) = identity.smtp.as_ref().filter(|s| !s.host.trim().is_empty()) else {
            continue;
        };
        let implicit = crate::manage::model::smtp_implicit_tls(smtp.tls, smtp.port);
        let endpoint = Endpoint::new(
            Role::IdentityOutgoing {
                email: identity.email.clone(),
            },
            Protocol::Smtp,
            &smtp.host,
            smtp.port,
            if implicit {
                Upgrade::None
            } else {
                Upgrade::Smtp
            },
        );
        if !out
            .iter()
            .any(|e| e.host == endpoint.host && e.port == endpoint.port)
        {
            out.push(endpoint);
        }
    }
    out
}

/// What was last learned of one of an account's servers.
#[derive(Clone, Debug, PartialEq)]
pub struct EndpointReport {
    pub endpoint: Endpoint,
    /// Its last TLS handshake, as a connection of Picacho's saw it.
    pub handshake: Option<Handshake>,
    /// What it last said it can do (to this account, where heard by its
    /// connection; else to anyone).
    pub server: Option<Server>,
}

/// How an account's recent syncs went.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunStats {
    /// Runs counted (those shown).
    pub runs: usize,
    pub failures: usize,
    /// Failures since the last success.
    pub failing_for: usize,
    pub last_success: Option<i64>,
    /// The last failure's time and error.
    pub last_failure: Option<(i64, String)>,
    /// Successful syncs' median and slowest durations.
    pub median_millis: Option<u64>,
    pub slowest_millis: Option<u64>,
}

impl RunStats {
    pub fn of(runs: &[SyncRun]) -> Self {
        let mut stats = Self {
            runs: runs.len(),
            ..Self::default()
        };
        let mut durations: Vec<u64> = Vec::new();
        let mut counting = true;
        for run in runs {
            if run.ok {
                counting = false;
                stats.last_success = stats.last_success.or(Some(run.started));
                if run.kind != "send" {
                    durations.push(run.millis);
                }
            } else {
                stats.failures += 1;
                if counting {
                    stats.failing_for += 1;
                }
                if stats.last_failure.is_none() {
                    stats.last_failure = Some((run.started, run.error.clone().unwrap_or_default()));
                }
            }
        }
        durations.sort_unstable();
        stats.median_millis = durations.get(durations.len() / 2).copied();
        stats.slowest_millis = durations.last().copied();
        stats
    }
}

/// Everything Settings → Developer → Sync Diagnostics shows of an account, but checks.
#[derive(Clone, Debug, PartialEq)]
pub struct AccountReport {
    pub account: String,
    pub endpoints: Vec<EndpointReport>,
    /// Newest first, at most `RUNS_SHOWN`.
    pub runs: Vec<SyncRun>,
    pub stats: RunStats,
    /// Connections refused lately for their certificates, to its servers.
    pub rejections: Vec<crate::sync::trust::Rejection>,
}

/// Saves what this process's connections noted since last saved, outside a
/// recorded run (before a report is read, say). What can't be saved is
/// kept for the next try.
pub fn save_noted(store: &Store) {
    let (handshakes, servers) = health::take_changes();
    if !enabled(store) {
        return;
    }
    if let Err(e) = store.save_observations(&handshakes, &servers) {
        health::restore_changes(&handshakes, &servers);
        eprintln!("Picacho: couldn't save what connections learned of servers: {e:#}");
    }
}

/// What a sync or send was, for `record`.
pub struct Run<'a> {
    /// `sync`, `send`, `drafts`, `calendar` or `contacts`.
    pub kind: &'static str,
    /// The protocol or API it went over, as shown.
    pub protocol: &'a str,
    pub scope: &'a str,
    /// When it started (Unix seconds), and how long it took.
    pub started: i64,
    pub took: Duration,
    pub retried: bool,
}

/// Records a sync or send of account `account` (or `PIM`) that ended with
/// `outcome` (how many items, where known), with what connections noted
/// meanwhile; nothing while recording is off. Never fails the work it
/// records: a record that can't be saved is told to standard error, and
/// the notes are kept for the next.
pub fn record(
    store: &Store,
    account: &str,
    run: Run<'_>,
    outcome: Result<Option<u64>, &anyhow::Error>,
) {
    if !enabled(store) {
        // What was noted before it was turned off goes too.
        let _ = health::take_changes();
        return;
    }
    let row = SyncRun {
        account: account.to_owned(),
        kind: run.kind.to_owned(),
        protocol: run.protocol.to_owned(),
        scope: run.scope.to_owned(),
        started: run.started,
        millis: u64::try_from(run.took.as_millis()).unwrap_or(u64::MAX),
        ok: outcome.is_ok(),
        error: outcome.as_ref().err().map(|e| format!("{e:#}")),
        retried: run.retried,
        count: outcome.ok().flatten(),
    };
    let (handshakes, servers) = health::take_changes();
    if let Err(e) = store.record_sync_run(&row, &handshakes, &servers) {
        health::restore_changes(&handshakes, &servers);
        eprintln!(
            "Picacho: couldn't record a sync for Settings → Developer → Sync Diagnostics: {e:#}"
        );
    }
}

/// A calendar or contacts source, as Sync Diagnostics records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PimSource {
    /// The mail account it uses (its runs are that account's); `None`: a
    /// server of its own (its runs are `PIM`'s).
    pub owner: Option<String>,
    /// What it goes over, as shown.
    pub protocol: &'static str,
    /// Its name as Settings shows it, else its server's.
    pub label: String,
    /// Its server, where it is one of its own.
    pub endpoint: Option<Endpoint>,
}

impl PimSource {
    /// What runs are recorded under.
    pub fn bucket(&self) -> &str {
        self.owner.as_deref().unwrap_or(PIM)
    }
}

/// A source's server, from its address (`webcal:` is HTTPS; `ldap:` is
/// upgraded with StartTLS).
fn source_endpoint(url: &str, protocol: Protocol) -> Option<Endpoint> {
    let parsed = url::Url::parse(url.trim()).ok()?;
    let host = parsed.host_str()?;
    let (port, upgrade) = match parsed.scheme() {
        "webcal" | "webcals" => (parsed.port().unwrap_or(443), Upgrade::None),
        "ldap" => (parsed.port().unwrap_or(389), Upgrade::Ldap),
        "ldaps" => (parsed.port().unwrap_or(636), Upgrade::None),
        _ => (parsed.port_or_known_default()?, Upgrade::None),
    };
    Some(Endpoint::new(Role::Other, protocol, host, port, upgrade))
}

fn source_label(label: &str, url: &str) -> String {
    let label = label.trim();
    if !label.is_empty() {
        return health::clip(label, 128);
    }
    url::Url::parse(url.trim())
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
        .unwrap_or_default()
}

/// A calendar source, by its server's settings.
pub fn calendar_source(server: &crate::sync::caldav::Server) -> PimSource {
    let (protocol, kind) = if server.feed {
        ("iCalendar feed", Some(Protocol::Feed))
    } else if !server.google_account.is_empty() {
        ("Google Calendar API", None)
    } else if !server.proton_account.is_empty() {
        ("Proton API", None)
    } else if !server.tuta_account.is_empty() {
        ("Tuta API", None)
    } else if !server.pinal_account.is_empty() {
        ("Pinal Mail API", None)
    } else if !server.jmap_account.is_empty() {
        ("JMAP", None)
    } else if !server.graph_account.is_empty() {
        ("Microsoft Graph", None)
    } else if !server.ews_account.is_empty() {
        ("Exchange Web Services", None)
    } else {
        ("CalDAV", Some(Protocol::CalDav))
    };
    let owner = server.account().map(str::to_owned);
    PimSource {
        endpoint: kind
            .filter(|_| owner.is_none())
            .and_then(|p| source_endpoint(&server.url, p)),
        owner,
        protocol,
        label: source_label(&server.label, &server.url),
    }
}

/// A contacts source, by its server's settings.
pub fn contacts_source(server: &crate::sync::carddav::Server) -> PimSource {
    let (protocol, kind) = if server.ldap.is_some() {
        ("LDAP", Some(Protocol::Ldap))
    } else if !server.google_account.is_empty() {
        ("Google People API", None)
    } else if !server.proton_account.is_empty() {
        ("Proton API", None)
    } else if !server.tuta_account.is_empty() {
        ("Tuta API", None)
    } else if !server.pinal_account.is_empty() {
        ("Pinal Mail API", None)
    } else if !server.jmap_account.is_empty() {
        ("JMAP", None)
    } else if !server.graph_account.is_empty() {
        ("Microsoft Graph", None)
    } else if !server.ews_account.is_empty() {
        ("Exchange Web Services", None)
    } else {
        ("CardDAV", Some(Protocol::CardDav))
    };
    let owner = server.account().map(str::to_owned);
    PimSource {
        endpoint: kind
            .filter(|_| owner.is_none())
            .and_then(|p| source_endpoint(&server.url, p)),
        owner,
        protocol,
        label: source_label("", &server.url),
    }
}

/// Runs one source's sync (`work`) of `kind` (`calendar` or `contacts`),
/// recording it.
pub fn record_pim(
    store: &Store,
    kind: &'static str,
    source: &PimSource,
    work: impl FnOnce() -> anyhow::Result<usize>,
) -> anyhow::Result<usize> {
    refresh(store);
    let started = chrono::Utc::now().timestamp();
    let clock = web_time::Instant::now();
    let result = work();
    record(
        store,
        source.bucket(),
        Run {
            kind,
            protocol: source.protocol,
            scope: &format!("source:{}", source.label),
            started,
            took: clock.elapsed(),
            retried: false,
        },
        result.as_ref().map(|n| Some(*n as u64)),
    );
    result
}

/// The servers of the calendar and contacts sources that use no mail
/// account, each once: `PIM`'s endpoints.
pub fn pim_endpoints(backend: &crate::manage::backend::Backend) -> Vec<Endpoint> {
    let mut out: Vec<Endpoint> = Vec::new();
    let mut add = |e: Option<Endpoint>| {
        if let Some(e) = e
            && !out
                .iter()
                .any(|o| o.host == e.host && o.port == e.port && o.protocol == e.protocol)
        {
            out.push(e);
        }
    };
    for id in backend.calendar_source_ids() {
        if let Some(server) = backend.in_calendar_source(&id, || backend.calendar_server()) {
            add(calendar_source(&server).endpoint);
        }
    }
    for id in backend.contacts_source_ids() {
        if let Some(server) = backend.in_contacts_source(&id, || backend.contacts_server()) {
            add(contacts_source(&server).endpoint);
        }
    }
    out
}

/// `PIM`'s report: its sources' servers, and what was heard of them.
pub fn pim_report(store: &Store, endpoints: Vec<Endpoint>) -> AccountReport {
    let (handshakes, servers) = known(store);
    let runs = store.sync_runs(PIM, RUNS_SHOWN).unwrap_or_default();
    let rejections = crate::sync::trust::recent();
    let endpoints = endpoints
        .into_iter()
        .map(|endpoint| EndpointReport {
            handshake: handshakes
                .iter()
                .find(|h| h.host == endpoint.host && h.port == endpoint.port)
                .cloned(),
            server: server_for(&servers, &endpoint, PIM).cloned(),
            endpoint,
        })
        .collect::<Vec<_>>();
    let rejections = rejections
        .into_iter()
        .filter(|r| {
            endpoints
                .iter()
                .any(|e| e.endpoint.host == r.host && e.endpoint.port == r.port)
        })
        .collect();
    AccountReport {
        account: PIM.to_owned(),
        stats: RunStats::of(&runs),
        endpoints,
        runs,
        rejections,
    }
}

/// Of `kept` (from the database) and `here` (this process's own notes),
/// the newer of each, by key.
fn newest<T: Clone>(
    kept: Vec<T>,
    here: Vec<T>,
    key: impl Fn(&T) -> String,
    at: impl Fn(&T) -> i64,
) -> Vec<T> {
    let mut out: std::collections::HashMap<String, T> = std::collections::HashMap::new();
    for item in kept.into_iter().chain(here) {
        let k = key(&item);
        match out.get(&k) {
            Some(existing) if at(existing) > at(&item) => {}
            _ => {
                out.insert(k, item);
            }
        }
    }
    let mut out: Vec<T> = out.into_values().collect();
    out.sort_by_key(|item| std::cmp::Reverse(at(item)));
    out
}

/// Every handshake and server known: saved ones and this process's.
pub fn known(store: &Store) -> (Vec<Handshake>, Vec<Server>) {
    let (kept_h, kept_s) = store.observations().unwrap_or_default();
    let (here_h, here_s) = health::snapshot();
    (
        newest(kept_h, here_h, Handshake::key, |h| h.at),
        newest(kept_s, here_s, Server::key, |s| s.at),
    )
}

/// What `servers` say of `endpoint`, as heard by `account`'s connections
/// where they heard it, else by anyone's.
fn server_for<'a>(servers: &'a [Server], endpoint: &Endpoint, account: &str) -> Option<&'a Server> {
    let matching = |s: &&Server| {
        s.protocol == endpoint.protocol && s.host == endpoint.host && s.port == endpoint.port
    };
    servers
        .iter()
        .filter(matching)
        .find(|s| s.account == account)
        .or_else(|| servers.iter().find(|s| matching(s)))
}

/// An account's report, from what is known.
pub fn report_from(
    a: &Account,
    handshakes: &[Handshake],
    servers: &[Server],
    runs: Vec<SyncRun>,
    rejections: &[crate::sync::trust::Rejection],
) -> AccountReport {
    let mut list = endpoints(a);
    // Other servers its own connections reached (its filters' ManageSieve
    // server, its calendars' and contacts' DAV servers).
    for s in servers.iter().filter(|s| s.account == a.id) {
        if !list
            .iter()
            .any(|e| e.host == s.host && e.port == s.port && e.protocol == s.protocol)
        {
            let upgrade = match s.protocol {
                Protocol::ManageSieve => Upgrade::Sieve,
                Protocol::Imap if s.port == 143 => Upgrade::Imap,
                Protocol::Pop3 if s.port == 110 => Upgrade::Pop,
                Protocol::Smtp if s.port != 465 => Upgrade::Smtp,
                _ => Upgrade::None,
            };
            list.push(Endpoint {
                role: Role::Other,
                protocol: s.protocol,
                host: s.host.clone(),
                port: s.port,
                upgrade,
            });
        }
    }
    let endpoints = list
        .into_iter()
        .map(|endpoint| EndpointReport {
            handshake: handshakes
                .iter()
                .find(|h| h.host == endpoint.host && h.port == endpoint.port)
                .cloned(),
            server: server_for(servers, &endpoint, &a.id).cloned(),
            endpoint,
        })
        .collect::<Vec<_>>();
    let rejections = rejections
        .iter()
        .filter(|r| {
            endpoints
                .iter()
                .any(|e| e.endpoint.host == r.host && e.endpoint.port == r.port)
        })
        .cloned()
        .collect();
    let stats = RunStats::of(&runs);
    AccountReport {
        account: a.id.clone(),
        endpoints,
        runs,
        stats,
        rejections,
    }
}

/// Forgets everything recorded: runs and observations, saved and noted.
pub fn clear(store: &Store) -> anyhow::Result<()> {
    health::clear();
    store.clear_diagnostics()
}

/// Every account's report. Blocks: reads the database.
pub fn reports(store: &Store, accounts: &[Account]) -> Vec<AccountReport> {
    save_noted(store);
    let (handshakes, servers) = known(store);
    let rejections = crate::sync::trust::recent();
    accounts
        .iter()
        .map(|a| {
            let runs = store.sync_runs(&a.id, RUNS_SHOWN).unwrap_or_default();
            report_from(a, &handshakes, &servers, runs, &rejections)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::model::{Identity, OutgoingServer};

    fn imap_account() -> Account {
        let mut a = Account::new(Provider::Imap);
        a.id = "a1".into();
        a.email = "ana@example.com".into();
        a.incoming_host = "IMAP.Example.com".into();
        a.incoming_port = 143;
        a.incoming_starttls = true;
        a.smtp_host = "smtp.example.com".into();
        a.smtp_port = 587;
        a
    }

    #[test]
    fn an_accounts_servers_come_from_its_settings() {
        let mut a = imap_account();
        a.identities.push(Identity {
            id: "i1".into(),
            email: "ana@other.example".into(),
            smtp: Some(OutgoingServer {
                host: "smtp.other.example".into(),
                port: 465,
                ..Default::default()
            }),
            ..Default::default()
        });
        let list = endpoints(&a);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].role, Role::Incoming);
        assert_eq!(list[0].host, "imap.example.com");
        assert_eq!(list[0].upgrade, Upgrade::Imap);
        assert_eq!(list[1].protocol, Protocol::Smtp);
        assert_eq!(list[1].upgrade, Upgrade::Smtp);
        assert_eq!(list[2].upgrade, Upgrade::None);
        assert!(matches!(list[2].role, Role::IdentityOutgoing { .. }));

        let mut j = Account::new(Provider::Jmap);
        j.incoming_host = "api.fastmail.com".into();
        j.incoming_port = 443;
        let list = endpoints(&j);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].protocol, Protocol::Jmap);
        assert_eq!(
            (list[0].host.as_str(), list[0].port),
            ("api.fastmail.com", 443)
        );
    }

    #[test]
    fn stats_say_how_syncs_went() {
        let run = |ok: bool, started: i64, millis: u64| SyncRun {
            account: "a".into(),
            kind: "sync".into(),
            protocol: "IMAP".into(),
            scope: "inbox".into(),
            started,
            millis,
            ok,
            error: (!ok).then(|| "no route".into()),
            retried: false,
            count: None,
        };
        // Newest first.
        let runs = vec![
            run(false, 50, 5),
            run(false, 40, 5),
            run(true, 30, 300),
            run(true, 20, 100),
            run(false, 10, 5),
            run(true, 5, 200),
        ];
        let stats = RunStats::of(&runs);
        assert_eq!(stats.runs, 6);
        assert_eq!(stats.failures, 3);
        assert_eq!(stats.failing_for, 2);
        assert_eq!(stats.last_success, Some(30));
        assert_eq!(stats.last_failure, Some((50, "no route".into())));
        assert_eq!(stats.median_millis, Some(200));
        assert_eq!(stats.slowest_millis, Some(300));
        assert_eq!(RunStats::of(&[]), RunStats::default());
    }

    #[test]
    fn reports_match_what_was_heard_to_each_server() {
        let a = imap_account();
        let handshake = Handshake {
            host: "imap.example.com".into(),
            port: 143,
            upgrade: Upgrade::Imap,
            version: Some("TLS 1.3".into()),
            cipher: Some("TLS_AES_128_GCM_SHA256".into()),
            certificate: None,
            exception: false,
            client_certificate: false,
            pinned: false,
            millis: Some(30),
            error: None,
            at: 10,
        };
        let mut anyone = Server::new(
            Protocol::Imap,
            "imap.example.com",
            143,
            ["IMAP4rev1"],
            ["PLAIN"],
        );
        anyone.account = String::new();
        let mut mine = anyone.clone();
        mine.account = "a1".into();
        mine.capabilities.push("IDLE".into());
        let mut sieve = Server::new(
            Protocol::ManageSieve,
            "imap.example.com",
            4190,
            ["VERSION"],
            ["PLAIN"],
        );
        sieve.account = "a1".into();
        let report = report_from(
            &a,
            std::slice::from_ref(&handshake),
            &[anyone, mine.clone(), sieve],
            Vec::new(),
            &[],
        );
        assert_eq!(report.endpoints.len(), 3);
        assert_eq!(report.endpoints[0].handshake, Some(handshake));
        assert_eq!(report.endpoints[0].server, Some(mine));
        assert!(report.endpoints[1].server.is_none());
        assert_eq!(report.endpoints[2].endpoint.protocol, Protocol::ManageSieve);
        assert_eq!(report.endpoints[2].endpoint.upgrade, Upgrade::Sieve);
        assert_eq!(report.endpoints[2].endpoint.role, Role::Other);
    }

    fn store() -> (Store, std::path::PathBuf) {
        let dir = crate::sys::temp_dir().join(format!("picacho-diag-{}", uuid::Uuid::new_v4()));
        (Store::open(&dir).unwrap(), dir)
    }

    fn a_run(scope: &str) -> Run<'_> {
        Run {
            kind: "sync",
            protocol: "IMAP",
            scope,
            started: 1,
            took: std::time::Duration::from_millis(5),
            retried: false,
        }
    }

    /// Off (the default), nothing is recorded; turned off, what was
    /// recorded is forgotten.
    #[test]
    fn nothing_is_recorded_until_turned_on() {
        let (store, dir) = store();
        assert!(!enabled(&store));
        record(&store, "a1", a_run("inbox"), Ok(Some(1)));
        assert!(store.sync_runs("a1", 10).unwrap().is_empty());
        set_enabled(&store, true).unwrap();
        assert!(enabled(&store) && refresh(&store));
        record(&store, "a1", a_run("inbox"), Ok(Some(1)));
        let error = anyhow::anyhow!("no route to host");
        record(&store, "a1", a_run("inbox"), Err(&error));
        let runs = store.sync_runs("a1", 10).unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].error.as_deref(), Some("no route to host"));
        let mut server = Server::new(
            Protocol::Imap,
            "imap.example.com",
            993,
            ["IMAP4rev1"],
            ["PLAIN"],
        );
        server.account = "a1".into();
        store.save_observations(&[], &[server]).unwrap();
        set_enabled(&store, false).unwrap();
        assert!(!enabled(&store));
        assert!(store.sync_runs("a1", 10).unwrap().is_empty());
        assert!(store.observations().unwrap().1.is_empty());
        record(&store, "a1", a_run("inbox"), Ok(None));
        assert!(store.sync_runs("a1", 10).unwrap().is_empty());
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    /// Calendar and contacts sources: one using a mail account is that
    /// account's; one of its own is `PIM`'s, its server among `PIM`'s.
    #[test]
    fn calendar_and_contacts_sources_are_told_apart() {
        let mut own = crate::sync::caldav::Server {
            url: "https://dav.example.com/cal/".into(),
            label: "Family".into(),
            ..Default::default()
        };
        let source = calendar_source(&own);
        assert_eq!((source.bucket(), source.protocol), (PIM, "CalDAV"));
        assert_eq!(source.label, "Family");
        let endpoint = source.endpoint.unwrap();
        assert_eq!(
            (endpoint.host.as_str(), endpoint.port),
            ("dav.example.com", 443)
        );
        assert_eq!(endpoint.protocol, Protocol::CalDav);
        own.feed = true;
        own.url = "webcal://example.org/holidays.ics".into();
        own.label = String::new();
        let feed = calendar_source(&own);
        assert_eq!(
            (feed.protocol, feed.label.as_str()),
            ("iCalendar feed", "example.org")
        );
        assert_eq!(feed.endpoint.unwrap().protocol, Protocol::Feed);
        let google = crate::sync::caldav::Server {
            google_account: "a1".into(),
            ..Default::default()
        };
        let source = calendar_source(&google);
        assert_eq!(
            (source.bucket(), source.protocol),
            ("a1", "Google Calendar API")
        );
        assert!(source.endpoint.is_none());
        let ldap = crate::sync::carddav::Server {
            url: "ldap://directory.example.com".into(),
            ldap: Some(Default::default()),
            ..Default::default()
        };
        let source = contacts_source(&ldap);
        let endpoint = source.endpoint.clone().unwrap();
        assert_eq!((source.bucket(), source.protocol), (PIM, "LDAP"));
        assert_eq!((endpoint.port, endpoint.upgrade), (389, Upgrade::Ldap));

        let (store, dir) = store();
        set_enabled(&store, true).unwrap();
        let synced = record_pim(&store, "calendar", &calendar_source(&own), || Ok(4)).unwrap();
        assert_eq!(synced, 4);
        let failed = record_pim(&store, "contacts", &calendar_source(&google), || {
            anyhow::bail!("token expired")
        });
        assert!(failed.is_err());
        let pim = store.sync_runs(PIM, 10).unwrap();
        assert_eq!(pim.len(), 1);
        assert_eq!(
            (pim[0].kind.as_str(), pim[0].scope.as_str()),
            ("calendar", "source:example.org")
        );
        assert_eq!(pim[0].count, Some(4));
        let mine = store.sync_runs("a1", 10).unwrap();
        assert_eq!(mine.len(), 1);
        assert!(!mine[0].ok && mine[0].protocol == "Google Calendar API");
        let report = pim_report(&store, vec![calendar_source(&own).endpoint.unwrap()]);
        assert_eq!(report.account, PIM);
        assert_eq!(report.runs.len(), 1);
        assert_eq!(report.endpoints.len(), 1);
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_newer_of_saved_and_noted_wins() {
        let kept = vec![("a".to_owned(), 5), ("b".to_owned(), 1)];
        let here = vec![
            ("a".to_owned(), 3),
            ("b".to_owned(), 9),
            ("c".to_owned(), 2),
        ];
        let merged = newest(kept, here, |(k, _)| k.clone(), |(_, at)| *at);
        assert_eq!(
            merged,
            vec![
                ("b".to_owned(), 9),
                ("a".to_owned(), 5),
                ("c".to_owned(), 2)
            ]
        );
    }
}
