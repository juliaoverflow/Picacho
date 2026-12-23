//! Redirect (`redirect.rs`): the message as sent on, against a loopback
//! outgoing server, and how each kind of account redirects.
use super::redirect::*;
use super::smtp_tests::{SmtpFixture, Transaction, no_script, smtp_account};
use super::*;
use crate::manage::model::{Identity, OutgoingServer};

/// A message from Ann in the POP3 account's inbox, with its source:
/// delivered (a Return-Path), a folded header, and `extra` fields.
fn arrived(b: &Backend, a: &Account, n: u32, extra: &str) -> Result<(Mail, String)> {
    let id = format!("{}:pop:r{n}", a.id);
    let raw = format!(
        "Return-Path: <ann@example.net>\r\nDelivered-To: qa@example.com\r\nDKIM-Signature: v=1; a=rsa-sha256; d=example.net;\r\n\tb=abc\r\nFrom: Ann <ann@example.net>\r\nTo: QA <qa@example.com>, team@example.com\r\nSubject: Plans {n}\r\nMessage-ID: <r{n}@example.net>\r\nDate: Sun, 29 Nov 2026 10:00:00 +0000\r\n{extra}MIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nThe plans, as promised.\r\n.\r\nA line with only a dot above.\r\n"
    );
    let mut m = parse_message(raw.as_bytes(), a, &id, Folder::Inbox, "", 0)?;
    m.unread = true;
    b.store.save_messages(std::slice::from_ref(&m))?;
    b.store.save_raw(&id, raw.as_bytes())?;
    Ok((m, raw))
}

fn header_of(t: &Transaction, name: &str) -> Option<String> {
    crate::manage::organize::header_in(&t.message, name)
}

#[test]
fn a_redirect_goes_on_unchanged_with_resent_fields() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    // Resent by this account before: a rule wouldn't resend it (a loop),
    // but asked to, Redirect does.
    let (m, raw) = arrived(
        &b,
        &a,
        1,
        "Resent-From: <qa@example.com>\r\nBcc: hidden@example.org\r\n",
    )?;
    let sent = b.redirect(
        &a,
        &m,
        "Bo <bo@example.org>, cy@example.org, BO@example.org",
    )?;
    assert_eq!(
        sent,
        Redirected {
            to: vec!["bo@example.org".into(), "cy@example.org".into()],
            attached: false,
            encrypted: false,
        }
    );
    let seen = fixture.finish();
    assert_eq!(seen.transactions.len(), 1, "{seen:#?}");
    let t = &seen.transactions[0];
    // The envelope: from the account, to the new recipients only (not the
    // message's own To).
    assert!(t.mail.contains("<qa@example.com>"), "{}", t.mail);
    assert_eq!(
        t.rcpt,
        vec![
            "RCPT TO:<bo@example.org>".to_owned(),
            "RCPT TO:<cy@example.org>".to_owned()
        ]
    );
    // The Resent- block in front, newest first (RFC 5322 §3.6.6).
    let text = t.text();
    assert!(
        text.starts_with("Resent-From: <qa@example.com>\r\nResent-Date: "),
        "{text}"
    );
    assert_eq!(
        header_of(t, "resent-to").as_deref(),
        Some("<bo@example.org>, <cy@example.org>")
    );
    let resent_id = header_of(t, "resent-message-id").unwrap();
    assert!(resent_id.starts_with('<') && resent_id.ends_with("@example.com>"));
    assert_ne!(resent_id, "<r1@example.net>");
    // The original sender, subject and id as they were.
    assert_eq!(
        header_of(t, "from").as_deref(),
        Some("Ann <ann@example.net>")
    );
    assert_eq!(header_of(t, "subject").as_deref(), Some("Plans 1"));
    assert_eq!(
        header_of(t, "message-id").as_deref(),
        Some("<r1@example.net>")
    );
    // Delivery's Return-Path and the Bcc are left out; the rest, the
    // signature's folded field included, is byte for byte.
    assert!(!text.contains("Return-Path"));
    assert!(!text.contains("hidden@example.org"));
    let expected = raw
        .replace("Return-Path: <ann@example.net>\r\n", "")
        .replace("Bcc: hidden@example.org\r\n", "");
    assert!(text.ends_with(&expected), "{text}");
    // Marked forwarded.
    assert!(b.store.message(&m.id)?.unwrap().forwarded);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn a_redirect_is_from_the_address_it_was_sent_to() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, mut a, path) = smtp_account(&fixture)?;
    // Through its own server (the same fixture, as another).
    a.identities.push(Identity {
        id: "team".into(),
        email: "team@example.com".into(),
        smtp: Some(OutgoingServer {
            host: "localhost".into(),
            port: fixture.port,
            ..Default::default()
        }),
        ..Default::default()
    });
    let (m, _) = arrived(&b, &a, 2, "")?;
    assert_eq!(
        redirect_route(&a, &m),
        RedirectRoute::Smtp {
            identity: Some("team".into())
        }
    );
    b.redirect(&a, &m, "bo@example.org")?;
    let seen = fixture.finish();
    let t = &seen.transactions[0];
    assert!(t.mail.contains("<team@example.com>"), "{}", t.mail);
    assert_eq!(
        header_of(t, "resent-from").as_deref(),
        Some("<team@example.com>")
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn nothing_is_sent_for_bad_addresses_drafts_or_another_accounts_mail() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    let (m, _) = arrived(&b, &a, 3, "")?;
    for bad in [
        "",
        " , ",
        "bo",
        "bo@localhost",
        "bo@example.org\r\nRCPT TO:<eve@example.org>",
        "\"a\\\"b\"@example.org",
    ] {
        assert!(b.redirect(&a, &m, bad).is_err(), "{bad:?}");
    }
    let draft = Mail {
        folder: Folder::Drafts,
        ..m.clone()
    };
    assert!(b.redirect(&a, &draft, "bo@example.org").is_err());
    let elsewhere = Mail {
        account: "other".into(),
        ..m.clone()
    };
    assert!(b.redirect(&a, &elsewhere, "bo@example.org").is_err());
    let seen = fixture.finish();
    assert!(seen.transactions.is_empty(), "{seen:#?}");
    assert!(!b.store.message(&m.id)?.unwrap().forwarded);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn each_kind_of_account_redirects_its_own_way() {
    let mail = Mail {
        to: "qa@example.com".into(),
        ..Mail::default()
    };
    let mut a = Account::new(Provider::Imap);
    a.email = "qa@example.com".into();
    assert_eq!(
        redirect_route(&a, &mail),
        RedirectRoute::Smtp { identity: None }
    );
    // The account's own address, listed as a sending address too, is
    // still the account's.
    a.identities.push(Identity {
        id: "self".into(),
        email: "QA@example.com".into(),
        ..Default::default()
    });
    assert_eq!(
        redirect_route(&a, &mail),
        RedirectRoute::Smtp { identity: None }
    );
    let mut jmap = Account::new(Provider::Jmap);
    jmap.email = "qa@example.com".into();
    assert_eq!(redirect_route(&jmap, &mail), RedirectRoute::Jmap);
    // Services that take recipients from the message's headers.
    for provider in [Provider::Proton, Provider::Ews] {
        let mut other = Account::new(provider);
        other.email = "qa@example.com".into();
        assert_eq!(redirect_route(&other, &mail), RedirectRoute::Attachment);
        // ...unless the address it came to has an SMTP server of its own.
        other.identities.push(Identity {
            id: "own".into(),
            email: "own@example.com".into(),
            smtp: Some(OutgoingServer {
                host: "smtp.example.com".into(),
                port: 587,
                ..Default::default()
            }),
            ..Default::default()
        });
        let to_own = Mail {
            to: "qa@example.com, Own <own@example.com>".into(),
            ..mail.clone()
        };
        assert_eq!(
            redirect_route(&other, &to_own),
            RedirectRoute::Smtp {
                identity: Some("own".into())
            }
        );
    }
}

#[test]
fn recipients_are_checked_and_counted() -> Result<()> {
    assert_eq!(
        redirect_recipients("Bo <bo@example.org>, cy@example.org, CY@example.org")?,
        ["bo@example.org", "cy@example.org"]
    );
    let many: Vec<String> = (0..=MAX_REDIRECT_RECIPIENTS)
        .map(|n| format!("p{n}@example.org"))
        .collect();
    assert!(redirect_recipients(&many.join(", ")).is_err());
    assert_eq!(
        redirect_recipients(&many[..MAX_REDIRECT_RECIPIENTS].join(", "))?.len(),
        MAX_REDIRECT_RECIPIENTS
    );
    for bad in [
        "bo@",
        "@example.org",
        "bo@example",
        "bo@.org",
        "bo@example.org.",
    ] {
        assert!(redirect_recipients(bad).is_err(), "{bad}");
    }
    Ok(())
}

#[test]
fn a_message_is_readied_for_resending() -> Result<()> {
    // Folded fields go with their field, kept or left out.
    let raw = b"From mbox-separator Sun Nov 29 10:00:00 2026\r\nReturn-Path:\r\n <a@example.net>\r\nReceived: from x\r\n\tby y\r\nBCC: z@example.org\r\nStatus: RO\r\nX-Status: A\r\nContent-Length: 4\r\nFrom: a@example.net\r\n\r\nBody\r\nReturn-Path: in the body stays\r\n";
    let out = for_resending(raw)?;
    assert_eq!(
        String::from_utf8(out)?,
        "Received: from x\r\n\tby y\r\nFrom: a@example.net\r\n\r\nBody\r\nReturn-Path: in the body stays\r\n"
    );
    // Header fields only: the blank line that ends them is added.
    assert_eq!(
        for_resending(b"From: a@example.net\r\nSubject: x\r\n")?,
        b"From: a@example.net\r\nSubject: x\r\n\r\n"
    );
    // Kept with bare LFs: sent with CRLF, as SMTP needs.
    assert_eq!(
        for_resending(b"Return-Path: <a@example.net>\nFrom: a@example.net\n\nBody\n")?,
        b"From: a@example.net\r\n\r\nBody\r\n"
    );
    // Not a message.
    for bad in [
        &b""[..],
        b"no colon here\r\n\r\nbody",
        b" folded first: x\r\n\r\n",
        b"\r\nbody",
        b"Bad Name: x\r\n\r\n",
        b"From: unterminated",
    ] {
        assert!(
            for_resending(bad).is_err(),
            "{:?}",
            String::from_utf8_lossy(bad)
        );
    }
    Ok(())
}
