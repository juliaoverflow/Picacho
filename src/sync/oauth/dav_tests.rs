use super::*;
use std::io::{BufRead, BufReader};

type Reply = (u16, String, String);

/// A loopback server answering `count` requests with `respond(method,
/// path, body)`: status, extra headers, body. Returns its origin and what
/// it was asked (`METHOD path body`).
fn server(
    count: usize,
    respond: impl Fn(&str, &str, &str) -> Reply + Send + 'static,
) -> (String, crate::sys::thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let handle = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        for stream in listener.incoming().take(count) {
            let mut stream = stream.unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                if line == "\r\n" || line.is_empty() {
                    break;
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let body = String::from_utf8_lossy(&body).into_owned();
            let mut parts = first.split(' ');
            let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
            let (status, headers, reply) = respond(method, path, &body);
            write!(
                stream,
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            )
            .unwrap();
            seen.push(format!("{method} {path} {body}"));
        }
        seen
    });
    (origin, handle)
}

/// RFC 9728 §5.1: the server's Bearer challenge names its metadata, which
/// names the authorization server; Picacho registers there (RFC 7591),
/// signs in in the browser with PKCE for the resource (RFC 8707), and
/// renews the token, keeping the refresh token the server didn't replace.
#[test]
fn a_dav_server_is_signed_in_to_in_the_browser_and_renewed() -> Result<()> {
    let origin: Arc<Mutex<String>> = Arc::default();
    let named = origin.clone();
    let (base, srv) = server(6, move |method, path, body| {
        let o = named.lock().unwrap().clone();
        match (method, path) {
            ("PROPFIND", "/dav/") => (
                401,
                format!(
                    "WWW-Authenticate: Basic realm=\"dav\", Bearer error=\"invalid_token\", resource_metadata=\"{o}/.well-known/oauth-protected-resource/dav\"\r\n"
                ),
                String::new(),
            ),
            ("GET", "/.well-known/oauth-protected-resource/dav") => (
                200,
                String::new(),
                format!(
                    r#"{{"resource":"{o}/dav","authorization_servers":["{o}/as"],"scopes_supported":["calendars","bad scope\""],"bearer_methods_supported":["header"]}}"#
                ),
            ),
            ("GET", "/as/.well-known/openid-configuration") => (
                200,
                String::new(),
                format!(
                    r#"{{"issuer":"{o}/as","authorization_endpoint":"{o}/as/auth","token_endpoint":"{o}/as/token","registration_endpoint":"{o}/as/register","revocation_endpoint":"{o}/as/revoke","scopes_supported":["openid","offline_access"]}}"#
                ),
            ),
            ("POST", "/as/register") => {
                (201, String::new(), r#"{"client_id":"dav-client"}"#.into())
            }
            ("POST", "/as/token") if body.contains("grant_type=authorization_code") => {
                assert!(
                    body.contains("code=c1")
                        && body.contains("code_verifier=")
                        && body.contains("client_id=dav-client")
                        && body.contains("resource="),
                    "{body}"
                );
                (
                    200,
                    String::new(),
                    r#"{"access_token":"at1","refresh_token":"rt1","token_type":"Bearer","expires_in":3600}"#.into(),
                )
            }
            ("POST", "/as/token") => {
                assert!(
                    body.contains("grant_type=refresh_token&refresh_token=rt1")
                        || body.contains("refresh_token=rt1"),
                    "{body}"
                );
                (
                    200,
                    String::new(),
                    r#"{"access_token":"at2","token_type":"bearer","expires_in":600}"#.into(),
                )
            }
            _ => (404, String::new(), "{}".into()),
        }
    });
    *origin.lock().unwrap() = base.clone();
    let _turn = BROWSER_TURN.lock().unwrap_or_else(|e| e.into_inner());
    *TEST_BROWSER.lock().unwrap() = Some(approve);
    let tls = crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?);
    let signed_in = sign_in(
        &format!("{base}/dav/"),
        "caldav",
        tls,
        "",
        "ana",
        &|_| Vec::new(),
        Arc::new(AtomicBool::new(false)),
    );
    *TEST_BROWSER.lock().unwrap() = None;
    let mut tokens = signed_in?;
    assert_eq!(tokens.access_token, "at1");
    assert_eq!(tokens.refresh_token, "rt1");
    assert_eq!(tokens.client_id, "dav-client");
    assert_eq!(tokens.token_endpoint, format!("{base}/as/token"));
    assert_eq!(tokens.revocation_endpoint, format!("{base}/as/revoke"));
    assert_eq!(tokens.resource, format!("{base}/dav"));
    // Kept as text, read back; a password isn't taken for tokens.
    assert_eq!(DavTokens::parse(&tokens.to_text()?), Some(tokens.clone()));
    assert_eq!(DavTokens::parse("hunter2"), None);
    assert!(!format!("{tokens:?}").contains("at1"), "{tokens:?}");
    // Not due: nothing asked.
    assert!(!renew(&mut tokens)?);
    tokens.expires_at = 0;
    assert!(renew(&mut tokens)?);
    assert_eq!(
        (tokens.access_token.as_str(), tokens.refresh_token.as_str()),
        ("at2", "rt1")
    );
    let seen = srv.join().unwrap();
    assert!(seen[0].starts_with("PROPFIND /dav/"), "{seen:?}");
    // Without a refresh token, it's signing in again.
    let mut spent = DavTokens {
        refresh_token: String::new(),
        expires_at: 0,
        ..tokens
    };
    let err = renew(&mut spent).unwrap_err();
    assert!(
        err.downcast_ref::<crate::manage::status::AccessFailure>()
            .is_some(),
        "{err:#}"
    );
    Ok(())
}

/// RFC 9728 §3.3, §7.3: metadata naming another resource isn't used;
/// the resource may name the server above the address asked.
#[test]
fn resource_metadata_must_name_the_server_asked() {
    let asked = url::Url::parse("https://dav.example/remote.php/dav/").unwrap();
    assert!(names_resource("https://dav.example/remote.php/dav", &asked));
    assert!(names_resource("https://dav.example", &asked));
    assert!(names_resource("https://dav.example/remote.php", &asked));
    assert!(!names_resource("https://dav.example/remote", &asked));
    assert!(!names_resource(
        "https://evil.example/remote.php/dav",
        &asked
    ));
    assert!(!names_resource("https://dav.example/other", &asked));
    assert!(!names_resource(
        "https://dav.example/remote.php/dav?x=1",
        &asked
    ));
    assert!(!names_resource("", &asked));
    assert_eq!(
        well_known(&asked)
            .iter()
            .map(url::Url::as_str)
            .collect::<Vec<_>>(),
        [
            "https://dav.example/.well-known/oauth-protected-resource/remote.php/dav",
            "https://dav.example/.well-known/oauth-protected-resource",
        ]
    );
    assert!(scope_ok("calendars:read"));
    assert!(!scope_ok("a b") && !scope_ok("a\"") && !scope_ok(""));
}

#[test]
fn bearer_challenges_are_told_from_other_schemes() {
    let found = crate::sync::dav::bearer_challenges(
        "Basic realm=\"x, y\", Bearer realm=\"dav\", resource_metadata=\"https://dav.example/m\", Digest nonce=\"n\"",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0],
        vec![
            ("realm".to_owned(), "dav".to_owned()),
            (
                "resource_metadata".to_owned(),
                "https://dav.example/m".to_owned()
            ),
        ]
    );
    assert!(crate::sync::dav::bearer_challenges("Basic realm=\"bearer\"").is_empty());
    assert_eq!(crate::sync::dav::bearer_challenges("Bearer").len(), 1);
}

/// A sign-in service that registers no apps: refused without a client
/// id, saying to enter one; with the one its administrator gave, signed
/// in as it.
#[test]
fn a_given_client_id_is_used_where_apps_cant_register() -> Result<()> {
    let origin: Arc<Mutex<String>> = Arc::default();
    let named = origin.clone();
    let (base, srv) = server(6, move |method, path, _| {
        let o = named.lock().unwrap().clone();
        match (method, path) {
            ("PROPFIND", "/dav/") => (
                401,
                format!(
                    "WWW-Authenticate: Bearer resource_metadata=\"{o}/.well-known/oauth-protected-resource/dav\"\r\n"
                ),
                String::new(),
            ),
            ("GET", "/.well-known/oauth-protected-resource/dav") => (
                200,
                String::new(),
                format!(
                    r#"{{"resource":"{o}/dav","authorization_servers":["{o}/closed"],"scopes_supported":["calendars"]}}"#
                ),
            ),
            ("GET", "/closed/.well-known/openid-configuration") => (
                200,
                String::new(),
                format!(
                    r#"{{"issuer":"{o}/closed","authorization_endpoint":"{o}/closed/auth","token_endpoint":"{o}/closed/token","scopes_supported":["offline_access"]}}"#
                ),
            ),
            ("POST", "/closed/token") => (
                200,
                String::new(),
                r#"{"access_token":"at","refresh_token":"rt","token_type":"Bearer","expires_in":3600}"#.into(),
            ),
            _ => (404, String::new(), "{}".into()),
        }
    });
    *origin.lock().unwrap() = base.clone();
    let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
    let cancel = || Arc::new(AtomicBool::new(false));
    let _turn = BROWSER_TURN.lock().unwrap_or_else(|e| e.into_inner());
    *TEST_BROWSER.lock().unwrap() = Some(approve);
    let refused = sign_in(
        &format!("{base}/dav/"),
        "caldav",
        tls(),
        "",
        "ana",
        &|_| Vec::new(),
        cancel(),
    );
    let given = sign_in(
        &format!("{base}/dav/"),
        "caldav",
        tls(),
        " dav-client ",
        "ana",
        &|_| Vec::new(),
        cancel(),
    );
    *TEST_BROWSER.lock().unwrap() = None;
    let err = refused.unwrap_err();
    assert!(format!("{err:#}").contains("client ID"), "{err:#}");
    let tokens = given?;
    assert_eq!(tokens.client_id, "dav-client");
    assert_eq!(tokens.access_token, "at");
    srv.join().unwrap();
    Ok(())
}
