use super::*;
use crate::sync::dav::test_server;

fn tls() -> crate::sync::trust::Tls {
    crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap())
}

fn at(path: &str) -> url::Url {
    url::Url::parse(&format!("https://dav.example{path}")).unwrap()
}

#[test]
fn the_dav_header_names_the_dialect() {
    let classes = |c: &[&str]| c.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    // SabreDAV names both; draft-pot's is the one used.
    assert_eq!(
        Dialect::of(
            &classes(&["1", "resource-sharing", "calendarserver-sharing"]),
            true
        ),
        Some(Dialect::Resource)
    );
    assert_eq!(
        Dialect::of(
            &classes(&["oc-resource-sharing", "calendarserver-sharing"]),
            true
        ),
        Some(Dialect::OwnCloud)
    );
    assert_eq!(
        Dialect::of(&classes(&["calendarserver-sharing"]), true),
        Some(Dialect::CalendarServer)
    );
    // CalendarServer's is a calendar's alone.
    assert_eq!(
        Dialect::of(&classes(&["calendarserver-sharing"]), false),
        None
    );
    assert_eq!(Dialect::of(&classes(&["1", "access-control"]), true), None);
}

#[test]
fn sharees_are_read_in_each_dialect() -> Result<()> {
    let pot = "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/cal/ana/work/</d:href><d:propstat><d:prop><d:invite>\
        <d:sharee><d:href>/principals/ana/</d:href><d:share-access><d:shared-owner/></d:share-access><d:invite-accepted/></d:sharee>\
        <d:sharee><d:href>mailto:bo@example.se</d:href><d:prop><d:displayname>Bo</d:displayname></d:prop><d:share-access><d:read-write/></d:share-access><d:invite-noresponse/></d:sharee>\
        <d:sharee><d:href>/principals/cy/</d:href><d:share-access><d:read/></d:share-access><d:invite-accepted/></d:sharee>\
        </d:invite></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";
    let list = parse_invite(pot, Dialect::Resource, &at("/cal/ana/work/"))?;
    assert_eq!(list.len(), 2, "the owner isn't a sharee: {list:?}");
    assert_eq!(list[0].name, "Bo");
    assert_eq!(list[0].addresses, ["bo@example.se"]);
    assert_eq!(
        (list[0].access, list[0].status),
        (Access::ReadWrite, InviteStatus::Pending)
    );
    assert_eq!(
        (list[1].access, list[1].status),
        (Access::Read, InviteStatus::Accepted)
    );

    let cs = "<d:multistatus xmlns:d=\"DAV:\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:response><d:href>/cal/</d:href><d:propstat><d:prop><cs:invite>\
        <cs:organizer><d:href>/principals/ana/</d:href></cs:organizer>\
        <cs:user><d:href>mailto:bo@example.se</d:href><cs:common-name>Bo\u{202e}Ek</cs:common-name><cs:invite-declined/><cs:access><cs:read/></cs:access></cs:user>\
        </cs:invite></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";
    let list = parse_invite(cs, Dialect::CalendarServer, &at("/cal/"))?;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "BoEk", "direction controls are taken out");
    assert_eq!(list[0].status, InviteStatus::Declined);

    let oc = "<d:multistatus xmlns:d=\"DAV:\" xmlns:oc=\"http://owncloud.org/ns\"><d:response><d:href>/remote.php/dav/calendars/ana/work/</d:href><d:propstat><d:prop><oc:invite>\
        <oc:user><d:href>principal:principals/users/bo</d:href><oc:common-name>Bo</oc:common-name><oc:invite-accepted/><oc:access><oc:read-write/></oc:access></oc:user>\
        </oc:invite></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";
    let list = parse_invite(
        oc,
        Dialect::OwnCloud,
        &at("/remote.php/dav/calendars/ana/work/"),
    )?;
    // Nextcloud's `principal:` form, as the path its search finds.
    assert_eq!(list[0].href, "/remote.php/dav/principals/users/bo/");
    assert_eq!(list[0].access, Access::ReadWrite);
    Ok(())
}

#[test]
fn nextclouds_principals_are_written_its_way() {
    assert_eq!(
        to_owncloud("/remote.php/dav/principals/users/bo/"),
        "principal:principals/users/bo"
    );
    assert_eq!(
        to_owncloud("https://cloud.example/remote.php/dav/principals/groups/team/"),
        "principal:principals/groups/team"
    );
    assert_eq!(to_owncloud("mailto:bo@example.se"), "mailto:bo@example.se");
    assert_eq!(
        to_owncloud("principal:principals/users/bo"),
        "principal:principals/users/bo"
    );
}

#[test]
fn share_bodies_in_each_dialect() {
    let pot = share_body(Dialect::Resource, "/p/bo/", Some(Access::ReadWrite));
    assert!(
        pot.contains("<d:share-resource xmlns:d=\"DAV:\"><d:sharee><d:href>/p/bo/</d:href><d:share-access><d:read-write/></d:share-access></d:sharee></d:share-resource>"),
        "{pot}"
    );
    assert!(share_body(Dialect::Resource, "/p/bo/", None).contains("<d:no-access/>"));
    let cs = share_body(
        Dialect::CalendarServer,
        "mailto:bo@x.se",
        Some(Access::Read),
    );
    assert!(
        cs.contains("<cs:set><d:href>mailto:bo@x.se</d:href><cs:read/></cs:set>"),
        "{cs}"
    );
    let oc = share_body(
        Dialect::OwnCloud,
        "principal:principals/users/bo",
        Some(Access::Read),
    );
    assert!(
        oc.contains("<oc:set><d:href>principal:principals/users/bo</d:href></oc:set>"),
        "{oc}"
    );
    let gone = share_body(Dialect::OwnCloud, "a&b", None);
    assert!(
        gone.contains("<oc:remove><d:href>a&amp;b</d:href></oc:remove>"),
        "{gone}"
    );
}

#[test]
fn invitations_are_read_from_notifications() {
    let cs = "<?xml version=\"1.0\"?><CS:notification xmlns:D=\"DAV:\" xmlns:CS=\"http://calendarserver.org/ns/\"><CS:dtstamp>20261201T100000Z</CS:dtstamp>\
        <CS:invite-notification shared-type=\"calendar\"><CS:uid>u-1</CS:uid><D:href>mailto:ana@example.se</D:href><CS:invite-noresponse/>\
        <CS:hosturl><D:href>/calendars/__uids__/bo/work/</D:href></CS:hosturl>\
        <CS:organizer><D:href>mailto:bo@example.se</D:href><CS:common-name>Bo Ek</CS:common-name></CS:organizer>\
        <CS:access><CS:read-write/></CS:access><CS:summary>Work</CS:summary></CS:invite-notification></CS:notification>";
    let i = parse_invitation("https://dav.example/n/1.xml", cs).unwrap();
    assert!(i.calendar_server);
    assert_eq!(
        (i.uid.as_str(), i.host.as_str(), i.name.as_str()),
        ("u-1", "/calendars/__uids__/bo/work/", "Work")
    );
    assert_eq!(
        (i.from.as_str(), i.address.as_str()),
        ("Bo Ek", "bo@example.se")
    );
    assert_eq!(i.access, Access::ReadWrite);
    assert!(!i.address_book);
    let reply = reply_body(&i, true, None);
    assert!(reply.contains("<cs:invite-accepted/>"), "{reply}");
    assert!(
        reply.contains("<cs:in-reply-to>u-1</cs:in-reply-to>"),
        "{reply}"
    );
    assert!(
        reply.contains("<d:href>mailto:ana@example.se</d:href>"),
        "{reply}"
    );

    // Answered already: nothing to answer.
    let answered = cs.replace("<CS:invite-noresponse/>", "<CS:invite-accepted/>");
    assert!(parse_invitation("x", &answered).is_none());

    let pot = "<D:notification xmlns:D=\"DAV:\" xmlns:R=\"urn:ietf:params:xml:ns:carddav\"><D:share-invite-notification>\
        <D:principal><D:href>/principals/bo/</D:href><D:prop><D:displayname>Bo</D:displayname></D:prop></D:principal>\
        <D:share-access><D:read/></D:share-access><D:invite-noresponse/>\
        <D:sharer-resource-uri><D:href>/addressbooks/bo/team/</D:href></D:sharer-resource-uri>\
        <D:prop><D:resourcetype><D:collection/><R:addressbook/></D:resourcetype><D:displayname>Team</D:displayname></D:prop>\
        </D:share-invite-notification></D:notification>";
    let i = parse_invitation("https://dav.example/n/2.xml", pot).unwrap();
    assert!(!i.calendar_server && i.address_book);
    assert_eq!((i.from.as_str(), i.name.as_str()), ("Bo", "Team"));
    let home = at("/addressbooks/ana/");
    let reply = reply_body(&i, true, Some(&home));
    assert!(
        reply.contains(
            "<d:invite-accepted/><d:create-in><d:href>/addressbooks/ana/</d:href></d:create-in>"
        ),
        "{reply}"
    );
    assert!(!reply_body(&i, false, Some(&home)).contains("create-in"));
    assert!(parse_invitation("x", "<not xml").is_none());
}

#[test]
fn shared_collections_are_told_apart() {
    let doc = roxmltree::Document::parse(
        "<d:response xmlns:d=\"DAV:\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:propstat><d:prop><d:resourcetype><d:collection/><cs:shared/></d:resourcetype></d:prop></d:propstat></d:response>",
    )
    .unwrap();
    assert!(shared_in(doc.root_element()));
    let doc = roxmltree::Document::parse(
        "<d:response xmlns:d=\"DAV:\"><d:propstat><d:prop><d:share-access><d:shared-owner/></d:share-access></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>",
    )
    .unwrap();
    assert!(!shared_in(doc.root_element()), "the owner's own");
    let doc = roxmltree::Document::parse(
        "<d:response xmlns:d=\"DAV:\"><d:propstat><d:prop><d:share-access><d:read/></d:share-access></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>",
    )
    .unwrap();
    assert!(shared_in(doc.root_element()));
}

#[test]
fn invitations_are_listed_and_answered_on_the_server() -> Result<()> {
    use std::sync::{Arc, Mutex};
    let replies: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let seen = replies.clone();
    let (port, server) = test_server(5, move |method, path, body| {
        match (method, path) {
        ("PROPFIND", "/p/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><cs:notification-URL><d:href>/n/ana/</d:href></cs:notification-URL></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("PROPFIND", "/n/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/n/ana/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response><d:response><d:href>/n/ana/1.xml</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response><d:response><d:href>https://elsewhere.example/2.xml</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response></d:multistatus>".into()),
        ("GET", "/n/ana/1.xml") => ("200 OK", "<CS:notification xmlns:D=\"DAV:\" xmlns:CS=\"http://calendarserver.org/ns/\"><CS:invite-notification><CS:uid>u-1</CS:uid><D:href>mailto:ana@x.se</D:href><CS:invite-noresponse/><CS:hosturl><D:href>/cal/bo/work/</D:href></CS:hosturl><CS:organizer><D:href>mailto:bo@x.se</D:href></CS:organizer><CS:access><CS:read/></CS:access><CS:summary>Work</CS:summary></CS:invite-notification></CS:notification>".into()),
        ("POST", "/cal/ana/") | ("DELETE", _) => {
            seen.lock().unwrap().push((format!("{method} {path}"), body.to_owned()));
            ("200 OK", String::new())
        }
        _ => ("404 Not Found", String::new()),
    }
    });
    let c = Client::new("ana", "secret", tls())?;
    let me = url::Url::parse(&format!("http://127.0.0.1:{port}/p/ana/"))?;
    let list = c.share_invitations(&me)?;
    assert_eq!(list.len(), 1, "another site's notification isn't read");
    assert_eq!(list[0].from, "bo@x.se");
    let home = url::Url::parse(&format!("http://127.0.0.1:{port}/cal/ana/"))?;
    c.answer_share_invitation(&list[0], false, &home)?;
    // An answer for another server is refused before anything is sent.
    let elsewhere = url::Url::parse("https://elsewhere.example/cal/")?;
    assert!(
        c.answer_share_invitation(&list[0], true, &elsewhere)
            .is_err()
    );
    server.join().unwrap();
    let replies = replies.lock().unwrap();
    assert_eq!(replies[0].0, "POST /cal/ana/");
    assert!(
        replies[0].1.contains("<cs:invite-declined/>"),
        "{}",
        replies[0].1
    );
    assert_eq!(replies[1].0, "DELETE /n/ana/1.xml");
    Ok(())
}

#[test]
fn sharing_by_invitation_on_the_server() -> Result<()> {
    let (port, server) = test_server(4, |method, path, body| match (method, path) {
        ("OPTIONS", "/cal/ana/work/") => (
            "200 OK",
            "DAV: 1, 3, access-control, resource-sharing".into(),
        ),
        ("PROPFIND", "/cal/ana/work/") => {
            assert!(
                body.contains("<x:invite/>") && body.contains("xmlns:x=\"DAV:\""),
                "{body}"
            );
            ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/cal/ana/work/</d:href><d:propstat><d:prop><d:invite><d:sharee><d:href>/p/bo/</d:href><d:share-access><d:read/></d:share-access><d:invite-accepted/></d:sharee></d:invite></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into())
        }
        ("POST", "/cal/ana/work/") => {
            assert!(
                body.contains("<d:href>/p/cy/</d:href><d:share-access><d:read-write/>"),
                "{body}"
            );
            ("200 OK", String::new())
        }
        _ => ("404 Not Found", String::new()),
    });
    let c = Client::new("ana", "secret", tls())?;
    let url = url::Url::parse(&format!("http://127.0.0.1:{port}/cal/ana/work/"))?;
    let sharing = c.sharing(&url, true);
    assert_eq!(
        sharing,
        Sharing {
            dialect: Some(Dialect::Resource),
            acl: true
        }
    );
    let list = c.sharees(&url, Dialect::Resource)?;
    assert_eq!(list[0].href, "/p/bo/");
    c.share_resource(&url, Dialect::Resource, "/p/cy/", Some(Access::ReadWrite))?;
    // A collection that won't say how it's shared is shared through its
    // ACL.
    let other = url::Url::parse(&format!("http://127.0.0.1:{port}/cal/other/"))?;
    assert_eq!(
        c.sharing(&other, true),
        Sharing {
            dialect: None,
            acl: true
        }
    );
    server.join().unwrap();
    Ok(())
}
