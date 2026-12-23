use super::*;

/// A CalDAV server that takes no password: signed in to in the browser
/// (`sync::oauth::dav`), its calendars read with the access token as
/// Bearer, and the server kept as one that signs in so.
#[test]
fn a_caldav_server_is_signed_in_to_in_the_browser() -> Result<()> {
    let origin: Arc<Mutex<String>> = Arc::default();
    let named = origin.clone();
    let (port, server) = crate::sync::dav::test_server_open(COUNT, move |method, path, body| {
        let o = named.lock().unwrap().clone();
        let signed = body
            .to_ascii_lowercase()
            .contains("authorization: bearer secret");
        match (method, path) {
            ("PROPFIND", "/dav/") if !signed => (
                "401 Unauthorized",
                format!(
                    "Bearer resource_metadata=\"{o}/.well-known/oauth-protected-resource/dav\""
                ),
            ),
            ("GET", "/.well-known/oauth-protected-resource/dav") => (
                "200 OK",
                format!(
                    r#"{{"resource":"{o}/dav","authorization_servers":["{o}/as"],"scopes_supported":["calendars"]}}"#
                ),
            ),
            ("GET", "/as/.well-known/openid-configuration") => (
                "200 OK",
                format!(
                    r#"{{"issuer":"{o}/as","authorization_endpoint":"{o}/as/auth","token_endpoint":"{o}/as/token","registration_endpoint":"{o}/as/register","scopes_supported":["offline_access"]}}"#
                ),
            ),
            ("POST", "/as/register") => ("201 Created", r#"{"client_id":"dav-client"}"#.into()),
            ("POST", "/as/token") => (
                "200 OK",
                r#"{"access_token":"secret","refresh_token":"rt","token_type":"Bearer","expires_in":3600}"#.into(),
            ),
            (_, _) if !signed => ("401 Unauthorized", "Bearer".into()),
            ("PROPFIND", "/dav/") => (
                "207 Multi-Status",
                "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/dav/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal><c:calendar-home-set><d:href>/cal/</d:href></c:calendar-home-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into(),
            ),
            ("PROPFIND", "/p/ana/") => (
                "207 Multi-Status",
                "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><c:calendar-home-set><d:href>/cal/</d:href></c:calendar-home-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into(),
            ),
            ("PROPFIND", "/cal/") => (
                "207 Multi-Status",
                "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/home/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>Home</d:displayname><c:calendar-description>Family plans</c:calendar-description></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into(),
            ),
            ("REPORT", "/cal/home/") => (
                "207 Multi-Status",
                "<d:multistatus xmlns:d=\"DAV:\"/>".into(),
            ),
            _ => ("404 Not Found", String::new()),
        }
    });
    let base = format!("http://127.0.0.1:{port}");
    *origin.lock().unwrap() = base.clone();
    let path = crate::sys::temp_dir().join(format!("picacho-dav-oauth-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    // What the keychain would give back: the access token.
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    let _turn = crate::sync::oauth::dav::BROWSER_TURN
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    *crate::sync::oauth::TEST_BROWSER.lock().unwrap() = Some(crate::sync::oauth::dav::approve);
    let connected = b.connect_calendar_in_browser(
        &format!("{base}/dav/"),
        "ana",
        "",
        Arc::new(AtomicBool::new(false)),
    );
    *crate::sync::oauth::TEST_BROWSER.lock().unwrap() = None;
    connected?;
    let kept = b.calendar_server().unwrap();
    assert!(kept.bearer, "{kept:?}");
    assert_eq!(kept.user, "ana");
    let cals = b.calendars();
    assert_eq!(cals.len(), 1);
    assert_eq!(cals[0].name, "Home");
    assert_eq!(cals[0].description, "Family plans");
    let seen = server.join().unwrap();
    // Every request after the sign-in sends the token.
    let first_signed = seen
        .iter()
        .position(|(_, _, body)| {
            body.to_ascii_lowercase()
                .contains("authorization: bearer secret")
        })
        .unwrap();
    assert!(
        seen[first_signed..].iter().all(|(_, _, body)| body
            .to_ascii_lowercase()
            .contains("authorization: bearer secret")),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// The sign-in (5), discovery and the first read (13).
const COUNT: usize = 18;
