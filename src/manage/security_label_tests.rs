use super::*;
use crate::manage::model::{Folder, Identity, Mail, Provider};
use std::prelude::v1::test;

/// RFC 7444 §4's examples.
const ESS: &str = "marking=\"EXAMPLE CONFIDENTIAL\";\r\n    fgcolor=black; bgcolor=red;\r\n    type=\":ess\"; label=\"MQYGASkCAQM=\"";
const X411: &str = "marking=\"EXAMPLE CONFIDENTIAL\";\r\n    fgcolor=black; bgcolor=red;\r\n    type=\":x411\"; label=\"MQYGASkCAQM=\"";
const XML: &str = "marking=\"EXAMPLE CONFIDENTIAL\";\r\n    fgcolor=black; bgcolor=red;\r\n    type=\":xml\";\r\n    label*0=\"PFNlY0xhYmVsIHhtbG5zPSJodHRwOi8vZXhhbX\";\r\n    label*1=\"BsZS5jb20vc2VjLWxhYmVsLzAiPjxQb2xpY3lJ\";\r\n    label*2=\"ZGVudGlmaWVyIFVSST0idXJuOm9pZDoxLjEiLz\";\r\n    label*3=\"48Q2xhc3NpZmljYXRpb24+MzwvQ2xhc3NpZmlj\";\r\n    label*4=\"YXRpb24+PC9TZWNMYWJlbD4=\";";
const EXTENDED: &str = "marking*=us-ascii'en'EXAMPLE%20CONFIDENTIAL;\r\n    fgcolor = black ; bgcolor = red ;\r\n    type=\":ess\"; label*0=\"MQYG\";\r\n    label*1=\"ASkCAQM=\"";

fn label(value: &str) -> SecurityLabel {
    SecurityLabel::parse(value.as_bytes()).expect(value)
}

fn account() -> Account {
    let mut a = Account::new(Provider::Imap);
    a.id = "a".into();
    a.name = "Me".into();
    a.email = "me@example.com".into();
    a
}

fn mail(raw: &str) -> Mail {
    crate::sync::mime::parse_message(raw.as_bytes(), &account(), "a:1", Folder::Inbox, "INBOX", 1)
        .unwrap()
}

#[test]
fn the_rfcs_examples_are_read() {
    let ess = label(ESS);
    assert_eq!(ess.marking, "EXAMPLE CONFIDENTIAL");
    assert_eq!(ess.colors(), (0x000000, 0xff0000));
    assert_eq!(
        (ess.kind.as_str(), ess.label.as_str()),
        (":ess", "MQYGASkCAQM=")
    );
    assert_eq!(ess.classification(), Some(3));
    assert_eq!(ess.classification_name().as_deref(), Some("Confidential"));
    // §4: the extended example is equivalent to the ESS one.
    assert_eq!(label(EXTENDED), ess);
    assert_eq!(label(X411).classification(), Some(3));
    let xml = label(XML);
    assert_eq!(xml.type_name(), "XML");
    assert_eq!(xml.classification(), None);
    assert!(
        xml.label.starts_with("PFNlY0xhYmVs") && xml.label.ends_with("YWJlbD4="),
        "{}",
        xml.label
    );
}

#[test]
fn colors_have_the_rfcs_names_defaults_and_stay_readable() {
    assert_eq!(label("marking=A").colors(), (0x000000, 0xffffff));
    assert_eq!(
        label("marking=A; fgcolor=#FFffFF; bgcolor=Navy").colors(),
        (0xffffff, 0x000080)
    );
    for name in ["fuschia", "fuchsia"] {
        assert_eq!(
            label(&format!("marking=A; bgcolor={name}")).bg,
            Some(0xff00ff)
        );
    }
    for bad in ["#fff", "#gggggg", "crimson", "#ff0000ff", "rgb(1,2,3)"] {
        assert_eq!(label(&format!("marking=A; bgcolor=\"{bad}\"")).bg, None);
    }
    // Unreadable together: the background stays, the text gives way.
    assert_eq!(
        label("marking=A; fgcolor=red; bgcolor=red").colors(),
        (0x000000, 0xff0000)
    );
    assert_eq!(
        label("marking=A; fgcolor=black; bgcolor=navy").colors(),
        (0xffffff, 0x000080)
    );
    // Colors without a marking mean nothing.
    let bare = label("fgcolor=red; bgcolor=blue; type=\":ess\"; label=\"MQYGASkCAQM=\"");
    assert_eq!((bare.fg, bare.bg), (None, None));
    assert_eq!(bare.title(), "Security label (ESS)");
}

#[test]
fn malformed_and_hostile_labels_are_safe() {
    for nothing in [
        "",
        ";;;",
        "fgcolor=red",
        "type=\":ess\"",
        "label=\"MQYGASkCAQM=\"",
        "marking=\"\"",
        "marking=\"\u{202e}\u{200b}\"",
    ] {
        assert_eq!(SecurityLabel::parse(nothing.as_bytes()), None, "{nothing}");
    }
    // Unknown parameters are ignored; half a typed label is none.
    let l = label("marking=A; x-new=\"1\"; type=\":ess\"");
    assert_eq!(
        l,
        SecurityLabel {
            marking: "A".into(),
            ..Default::default()
        }
    );
    // Nothing in a marking reorders or hides the text around it.
    assert_eq!(
        label("marking*=utf-8''TOP%E2%80%AE%0D%0A%00%20%20SE%E2%80%8BCRET%C2%AD").marking,
        "TOP SECRET"
    );
    let long = label(&format!("marking=\"{}\"", "é".repeat(5000)));
    assert_eq!(long.marking.chars().count(), MAX_MARKING);
    assert!(long.marking.ends_with('…'));
    // A label too long to keep leaves the marking.
    let l = label(&format!(
        "marking=A; type=\":ess\"; label=\"{}\"",
        "A".repeat(MAX_LABEL + 1)
    ));
    assert!(l.label.is_empty() && l.kind.is_empty());
    assert_eq!(
        SecurityLabel::parse("marking=A;".repeat(10_000).as_bytes()),
        None
    );
    // What isn't a label's BER says no classification.
    for odd in [
        "",
        "!!!",
        "MQ==",
        "MYQ=",
        "MYQAAAA=",
        "MAMCAQM=",
        "MYACAQMAAA==",
        "MQMCAf8=",
        "MYD/////",
    ] {
        let l = SecurityLabel {
            kind: ":ess".into(),
            label: odd.into(),
            ..Default::default()
        };
        assert_eq!(l.classification(), None, "{odd}");
    }
}

#[test]
fn more_than_one_label_shows_the_topmost_and_says_so() {
    let m = mail(
        "SIO-Label: marking=SECRET\r\nFrom: a@example.com\r\nSIO-Label: marking=PUBLIC\r\n\r\nHi\r\n",
    );
    let l = m.security_label().unwrap();
    assert_eq!((l.marking.as_str(), l.repeated), ("SECRET", true));
    // A first one that can't be read doesn't hide the next.
    let m = mail(
        "SIO-Label: nonsense\r\nSIO-Label: marking=SECRET\r\nFrom: a@example.com\r\n\r\nHi\r\n",
    );
    assert_eq!(m.security_label().unwrap().marking, "SECRET");
}

/// RFC 7444 §5's example: a label added, replaced and deleted.
#[test]
fn the_labels_history_is_trace_only() {
    let raw = "From: a@example.com\r\n\
SIO-Label-History: marking=\"EXAMPLE CONFIDENTIAL\"; fgcolor=black; bgcolor=red;\r\n type=\":xml\"; label*0=\"PFNl\"; label*1=\"Y0w=\"; change=delete;\r\n changed-by=\"delete.example.com\"; changed-at=\"18 Feb 2013 9:24 PDT\"; changed-comment=\"delete\"\r\n\
SIO-Label-History: marking=\"EXAMPLE CONFIDENTIAL\"; type=\":ess\"; label=\"MQYGASkCAQM=\";\r\n new-marking=\"EXAMPLE SECRET\"; new-type=\":xml\"; new-label=\"PFNl\";\r\n change=replace; changed-by=\"modify.example.net\"; changed-at=\"18 Feb 2013 8:24 PDT\"\r\n\
SIO-Label-History: new-marking=\"EXAMPLE CONFIDENTIAL\"; new-fgcolor=black; new-bgcolor=red;\r\n change=add; changed-by=\"add.example.net\"; changed-at=\"18 Feb 2013 7:24 PDT\"; changed-comment=\"added label\"\r\n\
SIO-Label-History: change=add; changed-by=\"no-date.example.net\"\r\n\
SIO-Label-History: change=forget; changed-by=\"x\"; changed-at=\"y\"\r\n\r\nHi\r\n";
    let changes = crate::sync::mime::details(raw.as_bytes(), false).label_history;
    let lines: Vec<String> = changes.iter().map(LabelChange::line).collect();
    assert_eq!(
        lines,
        [
            "delete.example.com removed EXAMPLE CONFIDENTIAL (18 Feb 2013 9:24 PDT) (delete)",
            "modify.example.net changed EXAMPLE CONFIDENTIAL to EXAMPLE SECRET (18 Feb 2013 8:24 PDT)",
            "add.example.net added EXAMPLE CONFIDENTIAL (18 Feb 2013 7:24 PDT) (added label)",
        ]
    );
    assert_eq!(changes[1].after.as_ref().unwrap().type_name(), "XML");
    // It labels nothing by itself.
    assert!(mail(raw).security_label().is_none());
    let many =
        vec!["change=add; new-marking=A; changed-by=b; changed-at=c".to_owned(); MAX_HISTORY + 5];
    assert_eq!(history(&many).len(), MAX_HISTORY);
}

/// Kept with a message's row; rows from before, and ones a later version
/// wrote, still load.
#[test]
fn rows_keep_labels_and_old_rows_load() {
    let m = mail(&format!(
        "From: a@example.com\r\nSIO-Label: {ESS}\r\nMessage-Context: fax-message\r\nAuthor: Ana <ana@example.org>\r\n\r\nHi\r\n"
    ));
    let json = m.metadata_json().unwrap();
    let back: Mail = serde_json::from_str(&json).unwrap();
    assert_eq!(back.security_label(), m.security_label());
    assert_eq!(back.context(), m.context());
    assert_eq!(back.authors(), m.authors());
    let plain = mail("From: a@example.com\r\n\r\nHi\r\n");
    let json = plain.metadata_json().unwrap();
    for field in ["security_label", "context", "authors"] {
        assert!(!json.contains(field), "{field}: {json}");
    }
    let old: Mail = serde_json::from_str(&json).unwrap();
    assert!(!old.has_sender_fields());
    // Damaged, or of a shape unknown here.
    let mut odd: serde_json::Value = serde_json::from_str(&json).unwrap();
    odd["security_label"] = serde_json::json!("SECRET");
    odd["context"] = serde_json::json!({ "kind": 7 });
    odd["authors"] = serde_json::json!([{ "name": 3 }]);
    let odd: Mail = serde_json::from_value(odd).unwrap();
    assert!(!odd.has_sender_fields());
    assert_eq!(odd.from, plain.from);
}

#[test]
fn sent_labels_are_folded_ascii_and_cant_add_headers() {
    let sent = |label: SecurityLabel, draft: bool| {
        let d = Draft {
            account: "a".into(),
            to: "ana@example.org".into(),
            subject: "Plans".into(),
            body: "Attached.".into(),
            security_label: Some(label),
            ..Draft::default()
        };
        String::from_utf8(
            crate::sync::smtp::build(&account(), &d, draft)
                .unwrap()
                .formatted()
                .unwrap(),
        )
        .unwrap()
    };
    let wanted = SecurityLabel {
        marking: "機密 – \"Straße\" ".repeat(6).trim().into(),
        fg: Some(0xffffff),
        bg: Some(0x800000),
        kind: ":xml".into(),
        label: "QUJD".repeat(100),
        repeated: false,
    };
    for draft in [false, true] {
        let raw = sent(wanted.clone(), draft);
        assert_eq!(raw.matches("SIO-Label:").count(), 1);
        let head = raw.split("\r\n\r\n").next().unwrap();
        assert!(head.is_ascii());
        assert!(head.split("\r\n").all(|l| l.len() <= 998));
        assert_eq!(mail(&raw).security_label(), Some(&wanted));
    }
    // As the policy could never hold, but a draft's JSON could.
    let raw = sent(
        SecurityLabel {
            marking: "A\r\nBcc: evil@example.com\r\n\r\nbody".into(),
            kind: ":ess\r\nX-Evil: 1".into(),
            label: "x\r\ny".into(),
            ..Default::default()
        },
        false,
    );
    let (headers, _) = mailparse::parse_headers(raw.as_bytes()).unwrap();
    use mailparse::MailHeaderMap as _;
    assert!(headers.get_first_header("Bcc").is_none());
    assert!(headers.get_first_header("X-Evil").is_none());
    assert!(raw.ends_with("Attached.\r\n") || raw.ends_with("Attached."));
}

/// A rule's forward has no composer to say the original's isn't offered.
#[test]
fn forwards_sent_on_their_own_keep_a_label_not_offered() {
    let offered = [label("marking=PUBLIC"), label("marking=Secret")];
    let sent = |original: &SecurityLabel, offered: &[SecurityLabel]| {
        let mut d = Draft::default();
        start_answer(&mut d, Some(original), offered);
        keep_original(&mut d);
        d.security_label
    };
    let mut other = label(ESS);
    other.repeated = true;
    assert_eq!(sent(&other, &offered), Some(label(ESS)));
    assert_eq!(
        sent(&label("marking=SECRET"), &offered),
        Some(offered[1].clone())
    );
    assert_eq!(sent(&other, &[]), None);
}

#[test]
fn answers_start_with_the_originals_label_where_it_is_offered() {
    let offered = [
        label("marking=PUBLIC"),
        label("marking=\"Example Confidential\"; type=\":ess\"; label=\"MQYGASkCAQM=\""),
        label("marking=SECRET"),
    ];
    let start = |original: Option<&SecurityLabel>, offered: &[SecurityLabel]| {
        let mut d = Draft::default();
        start_answer(&mut d, original, offered);
        (
            d.security_label.map(|l| l.marking),
            d.answered_label.map(|l| l.marking),
        )
    };
    // By the label for software, whatever it is called.
    assert_eq!(
        start(Some(&label(ESS)), &offered),
        (
            Some("Example Confidential".into()),
            Some("EXAMPLE CONFIDENTIAL".into())
        )
    );
    // By the marking where one has none.
    assert_eq!(
        start(Some(&label("marking=secret")), &offered).0.as_deref(),
        Some("SECRET")
    );
    // The same marking over another label isn't the same.
    let other = label("marking=\"Example Confidential\"; type=\":ess\"; label=\"MQYGASkCAQQ=\"");
    assert_eq!(
        start(Some(&other), &offered),
        (None, Some("Example Confidential".into()))
    );
    assert_eq!(start(None, &offered), (None, None));
    assert_eq!(start(Some(&label(ESS)), &[]), (None, None));
}

#[test]
fn services_that_write_the_message_themselves_refuse_a_label() {
    let labelled = Draft {
        security_label: Some(label(ESS)),
        ..Draft::default()
    };
    let mut proton = Account::new(Provider::Proton);
    proton.identities = vec![Identity {
        id: "own".into(),
        email: "me@example.com".into(),
        smtp: Some(Default::default()),
        ..Default::default()
    }];
    let error = check_carried(&proton, &labelled).unwrap_err().to_string();
    assert!(error.contains("Proton"), "{error}");
    assert!(check_carried(&proton, &Draft::default()).is_ok());
    // An address with a server of its own sends the message as it is.
    let own = Draft {
        identity: "own".into(),
        ..labelled.clone()
    };
    assert!(check_carried(&proton, &own).is_ok());
    assert!(check_carried(&Account::new(Provider::Tuta), &labelled).is_err());
    for carries in [
        Provider::Imap,
        Provider::Jmap,
        Provider::Ews,
        Provider::Pop3,
        Provider::Gmail,
        Provider::Outlook,
    ] {
        assert!(check_carried(&Account::new(carries), &labelled).is_ok());
    }
}

#[test]
fn printed_headers_carry_the_label_whatever_is_chosen() {
    let item = crate::manage::printing::PrintItem {
        mail: mail(&format!(
            "From: a@example.com\r\nSIO-Label: {ESS}\r\n\r\nHi\r\n"
        )),
        from: "a@example.com".into(),
        date: String::new(),
        remote: false,
        trackers: Default::default(),
        incomplete: false,
    };
    let none = crate::manage::printing::HeaderFields {
        from: false,
        to: false,
        cc: false,
        date: false,
        attachments: false,
        message_id: false,
    };
    assert_eq!(
        item.header_rows(&none),
        [("Security label", "EXAMPLE CONFIDENTIAL".to_owned())]
    );
}
