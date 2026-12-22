//! Senders who could pass for someone else, in the window: the reader's
//! banner for a known name from an unfamiliar address and for a look-alike
//! domain, none for familiar senders, trusting a sender from the banner
//! (saved, and listed in Settings → Reading), and turning the warnings off.
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::impersonation::{FREQUENT_RECEIVED, Impersonation, Likeness};
use std::prelude::v1::test;

/// A store whose account hears often from Ana at Acme, and has mail from
/// someone borrowing her name, from a domain like Acme's, and from Ana.
fn mailbox() -> (Arc<Store>, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let mail = |id: &str, from: &str, sender: &str, date: i64| Mail {
        id: format!("{}:{id}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        from: from.into(),
        sender: sender.into(),
        subject: format!("Message {id}"),
        body: "Text".into(),
        message_id: format!("<{id}@x>"),
        date,
        ..Mail::default()
    };
    let mut mails: Vec<Mail> = (0..FREQUENT_RECEIVED as i64)
        .map(|i| {
            mail(
                &format!("ana{i}"),
                "ana.lima@acmeworks.com",
                "Ana Lima",
                1_800_000_000 + i,
            )
        })
        .collect();
    mails.push(mail(
        "name",
        "ana.lima.ceo@gmail.com",
        "Ana Lima",
        1_800_000_100,
    ));
    mails.push(mail(
        "domain",
        "billing@acmew0rks.com",
        "Billing",
        1_800_000_200,
    ));
    store.save_messages(&mails).unwrap();
    (store, a.id)
}

fn read(view: &Entity<MailApp>, id: &str, cx: &mut VisualTestContext) {
    act(view, Action::Select(id.to_owned()), cx);
    // Who the person knows is read in the background once a message is.
    cx.run_until_parked();
    frame(cx);
}

#[gpui::test]
fn the_reader_warns_about_senders_passing_for_someone_else(cx: &mut TestAppContext) {
    let (store, id) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(
        &view,
        Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
        cx,
    );
    // A known name from an unfamiliar address.
    read(&view, &format!("{id}:name"), cx);
    assert!(cx.debug_bounds("impersonation-banner").is_some());
    assert!(cx.debug_bounds("impersonation-trust").is_some());
    assert!(cx.debug_bounds("impersonation-spam").is_some());
    view.read_with(cx, |this, _| {
        let m = this.selected_ref().unwrap();
        assert_eq!(
            this.sender_impersonation(m),
            Some(Impersonation::Name {
                name: "Ana Lima".into(),
                usual: "ana.lima@acmeworks.com".into(),
                address: "ana.lima.ceo@gmail.com".into(),
            })
        );
    });
    // A domain like a familiar one.
    read(&view, &format!("{id}:domain"), cx);
    assert!(cx.debug_bounds("impersonation-banner").is_some());
    view.read_with(cx, |this, _| {
        let m = this.selected_ref().unwrap();
        assert!(matches!(
            this.sender_impersonation(m),
            Some(Impersonation::Domain {
                how: Likeness::Letters,
                ..
            })
        ));
    });
    // Ana herself.
    read(&view, &format!("{id}:ana0"), cx);
    assert!(cx.debug_bounds("impersonation-banner").is_none());

    // Trusted from the banner: not questioned again, saved, and listed.
    read(&view, &format!("{id}:name"), cx);
    act(
        &view,
        Action::TrustSender("Ana.Lima.CEO@gmail.com".into()),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("impersonation-banner").is_none());
    assert_eq!(
        store.preference("trusted_senders").as_deref(),
        Some(r#"["ana.lima.ceo@gmail.com"]"#)
    );
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Reading), cx);
    frame(cx);
    assert!(cx.debug_bounds("sender-warnings").is_some());
    assert!(cx.debug_bounds("untrust-sender-0").is_some());
    act(
        &view,
        Action::UntrustSender("ana.lima.ceo@gmail.com".into()),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.sender_checks.trusted.is_empty());
    });
    assert_eq!(store.preference("trusted_senders").as_deref(), Some("[]"));

    // Turned off: no warnings, saved for the next launch.
    act(&view, Action::SetSenderWarnings(false), cx);
    act(&view, Action::Close, cx);
    read(&view, &format!("{id}:domain"), cx);
    assert!(cx.debug_bounds("impersonation-banner").is_none());
    assert_eq!(
        store.preference("sender_warnings").as_deref(),
        Some("false")
    );
    assert!(!impersonation::SenderChecks::load(&store).warn);
}

#[test]
fn trusted_senders_are_kept_lowercase_once_and_bounded() {
    let store = store();
    let mut list: Vec<String> = (0..impersonation::MAX_TRUSTED_SENDERS + 5)
        .map(|i| format!("P{i}@Example.com"))
        .collect();
    list.push("p3@example.com".into());
    list.push("not an address".into());
    store
        .set_preference("trusted_senders", &serde_json::to_string(&list).unwrap())
        .unwrap();
    let checks = impersonation::SenderChecks::load(&store);
    assert_eq!(checks.trusted.len(), impersonation::MAX_TRUSTED_SENDERS);
    assert!(checks.trusted.iter().all(|a| *a == a.to_lowercase()));
    assert_eq!(checks.trusted.first().unwrap(), "p5@example.com");
    // Not trusted twice, nor broken by a list that isn't one.
    store.set_preference("trusted_senders", "{oops").unwrap();
    assert!(impersonation::SenderChecks::load(&store).trusted.is_empty());
}

/// Mail with a sign-in page's address and a code is pointed out whoever sent
/// it, in the reader and in a window of its own; the page alone isn't.
#[gpui::test]
fn mail_asking_for_a_sign_in_code_is_pointed_out(cx: &mut TestAppContext) {
    let (store, id) = mailbox();
    let ask = |name: &str, body: &str, html: Option<&str>| Mail {
        id: format!("{id}:{name}"),
        account: id.as_str().into(),
        folder: Folder::Inbox,
        from: "ana.lima@acmeworks.com".into(),
        sender: "Ana Lima".into(),
        subject: "Meeting".into(),
        body: body.into(),
        html: html.map(str::to_owned).into(),
        message_id: format!("<{name}@x>"),
        date: 1_800_000_300,
        ..Mail::default()
    };
    let page = "https://microsoft.com/devicelogin";
    let link = format!("<p>HR7KXQ9TP</p><a href=\"{page}\">Join</a>");
    let raw = {
        use base64::Engine as _;
        let png = crate::manage::qr::testing::picture(&[page], 4);
        let png = base64::engine::general_purpose::STANDARD.encode(png);
        format!(
            "From: ana.lima@acmeworks.com\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nScan to join\r\n--b\r\nContent-Type: image/png; name=join.png\r\nContent-Disposition: attachment; filename=join.png\r\nContent-Transfer-Encoding: base64\r\n\r\n{png}\r\n--b--\r\n"
        )
    };
    let mut attached = ask("attached", "Scan to join", None);
    let account = store.accounts().unwrap().remove(0);
    let parsed =
        crate::sync::mime::parse_message(raw.as_bytes(), &account, "x", Folder::Inbox, "INBOX", 1)
            .unwrap();
    assert_eq!(parsed.attachments().len(), 1);
    attached.set_attachments(parsed.attachments().to_vec());
    store
        .save_messages(&[
            ask("code", &format!("Enter HR7KXQ9TP at {page}"), None),
            ask("link", "Join", Some(&link)),
            ask("page", &format!("About {page}"), None),
            ask("own", "Your code is HR7KXQ9TP", None),
            attached,
        ])
        .unwrap();
    store
        .save_raw(&format!("{id}:attached"), raw.as_bytes())
        .unwrap();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(
        &view,
        Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
        cx,
    );
    for (name, warned) in [
        ("code", true),
        ("link", true),
        ("page", false),
        ("attached", true),
    ] {
        read(&view, &format!("{id}:{name}"), cx);
        frame(cx);
        assert_eq!(
            cx.debug_bounds("device-code-banner").is_some(),
            warned,
            "{name}"
        );
        assert!(cx.debug_bounds("impersonation-banner").is_none());
    }

    // With codes hidden, one that may be someone else's isn't offered to copy.
    view.update(cx, |this, _| {
        this.hide_codes = true;
        this.otp_found.borrow_mut().clear();
    });
    for (name, offered) in [("code", false), ("own", true)] {
        read(&view, &format!("{id}:{name}"), cx);
        frame(cx);
        assert!(cx.debug_bounds("codes-banner").is_some(), "{name}");
        assert_eq!(cx.debug_bounds("codes-copy").is_some(), offered, "{name}");
    }

    // A window of its own, where the check ends after it's drawn.
    act(&view, Action::Close, cx);
    let mail = ask("window", &format!("Enter HR7KXQ9TP at {page}"), None);
    let before = cx.windows();
    view.update_in(cx, |this, w, cx| this.show_mail_window(mail, w, cx));
    cx.run_until_parked();
    let window = cx.windows().into_iter().find(|w| !before.contains(w));
    let mut window = VisualTestContext::from_window(window.unwrap(), cx);
    window.run_until_parked();
    assert!(window.debug_bounds("message-window-device-code").is_some());
}
