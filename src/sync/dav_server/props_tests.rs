// PROPPATCH: names and colours changed at the account, other properties
// kept as given and read back, protected ones refused, all or nothing.
use super::super::tests::{EVENT, Repo, ask, body};
use super::*;

fn patch(repo: &Repo, path: &str, xml: &str) -> Response {
    ask(repo, "PROPPATCH", path, None, xml)
}

#[test]
fn names_colours_and_dead_properties_are_set_and_read_back() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let set = r##"<?xml version="1.0"?>
<d:propertyupdate xmlns:d="DAV:" xmlns:ic="http://apple.com/ns/ical/" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:x="urn:example">
  <d:set><d:prop>
    <d:displayname>Home &amp; garden</d:displayname>
    <ic:calendar-color>#ff8800ff</ic:calendar-color>
    <c:calendar-description xml:lang="en">Plants</c:calendar-description>
    <x:tags><x:tag x:weight="2">green</x:tag><plain>bare</plain></x:tags>
    <ic:calendar-order>7</ic:calendar-order>
  </d:prop></d:set>
</d:propertyupdate>"##;
    let r = patch(&repo, "/dav/calendars/cal1/", set);
    assert_eq!(r.status, 207, "{}", body(&r));
    let b = body(&r);
    assert!(b.contains("HTTP/1.1 200 OK") && !b.contains("424"), "{b}");

    let find = r#"<d:propfind xmlns:d="DAV:" xmlns:ic="http://apple.com/ns/ical/" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:x="urn:example"><d:prop><d:displayname/><ic:calendar-color/><c:calendar-description/><x:tags/><ic:calendar-order/></d:prop></d:propfind>"#;
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        find,
    ));
    assert!(
        b.contains("<d:displayname>Home &amp; garden</d:displayname>"),
        "{b}"
    );
    assert!(b.contains("<ic:calendar-color>#FF8800</ic:calendar-color>"));
    assert!(b.contains(
        "<y:calendar-description xmlns:y=\"urn:ietf:params:xml:ns:caldav\">Plants</y:calendar-description>"
    ));
    assert!(
        b.contains("<y:tags xmlns:y=\"urn:example\"><p0:tag xmlns:p0=\"urn:example\" xmlns:a0x0=\"urn:example\" a0x0:weight=\"2\">green</p0:tag><plain>bare</plain></y:tags>"),
        "{b}"
    );
    // What the app set wins over Picacho's order.
    assert!(b.contains(">7</y:calendar-order>") && !b.contains(">3<"));
    // Dead properties come with allprop too, and parse as XML.
    let all = body(&ask(&repo, "PROPFIND", "/dav/calendars/cal1/", Some(0), ""));
    assert!(all.contains("calendar-description") && all.contains("<d:resourcetype>"));
    roxmltree::Document::parse(&all).expect("well-formed");

    // Removed, it's gone; removing what isn't there is fine.
    let remove = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:x="urn:example"><d:remove><d:prop><x:tags/><x:never/></d:prop></d:remove></d:propertyupdate>"#;
    assert_eq!(patch(&repo, "/dav/calendars/cal1/", remove).status, 207);
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        find,
    ));
    assert!(!b.contains(">green<"));

    // Items keep theirs, and their display names are theirs to set.
    let item = r#"<d:propertyupdate xmlns:d="DAV:"><d:set><d:prop><d:displayname>Lunch</d:displayname></d:prop></d:set></d:propertyupdate>"#;
    assert_eq!(patch(&repo, "/dav/calendars/cal1/e1.ics", item).status, 207);
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(1),
        r#"<d:propfind xmlns:d="DAV:"><d:prop><d:displayname/></d:prop></d:propfind>"#,
    ));
    assert!(
        b.contains("<y:displayname xmlns:y=\"DAV:\">Lunch</y:displayname>"),
        "{b}"
    );
    assert_eq!(
        patch(&repo, "/dav/calendars/cal1/none.ics", item).status,
        404
    );
}

#[test]
fn one_refused_refuses_them_all() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let mixed = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:x="urn:example"><d:set><d:prop><x:a>1</x:a><d:getetag>"x"</d:getetag><d:displayname>Renamed</d:displayname></d:prop></d:set></d:propertyupdate>"#;
    let r = patch(&repo, "/dav/calendars/cal1/", mixed);
    let b = body(&r);
    assert_eq!(r.status, 207);
    assert!(b.contains("403 Forbidden") && b.contains("cannot-modify-protected-property"));
    assert!(b.contains("424 Failed Dependency"));
    assert!(repo.0.lock().unwrap().dead.is_empty(), "nothing kept");
    assert!(repo.0.lock().unwrap().titles.is_empty(), "nothing renamed");

    // The account refusing a name refuses the rest, and keeps nothing.
    let refused = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:x="urn:example"><d:set><d:prop><x:a>1</x:a><d:displayname>Refused</d:displayname></d:prop></d:set></d:propertyupdate>"#;
    let b = body(&patch(&repo, "/dav/calendars/cal1/", refused));
    assert!(b.contains("403") && b.contains("424"), "{b}");
    assert!(repo.0.lock().unwrap().dead.is_empty());

    // An empty name, a colour that isn't one: 409.
    let bad = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:ic="http://apple.com/ns/ical/"><d:set><d:prop><d:displayname> </d:displayname><ic:calendar-color>red</ic:calendar-color></d:prop></d:set></d:propertyupdate>"#;
    assert!(body(&patch(&repo, "/dav/calendars/cal1/", bad)).contains("409 Conflict"));
    // Too large to keep.
    let big = format!(
        r#"<d:propertyupdate xmlns:d="DAV:" xmlns:x="urn:example"><d:set><d:prop><x:a>{}</x:a></d:prop></d:set></d:propertyupdate>"#,
        "a".repeat(MAX_PROP_VALUE + 1)
    );
    assert!(body(&patch(&repo, "/dav/calendars/cal1/", &big)).contains("507"));
    let deep = format!(
        r#"<d:propertyupdate xmlns:d="DAV:" xmlns:x="urn:example"><d:set><d:prop><x:a>{}{}</x:a></d:prop></d:set></d:propertyupdate>"#,
        "<x:b>".repeat(MAX_XML_DEPTH + 1),
        "</x:b>".repeat(MAX_XML_DEPTH + 1)
    );
    assert!(body(&patch(&repo, "/dav/calendars/cal1/", &deep)).contains("507"));

    // Not XML, not a propertyupdate, a DTD, read-only, elsewhere.
    assert_eq!(patch(&repo, "/dav/calendars/cal1/", "<x").status, 400);
    assert_eq!(
        patch(
            &repo,
            "/dav/calendars/cal1/",
            "<d:propfind xmlns:d=\"DAV:\"/>"
        )
        .status,
        400
    );
    let dtd = r#"<!DOCTYPE d [<!ENTITY e "x">]><d:propertyupdate xmlns:d="DAV:"/>"#;
    assert_eq!(patch(&repo, "/dav/calendars/cal1/", dtd).status, 400);
    assert_eq!(patch(&repo, "/dav/", mixed).status, 403);
    repo.0.lock().unwrap().read_only = true;
    assert_eq!(patch(&repo, "/dav/calendars/cal1/", mixed).status, 403);
}

#[test]
fn dead_properties_are_written_back_as_xml_that_stands_alone() {
    let text = r#"<r xmlns="urn:a" xmlns:b="urn:b"><b:x xml:lang="fr" b:y="1 &amp; 2">t&lt;</b:x>tail<n xmlns="">bare</n></r>"#;
    let doc = roxmltree::Document::parse(text).unwrap();
    let inner = inner_xml(doc.root_element(), 1024).unwrap();
    let wrapped = format!("<w>{inner}</w>");
    let again = roxmltree::Document::parse(&wrapped).expect("parses on its own");
    let x = again.root_element().first_element_child().unwrap();
    assert!(x.has_tag_name(("urn:b", "x")));
    assert_eq!(x.attribute(("urn:b", "y")), Some("1 & 2"));
    assert_eq!(
        x.attribute(("http://www.w3.org/XML/1998/namespace", "lang")),
        Some("fr")
    );
    assert_eq!(x.text(), Some("t<"));
    assert!(wrapped.contains("tail"));
    let n = again.root_element().last_element_child().unwrap();
    assert_eq!(n.tag_name().namespace(), None);
    assert!(inner_xml(doc.root_element(), 10).is_none(), "bounded");
}
