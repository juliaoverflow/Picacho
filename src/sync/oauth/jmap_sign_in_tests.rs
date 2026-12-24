//! Signing in to a JMAP server at the identity provider its protected
//! resource metadata names (RFC 9728), against loopback servers.
use super::super::test_server::{Reply, Request, json, serve};
use super::*;
use std::collections::HashMap;
use std::prelude::v1::test;

fn session(origin: &str) -> url::Url {
    url::Url::parse(&format!("{origin}/.well-known/jmap")).unwrap()
}

/// A refusal as Picacho Server's: Basic first, the Bearer challenge in a
/// field line of its own.
fn unauthorized(metadata: &str) -> Reply {
    Reply {
        status: 401,
        headers: vec![
            ("WWW-Authenticate", r#"Basic realm="Mail""#.into()),
            (
                "WWW-Authenticate",
                format!(r#"Bearer resource_metadata="{metadata}""#),
            ),
        ],
        body: "{}".into(),
    }
}

/// The JMAP server at `o`, and its identity provider at `o/idp`.
fn respond(o: &str, r: &Request) -> Reply {
    match r.path.as_str() {
        "/.well-known/jmap" => unauthorized(&format!("{o}/.well-known/oauth-protected-resource")),
        "/.well-known/oauth-protected-resource" => json(
            200,
            serde_json::json!({
                "resource": o,
                "authorization_servers": [format!("{o}/idp")],
                "scopes_supported": ["mail.read", "mail.send"],
                "bearer_methods_supported": ["header"],
            }),
        ),
        "/idp/.well-known/openid-configuration" => json(200, provider(o)),
        "/idp/register" => json(201, serde_json::json!({ "client_id": "registered" })),
        "/idp/token" => json(
            200,
            serde_json::json!({ "access_token": "at", "refresh_token": "rt", "token_type": "Bearer" }),
        ),
        "/idp/revoke" => json(200, serde_json::json!({})),
        _ => json(404, serde_json::json!({})),
    }
}

fn provider(o: &str) -> serde_json::Value {
    serde_json::json!({
        "issuer": format!("{o}/idp"),
        "authorization_endpoint": format!("{o}/idp/authorize"),
        "token_endpoint": format!("{o}/idp/token"),
        "registration_endpoint": format!("{o}/idp/register"),
        "revocation_endpoint": format!("{o}/idp/revoke"),
        "scopes_supported": ["openid", "offline_access", "profile", "mail.read", "mail.admin"],
        "authorization_response_iss_parameter_supported": true,
    })
}

/// `serve`, with `respond` told the server's own origin.
fn serve_at(
    count: usize,
    respond: impl Fn(&str, &Request) -> Reply + Send + 'static,
) -> (String, crate::sys::thread::JoinHandle<Vec<Request>>) {
    let origin: Arc<Mutex<String>> = Arc::default();
    let named = origin.clone();
    let (base, server) = serve(count, move |r| {
        let o = named.lock().unwrap().clone();
        respond(&o, r)
    });
    *origin.lock().unwrap() = base.clone();
    (base, server)
}

fn paths(seen: &[Request]) -> Vec<&str> {
    seen.iter().map(|r| r.path.as_str()).collect()
}

/// What the browser was opened with.
static OPENED_WITH: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// Plays the person, and the provider's answer with `iss` as given.
fn answer(url: &url::Url, iss: Option<&str>) {
    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let mut back = url::Url::parse(&query["redirect_uri"]).unwrap();
    back.query_pairs_mut()
        .append_pair("state", &query["state"])
        .append_pair("code", "c1");
    if let Some(iss) = iss {
        back.query_pairs_mut().append_pair("iss", iss);
    }
    *OPENED_WITH.lock().unwrap() = Some(query);
    let _ = reqwest::blocking::get(back.as_str());
}
fn allow(url: url::Url) {
    let issuer = url.as_str().split("/authorize").next().unwrap().to_owned();
    answer(&url, Some(&issuer));
}
fn allow_as_another(url: url::Url) {
    answer(&url, Some("https://login.example.net"));
}
fn allow_unnamed(url: url::Url) {
    answer(&url, None);
}

fn sign_in(
    account: &Account,
    found: JmapSignIn,
    browser: fn(url::Url),
) -> (Result<Grant>, HashMap<String, String>) {
    let _turn = dav::BROWSER_TURN.lock().unwrap_or_else(|e| e.into_inner());
    *TEST_BROWSER.lock().unwrap() = Some(browser);
    let grant = authorize_jmap_at(account, found, Arc::new(AtomicBool::new(false)));
    *TEST_BROWSER.lock().unwrap() = None;
    let opened = OPENED_WITH.lock().unwrap().take();
    (grant, opened.unwrap())
}

fn account() -> Account {
    let mut a = Account::new(Provider::Jmap);
    a.oauth = true;
    a.email = "ana@example.com".into();
    a.incoming_host = "mail.example.com".into();
    a
}

/// From the server's 401 to signing out: the provider is asked for tokens
/// for this server, and once signed in, renewals and revocation go to that
/// provider without the server being asked again.
#[test]
fn a_jmap_server_is_signed_in_to_at_the_provider_it_names() {
    let (base, server) = serve_at(7, respond);
    let found = named_by(&session(&base)).unwrap();
    let mut account = account();
    let (grant, opened) = sign_in(&account, found, allow);
    assert_eq!(opened["resource"], base);
    assert_eq!(opened["scope"], "mail.read mail.send openid offline_access");
    assert_eq!(opened["client_id"], "registered");
    assert_eq!(opened["code_challenge_method"], "S256");
    let grant = grant.unwrap();
    account.client_id = grant.client_id.clone();
    let (mut secret, _) = redeem(&account, &grant).unwrap();
    assert_eq!(secret.oauth_issuer, format!("{base}/idp"));
    assert_eq!(secret.oauth_resource, base);

    let kept = serde_json::to_string(&secret).unwrap();
    secret = serde_json::from_str(&kept).unwrap();
    secret.expires_at = 0;
    assert!(refresh(&account, &mut secret).unwrap());
    assert_eq!(secret.oauth_issuer, format!("{base}/idp"));
    let at = revocation_endpoint(&account, &secret).unwrap();
    assert_eq!(at.endpoint, format!("{base}/idp/revoke"));
    revoke(&at, &account.client_id, &secret).unwrap();

    let seen = server.join().unwrap();
    assert_eq!(
        paths(&seen),
        [
            "/.well-known/jmap",
            "/.well-known/oauth-protected-resource",
            "/idp/.well-known/openid-configuration",
            "/idp/register",
            "/idp/token",
            "/idp/token",
            "/idp/revoke",
        ]
    );
    for (request, grant) in seen[4..6]
        .iter()
        .zip(["authorization_code", "refresh_token"])
    {
        let form = request.form();
        assert_eq!(form["grant_type"], grant);
        assert_eq!(form["resource"], base);
    }
}

/// The administrator's client id comes before registering, and a callback
/// from another issuer, or from none where the provider says it names
/// itself (RFC 9207 §2.4), signs nobody in.
#[test]
fn a_given_client_id_is_used_and_a_mixed_up_answer_refused() {
    let (base, server) = serve_at(3, respond);
    let found = named_by(&session(&base)).unwrap();
    server.join().unwrap();
    let mut account = account();
    account.client_id = "given".into();
    let (grant, opened) = sign_in(&account, found.clone(), allow);
    assert_eq!(opened["client_id"], "given");
    assert_eq!(grant.unwrap().client_id, "given");
    for browser in [allow_as_another as fn(url::Url), allow_unnamed] {
        let (grant, _) = sign_in(&account, found.clone(), browser);
        assert!(grant.is_err());
    }
    // One that doesn't say so may leave it out (§2.4).
    let mut silent = found;
    silent.metadata.issuer_in_callback = false;
    assert!(sign_in(&account, silent, allow_unnamed).0.is_ok());
}

/// A server that is its own authorization server signs in as before: it
/// registers Picacho whatever id the account has, isn't asked for a
/// resource, and may leave `iss` out; the tokens name no other issuer.
#[test]
fn a_server_that_signs_in_itself_is_asked_as_before() {
    let (base, server) = serve_at(2, respond);
    let found = JmapSignIn {
        metadata: parse_metadata(&provider(&base)).unwrap(),
        scope: jmap_scopes(&[]),
        resource: String::new(),
    };
    let mut account = account();
    account.client_id = "earlier".into();
    let (grant, opened) = sign_in(&account, found, allow_unnamed);
    assert_eq!(opened["client_id"], "registered");
    assert!(!opened.contains_key("resource"));
    let (secret, _) = redeem(&account, &grant.unwrap()).unwrap();
    assert!(secret.oauth_issuer.is_empty() && secret.oauth_resource.is_empty());
    let seen = server.join().unwrap();
    assert_eq!(paths(&seen), ["/idp/register", "/idp/token"]);
    assert!(!seen[1].form().contains_key("resource"));
}

/// Metadata for another server, or for another part of this one, isn't
/// used (RFC 9728 §3.3), nor a provider whose own document names another
/// issuer (RFC 8414 §3.3).
#[test]
fn metadata_that_names_someone_else_is_refused() {
    for resource in [
        "https://mail.example.net",
        "{o}.example.net",
        "{o}/other",
        "{o}/.well-known/jmap/deeper",
        "{o}?a=b",
        "",
    ] {
        // The session, then the document at each of the three addresses.
        let (base, server) = serve_at(4, move |o, r| match r.path.as_str() {
            "/.well-known/jmap" => respond(o, r),
            _ => json(
                200,
                serde_json::json!({
                    "resource": resource.replace("{o}", o),
                    "authorization_servers": [format!("{o}/idp")],
                }),
            ),
        });
        assert!(named_by(&session(&base)).is_err(), "{resource}");
        server.join().unwrap();
    }
    // The session, the two well-known addresses, and the provider's three.
    let (base, server) = serve_at(6, |o, r| match r.path.as_str() {
        "/.well-known/jmap" => json(401, serde_json::json!({})),
        "/idp/.well-known/openid-configuration" => {
            let mut lookalike = provider(o);
            lookalike["issuer"] = "https://login.example.net".into();
            json(200, lookalike)
        }
        _ => respond(o, r),
    });
    let error = named_by(&session(&base)).unwrap_err();
    assert!(
        format!("{error:#}").contains("login.example.net"),
        "{error:#}"
    );
    server.join().unwrap();
}

/// Neither a challenge nor a redirect takes Picacho to another origin for
/// the server's metadata.
#[test]
fn the_metadata_is_read_from_the_server_itself() {
    let elsewhere = TcpListener::bind("127.0.0.1:0").unwrap();
    elsewhere.set_nonblocking(true).unwrap();
    let away = format!("http://{}", elsewhere.local_addr().unwrap());
    let unvisited = || {
        assert_eq!(
            elsewhere.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    };

    // A challenge naming another host: the well-known address counts.
    let at = format!("{away}/meta");
    let (base, server) = serve_at(4, move |o, r| match r.path.as_str() {
        "/.well-known/jmap" => unauthorized(&at),
        _ => respond(o, r),
    });
    let found = named_by(&session(&base)).unwrap();
    assert_eq!(found.resource, base);
    server.join().unwrap();
    unvisited();

    // The session, or the document, somewhere else.
    for moved in ["/.well-known/jmap", "/.well-known/oauth-protected-resource"] {
        let to = away.clone();
        let count = if moved.ends_with("jmap") { 4 } else { 3 };
        let (base, server) = serve_at(count, move |o, r| {
            if r.path == moved {
                return Reply {
                    status: 302,
                    headers: vec![("Location", format!("{to}{moved}"))],
                    body: String::new(),
                };
            }
            match r.path.as_str() {
                "/.well-known/jmap" => json(401, serde_json::json!({})),
                _ => respond(o, r),
            }
        });
        let found = named_by(&session(&base));
        assert_eq!(found.is_ok(), count == 4, "{moved}");
        server.join().unwrap();
        unvisited();
    }
}

#[test]
fn scopes_are_the_resources_and_those_of_the_sign_in() {
    let list = |s: &str| s.split(' ').map(str::to_owned).collect::<Vec<_>>();
    // Names Picacho doesn't know are all asked for; of the provider's own
    // only those about the sign-in, once.
    assert_eq!(
        scope(
            &list("mail.read offline_access"),
            &list("openid mail.admin offline_access email")
        ),
        "mail.read offline_access openid email"
    );
    // JMAP's own names: only what Picacho uses.
    assert_eq!(
        scope(
            &list("urn:ietf:params:jmap:mail urn:ietf:params:jmap:unknown admin"),
            &list("offline_access urn:ietf:params:jmap:sieve")
        ),
        "urn:ietf:params:jmap:mail offline_access"
    );
    assert_eq!(
        scope(&[], &list("urn:ietf:params:jmap:mail other")),
        "urn:ietf:params:jmap:mail"
    );
}

/// A server that can't be reached, or has neither kind of metadata, still
/// says to use a password.
#[test]
fn a_server_without_metadata_says_to_use_a_password() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut account = account();
    account.incoming_host = "127.0.0.1".into();
    account.incoming_port = listener.local_addr().unwrap().port();
    drop(listener);
    let error = find(&account).unwrap_err().to_string();
    assert!(error.contains("password"), "{error}");
}
