//! Ask Your Inbox in the window: a question answered by a model server on
//! this computer, its citation opening the message; the switch and the
//! model server's settings.
use super::super::tests::{act, frame, open, store};
use super::*;
use crate::manage::model::Provider;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::prelude::v1::test;

/// A model server on loopback answering one request with `content`.
fn model_server(content: &'static str) -> u16 {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    crate::sys::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let mut seen = Vec::new();
        let mut buf = [0u8; 16384];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            seen.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&seen).into_owned();
            if let Some(head) = text.find("\r\n\r\n") {
                let length = text[..head]
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                    })
                    .unwrap_or(0);
                if seen.len() >= head + 4 + length {
                    break;
                }
            }
        }
        let body = serde_json::json!({
            "choices": [{ "message": { "role": "assistant", "content": content } }]
        })
        .to_string();
        let reply = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(reply.as_bytes()).unwrap();
    });
    port
}

/// A store with Ask Your Inbox on, one account and its insurer's mail.
fn asking(port: u16) -> (Arc<Store>, Account, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "me@example.com".into();
    store.save_account(&a).unwrap();
    let m = Mail {
        id: format!("{}:INBOX:1:7", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: 7,
        from: "Insurer <policies@insurer.example>".into(),
        sender: "Insurer".into(),
        subject: "Your car insurance renewal".into(),
        body: "Your car insurance renews on 1 May 2026.".into(),
        date: chrono::Utc::now().timestamp() - 86_400,
        message_id: "<7@insurer.example>".into(),
        ..Default::default()
    };
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    for (key, value) in [
        (crate::manage::local_ai::ENABLED_PREFERENCE, "true"),
        (ask::ENABLED_PREFERENCE, "true"),
        (crate::manage::translate::TARGET_PREFERENCE, "en"),
    ] {
        store.set_preference(key, value).unwrap();
    }
    server::save(
        &store,
        &server::Settings {
            on: true,
            url: format!("http://127.0.0.1:{port}"),
            model: "llama3.3:70b".into(),
            ..Default::default()
        },
    )
    .unwrap();
    (store, a, m.id)
}

#[gpui::test]
fn a_question_is_answered_and_its_source_opens(cx: &mut TestAppContext) {
    let port = model_server("It renews on 1 May 2026 [S1].");
    let (store, a, id) = asking(port);
    let (view, cx) = open(store, cx);
    act(&view, Action::AskInbox(AskInboxAction::Open), cx);
    view.update_in(cx, |this, w, cx| {
        assert!(this.modal == Some(Modal::AskInbox));
        this.ask_inbox.input.update(cx, |s, cx| {
            s.set_value("When does my car insurance renew?", w, cx)
        });
    });
    act(&view, Action::AskInbox(AskInboxAction::Submit), cx);
    // The server answers on a thread of its own.
    for _ in 0..200 {
        if view.read_with(cx, |this, _| this.ask_inbox.running.is_none()) {
            break;
        }
        crate::sys::thread::sleep(Duration::from_millis(25));
        cx.run_until_parked();
    }
    view.read_with(cx, |this, _| {
        assert_eq!(this.ask_inbox.error, None);
        let answer = this.ask_inbox.answer.as_ref().expect("an answer");
        assert_eq!(answer.text, "It renews on 1 May 2026[1].");
        assert_eq!(answer.engine, "llama3.3:70b");
        assert_eq!(answer.sources[0].title, "Your car insurance renewal");
    });
    frame(cx);
    assert!(cx.debug_bounds("ask-inbox-answer").is_some());
    assert!(cx.debug_bounds("ask-inbox-source-0").is_some());
    assert!(cx.debug_bounds("ask-inbox-uncited").is_none());
    // The citation opens the message, in its account's Inbox.
    act(&view, Action::AskInbox(AskInboxAction::Cite(0)), cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_none());
        assert_eq!(this.account.as_deref(), Some(a.id.as_str()));
        assert!(
            this.selected.as_deref() == Some(id.as_str())
                || this.open_listed.as_ref().is_some_and(|(_, m, _)| *m == id),
            "opens {id}"
        );
    });
}

#[gpui::test]
fn it_is_offered_only_with_local_ai_on(cx: &mut TestAppContext) {
    let store = store();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::AskInbox(AskInboxAction::SetOn(true)), cx);
    view.read_with(cx, |this, cx| {
        assert!(!this.ask_inbox.on, "Local AI is off");
        assert!(
            !this
                .palette_items(palette::Mode::All, cx)
                .iter()
                .any(|i| i.title.as_ref() == t!("ask-inbox-ask-your-inbox"))
        );
    });
    view.update(cx, |this, cx| this.set_local_ai(true, cx));
    act(&view, Action::AskInbox(AskInboxAction::SetOn(true)), cx);
    store.flush();
    assert!(ask::enabled(&store));
    view.read_with(cx, |this, cx| {
        assert!(
            this.palette_items(palette::Mode::All, cx)
                .iter()
                .any(|i| i.title.as_ref() == t!("ask-inbox-ask-your-inbox"))
        );
    });
    // Local AI off turns it off.
    view.update(cx, |this, cx| this.set_local_ai(false, cx));
    store.flush();
    view.read_with(cx, |this, _| assert!(!this.ask_inbox.on));
    assert!(!ask::enabled(&store));
}

#[gpui::test]
fn the_model_server_is_kept_once_it_names_a_model(cx: &mut TestAppContext) {
    let store = store();
    let (view, cx) = open(store.clone(), cx);
    act(
        &view,
        Action::AskInbox(AskInboxAction::SetServerOn(true)),
        cx,
    );
    act(
        &view,
        Action::AskInbox(AskInboxAction::ServerKind(server::Kind::LlamaCpp)),
        cx,
    );
    // Not kept yet: no model named.
    assert!(!server::settings(&store).on);
    view.update_in(cx, |this, w, cx| {
        this.ask_inbox
            .url
            .update(cx, |s, cx| s.set_value("http://192.168.1.20:8080", w, cx));
        this.ask_inbox
            .model
            .update(cx, |s, cx| s.set_value("gemma3:27b", w, cx));
    });
    act(
        &view,
        Action::AskInbox(AskInboxAction::ServerContext(16_384)),
        cx,
    );
    act(&view, Action::AskInbox(AskInboxAction::SaveServer), cx);
    let saved = server::settings(&store);
    assert!(saved.on);
    assert_eq!(saved.kind, server::Kind::LlamaCpp);
    assert_eq!(saved.url, "http://192.168.1.20:8080");
    assert_eq!(saved.model, "gemma3:27b");
    assert_eq!(saved.context(), 16_384);
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.ask_inbox.status,
            Some((true, t!("ask-inbox-server-saved").to_owned()))
        );
    });
    // An address that isn't a server's is refused, and said so.
    view.update_in(cx, |this, w, cx| {
        this.ask_inbox
            .url
            .update(cx, |s, cx| s.set_value("ftp://192.168.1.20", w, cx));
    });
    act(&view, Action::AskInbox(AskInboxAction::SaveServer), cx);
    view.read_with(cx, |this, _| {
        assert!(this.ask_inbox.status.as_ref().is_some_and(|(ok, _)| !ok));
    });
    assert_eq!(server::settings(&store).url, "http://192.168.1.20:8080");
}

#[gpui::test]
fn a_cited_pdf_page_opens_at_that_page(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "me@example.com".into();
    store.save_account(&a).unwrap();
    let mut m = Mail {
        id: format!("{}:INBOX:1:9", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        subject: "Quotes".into(),
        ..Default::default()
    };
    m.set_attachments(vec![crate::manage::model::Attachment {
        name: "quote.pdf".into(),
        size: 2048,
        mime: "application/pdf".into(),
        part: 1,
        section: String::new(),
        encoding: String::new(),
    }]);
    let (view, cx) = open(store, cx);
    view.update(cx, |this, _| {
        this.ask_inbox.answer = Some(Rc::new(Answer {
            text: "€4,200[1].".into(),
            citations: vec![(5..8, 0)],
            sources: vec![ask::retrieve::Source {
                number: 1,
                kind: ask::retrieve::SourceKind::Attachment,
                target: Target::Attachment {
                    mail: Arc::new(m),
                    index: 0,
                    page: Some(2),
                },
                title: "quote.pdf".into(),
                who: "Ana".into(),
                date: 0,
                header: String::new(),
                text: String::new(),
            }],
            grounded: true,
            ..Default::default()
        }));
    });
    act(&view, Action::AskInbox(AskInboxAction::Cite(0)), cx);
    view.read_with(cx, |this, cx| {
        assert!(this.modal == Some(Modal::AttachmentPreview));
        let preview = this.attachment_preview.as_ref().expect("a preview");
        assert_eq!(preview.read(cx).first_page(), Some(2));
    });
}
