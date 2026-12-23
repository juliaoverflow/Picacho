//! Rules' effects against a loopback outgoing server: forwards, redirects
//! and automatic replies as sent, each once; deleting for good; and rules
//! applied after sending.
use super::smtp_tests::{SmtpFixture, no_script, smtp_account};
use super::*;
use crate::manage::composing::{ComposeOptions, Template};
use crate::manage::organize::{Condition, Organizing, Rule, RuleAction, RuleField, RuleWhen};

/// A message from `from` in the POP3 account's inbox, with its source.
fn arrived(b: &Backend, a: &Account, n: u32, from: &str, extra_headers: &str) -> Result<Mail> {
    let id = format!("{}:pop:m{n}", a.id);
    let raw = format!(
        "Return-Path: <{from}>\r\nFrom: Ann <{from}>\r\nTo: QA <qa@example.com>\r\nSubject: Invoice {n}\r\nMessage-ID: <m{n}@example.net>\r\nDate: Sun, 29 Nov 2026 10:00:00 +0000\r\n{extra_headers}MIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nPlease pay invoice {n}.\r\n"
    );
    let mut m = parse_message(raw.as_bytes(), a, &id, Folder::Inbox, "", 0)?;
    m.unread = true;
    b.store.save_messages(std::slice::from_ref(&m))?;
    b.store.save_raw(&id, raw.as_bytes())?;
    Ok(m)
}

fn rule(when: RuleWhen, actions: Vec<RuleAction>) -> Rule {
    Rule {
        conditions: vec![Condition::contains(RuleField::Subject, "invoice")],
        actions,
        enabled: true,
        when,
        ..Rule::default()
    }
}

fn header_of(t: &smtp_tests::Transaction, name: &str) -> Option<String> {
    crate::manage::organize::header_in(&t.message, name)
}

#[test]
fn arriving_mail_is_forwarded_redirected_and_answered_once() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    let options = ComposeOptions {
        templates: vec![Template {
            name: "Away".into(),
            subject: String::new(),
            body: "Hi {first_name}, I'm away until Monday.".into(),
        }],
        ..ComposeOptions::default()
    };
    b.store.set_preference(
        crate::manage::composing::PREFERENCE,
        &serde_json::to_string(&options)?,
    )?;
    Organizing {
        rules: vec![rule(
            RuleWhen::Arriving,
            vec![
                RuleAction::Forward("boss@example.org".into()),
                RuleAction::Redirect("archive@example.org".into()),
                RuleAction::AutoReply("Away".into()),
                RuleAction::Star,
            ],
        )],
        ..Organizing::default()
    }
    .save(&b.store);
    let m = arrived(&b, &a, 1, "ann@example.net", "")?;
    crate::manage::organize::apply_to_arrivals(
        &b,
        &a,
        std::slice::from_ref(&m),
        &Default::default(),
    )?;
    // Seen again (the window and the background monitor both, or Apply
    // Rules Now): nothing is sent twice.
    crate::manage::organize::apply_to_arrivals(
        &b,
        &a,
        std::slice::from_ref(&m),
        &Default::default(),
    )?;
    crate::manage::organize::apply_to_inboxes(&b, std::slice::from_ref(&a))?;
    // Another message from the same sender: forwarded and redirected, but
    // not answered again this week.
    let m2 = arrived(&b, &a, 2, "ann@example.net", "")?;
    crate::manage::organize::apply_to_arrivals(
        &b,
        &a,
        std::slice::from_ref(&m2),
        &Default::default(),
    )?;
    // Mail from a list is forwarded, never answered.
    let m3 = arrived(
        &b,
        &a,
        3,
        "news@example.net",
        "List-Id: <news.example.net>\r\n",
    )?;
    crate::manage::organize::apply_to_arrivals(
        &b,
        &a,
        std::slice::from_ref(&m3),
        &Default::default(),
    )?;
    let seen = fixture.finish();
    let to = |t: &smtp_tests::Transaction| t.rcpt.join(" ");
    let forwards: Vec<_> = seen
        .transactions
        .iter()
        .filter(|t| to(t).contains("boss@example.org"))
        .collect();
    let redirects: Vec<_> = seen
        .transactions
        .iter()
        .filter(|t| to(t).contains("archive@example.org"))
        .collect();
    let replies: Vec<_> = seen
        .transactions
        .iter()
        .filter(|t| to(t).contains("ann@example.net"))
        .collect();
    assert_eq!(forwards.len(), 3, "{seen:#?}");
    assert_eq!(redirects.len(), 3);
    assert_eq!(replies.len(), 1, "once a week per sender, never to lists");
    // The forward: from the account, its text under the forwarded header.
    let f = forwards[0];
    assert_eq!(header_of(f, "subject").as_deref(), Some("Fwd: Invoice 1"));
    assert_eq!(
        header_of(f, "auto-submitted").as_deref(),
        Some("auto-generated")
    );
    assert!(header_of(f, "from").unwrap().contains("qa@example.com"));
    assert!(f.text().contains("Please pay invoice 1."));
    assert!(f.text().contains("---------- Forwarded message ----------"));
    // The redirect: the message itself, unchanged, the envelope naming
    // only where it goes.
    let r = redirects[0];
    assert_eq!(r.rcpt, vec!["RCPT TO:<archive@example.org>".to_owned()]);
    assert!(r.mail.contains("qa@example.com"));
    assert_eq!(
        header_of(r, "resent-to").as_deref(),
        Some("<archive@example.org>")
    );
    assert_eq!(
        header_of(r, "resent-from").as_deref(),
        Some("<qa@example.com>")
    );
    assert!(
        r.text().ends_with(
            &String::from_utf8(b.store.raw(&m.id)?.unwrap())?
                .split_once("\r\n\r\n")
                .unwrap()
                .1
        )
    );
    assert_eq!(
        header_of(r, "from").as_deref(),
        Some("Ann <ann@example.net>")
    );
    // The reply: the template, filled in, answering the message.
    let reply = replies[0];
    assert_eq!(
        header_of(reply, "subject").as_deref(),
        Some("Re: Invoice 1")
    );
    assert_eq!(
        header_of(reply, "auto-submitted").as_deref(),
        Some("auto-replied")
    );
    assert_eq!(
        header_of(reply, "in-reply-to").as_deref(),
        Some("<m1@example.net>")
    );
    assert!(reply.text().contains("Hi Ann, I'm away until Monday."));
    // The server's changes still happen.
    assert!(b.store.message(&m.id)?.unwrap().starred);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn rules_dont_answer_or_resend_the_accounts_own_automatic_mail() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    Organizing {
        rules: vec![rule(
            RuleWhen::Arriving,
            vec![
                RuleAction::Forward("qa@example.com".into()),
                RuleAction::Redirect("other@example.org".into()),
            ],
        )],
        ..Organizing::default()
    }
    .save(&b.store);
    // A forward of the account's own coming back to it…
    let looped = arrived(
        &b,
        &a,
        1,
        "qa@example.com",
        "Auto-Submitted: auto-generated\r\n",
    )?;
    // …and a message it redirected before.
    let resent = arrived(
        &b,
        &a,
        2,
        "ann@example.net",
        "Resent-From: <qa@example.com>\r\n",
    )?;
    crate::manage::organize::apply_to_arrivals(
        &b,
        &a,
        &[looped, resent.clone()],
        &Default::default(),
    )?;
    let seen = fixture.finish();
    // Only the second message's forward: nothing goes round again.
    assert_eq!(seen.transactions.len(), 1, "{seen:#?}");
    assert!(seen.transactions[0].rcpt[0].contains("qa@example.com"));
    assert!(seen.transactions[0].text().contains("Invoice 2"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn delete_forever_removes_without_trash() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    Organizing {
        rules: vec![rule(
            RuleWhen::Arriving,
            vec![RuleAction::MarkRead, RuleAction::DeleteForever],
        )],
        ..Organizing::default()
    }
    .save(&b.store);
    let m = arrived(&b, &a, 1, "ann@example.net", "")?;
    let keep = Mail {
        subject: "Lunch?".into(),
        ..arrived(&b, &a, 2, "ann@example.net", "")?
    };
    b.store.save_messages(std::slice::from_ref(&keep))?;
    crate::manage::organize::apply_to_arrivals(
        &b,
        &a,
        &[m.clone(), keep.clone()],
        &Default::default(),
    )?;
    assert!(b.store.message(&m.id)?.is_none(), "gone, not in Trash");
    assert!(b.store.summaries(&a.id, Folder::Trash)?.is_empty());
    assert!(b.store.message(&keep.id)?.is_some());
    fixture.finish();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn after_sending_rules_see_the_message_as_sent() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    Organizing {
        rules: vec![
            Rule {
                conditions: vec![Condition::contains(RuleField::To, "client.example")],
                ..rule(
                    RuleWhen::Sent,
                    vec![
                        RuleAction::Star,
                        RuleAction::Forward("crm@example.org".into()),
                    ],
                )
            },
            // Arriving-mail rules don't apply to mail sent.
            Rule {
                conditions: vec![Condition::contains(RuleField::Subject, "quote")],
                ..rule(RuleWhen::Arriving, vec![RuleAction::Trash])
            },
        ],
        ..Organizing::default()
    }
    .save(&b.store);
    let d = Draft {
        id: "to-client".into(),
        account: a.id.clone(),
        to: "Cy <cy@client.example>".into(),
        subject: "Your quote".into(),
        body: "Attached is your quote.".into(),
        ..Draft::default()
    };
    b.store.save_draft(&d)?;
    let notes = b.send_noting(&a, &d)?;
    assert!(notes.is_empty(), "{notes:?}");
    // Not to a client: no rule.
    let other = Draft {
        id: "to-friend".into(),
        to: "dee@example.net".into(),
        ..d.clone()
    };
    b.store.save_draft(&other)?;
    b.send(&a, &other)?;
    let seen = fixture.finish();
    assert_eq!(seen.transactions.len(), 3, "{seen:#?}");
    let forward = seen
        .transactions
        .iter()
        .find(|t| t.rcpt.iter().any(|r| r.contains("crm@example.org")))
        .context("forwarded")?;
    assert_eq!(
        header_of(forward, "subject").as_deref(),
        Some("Fwd: Your quote")
    );
    assert!(forward.text().contains("Attached is your quote."));
    // The copy in Sent (kept here for POP3) is starred; the forward,
    // sent by a rule, isn't itself taken by the after-sending rule.
    let sent = b.store.summaries(&a.id, Folder::Sent)?;
    let starred: Vec<&Mail> = sent.iter().filter(|m| m.starred).collect();
    assert_eq!(starred.len(), 1, "{sent:#?}");
    assert!(starred[0].to.contains("cy@client.example"));
    assert!(!b.store.has_pending_sent(&a.id)?);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
