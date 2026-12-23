use super::*;
use crate::manage::backend::smtp_tests::{SmtpFixture, no_script, smtp_account};
use crate::sync::mime::Arrival;
use std::prelude::v1::test;

fn checked() -> Details {
    Details {
        from: "Your Bank <help@bank.example.com>".into(),
        checked: true,
        ..Details::default()
    }
}

fn offered(own: &str, details: &Details) -> Vec<(String, Reason)> {
    recipients(own, details, |_| true)
        .0
        .into_iter()
        .map(|r| (r.address, r.reason))
        .collect()
}

/// The From header, Reply-To, and failed or missing checks name nobody.
#[test]
fn unverified_senders_are_never_offered() {
    let mut details = checked();
    details.reply_to = "help@bank.example.com".into();
    details.return_path = Some("bounce@bank.example.com".into());
    for failed in ["fail", "softfail", "temperror", "permerror", "none"] {
        details.spf = Some(failed.into());
        details.dkim = Some(failed.into());
        assert!(offered("me@gmail.com", &details).is_empty(), "{failed}");
    }
}

#[test]
fn verified_domains_are_offered_at_their_registered_name() {
    let mut details = checked();
    details.signed_by = vec!["mail.shop.example.com".into(), "esp.example.net".into()];
    details.mailed_by = Some("bounces.example.net".into());
    details.from = "Shop <news@shop.example.com>".into();
    // Who only carries the From domain's mail first; each once.
    assert_eq!(
        offered("me@gmail.com", &details),
        [
            ("abuse@example.net".to_owned(), Reason::Signed),
            ("abuse@example.com".to_owned(), Reason::Signed),
        ]
    );
    // One that takes no mail is left out.
    let (found, _) = recipients("me@gmail.com", &details, |d| d != "example.net");
    assert_eq!(found.len(), 1);
    // A signature that covers only the text's start vouches for nothing.
    details.partly_signed = true;
    assert_eq!(
        offered("me@gmail.com", &details),
        [("abuse@example.net".to_owned(), Reason::Mailed)]
    );
}

/// RFC 6650 §5.3: the mailbox's provider first, but not where its Spam
/// folder is how it is told.
#[test]
fn the_accounts_own_provider_comes_first() {
    let mut details = checked();
    details.signed_by = vec!["example.net".into(), "example.org".into()];
    assert_eq!(
        offered("me@mail.example.org", &details),
        [
            ("abuse@example.org".to_owned(), Reason::Provider),
            ("abuse@example.net".to_owned(), Reason::Signed),
        ]
    );
    let (_, spam_tells) = recipients("me@gmail.com", &details, |_| true);
    assert!(spam_tells);
    let (_, spam_tells) = recipients("me@example.org", &details, |_| true);
    assert!(!spam_tells);
}

const RAW: &[u8] = b"Return-Path: <bounce@example.net>\r\n\
Received: from mx (localhost [127.0.0.1]) by mx.example.org with LMTP; Tue, 8 Mar 2005 14:00:05 -0400\r\n\
Received: from mail.example.net (mail.example.net [192.0.2.1]) by mx.example.org with ESMTP; Tue, 8 Mar 2005 14:00:00 -0400\r\n\
Return-Path: <boss@bank.example.com>\r\n\
From: Bank <help@bank.example.com>\r\n\
Subject: Act now\r\n\
\r\n\
Pay\r\n";

fn arrived() -> Details {
    Details {
        arrival: Some(Arrival {
            ip: Some("192.0.2.1".parse().unwrap()),
            helo: "mail.example.net".into(),
            by: "mx.example.org".into(),
            tls: false,
        }),
        spf: Some("pass".into()),
        ..checked()
    }
}

/// An envelope sender only the sender wrote down isn't reported, nor what
/// SPF made of it.
#[test]
fn a_forged_return_path_counts_for_nothing() {
    let mut a = Account::new(Provider::Imap);
    a.email = "me@gmail.com".into();
    let m = Mail::default();
    let mut details = arrived();
    details.return_path = Some("bounce@example.net".into());
    details.mailed_by = Some("example.net".into());
    let noted = plan(&a, &m, RAW, &details, |_| true);
    assert_eq!(
        noted.report.mail_from.as_deref(),
        Some("bounce@example.net")
    );
    assert_eq!(noted.recipients.len(), 1);
    assert_eq!(noted.report.results, "spf=pass smtp.mailfrom=example.net");
    assert_eq!(noted.report.arrival_date, "Tue, 8 Mar 2005 18:00:05 +0000");
    assert_eq!(noted.report.source_ip, "192.0.2.1".parse().ok());

    let forged = &RAW[RAW.iter().position(|&b| b == b'\n').unwrap() + 1..];
    details.return_path = Some("boss@bank.example.com".into());
    details.mailed_by = Some("bank.example.com".into());
    let forged = plan(&a, &m, forged, &details, |_| true);
    assert_eq!(forged.report.mail_from, None);
    assert!(forged.recipients.is_empty());
    assert_eq!(forged.report.results, "");
}

#[test]
fn a_report_holds_what_was_chosen() {
    let mut a = Account::new(Provider::Imap);
    a.email = "me@example.org".into();
    let whole = plan(&a, &Mail::default(), RAW, &arrived(), |_| true);
    let to = whole.recipients[0].clone();
    assert!(whole.report_to(&to, true).whole);
    assert_eq!(whole.report_to(&to, true).original, RAW);
    let headers = whole.report_to(&to, false);
    assert!(!headers.whole && headers.original.ends_with(b"Subject: Act now\r\n"));
    // Too long to attach whole, whatever was asked.
    let long = [RAW, &[b'x'; 1200], b"\r\n"].concat();
    let long = plan(&a, &Mail::default(), &long, &arrived(), |_| true);
    assert!(!long.whole_fits && !long.report_to(&to, true).whole);
}

#[test]
fn check_results_are_written_as_rfc_8601_does() {
    let mut details = arrived();
    details.dkim = Some("pass".into());
    details.signed_by = vec!["a.example".into(), "b.example".into()];
    details.dmarc = Some("fail".into());
    details.mailed_by = Some("a.example".into());
    assert_eq!(
        results(&details),
        "dkim=pass header.d=a.example; dkim=pass header.d=b.example; spf=pass smtp.mailfrom=a.example; dmarc=fail"
    );
    details.dkim = Some(crate::sync::auth::UNVERIFIABLE.into());
    details.dmarc = Some(crate::sync::auth::UNVERIFIABLE.into());
    details.spf = None;
    assert_eq!(results(&details), "");
}

/// Sent as the account's other mail: from its address, so an abuse desk can
/// answer (RFC 6650 §5.5), and read back by the same parser.
#[test]
fn a_confirmed_report_goes_out_through_the_account() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    let mut details = arrived();
    details.subject = "Act now".into();
    details.signed_by = vec!["example.net".into()];
    let plan = plan(&a, &Mail::default(), RAW, &details, |_| true);
    let to = plan.recipients.last().unwrap().clone();
    assert_eq!(to.address, "abuse@example.net");
    let stranger = Recipient {
        address: "abuse@bank.example".into(),
        ..to.clone()
    };
    assert!(b.send_abuse_report(&a, &plan, &stranger, true).is_err());
    b.send_abuse_report(&a, &plan, &to, true)?;
    let seen = fixture.finish();
    assert_eq!(seen.transactions.len(), 1, "{seen:#?}");
    let t = &seen.transactions[0];
    assert!(t.mail.contains("<qa@example.com>"), "{}", t.mail);
    assert_eq!(t.rcpt, ["RCPT TO:<abuse@example.net>"]);
    let header = |name| crate::manage::organize::header_in(&t.message, name);
    assert_eq!(header("subject").as_deref(), Some("FW: Act now"));
    let read = crate::sync::arf::parse(&t.message).unwrap();
    assert_eq!(read.rcpt_to, ["qa@example.com"]);
    assert_eq!(read.source_ip, "192.0.2.1");
    assert_eq!(read.domains, ["example.net"]);
    assert_eq!(read.original.from, "Bank <help@bank.example.com>");
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}
