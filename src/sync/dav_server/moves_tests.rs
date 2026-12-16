// COPY, MOVE and the bindings: items go where Destination says, over what
// was there only when allowed, with their properties; collections stay.
use super::super::tests::{CARD, EVENT, Repo, ask, body};
use super::*;

fn second_calendar(repo: &Repo) {
    repo.make(Kind::Calendar, "cal2", "Other", &["VEVENT".into()])
        .unwrap();
}

fn moved(repo: &Repo, method: &str, from: &str, to: &str, overwrite: Option<&str>) -> Response {
    handle(
        repo,
        &Request {
            method: method.into(),
            path: from.into(),
            destination: Some(to.into()),
            overwrite: overwrite.map(str::to_owned),
            ..Default::default()
        },
    )
}

#[test]
fn items_are_copied_and_moved_with_their_properties() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    second_calendar(&repo);
    let set = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:x="urn:x"><d:set><d:prop><x:note>kept</x:note></d:prop></d:set></d:propertyupdate>"#;
    assert_eq!(
        ask(&repo, "PROPPATCH", "/dav/calendars/cal1/e1.ics", None, set).status,
        207
    );

    let r = moved(
        &repo,
        "COPY",
        "/dav/calendars/cal1/e1.ics",
        "http://localhost:3000/dav/calendars/cal2/copy%20one.ics",
        None,
    );
    // A space isn't in the names taken.
    assert_eq!(r.status, 409);
    let r = moved(
        &repo,
        "COPY",
        "/dav/calendars/cal1/e1.ics",
        "http://localhost:3000/dav/calendars/cal2/copy.ics",
        None,
    );
    assert_eq!(r.status, 201, "{}", body(&r));
    assert_eq!(
        body(&ask(&repo, "GET", "/dav/calendars/cal2/copy.ics", None, "")),
        EVENT
    );
    assert_eq!(
        ask(&repo, "GET", "/dav/calendars/cal1/e1.ics", None, "").status,
        200
    );
    let find =
        r#"<d:propfind xmlns:d="DAV:" xmlns:x="urn:x"><d:prop><x:note/></d:prop></d:propfind>"#;
    assert!(
        body(&ask(
            &repo,
            "PROPFIND",
            "/dav/calendars/cal2/copy.ics",
            Some(0),
            find
        ))
        .contains(">kept<")
    );

    // Over what's there: not with Overwrite: F; with it, replaced (204).
    let again = |overwrite| {
        moved(
            &repo,
            "COPY",
            "/dav/calendars/cal1/e1.ics",
            "/dav/calendars/cal2/copy.ics",
            overwrite,
        )
        .status
    };
    assert_eq!(again(Some("F")), 412);
    assert_eq!(again(Some("T")), 204);

    // MOVE: gone from where it was, there with its properties.
    let r = moved(
        &repo,
        "MOVE",
        "/dav/calendars/cal1/e1.ics",
        "/dav/calendars/cal2/moved.ics",
        None,
    );
    assert_eq!(r.status, 201);
    assert_eq!(
        ask(&repo, "GET", "/dav/calendars/cal1/e1.ics", None, "").status,
        404
    );
    assert!(
        body(&ask(
            &repo,
            "PROPFIND",
            "/dav/calendars/cal2/moved.ics",
            Some(0),
            find
        ))
        .contains(">kept<")
    );
    // Renamed within its collection.
    assert_eq!(
        moved(
            &repo,
            "MOVE",
            "/dav/calendars/cal2/moved.ics",
            "/dav/calendars/cal2/renamed.ics",
            None
        )
        .status,
        201
    );
    assert_eq!(
        ask(&repo, "GET", "/dav/calendars/cal2/renamed.ics", None, "").status,
        200
    );
}

#[test]
fn copies_and_moves_go_only_where_they_may() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT), ("book1", "c1.vcf", CARD)]);
    let item = "/dav/calendars/cal1/e1.ics";
    let status = |method, from: &str, to: &str| moved(&repo, method, from, to, None).status;
    // Collections aren't copied or moved.
    assert_eq!(
        status("MOVE", "/dav/calendars/cal1/", "/dav/calendars/x/"),
        403
    );
    // Not into another kind of collection, nor nowhere.
    assert_eq!(status("COPY", item, "/dav/addressbooks/book1/e1.vcf"), 403);
    assert_eq!(status("COPY", item, "/dav/calendars/none/e1.ics"), 409);
    assert_eq!(status("COPY", item, "/elsewhere"), 409);
    assert_eq!(
        status("COPY", item, "http://example.org/dav/calendars/cal1/x.ics"),
        502
    );
    assert_eq!(
        status("COPY", item, "http://[::1]:8/dav/calendars/cal1/v.ics"),
        201
    );
    assert_eq!(status("COPY", item, item), 403);
    assert_eq!(
        status(
            "COPY",
            "/dav/calendars/cal1/none.ics",
            "/dav/calendars/cal1/x.ics"
        ),
        404
    );
    let no_destination = handle(
        &repo,
        &Request {
            method: "COPY".into(),
            path: item.into(),
            ..Default::default()
        },
    );
    assert_eq!(no_destination.status, 400);

    // A lock on where it goes, or on where it was, holds it back.
    let lock = r#"<d:lockinfo xmlns:d="DAV:"><d:lockscope><d:exclusive/></d:lockscope><d:locktype><d:write/></d:locktype></d:lockinfo>"#;
    let taken = ask(&repo.as_app("bo"), "LOCK", item, None, lock);
    assert_eq!(taken.status, 200);
    assert_eq!(status("MOVE", item, "/dav/calendars/cal1/x.ics"), 423);
    assert_eq!(status("COPY", item, "/dav/calendars/cal1/x.ics"), 201);
    // Moved away by its holder, its lock goes.
    let token = taken
        .headers
        .iter()
        .find(|(n, _)| *n == "Lock-Token")
        .unwrap()
        .1
        .clone();
    let r = handle(
        &repo.as_app("bo"),
        &Request {
            method: "MOVE".into(),
            path: item.into(),
            destination: Some("/dav/calendars/cal1/y.ics".into()),
            if_header: Some(format!("({token})")),
            ..Default::default()
        },
    );
    assert_eq!(r.status, 201, "{}", body(&r));
    assert!(repo.locks().on(item).is_empty());

    repo.0.lock().unwrap().read_only = true;
    assert_eq!(
        status(
            "COPY",
            "/dav/calendars/cal1/x.ics",
            "/dav/calendars/cal1/z.ics"
        ),
        403
    );
}

#[test]
fn bindings_put_one_item_in_several_collections() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    second_calendar(&repo);
    let bind = |segment: &str, href: &str| {
        ask(
            &repo,
            "BIND",
            "/dav/calendars/cal2/",
            None,
            &format!(
                r#"<D:bind xmlns:D="DAV:"><D:segment>{segment}</D:segment><D:href>{href}</D:href></D:bind>"#
            ),
        )
    };
    let r = bind("also.ics", "http://localhost/dav/calendars/cal1/e1.ics");
    assert_eq!(r.status, 201, "{}", body(&r));
    assert_eq!(
        body(&ask(&repo, "GET", "/dav/calendars/cal2/also.ics", None, "")),
        EVENT
    );
    let ids = r#"<d:propfind xmlns:d="DAV:"><d:prop><d:resource-id/><d:parent-set/></d:prop></d:propfind>"#;
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal2/also.ics",
        Some(0),
        ids,
    ));
    assert!(
        b.contains("<d:resource-id><d:href>urn:test:cal1/e1.ics</d:href>"),
        "{b}"
    );
    assert!(b.contains(
        "<d:parent><d:href>/dav/calendars/cal1/</d:href><d:segment>e1.ics</d:segment></d:parent>"
    ));
    assert!(b.contains(
        "<d:parent><d:href>/dav/calendars/cal2/</d:href><d:segment>also.ics</d:segment></d:parent>"
    ));

    // Refused: a name not taken, nothing to bind, into its own collection,
    // over a name without Overwrite.
    assert!(body(&bind("bad name", "/dav/calendars/cal1/e1.ics")).contains("name-allowed"));
    assert!(body(&bind("x.ics", "/dav/calendars/cal1/none.ics")).contains("bind-source-exists"));
    assert!(body(&bind("x.ics", "/dav/calendars/cal1/")).contains("binding-allowed"));
    let into_own = ask(
        &repo,
        "BIND",
        "/dav/calendars/cal1/",
        None,
        r#"<D:bind xmlns:D="DAV:"><D:segment>x.ics</D:segment><D:href>/dav/calendars/cal1/e1.ics</D:href></D:bind>"#,
    );
    assert!(body(&into_own).contains("binding-allowed"));
    let over = handle(
        &repo,
        &Request {
            method: "BIND".into(),
            path: "/dav/calendars/cal2/".into(),
            overwrite: Some("F".into()),
            body: br#"<D:bind xmlns:D="DAV:"><D:segment>also.ics</D:segment><D:href>/dav/calendars/cal1/e1.ics</D:href></D:bind>"#.to_vec(),
            ..Default::default()
        },
    );
    assert_eq!(over.status, 412);

    // REBIND moves the binding; UNBIND takes it away, the item stays.
    let rebound = ask(
        &repo,
        "REBIND",
        "/dav/calendars/cal2/",
        None,
        r#"<D:rebind xmlns:D="DAV:"><D:segment>now.ics</D:segment><D:href>/dav/calendars/cal2/also.ics</D:href></D:rebind>"#,
    );
    assert_eq!(rebound.status, 201, "{}", body(&rebound));
    assert_eq!(
        ask(&repo, "GET", "/dav/calendars/cal2/also.ics", None, "").status,
        404
    );
    let unbind = |segment: &str| {
        ask(
            &repo,
            "UNBIND",
            "/dav/calendars/cal2/",
            None,
            &format!(r#"<D:unbind xmlns:D="DAV:"><D:segment>{segment}</D:segment></D:unbind>"#),
        )
        .status
    };
    assert_eq!(unbind("now.ics"), 200);
    assert_eq!(unbind("now.ics"), 404);
    assert_eq!(
        ask(&repo, "GET", "/dav/calendars/cal1/e1.ics", None, "").status,
        200
    );
    assert_eq!(
        ask(&repo, "BIND", "/dav/calendars/cal2/", None, "<x/>").status,
        400
    );
    assert_eq!(
        ask(&repo, "BIND", "/dav/calendars/cal1/e1.ics", None, "").status,
        403
    );
}
