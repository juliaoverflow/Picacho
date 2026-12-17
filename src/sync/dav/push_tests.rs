use super::*;
use crate::sync::dav::test_server;

const SUPPORT: &str = "<d:multistatus xmlns:d=\"DAV:\" xmlns:P=\"https://bitfire.at/webdav-push\"><d:response><d:href>/cal/ana/work/</d:href><d:propstat><d:prop>\
    <P:transports><P:web-push><P:vapid-public-key type=\"p256ecdsa\">BA1Hxzyi1RUM1b5wjxsn7nGxAszw2u61m164i3MrAIxHF6YK5h4SDYic-dRuU_RCPCfA5aq9ojSwk5Y2EmClBPs</P:vapid-public-key></P:web-push></P:transports>\
    <P:topic>O7M1nQ7cKkKTKsoS_j6Z3w</P:topic></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";

#[test]
fn support_is_read_from_the_collection() -> Result<()> {
    let s = parse_support(SUPPORT)?.expect("offers push");
    assert_eq!(s.topic, "O7M1nQ7cKkKTKsoS_j6Z3w");
    assert!(s.vapid.as_deref().is_some_and(|k| k.starts_with("BA1H")));
    // A topic without Web Push among the transports is no use here.
    let none = SUPPORT.replace("P:web-push", "P:other-push");
    assert_eq!(parse_support(&none)?, None);
    // A key that isn't base64url is left out; the transport stays.
    let odd = SUPPORT.replace("BA1Hxzyi", "<![CDATA[\"x\"]]>");
    assert_eq!(parse_support(&odd)?.unwrap().vapid, None);
    // Nor what the server says it doesn't have.
    let missing = SUPPORT.replace("200 OK", "404 Not Found");
    assert_eq!(parse_support(&missing)?, None);
    Ok(())
}

#[test]
fn registration_and_messages() {
    let s = Subscriber {
        endpoint: "https://up.example/a?b&c",
        p256dh: "BCVx",
        auth: "BTBZ",
    };
    let body = register_body(&s, 1_703_066_611);
    assert!(
        body.contains("<P:push-resource>https://up.example/a?b&amp;c</P:push-resource>"),
        "{body}"
    );
    assert!(body.contains("<P:subscription-public-key type=\"p256dh\">BCVx</P:subscription-public-key><P:auth-secret>BTBZ</P:auth-secret>"), "{body}");
    assert!(body.contains("<P:content-encoding>aes128gcm</P:content-encoding>"));
    assert!(
        body.contains("<P:expires>Wed, 20 Dec 2023 10:03:31 GMT</P:expires>"),
        "{body}"
    );
    let m = read_message(
        b"<P:push-message xmlns:D=\"DAV:\" xmlns:P=\"https://bitfire.at/webdav-push\"><P:topic>O7M1</P:topic><P:content-update><D:sync-token>http://example.com/sync/10</D:sync-token></P:content-update></P:push-message>",
    )
    .unwrap();
    assert_eq!(m.topic, "O7M1");
    assert_eq!(m.sync_token.as_deref(), Some("http://example.com/sync/10"));
    assert!(read_message(b"<x/>").is_err());
    assert!(read_message(b"\xff").is_err());
    // No DTDs: their entities are how XML bombs multiply.
    assert!(
        read_message(b"<!DOCTYPE a [<!ENTITY e \"x\">]><P:push-message xmlns:P=\"https://bitfire.at/webdav-push\"><P:topic>&e;</P:topic></P:push-message>")
            .is_err()
    );
}

#[test]
fn registered_and_removed_on_the_server() -> Result<()> {
    let (port, server) = test_server(5, |method, path, body| match (method, path) {
        ("PROPFIND", "/cal/ana/work/") => ("207 Multi-Status", SUPPORT.into()),
        ("POST", "/cal/ana/work/") if body.contains("push-register") => (
            "201 Created",
            "Location: /push/r1\r\nExpires: Wed, 20 Dec 2023 10:03:31 GMT".into(),
        ),
        ("POST", "/cal/ana/other/") => (
            "201 Created",
            "Location: https://elsewhere.example/push/r2".into(),
        ),
        ("DELETE", "/push/r1") => ("204 No Content", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let c = Client::new(
        "ana",
        "secret",
        crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
    )?;
    let work = url::Url::parse(&format!("http://127.0.0.1:{port}/cal/ana/work/"))?;
    assert!(c.push_support(&work)?.is_some());
    let s = Subscriber {
        endpoint: "https://up.example/e",
        p256dh: "k",
        auth: "a",
    };
    let r = c.push_register(&work, &s, 1_703_066_611)?;
    assert_eq!(r.url, format!("http://127.0.0.1:{port}/push/r1"));
    assert_eq!(r.expires, 1_703_066_611);
    // A registration on another site would have its removal sign in there.
    let other = url::Url::parse(&format!("http://127.0.0.1:{port}/cal/ana/other/"))?;
    assert!(c.push_register(&other, &s, 1_703_066_611).is_err());
    c.push_unregister(&r.url, &work)?;
    // One the server forgot is gone already.
    c.push_unregister(&format!("http://127.0.0.1:{port}/push/gone"), &work)?;
    assert!(
        c.push_unregister("https://elsewhere.example/push/r2", &work)
            .is_err()
    );
    server.join().unwrap();
    Ok(())
}

/// Under a deadline, a request goes with the time left, and none goes
/// once it has passed; outside it, as before.
#[test]
fn requests_keep_to_a_deadline() -> Result<()> {
    let (port, server) = test_server(2, |_, _, _| ("207 Multi-Status", SUPPORT.into()));
    let c = Client::new(
        "ana",
        "secret",
        crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
    )?;
    let work = url::Url::parse(&format!("http://127.0.0.1:{port}/cal/ana/work/"))?;
    let soon = std::time::Instant::now() + std::time::Duration::from_secs(20);
    assert!(super::super::by_deadline(soon, || c.push_support(&work))?.is_some());
    let passed = std::time::Instant::now();
    let late = super::super::by_deadline(passed, || c.push_support(&work)).unwrap_err();
    assert_eq!(late.to_string(), t!("sync-dav-out-of-time"));
    // The deadline is gone with its work.
    assert!(c.push_support(&work)?.is_some());
    let seen = server.join().unwrap();
    assert_eq!(seen.len(), 2, "the late request was never sent");
    Ok(())
}
