use super::super::super::tests::{act, center, frame, open, store};
use super::*;
use std::prelude::v1::test;

fn has_entry(entries: Vec<Entry>) -> bool {
    entries
        .iter()
        .any(|e| matches!(e, Entry::Item { label, .. } if *label == t!("abuse-report-menu")))
}

/// Nothing is sent by opening the dialog: it shows whom the report goes to
/// and what is in it, and waits for Send Report.
#[gpui::test]
fn a_report_is_shown_before_it_is_sent(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let (view, cx) = open(store.clone(), cx);
    let raw = b"Received: from x (x [192.0.2.1]) by mx.example.com with ESMTP; Tue, 8 Mar 2005 14:00:00 -0400\r\nFrom: Bank <help@bank.example>\r\nTo: work@example.com\r\nSubject: Act now\r\n\r\nPay\r\n";
    let mail = |id: &str, folder: Folder| Mail {
        id: id.into(),
        account: a.id.as_str().into(),
        folder,
        from: "help@bank.example".into(),
        subject: "Act now".into(),
        ..Mail::default()
    };
    store.save_messages(&[mail("i1", Folder::Inbox)]).unwrap();
    store.save_raw("i1", raw).unwrap();
    view.update_in(cx, |this, _, cx| {
        this.accounts = vec![a.clone()];
        for (id, folder) in [("i1", Folder::Inbox), ("s1", Folder::Sent)] {
            this.messages.push(mail(id, folder).into());
        }
        cx.notify();
    });
    view.read_with(cx, |this, _| {
        assert!(has_entry(this.mail_group(Some("i1"), MailGroup::Sender)));
        assert!(!has_entry(this.mail_group(Some("s1"), MailGroup::Sender)));
    });

    act(
        &view,
        Action::AbuseReport(AbuseAction::Open("i1".into())),
        cx,
    );
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::AbuseReport));
        let plan = this.abuse_report.plan.as_ref().unwrap().as_ref().unwrap();
        // The From header's domain isn't offered.
        assert_eq!(plan.recipients.len(), 1);
        assert_eq!(plan.recipients[0].address, "abuse@example.com");
        assert!(this.abuse_report.attached() == Attached::Whole);
    });
    for shown in [
        "abuse-report-explained",
        "abuse-report-to-0",
        "abuse-report-whole",
        "abuse-report-facts",
    ] {
        assert!(cx.debug_bounds(shown).is_some(), "{shown}");
    }
    let headers = center(cx, "abuse-report-headers");
    cx.simulate_click(headers, Modifiers::none());
    view.read_with(cx, |this, _| {
        assert!(this.abuse_report.attached() == Attached::Headers)
    });

    // Closed without sending, nothing happened.
    act(&view, Action::Close, cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_none() && this.abuse_report.reported.is_empty());
    });
}

/// Mail nobody can be told to have sent offers nobody, and no way to send.
#[gpui::test]
fn without_a_verified_sender_there_is_nothing_to_send(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "me@gmail.com".into();
    store.save_account(&a).unwrap();
    let (view, cx) = open(store.clone(), cx);
    let mail = Mail {
        id: "i1".into(),
        account: a.id.as_str().into(),
        ..Mail::default()
    };
    store.save_messages(std::slice::from_ref(&mail)).unwrap();
    store
        .save_raw("i1", b"From: Bank <help@bank.example>\r\n\r\nPay\r\n")
        .unwrap();
    view.update_in(cx, |this, _, cx| {
        this.accounts = vec![a.clone()];
        this.messages.push(mail.into());
        cx.notify();
    });
    act(
        &view,
        Action::AbuseReport(AbuseAction::Open("i1".into())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("abuse-report-nobody").is_some());
    assert!(cx.debug_bounds("abuse-report-spam-tells").is_some());
    act(&view, Action::AbuseReport(AbuseAction::Send), cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::AbuseReport));
    });
}

/// RFC 9477: the sender gets only what names the message unless more is
/// picked for it, and what was picked for someone else doesn't carry over.
#[gpui::test]
fn the_sender_gets_the_least_by_default(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    let raw = b"From: Shop <news@shop.example>\r\nSubject: Deals\r\nMessage-ID: <1@shop.example>\r\nCFBL-Address: fbl@shop.example\r\n\r\nBuy\r\n";
    let mut a = Account::new(Provider::Imap);
    a.email = "work@example.com".into();
    let mut details = crate::sync::mime::details(raw, false);
    details.signatures = vec![crate::sync::cfbl::DkimSignature {
        domain: "shop.example".into(),
        headers: vec!["From".into(), "CFBL-Address".into()],
        partial: false,
    }];
    let plan =
        crate::manage::backend::abuse_reports::plan(&a, &Mail::default(), raw, &details, |_| true);
    assert_eq!(plan.recipients[1].reason, Reason::Feedback);
    view.update_in(cx, |this, _, cx| {
        this.show_abuse_plan(Mail::default(), plan);
        cx.notify();
    });
    frame(cx);
    let attached =
        |cx: &mut VisualTestContext| view.read_with(cx, |this, _| this.abuse_report.attached());
    assert_eq!(attached(cx), Attached::Whole);
    assert!(cx.debug_bounds("abuse-report-identifiers").is_none());
    let click = |cx: &mut VisualTestContext, id: &'static str| {
        let at = center(cx, id);
        cx.simulate_click(at, Modifiers::none());
        frame(cx);
    };
    click(cx, "abuse-report-headers");
    click(cx, "abuse-report-to-1");
    assert_eq!(attached(cx), Attached::Identifiers);
    assert!(cx.debug_bounds("abuse-report-tells-sender").is_some());
    click(cx, "abuse-report-headers");
    assert_eq!(attached(cx), Attached::Headers);
    click(cx, "abuse-report-to-0");
    assert_eq!(attached(cx), Attached::Whole);
    assert!(cx.debug_bounds("abuse-report-tells-sender").is_none());
}
