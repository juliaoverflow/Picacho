//! Extended DNS Errors (RFC 8914): why a resolver says a lookup failed, or
//! answered as it did, for Settings → Developer → Sync Diagnostics.
//!
//! hickory's resolver turns a refusal into its response code and drops the
//! OPT record with the reason, but leaves making connections to its user.
//! So a name that failed is asked about once more (`reasons`), by a resolver
//! built from the same configuration (`config`: the same servers, the same
//! encrypted DNS) whose connections note the option (code 15) of each
//! response before hickory sees it. A response without EDNS has none.
//!
//! What a server says here is for reading only (§6): anyone on the path may
//! have written it, unless DNS is encrypted. Nothing but diagnostics asks,
//! after the lookup that counts is over, and no check's result depends on it.
use super::svcb::asked_about;
use futures::{Stream, StreamExt as _};
use hickory_resolver::{
    ConnectionProvider, PoolContext, Resolver,
    config::{ConnectionConfig, ResolverConfig, ResolverOpts},
    net::{
        NetError,
        runtime::TokioRuntimeProvider,
        xfer::{DnsExchange, DnsHandle},
    },
    proto::{
        op::{DnsRequest, DnsResponse},
        rr::{
            RecordType,
            rdata::opt::{EdnsCode, EdnsOption},
        },
    },
};
use std::{
    net::IpAddr,
    pin::Pin,
    sync::{Arc, Mutex},
};

/// The option's code (§2).
const EDE: u16 = 15;
/// The most reasons kept for one name.
const MAX_REASONS: usize = 4;
/// The most characters of a reason's text shown.
const MAX_TEXT: usize = 200;
/// The longest text looked at, in bytes; servers should keep it short (§3).
const MAX_EXTRA_TEXT: usize = 2048;

/// One of a resolver's reasons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    /// The INFO-CODE, IANA's "Extended DNS Error Codes".
    pub code: u16,
    /// The EXTRA-TEXT, fit to be shown; often empty.
    pub text: String,
}

impl Reason {
    /// From the option's data; `None` where it's too short to be one.
    fn read(data: &[u8]) -> Option<Self> {
        let (code, text) = data.split_first_chunk::<2>()?;
        Some(Self {
            code: u16::from_be_bytes(*code),
            text: shown(&text[..text.len().min(MAX_EXTRA_TEXT)]),
        })
    }

    /// As Settings words it.
    pub fn label(&self) -> String {
        let reason = t!("diagnostics-dns-reason", code = self.code);
        if self.text.is_empty() {
            t!("diagnostics-dns-says", reason = reason, code = self.code)
        } else {
            t!(
                "diagnostics-dns-says-more",
                reason = reason,
                code = self.code,
                text = self.text.as_str()
            )
        }
    }
}

/// A server's text on one line, without what could disguise it: control
/// characters, those that change direction, and invisible ones.
fn shown(text: &[u8]) -> String {
    use icu_properties::props::{BinaryProperty as _, DefaultIgnorableCodePoint};
    let text = String::from_utf8_lossy(text);
    let kept: String = text
        .chars()
        .map(|c| {
            if c.is_control() || c.is_whitespace() {
                ' '
            } else {
                c
            }
        })
        .filter(|c| !DefaultIgnorableCodePoint::for_char(*c))
        .collect();
    let words: Vec<&str> = kept.split_whitespace().collect();
    words.join(" ").chars().take(MAX_TEXT).collect()
}

/// Why `host`'s addresses can't be had, or aren't its own.
pub(crate) fn of_host(host: &str) -> Vec<Reason> {
    reasons(host, host, &[RecordType::A, RecordType::AAAA])
}

/// Why `host`:`port`'s TLSA records can't be had.
pub(crate) fn of_tlsa(host: &str, port: u16) -> Vec<Reason> {
    let name = format!("_{port}._tcp.{}", host.trim_end_matches('.'));
    reasons(host, &name, &[RecordType::TLSA])
}

/// Why `domain`'s MX records can't be had.
pub(crate) fn of_mx(domain: &str) -> Vec<Reason> {
    reasons(domain, domain, &[RecordType::MX])
}

/// What the resolver says of `name`'s records of `kinds`, which belong to
/// `host`. Empty where it says nothing, or `host` isn't looked up here.
/// Blocks.
fn reasons(host: &str, name: &str, kinds: &[RecordType]) -> Vec<Reason> {
    if !asked_about(host) {
        return Vec::new();
    }
    super::config()
        .map(|(config, options)| ask(config, options, name, kinds))
        .unwrap_or_default()
}

fn ask(
    config: ResolverConfig,
    mut options: ResolverOpts,
    name: &str,
    kinds: &[RecordType],
) -> Vec<Reason> {
    let Some(runtime) = crate::sync::shared_runtime() else {
        return Vec::new();
    };
    options.timeout = super::QUERY_TIMEOUT;
    options.attempts = 1;
    // §2: only a query with EDNS is answered with it.
    options.edns0 = true;
    options.validate = false;
    options.cache_size = 0;
    let listening = Listening::default();
    let heard = listening.heard.clone();
    let resolver = {
        let _entered = runtime.enter();
        let mut builder = Resolver::builder_with_config(config, listening);
        *builder.options_mut() = options;
        builder.build()
    };
    let Ok(resolver) = resolver else {
        return Vec::new();
    };
    let name = format!("{}.", name.trim_end_matches('.'));
    let kinds = kinds.to_vec();
    let (done, wait) = std::sync::mpsc::channel();
    runtime.spawn(async move {
        let asked = kinds
            .into_iter()
            .map(|kind| resolver.lookup(name.as_str(), kind));
        futures::future::join_all(asked).await;
        let _ = done.send(());
    });
    let _ = wait.recv_timeout(super::LOOKUP_TIMEOUT);
    std::mem::take(&mut *heard.lock().unwrap_or_else(|e| e.into_inner()))
}

type Heard = Arc<Mutex<Vec<Reason>>>;

fn note(heard: &Heard, response: &DnsResponse) {
    let Some(edns) = &response.edns else { return };
    // §3: there may be several.
    for option in edns.options().get_all(EdnsCode::Unknown(EDE)) {
        let EdnsOption::Unknown(_, data) = option else {
            continue;
        };
        let Some(reason) = Reason::read(data) else {
            continue;
        };
        let mut heard = heard.lock().unwrap_or_else(|e| e.into_inner());
        if heard.len() < MAX_REASONS && !heard.contains(&reason) {
            heard.push(reason);
        }
    }
}

/// hickory's own connections, each response's reasons noted.
#[derive(Clone, Default)]
struct Listening {
    connections: TokioRuntimeProvider,
    heard: Heard,
}

#[derive(Clone)]
struct ListeningConnection {
    connection: DnsExchange<TokioRuntimeProvider>,
    heard: Heard,
}

impl ConnectionProvider for Listening {
    type Conn = ListeningConnection;
    type FutureConn = Pin<Box<dyn Future<Output = Result<Self::Conn, NetError>> + Send>>;
    type RuntimeProvider = TokioRuntimeProvider;

    fn new_connection(
        &self,
        ip: IpAddr,
        config: &ConnectionConfig,
        cx: &PoolContext,
    ) -> Result<Self::FutureConn, NetError> {
        let connecting = self.connections.new_connection(ip, config, cx)?;
        let heard = self.heard.clone();
        Ok(Box::pin(async move {
            Ok(ListeningConnection {
                connection: connecting.await?,
                heard,
            })
        }))
    }

    fn runtime_provider(&self) -> &Self::RuntimeProvider {
        self.connections.runtime_provider()
    }
}

impl DnsHandle for ListeningConnection {
    type Response = Pin<Box<dyn Stream<Item = Result<DnsResponse, NetError>> + Send>>;
    type Runtime = TokioRuntimeProvider;

    fn send(&self, request: DnsRequest) -> Self::Response {
        let heard = self.heard.clone();
        Box::pin(self.connection.send(request).inspect(move |response| {
            if let Ok(response) = response {
                note(&heard, response);
            }
        }))
    }
}

#[cfg(test)]
#[path = "dns_ede_tests.rs"]
mod tests;
