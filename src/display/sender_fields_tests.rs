//! Labels, writers and kinds of message in the window: marks in rows and
//! the reader on both layouts, another writer never shown as the sender,
//! and the composer's label.
use super::super::super::tests::{act, center, frame, open, store, two_accounts};
use super::*;
use crate::manage::impersonation::{FREQUENT_RECEIVED, Impersonation};
use crate::manage::message_context::MessageContext;
use crate::manage::policy;
use std::prelude::v1::test;

fn label(value: &str) -> SecurityLabel {
    SecurityLabel::parse(value.as_bytes()).unwrap()
}

/// The organization's labels, on this test's thread.
fn offering(labels: &[&str]) -> policy::testing::Guard {
    policy::testing::set(policy::Policy {
        security_labels: labels.iter().map(|l| label(l)).collect(),
        ..Default::default()
    })
}

#[gpui::test]
fn labels_and_kinds_are_marked_in_rows_and_the_reader(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let (id, other) = view.update_in(cx, |this, _, cx| {
        let mut m = this.messages.edit(0);
        m.set_security_label(Some(label(
            "marking=\"EXAMPLE CONFIDENTIAL\"; fgcolor=black; bgcolor=red",
        )));
        m.set_context(MessageContext::Fax);
        let id = m.id.clone();
        drop(m);
        let other = this.messages.id(1).to_owned();
        this.selected = Some(id.clone());
        cx.notify();
        (id, other)
    });
    let mark = |kind: &str, id: &str| -> &'static str { format!("{kind}-{id}").leak() };
    for mobile in [false, true] {
        view.update(cx, |this, cx| {
            this.mobile.on = mobile;
            cx.notify();
        });
        if mobile {
            cx.simulate_resize(size(px(390.), px(844.)));
        }
        frame(cx);
        let banner = cx.debug_bounds("security-label-banner").expect("shown");
        assert!(banner.size.width > px(200.), "across the message");
        assert!(cx.debug_bounds("message-context").is_some());
        if mobile {
            act(&view, Action::BackToList, cx);
            frame(cx);
        }
        assert!(cx.debug_bounds(mark("security-label", &id)).is_some());
        assert!(cx.debug_bounds(mark("message-context", &id)).is_some());
        assert!(cx.debug_bounds(mark("security-label", &other)).is_none());
        assert!(cx.debug_bounds(mark("message-context", &other)).is_none());
    }
    view.update(cx, |this, _| {
        let m = this.messages.find(&id).unwrap().to_mail();
        let spoken = this.spoken_row(&m, "Alex");
        assert!(
            spoken.contains("Security label: EXAMPLE CONFIDENTIAL, Fax"),
            "{spoken}"
        );
        let details = this.sender_field_details(&m, &[]);
        assert_eq!(details[0], ("label:", "EXAMPLE CONFIDENTIAL".to_owned()));
        assert_eq!(details[1], ("kind:", "Fax".to_owned()));
    });
}

/// Mail heard often from Ana, and mail naming her as its writer: through a
/// list, straight from someone unknown, and with a List-Id made up.
#[gpui::test]
fn another_writer_never_passes_for_the_sender(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let mail = |id: &str, from: &str, sender: &str, more: &str| {
        let raw = format!(
            "From: {sender} <{from}>\r\n{more}Subject: Message {id}\r\nMessage-ID: <{id}@x>\r\nDate: Mon, 23 Nov 2026 10:00:00 +0000\r\n\r\nText\r\n"
        );
        crate::sync::mime::parse_message(
            raw.as_bytes(),
            &a,
            &format!("{}:{id}", a.id),
            Folder::Inbox,
            "INBOX",
            1,
        )
        .unwrap()
    };
    let list = "List-Id: <users.lists.example.net>\r\n";
    let heard = FREQUENT_RECEIVED;
    let mut mails: Vec<Mail> = (0..heard)
        .map(|i| mail(&format!("ana{i}"), "ana@acmeworks.com", "Ana Lima", ""))
        .collect();
    mails.extend((0..heard).map(|i| {
        mail(
            &format!("list{i}"),
            "users@lists.example.net",
            "Ana Lima via Users",
            &format!("{list}Author: Ana Lima <ana@acmeworks.com>\r\n"),
        )
    }));
    let by_ana = "Author: Ana Lima <ana@acmeworks.com>\r\n";
    mails.push(mail("direct", "eve@evil.example", "Eve", by_ana));
    mails.push(mail(
        "claimed",
        "eve@evil.example",
        "Eve",
        &format!("{list}{by_ana}"),
    ));
    mails.push(mail(
        "newlist",
        "mallory@other.example",
        "Mallory",
        &format!("List-Id: <users.other.example>\r\n{by_ana}"),
    ));
    store.save_messages(&mails).unwrap();
    let (view, cx) = open(store, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(
        &view,
        Action::OpenMailbox(a.id.clone(), Folder::Inbox.into()),
        cx,
    );
    let row = |view: &Entity<MailApp>, cx: &mut VisualTestContext, id: &str| {
        let id = format!("{}:{id}", a.id);
        view.read_with(cx, |this, _| {
            this.row_author(&this.messages.find(&id).unwrap().to_mail())
        })
    };
    // Until names can be checked, rows keep to From.
    assert_eq!(row(&view, cx, "list0"), None);
    let read = |view: &Entity<MailApp>, cx: &mut VisualTestContext, id: &str| {
        act(view, Action::Select(format!("{}:{id}", a.id)), cx);
        cx.run_until_parked();
        frame(cx);
    };
    read(&view, cx, "list0");
    assert!(cx.debug_bounds("message-author").is_some());
    assert!(cx.debug_bounds("impersonation-banner").is_none());
    assert_eq!(row(&view, cx, "list0").as_deref(), Some("Ana Lima"));
    for id in ["direct", "claimed", "newlist", "ana0"] {
        assert_eq!(row(&view, cx, id), None, "{id}");
    }
    // Straight from someone else: said not to be verified, with the warning
    // a borrowed name gets.
    read(&view, cx, "direct");
    assert!(cx.debug_bounds("message-author").is_some());
    assert!(cx.debug_bounds("impersonation-banner").is_some());
    view.read_with(cx, |this, _| {
        let m = this.selected_ref().unwrap();
        assert_eq!((&*m.sender, &*m.from), ("Eve", "eve@evil.example"));
        let said = author_text(m).unwrap();
        assert!(said.contains("not verified"), "{said}");
        assert!(matches!(
            this.sender_impersonation(m),
            Some(Impersonation::Name { address, .. }) if address == "eve@evil.example"
        ));
        assert!(!this.control.is_vip("ana@acmeworks.com"));
    });
    // From its own sender, there is nothing to say.
    read(&view, cx, "ana0");
    assert!(cx.debug_bounds("message-author").is_none());
    // A reply goes to who sent it, not to who it names.
    read(&view, cx, "direct");
    view.update_in(cx, |this, w, cx| this.new_compose(1, w, cx));
    view.read_with(cx, |this, cx| {
        let to = this.composers[0].read(cx).draft.to.clone();
        assert!(to.contains("eve@evil.example"), "{to}");
        assert!(!to.contains("ana@acmeworks.com"), "{to}");
    });
}

#[gpui::test]
fn the_composer_offers_the_organizations_labels(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    // None offered: nothing there.
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    frame(cx);
    assert!(cx.debug_bounds("compose-security-label").is_none());
    let _policy = offering(&["marking=PUBLIC", "marking=SECRET; bgcolor=red"]);
    frame(cx);
    assert!(cx.debug_bounds("compose-security-label").is_some());
    assert!(cx.debug_bounds("compose-security-label-1").is_none());
    let toggle = center(cx, "compose-security-label-toggle");
    cx.simulate_click(toggle, Modifiers::none());
    frame(cx);
    // None, PUBLIC, SECRET.
    let secret = center(cx, "compose-security-label-2");
    cx.simulate_click(secret, Modifiers::none());
    frame(cx);
    assert!(
        cx.debug_bounds("compose-security-label-2").is_none(),
        "closed"
    );
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update(cx, |c, cx| {
        assert_eq!(
            c.draft.security_label,
            Some(label("marking=SECRET; bgcolor=red"))
        );
        c.save(cx);
    });
    cx.run_until_parked();
    let id = composer.read_with(cx, |c, _| c.draft.id.clone());
    if let Some(kept) = store.draft(&id).unwrap() {
        assert_eq!(kept.security_label.unwrap().marking, "SECRET");
    }
    // An account whose service has no place for a label says so.
    composer.update(cx, |c, cx| {
        assert!(c.security_label_problem_for_test().is_none());
        c.set_provider_for_test(Provider::Proton);
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("compose-security-label-note").is_some());
}

/// An answer starts with its original's label; where that isn't offered,
/// the composer says what it was.
#[gpui::test]
fn answers_keep_or_mention_the_originals_label(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let _policy = offering(&["marking=PUBLIC", "marking=SECRET"]);
    for (original, mode, starts) in [
        ("marking=Secret", 1, Some("SECRET")),
        ("marking=Secret", 3, Some("SECRET")),
        ("marking=\"TOP SECRET\"", 1, None),
    ] {
        view.update_in(cx, |this, w, cx| {
            this.composers.clear();
            this.inline_replies.clear();
            let mut m = this.messages.edit(0);
            m.set_security_label(Some(label(original)));
            m.set_context(MessageContext::Voice);
            let id = m.id.clone();
            drop(m);
            this.selected = Some(id);
            this.new_compose(mode, w, cx);
        });
        frame(cx);
        view.read_with(cx, |this, cx| {
            let d = &this.composers[0].read(cx).draft;
            assert_eq!(
                d.security_label.as_ref().map(|l| l.marking.as_str()),
                starts
            );
            // Forwarded, it stays the kind of message it was.
            let kept = if mode == 3 {
                MessageContext::Voice
            } else {
                MessageContext::None
            };
            assert_eq!(d.context, kept);
        });
        assert_eq!(
            cx.debug_bounds("compose-security-label-note").is_some(),
            starts.is_none()
        );
    }
}
