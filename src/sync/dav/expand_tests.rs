use super::*;

const WANTED: [Wanted; 2] = [
    Wanted {
        name: "group-member-set",
        namespace: "DAV:",
        properties: &[("displayname", "DAV:")],
    },
    Wanted {
        name: "calendar-proxy-read-for",
        namespace: "http://calendarserver.org/ns/",
        properties: &[],
    },
];

type Found = Vec<Option<Expansion<(String, String)>>>;

fn names(text: &str) -> Result<Found> {
    parse_answer(text, &WANTED, |href, node| {
        let name = node
            .descendants()
            .find(|n| n.tag_name().name() == "displayname")
            .and_then(|n| n.text())
            .unwrap_or_default();
        Some((href.to_owned(), name.to_owned()))
    })
}

#[test]
fn the_request_names_each_property_and_what_to_return() {
    let body = body(&WANTED);
    assert!(body.starts_with(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:expand-property xmlns:d=\"DAV:\">"
    ));
    assert!(body.contains("<d:property name=\"group-member-set\" namespace=\"DAV:\"><d:property name=\"displayname\" namespace=\"DAV:\"/></d:property>"));
    assert!(body.contains("<d:property name=\"calendar-proxy-read-for\" namespace=\"http://calendarserver.org/ns/\"></d:property>"));
    assert!(body.ends_with("</d:expand-property>"));
}

#[test]
fn expanded_hrefs_and_ones_left_as_they_were_are_read() -> Result<()> {
    let found = names(
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:response><d:href>/g/</d:href>\
         <d:propstat><d:prop><d:group-member-set>\
         <d:response><d:href>/p/bo/</d:href><d:propstat><d:prop><d:displayname>Bo</d:displayname></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>\
         <d:href>/p/cy/</d:href><d:href>/p/cy/</d:href>\
         <d:response><d:propstat><d:prop><d:displayname>No href</d:displayname></d:prop></d:propstat></d:response>\
         </d:group-member-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>\
         <d:propstat><d:prop><cs:calendar-proxy-read-for/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat>\
         </d:response></d:multistatus>",
    )?;
    let members = found[0].as_ref().expect("the members are there");
    assert_eq!(members.expanded, [("/p/bo/".to_owned(), "Bo".to_owned())]);
    assert_eq!(members.unexpanded, ["/p/cy/"]);
    assert!(found[1].is_none(), "a 404 property names no one");
    Ok(())
}

#[test]
fn a_property_in_another_namespace_isnt_taken() -> Result<()> {
    let found = names(
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:x=\"urn:x\"><d:response><d:href>/g/</d:href><d:propstat><d:prop>\
         <x:group-member-set><d:href>/p/bo/</d:href></x:group-member-set>\
         </d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>",
    )?;
    assert!(found.iter().all(Option::is_none));
    Ok(())
}

#[test]
fn an_answer_without_a_response_fails() {
    assert!(names("<d:multistatus xmlns:d=\"DAV:\"/>").is_err());
    assert!(names("<d:error xmlns:d=\"DAV:\"/>").is_err());
    assert!(names("not xml").is_err());
}

#[test]
fn a_huge_property_is_cut() -> Result<()> {
    let hrefs: String = (0..MAX_EXPANDED + 50)
        .map(|i| format!("<d:href>/p/{i}/</d:href>"))
        .collect();
    let found = names(&format!(
        "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/g/</d:href><d:propstat><d:prop><d:group-member-set>{hrefs}</d:group-member-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"
    ))?;
    assert_eq!(
        found[0].as_ref().map(|e| e.unexpanded.len()),
        Some(MAX_EXPANDED)
    );
    Ok(())
}
