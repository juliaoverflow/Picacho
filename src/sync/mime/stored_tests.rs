use super::*;

const SENT: &str = "From: Bo <bo@example.se>\r\nTo: qa@example.com\r\nSubject: Agenda for\r\n today\r\nDate: Mon, 02 Mar 2026 10:00:00 +0000\r\nMessage-ID: <a@example.se>\r\nReferences: <1@x> <2@x>\r\nList-Id: <team.example.se>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nSee the\r\nagenda.\r\n--b\r\nContent-Type: text/calendar; method=REQUEST\r\n\r\nBEGIN:VCALENDAR\r\nSUMMARY:Lunch with\r\n  Bo\r\nEND:VCALENDAR\r\n--b\r\nContent-Type: image/png\r\nContent-ID: <p>\r\nContent-Transfer-Encoding: base64\r\n\r\nUE5H\r\n--b\r\nContent-Type: text/csv; name=a.csv\r\n\r\n1,2\r\n--b\r\nContent-Type: text/x-moz-deleted; name=\"Deleted: x.pdf\"\r\nContent-Disposition: inline; filename=\"Deleted: x.pdf\"\r\n\r\nGone.\r\n--b--\r\n";

/// Put together another way, with the same in it.
const REMADE: &str = "Received: from here\r\nMessage-ID: <a@example.se>\r\nFrom: \"Bo\" <BO@example.se>\r\nTo: <qa@example.com>\r\nSubject: Agenda for today\r\nDate: Mon, 2 Mar 2026 11:00:00 +0100\r\nReferences: <1@x>\r\n <2@x>\r\nList-Id: <team.example.se>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=c\r\n\r\n--c\r\nContent-Type: text/html\r\n\r\n<html><body>See the <b>agenda</b>.</body></html>\r\n--c\r\nContent-Type: text/csv; name=a.csv\r\nContent-Transfer-Encoding: base64\r\n\r\nMSwy\r\n--c\r\nContent-Type: image/png; name=image.png\r\nContent-Transfer-Encoding: base64\r\n\r\nUE5H\r\n--c\r\nContent-Type: text/calendar; name=invite.ics\r\nContent-Disposition: attachment\r\n\r\nBEGIN:VCALENDAR\r\nSUMMARY:Lunch with Bo\r\nEND:VCALENDAR\r\n--c\r\nContent-Type: text/x-moz-deleted\r\nContent-Disposition: attachment; filename=\"Deleted: x.pdf\"\r\n\r\nGone.\r\n--c--\r\n";

#[test]
fn a_message_made_anew_is_the_same_only_with_all_of_it() {
    assert!(same(SENT.as_bytes(), SENT.as_bytes()));
    assert!(same(SENT.as_bytes(), REMADE.as_bytes()));
    for (from, to) in [
        ("See the <b>agenda</b>.", "See the."),
        ("Lunch with Bo", "Lunch"),
        ("text/calendar", "text/x-other"),
        ("UE5H", "UE5I"),
        ("MSwy", "MSwz"),
        ("Gone.", ""),
        ("text/x-moz-deleted", "application/octet-stream"),
        ("Agenda for today", "Agenda"),
        ("BO@example.se", "eve@example.se"),
        ("To: <qa@example.com>\r\n", ""),
        ("11:00:00 +0100", "11:00:00 +0000"),
        ("Message-ID: <a@example.se>", "Message-ID: <b@example.se>"),
        ("References: <1@x>\r\n <2@x>\r\n", ""),
        ("List-Id: <team.example.se>\r\n", ""),
    ] {
        let changed = REMADE.replace(from, to);
        assert_ne!(changed, REMADE, "{from}");
        assert!(!same(SENT.as_bytes(), changed.as_bytes()), "{from}");
    }
    // The original, which has the file and no note of it.
    let original = SENT.replace("text/x-moz-deleted", "application/pdf");
    assert!(!same(SENT.as_bytes(), original.as_bytes()));
}
