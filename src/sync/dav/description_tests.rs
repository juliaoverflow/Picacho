use super::*;

/// RFC 4791 §5.2.1, RFC 6352 §6.2.1: a collection's description is read
/// with it, bounded and without control characters; a 404 propstat's
/// is none.
#[test]
fn descriptions_are_read_with_collections() -> Result<()> {
    let long = "é".repeat(MAX_DESCRIPTION);
    let answer = format!(
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\">\
         <d:response><d:href>/cal/work/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>Work</d:displayname><c:calendar-description> Team&#xD;  dates\n</c:calendar-description></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>\
         <d:response><d:href>/cal/long/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><c:calendar-description>{long}</c:calendar-description></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>\
         <d:response><d:href>/cal/none/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat><d:propstat><d:prop><c:calendar-description>gone</c:calendar-description></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat></d:response>\
         </d:multistatus>"
    );
    let books = "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/ab/family/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><r:addressbook/></d:resourcetype><r:addressbook-description>Family &amp; friends</r:addressbook-description></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";
    let (port, server) = test_server(2, move |method, path, body| {
        assert!(
            body.contains("<c:calendar-description/>")
                && body.contains("<r:addressbook-description/>"),
            "{body}"
        );
        match (method, path) {
            ("PROPFIND", "/cal/") => ("207 Multi-Status", answer.clone()),
            ("PROPFIND", "/ab/") => ("207 Multi-Status", books.to_owned()),
            _ => ("404 Not Found", String::new()),
        }
    });
    let client = Client::new(
        "ana",
        "secret",
        crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
    )?;
    let at = |p: &str| url::Url::parse(&format!("http://127.0.0.1:{port}{p}")).unwrap();
    let cals = client.collections(&at("/cal/"), "calendar")?;
    assert_eq!(cals[0].description, "Team  dates");
    assert!(cals[1].description.len() <= MAX_DESCRIPTION);
    assert!(cals[1].description.chars().all(|c| c == 'é'));
    assert_eq!(cals[2].description, "");
    let books = client.collections(&at("/ab/"), "addressbook")?;
    assert_eq!(books[0].description, "Family & friends");
    server.join().unwrap();
    Ok(())
}
