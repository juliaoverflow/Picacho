// Access control and sharing between apps: the ACL as apps read it, the
// ACL method and share-resource changing who sees a collection, what's
// refused, the principals and their searches.
use super::super::tests::{EVENT, Repo, ask, body};
use super::*;

fn with_apps(sharing: bool) -> Repo {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]).as_app("ana");
    {
        let mut m = repo.0.lock().unwrap();
        m.sharing = sharing;
        m.apps = vec![
            Principal {
                user: "ana".into(),
                name: "Ana's app".into(),
            },
            Principal {
                user: "bo".into(),
                name: "Bo & co".into(),
            },
            Principal {
                user: "cy".into(),
                name: "Cy".into(),
            },
        ];
        m.shares.insert(("cal1".into(), "bo".into()), Access::Read);
    }
    repo
}

const ACL_PROPS: &str = r#"<d:propfind xmlns:d="DAV:"><d:prop><d:owner/><d:acl/><d:current-user-privilege-set/><d:supported-privilege-set/><d:acl-restrictions/><d:inherited-acl-set/><d:invite/><d:share-access/><d:principal-collection-set/></d:prop></d:propfind>"#;

#[test]
fn collections_say_who_may_do_what() {
    let repo = with_apps(true);
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        ACL_PROPS,
    ));
    assert!(b.contains("<d:owner><d:href>/dav/principals/picacho-owner/</d:href></d:owner>"));
    assert!(b.contains("<d:ace><d:principal><d:href>/dav/principals/picacho-owner/</d:href></d:principal><d:grant><d:privilege><d:all/></d:privilege></d:grant><d:protected/></d:ace>"), "{b}");
    assert!(b.contains("<d:href>/dav/principal/</d:href></d:principal><d:grant><d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege></d:grant><d:protected/>"));
    assert!(b.contains("<d:href>/dav/principals/bo/</d:href></d:principal><d:grant><d:privilege><d:read/></d:privilege></d:grant></d:ace>"));
    assert!(!b.contains("/dav/principals/cy/"), "cy doesn't see it");
    assert!(b.contains("<d:write-acl/>") && b.contains("<d:share/>"));
    assert!(b.contains("<d:sharee><d:href>/dav/principals/bo/</d:href><d:prop><d:displayname>Bo &amp; co</d:displayname></d:prop><d:share-access><d:read/></d:share-access><d:invite-accepted/></d:sharee>"));
    assert!(b.contains("<d:share-access><d:shared-owner/></d:share-access>"));
    assert!(b.contains("<d:grant-only/><d:no-invert/>"));
    assert!(b.contains("<d:principal-collection-set><d:href>/dav/principals/</d:href>"));
    // Items inherit it.
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/e1.ics",
        Some(0),
        ACL_PROPS,
    ));
    assert!(b.contains("<d:inherited><d:href>/dav/calendars/cal1/</d:href></d:inherited>"));
    assert!(b.contains("<d:inherited-acl-set><d:href>/dav/calendars/cal1/</d:href>"));

    // Without sharing, no other app is shown, nor may the ACL change.
    let repo = with_apps(false);
    repo.0.lock().unwrap().apps.clear();
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        ACL_PROPS,
    ));
    let own = b
        .split("<d:current-user-privilege-set>")
        .nth(1)
        .and_then(|r| r.split("</d:current-user-privilege-set>").next())
        .unwrap();
    assert!(own.contains("<d:write/>") && !own.contains("<d:write-acl/>"));
    assert!(!b.contains("principals/bo"));
    assert!(b.contains("<d:share-access><d:not-shared/>"));
}

fn acl(repo: &Repo, aces: &str) -> Response {
    ask(
        repo,
        "ACL",
        "/dav/calendars/cal1/",
        None,
        &format!(r#"<d:acl xmlns:d="DAV:">{aces}</d:acl>"#),
    )
}

fn ace(href: &str, privileges: &[&str]) -> String {
    let p: String = privileges
        .iter()
        .map(|p| format!("<d:privilege><d:{p}/></d:privilege>"))
        .collect();
    format!(
        r#"<d:ace><d:principal><d:href>{href}</d:href></d:principal><d:grant>{p}</d:grant></d:ace>"#
    )
}

#[test]
fn the_acl_method_sets_who_else_sees_a_collection() {
    let repo = with_apps(true);
    // Cy may read and write; Bo, left out, sees it no more. The owner's
    // and the app's own ACEs, given back as they are, are fine.
    let r = acl(
        &repo,
        &[
            ace("/dav/principals/picacho-owner/", &["all"]),
            ace("/dav/principal/", &["read", "write"]),
            ace(
                "http://localhost/dav/principals/cy/",
                &[
                    "read",
                    "write-content",
                    "write-properties",
                    "bind",
                    "unbind",
                ],
            ),
        ]
        .concat(),
    );
    assert_eq!(r.status, 200, "{}", body(&r));
    {
        let m = repo.0.lock().unwrap();
        assert_eq!(
            m.shares.get(&("cal1".into(), "cy".into())),
            Some(&Access::ReadWrite)
        );
        assert!(!m.shares.contains_key(&("cal1".into(), "bo".into())));
    }
    let refusal = |aces: &str| body(&acl(&repo, aces));
    assert!(refusal(&ace("/dav/principal/", &["read"])).contains("no-protected-ace-conflict"));
    assert!(refusal(&ace("/dav/principals/zed/", &["read"])).contains("recognized-principal"));
    assert!(refusal(&ace("/dav/principals/bo/", &["write"])).contains("not-supported-privilege"));
    assert!(
        refusal(&ace("/dav/principals/bo/", &["read", "bind"])).contains("not-supported-privilege")
    );
    assert!(
        refusal(&ace("/dav/principals/bo/", &["write-acl"])).contains("not-supported-privilege")
    );
    assert!(refusal(r#"<d:ace><d:principal><d:all/></d:principal><d:grant><d:privilege><d:read/></d:privilege></d:grant></d:ace>"#).contains("allowed-principal"));
    assert!(refusal(r#"<d:ace><d:principal><d:href>/dav/principals/bo/</d:href></d:principal><d:deny><d:privilege><d:read/></d:privilege></d:deny></d:ace>"#).contains("grant-only"));
    assert!(refusal(r#"<d:ace><d:invert><d:principal><d:href>/dav/principals/bo/</d:href></d:principal></d:invert><d:grant><d:privilege><d:read/></d:privilege></d:grant></d:ace>"#).contains("no-invert"));
    assert_eq!(
        ask(&repo, "ACL", "/dav/calendars/cal1/", None, "<x/>").status,
        400
    );
    assert!(
        body(&ask(&repo, "ACL", "/dav/calendars/cal1/e1.ics", None, ""))
            .contains("no-inherited-ace-conflict")
    );

    // Without sharing, or for an app that may only read: write-acl needed.
    repo.0.lock().unwrap().sharing = false;
    let b = refusal(&ace("/dav/principals/bo/", &["read"]));
    assert!(
        b.contains("<d:need-privileges>") && b.contains("<d:write-acl/>"),
        "{b}"
    );
    repo.0.lock().unwrap().sharing = true;
    repo.0.lock().unwrap().read_only = true;
    assert!(refusal(&ace("/dav/principals/bo/", &["read"])).contains("need-privileges"));
}

#[test]
fn share_resource_changes_the_apps_it_names() {
    let repo = with_apps(true);
    let share = |sharees: &str| {
        handle(
            &repo,
            &Request {
                method: "POST".into(),
                path: "/dav/calendars/cal1/".into(),
                content_type: Some("application/davsharing+xml".into()),
                body: format!(r#"<D:share-resource xmlns:D="DAV:">{sharees}</D:share-resource>"#)
                    .into_bytes(),
                ..Default::default()
            },
        )
    };
    let sharee = |href: &str, access: &str| {
        format!(
            r#"<D:sharee><D:href>{href}</D:href><D:share-access><D:{access}/></D:share-access></D:sharee>"#
        )
    };
    let r = share(&sharee("/dav/principals/cy/", "read-write"));
    assert_eq!(r.status, 200, "{}", body(&r));
    {
        let m = repo.0.lock().unwrap();
        assert_eq!(
            m.shares.get(&("cal1".into(), "cy".into())),
            Some(&Access::ReadWrite)
        );
        assert_eq!(
            m.shares.get(&("cal1".into(), "bo".into())),
            Some(&Access::Read),
            "only those named change"
        );
    }
    assert_eq!(
        share(&sharee("/dav/principals/bo/", "no-access")).status,
        200
    );
    assert!(
        !repo
            .0
            .lock()
            .unwrap()
            .shares
            .contains_key(&("cal1".into(), "bo".into()))
    );
    assert!(body(&share(&sharee("/dav/principal/", "read"))).contains("allowed-sharee"));
    assert!(
        body(&share(&sharee("mailto:someone@example.org", "read")))
            .contains("recognized-principal")
    );
    assert_eq!(share(&sharee("/dav/principals/bo/", "admin")).status, 400);
    assert_eq!(share("<D:sharee/>").status, 400);
}

#[test]
fn apps_are_principals_found_by_name() {
    let repo = with_apps(true);
    let names = r#"<d:propfind xmlns:d="DAV:"><d:prop><d:displayname/><d:resourcetype/><d:principal-URL/></d:prop></d:propfind>"#;
    let b = body(&ask(&repo, "PROPFIND", "/dav/principals/", Some(1), names));
    assert!(b.contains("<d:href>/dav/principals/picacho-owner/</d:href>"));
    assert!(b.contains("<d:href>/dav/principals/bo/</d:href>") && b.contains("Bo &amp; co"));
    assert!(
        !b.contains("Ana&apos;s app") && !b.contains("Ana's app"),
        "itself is /dav/principal/"
    );
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/principals/cy/",
        Some(0),
        names,
    ));
    assert!(b.contains("<d:principal-URL><d:href>/dav/principals/cy/</d:href>"));
    assert!(b.contains("<d:resourcetype><d:principal/></d:resourcetype>"));
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/principals/ana/",
        Some(0),
        names,
    ));
    assert!(b.contains("<d:principal-URL><d:href>/dav/principal/</d:href>"));
    assert_eq!(
        ask(&repo, "PROPFIND", "/dav/principals/zed/", Some(0), names).status,
        404
    );
    assert_eq!(
        ask(
            &repo,
            "PROPFIND",
            "/dav/principals/bad-name/",
            Some(0),
            names
        )
        .status,
        404
    );

    let search = r#"<d:principal-property-search xmlns:d="DAV:"><d:property-search><d:prop><d:displayname/></d:prop><d:match>BO</d:match></d:property-search><d:prop><d:displayname/></d:prop></d:principal-property-search>"#;
    let b = body(&ask(&repo, "REPORT", "/dav/principals/", Some(0), search));
    assert!(
        b.contains("/dav/principals/bo/") && !b.contains("/dav/principals/cy/"),
        "{b}"
    );
    let set = body(&ask(
        &repo,
        "REPORT",
        "/dav/principals/",
        Some(0),
        r#"<d:principal-search-property-set xmlns:d="DAV:"/>"#,
    ));
    assert!(set.contains("<d:principal-search-property><d:prop><d:displayname/>"));
    let mine = body(&ask(
        &repo,
        "REPORT",
        "/dav/principals/",
        Some(0),
        r#"<d:principal-match xmlns:d="DAV:"><d:self/><d:prop><d:displayname/></d:prop></d:principal-match>"#,
    ));
    assert!(mine.contains("<d:href>/dav/principal/</d:href>"));
    let in_acl = body(&ask(
        &repo,
        "REPORT",
        "/dav/calendars/cal1/",
        Some(0),
        r#"<d:acl-principal-prop-set xmlns:d="DAV:"><d:prop><d:displayname/></d:prop></d:acl-principal-prop-set>"#,
    ));
    assert!(in_acl.contains("/dav/principals/bo/") && !in_acl.contains("/dav/principals/cy/"));
    // No other app is shown without sharing.
    let repo = with_apps(false);
    repo.0.lock().unwrap().apps.clear();
    let b = body(&ask(&repo, "PROPFIND", "/dav/principals/", Some(1), names));
    assert!(!b.contains("principals/bo/"));
}

#[test]
fn calendarserver_and_nextcloud_shares_are_taken_as_picachos_client_sends_them() {
    use crate::sync::dav::Access as Asked;
    use crate::sync::dav::sharing::{Dialect as Client, parse_invite, share_body};
    let repo = with_apps(true);
    let collection = url::Url::parse("http://127.0.0.1:1/dav/calendars/cal1/").unwrap();
    let share = |body: String| {
        handle(
            &repo,
            &Request {
                method: "POST".into(),
                path: "/dav/calendars/cal1/".into(),
                body: body.into_bytes(),
                ..Default::default()
            },
        )
    };
    let invite = |ns: &str, client: Client| {
        let b = body(&ask(
            &repo,
            "PROPFIND",
            "/dav/calendars/cal1/",
            Some(0),
            &format!(
                r#"<d:propfind xmlns:d="DAV:" xmlns:x="{ns}"><d:prop><x:invite/></d:prop></d:propfind>"#
            ),
        ));
        parse_invite(&b, client, &collection).unwrap()
    };
    let options = ask(&repo, "OPTIONS", "/dav/calendars/cal1/", None, "");
    let classes = options
        .headers
        .iter()
        .find(|(n, _)| *n == "DAV")
        .unwrap()
        .1
        .split(',')
        .map(|c| c.trim().to_owned())
        .collect::<Vec<_>>();
    assert!(classes.iter().any(|c| c == "calendarserver-sharing"));
    assert!(classes.iter().any(|c| c == "oc-resource-sharing"));

    // CalendarServer: by principal URL, read-write, then removed.
    let r = share(share_body(
        Client::CalendarServer,
        "/dav/principals/cy/",
        Some(Asked::ReadWrite),
    ));
    assert_eq!(r.status, 200, "{}", body(&r));
    let sharees = invite(CS, Client::CalendarServer);
    let cy = sharees
        .iter()
        .find(|s| s.href == "/dav/principals/cy/")
        .expect("cy");
    assert_eq!(cy.access, Asked::ReadWrite);
    assert_eq!(cy.name, "Cy");
    assert_eq!(
        share(share_body(
            Client::CalendarServer,
            "/dav/principals/cy/",
            None
        ))
        .status,
        200
    );
    assert!(
        !repo
            .0
            .lock()
            .unwrap()
            .shares
            .contains_key(&("cal1".into(), "cy".into()))
    );

    // Nextcloud: its `principal:` hrefs, a `set` alone reading.
    let r = share(share_body(
        Client::OwnCloud,
        "principal:principals/cy",
        Some(Asked::Read),
    ));
    assert_eq!(r.status, 200, "{}", body(&r));
    assert_eq!(
        repo.0
            .lock()
            .unwrap()
            .shares
            .get(&("cal1".into(), "cy".into())),
        Some(&Access::Read)
    );
    let sharees = invite(acl::OC, Client::OwnCloud);
    let cy = sharees
        .iter()
        .find(|s| s.href == "/dav/principals/cy/")
        .expect("cy, made a path");
    assert_eq!(cy.access, Asked::Read);
    let raw = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        r#"<d:propfind xmlns:d="DAV:" xmlns:o="http://owncloud.org/ns"><d:prop><o:invite/></d:prop></d:propfind>"#,
    ));
    assert!(
        raw.contains("<d:href>principal:principals/cy</d:href>"),
        "{raw}"
    );

    // Refused as draft-pot's is: an address, itself, no access said.
    assert!(
        body(&share(share_body(
            Client::CalendarServer,
            "mailto:x@example.org",
            Some(Asked::Read)
        )))
        .contains("recognized-principal")
    );
    assert!(
        body(&share(share_body(
            Client::OwnCloud,
            "/dav/principal/",
            Some(Asked::Read)
        )))
        .contains("allowed-sharee")
    );
    let bare = r#"<cs:share xmlns:d="DAV:" xmlns:cs="http://calendarserver.org/ns/"><cs:set><d:href>/dav/principals/cy/</d:href></cs:set></cs:share>"#;
    assert_eq!(share(bare.into()).status, 400);
    // Protected.
    let set = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:cs="http://calendarserver.org/ns/"><d:set><d:prop><cs:invite/></d:prop></d:set></d:propertyupdate>"#;
    assert!(
        body(&ask(&repo, "PROPPATCH", "/dav/calendars/cal1/", None, set))
            .contains("cannot-modify-protected-property")
    );
}
