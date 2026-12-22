use super::*;
use crate::manage::model::{Account, Draft, Provider};
use crate::sync::arf::{Kind, parse};
use std::prelude::v1::test;

const SPAM: &str = "Return-Path: <somespammer@example.net>\r\n\
Received: from mail.example.net (mail.example.net [192.0.2.1])\r\n\
\tby mx.example.com with ESMTP id M63; Tue, 8 Mar 2005 14:00:00 -0400\r\n\
From: Söme Shop <shop@example.org>\r\n\
To: <user@example.com>\r\n\
Subject: Earn money\r\n\
Message-ID: <8787@example.net>\r\n\
Date: Tue, 8 Mar 2005 13:59:00 -0400\r\n\
Content-Transfer-Encoding: 8bit\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
Späm\r\n\
--not a boundary\r\n\
From here on\r\n";

fn report(whole: bool) -> AbuseReport {
    let raw = SPAM.as_bytes();
    AbuseReport {
        domain: "example.net".into(),
        mail_from: Some("somespammer@example.net".into()),
        rcpt_to: "user@example.com".into(),
        arrival_date: "Tue, 8 Mar 2005 18:00:00 +0000".into(),
        source_ip: Some("192.0.2.1".parse().unwrap()),
        results: "dkim=pass header.d=example.net; spf=pass smtp.mailfrom=example.net".into(),
        subject: "Earn money".into(),
        message_id: "<8787@example.net>".into(),
        original: if whole { raw } else { header_block(raw) }.to_vec(),
        attached: if whole {
            Attached::Whole
        } else {
            Attached::Headers
        },
        xarf: false,
    }
}

fn sent(report: AbuseReport) -> Vec<u8> {
    let mut a = Account::new(Provider::Imap);
    a.email = "user@example.com".into();
    let d = Draft {
        to: "abuse@example.net".into(),
        subject: "FW: Earn money".into(),
        abuse_report: Some(Box::new(report)),
        ..Draft::default()
    };
    crate::sync::smtp::build(&a, &d, false)
        .unwrap()
        .formatted()
        .unwrap()
}

/// What's written is what's read back, RFC 5965 §2's parts in their order.
#[test]
fn a_report_reads_back() {
    let raw = sent(report(true));
    let read = parse(&raw).unwrap();
    assert_eq!(read.kind, Kind::Abuse);
    assert_eq!(
        read.user_agent,
        concat!("Picacho/", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(read.mail_from, "somespammer@example.net");
    assert_eq!(read.rcpt_to, ["user@example.com"]);
    assert_eq!(read.arrival_date, "Tue, 8 Mar 2005 18:00:00 +0000");
    assert_eq!(read.source_ip, "192.0.2.1");
    assert_eq!(read.domains, ["example.net"]);
    assert_eq!(
        read.authentication_results,
        ["picacho; dkim=pass header.d=example.net; spf=pass smtp.mailfrom=example.net"]
    );
    assert_eq!(read.incidents, None);
    assert_eq!(read.original.subject, "Earn money");
    assert_eq!(read.original.message_id, "<8787@example.net>");

    let mail = mailparse::parse_mail(&raw).unwrap();
    assert_eq!(mail.ctype.mimetype, "multipart/report");
    assert_eq!(mail.ctype.params["report-type"], "feedback-report");
    let kinds: Vec<&str> = mail
        .subparts
        .iter()
        .map(|p| p.ctype.mimetype.as_str())
        .collect();
    assert_eq!(
        kinds,
        ["text/plain", "message/feedback-report", "message/rfc822"]
    );
    // RFC 5965 §2: the original, unmodified.
    assert_eq!(mail.subparts[2].get_body_raw().unwrap(), SPAM.as_bytes());
}

/// RFC 5965 §2 (d): the entire header block, and nothing of the text.
#[test]
fn headers_alone_leave_the_text_out() {
    let raw = sent(report(false));
    let mail = mailparse::parse_mail(&raw).unwrap();
    assert_eq!(mail.subparts[2].ctype.mimetype, "text/rfc822-headers");
    let copy = mail.subparts[2].get_body_raw().unwrap();
    assert!(SPAM.as_bytes().starts_with(&copy));
    assert!(copy.ends_with(b"charset=utf-8\r\n"));
    assert!(!String::from_utf8_lossy(&raw).contains("Späm"));
    assert_eq!(parse(&raw).unwrap().original.subject, "Earn money");
}

/// RFC 6650 §5.4: who reads only the text part is told everything too.
#[test]
fn the_text_part_says_it_all() {
    let text = report(true).text();
    for said in [
        "user@example.com",
        "example.net",
        "Tue, 8 Mar 2005 18:00:00 +0000",
        "192.0.2.1",
        "<somespammer@example.net>",
        "dkim=pass",
        "Earn money",
        "<8787@example.net>",
        "no more reports",
    ] {
        assert!(text.contains(said), "{said}");
    }
    assert!(text.is_ascii());
}

/// Fields not known are left out, and nothing the sender wrote becomes a
/// field or a line of its own.
#[test]
fn only_sound_values_are_written() {
    let none = AbuseReport {
        domain: "example.net".into(),
        ..AbuseReport::default()
    };
    assert_eq!(
        none.fields("abuse"),
        format!(
            "Feedback-Type: abuse\r\nUser-Agent: Picacho/{}\r\nVersion: 1\r\nReported-Domain: example.net\r\n",
            env!("CARGO_PKG_VERSION")
        )
    );
    let odd = AbuseReport {
        mail_from: Some("a@b>\r\nSource-IP: 192.0.2.9".into()),
        subject: "Hi\r\nReported domain: bank.example".into(),
        source_ip: Some("2001:db8::1".parse().unwrap()),
        ..report(true)
    };
    let fields = odd.fields("abuse");
    assert!(!fields.contains("Original-Mail-From") && !fields.contains("192.0.2.9"));
    assert!(fields.contains("Source-IP: IPv6:2001:db8::1\r\n"));
    assert_eq!(
        crate::sync::arf::parse_fields(fields.as_bytes())
            .unwrap()
            .source_ip,
        "2001:db8::1"
    );
    assert!(!odd.text().contains("\nReported domain: bank.example"));
    let bounce = AbuseReport {
        mail_from: Some(String::new()),
        ..report(true)
    };
    assert!(
        bounce
            .fields("abuse")
            .contains("Original-Mail-From: <>\r\n")
    );
}

/// RFC 2046 §5.2.1: a message part can't be encoded to get it through.
#[test]
fn a_message_mail_cant_carry_isnt_attached() {
    assert!(fits(SPAM.as_bytes()));
    assert!(fits(format!("{}\r\n", "x".repeat(998)).as_bytes()));
    assert!(!fits(format!("{}\r\n", "x".repeat(999)).as_bytes()));
    assert!(!fits(b"a\0b\r\n"));
}

/// RFC 9477 §3.5, §8.2: only what identifies the message.
#[test]
fn identifiers_alone_say_nothing_else_of_the_message() {
    let ids = "Message-ID: <8787@example.net>\r\nCFBL-Feedback-ID: 111:222\r\n";
    let raw = sent(AbuseReport {
        original: ids.into(),
        attached: Attached::Identifiers,
        subject: String::new(),
        ..report(true)
    });
    let mail = mailparse::parse_mail(&raw).unwrap();
    assert_eq!(mail.subparts[2].ctype.mimetype, "text/rfc822-headers");
    assert_eq!(mail.subparts[2].get_body_raw().unwrap(), ids.as_bytes());
    assert_eq!(parse(&raw).unwrap().kind, Kind::Abuse);
}

/// RFC 9477 §3.5.1 and XARF's "via SMTP": the JSON in place of the
/// message, holding what its version 3 schema requires of a Spam report.
#[test]
fn xarf_is_written_where_it_can_be() {
    let raw = sent(AbuseReport {
        xarf: true,
        ..report(true)
    });
    let mail = mailparse::parse_mail(&raw).unwrap();
    assert_eq!(mail.ctype.params["report-type"], "feedback-report");
    assert!(
        mail.subparts[1]
            .get_body()
            .unwrap()
            .starts_with("Feedback-Type: xarf\r\n")
    );
    let part = &mail.subparts[2];
    assert_eq!(part.ctype.mimetype, "application/json");
    let json: serde_json::Value = serde_json::from_slice(&part.get_body_raw().unwrap()).unwrap();
    use base64::Engine as _;
    assert_eq!(
        json,
        serde_json::json!({
            "Version": "3",
            "ReporterInfo": {
                "ReporterType": "Person",
                "ReporterContactEmail": "user@example.com",
            },
            "Disclosure": false,
            "Report": {
                "ReportClass": "Activity",
                "ReportType": "Spam",
                "Date": "2005-03-08T18:00:00Z",
                "SourceIp": "192.0.2.1",
                "SmtpMailFromAddress": "somespammer@example.net",
                "SmtpRcptToAddress": "user@example.com",
                "Samples": [{
                    "ContentType": "message/rfc822",
                    "Base64Encoded": true,
                    "Description": "The message",
                    "Payload": base64::engine::general_purpose::STANDARD.encode(SPAM),
                }],
            },
        })
    );
    // Its schema needs the server's address and a date: ARF without them.
    for unknown in [
        AbuseReport {
            source_ip: None,
            ..report(true)
        },
        AbuseReport {
            arrival_date: String::new(),
            ..report(true)
        },
    ] {
        let raw = sent(AbuseReport {
            xarf: true,
            ..unknown
        });
        assert_eq!(parse(&raw).unwrap().kind, Kind::Abuse);
        let mail = mailparse::parse_mail(&raw).unwrap();
        assert_eq!(mail.subparts[2].ctype.mimetype, "message/rfc822");
    }
}
