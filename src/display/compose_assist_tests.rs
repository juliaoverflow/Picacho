//! Writing help: Settings → Local AI → Writing help, and the composer's
//! menu, slash commands and panel. No model runs here: what a model would
//! have answered is handed to the composer (`assist_answer`), as the
//! background job would.
use super::tests::{act, frame, two_accounts};
use super::*;
use crate::manage::compose_assist::{self as ca, Answer, Task, Tone, Written};
use crate::manage::local_ai;
use crate::manage::richtext::{Doc, Pos};
use crate::manage::summarize::Service;
use std::prelude::v1::test;

/// Local AI and writing help on, as their switches would.
fn turn_on(view: &Entity<MailApp>, cx: &mut VisualTestContext) {
    act(view, Action::SetLocalAi(true), cx);
    act(view, Action::Writing(WritingAction::SetOn(true)), cx);
}

use super::compose_assist::WritingAction;

fn written(answer: Answer) -> Written {
    Written {
        answer,
        service: Service::Local,
        language: "en".into(),
    }
}

/// A new plain message with `body` written.
fn plain_with(view: &Entity<MailApp>, body: &str, cx: &mut VisualTestContext) -> Entity<Composer> {
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    let body = body.to_owned();
    composer.update_in(cx, |c, w, cx| {
        if c.draft.formatted {
            c.set_formatted(false, w, cx);
        }
        c.body.update(cx, |s, cx| s.set_text(body, w, cx));
        c.assist.hold = true;
    });
    cx.run_until_parked();
    composer
}

/// The composer's tasks wait for the answer the test hands them.
fn hold(composer: &Entity<Composer>, cx: &mut VisualTestContext) {
    composer.update(cx, |c, _| c.assist.hold = true);
}

fn body(composer: &Entity<Composer>, cx: &mut VisualTestContext) -> String {
    composer.read_with(cx, |c, cx| c.body.read(cx).value().to_string())
}

#[gpui::test]
fn writing_help_is_off_until_asked_for_and_needs_local_ai(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let composer = plain_with(&view, "Hello", cx);
    frame(cx);
    assert!(
        cx.debug_bounds("compose-assist").is_none(),
        "off by default"
    );
    // Without Local AI, its switch does nothing.
    act(&view, Action::Writing(WritingAction::SetOn(true)), cx);
    view.read_with(cx, |this, _| assert!(!this.writing.on));
    assert!(!ca::enabled(&store));
    turn_on(&view, cx);
    view.read_with(cx, |this, _| assert!(this.writing.on));
    assert!(ca::enabled(&store));
    // The open composer offers it now.
    composer.read_with(cx, |c, _| assert!(c.assist_offered()));
    frame(cx);
    assert!(cx.debug_bounds("compose-assist").is_some());
    // Turning Local AI off turns it off, here and in the composer.
    act(&view, Action::SetLocalAi(false), cx);
    view.read_with(cx, |this, _| assert!(!this.writing.on));
    composer.read_with(cx, |c, _| assert!(!c.assist_offered()));
    assert!(!ca::enabled(&store));
}

#[gpui::test]
fn settings_shows_who_helps_and_the_replies_switch(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    turn_on(&view, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    assert!(cx.debug_bounds("writing-help-who").is_some());
    if cfg!(feature = "qwen3") {
        assert!(cx.debug_bounds("writing-help-local").is_some());
        assert!(cx.debug_bounds("writing-help-local-download").is_some());
    }
    view.read_with(cx, |this, _| {
        assert!(this.writing.planned.is_some(), "asked who helps")
    });
    act(
        &view,
        Action::Writing(WritingAction::SetRepliesOnOpen(true)),
        cx,
    );
    assert!(ca::replies_on_open(&store));
    act(&view, Action::Writing(WritingAction::SetOn(false)), cx);
    assert!(!ca::replies_on_open(&store));
    view.read_with(cx, |this, _| assert!(!this.writing.replies_on_open));
}

#[gpui::test]
fn turning_off_keeps_the_model_summaries_use(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    turn_on(&view, cx);
    act(&view, Action::Summary(SummaryAction::SetOn(true)), cx);
    let path = local_ai::models_dir(&store).join(local_ai::SUMMARIES.file);
    crate::sys::fs::create_dir_all(path.parent().unwrap()).unwrap();
    crate::sys::fs::write(&path, b"GGUF").unwrap();
    act(&view, Action::Writing(WritingAction::SetOn(false)), cx);
    assert!(path.exists(), "summaries still use it");
    act(&view, Action::Writing(WritingAction::SetOn(true)), cx);
    act(&view, Action::Summary(SummaryAction::SetOn(false)), cx);
    assert!(path.exists(), "writing help still uses it");
    act(&view, Action::Writing(WritingAction::SetOn(false)), cx);
    assert!(!path.exists(), "used by neither");
}

use super::summarize::SummaryAction;

#[gpui::test]
fn the_menu_offers_replies_only_in_a_reply(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = plain_with(&view, "Hello", cx);
    composer.read_with(cx, |c, _| {
        assert!(!c.assist_tasks().contains(&Task::Replies));
        assert!(c.assist_tasks().contains(&Task::Proofread));
        assert_eq!(c.assist_tasks().len(), 5);
    });
    composer.update(cx, |c, cx| {
        c.assist.menu_open = true;
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("assist-menu").is_some());
    assert!(cx.debug_bounds("assist-proofread").is_some());
    assert!(cx.debug_bounds("assist-replies").is_none());
    // A reply offers them.
    let id = view.read_with(cx, |this, _| this.messages[2].id.clone());
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::Reply(false), cx);
    let reply = view.read_with(cx, |this, _| this.inline_composer(&id).unwrap());
    reply.read_with(cx, |c, _| {
        assert_eq!(c.assist_tasks()[0], Task::Replies);
    });
}

#[gpui::test]
fn proofreading_shows_its_changes_and_replaces_what_was_written(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = plain_with(&view, "\nI has teh report.\n\n-- \nAna", cx);
    // The draft's signature isn't proofread.
    composer.update(cx, |c, _| c.draft.signature = "Ana".into());
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    let (task, text, working) = composer.read_with(cx, |c, _| c.assist_state().unwrap());
    assert_eq!(task, Task::Proofread);
    assert_eq!(text, "I has teh report.");
    assert!(working);
    frame(cx);
    assert!(cx.debug_bounds("assist-working").is_some());
    composer.update(cx, |c, cx| {
        c.assist_answer(
            Ok(written(Answer::Rewritten("I have the report.".into()))),
            cx,
        )
    });
    // Shown as one change: "has teh" struck through, "have the" written in.
    composer.read_with(cx, |c, _| {
        assert_eq!(
            c.assist_changes(),
            Some((1, "I has tehhave the report.".to_owned()))
        )
    });
    frame(cx);
    assert!(cx.debug_bounds("assist-text").is_some());
    assert!(cx.debug_bounds("assist-replace").is_some());
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    assert_eq!(body(&composer, cx), "\nI have the report.\n\n-- \nAna");
    composer.read_with(cx, |c, _| assert!(c.assist_state().is_none()));
}

#[gpui::test]
fn a_suggestion_replaces_only_text_still_as_it_was(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = plain_with(&view, "hey can u send it", cx);
    composer.update_in(cx, |c, w, cx| {
        c.start_assist(Task::Tone(Tone::Professional), w, cx)
    });
    // Typed on meanwhile: the text moved, but is there once.
    composer.update_in(cx, |c, w, cx| {
        c.body
            .update(cx, |s, cx| s.set_text("Hi,\nhey can u send it", w, cx))
    });
    composer.update(cx, |c, cx| {
        c.assist_answer(
            Ok(written(Answer::Rewritten(
                "Could you please send it?".into(),
            ))),
            cx,
        )
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    assert_eq!(body(&composer, cx), "Hi,\nCould you please send it?");
    // Changed itself: nothing is replaced, and the panel says why.
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    composer.update_in(cx, |c, w, cx| {
        c.body
            .update(cx, |s, cx| s.set_text("Something else now", w, cx))
    });
    composer.update(cx, |c, cx| {
        c.assist_answer(Ok(written(Answer::Rewritten("Fixed.".into()))), cx)
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    assert_eq!(body(&composer, cx), "Something else now");
    composer.read_with(cx, |c, _| {
        assert_eq!(
            c.assist_error().as_deref(),
            Some(t!("composer-assist-changed"))
        )
    });
}

#[gpui::test]
fn in_formatted_text_the_selection_is_rewritten_as_one_undo(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    hold(&composer, cx);
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(true, w, cx);
        c.rich.update(cx, |r, cx| {
            r.set_doc(Doc::from_text("Keep this.\nmake this nicer\nAnd this."), cx);
            r.select_range(Pos::new(1, 0), Pos::new(1, 15), cx);
        });
    });
    composer.update_in(cx, |c, w, cx| {
        c.start_assist(Task::Tone(Tone::Friendly), w, cx)
    });
    let (_, text, _) = composer.read_with(cx, |c, _| c.assist_state().unwrap());
    assert_eq!(text, "make this nicer");
    composer.update(cx, |c, cx| {
        c.assist_answer(
            Ok(written(Answer::Rewritten(
                "Make this nicer!\nPlease.".into(),
            ))),
            cx,
        )
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    let plain = composer.read_with(cx, |c, cx| c.rich.read(cx).plain());
    assert_eq!(
        plain.trim_end(),
        "Keep this.\nMake this nicer!\nPlease.\nAnd this."
    );
    // One undo puts it back.
    composer.update_in(cx, |c, w, cx| {
        c.rich.update(cx, |r, cx| r.undo(Some(w), cx))
    });
    let plain = composer.read_with(cx, |c, cx| c.rich.read(cx).plain());
    assert_eq!(plain.trim_end(), "Keep this.\nmake this nicer\nAnd this.");
}

#[gpui::test]
fn suggested_replies_go_where_the_writer_writes(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let id = view.read_with(cx, |this, _| this.messages[2].id.clone());
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::Reply(false), cx);
    let reply = view.read_with(cx, |this, _| this.inline_composer(&id).unwrap());
    // Not started on its own: replies as a reply opens are off.
    reply.read_with(cx, |c, _| assert!(c.assist_state().is_none()));
    hold(&reply, cx);
    reply.update_in(cx, |c, w, cx| c.start_assist(Task::Replies, w, cx));
    reply.read_with(cx, |c, _| {
        let (task, text, working) = c.assist_state().unwrap();
        assert!(task == Task::Replies && text.is_empty() && working);
    });
    reply.update(cx, |c, cx| {
        c.assist_answer(
            Ok(written(Answer::Replies(vec![
                "Sounds good!".into(),
                "Sorry, I can't.".into(),
            ]))),
            cx,
        )
    });
    frame(cx);
    assert!(cx.debug_bounds("assist-reply-1").is_some());
    reply.update_in(cx, |c, w, cx| c.use_suggested_reply(1, w, cx));
    let draft_body = reply.read_with(cx, |c, cx| {
        if c.draft.formatted {
            c.rich.read(cx).plain()
        } else {
            c.body.read(cx).value().to_string()
        }
    });
    assert!(draft_body.contains("Sorry, I can't."), "{draft_body}");
    reply.read_with(cx, |c, _| assert!(c.assist_state().is_none()));
}

#[gpui::test]
fn replies_are_suggested_as_a_reply_opens_where_asked(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    act(
        &view,
        Action::Writing(WritingAction::SetRepliesOnOpen(true)),
        cx,
    );
    let id = view.read_with(cx, |this, _| this.messages[2].id.clone());
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::Reply(false), cx);
    let reply = view.read_with(cx, |this, _| this.inline_composer(&id).unwrap());
    reply.read_with(cx, |c, _| {
        let (task, _, _) = c.assist_state().expect("started as it opened");
        assert_eq!(task, Task::Replies);
    });
    // A new message isn't a reply: nothing starts.
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let new = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    new.read_with(cx, |c, _| assert!(c.assist_state().is_none()));
}

#[gpui::test]
fn stopping_or_closing_raises_the_flag_and_drops_the_answer(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = plain_with(&view, "Some text to work on.", cx);
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Expand, w, cx));
    let flag = composer.read_with(cx, |c, _| c.assist_flag().unwrap());
    composer.update(cx, |c, cx| c.close_assist(cx));
    assert!(flag.load(Ordering::Relaxed));
    // What it came to afterwards isn't shown.
    composer.update(cx, |c, cx| {
        c.assist_answer(Ok(written(Answer::Rewritten("x".into()))), cx)
    });
    composer.read_with(cx, |c, _| assert!(c.assist_state().is_none()));
    // Starting another stops the first.
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Expand, w, cx));
    let first = composer.read_with(cx, |c, _| c.assist_flag().unwrap());
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    assert!(first.load(Ordering::Relaxed));
    // Turning writing help off stops it too.
    let second = composer.read_with(cx, |c, _| c.assist_flag().unwrap());
    act(&view, Action::Writing(WritingAction::SetOn(false)), cx);
    assert!(second.load(Ordering::Relaxed));
    composer.read_with(cx, |c, _| assert!(c.assist_state().is_none()));
}

#[gpui::test]
fn nothing_written_says_so_and_a_download_opens_settings(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = plain_with(&view, "   ", cx);
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    composer.read_with(cx, |c, _| {
        assert_eq!(
            c.assist_error().as_deref(),
            Some(t!("manage-compose-assist-nothing-written"))
        );
    });
    let composer = plain_with(&view, "Some notes", cx);
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Expand, w, cx));
    composer.update(cx, |c, cx| {
        c.assist_answer(Err(ca::NeedsDownload.into()), cx)
    });
    frame(cx);
    assert!(cx.debug_bounds("assist-settings").is_some());
    let center = cx.debug_bounds("assist-settings").unwrap().center();
    cx.simulate_click(center, Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.page, Page::LocalAi);
    });
}

#[gpui::test]
fn the_slash_menu_offers_writing_help_while_it_is_on(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    hold(&composer, cx);
    let assists = |composer: &Entity<Composer>, cx: &mut VisualTestContext| {
        composer.read_with(cx, |c, _| {
            c.slash_items()
                .into_iter()
                .filter(|i| matches!(i.command, SlashCommand::Assist(_)))
                .count()
        })
    };
    assert_eq!(assists(&composer, cx), 0);
    turn_on(&view, cx);
    assert_eq!(assists(&composer, cx), 5);
    // Chosen, it starts on what was written.
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(true, w, cx);
        c.rich
            .update(cx, |r, cx| r.set_doc(Doc::from_text("teh notes"), cx));
        c.on_slash(&SlashCommand::Assist(Task::Proofread), w, cx);
    });
    let (task, text, _) = composer.read_with(cx, |c, _| c.assist_state().unwrap());
    assert_eq!((task, text.as_str()), (Task::Proofread, "teh notes"));
}

use super::rich_editor::SlashCommand;

/// A formatted draft whose editor shows `html`, writing help's tasks held.
fn formatted_with(
    view: &Entity<MailApp>,
    html: &str,
    cx: &mut VisualTestContext,
) -> Entity<Composer> {
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    hold(&composer, cx);
    let doc = crate::manage::richtext::html::parse(html, false);
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(true, w, cx);
        c.rich.update(cx, |r, cx| r.set_doc(doc, cx));
    });
    composer
}

#[gpui::test]
fn proofreading_formatted_text_keeps_its_formatting(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = formatted_with(
        &view,
        "<div>I has <b>teh</b> report for <a href=\"https://example.org\">the board</a>.</div>\
         <div>See <i>you</i> tomorow.</div>",
        cx,
    );
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    let (_, text, _) = composer.read_with(cx, |c, _| c.assist_state().unwrap());
    assert_eq!(text, "I has teh report for the board.\nSee you tomorow.");
    composer.update(cx, |c, cx| {
        c.assist_answer(
            Ok(written(Answer::Rewritten(
                "I have the report for the board.\nSee you tomorrow.".into(),
            ))),
            cx,
        )
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    let html = composer.read_with(cx, |c, cx| c.rich.read(cx).html());
    // The link and the italics stay as they were; "teh" became "the" in
    // bold, the style of what it replaced.
    assert!(
        html.contains("<a href=\"https://example.org\">the board</a>"),
        "{html}"
    );
    assert!(html.contains("<i>you</i>"), "{html}");
    assert!(html.contains("<b>the</b>"), "{html}");
    assert!(html.contains("I have "), "{html}");
    assert!(html.contains("tomorrow."), "{html}");
    let plain = composer.read_with(cx, |c, cx| c.rich.read(cx).plain());
    assert_eq!(
        plain.trim_end(),
        "I have the report for the board.\nSee you tomorrow."
    );
    // What went in is selected, and one undo puts it all back.
    composer.read_with(cx, |c, cx| {
        assert_eq!(
            c.rich.read(cx).selected_text(),
            "I have the report for the board.\nSee you tomorrow."
        )
    });
    composer.update_in(cx, |c, w, cx| {
        c.rich.update(cx, |r, cx| r.undo(Some(w), cx))
    });
    let plain = composer.read_with(cx, |c, cx| c.rich.read(cx).plain());
    assert_eq!(
        plain.trim_end(),
        "I has teh report for the board.\nSee you tomorow."
    );
}

#[gpui::test]
fn lines_added_or_joined_by_a_rewriting_become_blocks(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = formatted_with(&view, "<div>one two</div><div>three</div>", cx);
    composer.update_in(cx, |c, w, cx| {
        c.start_assist(Task::Tone(Tone::Concise), w, cx)
    });
    composer.update(cx, |c, cx| {
        c.assist_answer(Ok(written(Answer::Rewritten("one\ntwo three".into()))), cx)
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    let plain = composer.read_with(cx, |c, cx| c.rich.read(cx).plain());
    assert_eq!(plain.trim_end(), "one\ntwo three");
}

#[gpui::test]
fn text_in_tables_is_worked_on_a_cell_at_a_time(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = formatted_with(
        &view,
        "<div>Above</div><table><tr><td>teh cell</td><td>other</td></tr></table>",
        cx,
    );
    // Everything written, the table too: each cell is a stretch of its own.
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    let (_, text, _) = composer.read_with(cx, |c, _| c.assist_state().unwrap());
    assert_eq!(text, "Above\n\nteh cell\n\nother");
    composer.update(cx, |c, cx| {
        c.assist_answer(
            Ok(written(Answer::Rewritten(
                "Above\n\nthe cell\n\nother".into(),
            ))),
            cx,
        )
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    let html = composer.read_with(cx, |c, cx| c.rich.read(cx).html());
    assert!(
        html.contains("<td>the cell</td>") && html.contains("<td>other</td>"),
        "{html}"
    );
    composer.update_in(cx, |c, w, cx| {
        c.rich.update(cx, |r, cx| r.undo(Some(w), cx))
    });
    // One cell's text works.
    let cell = composer.read_with(cx, |c, cx| {
        let doc = &c.rich.read(cx).doc;
        (0..doc.blocks.len())
            .find(|&i| doc.block(i).text() == "teh cell")
            .unwrap()
    });
    composer.update_in(cx, |c, _, cx| {
        c.rich.update(cx, |r, cx| {
            r.select_range(Pos::new(cell, 0), Pos::new(cell, 8), cx)
        })
    });
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    composer.update(cx, |c, cx| {
        c.assist_answer(Ok(written(Answer::Rewritten("the cell".into()))), cx)
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    let html = composer.read_with(cx, |c, cx| c.rich.read(cx).html());
    assert!(
        html.contains("the cell") && html.contains("<table"),
        "{html}"
    );
    assert!(!html.contains("teh"), "{html}");
}

#[gpui::test]
fn pictures_and_rules_stay_where_they_are(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = formatted_with(
        &view,
        "<div>Hi <b>Ana</b>, teh plan:</div><div><img src=\"https://example.org/plan.png\" \
         alt=\"plan\"> it is attached</div><hr><div>tanks, Bo</div>",
        cx,
    );
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    let (_, text, _) = composer.read_with(cx, |c, _| c.assist_state().unwrap());
    assert_eq!(text, "Hi Ana, teh plan:\n\n it is attached\n\ntanks, Bo");
    composer.update(cx, |c, cx| {
        c.assist_answer(
            Ok(written(Answer::Rewritten(
                "Hi Ana, the plan:\n\nIt is attached.\n\nThanks, Bo".into(),
            ))),
            cx,
        )
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    let html = composer.read_with(cx, |c, cx| c.rich.read(cx).html());
    assert!(html.contains("<b>Ana</b>"), "{html}");
    assert!(html.contains("<img") && html.contains("plan.png"), "{html}");
    assert!(html.contains("<hr"), "{html}");
    let plain = composer.read_with(cx, |c, cx| c.rich.read(cx).plain());
    assert!(
        plain.contains("the plan:") && plain.contains("Thanks, Bo"),
        "{plain}"
    );
    assert!(plain.contains("It is attached."), "{plain}");
    // The picture is still before the text it was before.
    let doc_ok = composer.read_with(cx, |c, cx| {
        let doc = &c.rich.read(cx).doc;
        (0..doc.blocks.len()).any(|i| {
            let b = doc.block(i);
            b.images().next().is_some() && b.text().contains("It is attached.")
        })
    });
    assert!(doc_ok);
    // One undo puts it all back.
    composer.update_in(cx, |c, w, cx| {
        c.rich.update(cx, |r, cx| r.undo(Some(w), cx))
    });
    let plain = composer.read_with(cx, |c, cx| c.rich.read(cx).plain());
    assert!(
        plain.contains("teh plan") && plain.contains("tanks, Bo"),
        "{plain}"
    );
}

#[gpui::test]
fn a_change_across_a_picture_writes_in_the_first_stretch(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = formatted_with(&view, "<div>one two</div><hr><div>three four</div>", cx);
    composer.update_in(cx, |c, w, cx| {
        c.start_assist(Task::Tone(Tone::Concise), w, cx)
    });
    // The model joined the two paragraphs: the rule stays, the words
    // around it go, and what's written goes before it.
    composer.update(cx, |c, cx| {
        c.assist_answer(Ok(written(Answer::Rewritten("one, four".into()))), cx)
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    let html = composer.read_with(cx, |c, cx| c.rich.read(cx).html());
    assert!(html.contains("<hr"), "{html}");
    let plain = composer.read_with(cx, |c, cx| c.rich.read(cx).plain());
    assert!(
        !plain.contains("two") && !plain.contains("three"),
        "{plain}"
    );
    assert!(plain.contains("one") && plain.contains("four"), "{plain}");
}

#[gpui::test]
fn a_selection_of_only_a_picture_has_nothing_to_work_on(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = formatted_with(
        &view,
        "<div>Text</div><div><img src=\"https://example.org/a.png\" alt=\"a\"></div>",
        cx,
    );
    composer.update_in(cx, |c, _, cx| {
        c.rich.update(cx, |r, cx| {
            r.select_range(Pos::new(1, 0), Pos::new(1, 3), cx)
        })
    });
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    composer.read_with(cx, |c, _| {
        assert_eq!(
            c.assist_error().as_deref(),
            Some(t!("composer-assist-select-text"))
        )
    });
}

#[gpui::test]
fn a_line_break_written_across_a_rule_is_the_rules_own(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    turn_on(&view, cx);
    let composer = formatted_with(&view, "<div>a b</div><hr><div>c d</div>", cx);
    composer.update_in(cx, |c, w, cx| c.start_assist(Task::Proofread, w, cx));
    composer.update(cx, |c, cx| {
        c.assist_answer(Ok(written(Answer::Rewritten("a x\n\ny d".into()))), cx)
    });
    composer.update_in(cx, |c, w, cx| c.apply_assist(w, cx));
    let blocks: Vec<String> = composer.read_with(cx, |c, cx| {
        let doc = &c.rich.read(cx).doc;
        (0..doc.blocks.len()).map(|i| doc.block(i).text()).collect()
    });
    assert_eq!(blocks, ["a x", "", "y d"], "the rule's block between");
    let html = composer.read_with(cx, |c, cx| c.rich.read(cx).html());
    assert!(html.contains("<hr"), "{html}");
}
