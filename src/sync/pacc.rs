//! A domain's own configuration for mail apps (PACC,
//! draft-ietf-mailmaint-pacc): JSON at
//! `https://ua-auto-config.<domain>/.well-known/user-agent-configuration.json`,
//! over TLS 1.3, whose SHA-256 the domain publishes at
//! `_ua-auto-config.<domain>` (TXT).
//!
//! Only sign-ins Picacho makes as the draft asks are taken from it: JMAP,
//! whose session says who signed in, and IMAP or POP3 with a password.
//! A domain whose IMAP takes OAuth alone is left to the other sources: the
//! draft's username endpoint and its OAuth profile aren't implemented.
//! Neither are its calendar and contacts servers read here, nor its logo
//! fetched (§7.9).
use super::discover::Settings;
use crate::manage::model::Provider;
use anyhow::{Context as _, Result, bail, ensure};
use base64::Engine as _;
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use std::{io::Read as _, sync::Arc, time::Duration};

const TIMEOUT: Duration = Duration::from_secs(5);
const MOST_BYTES: u64 = 256 * 1024;
/// §7.5: no more than five redirects.
const MOST_REDIRECTS: usize = 5;

/// What a configuration offers that Picacho can use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Offer {
    /// The JMAP session's host.
    jmap: Option<String>,
    imap: Option<String>,
    pop3: Option<String>,
    submit: Option<String>,
    /// Passwords are taken, or nothing is said of it.
    password: bool,
}

/// The servers `domain`'s configuration names. `jmap` finds the JMAP server
/// at a host, which the configuration names by its session's address.
pub(super) fn settings(domain: &str, jmap: impl Fn(&str) -> Option<Settings>) -> Option<Settings> {
    let url = format!("https://ua-auto-config.{domain}/.well-known/user-agent-configuration.json");
    let body = fetch(&url).ok()?;
    // §5.2.2: DNS that can't be asked says nothing against it, and TLS has
    // vouched for the host; records that don't match do.
    if let Some(Ok(records)) = super::auth::txt_many(&[format!("_ua-auto-config.{domain}")]).pop()
        && !matches(&body, &records)
    {
        return None;
    }
    choose(offer(&body).ok()?, jmap)
}

fn fetch(url: &str) -> Result<Vec<u8>> {
    let parsed = url::Url::parse(url)?;
    ensure!(
        !super::public_net::reaches_inside(&parsed),
        t!("sync-public-net-the-address-leads-to-a-local")
    );
    let response = super::trust::http_client_public(super::trust::tls13_connector()?)
        .timeout(TIMEOUT)
        .https_only(true)
        .dns_resolver(Arc::new(super::public_net::PublicOnly))
        .redirect(super::public_net::public_redirects(MOST_REDIRECTS))
        .referer(false)
        .user_agent(super::PUBLIC_USER_AGENT)
        .build()?
        .get(parsed)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()?;
    ensure!(response.status() == reqwest::StatusCode::OK, "no document");
    let json = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|kind| {
            kind.split(';')
                .next()
                .is_some_and(|k| k.trim().eq_ignore_ascii_case("application/json"))
        });
    ensure!(json, "not JSON");
    let mut body = Vec::new();
    response.take(MOST_BYTES + 1).read_to_end(&mut body)?;
    ensure!(body.len() as u64 <= MOST_BYTES, "too long");
    Ok(body)
}

/// Whether one of `records` has `body`'s digest (§5.2.2.1).
fn matches(body: &[u8], records: &[String]) -> bool {
    let digest = Sha256::digest(body);
    records
        .iter()
        .filter_map(|record| digest_of(record))
        .any(|published| published == digest.as_slice())
}

/// The digest a record publishes, where it's one of these (§5.2.2.2); its
/// tags and their values are case-sensitive.
fn digest_of(record: &str) -> Option<Vec<u8>> {
    const SPACE: [char; 2] = [' ', '\t'];
    let (mut version, mut algorithm, mut digest) = (None, None, None);
    let record = record.trim_end_matches(SPACE);
    for tag in record.strip_suffix(';').unwrap_or(record).split(';') {
        let (name, value) = tag.split_once('=')?;
        let value = value.trim_matches(SPACE);
        let slot = match name.trim_matches(SPACE) {
            "v" => &mut version,
            "a" => &mut algorithm,
            "d" => &mut digest,
            _ => continue,
        };
        *slot = Some(value);
    }
    if version? != "UAAC1" || algorithm? != "sha256" {
        return None;
    }
    base64::engine::general_purpose::STANDARD
        .decode(digest?)
        .ok()
}

/// What the document says, where it follows the schema (Appendix A): one
/// that doesn't is ignored whole (§5.3).
fn offer(body: &[u8]) -> Result<Offer> {
    let document: Value = serde_json::from_slice(body)?;
    let name = &document["info"]["provider"]["name"];
    ensure!(name.as_str().is_some_and(|n| !n.is_empty()), "no name");
    let protocols = document["protocols"].as_object().context("no protocols")?;
    let host = |name: &str| -> Result<Option<String>> {
        let Some(server) = protocols.get(name) else {
            return Ok(None);
        };
        let host = server["host"].as_str().context("no host")?;
        let host = idna::domain_to_ascii(host)?;
        ensure!(super::mta_sts::is_domain(&host), "not a host");
        Ok(Some(host))
    };
    let web = |name: &str| -> Result<Option<url::Url>> {
        let Some(server) = protocols.get(name) else {
            return Ok(None);
        };
        let url = url::Url::parse(server["url"].as_str().context("no url")?)?;
        ensure!(
            url.scheme() == "https"
                && url.port().is_none()
                && url.username().is_empty()
                && url.domain().is_some_and(super::mta_sts::is_domain),
            "not a server's address"
        );
        Ok(Some(url))
    };
    host("managesieve")?;
    for name in ["caldav", "carddav", "webdav"] {
        web(name)?;
    }
    let password = match document.get("authentication") {
        None => true,
        Some(authentication) => {
            if let Some(oauth) = authentication.get("oauth-public") {
                for key in ["issuer", "usernameEndpoint"] {
                    url::Url::parse(oauth[key].as_str().context("no address")?)?;
                }
            }
            match authentication["password"] {
                Value::Bool(password) => password,
                _ => bail!("nothing said of passwords"),
            }
        }
    };
    Ok(Offer {
        jmap: web("jmap")?.and_then(|url| url.domain().map(str::to_owned)),
        imap: host("imap")?,
        pop3: host("pop3")?,
        submit: host("submit")?,
        password,
    })
}

fn choose(offer: Offer, jmap: impl Fn(&str) -> Option<Settings>) -> Option<Settings> {
    if let Some(found) = offer.jmap.as_deref().and_then(jmap) {
        return Some(found);
    }
    let (provider, incoming_host, incoming_port) = match (offer.imap, offer.pop3) {
        _ if !offer.password => return None,
        (Some(host), _) => (Provider::Imap, host, 993),
        (None, Some(host)) => (Provider::Pop3, host, 995),
        (None, None) => return None,
    };
    // TLS from the start, at the usual ports (§5.4.3), and the address as
    // the user name (§5.6).
    Some(Settings {
        provider,
        incoming_host,
        incoming_port,
        smtp_host: offer.submit?,
        smtp_port: 465,
        smtp_tls: Some(true),
        ..Settings::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// §4.1's example.
    const EXAMPLE: &str = r#"{
  "protocols": {
    "jmap": { "url": "https://jmap.example.com/session" },
    "imap": { "host": "imap.example.com" },
    "pop3": { "host": "pop3.example.com" },
    "submit": { "host": "smtp.example.com" },
    "caldav": { "url": "https://sync.example.com/.well-known/caldav" },
    "carddav": { "url": "https://sync.example.com/.well-known/carddav" }
  },
  "authentication": {
    "oauth-public": {
      "issuer": "https://auth.example.com",
      "usernameEndpoint": "https://auth.example.com/username"
    },
    "password": true
  },
  "info": {
    "provider": { "name": "Example Provider Name", "shortName": "Example" }
  }
}"#;

    fn found(document: &str, jmap: bool) -> Option<Settings> {
        choose(offer(document.as_bytes()).ok()?, |host| {
            assert_eq!(host, "jmap.example.com");
            jmap.then(|| Settings {
                provider: Provider::Jmap,
                incoming_host: host.into(),
                ..Settings::default()
            })
        })
    }

    #[test]
    fn a_configuration_names_the_servers() {
        assert_eq!(found(EXAMPLE, true).unwrap().provider, Provider::Jmap);
        let imap = Settings {
            provider: Provider::Imap,
            incoming_host: "imap.example.com".into(),
            incoming_port: 993,
            smtp_host: "smtp.example.com".into(),
            smtp_port: 465,
            smtp_tls: Some(true),
            ..Settings::default()
        };
        assert_eq!(found(EXAMPLE, false), Some(imap.clone()));
        let pop = found(&EXAMPLE.replace("\"imap\"", "\"future\""), false).unwrap();
        assert_eq!((pop.provider, pop.incoming_port), (Provider::Pop3, 995));
        // Either form of an international name.
        let german = found(
            &EXAMPLE.replace("imap.example.com", "imap.bücher.example"),
            false,
        );
        assert_eq!(german.unwrap().incoming_host, "imap.xn--bcher-kva.example");
        // No password, or no way to send.
        assert_eq!(found(&EXAMPLE.replace("true", "false"), false), None);
        assert_eq!(
            found(&EXAMPLE.replace("\"submit\"", "\"smtp\""), false),
            None
        );
    }

    /// §5.3: nothing of a document that breaks the schema is used.
    #[test]
    fn a_document_that_breaks_the_schema_is_ignored() {
        for (from, to) in [
            ("\"name\"", "\"title\""),
            ("\"protocols\"", "\"services\""),
            ("\"password\": true", "\"password\": \"yes\""),
            ("\"host\": \"pop3.example.com\"", "\"host\": 7"),
            ("pop3.example.com", "pop3.example.com/x"),
            ("https://jmap", "http://jmap"),
            ("jmap.example.com/", "jmap.example.com:8443/"),
            ("\"usernameEndpoint\"", "\"other\""),
            ("{\n  \"protocols\"", "[\n  \"protocols\""),
        ] {
            let document = EXAMPLE.replacen(from, to, 1);
            assert_ne!(document, EXAMPLE);
            assert!(offer(document.as_bytes()).is_err(), "{from} → {to}");
        }
    }

    #[test]
    fn its_digest_is_the_one_in_dns() {
        let body = b"{}";
        let digest = base64::engine::general_purpose::STANDARD.encode(Sha256::digest(body));
        for good in [
            format!("v=UAAC1; a=sha256; d={digest}"),
            format!("d = {digest};x=1 ;a= sha256;\tv=UAAC1;"),
        ] {
            assert!(
                matches(body, &["v=spf1 -all".into(), good.clone()]),
                "{good}"
            );
            assert!(!matches(b"{ }", &[good]));
        }
        for bad in [
            format!("v=uaac1; a=sha256; d={digest}"),
            format!("v=UAAC1; a=SHA256; d={digest}"),
            format!("V=UAAC1; a=sha256; d={digest}"),
            format!("v=UAAC1; d={digest}"),
            "v=UAAC1; a=sha256; d=%".into(),
        ] {
            assert!(!matches(body, std::slice::from_ref(&bad)), "{bad}");
        }
        // Nothing published: not validated (§5.2.2.1 step 5).
        assert!(!matches(body, &[]));
    }
}
