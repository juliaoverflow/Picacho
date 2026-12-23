//! What JMAP servers add, in the window: a server search's matches marked
//! in its result rows, and a sending identity's Reply-To, Bcc and
//! signatures edited.
use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

#[gpui::test]
fn server_search_matches_are_marked_in_their_rows(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(
        &view,
        Action::OpenMailbox(work.clone(), Folder::Inbox.into()),
        cx,
    );
    let (m, snippet) = view.update_in(cx, |this, _, cx| {
        let m = this.messages[0].to_mail();
        let subject = crate::sync::jmap::Marked {
            text: m.subject.clone(),
            marks: std::iter::once(0..m.subject.len().min(3)).collect(),
        };
        let snippet = crate::sync::jmap::SearchSnippet {
            subject: Some(subject),
            preview: Some(crate::sync::jmap::Marked::parse(
                "…the <mark>plan</mark> for &amp; more",
            )),
        };
        this.search_open = true;
        this.server_search = Some(later::ServerSearch {
            account: work.clone(),
            mailbox: Folder::Inbox.into(),
            query: "plan".into(),
            filter: None,
            running: false,
            ids: [m.id.clone()].into_iter().collect(),
            total: 1,
            error: None,
            snippets: [(m.id.clone(), snippet.clone())].into_iter().collect(),
        });
        cx.notify();
        (m, snippet)
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        let found = this
            .server_snippet(&m)
            .expect("the row has the server's marks");
        assert_eq!(found, &snippet);
        assert!(
            this.marked_text(&m, found.preview.as_ref().unwrap())
                .is_some()
        );
        // Marks that don't fall on the text are left out, not drawn wrong.
        let odd = crate::sync::jmap::Marked {
            text: "é".into(),
            marks: vec![1..2, 0..9],
        };
        assert!(this.marked_text(&m, &odd).is_some());
    });
    // Once the search bar closes, the rows are as they were.
    view.update_in(cx, |this, _, _| this.search_open = false);
    view.read_with(cx, |this, _| assert!(this.server_snippet(&m).is_none()));
}

#[gpui::test]
fn server_identities_edit_their_reply_to_bcc_and_signatures(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let identity: crate::sync::jmap::Identity = serde_json::from_value(serde_json::json!({
        "id": "id1", "email": "work@example.com", "name": "Work",
        "replyTo": [{ "name": "Desk", "email": "desk@example.com" }],
        "textSignature": "-- \nWork", "htmlSignature": "<p>Work</p>",
    }))
    .unwrap();
    view.update_in(cx, |this, _, _| {
        this.server_identities = Some(jmap_extras::ServerIdentities {
            account: work.clone(),
            list: vec![identity],
            error: None,
        });
    });
    act(
        &view,
        Action::EditServerIdentity(work.clone(), "id1".into()),
        cx,
    );
    view.read_with(cx, |this, cx| {
        let editor = this.server_identity_editor.as_ref().expect("open");
        assert_eq!(
            MailApp::value(&editor.reply_to, cx),
            "Desk <desk@example.com>"
        );
        assert_eq!(MailApp::value(&editor.text_signature, cx), "-- \nWork");
        assert_eq!(MailApp::value(&editor.html_signature, cx), "<p>Work</p>");
        assert_eq!(MailApp::value(&editor.bcc, cx), "");
    });
    // An address that can't be read is said, and the editor stays.
    view.update_in(cx, |this, w, cx| {
        let editor = this.server_identity_editor.as_ref().unwrap();
        MailApp::set(&editor.bcc, "not an address", w, cx);
    });
    act(&view, Action::SaveServerIdentity, cx);
    view.read_with(cx, |this, _| {
        assert!(this.server_identity_editor.is_some());
        assert!(
            this.server_identities
                .as_ref()
                .is_some_and(|s| s.error.is_some())
        );
    });
    act(&view, Action::CloseServerIdentity, cx);
    view.read_with(cx, |this, _| assert!(this.server_identity_editor.is_none()));
}

/// A JMAP server's formatted away reply shows beside the text: edited, it
/// is kept as written for that text; left alone, the text's change makes
/// it again; emptied, there's none.
#[gpui::test]
fn the_formatted_away_reply_is_edited_beside_the_text(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let reply = crate::sync::sieve::Vacation {
        on: true,
        body: "Away.".into(),
        html: Some("<p><i>Away.</i></p>".into()),
        html_for: "Away.".into(),
        ..Default::default()
    };
    let setup = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
        let (id, reply) = (id.clone(), reply.clone());
        view.update_in(cx, |this, w, cx| {
            let ui = this.filters.entry(id.clone()).or_default();
            ui.draft.vacation = reply;
            ui.state = Some(crate::sync::sieve::State {
                extensions: vec!["vacation".into()],
                ..Default::default()
            });
            ui.populate = true;
            this.populate_filter_inputs(&id, w, cx);
        });
    };
    let save = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
        act(
            view,
            Action::Filters(filters::FilterAction::Save(id.clone())),
            cx,
        );
        view.read_with(cx, |this, _| this.filters[&id].draft.vacation.clone())
    };
    // The formatted version edited: kept, for the text as it is.
    setup(&view, cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.filter_inputs.html, "<p><b>Away</b>.</p>", w, cx);
    });
    let v = save(&view, cx);
    assert_eq!(v.html.as_deref(), Some("<p><b>Away</b>.</p>"));
    assert_eq!(v.html_for, "Away.");
    // The text alone changed: the formatted version follows it later.
    setup(&view, cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.filter_inputs.body, "Back Monday.", w, cx);
    });
    let v = save(&view, cx);
    assert_eq!(
        (v.html_for.as_str(), v.body.as_str()),
        ("Away.", "Back Monday.")
    );
    // Emptied: none.
    setup(&view, cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.filter_inputs.html, "", w, cx)
    });
    assert_eq!(save(&view, cx).html, None);
}

/// RFC 9671: a filter may add invitations to the calendar, with its
/// switches; only one filter can.
#[gpui::test]
fn one_filter_adds_invitations_to_the_calendar(cx: &mut TestAppContext) {
    use crate::sync::sieve::{Act, CalendarOptions, Field, State};
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    view.update(cx, |this, _| {
        let ui = this.filters.entry(id.clone()).or_default();
        ui.state = Some(State {
            extensions: vec!["processcalendar".into()],
            scripted: true,
            ..Default::default()
        });
    });
    let calendar = Act::Calendar(CalendarOptions {
        updates_only: true,
        ..Default::default()
    });
    for _ in 0..2 {
        view.update(cx, |this, _| {
            this.filters.get_mut(&id).unwrap().new_field = Field::Attachment;
        });
        act(
            &view,
            Action::Filters(filters::FilterAction::NewAct(id.clone(), calendar.clone())),
            cx,
        );
        act(
            &view,
            Action::Filters(filters::FilterAction::Add(id.clone())),
            cx,
        );
    }
    view.read_with(cx, |this, _| {
        let ui = &this.filters[&id];
        assert_eq!(ui.draft.rules.len(), 1);
        assert_eq!(ui.draft.rules[0].act, calendar);
        assert!(!ui.draft.rules[0].stop, "mail is still kept");
        assert_eq!(
            ui.error.as_deref(),
            Some("Only one filter can add invitations to the calendar.")
        );
    });
}

/// A filter snoozes mail until a time it's given, on the days chosen, and
/// can't refuse it too.
#[gpui::test]
fn filters_snooze_mail_until_a_time(cx: &mut TestAppContext) {
    use crate::sync::sieve::{Act, Snooze, State};
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    view.update_in(cx, |this, w, cx| {
        let ui = this.filters.entry(id.clone()).or_default();
        ui.state = Some(State {
            extensions: vec!["snooze".into(), "reject".into()],
            scripted: true,
            ..Default::default()
        });
        MailApp::set(&this.filter_inputs.value, "news@example.com", w, cx);
    });
    let run = |action: filters::FilterAction, cx: &mut gpui::VisualTestContext| {
        act(&view, Action::Filters(action), cx)
    };
    let error = |cx: &mut gpui::VisualTestContext| {
        view.read_with(cx, |this, _| this.filters[&id].error.clone())
    };
    let type_time = |time: &'static str, cx: &mut gpui::VisualTestContext| {
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.filter_inputs.wake, time, w, cx)
        })
    };
    let snooze = Act::Snooze(Snooze {
        weekdays: vec![1, 5],
        ..Snooze::default()
    });
    run(
        filters::FilterAction::NewAct(id.clone(), snooze.clone()),
        cx,
    );
    type_time("soon", cx);
    run(filters::FilterAction::AddAct(id.clone()), cx);
    assert!(error(cx).is_some());
    type_time("08:00", cx);
    run(filters::FilterAction::AddAct(id.clone()), cx);
    assert_eq!(error(cx), None);
    let refuse = Act::Reject(String::new());
    run(filters::FilterAction::NewAct(id.clone(), refuse), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.filter_inputs.act_text, "No.", w, cx)
    });
    run(filters::FilterAction::AddAct(id.clone()), cx);
    assert_eq!(
        error(cx).as_deref(),
        Some("A filter can't refuse mail and snooze it too.")
    );
    run(filters::FilterAction::NewAct(id.clone(), Act::Inbox), cx);
    run(filters::FilterAction::Add(id.clone()), cx);
    view.read_with(cx, |this, _| {
        let rule = &this.filters[&id].draft.rules[0];
        let Act::Snooze(s) = &rule.act else {
            panic!("{rule:?}");
        };
        assert_eq!((s.time.as_str(), &s.weekdays[..]), ("08:00", &[1, 5][..]));
        assert!(rule.stop && rule.also.is_empty());
    });
}

/// RFC 6134 and RFC 5436: a filter looks senders up in the server's address
/// book and notifies an address, offered only where the server can.
#[gpui::test]
fn filters_look_in_the_address_book_and_notify(cx: &mut TestAppContext) {
    use crate::sync::sieve::{Act, Field, Match, Notice, State};
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    view.update(cx, |this, _| {
        let ui = this.filters.entry(id.clone()).or_default();
        ui.state = Some(State {
            extensions: vec!["extlists".into(), "enotify".into()],
            scripted: true,
            ..Default::default()
        });
    });
    let run = |action: filters::FilterAction, cx: &mut gpui::VisualTestContext| {
        act(&view, Action::Filters(action), cx)
    };
    // The address book is for addresses: another field drops it.
    run(filters::FilterAction::NewMatch(id.clone(), Match::List), cx);
    run(
        filters::FilterAction::NewField(id.clone(), Field::Subject),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.filters[&id].new_match, Match::Contains);
    });
    run(filters::FilterAction::NewField(id.clone(), Field::From), cx);
    run(filters::FilterAction::NewMatch(id.clone(), Match::List), cx);
    let notify = Act::Notify(Notice::default());
    run(filters::FilterAction::NewAct(id.clone(), notify), cx);
    run(filters::FilterAction::Add(id.clone()), cx);
    view.read_with(cx, |this, _| {
        let ui = &this.filters[&id];
        assert!(ui.draft.rules.is_empty());
        assert_eq!(
            ui.error.as_deref(),
            Some("Enter the one address to notify.")
        );
    });
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.filter_inputs.act_text, "me@phone.example", w, cx);
        MailApp::set(&this.filter_inputs.notice, "Someone you know", w, cx);
    });
    run(filters::FilterAction::Add(id.clone()), cx);
    view.read_with(cx, |this, _| {
        let ui = &this.filters[&id];
        assert_eq!(ui.error, None);
        let [rule] = ui.draft.rules.as_slice() else {
            panic!("{:?}", ui.draft.rules);
        };
        assert_eq!(
            (rule.field, rule.matching, rule.value.as_str()),
            (Field::From, Match::List, ":addrbook:default")
        );
        assert_eq!(
            rule.act,
            Act::Notify(Notice {
                to: "me@phone.example".into(),
                text: "Someone you know".into(),
            })
        );
        assert!(!rule.stop, "the message is still kept");
    });
}

/// RFC 6009: mail sent on without failure notices, where the server has
/// `redirect-dsn`, for a filter that sends mail on.
#[gpui::test]
fn filters_send_mail_on_without_failure_notices(cx: &mut TestAppContext) {
    use crate::sync::sieve::{Act, Field, State, script};
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let run = |action: filters::FilterAction, cx: &mut gpui::VisualTestContext| {
        act(&view, Action::Filters(action), cx)
    };
    let option: &'static str = format!("filter-no-failure-notices-{id}").leak();
    let offered = |extensions: &[&str], new_act: Act, cx: &mut gpui::VisualTestContext| {
        view.update(cx, |this, _| {
            this.filters.insert(
                id.clone(),
                filters::FiltersUi {
                    state: Some(State {
                        extensions: extensions.iter().map(|e| e.to_string()).collect(),
                        scripted: true,
                        ..Default::default()
                    }),
                    new_act,
                    ..Default::default()
                },
            );
        });
        act(&view, Action::AccountSettings(id.clone()), cx);
        cx.run_until_parked();
        cx.debug_bounds(option).is_some()
    };
    let redirect = || Act::Redirect(String::new());
    assert!(!offered(&["fileinto"], redirect(), cx));
    assert!(!offered(&["redirect-dsn"], Act::Discard, cx));
    assert!(offered(&["redirect-dsn"], redirect(), cx));
    for (to, off) in [("me@phone.example", true), ("me@home.example", false)] {
        view.update(cx, |this, _| {
            this.filters.get_mut(&id).unwrap().new_field = Field::Attachment;
        });
        run(filters::FilterAction::NewAct(id.clone(), redirect()), cx);
        if off {
            run(filters::FilterAction::ToggleFailureNotices(id.clone()), cx);
        }
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.filter_inputs.act_text, to, w, cx);
        });
        run(filters::FilterAction::Add(id.clone()), cx);
    }
    // Chosen, then another action taken instead.
    view.update(cx, |this, _| {
        this.filters.get_mut(&id).unwrap().new_field = Field::Attachment;
    });
    run(filters::FilterAction::ToggleFailureNotices(id.clone()), cx);
    run(filters::FilterAction::NewAct(id.clone(), Act::Discard), cx);
    run(filters::FilterAction::Add(id.clone()), cx);
    view.read_with(cx, |this, _| {
        let ui = &this.filters[&id];
        assert_eq!(ui.error, None);
        let rules: Vec<_> = ui
            .draft
            .rules
            .iter()
            .map(|r| (r.act.clone(), r.no_failure_notices))
            .collect();
        assert_eq!(
            rules,
            [
                (Act::Redirect("me@phone.example".into()), true),
                (Act::Redirect("me@home.example".into()), false),
                (Act::Discard, false),
            ]
        );
        let text = script(&ui.draft, &["redirect-dsn".into(), "mime".into()], &[]).unwrap();
        assert!(
            text.contains("redirect :notify \"NEVER\" \"me@phone.example\";"),
            "{text}"
        );
        assert!(text.contains("redirect \"me@home.example\";"), "{text}");
    });
}
