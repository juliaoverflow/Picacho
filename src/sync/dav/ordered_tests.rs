use super::super::{Busy, Seen, test_server};
use super::*;
use crate::sync::{caldav, carddav, trust};

const MULTISTATUS: &str = "207 Multi-Status";

fn tls() -> trust::Tls {
    trust::Tls::new(native_tls::TlsConnector::new().unwrap())
}
fn client() -> Client {
    Client::new("ana", "secret", tls()).unwrap()
}
fn url(text: &str) -> url::Url {
    url::Url::parse(text).unwrap()
}
/// A listed resource with `props` found, and `missing` in a 404 propstat.
fn listed(href: &str, props: &str, missing: &str) -> String {
    format!(
        "<d:response><d:href>{href}</d:href><d:propstat><d:prop>{props}</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat><d:propstat><d:prop>{missing}</d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat></d:response>"
    )
}
fn calendar(href: &str, more: &str) -> String {
    listed(
        href,
        &format!("<d:resourcetype><d:collection/><c:calendar/></d:resourcetype>{more}"),
        "<d:ordering-type/>",
    )
}
fn home(href: &str, kind: &str) -> String {
    listed(
        href,
        &format!(
            "<d:resourcetype><d:collection/></d:resourcetype><d:ordering-type>{kind}</d:ordering-type>"
        ),
        "",
    )
}
fn listing(responses: &[String]) -> String {
    format!(
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\" xmlns:a=\"http://apple.com/ns/ical/\">{}</d:multistatus>",
        responses.concat()
    )
}
/// The calendars found in a home listed as `responses`: each one's path
/// and the path of the ordered home it's in.
fn calendars(responses: Vec<String>) -> Vec<(String, String)> {
    let (port, handle) = test_server(1, move |method, path, body| {
        assert_eq!((method, path), ("PROPFIND", "/cal/ana/"));
        assert!(body.contains("<d:ordering-type/>"), "{body}");
        (MULTISTATUS, listing(&responses))
    });
    let server = caldav::Server {
        url: format!("http://127.0.0.1:{port}/cal/ana/"),
        user: "ana".into(),
        ..Default::default()
    };
    let found = caldav::calendars(&server, "secret", tls()).unwrap();
    handle.join().unwrap();
    let base = format!("http://127.0.0.1:{port}");
    found
        .into_iter()
        .map(|c| (c.href.replace(&base, ""), c.ordered_home.replace(&base, "")))
        .collect()
}
fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect()
}

/// §8: an ordered home lists its members in its order, which is kept;
/// §4.1.1: one without the property, or `DAV:unordered`, isn't ordered.
#[test]
fn an_ordered_homes_calendars_are_known_by_it() {
    let two = || [calendar("/cal/ana/z/", ""), calendar("/cal/ana/a/", "")];
    let with = |first: String| {
        let mut all = vec![first];
        all.extend(two());
        all
    };
    let ordered = pairs(&[("/cal/ana/z/", "/cal/ana/"), ("/cal/ana/a/", "/cal/ana/")]);
    let unordered = pairs(&[("/cal/ana/z/", ""), ("/cal/ana/a/", "")]);
    for kind in [
        "<d:href>DAV:custom</d:href>",
        "<d:href> http://example.org/by-hand.html </d:href>",
    ] {
        assert_eq!(calendars(with(home("/cal/ana/", kind))), ordered, "{kind}");
    }
    let long = format!(
        "<d:href>http://example.org/{}</d:href>",
        "a".repeat(MAX_ORDERING_TYPE)
    );
    for kind in [
        "<d:href>DAV:unordered</d:href>",
        "<d:href>dav:unordered</d:href>",
        "<d:href/>",
        "",
        "DAV:custom",
        &long,
    ] {
        assert_eq!(
            calendars(with(home("/cal/ana/", kind))),
            unordered,
            "{kind}"
        );
    }
    // A home written without its last slash.
    let bare = home("/cal/ana", "<d:href>DAV:custom</d:href>");
    assert_eq!(calendars(with(bare)), ordered);
    // Not listed, not known to the server, or another namespace's.
    assert_eq!(calendars(two().into()), unordered);
    let missing = listed(
        "/cal/ana/",
        "",
        "<d:ordering-type><d:href>DAV:custom</d:href></d:ordering-type>",
    );
    assert_eq!(calendars(with(missing)), unordered);
    let other = listed(
        "/cal/ana/",
        "<a:ordering-type><d:href>DAV:custom</d:href></a:ordering-type>",
        "",
    );
    assert_eq!(calendars(with(other)), unordered);
    // Another origin's home is never one to write to.
    let elsewhere = home("http://127.0.0.1:1/cal/ana/", "<d:href>DAV:custom</d:href>");
    assert_eq!(calendars(with(elsewhere)), unordered);
}

/// `calendar-order` wins where a calendar has it; the rest follow in the
/// home's order.
#[test]
fn calendar_order_comes_before_the_homes() {
    let order = |n: i32| format!("<a:calendar-order>{n}</a:calendar-order>");
    let paths = |orders: [&str; 4]| -> Vec<String> {
        let mut all = vec![home("/cal/ana/", "<d:href>DAV:custom</d:href>")];
        for (name, order) in ["d", "c", "b", "a"].iter().zip(orders) {
            all.push(calendar(&format!("/cal/ana/{name}/"), order));
        }
        calendars(all)
            .into_iter()
            .map(|(path, _)| path.replace("/cal/ana/", "").replace('/', ""))
            .collect()
    };
    assert_eq!(paths([""; 4]), ["d", "c", "b", "a"]);
    assert_eq!(paths(["", &order(2), "", &order(1)]), ["a", "c", "d", "b"]);
    assert_eq!(
        paths([&order(4), &order(3), &order(2), &order(1)]),
        ["a", "b", "c", "d"]
    );
}

/// Address books are listed in their home's order too, and by address
/// where it has none.
#[test]
fn address_books_keep_their_homes_order() -> Result<()> {
    for (kind, places, shown) in [
        ("DAV:custom", [Some(0), Some(1)], ["z", "a"]),
        ("DAV:unordered", [None, None], ["a", "z"]),
    ] {
        let (port, handle) = test_server(3, move |method, path, _| match (method, path) {
            ("PROPFIND", "/ab/") => (
                MULTISTATUS,
                listing(&[
                    home("/ab/", &format!("<d:href>{kind}</d:href>")),
                    listed(
                        "/ab/z/",
                        "<d:resourcetype><d:collection/><r:addressbook/></d:resourcetype>",
                        "",
                    ),
                    listed(
                        "/ab/a/",
                        "<d:resourcetype><d:collection/><r:addressbook/></d:resourcetype>",
                        "",
                    ),
                ]),
            ),
            ("REPORT", _) => (MULTISTATUS, listing(&[])),
            _ => ("404 Not Found", String::new()),
        });
        let mut server = carddav::Server {
            url: format!("http://127.0.0.1:{port}/ab/"),
            user: "ana".into(),
            ..Default::default()
        };
        // Cards known: the principal isn't asked for its directories.
        let known = [carddav::Card::default()];
        server.books = carddav::fetch_changes(&server, "secret", tls(), &known)?.books;
        handle.join().unwrap();
        let at = |name: &str| format!("http://127.0.0.1:{port}/ab/{name}/");
        assert_eq!(
            [server.books[&at("z")].place, server.books[&at("a")].place],
            places
        );
        let order: Vec<&String> = server.books_in_order().iter().map(|(h, _)| *h).collect();
        assert_eq!(order, [&at(shown[0]), &at(shown[1])]);
    }
    Ok(())
}

#[test]
fn a_segment_is_a_direct_members_alone() {
    let home = url("https://dav.example/cal/ana%40x.example/");
    let segment = |member: &str| segment_in(&home, &url(member)).map(str::to_owned);
    for (member, want) in [
        ("https://dav.example/cal/ana%40x.example/work/", "work"),
        ("https://dav.example/cal/ana@x.example/work", "work"),
        (
            "https://dav.example:443/cal/ana%40x.example/a&b's/",
            "a&b's",
        ),
        (
            "https://dav.example/cal/ana%40x.example/a b é/",
            "a%20b%20%C3%A9",
        ),
        (
            "https://dav.example/cal/ana%40x.example/100%25;v=1/",
            "100%25;v=1",
        ),
    ] {
        assert_eq!(segment(member).as_deref(), Some(want), "{member}");
    }
    let long = format!(
        "https://dav.example/cal/ana%40x.example/{}/",
        "a".repeat(MAX_SEGMENT + 1)
    );
    for member in [
        "https://dav.example/cal/ana%40x.example/",
        "https://dav.example/cal/ana%40x.example",
        "https://dav.example/cal/ana%40x.example//",
        "https://dav.example/cal/ana%40x.example/work/more/",
        "https://dav.example/cal/ana%40x.example/../bo/work/",
        "https://dav.example/cal/ana%40x.example/%2e%2e/",
        "https://dav.example/cal/ana%40x.example/a%2Fb/",
        "https://dav.example/cal/ana%40x.example/a%0Ab/",
        "https://dav.example/cal/ana%40x.example/work/?x=1",
        "https://dav.example/cal/ana%40x.example/work/#x",
        "https://dav.example/cal/ana%40x.example2/work/",
        "https://dav.example/cal/bo/work/",
        "https://dav.example:8443/cal/ana%40x.example/work/",
        "https://evil.example/cal/ana%40x.example/work/",
        "http://dav.example/cal/ana%40x.example/work/",
        &long,
    ] {
        assert_eq!(segment(member), None, "{member}");
    }
    // A home written without its last slash, and a server's root.
    let bare = url("https://dav.example/cal/ana");
    let work = url("https://dav.example/cal/ana/work/");
    assert_eq!(segment_in(&bare, &work), Some("work"));
    let work = url("https://dav.example/work/");
    assert_eq!(
        segment_in(&url("https://dav.example/"), &work),
        Some("work")
    );
}

#[test]
fn an_orderpatch_names_each_move_in_turn() {
    let home = url("https://dav.example/cal/");
    let (a, b, c) = (
        url("https://dav.example/cal/a&b/"),
        url("https://dav.example/cal/b<c/"),
        url("https://dav.example/cal/c"),
    );
    assert_eq!(
        order_body(&home, &[(&a, Place::Before(&b)), (&c, Place::After(&a))]).unwrap(),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:orderpatch xmlns:d=\"DAV:\">\
         <d:order-member><d:segment>a&amp;b</d:segment><d:position><d:before><d:segment>b%3Cc</d:segment></d:before></d:position></d:order-member>\
         <d:order-member><d:segment>c</d:segment><d:position><d:after><d:segment>a&amp;b</d:segment></d:after></d:position></d:order-member>\
         </d:orderpatch>"
    );
    let outside = url("https://dav.example/shared/d/");
    assert_eq!(order_body(&home, &[]), None);
    assert_eq!(order_body(&home, &[(&a, Place::After(&a))]), None);
    assert_eq!(order_body(&home, &[(&outside, Place::After(&a))]), None);
    assert_eq!(order_body(&home, &[(&a, Place::Before(&outside))]), None);
    let many = vec![(&a, Place::After(&b)); MAX_ORDER_MEMBERS + 1];
    assert_eq!(order_body(&home, &many), None);
    assert!(order_body(&home, &many[1..]).is_some());
}

/// Asks a home of `classes` to reorder, its ORDERPATCH answered with
/// `answer`: what came of it, and the requests.
fn reordered(
    classes: &'static str,
    answer: (&'static str, &str),
    count: usize,
) -> (Result<Reordered>, Seen) {
    let (status, body) = (answer.0, answer.1.to_owned());
    let (port, handle) = test_server(count, move |method, path, _| match (method, path) {
        ("OPTIONS", "/cal/") => ("200 OK", classes.to_owned()),
        ("ORDERPATCH", "/cal/") => (status, body.clone()),
        _ => ("200 OK", String::new()),
    });
    let at = |p: &str| url(&format!("http://127.0.0.1:{port}{p}"));
    let (home, a, b) = (at("/cal/"), at("/cal/a/"), at("/cal/b/"));
    let result = client().reorder(&home, &[(&b, Place::Before(&a))]);
    (result, handle.join().unwrap())
}

#[test]
fn a_servers_answer_says_whether_the_order_was_kept() {
    let ordered = "DAV: 1, 2, Ordered-Collections, calendar-access";
    let failed = |status: &str| {
        format!(
            "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/cal/b/</d:href><d:status>HTTP/1.1 {status}</d:status><d:responsedescription><d:error><d:segment-must-identify-member/></d:error></d:responsedescription></d:response></d:multistatus>"
        )
    };
    let precondition =
        "<d:error xmlns:d=\"DAV:\"><d:collection-must-be-ordered/></d:error>".to_owned();
    for (status, body, want) in [
        ("200 OK", String::new(), Reordered::Kept),
        (
            "200 OK",
            "<d:orderpatch-response xmlns:d=\"DAV:\"/>".into(),
            Reordered::Kept,
        ),
        ("204 No Content", String::new(), Reordered::Kept),
        (MULTISTATUS, failed("200 OK"), Reordered::Kept),
        (MULTISTATUS, failed("403 Forbidden"), Reordered::Refused),
        (MULTISTATUS, failed("423 Locked"), Reordered::Locked),
        (MULTISTATUS, "not XML".into(), Reordered::Refused),
        ("403 Forbidden", precondition.clone(), Reordered::Refused),
        ("409 Conflict", precondition, Reordered::Refused),
        ("404 Not Found", String::new(), Reordered::Refused),
        ("405 Method Not Allowed", String::new(), Reordered::Refused),
        ("412 Precondition Failed", String::new(), Reordered::Refused),
        ("423 Locked", String::new(), Reordered::Locked),
        (
            "500 Internal Server Error",
            String::new(),
            Reordered::Refused,
        ),
        ("501 Not Implemented", String::new(), Reordered::Refused),
        (
            "302 Found",
            "https://elsewhere.example/cal/".into(),
            Reordered::Refused,
        ),
    ] {
        let (result, seen) = reordered(ordered, (status, &body), 2);
        assert_eq!(result.unwrap(), want, "{status} {body}");
        assert_eq!(seen[1].0, "ORDERPATCH");
        assert!(!seen[1].2.contains("ordering-type"), "{}", seen[1].2);
    }
    // Another address on the same host isn't this home.
    let (result, seen) = reordered(ordered, ("302 Found", "/other/"), 3);
    assert_eq!(result.unwrap(), Reordered::Refused);
    assert_eq!(seen[2].1, "/other/");
    // A server out of reach for now refused nothing.
    let (result, _) = reordered(ordered, ("503 Service Unavailable", ""), 2);
    assert!(result.unwrap_err().is::<Busy>());
    let (result, _) = reordered(ordered, ("502 Bad Gateway", ""), 2);
    assert!(result.unwrap_err().is::<Answered>());
}

/// §10: each home says for itself whether it can be ordered.
#[test]
fn a_home_without_the_class_gets_no_orderpatch() {
    let (result, seen) = reordered("DAV: 1, 2, calendar-access", ("200 OK", ""), 1);
    assert_eq!(result.unwrap(), Reordered::Refused);
    assert_eq!(seen[0].0, "OPTIONS");
    // Nor is one asked at all to move what isn't in it.
    let (home, member) = (url("http://127.0.0.1:1/cal/"), url("http://127.0.0.1:1/x/"));
    let result = client().reorder(&home, &[(&member, Place::Before(&home))]);
    assert_eq!(result.unwrap(), Reordered::Refused);
}
