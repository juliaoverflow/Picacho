//! Settings → Diagnostics: each account's servers, what they say they can
//! do (and the RFCs that says), how Picacho's connections to them were
//! secured, its recent syncs (how long each took, and each error), and on
//! request, checks of their TLS, DANE and MTA-STS (`checks`). A redacted
//! bundle of it all can be exported for a bug report (`bundle`), with
//! credentials, tokens and personal details scrubbed (`redact`) and no mail
//! in it at all.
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

pub mod bundle;
pub mod checks;
pub mod redact;

/// How many of an account's runs a report shows.
pub const RUNS_SHOWN: usize = 30;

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
                if run.kind == "sync" {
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

/// Everything Settings → Diagnostics shows of an account, but checks.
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
    if let Err(e) = store.save_observations(&handshakes, &servers) {
        health::restore_changes(&handshakes, &servers);
        eprintln!("Picacho: couldn't save what connections learned of servers: {e:#}");
    }
}

/// What a sync or send was, for `record`.
pub struct Run<'a> {
    pub kind: &'static str,
    pub protocol: Protocol,
    pub scope: &'a str,
    /// When it started (Unix seconds), and how long it took.
    pub started: i64,
    pub took: Duration,
    pub retried: bool,
}

/// Records a sync or send of `a` that ended with `outcome` (how many
/// messages, where known), with what connections noted meanwhile. Never
/// fails the work it records: a record that can't be saved is told to
/// standard error, and the notes are kept for the next.
pub fn record(
    store: &Store,
    a: &Account,
    run: Run<'_>,
    outcome: Result<Option<u64>, &anyhow::Error>,
) {
    let row = SyncRun {
        account: a.id.clone(),
        kind: run.kind.to_owned(),
        protocol: run.protocol.label().to_owned(),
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
        eprintln!("Picacho: couldn't record a sync for Settings → Diagnostics: {e:#}");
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
            millis: 30,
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
