use super::*;

#[test]
fn proxy_groups_and_principals_are_read() -> Result<()> {
    let me = url::Url::parse("https://dav.example/principals/users/ana/")?;
    let groups = parse_groups(
        &me,
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:cs=\"http://calendarserver.org/ns/\">\
         <d:response><d:href>/principals/users/ana/</d:href><d:propstat><d:prop><d:resourcetype><d:principal/></d:resourcetype></d:prop></d:propstat></d:response>\
         <d:response><d:href>/principals/users/ana/calendar-proxy-read/</d:href><d:propstat><d:prop><d:resourcetype><d:principal/><cs:calendar-proxy-read/></d:resourcetype></d:prop></d:propstat></d:response>\
         <d:response><d:href>/principals/users/ana/calendar-proxy-write/</d:href><d:propstat><d:prop><d:resourcetype><d:principal/><cs:calendar-proxy-write/></d:resourcetype></d:prop></d:propstat></d:response>\
         <d:response><d:href>https://elsewhere.example/calendar-proxy-read/</d:href><d:propstat><d:prop><d:resourcetype><cs:calendar-proxy-read/></d:resourcetype></d:prop></d:propstat></d:response>\
         </d:multistatus>",
    )?;
    assert_eq!(
        groups.read.as_ref().map(url::Url::path),
        Some("/principals/users/ana/calendar-proxy-read/"),
        "another site's group isn't taken"
    );
    assert_eq!(
        groups.write.as_ref().map(url::Url::path),
        Some("/principals/users/ana/calendar-proxy-write/")
    );
    let info = parse_info(
        "/principals/users/bo/",
        &me,
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/principals/users/bo/</d:href><d:propstat><d:prop>\
         <d:displayname>Bo&#9;Ek</d:displayname>\
         <c:calendar-user-address-set><d:href>mailto:bo@example.se</d:href><d:href>/principals/users/bo/</d:href></c:calendar-user-address-set>\
         <c:calendar-home-set><d:href>/calendars/bo/</d:href><d:href>https://elsewhere.example/cal/</d:href></c:calendar-home-set>\
         </d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>",
    )?;
    assert_eq!(info.name, "BoEk");
    assert_eq!(info.addresses, ["bo@example.se"]);
    assert_eq!(
        info.calendar_homes
            .iter()
            .map(url::Url::as_str)
            .collect::<Vec<_>>(),
        ["https://dav.example/calendars/bo/"]
    );
    Ok(())
}
