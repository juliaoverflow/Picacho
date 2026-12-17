use super::*;
use crate::sync::ical;

const REQUEST: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Example//Example\r\nMETHOD:REQUEST\r\nBEGIN:VPOLL\r\nPOLL-MODE:BASIC\r\nPOLL-COMPLETION:SERVER-SUBMIT\r\nPOLL-PROPERTIES:DTSTART,LOCATION\r\nUID:sched01-1234567890\r\nDTSTAMP:20120101T000000Z\r\nSUMMARY:What to do this week\r\nDTEND:20261201T000000Z\r\nORGANIZER;CN=Mike:mailto:mike@example.com\r\nBEGIN:PARTICIPANT\r\nPARTICIPANT-TYPE: VOTER\r\nCALENDAR-ADDRESS:mailto:cyrus@example.com\r\nUID:schedpart-7890123456\r\nBEGIN:VOTE\r\nPOLL-ITEM-ID:1\r\nRESPONSE:50\r\nCOMMENT:Work on iTIP\r\nEND:VOTE\r\nBEGIN:VOTE\r\nPOLL-ITEM-ID:2\r\nRESPONSE:100\r\nEND:VOTE\r\nEND:PARTICIPANT\r\nBEGIN:PARTICIPANT\r\nPARTICIPANT-TYPE: VOTER\r\nCALENDAR-ADDRESS:mailto:eric@example.com\r\nUID:schedpart-0987654321\r\nEND:PARTICIPANT\r\nBEGIN:PARTICIPANT\r\nPARTICIPANT-TYPE: VOTER,OWNER\r\nCALENDAR-ADDRESS:mailto:mike@example.com\r\nUID:schedpart-1234567890\r\nEND:PARTICIPANT\r\nBEGIN:VEVENT\r\nPOLL-ITEM-ID:1\r\nUID:a\r\nDTSTART:20261202T100000Z\r\nDTEND:20261202T110000Z\r\nSUMMARY:Meet\r\nLOCATION:Room 1\r\nBEGIN:VALARM\r\nTRIGGER:-PT5M\r\nACTION:DISPLAY\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nPOLL-ITEM-ID:2\r\nDTSTART:20261203T100000Z\r\nDTEND:20261203T110000Z\r\nSUMMARY:Meet\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nPOLL-ITEM-ID:3\r\nUID:c\r\nDTSTART:20261204T100000Z\r\nDTEND:20261204T110000Z\r\nSUMMARY:Meet\r\nEND:VEVENT\r\nEND:VPOLL\r\nEND:VCALENDAR\r\n";

#[test]
fn a_poll_is_read_with_its_choices_and_votes() {
    let cal = ical::parse(REQUEST);
    assert_eq!(cal.method, "REQUEST");
    // Its choices aren't events of the calendar.
    assert!(cal.events.is_empty());
    let p = &cal.polls[0];
    assert_eq!(p.uid, "sched01-1234567890");
    assert_eq!(p.summary, "What to do this week");
    assert_eq!(p.mode, "BASIC");
    assert_eq!(p.properties, ["DTSTART", "LOCATION"]);
    assert_eq!(p.owner.as_ref().unwrap().email, "mike@example.com");
    assert_eq!(p.items.len(), 3);
    assert_eq!(p.items[0].event.location, "Room 1");
    assert_eq!(p.items[0].event.alarms, [300]);
    // A choice without a UID gets one of the poll's.
    assert_eq!(p.items[1].event.uid, "sched01-1234567890-2");
    assert_eq!(p.voters.len(), 3);
    assert!(p.voters[2].owner);
    let cyrus = p.voter("CYRUS@example.com").unwrap();
    assert_eq!(cyrus.votes.len(), 2);
    assert_eq!(cyrus.vote_on(1).unwrap().comment, "Work on iTIP");
    assert_eq!(p.tally(1), (0, 1, 0));
    assert_eq!(p.tally(2), (1, 0, 0));
    assert!(!p.closed());
    assert!(p.closes.is_some());
}

#[test]
fn responses_read_as_yes_maybe_and_no() {
    assert_eq!(Choice::of(0), Choice::No);
    assert_eq!(Choice::of(39), Choice::No);
    assert_eq!(Choice::of(40), Choice::Maybe);
    assert_eq!(Choice::of(79), Choice::Maybe);
    assert_eq!(Choice::of(80), Choice::Yes);
    assert_eq!(Choice::of(100), Choice::Yes);
    for c in [Choice::Yes, Choice::Maybe, Choice::No] {
        assert_eq!(Choice::of(c.response()), c);
    }
}

#[test]
fn a_reply_holds_the_voter_alone() {
    let p = ical::parse(REQUEST).polls.remove(0);
    let votes = [
        Vote {
            item: 1,
            response: 100,
            ..Default::default()
        },
        Vote {
            item: 3,
            response: 0,
            comment: "Away".into(),
        },
        // Not a choice of the poll.
        Vote {
            item: 9,
            response: 100,
            ..Default::default()
        },
    ];
    let text = reply(&p, "eric@example.com", "Eric", &votes).unwrap();
    let back = ical::parse(&text);
    assert_eq!(back.method, "REPLY");
    let r = &back.polls[0];
    assert_eq!(r.uid, p.uid);
    assert_eq!(r.voters.len(), 1);
    assert_eq!(r.voters[0].address, "eric@example.com");
    assert_eq!(r.voters[0].votes.len(), 2);
    assert_eq!(r.voters[0].vote_on(3).unwrap().comment, "Away");
    assert!(r.items.is_empty());
    // No owner to answer: refused.
    let ownerless = Poll { owner: None, ..p };
    assert!(reply(&ownerless, "eric@example.com", "", &votes).is_err());
}

#[test]
fn a_request_reads_back_as_written() {
    let p = ical::parse(REQUEST).polls.remove(0);
    let text = request(&p, false);
    assert!(text.contains("METHOD:REQUEST\r\n"));
    let back = ical::parse(&text).polls.remove(0);
    assert_eq!(back.uid, p.uid);
    assert_eq!(back.items.len(), 3);
    assert_eq!(
        back.items.iter().map(|i| i.id).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(back.items[1].event.start, p.items[1].event.start);
    assert_eq!(back.owner.as_ref().unwrap().email, "mike@example.com");
    // The owner once, the voters each.
    assert_eq!(back.voters.len(), 3);
    assert_eq!(back.voters.iter().filter(|v| v.owner).count(), 1);
    assert_eq!(back.status, "IN-PROCESS");
}

/// Earlier drafts: voters in VVOTER components, VOTER the address.
#[test]
fn earlier_drafts_voters_are_read() {
    let text = "BEGIN:VCALENDAR\r\nMETHOD:REPLY\r\nBEGIN:VPOLL\r\nUID:p\r\nBEGIN:VVOTER\r\nVOTER;CN=Ana:mailto:ana@example.com\r\nBEGIN:VOTE\r\nPOLL-ITEM-ID:2\r\nRESPONSE:90\r\nEND:VOTE\r\nEND:VVOTER\r\nEND:VPOLL\r\nEND:VCALENDAR\r\n";
    let p = ical::parse(text).polls.remove(0);
    assert_eq!(p.voters[0].address, "ana@example.com");
    assert_eq!(p.voters[0].name, "Ana");
    assert_eq!(p.voters[0].vote_on(2).unwrap().response, 90);
    assert_eq!(p.mode, "BASIC");
}

#[test]
fn polls_are_bounded() {
    let items: String = (1..=80)
        .map(|i| {
            format!(
                "BEGIN:VEVENT\r\nPOLL-ITEM-ID:{i}\r\nDTSTART:20261202T100000Z\r\nEND:VEVENT\r\n"
            )
        })
        .collect();
    let votes: String = (1..=80)
        .map(|i| format!("BEGIN:VOTE\r\nPOLL-ITEM-ID:{i}\r\nRESPONSE:400\r\nEND:VOTE\r\n"))
        .collect();
    let text = format!(
        "BEGIN:VCALENDAR\r\nBEGIN:VPOLL\r\nUID:p\r\nBEGIN:PARTICIPANT\r\nCALENDAR-ADDRESS:mailto:a@b\r\n{votes}END:PARTICIPANT\r\n{items}END:VPOLL\r\nEND:VCALENDAR\r\n"
    );
    let p = ical::parse(&text).polls.remove(0);
    assert_eq!(p.items.len(), MAX_ITEMS);
    assert_eq!(p.voters[0].votes.len(), MAX_VOTES);
    // A RESPONSE past 100 is 100.
    assert_eq!(p.voters[0].votes[0].response, 100);
    // A poll without a UID isn't one.
    assert!(
        ical::parse(
            "BEGIN:VCALENDAR\r\nBEGIN:VPOLL\r\nSUMMARY:x\r\nEND:VPOLL\r\nEND:VCALENDAR\r\n"
        )
        .polls
        .is_empty()
    );
}

/// §4.6: where a poll accepts free/busy, a voter's busy times over its
/// choices go in a VOTE without POLL-ITEM-ID; where it doesn't, none.
#[test]
fn busy_times_go_where_the_poll_takes_them() {
    let mut p = ical::parse(&REQUEST.replace(
        "POLL-MODE:BASIC\r\n",
        "POLL-MODE:BASIC\r\nACCEPT-RESPONSE:VFREEBUSY,VAVAILABILITY\r\n",
    ))
    .polls
    .remove(0);
    assert!(p.accepts_busy());
    let (from, to) = p.span().unwrap();
    let busy = [(from - 3600, from + 1800), (to + 10, to + 20)];
    let text = reply_with_busy(&p, "eric@example.com", "", &[], Some(&busy)).unwrap();
    assert!(text.contains("BEGIN:VFREEBUSY"), "{text}");
    assert_eq!(text.matches("FREEBUSY;FBTYPE=BUSY:").count(), 1, "{text}");
    // The vote without a choice isn't read as one.
    let back = ical::parse(&text).polls.remove(0);
    assert!(back.voters[0].votes.is_empty());
    p.accepts.clear();
    let text = reply_with_busy(&p, "eric@example.com", "", &[], Some(&busy)).unwrap();
    assert!(!text.contains("VFREEBUSY"));
}
