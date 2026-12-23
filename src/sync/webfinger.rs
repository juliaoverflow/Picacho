//! Asks an address's own domain which OpenID Connect issuer signs its
//! people in: a WebFinger query (RFC 7033) for the issuer relation of
//! OpenID Connect Discovery 1.0 §2.
//!
//! The answer is a suggestion for account setup and nothing more. It is
//! shown, and used only when the person chooses it; signing in then reads
//! the issuer's own metadata with the checks any issuer gets
//! (`oauth::sso_metadata`).
use anyhow::{Context as _, Result, ensure};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use std::sync::Arc;
use std::time::Duration;

const ISSUER: &str = "http://openid.net/specs/connect/1.0/issuer";
const TIMEOUT: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
/// The most an answer may be: a few links and properties.
const MAX_ANSWER: u64 = 64 * 1024;
/// Requests made, the redirects §7 has a domain hand its queries to a hosted
/// service with included.
const MAX_REQUESTS: usize = 3;
/// The longest issuer taken.
const MAX_ISSUER: usize = 512;

/// RFC 3986 §2.3's unreserved characters stay; anything else is encoded.
const RESERVED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'.')
    .remove(b'-')
    .remove(b'_')
    .remove(b'~');

fn encoded(text: &str) -> String {
    utf8_percent_encode(text, RESERVED).to_string()
}

/// The issuer `email`'s domain names for it, if it names a sound one.
/// Blocks, for `TIMEOUT` at most.
pub(crate) fn issuer(email: &str) -> Option<String> {
    let domain = super::discover::domain(email)?;
    ask(&format!("https://{domain}"), email).ok()?
}

/// The query (§4.1), at `origin`: about `email` as an acct URI (RFC 7565),
/// whose own encoding is encoded again as a parameter.
fn query(origin: &str, email: &str) -> Option<String> {
    let (local, _) = email.trim().rsplit_once('@')?;
    let account = format!(
        "acct:{}@{}",
        encoded(local),
        super::discover::domain(email)?
    );
    Some(format!(
        "{origin}/.well-known/webfinger?resource={}&rel={}",
        encoded(&account),
        encoded(ISSUER)
    ))
}

fn ask(origin: &str, email: &str) -> Result<Option<String>> {
    let url = url::Url::parse(&query(origin, email).context("not an address")?)?;
    ensure!(
        !super::public_net::reaches_inside(&url),
        t!("sync-public-net-the-address-leads-to-a-local")
    );
    let response = super::trust::http_client_public(super::trust::connector()?)
        .timeout(TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .https_only(!cfg!(test))
        .dns_resolver(Arc::new(super::public_net::PublicOnly))
        .redirect(super::public_net::public_redirects(MAX_REQUESTS))
        // It would name the address to whoever the domain redirects to.
        .referer(false)
        .user_agent(super::PUBLIC_USER_AGENT)
        .build()?
        .get(url)
        .header(reqwest::header::ACCEPT, "application/jrd+json")
        .send()?;
    if response.status() != reqwest::StatusCode::OK {
        return Ok(None);
    }
    let text = super::public_net::bounded_text(response, MAX_ANSWER)?;
    Ok(read(&serde_json::from_str(&text)?, email))
}

/// The issuer in `answer` (a JRD, §4.4), if it is about `email`. The first
/// sound one: links come in the order the domain prefers them (§4.4.4).
fn read(answer: &serde_json::Value, email: &str) -> Option<String> {
    let texts = |key: &str| answer[key].as_array().into_iter().flatten();
    // §4.4.1 lets the subject be another name for the same account, given
    // as an alias or not. An answer that doesn't name the address at all
    // may be about anyone (a file served whatever is asked).
    let about = std::iter::once(&answer["subject"])
        .chain(texts("aliases"))
        .filter_map(|name| name.as_str())
        .any(|name| names(name, email));
    if !about {
        return None;
    }
    texts("links")
        .filter(|link| link["rel"].as_str() == Some(ISSUER))
        .filter_map(|link| link["href"].as_str())
        .find(|href| sound(href))
        .map(|href| href.trim_end_matches('/').to_owned())
}

/// Whether the URI `name` is `email`'s, as an account or a mailbox.
fn names(name: &str, email: &str) -> bool {
    let Some((scheme, address)) = name.split_once(':') else {
        return false;
    };
    let (Ok(address), Some((local, _))) = (
        percent_decode_str(address).decode_utf8(),
        email.trim().rsplit_once('@'),
    ) else {
        return false;
    };
    matches!(scheme.to_ascii_lowercase().as_str(), "acct" | "mailto")
        && address
            .rsplit_once('@')
            .is_some_and(|(l, _)| l.eq_ignore_ascii_case(local))
        && super::discover::domain(&address) == super::discover::domain(email)
}

/// OpenID Connect Discovery §3: an issuer is an https URL without query or
/// fragment. Written as its parser reads it, so that the server shown is
/// the one asked (`https://a.example\@b.example` is a.example's). Not one with a user name, which could pass for its host when
/// shown, nor one that isn't a server on the internet by its name.
fn sound(issuer: &str) -> bool {
    let Ok(url) = url::Url::parse(issuer) else {
        return false;
    };
    let named = url.domain().is_some_and(super::mta_sts::is_domain);
    issuer.len() <= MAX_ISSUER
        && issuer.bytes().all(|b| b.is_ascii_graphic())
        && url.scheme() == "https"
        && named
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && url.as_str().trim_end_matches('/') == issuer.trim_end_matches('/')
        && !super::public_net::names_local_address(&url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::oauth::test_server::{Reply, json, serve};
    use serde_json::json;
    use std::prelude::v1::test;

    const ANA: &str = "ana@example.com";

    fn answer(subject: &str, href: &str) -> serde_json::Value {
        json!({"subject": subject, "links": [{"rel": ISSUER, "href": href}]})
    }

    /// RFC 7033 §3.1's query, and §4.1's encoding.
    #[test]
    fn queries_are_encoded_as_the_rfc_shows() {
        let query = |email| query("https://example.com", email).unwrap();
        assert_eq!(
            query("carol@example.com"),
            "https://example.com/.well-known/webfinger?resource=acct%3Acarol%40example.com&rel=http%3A%2F%2Fopenid.net%2Fspecs%2Fconnect%2F1.0%2Fissuer"
        );
        // Encoded for the acct URI, then for the query.
        assert!(
            query("a+b&c=d@Bücher.example")
                .contains("resource=acct%3Aa%252Bb%2526c%253Dd%40xn--bcher-kva.example&rel=")
        );
        assert_eq!(super::query("https://example.com", "nobody"), None);
    }

    /// RFC 7033 §3.1's answer, and links that aren't it.
    #[test]
    fn the_first_sound_issuer_is_taken() {
        let found = json!({
            "subject": "acct:ana@example.com",
            "properties": {"http://example.com/ns/role": null},
            "links": [
                {"rel": "http://webfinger.example/rel/avatar", "href": "https://example.com/a.png"},
                {"rel": ISSUER},
                {"rel": ISSUER, "href": "http://plain.example.com"},
                {"rel": ISSUER, "href": "https://openid.example.com/realms/staff/"},
                {"rel": ISSUER, "href": "https://second.example.com"},
            ],
        });
        assert_eq!(
            read(&found, ANA).as_deref(),
            Some("https://openid.example.com/realms/staff")
        );
        for empty in [
            json!({"subject": "acct:ana@example.com"}),
            json!({"subject": "acct:ana@example.com", "links": []}),
            json!({"subject": "acct:ana@example.com", "links": "none"}),
            json!([]),
            json!(null),
        ] {
            assert_eq!(read(&empty, ANA), None);
        }
    }

    #[test]
    fn the_answer_must_be_about_the_address() {
        let issuer = "https://openid.example.com";
        let about = |subject: &str, email: &str| read(&answer(subject, issuer), email).is_some();
        for same in [
            "acct:ana@example.com",
            "acct:Ana@EXAMPLE.com",
            "ACCT:%61na@example.com",
            "mailto:ana@example.com",
        ] {
            assert!(about(same, ANA), "{same}");
        }
        for other in [
            "",
            "ana@example.com",
            "acct:bo@example.com",
            "acct:ana@example.net",
            "acct:ana@example.com.evil.example",
            "https://example.com/ana@example.com",
        ] {
            assert!(!about(other, ANA), "{other}");
        }
        assert!(about(
            "acct:a%2Bb@xn--bcher-kva.example",
            "a+b@bücher.example"
        ));
        let mut alias = answer("https://example.com/people/7", issuer);
        assert_eq!(read(&alias, ANA), None);
        alias["aliases"] = json!([7, "acct:ana@example.com"]);
        assert!(read(&alias, ANA).is_some());
    }

    #[test]
    fn issuers_are_https_urls_of_public_servers() {
        assert!(sound("https://login.example.com"));
        assert!(sound("https://login.example.com:8443/tenant/v2.0"));
        for bad in [
            "http://login.example.com",
            "https://login.example.com?tenant=1",
            "https://login.example.com/#x",
            "https://accounts.google.com@evil.example",
            "https://a:b@login.example.com",
            "https://evil.example\\@accounts.google.com",
            "https://login.example.com\\realms",
            "https://localhost",
            "https://intranet",
            "https://127.0.0.1",
            "https://[::1]/",
            "https://login.example.com/a b",
            "https://login.example.com/\u{202e}",
            "javascript:alert(1)",
            "/login",
            "",
        ] {
            assert!(!sound(bad), "{bad}");
        }
        assert!(!sound(&format!("https://a.example/{}", "x".repeat(600))));
    }

    fn redirect(to: String) -> Reply {
        Reply {
            status: 307,
            headers: vec![("Location", to)],
            body: String::new(),
        }
    }

    /// §4.2, §7: asked once with GET, following a hosted service's redirect.
    #[test]
    fn a_domain_is_asked() {
        let good = answer("acct:ana@example.com", "https://openid.example.com");
        let (hosted, there) = serve(1, move |_| json(200, good.clone()));
        let (origin, here) = serve(1, move |_| redirect(format!("{hosted}/example.com/wf")));
        assert_eq!(
            ask(&origin, ANA).unwrap().as_deref(),
            Some("https://openid.example.com")
        );
        let asked = here.join().unwrap();
        assert_eq!(asked[0].method, "GET");
        assert!(
            asked[0]
                .path
                .starts_with("/.well-known/webfinger?resource=acct%3Aana%40")
        );
        assert_eq!(asked[0].header("accept"), Some("application/jrd+json"));
        let there = there.join().unwrap();
        assert_eq!(there[0].path, "/example.com/wf");
        // Whoever it leads to isn't told the address by the way.
        assert_eq!(there[0].header("referer"), None);
    }

    /// Anything else than an answer is none, and ends.
    #[test]
    fn failures_find_nothing() {
        let good = || answer("acct:ana@example.com", "https://openid.example.com");
        let (origin, _) = serve(1, move |_| json(404, good()));
        assert_eq!(ask(&origin, ANA).unwrap(), None);
        let (origin, _) = serve(1, |_| Reply {
            status: 200,
            headers: Vec::new(),
            body: "<html>".into(),
        });
        assert!(ask(&origin, ANA).is_err());
        let mut long = good();
        long["properties"] = json!({"a": "x".repeat(MAX_ANSWER as usize)});
        let (origin, _) = serve(1, move |_| json(200, long.clone()));
        assert!(ask(&origin, ANA).is_err());
        let (origin, asked) = serve(MAX_REQUESTS, |r| redirect(r.path.clone()));
        assert_eq!(ask(&origin, ANA).unwrap(), None);
        assert_eq!(asked.join().unwrap().len(), MAX_REQUESTS);
    }

    /// GitLab answers for any name, so for one that is nobody's; and
    /// example.com has no answer. Run by hand: it asks the internet.
    #[test]
    #[ignore = "asks gitlab.com and example.com"]
    fn a_real_domain_answers() {
        let nobody = "picacho-nobody-7f3a@gitlab.com";
        assert_eq!(issuer(nobody).as_deref(), Some("https://gitlab.com"));
        assert_eq!(issuer("nobody@example.com"), None);
    }
}
