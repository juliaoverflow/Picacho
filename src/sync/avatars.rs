//! Pictures people put up for their address: Gravatar's, and
//! Libravatar's (the address's domain's own server where it names one,
//! `_avatars-sec._tcp` SRV, else libravatar.org's). Only the SHA-256 of
//! the address leaves this computer, but the services learn whose
//! pictures are asked for, and a domain's own server when.
use anyhow::Result;
use std::sync::Arc;
use std::time::Duration;

/// The largest picture read.
const MAX_BYTES: u64 = 2 * 1024 * 1024;
/// The side asked for.
const SIZE: u32 = 160;
const TIMEOUT: Duration = Duration::from_secs(8);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const LIBRAVATAR: &str = "seccdn.libravatar.org";

fn hash(email: &str) -> String {
    use sha2::Digest;
    let hash = sha2::Sha256::digest(email.trim().to_lowercase().as_bytes());
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// The client for these services; a domain's own Libravatar server is a
/// stranger's choice, so only servers on the internet, and no redirects.
fn client(tls: native_tls::TlsConnector) -> Result<reqwest::blocking::Client> {
    static CLIENT: crate::sync::proxy::KeptClients = crate::sync::proxy::KeptClients::new();
    crate::sync::proxy::kept_client(&CLIENT, || {
        Ok(crate::sync::trust::http_client_public(tls)
            .timeout(TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            .https_only(!cfg!(test))
            .dns_resolver(Arc::new(crate::sync::public_net::PublicOnly))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
            .build()?)
    })
}

/// The picture at `url`: `None` for 404 (`d=404` asks for that rather
/// than a stand-in).
fn picture(url: &str, tls: native_tls::TlsConnector) -> Result<Option<Vec<u8>>> {
    use std::io::Read as _;
    let url = url::Url::parse(url)?;
    anyhow::ensure!(
        !crate::sync::public_net::reaches_inside(&url),
        t!("sync-public-net-the-address-leads-to-a-local")
    );
    let response = client(tls)?.get(url).send()?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    response
        .error_for_status()?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    anyhow::ensure!(
        bytes.len() as u64 <= MAX_BYTES,
        t!("sync-public-net-the-servers-answer-is-too-large")
    );
    Ok((!bytes.is_empty()).then_some(bytes))
}

pub fn gravatar(email: &str, tls: native_tls::TlsConnector) -> Result<Option<Vec<u8>>> {
    picture(
        &format!("https://gravatar.com/avatar/{}?s={SIZE}&d=404", hash(email)),
        tls,
    )
}

pub fn libravatar(email: &str, tls: native_tls::TlsConnector) -> Result<Option<Vec<u8>>> {
    let domain = email.rsplit_once('@').map_or("", |(_, d)| d).to_lowercase();
    let host = own_server(&domain).unwrap_or_else(|| LIBRAVATAR.to_owned());
    picture(
        &format!("https://{host}/avatar/{}?s={SIZE}&d=404", hash(email)),
        tls,
    )
}

/// The domain's own Libravatar server (`host` or `host:port`), where its
/// SRV record names one within the domain's organization: one elsewhere
/// would be anyone's.
fn own_server(domain: &str) -> Option<String> {
    let found = crate::sync::auth::srv(&format!("_avatars-sec._tcp.{domain}")).ok()?;
    let (target, port) = found.into_iter().next()?;
    within(&target, domain).then(|| {
        let target = target.trim_end_matches('.').to_lowercase();
        if port == 443 {
            target
        } else {
            format!("{target}:{port}")
        }
    })
}

/// Whether `host` is of `domain`'s organization (its registrable domain).
fn within(host: &str, domain: &str) -> bool {
    let host = host.trim_end_matches('.').to_lowercase();
    !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
        && psl::domain_str(&host).is_some_and(|h| psl::domain_str(domain) == Some(h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_addresss_hash_is_sent() {
        assert_eq!(
            hash(" Bo@Example.org "),
            hash("bo@example.org"),
            "trimmed and lowercased"
        );
        assert_eq!(hash("bo@example.org").len(), 64);
    }

    #[test]
    fn a_domains_own_server_is_within_its_organization() {
        assert!(within("avatars.example.org.", "example.org"));
        assert!(within("example.org", "mail.example.org"));
        assert!(!within("avatars.evil.example", "example.org"));
        assert!(!within("a/b.example.org", "example.org"));
        assert!(!within("", "example.org"));
    }
}
