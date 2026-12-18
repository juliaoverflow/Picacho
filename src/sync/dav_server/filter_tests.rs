// Query filters read from XML and applied to items: components and
// properties there or not, text by collation, time ranges over repeats,
// tasks, notes and alarms, and filters refused.
use super::*;

const CAL: &str = r#"xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav""#;
const CARD_NS: &str = r#"xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav""#;

fn cal_filter(inner: &str) -> Result<Option<CompFilter>, Refusal> {
    let xml = format!(
        r#"<c:calendar-query {CAL}><d:prop><d:getetag/></d:prop><c:filter><c:comp-filter name="VCALENDAR">{inner}</c:comp-filter></c:filter></c:calendar-query>"#
    );
    let doc = roxmltree::Document::parse(&xml).unwrap();
    calendar(doc.root_element())
}

fn matches(inner: &str, text: &str) -> bool {
    matches_in(inner, text, &Clock::Zone(chrono_tz::UTC))
}

fn matches_in(inner: &str, text: &str, k: &Clock) -> bool {
    calendar_matches(&cal_filter(inner).unwrap().unwrap(), text, k)
}

fn clock(inner: &str, calendar_zone: &str) -> Result<Clock, Refusal> {
    let xml = format!(r#"<c:calendar-query {CAL}>{inner}</c:calendar-query>"#);
    let doc = roxmltree::Document::parse(&xml).unwrap();
    Clock::of_query(doc.root_element(), calendar_zone)
}

fn range(comp: &str, start: &str, end: &str) -> String {
    format!(
        r#"<c:comp-filter name="{comp}"><c:time-range start="{start}" end="{end}"/></c:comp-filter>"#
    )
}

fn ics(body: &str) -> String {
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{body}END:VCALENDAR\r\n")
}

const DEC: (&str, &str) = ("20261201T000000Z", "20270101T000000Z");

#[test]
fn repeating_events_match_by_their_repeats() {
    let weekly = ics(
        "BEGIN:VEVENT\r\nUID:w\r\nDTSTART:20250106T100000Z\r\nDTEND:20250106T110000Z\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nEND:VEVENT\r\n",
    );
    assert!(matches(
        &range("VEVENT", "20250120T000000Z", "20250121T000000Z"),
        &weekly
    ));
    assert!(
        !matches(&range("VEVENT", DEC.0, DEC.1), &weekly),
        "its repeats ended in January 2025"
    );
    assert!(
        !matches(
            &range("VEVENT", "20250107T000000Z", "20250113T000000Z"),
            &weekly
        ),
        "between two repeats"
    );
    // A repeat left out, and one moved elsewhere, don't fall where they were.
    let changed = ics(concat!(
        "BEGIN:VEVENT\r\nUID:x\r\nDTSTART:20250106T100000Z\r\nDTEND:20250106T110000Z\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nEXDATE:20250113T100000Z\r\nEND:VEVENT\r\n",
        "BEGIN:VEVENT\r\nUID:x\r\nRECURRENCE-ID:20250120T100000Z\r\nDTSTART:20250301T100000Z\r\nDTEND:20250301T110000Z\r\nEND:VEVENT\r\n",
    ));
    assert!(!matches(
        &range("VEVENT", "20250113T000000Z", "20250114T000000Z"),
        &changed
    ));
    assert!(!matches(
        &range("VEVENT", "20250120T000000Z", "20250121T000000Z"),
        &changed
    ));
    assert!(matches(
        &range("VEVENT", "20250301T000000Z", "20250302T000000Z"),
        &changed
    ));
    assert!(matches(
        &range("VEVENT", "20250127T000000Z", "20250128T000000Z"),
        &changed
    ));
    // Dates set apart (RDATE), in a zone.
    let dates = ics(
        "BEGIN:VEVENT\r\nUID:r\r\nDTSTART;TZID=Europe/Berlin:20250106T100000\r\nDURATION:PT1H\r\nRDATE;TZID=Europe/Berlin:20261215T100000\r\nEND:VEVENT\r\n",
    );
    assert!(matches(&range("VEVENT", DEC.0, DEC.1), &dates));
    assert!(
        !matches(&range("VEVENT", "20261215T100000Z", DEC.1), &dates),
        "09:00 UTC"
    );
    // A rule no expander reads: not left out.
    let odd = ics(
        "BEGIN:VEVENT\r\nUID:o\r\nDTSTART:20250106T100000Z\r\nRRULE:FREQ=SOMETIMES\r\nEND:VEVENT\r\n",
    );
    assert!(matches(&range("VEVENT", DEC.0, DEC.1), &odd));
}

#[test]
fn tasks_and_notes_match_by_the_rfc_s_table() {
    let due = ics("BEGIN:VTODO\r\nUID:t\r\nDUE:20261210T120000Z\r\nEND:VTODO\r\n");
    assert!(matches(&range("VTODO", DEC.0, DEC.1), &due));
    assert!(!matches(
        &range("VTODO", "20270101T000000Z", "20270201T000000Z"),
        &due
    ));
    let undated = ics("BEGIN:VTODO\r\nUID:u\r\nSUMMARY:Stamps\r\nEND:VTODO\r\n");
    assert!(matches(&range("VTODO", DEC.0, DEC.1), &undated));
    let done = ics("BEGIN:VTODO\r\nUID:d\r\nCOMPLETED:20250101T000000Z\r\nEND:VTODO\r\n");
    assert!(!matches(&range("VTODO", DEC.0, DEC.1), &done));
    let monthly = ics(
        "BEGIN:VTODO\r\nUID:m\r\nDTSTART:20250105T090000Z\r\nDUE:20250105T100000Z\r\nRRULE:FREQ=MONTHLY\r\nEND:VTODO\r\n",
    );
    assert!(matches(
        &range("VTODO", "20261205T000000Z", "20261206T000000Z"),
        &monthly
    ));
    assert!(!matches(
        &range("VTODO", "20261210T000000Z", "20261220T000000Z"),
        &monthly
    ));

    let note = ics("BEGIN:VJOURNAL\r\nUID:j\r\nDTSTART;VALUE=DATE:20261224\r\nEND:VJOURNAL\r\n");
    assert!(matches(
        &range("VJOURNAL", "20261224T120000Z", DEC.1),
        &note
    ));
    assert!(!matches(
        &range("VJOURNAL", "20261225T000000Z", DEC.1),
        &note
    ));
    let dateless = ics("BEGIN:VJOURNAL\r\nUID:k\r\nSUMMARY:Idea\r\nEND:VJOURNAL\r\n");
    assert!(!matches(&range("VJOURNAL", DEC.0, DEC.1), &dateless));
    let daily = ics(
        "BEGIN:VJOURNAL\r\nUID:l\r\nDTSTART:20250101T080000Z\r\nRRULE:FREQ=DAILY\r\nEND:VJOURNAL\r\n",
    );
    assert!(matches(
        &range("VJOURNAL", "20261224T000000Z", "20261225T000000Z"),
        &daily
    ));
    assert!(!matches(
        &range("VJOURNAL", "20241224T000000Z", "20241225T000000Z"),
        &daily
    ));
}

#[test]
fn alarms_match_by_when_they_go_off() {
    let event = ics(
        "BEGIN:VEVENT\r\nUID:a\r\nDTSTART:20261210T100000Z\r\nDTEND:20261210T110000Z\r\nRRULE:FREQ=DAILY;COUNT=3\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT30M\r\nEND:VALARM\r\nEND:VEVENT\r\n",
    );
    let alarm = |start: &str, end: &str| {
        format!(
            r#"<c:comp-filter name="VEVENT"><c:comp-filter name="VALARM"><c:time-range start="{start}" end="{end}"/></c:comp-filter></c:comp-filter>"#
        )
    };
    assert!(matches(
        &alarm("20261212T092000Z", "20261212T094000Z"),
        &event
    ));
    assert!(!matches(
        &alarm("20261213T092000Z", "20261213T094000Z"),
        &event
    ));
    assert!(!matches(
        &alarm("20261210T100000Z", "20261210T110000Z"),
        &event
    ));
}

#[test]
fn properties_parameters_and_text_match_as_asked() {
    let event = ics(
        "BEGIN:VEVENT\r\nUID:p\r\nDTSTART:20261210T100000Z\r\nSUMMARY:Lunch with Ana\\, Bo\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:ana@example.com\r\nEND:VEVENT\r\n",
    );
    let prop = |inner: &str| format!(r#"<c:comp-filter name="VEVENT">{inner}</c:comp-filter>"#);
    assert!(matches(
        &prop(
            r#"<c:prop-filter name="SUMMARY"><c:text-match>LUNCH WITH ana, bo</c:text-match></c:prop-filter>"#
        ),
        &event
    ));
    assert!(!matches(
        &prop(
            r#"<c:prop-filter name="SUMMARY"><c:text-match collation="i;octet">LUNCH</c:text-match></c:prop-filter>"#
        ),
        &event
    ));
    assert!(matches(
        &prop(
            r#"<c:prop-filter name="SUMMARY"><c:text-match negate-condition="yes">dinner</c:text-match></c:prop-filter>"#
        ),
        &event
    ));
    assert!(matches(
        &prop(r#"<c:prop-filter name="LOCATION"><c:is-not-defined/></c:prop-filter>"#),
        &event
    ));
    assert!(!matches(
        &prop(r#"<c:prop-filter name="SUMMARY"><c:is-not-defined/></c:prop-filter>"#),
        &event
    ));
    assert!(matches(
        &prop(
            r#"<c:prop-filter name="ATTENDEE"><c:param-filter name="PARTSTAT"><c:text-match>needs-action</c:text-match></c:param-filter></c:prop-filter>"#
        ),
        &event
    ));
    assert!(!matches(
        &prop(r#"<c:prop-filter name="ATTENDEE"><c:param-filter name="ROLE"/></c:prop-filter>"#),
        &event
    ));
    assert!(matches(
        &prop(
            r#"<c:prop-filter name="DTSTART"><c:time-range start="20261210T000000Z" end="20261211T000000Z"/></c:prop-filter>"#
        ),
        &event
    ));
    assert!(matches(
        r#"<c:comp-filter name="VTODO"><c:is-not-defined/></c:comp-filter>"#,
        &event
    ));
    // Every condition of a component's, unless it says any.
    let both = r#"<c:comp-filter name="VEVENT"><c:prop-filter name="SUMMARY"><c:text-match>dinner</c:text-match></c:prop-filter><c:prop-filter name="UID"/></c:comp-filter>"#;
    assert!(!matches(both, &event));
    assert!(matches(
        &both.replacen(r#"name="VEVENT">"#, r#"name="VEVENT" test="anyof">"#, 1),
        &event
    ));
}

#[test]
fn filters_not_read_are_refused() {
    assert_eq!(
        cal_filter(
            r#"<c:comp-filter name="VEVENT"><c:prop-filter name="SUMMARY"><c:text-match collation="i;klingon">x</c:text-match></c:prop-filter></c:comp-filter>"#
        ),
        Err(Refusal::Collation)
    );
    assert_eq!(
        cal_filter(&range("VEVENT", "20270101T000000Z", "20261201T000000Z")),
        Err(Refusal::Filter)
    );
    assert_eq!(
        cal_filter(r#"<c:comp-filter name="VEVENT"><c:time-range start="soon"/></c:comp-filter>"#),
        Err(Refusal::Filter)
    );
    let deep = format!(
        "{}{}",
        r#"<c:comp-filter name="X">"#.repeat(MAX_FILTER_DEPTH + 2),
        "</c:comp-filter>".repeat(MAX_FILTER_DEPTH + 2)
    );
    assert_eq!(cal_filter(&deep), Err(Refusal::Filter));
    let wide = r#"<c:prop-filter name="X"/>"#.repeat(MAX_FILTER_NODES + 1);
    assert_eq!(cal_filter(&wide), Err(Refusal::Filter));
    let long = format!(
        r#"<c:prop-filter name="X"><c:text-match>{}</c:text-match></c:prop-filter>"#,
        "a".repeat(MAX_MATCH_TEXT + 1)
    );
    assert_eq!(cal_filter(&long), Err(Refusal::Filter));
}

fn card_filter(inner: &str) -> Result<Option<CardFilter>, Refusal> {
    let xml = format!(
        r#"<card:addressbook-query {CARD_NS}><d:prop><d:getetag/></d:prop>{inner}</card:addressbook-query>"#
    );
    let doc = roxmltree::Document::parse(&xml).unwrap();
    card(doc.root_element())
}

fn card_ok(inner: &str, text: &str) -> bool {
    card_matches(&card_filter(inner).unwrap().unwrap(), text)
}

#[test]
fn cards_match_by_their_properties() {
    let amy = "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:c1\r\nFN:Amy Ñúñez\r\nitem1.EMAIL;TYPE=work,pref:amy@example.com\r\nEND:VCARD\r\n";
    let text = |m: &str, t: &str| {
        format!(
            r#"<card:filter><card:prop-filter name="FN"><card:text-match match-type="{m}">{t}</card:text-match></card:prop-filter></card:filter>"#
        )
    };
    assert!(
        card_ok(&text("contains", "ÑÚÑ"), amy),
        "unicode case folded"
    );
    assert!(card_ok(&text("starts-with", "amy"), amy));
    assert!(card_ok(&text("ends-with", "ñez"), amy));
    assert!(card_ok(&text("equals", "amy ñúñez"), amy));
    assert!(!card_ok(&text("equals", "amy"), amy));
    // Grouped properties, list parameters.
    assert!(card_ok(
        r#"<card:filter><card:prop-filter name="EMAIL"><card:param-filter name="TYPE"><card:text-match match-type="equals">WORK</card:text-match></card:param-filter></card:prop-filter></card:filter>"#,
        amy
    ));
    // Any (the default) or all of the properties.
    let two = r#"<card:prop-filter name="TEL"/><card:prop-filter name="EMAIL"/>"#;
    assert!(card_ok(&format!("<card:filter>{two}</card:filter>"), amy));
    assert!(!card_ok(
        &format!(r#"<card:filter test="allof">{two}</card:filter>"#),
        amy
    ));
    assert!(card_ok(
        r#"<card:filter><card:prop-filter name="TEL"><card:is-not-defined/></card:prop-filter></card:filter>"#,
        amy
    ));
    assert!(!card_ok(
        r#"<card:filter><card:prop-filter name="EMAIL" test="allof"><card:text-match>amy</card:text-match><card:text-match>bob</card:text-match></card:prop-filter></card:filter>"#,
        amy
    ));
    assert_eq!(card_filter("").unwrap(), None);
    assert_eq!(
        card_filter(
            r#"<card:filter><card:prop-filter name="FN"><card:text-match match-type="sounds-like">x</card:text-match></card:prop-filter></card:filter>"#
        ),
        Err(Refusal::Filter)
    );
    assert_eq!(
        card_filter(
            r#"<card:filter><card:prop-filter name="FN"><card:text-match collation="i;klingon">x</card:text-match></card:prop-filter></card:filter>"#
        ),
        Err(Refusal::Collation)
    );
}

#[test]
fn limits_are_read_strictly() {
    let read = |inner: &str| {
        let xml = format!(r#"<card:addressbook-query {CARD_NS}>{inner}</card:addressbook-query>"#);
        let doc = roxmltree::Document::parse(&xml).unwrap();
        limit(doc.root_element(), CARDDAV).map_err(|r| r.status)
    };
    assert_eq!(read(""), Ok(None));
    assert_eq!(
        read("<card:limit><card:nresults>5</card:nresults></card:limit>"),
        Ok(Some(5))
    );
    assert_eq!(
        read("<card:limit><card:nresults>99999999999999999999999</card:nresults></card:limit>"),
        Ok(Some(usize::MAX))
    );
    assert_eq!(
        read("<card:limit><card:nresults>0</card:nresults></card:limit>"),
        Err(403)
    );
    assert_eq!(
        read("<card:limit><card:nresults>-1</card:nresults></card:limit>"),
        Err(400)
    );
    assert_eq!(read("<card:limit/>"), Err(400));
}

#[test]
fn repeats_after_a_change_to_this_and_the_future_take_its_times() {
    // Weekly at 10:00; from the third on, at 14:00 for half an hour.
    let moved = ics(concat!(
        "BEGIN:VEVENT\r\nUID:f\r\nDTSTART:20250106T100000Z\r\nDTEND:20250106T110000Z\r\nRRULE:FREQ=WEEKLY;COUNT=6\r\nEND:VEVENT\r\n",
        "BEGIN:VEVENT\r\nUID:f\r\nRECURRENCE-ID;RANGE=THISANDFUTURE:20250120T100000Z\r\nDTSTART:20250120T140000Z\r\nDTEND:20250120T143000Z\r\nEND:VEVENT\r\n",
    ));
    let at = |start: &str, end: &str| range("VEVENT", start, end);
    assert!(
        matches(&at("20250113T100000Z", "20250113T103000Z"), &moved),
        "before it"
    );
    assert!(
        !matches(&at("20250127T100000Z", "20250127T110000Z"), &moved),
        "no longer at its old time"
    );
    assert!(matches(&at("20250127T140000Z", "20250127T141000Z"), &moved));
    assert!(
        !matches(&at("20250203T143000Z", "20250203T150000Z"), &moved),
        "with the change's length"
    );
}

#[test]
fn floating_times_and_dates_are_read_in_the_zone_asked() {
    let floating = ics(
        "BEGIN:VEVENT\r\nUID:z\r\nDTSTART:20261210T100000\r\nDTEND:20261210T110000\r\nEND:VEVENT\r\n",
    );
    let q = range("VEVENT", "20261210T150000Z", "20261210T151000Z");
    let york = Clock::Zone(chrono_tz::America::New_York);
    assert!(matches_in(&q, &floating, &york));
    assert!(!matches(&q, &floating), "10:00 UTC");
    // All-day repeats keep to the day where clocks change (1 Nov 2026).
    let mondays = ics(
        "BEGIN:VEVENT\r\nUID:m\r\nDTSTART;VALUE=DATE:20261019\r\nRRULE:FREQ=WEEKLY;COUNT=3\r\nEND:VEVENT\r\n",
    );
    assert!(!matches_in(
        &range("VEVENT", "20261102T040000Z", "20261102T045959Z"),
        &mondays,
        &york
    ));
    assert!(matches_in(
        &range("VEVENT", "20261103T043000Z", "20261103T045000Z"),
        &mondays,
        &york
    ));
    // A zone the item defines itself repeats by its own clock.
    let own = ics(concat!(
        "BEGIN:VTIMEZONE\r\nTZID:Custom\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0300\r\nTZOFFSETTO:+0300\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n",
        "BEGIN:VEVENT\r\nUID:c\r\nDTSTART;TZID=Custom:20261210T100000\r\nDURATION:PT1H\r\nRRULE:FREQ=DAILY;COUNT=3\r\nEND:VEVENT\r\n",
    ));
    assert!(matches_in(
        &range("VEVENT", "20261211T070000Z", "20261211T071000Z"),
        &own,
        &york
    ));
    assert!(!matches_in(
        &range("VEVENT", "20261211T100000Z", "20261211T110000Z"),
        &own,
        &york
    ));
}

#[test]
fn the_zone_is_the_querys_else_the_calendars() {
    let floating = ics("BEGIN:VEVENT\r\nUID:z\r\nDTSTART:20261210T100000\r\nEND:VEVENT\r\n");
    let at = |k: &Clock, utc: &str| {
        matches_in(&range("VEVENT", utc, "20261210T235959Z"), &floating, k)
            && !matches_in(&range("VEVENT", "20261210T000000Z", utc), &floating, k)
    };
    let berlin = clock("<c:timezone-id>Europe/Berlin</c:timezone-id>", "Asia/Tokyo").unwrap();
    assert!(at(&berlin, "20261210T090000Z"));
    let tokyo = clock("", "Asia/Tokyo").unwrap();
    assert!(at(&tokyo, "20261210T010000Z"));
    assert!(matches!(clock("", "").unwrap(), Clock::Local));
    let own = clock(
        "<c:timezone>BEGIN:VCALENDAR\r\nBEGIN:VTIMEZONE\r\nTZID:Somewhere\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0500\r\nTZOFFSETTO:+0500\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nEND:VCALENDAR\r\n</c:timezone>",
        "",
    )
    .unwrap();
    assert!(at(&own, "20261210T050000Z"));
    assert_eq!(
        clock("<c:timezone-id>Mars/Olympus</c:timezone-id>", "").unwrap_err(),
        Refusal::Timezone
    );
    assert_eq!(
        clock(
            "<c:timezone-id>UTC</c:timezone-id><c:timezone>x</c:timezone>",
            ""
        )
        .unwrap_err(),
        Refusal::Timezone
    );
    assert_eq!(
        clock("<c:timezone>BEGIN:VCALENDAR</c:timezone>", "").unwrap_err(),
        Refusal::TimezoneData
    );
    let huge = format!(
        "<c:timezone>{}</c:timezone>",
        "x".repeat(MAX_QUERY_ZONE + 1)
    );
    assert_eq!(clock(&huge, "").unwrap_err(), Refusal::TimezoneData);
}
