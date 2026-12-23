//! Writing mail (replies, placement, drafts, sending with undo), reading
//! conversations, and account pictures.
use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

fn type_into(composer: &Entity<Composer>, to: &str, subject: &str, cx: &mut VisualTestContext) {
    composer.update_in(cx, |c, w, cx| c.fill(to, subject, w, cx));
    cx.run_until_parked();
}

#[gpui::test]
fn sending_waits_for_undo_and_failures_restore_the_draft(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    type_into(&composer, "ana@example.com", "Plans", cx);
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    let id = view.read_with(cx, |this, _| {
        assert!(this.composers.is_empty(), "the editor leaves while sending");
        assert_eq!(this.outbox.len(), 1);
        this.outbox[0].id
    });
    frame(cx);
    assert!(cx.debug_bounds("undo-send").is_some());
    // Undo puts the editor back with what was written.
    act(&view, Action::UndoSend(id), cx);
    view.read_with(cx, |this, cx| {
        assert!(this.outbox.is_empty());
        assert_eq!(this.composers.len(), 1);
        assert_eq!(this.composers[0].read(cx).draft.subject, "Plans");
        assert!(!this.composers[0].read(cx).sending);
    });
    // After the delay it is sent; the test server has no credentials, so it
    // fails and comes back with the error and the draft kept.
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(6));
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert!(this.outbox.is_empty());
        assert_eq!(this.composers.len(), 1);
        assert!(this.composers[0].read(cx).error.is_some());
    });
    let draft_id = composer.read_with(cx, |c, _| c.draft.id.clone());
    let accounts = view.read_with(cx, |this, _| this.accounts.clone());
    assert!(
        accounts.iter().any(|a| store
            .drafts(&a.id)
            .unwrap()
            .iter()
            .any(|d| d.id == draft_id)),
        "the draft is kept"
    );
}

#[gpui::test]
fn replies_open_inline_and_reply_all_copies_others(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.messages[2].id.clone());
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::Reply(true), cx);
    view.read_with(cx, |this, cx| {
        let reply = this
            .inline_composer(&id)
            .expect("reply opens below the message");
        let draft = &reply.read(cx).draft;
        assert_eq!(reply.read(cx).placement, Placement::Inline);
        assert!(draft.to.contains("sophie@example.com"));
        assert!(draft.cc.contains("daniel@example.com"));
        assert!(draft.subject.starts_with("Re:"));
        assert!(draft.body.contains("> "), "the original is quoted");
    });
    frame(cx);
    assert!(cx.debug_bounds("inline-reply").is_some());
    // Replying again returns to the same reply.
    act(&view, Action::Reply(false), cx);
    view.read_with(cx, |this, _| assert_eq!(this.composers.len(), 1));
    // With replies set to open in a window of their own, the reply floats
    // or opens per "New messages open".
    let options = ComposeOptions {
        reply_placement: ReplyPlacement::Window,
        ..ComposeOptions::default()
    };
    act(&view, Action::SetComposeOptions(Box::new(options)), cx);
    let other = view.read_with(cx, |this, _| this.messages[3].id.clone());
    act(&view, Action::Select(other), cx);
    act(&view, Action::Reply(false), cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(this.composers.len(), 2);
        assert_eq!(this.composers[1].read(cx).placement, Placement::Floating);
    });
}

#[gpui::test]
fn conversations_group_replies_and_fold_quoted_history(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let daniel = view.read_with(cx, |this, _| this.messages[4].id.clone());
    act(&view, Action::Select(daniel), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        let m = this.selected_ref().unwrap();
        // Sophie's and Daniel's replies share a conversation in this
        // account only; newsletters with their own subjects stay apart.
        assert_eq!(this.thread(m).len(), 2);
        assert!(!this.quotes_open);
    });
    assert!(cx.debug_bounds("thread-label").is_some());
    assert!(cx.debug_bounds("toggle-quotes").is_some());
    act(&view, Action::ToggleQuotes, cx);
    view.read_with(cx, |this, _| assert!(this.quotes_open));
    let linear = view.read_with(cx, |this, _| this.messages[1].id.clone());
    act(&view, Action::Select(linear), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.quotes_open, "each message starts folded");
        assert_eq!(this.thread(this.selected_ref().unwrap()).len(), 1);
    });
}

#[gpui::test]
fn every_preset_picture_decodes_and_applies_from_settings(cx: &mut TestAppContext) {
    for (name, _, bytes) in crate::display::assets::PRESETS {
        let image = image::load_from_memory(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!((image.width(), image.height()), (256, 256), "{name}");
    }
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(&view, Action::AccountSettings(id.clone()), cx);
    // Opening the picture menu leaves Settings as it is: its entrance
    // animation does not replay under the menu.
    let before = view.read_with(cx, |this, _| this.anim);
    act(&view, Action::AvatarMenu(id.clone()), cx);
    view.read_with(cx, |this, _| {
        assert!(this.menu.is_some());
        assert_eq!(this.anim, before);
    });
    act(&view, Action::AvatarPresets(id.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("preset-penguin").is_some());
    // The pictures open over Settings: it stays open and does not replay
    // its entrance (which looked like Settings reloading).
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Settings));
        assert_eq!(this.anim, before);
    });
    assert!(cx.debug_bounds("presets-sheet").is_some());
    act(&view, Action::SetPresetAvatar(id.clone(), "penguin"), cx);
    view.read_with(cx, |this, _| {
        assert!(this.avatars.contains_key(&id));
        assert!(this.modal == Some(Modal::Settings), "back in Settings");
        let entries = this.avatar_entries(&id);
        let labels: Vec<_> = entries
            .iter()
            .filter_map(|e| match e {
                Entry::Item { label, .. } => Some(label.to_string()),
                Entry::Separator => None,
            })
            .collect();
        assert_eq!(
            labels,
            [
                "Load from Gravatar",
                "Choose from Presets…",
                "Upload Your Own…",
                "Remove Picture"
            ]
        );
    });
}

#[gpui::test]
fn dragging_a_floating_composer_moves_it_and_never_selects_mail_text(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.messages[0].id.clone());
    act(&view, Action::Select(first), cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    frame(cx);
    let header = cx
        .debug_bounds("compose-header")
        .expect("floating composer");
    // Grab the title, away from the header's buttons.
    let start = point(header.left() + px(40.), header.center().y);
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    for step in 1..=4 {
        let p = start - point(px(60. * step as f32), px(30. * step as f32));
        cx.simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::none());
    }
    let end = start - point(px(240.), px(120.));
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let origin = composer.read_with(cx, |c, _| c.origin).expect("moved");
    assert!(origin.x < header.left(), "{origin:?} vs {header:?}");
}

#[gpui::test]
fn settings_expands_pops_out_and_comes_back(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Forwarding), cx);
    act(&view, Action::PlaceSettings(SettingsPlace::Maximized), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Settings));
        assert_eq!(this.settings_place, SettingsPlace::Maximized);
    });
    assert!(cx.debug_bounds("forwarding-add").is_some());
    // The list spans the page (inside its padding), up to the settings
    // column's readable width.
    let page = cx.debug_bounds("settings-page").unwrap();
    let list = cx.debug_bounds("forwarding-list").unwrap();
    assert!(
        list.size.width > (page.size.width - px(60.)).min(px(700.)),
        "{list:?} in {page:?}"
    );
    act(&view, Action::PlaceSettings(SettingsPlace::Window), cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_none(), "the dialog leaves the main window");
        assert!(this.settings_window.is_some());
        assert!(this.page == Page::Forwarding, "the page is kept");
    });
    // Opening Settings again goes to its window rather than a dialog.
    act(&view, Action::Settings, cx);
    view.read_with(cx, |this, _| assert!(this.modal.is_none()));
    act(&view, Action::PlaceSettings(SettingsPlace::Dialog), cx);
    view.read_with(cx, |this, _| {
        assert!(this.settings_window.is_none());
        assert!(this.modal == Some(Modal::Settings));
        assert!(this.page == Page::Forwarding);
    });
}

/// Send Later keeps the message in Drafts with its time, says when it goes,
/// and sends it once due; one that can't be sent stays, saying why.
#[gpui::test]
fn send_later_waits_in_drafts_until_due(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    type_into(&composer, "ana@example.com", "Tomorrow's plans", cx);
    let at = chrono::Utc::now().timestamp() + 3600;
    composer.update_in(cx, |c, w, cx| c.request_send_at(Some(at), w, cx));
    cx.run_until_parked();
    let (id, account) =
        composer.read_with(cx, |c, _| (c.draft.id.clone(), c.draft.account.clone()));
    view.read_with(cx, |this, _| {
        assert!(this.composers.is_empty(), "the editor closes");
        assert!(this.outbox.is_empty(), "nothing is sent yet");
        assert!(
            this.status.starts_with("Scheduled to send"),
            "{}",
            this.status
        );
    });
    let saved = store.draft(&id).unwrap().unwrap();
    assert_eq!(saved.send_at, Some(at));
    // Not due: nothing happens.
    view.update(cx, |this, cx| this.send_due(cx));
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(this.scheduled_sending.is_empty()));
    assert!(store.draft(&id).unwrap().unwrap().send_error.is_empty());
    // Opened again, it says when it goes and can be unscheduled.
    view.update_in(cx, |this, w, cx| this.open_draft(saved.clone(), w, cx));
    frame(cx);
    assert!(cx.debug_bounds("compose-unschedule").is_some());
    let reopened = view.read_with(cx, |this, _| this.composers[0].clone());
    reopened.update(cx, |_, cx| cx.emit(super::composer::ComposerEvent::Close));
    cx.run_until_parked();
    // Due: it is sent. The test account has no credentials, so sending
    // fails; it stays in Drafts with the reason, or waits to try again.
    let mut due = store.draft(&id).unwrap().unwrap();
    due.send_at = Some(chrono::Utc::now().timestamp() - 5);
    store.save_draft(&due).unwrap();
    // An account that can't sign in keeps it waiting, unchanged, until it can.
    let blocked = view.read_with(cx, |this, _| this.account_blocked(&account));
    if blocked {
        view.update(cx, |this, cx| this.send_due(cx));
        cx.run_until_parked();
        assert_eq!(store.draft(&id).unwrap().unwrap().send_at, due.send_at);
        assert!(store.draft(&id).unwrap().unwrap().send_error.is_empty());
        view.update(cx, |this, _| {
            this.account_issues.clear();
            this.retrying.clear();
        });
    }
    view.update(cx, |this, cx| this.send_due(cx));
    cx.run_until_parked();
    let after = store
        .draft(&id)
        .unwrap()
        .expect("a draft that wasn't sent is kept");
    let retrying = view.read_with(cx, |this, _| this.scheduled_retry.contains_key(&id));
    assert!(!after.send_error.is_empty() || retrying, "{after:?}");
    assert_eq!(after.account, account);
}

/// A sending address is added in an account's Settings, offered in From,
/// and answers mail sent to it; requiring encryption in transit is a switch
/// beside it.
#[gpui::test]
fn sending_addresses_are_added_in_settings_and_offered_in_from(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(&view, Action::AccountSettings(work.clone()), cx);
    frame(cx);
    let switch: &'static str = Box::leak(format!("require-tls-{work}").into_boxed_str());
    assert!(cx.debug_bounds(switch).is_some());
    act(&view, Action::ToggleRequireTls(work.clone()), cx);
    act(&view, Action::AddIdentity(work.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("identity-form").is_some());
    // A wrong address is refused in the form.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.identity_inputs[0], "not an address", w, cx);
        this.handle(Action::SaveIdentity, w, cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.identity_edit.as_ref().unwrap().error.is_some());
    });
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.identity_inputs[0], "desk@shop.example", w, cx);
        MailApp::set(&this.identity_inputs[1], "Shop Desk", w, cx);
        this.handle(Action::SaveIdentity, w, cx);
    });
    cx.run_until_parked();
    let desk = view.read_with(cx, |this, _| {
        assert!(this.identity_edit.is_none(), "the form closes once saved");
        let a = this.accounts.iter().find(|a| a.id == work).unwrap();
        assert!(a.require_tls);
        assert_eq!(a.identities.len(), 1);
        assert_eq!(a.identities[0].email, "desk@shop.example");
        a.identities[0].clone()
    });
    let saved = store.accounts().unwrap();
    assert_eq!(
        saved.iter().find(|a| a.id == work).unwrap().identities,
        std::slice::from_ref(&desk)
    );
    frame(cx);
    assert!(cx.debug_bounds("identity-0").is_some());
    // Mail to the address is answered as it, and it isn't copied in.
    let id = view.read_with(cx, |this, _| {
        this.messages
            .iter()
            .find(|m| m.account == work)
            .unwrap()
            .id
            .clone()
    });
    view.update(cx, |this, _| {
        let mut m = this.messages.find_mut(&id).unwrap();
        m.to = "Shop Desk <desk@shop.example>".into();
        m.set_cc("work@example.com, bo@example.com");
        store.save_messages(std::slice::from_ref(&*m)).unwrap();
    });
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::Reply(true), cx);
    view.read_with(cx, |this, cx| {
        let draft = &this.composers.last().unwrap().read(cx).draft;
        assert_eq!(draft.identity, desk.id);
        assert!(!draft.to.contains("desk@shop.example") && !draft.cc.contains("desk@shop.example"));
        assert!(draft.cc.contains("bo@example.com"), "{}", draft.cc);
    });
    // Removed, it goes from the account.
    act(
        &view,
        Action::RemoveIdentity(work.clone(), desk.id.clone()),
        cx,
    );
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(
            this.accounts
                .iter()
                .find(|a| a.id == work)
                .unwrap()
                .identities
                .is_empty()
        );
    });
}

/// A shared mailbox sent on behalf of is chosen in the address's form,
/// saved, answered from when mail came to it, and shown in From as whose
/// it is.
#[gpui::test]
fn delegated_mailboxes_are_set_in_settings_and_shown_in_from(cx: &mut TestAppContext) {
    use crate::manage::model::Delegation;
    let (view, cx, store) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(&view, Action::AccountSettings(work.clone()), cx);
    act(&view, Action::AddIdentity(work.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("identity-delegation-0").is_some());
    act(
        &view,
        Action::SetIdentityDelegation(Delegation::OnBehalf),
        cx,
    );
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.identity_inputs[0], "boss@example.com", w, cx);
        MailApp::set(&this.identity_inputs[1], "Bo Chief", w, cx);
        this.handle(Action::SaveIdentity, w, cx);
    });
    cx.run_until_parked();
    let boss = view.read_with(cx, |this, _| {
        assert!(this.identity_edit.is_none(), "the form closes once saved");
        let a = this.accounts.iter().find(|a| a.id == work).unwrap();
        a.identities[0].clone()
    });
    assert_eq!(boss.delegation, Delegation::OnBehalf);
    let saved = store.accounts().unwrap();
    assert_eq!(
        saved.iter().find(|a| a.id == work).unwrap().identities[0].delegation,
        Delegation::OnBehalf
    );
    // Editing it again keeps its choice.
    act(
        &view,
        Action::EditIdentity(work.clone(), boss.id.clone()),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.identity_edit.as_ref().unwrap().delegation,
            Delegation::OnBehalf
        );
    });
    act(&view, Action::CancelIdentity, cx);
    // Mail to the mailbox is answered from it, and From says so.
    let id = view.read_with(cx, |this, _| {
        this.messages
            .iter()
            .find(|m| m.account == work)
            .unwrap()
            .id
            .clone()
    });
    view.update(cx, |this, _| {
        let mut m = this.messages.find_mut(&id).unwrap();
        m.to = "Bo Chief <boss@example.com>".into();
        store.save_messages(std::slice::from_ref(&*m)).unwrap();
    });
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::Reply(false), cx);
    let composer = view.read_with(cx, |this, cx| {
        let composer = this.composers.last().unwrap().clone();
        assert_eq!(composer.read(cx).draft.identity, boss.id);
        composer
    });
    frame(cx);
    assert!(cx.debug_bounds("compose-from-delegated").is_some());
    composer.update(cx, |c, _| c.open_from_menu());
    frame(cx);
    assert!(cx.debug_bounds("from-delegated-0").is_some());
}

/// A shared mailbox found by Exchange opens the address form as Send As;
/// keeping its copies in its own Sent Items is offered only where the
/// account can (Microsoft Graph, Exchange Web Services).
#[gpui::test]
fn shared_mailboxes_are_added_as_send_as_with_their_copies_where_possible(cx: &mut TestAppContext) {
    use crate::manage::model::{Delegation, Provider};
    let (view, cx, _store) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(&view, Action::AccountSettings(work.clone()), cx);
    act(
        &view,
        Action::AddSharedMailbox(work.clone(), "sales@example.com".into(), "Sales".into()),
        cx,
    );
    frame(cx);
    view.read_with(cx, |this, cx| {
        let edit = this.identity_edit.as_ref().unwrap();
        assert_eq!(edit.delegation, Delegation::SendAs);
        assert_eq!(
            MailApp::value(&this.identity_inputs[0], cx),
            "sales@example.com"
        );
        assert_eq!(MailApp::value(&this.identity_inputs[1], cx), "Sales");
    });
    // Through IMAP and SMTP: not offered.
    assert!(cx.debug_bounds("identity-copy-to-mailbox").is_none());
    // Through Microsoft Graph: offered, and switched.
    view.update(cx, |this, _| {
        let a = this.accounts.iter_mut().find(|a| a.id == work).unwrap();
        a.provider = Provider::Outlook;
        a.api = true;
    });
    frame(cx);
    assert!(cx.debug_bounds("identity-copy-to-mailbox").is_some());
    act(&view, Action::ToggleIdentityCopy, cx);
    view.read_with(cx, |this, _| {
        assert!(this.identity_edit.as_ref().unwrap().copy_to_mailbox);
    });
    // One's own address isn't offered it.
    act(&view, Action::SetIdentityDelegation(Delegation::Own), cx);
    frame(cx);
    assert!(cx.debug_bounds("identity-copy-to-mailbox").is_none());
}

/// Each sending address's automatic Cc and Bcc are set in Settings, put
/// in new messages from it, and swapped for another's as From changes.
#[gpui::test]
fn sending_addresses_copy_their_automatic_cc_and_bcc(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(&view, Action::AccountSettings(work.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("account-auto-bcc").is_some());
    // The account's own address: typed on its page, saved as typing pauses.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.auto_bcc_input, "archive@example.com", w, cx);
    });
    view.update(cx, |this, cx| this.save_unsaved_account(cx));
    cx.run_until_parked();
    let saved = |store: &Arc<Store>| {
        store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|a| a.id == work)
            .unwrap()
    };
    assert_eq!(saved(&store).auto_bcc, "archive@example.com");
    // Another address, with its own; a wrong one is refused.
    act(&view, Action::AddIdentity(work.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("identity-auto-cc").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.identity_inputs[0], "desk@shop.example", w, cx);
        MailApp::set(&this.identity_inputs[7], "not an address", w, cx);
        this.handle(Action::SaveIdentity, w, cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.identity_edit.as_ref().unwrap().error.is_some());
    });
    view.update_in(cx, |this, w, cx| {
        MailApp::set(
            &this.identity_inputs[7],
            "Shop Team <team@shop.example>",
            w,
            cx,
        );
        MailApp::set(&this.identity_inputs[8], "crm@shop.example", w, cx);
        this.handle(Action::SaveIdentity, w, cx);
    });
    cx.run_until_parked();
    let desk = saved(&store).identities[0].clone();
    assert_eq!(desk.auto_cc, "Shop Team <team@shop.example>");
    assert_eq!(desk.auto_bcc, "crm@shop.example");
    // A new message from the account copies its archive.
    view.update_in(cx, |this, w, cx| {
        this.compose_with(0, None, None, Some("ana@example.com".into()), None, w, cx)
    });
    let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    let fields = |cx: &mut VisualTestContext| {
        composer.update(cx, |c, cx| {
            let d = c.snapshot(cx);
            assert_eq!(d.account, work);
            (d.cc, d.bcc)
        })
    };
    assert_eq!(fields(cx), (String::new(), "archive@example.com".into()));
    // As the desk: the desk's instead; what was typed stays.
    composer.update_in(cx, |c, w, cx| {
        let mut d = c.snapshot(cx);
        d.cc = "bo@example.com".into();
        c.draft = d;
        c.reload_fields(w, cx);
        c.choose_sender(work.clone(), None, Some(desk.id.clone()), w, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        fields(cx),
        (
            "bo@example.com, Shop Team <team@shop.example>".into(),
            "crm@shop.example".into()
        )
    );
    composer.read_with(cx, |c, _| assert!(c.show_cc && c.show_bcc));
    // Back to the account.
    composer.update_in(cx, |c, w, cx| {
        c.choose_sender(work.clone(), None, None, w, cx)
    });
    cx.run_until_parked();
    assert_eq!(
        fields(cx),
        ("bo@example.com".into(), "archive@example.com".into())
    );
}

#[gpui::test]
fn pasting_rich_text_offers_the_other_formatting(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let pasted = || paste::Pasted {
        plain: "bold".into(),
        formatted: "**bold**".into(),
        html: "<b>bold</b>".into(),
    };
    let text = |cx: &mut VisualTestContext| {
        composer.read_with(cx, |c, cx| {
            if c.draft.formatted {
                c.rich.read(cx).plain()
            } else {
                c.body.read(cx).value().to_string()
            }
        })
    };
    let html = |cx: &mut VisualTestContext| composer.read_with(cx, |c, cx| c.rich.read(cx).html());
    let formatted = |cx: &mut VisualTestContext| composer.read_with(cx, |c, _| c.draft.formatted);
    let label = |cx: &mut VisualTestContext| composer.read_with(cx, |c, _| c.paste_offer_label());

    // Off (the default), in a plain draft: plain text goes in, formatting
    // is offered.
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(false, w, cx);
        c.body.update(cx, |s, cx| s.set_text("", w, cx));
        c.insert_pasted(pasted(), w, cx);
    });
    cx.run_until_parked();
    assert!(text(cx).starts_with("bold") && !formatted(cx));
    assert_eq!(label(cx), Some("Paste with formatting"));
    frame(cx);
    assert!(cx.debug_bounds("compose-paste-offer").is_some());
    // Taken, the formatting makes the draft formatted, the text bold.
    composer.update_in(cx, |c, w, cx| c.swap_paste(w, cx));
    cx.run_until_parked();
    assert!(formatted(cx));
    assert!(html(cx).contains("<b>bold</b>"), "{}", html(cx));
    assert_eq!(label(cx), Some("Paste without formatting"));
    // Typing lets the offer go.
    composer.update_in(cx, |c, w, cx| {
        c.rich.update(cx, |r, cx| r.insert_text("!", Some(w), cx));
    });
    cx.run_until_parked();
    assert_eq!(label(cx), None);

    // On: the formatting goes in (turning a plain draft formatted), and
    // switching back to plain text leaves the draft plain again.
    composer.update_in(cx, |c, w, cx| {
        c.options.paste_formatted = true;
        c.set_formatted(false, w, cx);
        c.body.update(cx, |s, cx| s.set_text("", w, cx));
        c.insert_pasted(pasted(), w, cx);
    });
    cx.run_until_parked();
    assert!(formatted(cx));
    assert!(html(cx).contains("<b>bold</b>"), "{}", html(cx));
    assert_eq!(label(cx), Some("Paste without formatting"));
    composer.update_in(cx, |c, w, cx| c.swap_paste(w, cx));
    cx.run_until_parked();
    assert!(!formatted(cx));
    assert!(
        text(cx).starts_with("bold") && !text(cx).contains("**"),
        "{}",
        text(cx)
    );
    assert_eq!(label(cx), Some("Paste with formatting"));
}

/// The formatted composer edits the message as it looks: formats and
/// lists apply to the selection, typing goes on in them, and the draft
/// saves the HTML with its text beside it. Switching to plain text and
/// back, unchanged, keeps the formatting.
#[gpui::test]
fn formatted_drafts_are_edited_as_they_look(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(true, w, cx);
        c.rich.update(cx, |r, cx| {
            r.set_doc(crate::manage::richtext::Doc::empty(), cx);
            r.insert_text("Hello world", Some(w), cx);
            // "world" selected, made bold.
            r.sel.anchor = crate::manage::richtext::Pos::new(0, 6);
            r.sel.head = crate::manage::richtext::Pos::new(0, 11);
        });
        c.format(super::rich_editor::Mark::Bold, w, cx);
        c.rich.update(cx, |r, cx| {
            let end = r.doc.end();
            r.sel.anchor = end;
            r.sel.head = end;
            r.insert_text("\nfirst", Some(w), cx);
        });
        c.prefix_lines(super::composer::Lines::Bullets, w, cx);
    });
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("rich-editor").is_some());
    let d = composer.update(cx, |c, cx| c.snapshot(cx));
    assert!(d.formatted);
    assert_eq!(
        d.html, "<div>Hello <b>world</b></div><ul><li>first</li></ul>",
        "{}",
        d.html
    );
    assert_eq!(d.body, "Hello world\n- first");
    // Undone, the list goes.
    composer.update_in(cx, |c, w, cx| {
        c.rich.update(cx, |r, cx| r.undo(Some(w), cx))
    });
    let d = composer.update(cx, |c, cx| c.snapshot(cx));
    assert_eq!(d.html, "<div>Hello <b>world</b></div><div>first</div>");
    composer.update_in(cx, |c, w, cx| c.set_formatted(false, w, cx));
    assert_eq!(
        composer.read_with(cx, |c, cx| c.body.read(cx).value().to_string()),
        "Hello world\nfirst"
    );
    composer.update_in(cx, |c, w, cx| c.set_formatted(true, w, cx));
    let d = composer.update(cx, |c, cx| c.snapshot(cx));
    assert_eq!(d.html, "<div>Hello <b>world</b></div><div>first</div>");
    // Changed in between, the text is what's kept.
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(false, w, cx);
        c.body.update(cx, |s, cx| s.set_text("Other", w, cx));
        c.set_formatted(true, w, cx);
    });
    let d = composer.update(cx, |c, cx| c.snapshot(cx));
    assert_eq!(d.html, "<div>Other</div>");
}

/// With delivery receipts on, Settings offers which reports to ask for
/// (RFC 3461 NOTIFY) and the whole message back (RET); with a time limit,
/// what a late message does and a trace (RFC 2852). Each switch is kept.
#[gpui::test]
fn delivery_report_and_time_limit_options_are_in_settings(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(&view, Action::AccountSettings(work.clone()), cx);
    frame(cx);
    let selector =
        |name: &str| -> &'static str { Box::leak(format!("{name}-{work}").into_boxed_str()) };
    assert!(cx.debug_bounds(selector("dsn-failure")).is_none());
    assert!(cx.debug_bounds(selector("deliver-by-trace")).is_none());
    act(&view, Action::ToggleDeliveryReceipts(work.clone()), cx);
    act(&view, Action::SetDeliverWithin(work.clone(), 4), cx);
    frame(cx);
    for name in [
        "dsn-success",
        "dsn-failure",
        "dsn-delay",
        "dsn-full",
        "deliver-by-trace",
    ] {
        assert!(cx.debug_bounds(selector(name)).is_some(), "{name}");
    }
    act(&view, Action::SetDsn(work.clone(), DsnChange::Success), cx);
    act(
        &view,
        Action::SetDsn(work.clone(), DsnChange::ReturnFull),
        cx,
    );
    act(&view, Action::SetDeliverLateNotify(work.clone(), true), cx);
    act(&view, Action::ToggleDeliverByTrace(work.clone()), cx);
    let saved = store
        .accounts()
        .unwrap()
        .into_iter()
        .find(|a| a.id == work)
        .unwrap();
    assert!(!saved.dsn.success && saved.dsn.failure && saved.dsn.delay && saved.dsn.return_full);
    assert!(saved.deliver_late_notify && saved.deliver_by_trace);
}

/// The formatted editor takes typing through the window's input handler
/// (as input methods and phones' keyboards type) and the text fields' keys:
/// Enter starts a line, Shift-arrows select, the format shortcuts apply,
/// Undo undoes and Backspace at a line's start joins it to the one above.
#[gpui::test]
fn the_formatted_editor_takes_typing_and_keys(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.update(|_, cx| {
        let bindings = app_bindings(cx);
        cx.bind_keys(bindings);
    });
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(true, w, cx);
        c.rich.update(cx, |r, cx| {
            r.set_doc(crate::manage::richtext::Doc::empty(), cx);
            r.focus(w, cx);
        });
    });
    frame(cx);
    let html = |cx: &mut VisualTestContext| composer.read_with(cx, |c, cx| c.rich.read(cx).html());
    cx.simulate_input("Hello");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("world");
    frame(cx);
    assert_eq!(html(cx), "<div>Hello</div><div>world</div>");
    cx.simulate_keystrokes("shift-left shift-left shift-left shift-left shift-left secondary-b");
    frame(cx);
    assert_eq!(html(cx), "<div>Hello</div><div><b>world</b></div>");
    // Typing over the selection keeps its look.
    cx.simulate_input("there");
    frame(cx);
    assert_eq!(html(cx), "<div>Hello</div><div><b>there</b></div>");
    cx.simulate_keystrokes("secondary-z");
    frame(cx);
    assert_eq!(html(cx), "<div>Hello</div><div><b>world</b></div>");
    cx.simulate_keystrokes("left backspace");
    frame(cx);
    assert_eq!(html(cx), "<div>Hello<b>world</b></div>");
    // A list: Enter on an empty item ends it.
    composer.update_in(cx, |c, w, cx| {
        c.prefix_lines(super::composer::Lines::Bullets, w, cx)
    });
    cx.simulate_keystrokes("end enter");
    cx.simulate_input("two");
    cx.simulate_keystrokes("enter enter");
    cx.simulate_input("after");
    frame(cx);
    assert_eq!(
        html(cx),
        "<ul><li>Hello<b>world</b></li><li><b>two</b></li></ul><div><b>after</b></div>"
    );
    // The input method's view of the text: blocks a line apart.
    let text = composer.update_in(cx, |c, w, cx| {
        c.rich.update(cx, |r, cx| {
            let len = r.text_length_utf16(w, cx).unwrap();
            r.text_for_range(0..len, &mut None, w, cx).unwrap()
        })
    });
    assert_eq!(text, "Helloworld\ntwo\nafter");
    // Up and down go from line to line, across lists and paragraphs.
    composer.update_in(cx, |c, w, cx| {
        c.rich.update(cx, |r, cx| {
            r.set_doc(
                crate::manage::richtext::html::parse(
                    "<p>one</p><p>two</p><ul><li>three</li></ul>",
                    false,
                ),
                cx,
            );
            r.focus(w, cx);
        })
    });
    frame(cx);
    let head =
        |cx: &mut VisualTestContext| composer.read_with(cx, |c, cx| c.rich.read(cx).sel.head.block);
    cx.simulate_keystrokes("down");
    assert_eq!(head(cx), 1);
    cx.simulate_keystrokes("down");
    assert_eq!(head(cx), 2);
    cx.simulate_keystrokes("up up");
    assert_eq!(head(cx), 0);
}

/// A picture pasted into a formatted draft goes in where it was pasted,
/// shown in the text and naming its attachment; in a plain draft only
/// attached.
#[gpui::test]
fn pasted_pictures_are_placed_in_formatted_drafts(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let body = |cx: &mut VisualTestContext| {
        composer.read_with(cx, |c, cx| c.body.read(cx).value().to_string())
    };
    let picture = std::path::PathBuf::from("/drafts/x/Pasted image (2).png");
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(false, w, cx);
        c.body.update(cx, |s, cx| s.set_text("Look: ", w, cx));
        c.place_pictures(std::slice::from_ref(&picture), w, cx);
    });
    assert_eq!(body(cx), "Look: ");
    composer.update_in(cx, |c, w, cx| {
        c.body.update(cx, |s, cx| s.set_text("", w, cx));
        c.set_formatted(true, w, cx);
        c.place_pictures(std::slice::from_ref(&picture), w, cx);
    });
    let html = composer.read_with(cx, |c, cx| c.rich.read(cx).html());
    assert_eq!(
        html,
        "<div><img src=\"file:Pasted image (2).png\" alt=\"Pasted image (2)\"></div>"
    );
}

/// An encrypted message whose subject was hidden (RFC 9788 §5.2.1): its
/// outer Subject reads "...", and the reader shows the real one.
const SEALED: &[u8] = b"From: Ana <ana@example.org>\r\nTo: qa@example.com\r\nSubject: ...\r\nMessage-ID: <sealed@example.org>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/encrypted; protocol=\"application/pgp-encrypted\"; boundary=b\r\n\r\n--b\r\nContent-Type: application/pgp-encrypted\r\n\r\nVersion: 1\r\n--b\r\nContent-Type: application/octet-stream\r\n\r\n-----BEGIN PGP MESSAGE-----\r\n\r\nwcBMA0\r\n-----END PGP MESSAGE-----\r\n--b--\r\n";

/// A message `SEALED` stands for, read as decrypted: its real subject and
/// text, as the reader keeps them.
fn sealed_message(
    view: &Entity<MailApp>,
    store: &crate::manage::store::Store,
    cx: &mut VisualTestContext,
) -> String {
    view.update(cx, |this, _| {
        let mut m = this.messages.edit(2);
        m.message_id = "<sealed@example.org>".into();
        // Cached as an encrypted message is: its outside, "...".
        m.subject = "...".into();
        store.save_messages(std::slice::from_ref(&*m)).unwrap();
        store.save_raw(&m.id, SEALED).unwrap();
        // Decrypted here, as the reader would have it.
        let mut opened = m.clone();
        opened.subject = "Plans".into();
        opened.body = "Meet at noon.\nAt the usual place.".into();
        this.backend.keep_readable_for_test(opened.clone());
        *m = opened;
        m.id.clone()
    })
}

/// RFC 9788 §6.1: a reply to encrypted mail starts encrypted, its subject
/// hidden as the original's was, and says the real subject inside; a
/// reply to unencrypted mail starts as before.
#[gpui::test]
fn replies_to_encrypted_mail_start_encrypted_with_the_subject_hidden(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let id = sealed_message(&view, &store, cx);
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::Reply(false), cx);
    view.read_with(cx, |this, cx| {
        let draft = &this.composers.last().unwrap().read(cx).draft;
        assert!(draft.encrypt && draft.encrypt_subject, "{draft:?}");
        assert_eq!(draft.subject, "Re: Plans");
    });
    // A forward too.
    act(&view, Action::Forward, cx);
    view.read_with(cx, |this, cx| {
        let draft = &this.composers.last().unwrap().read(cx).draft;
        assert!(
            draft.encrypt && draft.encrypt_subject && draft.forwarding,
            "{draft:?}"
        );
    });
    let plain = view.read_with(cx, |this, _| this.messages[3].id.clone());
    act(&view, Action::Select(plain), cx);
    act(&view, Action::Reply(false), cx);
    view.read_with(cx, |this, cx| {
        let draft = &this.composers.last().unwrap().read(cx).draft;
        assert!(
            !draft.encrypt && !draft.encrypt_subject,
            "unchanged: {draft:?}"
        );
    });
}

/// RFC 9788 §6.1: turned unencrypted, such a reply asks first; sent, its
/// subject reads "..." and it carries none of the original's text.
#[gpui::test]
fn unencrypted_replies_to_encrypted_mail_leave_out_its_text_and_subject(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let id = sealed_message(&view, &store, cx);
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::Reply(false), cx);
    let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    composer.update_in(cx, |c, w, cx| {
        c.draft.encrypt = false;
        c.insert_reply_text("Sounds good.", w, cx);
    });
    composer.update_in(cx, |c, w, cx| c.request_send_at(None, w, cx));
    cx.run_until_parked();
    assert!(cx.has_pending_prompt(), "asked before going unencrypted");
    cx.simulate_prompt_answer("Send Without the Quote");
    cx.run_until_parked();
    composer.read_with(cx, |c, _| {
        assert_eq!(c.draft.subject, "...");
        assert!(c.draft.body.starts_with("Sounds good."), "{}", c.draft.body);
        assert!(
            !c.draft.body.contains("Meet at noon") && !c.draft.body.contains("> "),
            "{}",
            c.draft.body
        );
        assert!(!c.draft.encrypt);
    });
    // Kept encrypted, nothing is asked or changed.
    act(&view, Action::Reply(false), cx);
    let again = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    again.update_in(cx, |c, w, cx| c.request_send_at(None, w, cx));
    cx.run_until_parked();
    assert!(!cx.has_pending_prompt());
}

/// A formatted composer showing `html`, its editor focused.
fn rich_composer<'a>(
    html: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<Composer>, &'a mut VisualTestContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.update(|_, cx| {
        let bindings = app_bindings(cx);
        cx.bind_keys(bindings);
    });
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let html = html.to_owned();
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(true, w, cx);
        c.rich.update(cx, |r, cx| {
            r.set_doc(crate::manage::richtext::html::parse(&html, true), cx);
            r.focus(w, cx);
        });
    });
    frame(cx);
    (composer, cx)
}

fn rich_html(composer: &Entity<Composer>, cx: &mut VisualTestContext) -> String {
    composer.read_with(cx, |c, cx| c.rich.read(cx).html())
}

/// A table's cells are laid out side by side, in its rows, and the caret
/// moves down into the next row's cell below.
#[gpui::test]
fn tables_are_laid_out_as_tables(cx: &mut TestAppContext) {
    let (composer, cx) = rich_composer(
        "<table><tr><td>A</td><td>B</td></tr><tr><td>C</td><td>D</td></tr></table><p>after</p>",
        cx,
    );
    let rects = composer.read_with(cx, |c, cx| c.rich.read(cx).block_rects());
    assert_eq!(rects.len(), 5);
    let (a, b, c, d, after) = (rects[0], rects[1], rects[2], rects[3], rects[4]);
    assert!(b.left() > a.right() - px(1.), "B beside A: {a:?} {b:?}");
    assert_eq!(a.top(), b.top());
    assert!(
        c.top() >= a.bottom() && (c.left() - a.left()).abs() < px(1.),
        "C below A: {a:?} {c:?}"
    );
    assert!(d.left() > c.right() - px(1.) && d.top() == c.top());
    assert!(after.top() >= d.bottom());
    // Down from B goes to D, the cell below it.
    composer.update_in(cx, |c, _, cx| {
        c.rich.update(cx, |r, cx| {
            r.sel = Default::default();
            r.sel.anchor = crate::manage::richtext::Pos::new(1, 0);
            r.sel.head = r.sel.anchor;
            cx.notify();
        })
    });
    frame(cx);
    cx.simulate_keystrokes("down");
    assert_eq!(
        composer.read_with(cx, |c, cx| c.rich.read(cx).sel.head.block),
        3
    );
}

/// A small picture sits in the line of text, between the words around it;
/// selected, its grip resizes it, keeping its shape, as one undoable step.
#[gpui::test]
fn pictures_flow_with_the_text_and_resize_by_their_grip(cx: &mut TestAppContext) {
    let (composer, cx) = rich_composer(
        "<div>before <img src=\"https://e.com/x.png\" alt=\"x\" width=\"40\" height=\"20\"> after</div>",
        cx,
    );
    let caret = |at: usize, cx: &mut VisualTestContext| {
        composer.read_with(cx, |c, cx| {
            c.rich
                .read(cx)
                .caret_rect(crate::manage::richtext::Pos::new(0, at))
                .unwrap()
        })
    };
    let picture = composer.read_with(cx, |c, cx| c.rich.read(cx).picture_rects())[0];
    assert_eq!(picture.size, size(px(40.), px(20.)));
    let text_end = composer.read_with(cx, |c, cx| c.rich.read(cx).doc.block(0).len());
    let (start, end) = (caret(0, cx), caret(text_end, cx));
    assert!(
        picture.left() > start.left() && picture.right() < end.right(),
        "in the line: {picture:?}"
    );
    assert!((start.bottom() - end.bottom()).abs() < px(1.), "one line");
    // A click selects it; its grip, dragged, makes it bigger.
    cx.simulate_click(picture.center(), Modifiers::none());
    frame(cx);
    assert!(composer.read_with(cx, |c, cx| !c.rich.read(cx).sel.is_empty()));
    let grip = picture.bottom_right();
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        grip + point(px(40.), px(0.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    frame(cx);
    let live = composer.read_with(cx, |c, cx| c.rich.read(cx).picture_rects())[0];
    assert_eq!(live.size.width, px(80.));
    cx.simulate_mouse_up(
        grip + point(px(40.), px(0.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    frame(cx);
    let html = rich_html(&composer, cx);
    assert!(html.contains("width=\"80\" height=\"40\""), "{html}");
    composer.update_in(cx, |c, w, cx| {
        c.rich.update(cx, |r, cx| r.undo(Some(w), cx))
    });
    assert!(rich_html(&composer, cx).contains("width=\"40\" height=\"20\""));
}

/// A misspelled word is offered spellings on a right click, and the one
/// chosen takes its place; Learn makes it right from then on.
#[gpui::test]
fn misspelled_words_offer_spellings(cx: &mut TestAppContext) {
    let (composer, cx) = rich_composer("<div>Say helo now</div>", cx);
    let at = composer.read_with(cx, |c, cx| {
        c.rich
            .read(cx)
            .caret_rect(crate::manage::richtext::Pos::new(0, 6))
            .unwrap()
    });
    cx.simulate_mouse_down(at.center(), MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at.center(), MouseButton::Right, Modifiers::none());
    frame(cx);
    assert!(composer.read_with(cx, |c, cx| c.rich.read(cx).menu_open()));
    let first = cx.debug_bounds("spelling-0").expect("a spelling offered");
    assert!(cx.debug_bounds("spelling-learn").is_some());
    cx.simulate_click(first.center(), Modifiers::none());
    frame(cx);
    assert_eq!(rich_html(&composer, cx), "<div>Say hello now</div>");
    assert!(!composer.read_with(cx, |c, cx| c.rich.read(cx).menu_open()));
    // A word that's right gets no spellings, only the edit menu.
    cx.simulate_mouse_down(at.center(), MouseButton::Right, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("spelling-0").is_none());
    assert!(cx.debug_bounds("menu-paste").is_some());
}

/// Lets the plain editor's spelling check run: typing's pause, the check
/// off the window's thread, a chosen language's checker being made.
fn spelling_settles(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        frame(cx);
        cx.executor().advance_clock(Duration::from_millis(400));
        cx.run_until_parked();
    }
    frame(cx);
}

fn body_text(composer: &Entity<Composer>, cx: &mut VisualTestContext) -> String {
    composer.read_with(cx, |c, cx| c.body.read(cx).value().to_string())
}

/// The plain text editor underlines misspelled words once typing pauses
/// (not in quoted lines), in the language chosen for the message from the
/// footer, which the draft keeps; a spelling chosen takes the word's place.
#[gpui::test]
fn plain_text_is_spellchecked_in_the_chosen_language(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(false, w, cx);
        c.body.update(cx, |s, cx| {
            s.set_text("Say helo and bonjor\n> helo there\n", w, cx)
        });
    });
    spelling_settles(cx);
    let misspelled =
        |cx: &mut VisualTestContext| composer.read_with(cx, |c, cx| c.plain_misspelled(cx));
    assert_eq!(misspelled(cx), ["helo"], "in the languages in use");

    // French, from the footer's menu, which lists the dictionaries.
    assert!(cx.debug_bounds("compose-spell-language").is_some());
    composer.update(cx, |c, cx| c.toggle_language_menu(cx));
    spelling_settles(cx);
    assert!(cx.debug_bounds("spell-language-menu").is_some());
    assert!(cx.debug_bounds("spell-language-auto").is_some());
    assert!(cx.debug_bounds("spell-language-en_US").is_some());
    let french = cx
        .debug_bounds("spell-language-fr_FR")
        .expect("French offered");
    cx.simulate_click(french.center(), Modifiers::none());
    spelling_settles(cx);
    assert!(cx.debug_bounds("spell-language-menu").is_none());
    composer.read_with(cx, |c, _| assert_eq!(c.draft.spell_language, "fr_FR"));
    assert_eq!(misspelled(cx), ["bonjor"], "in French alone");

    // The menu's spelling, where the word still is; a stale one does nothing.
    composer.update_in(cx, |c, w, cx| {
        let stale = composer::UseSpelling {
            start: 0,
            word: "bonjor".into(),
            with: "bonjour".into(),
        };
        c.use_spelling(&stale, w, cx);
    });
    assert_eq!(
        body_text(&composer, cx),
        "Say helo and bonjor\n> helo there\n"
    );
    composer.update_in(cx, |c, w, cx| {
        let choice = composer::UseSpelling {
            start: 13,
            word: "bonjor".into(),
            with: "bonjour".into(),
        };
        c.use_spelling(&choice, w, cx);
    });
    assert_eq!(
        body_text(&composer, cx),
        "Say helo and bonjour\n> helo there\n"
    );
    spelling_settles(cx);
    assert!(misspelled(cx).is_empty());

    // Back to the languages in use; a formatted message has no plain marks.
    composer.update(cx, |c, cx| c.set_spell_language(None, cx));
    spelling_settles(cx);
    assert_eq!(
        composer.read_with(cx, |c, _| c.draft.spell_language.clone()),
        ""
    );
    assert_eq!(misspelled(cx), ["helo"]);
    composer.update_in(cx, |c, w, cx| c.set_formatted(true, w, cx));
    spelling_settles(cx);
    assert!(misspelled(cx).is_empty());
}

/// A language the draft names, unchecked or with no dictionary here,
/// underlines nothing and shows in the menu as missing.
#[gpui::test]
fn a_language_without_a_dictionary_checks_nothing(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(false, w, cx);
        c.draft.spell_language = "xx_XX".into();
        c.body.update(cx, |s, cx| s.set_text("Say helo now", w, cx));
    });
    spelling_settles(cx);
    assert!(
        composer
            .read_with(cx, |c, cx| c.plain_misspelled(cx))
            .is_empty()
    );
    composer.update(cx, |c, cx| c.toggle_language_menu(cx));
    spelling_settles(cx);
    assert!(cx.debug_bounds("spell-language-missing").is_some());
    // Something that isn't a language tag is the languages in use.
    composer.update(cx, |c, _| c.draft.spell_language = "../../x".into());
    assert_eq!(
        composer.read_with(cx, |c, _| c.spell_language().map(str::to_owned)),
        None
    );
}

/// A finger's long press selects the word under it and opens the edit
/// menu with the selection's handles; a finger's tap only places the caret.
#[gpui::test]
fn a_long_press_selects_a_word(cx: &mut TestAppContext) {
    let (composer, cx) = rich_composer("<div>one two three</div>", cx);
    let at = composer
        .read_with(cx, |c, cx| {
            c.rich
                .read(cx)
                .caret_rect(crate::manage::richtext::Pos::new(0, 5))
                .unwrap()
        })
        .center();
    for phase in [gpui::TouchPhase::Started, gpui::TouchPhase::Ended] {
        cx.simulate_event(gpui::LongPressEvent {
            phase,
            start_position: at,
            position: at,
        });
    }
    frame(cx);
    composer.read_with(cx, |c, cx| {
        let r = c.rich.read(cx);
        assert_eq!(r.selected_text(), "two");
        assert!(r.menu_open());
    });
    assert!(cx.debug_bounds("menu-copy").is_some());
    // The end's handle, dragged, takes the selection on to "three".
    let (end_caret, three) = composer.read_with(cx, |c, cx| {
        let r = c.rich.read(cx);
        (
            r.caret_rect(r.sel.end()).unwrap(),
            r.caret_rect(crate::manage::richtext::Pos::new(0, 13))
                .unwrap(),
        )
    });
    let grab =
        gpui_base::TouchHandle::hit_bounds(gpui_base::SelectionEdge::End, end_caret).center();
    let to = point(three.center().x, grab.y);
    for (phase, position) in [
        (gpui::TouchPhase::Started, grab),
        (gpui::TouchPhase::Moved, to),
        (gpui::TouchPhase::Ended, to),
    ] {
        cx.simulate_event(gpui::TouchDragEvent {
            phase,
            start_position: grab,
            position,
        });
    }
    frame(cx);
    assert_eq!(
        composer.read_with(cx, |c, cx| c.rich.read(cx).selected_text()),
        "two three"
    );
}

/// Dragging a selection past the bottom scrolls on, the selection
/// following.
#[gpui::test]
fn dragging_a_selection_past_the_edge_scrolls(cx: &mut TestAppContext) {
    let lines: String = (0..80).map(|i| format!("<div>line {i}</div>")).collect();
    let (composer, cx) = rich_composer(&lines, cx);
    let view = composer.read_with(cx, |c, cx| c.rich.read(cx).scroll.bounds());
    let start = view.origin + point(px(20.), px(10.));
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    let below = point(start.x, view.bottom() + px(60.));
    cx.simulate_mouse_move(below, MouseButton::Left, Modifiers::none());
    for _ in 0..20 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.run_until_parked();
        frame(cx);
    }
    let (offset, head) = composer.read_with(cx, |c, cx| {
        let r = c.rich.read(cx);
        (r.scroll.offset().y, r.sel.head.block)
    });
    cx.simulate_mouse_up(below, MouseButton::Left, Modifiers::none());
    assert!(offset < px(0.), "scrolled: {offset:?}");
    assert!(head > 5, "the selection followed: {head}");
}

/// Copied for other apps, the draft's pictures go with the text, in it.
#[gpui::test]
fn copies_for_other_apps_carry_their_pictures(cx: &mut TestAppContext) {
    let dir = crate::sys::temp_dir().join(format!("picacho-copy-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let picture = dir.join("dot.png");
    crate::sys::fs::write(&picture, b"\x89PNG-dot").unwrap();
    let (composer, cx) = rich_composer("<div>a <img src=\"file:dot.png\" alt=\"dot\"> b</div>", cx);
    let shared = composer.update_in(cx, |c, _, cx| {
        c.rich.update(cx, |r, _| {
            r.set_files(std::slice::from_ref(&picture));
            r.sel.anchor = crate::manage::richtext::Pos::default();
            r.sel.head = r.doc.end();
            r.shared_html()
        })
    });
    assert!(
        shared.contains("src=\"data:image/png;base64,iVBORy1kb3Q=\""),
        "{shared}"
    );
    assert!(!shared.contains("file:"), "{shared}");
    crate::sys::fs::remove_dir_all(dir).unwrap();
}

/// Copied to a clipboard with little room (Android's), the pictures that
/// don't fit are left out, the formatting kept; past the room entirely,
/// nothing is handed over and the text goes as plain text.
#[gpui::test]
fn copies_too_large_for_the_clipboard_leave_their_pictures_out(cx: &mut TestAppContext) {
    let dir = crate::sys::temp_dir().join(format!("picacho-copy-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let small = dir.join("dot.png");
    crate::sys::fs::write(&small, b"\x89PNG-dot").unwrap();
    let large = dir.join("big.png");
    crate::sys::fs::write(&large, vec![7u8; 3000]).unwrap();
    let (composer, cx) = rich_composer(
        "<div><b>bold</b> <img src=\"file:dot.png\"> <img src=\"file:big.png\"> \
         <img src=\"data:image/gif;base64,R0lGODlhAQABAAAAACw=\"></div>",
        cx,
    );
    composer.update_in(cx, |c, _, cx| {
        c.rich.update(cx, |r, _| {
            r.set_files(&[small.clone(), large.clone()]);
            let fragment = || {
                r.doc
                    .slice(crate::manage::richtext::Pos::default(), r.doc.end())
            };
            let text = "bold";
            // Room for the small picture only.
            let mut written = vec![];
            let mut write = |html: &str, text: &str| {
                written.push((html.to_owned(), text.to_owned()));
                true
            };
            assert!(r.share(fragment(), text, 50, 1 << 20, &mut write));
            assert_eq!(written.len(), 1);
            let (html, plain) = &written[0];
            assert_eq!(plain, "bold");
            assert!(html.contains("<b>bold</b>"), "{html}");
            assert!(html.contains("base64,iVBORy1kb3Q="), "{html}");
            assert!(!html.contains("R0lGOD"), "{html}");
            assert!(!html.contains("file:"), "{html}");
            assert_eq!(html.matches("<img").count(), 1, "{html}");
            // All the pictures fit, but not the HTML: again without them.
            let mut written = vec![];
            let mut write = |html: &str, _: &str| {
                written.push(html.to_owned());
                true
            };
            assert!(r.share(fragment(), text, 1 << 20, 1000, &mut write));
            assert_eq!(written.len(), 1);
            assert!(!written[0].contains("<img"), "{}", written[0]);
            assert!(written[0].contains("bold"), "{}", written[0]);
            // Refused with its pictures (Android's limit): again without.
            let mut written = vec![];
            let mut write = |html: &str, _: &str| {
                written.push(html.to_owned());
                written.len() > 1
            };
            assert!(r.share(fragment(), text, 1 << 20, 1 << 20, &mut write));
            assert_eq!(written.len(), 2);
            assert!(written[0].contains("<img") && !written[1].contains("<img"));
            // No room at all: nothing handed over.
            let mut calls = 0;
            let mut write = |_: &str, _: &str| {
                calls += 1;
                true
            };
            assert!(!r.share(fragment(), text, 1 << 20, 3, &mut write));
            assert_eq!(calls, 0);
        })
    });
    crate::sys::fs::remove_dir_all(dir).unwrap();
}

/// Copying from the formatted composer where the system's clipboard can't
/// take HTML (tests) still copies its text.
#[gpui::test]
fn copying_formatted_text_puts_its_text_on_the_clipboard(cx: &mut TestAppContext) {
    let (composer, cx) = rich_composer("<div>hello <b>world</b></div>", cx);
    composer.update(cx, |c, cx| {
        c.rich.update(cx, |r, _| {
            r.sel.anchor = crate::manage::richtext::Pos::default();
            r.sel.head = r.doc.end();
        })
    });
    cx.simulate_keystrokes("secondary-c");
    cx.run_until_parked();
    assert_eq!(
        cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
        Some("hello world")
    );
}

/// Replies written below the quote, signatures below it, and signatures
/// without their "-- " line, as Settings → Composing chooses.
#[gpui::test]
fn replies_and_signatures_are_placed_as_chosen(cx: &mut TestAppContext) {
    use crate::manage::composing::{ReplyStyle, SignaturePlacement};
    let (view, cx, _) = two_accounts(cx);
    let reply = |options: ComposeOptions, index: usize, cx: &mut VisualTestContext| {
        act(&view, Action::SetComposeOptions(Box::new(options)), cx);
        let id = view.read_with(cx, |this, _| this.messages[index].id.clone());
        act(&view, Action::Select(id), cx);
        act(&view, Action::Reply(false), cx);
        let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
        composer.update_in(cx, |c, w, cx| c.insert_reply_text("Thanks!", w, cx));
        cx.run_until_parked();
        composer.update(cx, |c, cx| c.snapshot(cx).body)
    };
    let base = ComposeOptions {
        formatted: false,
        signature: "Sam".into(),
        reply_placement: ReplyPlacement::Window,
        ..ComposeOptions::default()
    };
    // Written below the quote, signed at the end.
    let below = reply(
        ComposeOptions {
            reply_style: ReplyStyle::BelowQuote,
            ..base.clone()
        },
        2,
        cx,
    );
    let first = below.lines().next().unwrap_or("");
    assert!(crate::manage::composing::introduces_quote(first), "{below}");
    assert!(below.ends_with("\n\nThanks!\n\n-- \nSam"), "{below}");
    // Written above, signed below the quote, without the "-- " line.
    let signed_below = reply(
        ComposeOptions {
            signature_placement: SignaturePlacement::BelowQuote,
            signature_delimiter: false,
            ..base.clone()
        },
        3,
        cx,
    );
    assert!(signed_below.starts_with("Thanks!\n\n"), "{signed_below}");
    assert!(signed_below.ends_with("\n\nSam"), "{signed_below}");
    assert!(!signed_below.contains("-- \n"), "{signed_below}");
    // Formatted, below the quote: the reply goes after the quote, the
    // signature (marked as such) after it.
    let rich = reply(
        ComposeOptions {
            formatted: true,
            reply_style: ReplyStyle::BelowQuote,
            ..base
        },
        4,
        cx,
    );
    let thanks = rich.find("Thanks!").expect("written in");
    let quote = rich.find("\n> ").expect("quoted");
    let sig = rich.rfind("-- \nSam").expect("signed");
    assert!(quote < thanks && thanks < sig, "{rich}");
}

/// Read and delivery receipts are chosen for each message in the More
/// menu, starting from what its account says; back at that, the message
/// follows the account again.
#[gpui::test]
fn each_message_chooses_its_own_receipts(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.read_with(cx, |c, _| {
        assert!(!c.asks_read_receipt() && !c.asks_delivery_receipt());
    });
    composer.update(cx, |c, cx| {
        c.toggle_read_receipt(cx);
        c.toggle_delivery_receipt(cx);
    });
    composer.read_with(cx, |c, _| {
        assert!(c.asks_read_receipt() && c.asks_delivery_receipt());
        assert_eq!(c.draft.read_receipt, Some(true));
        assert_eq!(c.draft.delivery_receipt, Some(true));
    });
    composer.update(cx, |c, cx| c.toggle_read_receipt(cx));
    composer.read_with(cx, |c, _| {
        assert!(!c.asks_read_receipt());
        assert_eq!(c.draft.read_receipt, None, "the account's choice again");
    });
    // The More menu shows each, checked while on.
    composer.update(cx, |c, cx| {
        c.more_open_for_test();
        cx.notify();
    });
    frame(cx);
    for id in [
        "more-read-receipt",
        "more-delivery-receipt",
        "more-expiry",
        "more-headers",
        "more-html-source",
    ] {
        assert!(cx.debug_bounds(id).is_some(), "{id}");
    }
}

/// RFC 10080: an expiry date is chosen from the More menu with Send
/// Later's picker, shown in a banner while set, and taken off there.
#[gpui::test]
fn a_message_can_say_when_it_expires(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| c.open_expiry(w, cx));
    frame(cx);
    assert!(cx.debug_bounds("expiry-preset-0").is_some());
    assert!(cx.debug_bounds("compose-expiry").is_none());
    let at = chrono::Utc::now().timestamp() + 86_400;
    composer.update(cx, |c, cx| c.set_expiry_at(Some(at), cx));
    frame(cx);
    composer.read_with(cx, |c, _| assert_eq!(c.draft.expires_at, Some(at)));
    assert!(cx.debug_bounds("compose-expiry").is_some());
    assert!(
        cx.debug_bounds("expiry-preset-0").is_none(),
        "the picker closed"
    );
    let remove = cx
        .debug_bounds("compose-no-expiry")
        .expect("drawn")
        .center();
    cx.simulate_click(remove, Modifiers::none());
    frame(cx);
    composer.read_with(cx, |c, _| assert_eq!(c.draft.expires_at, None));
    assert!(cx.debug_bounds("compose-expiry").is_none());
}

/// Custom headers are written one a line; what can't be sent says why,
/// keeps the last headers that could, and stops sending.
#[gpui::test]
fn custom_headers_are_written_checked_and_kept(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    type_into(&composer, "ana@example.com", "Ticket", cx);
    composer.update_in(cx, |c, w, cx| {
        c.type_headers("X-Ticket: 42\nX-Campaign: spring", w, cx)
    });
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("compose-headers").is_some());
    composer.read_with(cx, |c, _| {
        assert_eq!(c.headers_error(), None);
        let names: Vec<_> = c.draft.headers.iter().map(|h| h.name.as_str()).collect();
        assert_eq!(names, ["X-Ticket", "X-Campaign"]);
    });
    composer.update_in(cx, |c, w, cx| {
        c.type_headers("X-Ticket: 42\nSubject: sneaky", w, cx)
    });
    cx.run_until_parked();
    composer.read_with(cx, |c, _| {
        assert!(c.headers_error().is_some());
        assert_eq!(c.draft.headers.len(), 2, "the last good headers stay");
    });
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert!(this.outbox.is_empty(), "not sent");
        assert!(this.composers[0].read(cx).error.is_some());
    });
    // Closed, a line names them.
    composer.update(cx, |c, cx| c.close_headers(cx));
    frame(cx);
    assert!(cx.debug_bounds("compose-headers").is_none());
    assert!(cx.debug_bounds("compose-headers-summary").is_some());
    let d = composer.update(cx, |c, cx| c.snapshot(cx));
    assert_eq!(d.headers.len(), 2);
}

/// Edit HTML shows the formatted message's HTML as text, sent as written;
/// back in the formatted editor, it reads what was written.
#[gpui::test]
fn html_is_edited_by_hand_and_read_back(cx: &mut TestAppContext) {
    let (composer, cx) = rich_composer("<div>Hello <b>world</b></div>", cx);
    composer.update_in(cx, |c, w, cx| c.set_html_source(true, w, cx));
    frame(cx);
    assert!(cx.debug_bounds("compose-html-source-done").is_some());
    assert!(cx.debug_bounds("rich-editor").is_none());
    let source = composer.read_with(cx, |c, cx| c.body.read(cx).value().to_string());
    assert_eq!(source, "<div>Hello <b>world</b></div>");
    let written =
        "<style>p{color:red}</style><p>Hi <i>there</i></p><img src=\"file:cat.png\" alt=\"cat\">";
    composer.update_in(cx, |c, w, cx| {
        c.body.update(cx, |s, cx| s.set_text(written, w, cx));
        // Formatting keys do nothing to hand-written HTML.
        c.format(super::rich_editor::Mark::Bold, w, cx);
    });
    cx.run_until_parked();
    let d = composer.update(cx, |c, cx| c.snapshot(cx));
    composer.read_with(cx, |c, _| {
        assert_eq!(c.source_files_for_test(), ["cat.png"]);
    });
    assert!(d.formatted && d.html_source);
    // The preview shows no picture from elsewhere.
    composer.update_in(cx, |c, w, cx| {
        c.body.update(cx, |s, cx| {
            s.set_text(
                format!("{written}<img src=\"https://tracker.example/p.gif\" alt=\"pixel\">"),
                w,
                cx,
            )
        });
        c.toggle_preview(cx);
    });
    frame(cx);
    assert!(cx.debug_bounds("compose-preview").is_some());
    let preview = composer.read_with(cx, |c, cx| c.source_preview(cx).to_string());
    assert!(!preview.contains("tracker.example"), "{preview}");
    assert!(preview.contains("pixel"), "{preview}");
    composer.update_in(cx, |c, w, cx| {
        c.toggle_preview(cx);
        c.body.update(cx, |s, cx| s.set_text(written, w, cx));
    });
    assert_eq!(d.html, written);
    assert!(d.body.starts_with("Hi there"), "{}", d.body);
    // Back in the editor: what it can show of it.
    composer.update_in(cx, |c, w, cx| c.set_html_source(false, w, cx));
    frame(cx);
    assert!(cx.debug_bounds("rich-editor").is_some());
    let d = composer.update(cx, |c, cx| c.snapshot(cx));
    assert!(!d.html_source);
    assert!(d.html.contains("<i>there</i>"), "{}", d.html);
    // Plain text from hand-written HTML: its text.
    composer.update_in(cx, |c, w, cx| {
        c.set_html_source(true, w, cx);
        c.set_formatted(false, w, cx);
    });
    let d = composer.update(cx, |c, cx| c.snapshot(cx));
    assert!(!d.formatted && !d.html_source);
    assert!(d.body.starts_with("Hi there"), "{}", d.body);
}

/// What `composer`'s draft would be warned about, sent now.
fn doubts(composer: &Entity<Composer>, cx: &mut VisualTestContext) -> Vec<String> {
    composer.update(cx, |c, cx| {
        let d = c.snapshot(cx);
        c.send_doubts(&d)
    })
}

#[gpui::test]
fn sending_outside_the_organization_asks_first(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    type_into(
        &composer,
        "Ana <ana@example.com>, eve@partner.test, work@example.com",
        "Plans",
        cx,
    );
    // Off by default: nothing is asked.
    assert!(doubts(&composer, cx).is_empty());

    let mut options = view.read_with(cx, |this, _| this.compose_options.clone());
    options.warn_external_recipients = true;
    act(
        &view,
        Action::SetComposeOptions(Box::new(options.clone())),
        cx,
    );
    // The sender's own domain is the organization; only Eve is outside it.
    assert_eq!(
        doubts(&composer, cx),
        ["1 recipient is outside your organization: eve@partner.test."]
    );
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    assert!(cx.has_pending_prompt(), "asked before sending");
    cx.simulate_prompt_answer("Keep Editing");
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.outbox.is_empty(), "not sent");
        assert_eq!(this.composers.len(), 1);
    });

    // Domains set in Settings take the sender's place; their subdomains
    // count, look-alikes don't.
    view.update(cx, |this, cx| {
        this.save_internal_domains("Partner.test, corp.example", cx)
    });
    let kept = view.read_with(cx, |this, _| this.compose_options.internal_domains.clone());
    assert_eq!(kept, ["partner.test", "corp.example"]);
    type_into(
        &composer,
        "eve@partner.test, bo@eu.corp.example, x@corp.example.evil.test, \
         a@example.com, b@example.com, c@example.com, d@example.com, e@example.com",
        "Plans",
        cx,
    );
    assert_eq!(
        doubts(&composer, cx),
        [
            "6 recipients are outside your organization: x@corp.example.evil.test, \
          a@example.com, b@example.com, c@example.com, d@example.com and 1 more."
        ]
    );

    // Sent anyway, it goes.
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("Send");
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert_eq!(this.outbox.len(), 1));
}

#[gpui::test]
fn replies_to_many_people_ask_first(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.messages[0].id.clone());
    act(&view, Action::Select(id), cx);
    act(&view, Action::Reply(true), cx);
    let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    let people = |n: usize| -> String {
        (0..n)
            .map(|i| format!("p{i}@example.com"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let set_to = |to: String, cx: &mut VisualTestContext| {
        composer.update_in(cx, |c, w, cx| {
            c.snapshot(cx);
            c.draft.to = to;
            c.draft.cc.clear();
            c.draft.bcc.clear();
            c.reload_fields(w, cx);
        });
        cx.run_until_parked();
    };
    // Nine others (and a copy to oneself, which isn't another person).
    set_to(
        format!("{}, work@example.com, P0@example.com", people(9)),
        cx,
    );
    assert!(
        doubts(&composer, cx).is_empty(),
        "{:?}",
        doubts(&composer, cx)
    );
    set_to(people(10), cx);
    assert_eq!(doubts(&composer, cx), ["This reply goes to 10 people."]);
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    assert!(cx.has_pending_prompt(), "asked before replying to everyone");
    cx.simulate_prompt_answer("Keep Editing");
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(this.outbox.is_empty()));

    // Forwards aren't replies; and Off never asks.
    composer.update(cx, |c, _| c.draft.forwarding = true);
    assert!(doubts(&composer, cx).is_empty());
    composer.update(cx, |c, _| c.draft.forwarding = false);
    let mut options = view.read_with(cx, |this, _| this.compose_options.clone());
    options.confirm_reply_to = 0;
    act(&view, Action::SetComposeOptions(Box::new(options)), cx);
    assert!(doubts(&composer, cx).is_empty());
}

#[gpui::test]
fn settings_set_the_organization_and_large_reply_guardrails(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Composing), cx);
    frame(cx);
    assert!(cx.debug_bounds("external-recipients").is_some());
    assert!(cx.debug_bounds("confirm-reply-to-3").is_some());
    assert!(
        cx.debug_bounds("internal-domains").is_none(),
        "shown once the warning is on"
    );
    let mut options = view.read_with(cx, |this, _| this.compose_options.clone());
    options.warn_external_recipients = true;
    options.confirm_reply_to = 20;
    act(&view, Action::SetComposeOptions(Box::new(options)), cx);
    frame(cx);
    assert!(cx.debug_bounds("internal-domains").is_some());

    // Typed, the domains are kept once typing pauses, as read.
    view.update_in(cx, |this, w, cx| {
        this.internal_domains_input.update(cx, |s, cx| {
            s.set_text("Corp.example; bad_domain, *.eu.corp.example", w, cx)
        })
    });
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.run_until_parked();
    let saved: ComposeOptions = serde_json::from_str(
        &store
            .preference(crate::manage::composing::PREFERENCE)
            .expect("saved"),
    )
    .unwrap();
    assert!(saved.warn_external_recipients);
    assert_eq!(saved.confirm_reply_to, 20);
    assert_eq!(saved.internal_domains, ["corp.example", "eu.corp.example"]);
}

/// Edit as New opens a message as a new draft where new messages open:
/// its recipients, subject, text and attachment, answering nothing, and
/// replies going where the person's own settings send them rather than
/// where the sender asked.
#[gpui::test]
fn edit_as_new_opens_the_message_as_a_new_draft(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    const SOURCE: &[u8] = b"From: Sophie <sophie@example.com>\r\nTo: work@example.com, ana@example.org\r\nCc: daniel@example.com\r\nSubject: Offsite agenda\r\nMessage-ID: <agenda@example.com>\r\nReply-To: list@example.com\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=m\r\n\r\n--m\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nDay one: planning.\r\n--m\r\nContent-Type: text/plain; name=\"agenda.txt\"\r\nContent-Disposition: attachment; filename=\"agenda.txt\"\r\n\r\nItems\r\n--m--\r\n";
    let id = view.update(cx, |this, _| {
        let mut m = this.messages.edit(2);
        m.size = SOURCE.len() as u32;
        m.partial = false;
        m.folder = Folder::Inbox;
        store.save_messages(std::slice::from_ref(&*m)).unwrap();
        store.save_raw(&m.id, SOURCE).unwrap();
        m.id.clone()
    });
    act(&view, Action::Select(id.clone()), cx);
    act(
        &view,
        Action::ReplyTo(id.clone(), super::compose::EDIT_AS_NEW),
        cx,
    );
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert!(this.opening_as_new.is_empty());
        assert_eq!(this.composers.len(), 1, "{}", this.status);
        let composer = this.composers[0].read(cx);
        assert_ne!(composer.placement, Placement::Inline);
        assert!(this.inline_composer(&id).is_none());
        let draft = &composer.draft;
        assert_eq!(draft.subject, "Offsite agenda");
        assert!(draft.to.contains("work@example.com") && draft.to.contains("ana@example.org"));
        assert!(draft.cc.contains("daniel@example.com"));
        assert!(draft.body.contains("Day one: planning."), "{}", draft.body);
        assert!(draft.reply_id.is_empty() && draft.references.is_empty());
        assert!(draft.original.is_empty() && !draft.forwarding);
        assert!(draft.reply_to.is_empty(), "{}", draft.reply_to);
        assert_eq!(draft.attachments.len(), 1);
        assert_eq!(
            draft.attachments[0].file_name().unwrap().to_string_lossy(),
            "agenda.txt"
        );
    });
    // Asked again, it opens again: another draft of its own.
    act(&view, Action::ReplyTo(id, super::compose::EDIT_AS_NEW), cx);
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert_eq!(this.composers.len(), 2);
        assert_ne!(
            this.composers[0].read(cx).draft.id,
            this.composers[1].read(cx).draft.id
        );
    });
}

#[gpui::test]
fn reply_to_list_answers_the_list_and_its_links_show_in_the_details(cx: &mut TestAppContext) {
    use crate::manage::list_headers::{ListLink, ListLinkKind};
    let (view, cx, _) = two_accounts(cx);
    cx.simulate_resize(size(px(1440.), px(1000.)));
    let (list_mail, plain_mail) = view.update_in(cx, |this, _, cx| {
        let mut m = this.messages.edit(0);
        m.message_id = "<post-1@lists.example.org>".into();
        m.set_list_id("users.example.org");
        m.set_list_links(vec![
            ListLink {
                kind: ListLinkKind::Help,
                uri: "mailto:users-request@example.org?subject=help".into(),
            },
            ListLink {
                kind: ListLinkKind::Post,
                uri: "mailto:users@example.org".into(),
            },
            ListLink {
                kind: ListLinkKind::Archive,
                uri: "https://lists.example.org/archive/users".into(),
            },
            ListLink {
                kind: ListLinkKind::Owner,
                uri: "mailto:owner@example.org".into(),
            },
        ]);
        drop(m);
        this.selected = Some(this.messages[0].id.clone());
        cx.notify();
        (this.messages[0].clone(), this.messages[1].clone())
    });
    frame(cx);
    assert!(
        cx.debug_bounds("reply-list").is_some(),
        "Reply to list on the toolbar"
    );
    assert!(cx.debug_bounds("reply-list-bottom").is_some());
    // The details show the list and each of its addresses.
    act(&view, Action::ToggleDetails, cx);
    frame(cx);
    assert!(cx.debug_bounds("details-list").is_some());
    assert!(cx.debug_bounds("list-reply").is_some());
    for i in 0..4 {
        let selector: &'static str = Box::leak(format!("list-link-{i}").into_boxed_str());
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }

    // The reply goes to the list alone, in the thread, as a reply.
    act(
        &view,
        Action::ReplyTo(list_mail.id.clone(), compose::REPLY_LIST),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert_eq!(this.composers.len(), 1);
        let draft = &this.composers[0].read(cx).draft;
        assert_eq!(draft.to, "users@example.org");
        assert!(draft.cc.is_empty());
        assert_eq!(draft.reply_id, "<post-1@lists.example.org>");
        assert!(draft.subject.starts_with("Re: "), "{}", draft.subject);
        assert_eq!(draft.original, list_mail.id);
        assert!(!draft.forwarding);
    });

    // Mail from no list: no button, and asking for it says why.
    view.update_in(cx, |this, _, cx| {
        this.selected = Some(plain_mail.id.clone());
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("reply-list").is_none());
    assert!(cx.debug_bounds("details-list").is_none());
    act(
        &view,
        Action::ReplyTo(plain_mail.id.clone(), compose::REPLY_LIST),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.composers.len(), 1, "nothing new opened");
        assert!(this.error);
        assert_eq!(this.status, t!("compose-no-list-to-reply-to"));
    });

    // Mail an archive keeps (Archived-At) links to its copy, list or not.
    view.update_in(cx, |this, _, cx| {
        let mut m = this.messages.edit(1);
        m.set_archived_at("https://lists.example.org/archive/users/42");
        drop(m);
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("details-list").is_some());
    assert!(cx.debug_bounds("list-archived-at").is_some());
    assert!(cx.debug_bounds("list-reply").is_none());
}

/// Without its "-- " line, a plain reply's signature is still the
/// signature: made formatted, it is marked (and swapped) as one, and a
/// template saved from it leaves it out.
#[gpui::test]
fn signatures_without_their_line_are_still_found(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let options = ComposeOptions {
        formatted: false,
        signature: "Sam\nAcme".into(),
        signature_delimiter: false,
        reply_placement: ReplyPlacement::Window,
        ..ComposeOptions::default()
    };
    act(&view, Action::SetComposeOptions(Box::new(options)), cx);
    let id = view.read_with(cx, |this, _| this.messages[2].id.clone());
    act(&view, Action::Select(id), cx);
    act(&view, Action::Reply(false), cx);
    let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
    composer.update_in(cx, |c, w, cx| c.insert_reply_text("Thanks!", w, cx));
    cx.run_until_parked();
    composer.update(cx, |c, cx| {
        let body = c.snapshot(cx).body;
        assert!(body.starts_with("Thanks!\n\nSam\nAcme\n\n"), "{body}");
        assert_eq!(c.draft.signature, "Sam\nAcme");
        let range = crate::manage::composing::written_range_signed(&body, &c.draft.signature);
        assert_eq!(body[range].trim(), "Thanks!");
    });
    composer.update_in(cx, |c, w, cx| c.set_formatted(true, w, cx));
    cx.run_until_parked();
    composer.update(cx, |c, cx| {
        let doc = &c.rich.read(cx).doc;
        let range = doc.signature_range().expect("marked as the signature");
        assert_eq!(doc.signature_text(range), "Sam\nAcme");
        assert!(!c.rich.read(cx).plain().contains("-- \n"));
    });
}

/// Autocrypt 1.1 §2.3 in the composer: worked out once the recipients
/// settle, only a suggestion. "Encrypt" offers a button (never turning
/// Encrypt on by itself) that can be put away; "discourage" warns while
/// encrypting and asks before sending; "disable" says a key is missing.
#[gpui::test]
fn autocrypt_recommends_encryption_in_the_composer(cx: &mut TestAppContext) {
    use crate::manage::openpgp::{Keyring, Peer, Recommendation, peer_preference_key, test_key};
    use pgp::ser::Serialize as _;
    let (view, cx, store) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let me = view.read_with(cx, |this, cx| {
        let account = composer.read(cx).draft.account.clone();
        this.accounts
            .iter()
            .find(|a| a.id == account)
            .unwrap()
            .email
            .clone()
    });
    let settle = |cx: &mut VisualTestContext| {
        frame(cx);
        cx.executor().advance_clock(Duration::from_millis(300));
        cx.run_until_parked();
        frame(cx);
    };
    let shown =
        |cx: &mut VisualTestContext| composer.read_with(cx, |c, _| c.autocrypt_recommendation());
    // Without a key of yours, Autocrypt has nothing to say.
    type_into(&composer, "ana@example.org", "Plans", cx);
    settle(cx);
    assert_eq!(shown(cx), None);
    assert!(cx.debug_bounds("compose-autocrypt").is_none());

    // Your key with prefer-encrypt=mutual, and Ana's header saying the same.
    let ana = test_key("Ana <ana@example.org>", "");
    let ana = pgp::composed::SignedPublicKey::from(ana)
        .to_bytes()
        .unwrap();
    let fp = crate::manage::openpgp::key_fingerprint(&ana).unwrap();
    view.update(cx, |this, _| {
        let mut ring = Keyring::clone(&this.backend.keyring());
        ring.secret.push(
            test_key(&format!("Me <{me}>"), "")
                .to_armored_string(Default::default())
                .unwrap(),
        );
        ring.set_prefers_mutual(&me, true);
        ring.add_autocrypt("ana@example.org", &ana).unwrap();
        this.backend.set_keyring(ring).unwrap();
    });
    let now = chrono::Utc::now().timestamp();
    let peer = |header_age: i64| Peer {
        last_seen: now,
        autocrypt_timestamp: now - header_age,
        mutual: true,
        fingerprint: fp.clone(),
    };
    store
        .set_preference(
            &peer_preference_key("ana@example.org"),
            &peer(0).to_preference(),
        )
        .unwrap();
    settle(cx);
    assert_eq!(shown(cx), Some(Recommendation::Encrypt));
    assert!(
        !composer.read_with(cx, |c, _| c.draft.encrypt),
        "only a suggestion"
    );
    assert!(cx.debug_bounds("compose-autocrypt-encrypt").is_some());
    // Not Now puts it away; Encrypt (shown again) turns Encrypt on.
    let at = cx
        .debug_bounds("compose-autocrypt-dismiss")
        .unwrap()
        .center();
    cx.simulate_click(at, gpui::Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("compose-autocrypt").is_none());
    // Until the recommendation changes (here: someone without a key, and
    // back again).
    type_into(&composer, "ana@example.org, cy@example.net", "Plans", cx);
    settle(cx);
    assert_eq!(shown(cx), Some(Recommendation::Disable));
    type_into(&composer, "ana@example.org", "Plans", cx);
    settle(cx);
    let at = cx
        .debug_bounds("compose-autocrypt-encrypt")
        .unwrap()
        .center();
    cx.simulate_click(at, gpui::Modifiers::none());
    frame(cx);
    assert!(composer.read_with(cx, |c, _| c.draft.encrypt));
    assert!(cx.debug_bounds("compose-autocrypt").is_none());
    assert!(doubts(&composer, cx).is_empty());

    // Ana's mail has come without Autocrypt for over 35 days: encrypting
    // is discouraged, warned about, and asked about before sending.
    store
        .set_preference(
            &peer_preference_key("ana@example.org"),
            &peer(40 * 86_400).to_preference(),
        )
        .unwrap();
    type_into(&composer, "Ana <ana@example.org>", "Plans", cx);
    settle(cx);
    assert_eq!(shown(cx), Some(Recommendation::Discourage));
    assert!(cx.debug_bounds("compose-autocrypt").is_some());
    assert_eq!(
        doubts(&composer, cx).len(),
        1,
        "{:?}",
        doubts(&composer, cx)
    );

    // Someone without a key: disabled, said while encrypting.
    type_into(&composer, "ana@example.org, cy@example.net", "Plans", cx);
    settle(cx);
    assert_eq!(shown(cx), Some(Recommendation::Disable));
    assert!(cx.debug_bounds("compose-autocrypt").is_some());
    assert!(doubts(&composer, cx).is_empty());

    // Still being written, or with S/MIME: nothing.
    type_into(&composer, "ana@example.org, <", "Plans", cx);
    settle(cx);
    assert_eq!(shown(cx), None);
    composer.update(cx, |c, cx| {
        c.draft.smime = true;
        cx.notify()
    });
    type_into(&composer, "ana@example.org", "Plans", cx);
    settle(cx);
    assert_eq!(shown(cx), None);
    assert!(cx.debug_bounds("compose-autocrypt").is_none());
}

/// Screen readers read the formatted editor's text a row at a time, as it
/// is laid out: each row a run where it is painted, each paragraph's last
/// ending with a line break.
#[gpui::test]
fn rich_text_reads_as_its_rows(cx: &mut TestAppContext) {
    use crate::manage::richtext::Pos;
    let long = "word ".repeat(80);
    let (composer, cx) = rich_composer(&format!("<p>{long}</p><p>Second</p>"), cx);
    let (runs, blocks) = composer.read_with(cx, |c, cx| {
        let r = c.rich.read(cx);
        (
            r.accessible_runs(),
            (0..r.doc.blocks.len())
                .map(|i| r.doc.block(i).text())
                .collect::<Vec<_>>(),
        )
    });
    assert_eq!(blocks.len(), 2);
    let joined: String = runs.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(joined, format!("{}\n{}", blocks[0], blocks[1]));
    // The long paragraph wraps: several runs, one under another.
    let first: Vec<_> = runs.iter().take_while(|r| !r.0.ends_with('\n')).collect();
    assert!(!first.is_empty(), "wrapped: {runs:?}");
    for pair in runs.windows(2).take(first.len()) {
        let (a, b) = (pair[0].1.unwrap(), pair[1].1.unwrap());
        assert!(b.top() >= a.bottom() - px(0.5), "{a:?} above {b:?}");
    }
    // Each run where its text is painted.
    let carets = composer.read_with(cx, |c, cx| {
        let r = c.rich.read(cx);
        (0..runs.len())
            .map(|i| r.caret_rect(r.accessible_pos(i, 0).unwrap()).unwrap())
            .collect::<Vec<_>>()
    });
    for ((text, bounds, positions), caret) in runs.iter().zip(&carets) {
        let bounds = bounds.expect("laid out");
        assert!(
            (bounds.top() - caret.top()).abs() < px(1.),
            "{text:?}: {bounds:?} at {caret:?}"
        );
        assert!((bounds.left() - caret.left()).abs() < px(1.));
        assert_eq!(positions.first().copied().unwrap_or(0.), 0.);
        assert!(positions.windows(2).all(|p| p[1] >= p[0]), "{positions:?}");
        assert!(positions.iter().all(|&p| p <= f32::from(bounds.size.width)));
    }
    // The second paragraph's start is its run's.
    let second = runs.len() - 1;
    assert_eq!(
        composer.read_with(cx, |c, cx| c.rich.read(cx).accessible_pos(second, 0)),
        Some(Pos::new(1, 0))
    );
}

/// Screen readers follow the caret and selection, and move them, type over
/// the selection and replace the text, each undone as a step; not in an
/// editor that can't be edited.
#[gpui::test]
fn rich_text_caret_and_selection_reach_screen_readers(cx: &mut TestAppContext) {
    use crate::manage::richtext::Pos;
    let (composer, cx) = rich_composer("<p>Hello world</p><p>Bye</p>", cx);
    let rich = composer.read_with(cx, |c, _| c.rich.clone());
    let texts = |cx: &mut VisualTestContext| {
        rich.read_with(cx, |r, _| {
            (0..r.doc.blocks.len())
                .map(|i| r.doc.block(i).text())
                .collect::<Vec<_>>()
        })
    };
    // The caret at the end of a paragraph is on its line break.
    rich.update_in(cx, |r, w, cx| {
        r.assistive_select(Pos::new(0, 11), Pos::new(0, 11), w, cx)
    });
    frame(cx);
    assert_eq!(
        rich.read_with(cx, |r, _| r.accessible_selection()),
        Some(((0, 11), (0, 11)))
    );
    // A selection made by the screen reader is the editor's.
    rich.update_in(cx, |r, w, cx| {
        r.assistive_select(Pos::new(1, 2), Pos::new(0, 6), w, cx)
    });
    frame(cx);
    rich.read_with(cx, |r, _| {
        assert_eq!(r.sel.anchor, Pos::new(1, 2));
        assert_eq!(r.sel.head, Pos::new(0, 6));
        assert_eq!(r.accessible_selection(), Some(((1, 2), (0, 6))));
        assert_eq!(r.accessible_pos(0, 12), Some(Pos::new(1, 0)));
    });
    // Out of range, it is held to the text.
    rich.update_in(cx, |r, w, cx| {
        r.assistive_select(Pos::new(0, 6), Pos::new(9, 99), w, cx)
    });
    rich.read_with(cx, |r, _| assert_eq!(r.sel.head, r.doc.end()));
    // Typed over the selection.
    rich.update_in(cx, |r, w, cx| {
        r.assistive_select(Pos::new(0, 6), Pos::new(0, 11), w, cx);
        r.assistive_replace("there\u{0}", false, w, cx);
    });
    frame(cx);
    assert_eq!(texts(cx), ["Hello there", "Bye"]);
    // Set whole, its lines as paragraphs.
    rich.update_in(cx, |r, w, cx| {
        r.assistive_replace("One\r\nTwo", true, w, cx)
    });
    frame(cx);
    assert_eq!(texts(cx), ["One", "Two"]);
    rich.update_in(cx, |r, w, cx| r.undo(Some(w), cx));
    assert_eq!(texts(cx), ["Hello there", "Bye"]);
    // Not where it can't be edited.
    rich.update_in(cx, |r, w, cx| {
        r.disabled = true;
        r.assistive_replace("Gone", true, w, cx);
    });
    assert_eq!(texts(cx), ["Hello there", "Bye"]);
}

/// A screen reader reading a line out of view scrolls it into view.
#[gpui::test]
fn rich_text_scrolls_the_line_read_into_view(cx: &mut TestAppContext) {
    let source: String = (0..80).map(|i| format!("<p>Line {i}</p>")).collect();
    let (composer, cx) = rich_composer(&source, cx);
    let rich = composer.read_with(cx, |c, _| c.rich.clone());
    let last = rich.read_with(cx, |r, _| r.accessible_runs().len() - 1);
    assert_eq!(rich.read_with(cx, |r, _| r.scroll.offset().y), px(0.));
    rich.update_in(cx, |r, w, cx| r.assistive_scroll(last, w, cx));
    frame(cx);
    let (offset, view, run) = rich.read_with(cx, |r, _| {
        (
            r.scroll.offset().y,
            r.scroll.bounds(),
            r.accessible_runs()[last].1.unwrap(),
        )
    });
    assert!(offset < px(0.), "scrolled");
    assert!(
        run.top() >= view.top() && run.bottom() <= view.bottom() + px(1.),
        "{run:?} in {view:?}"
    );
}

/// A picture in the text reads as its description, one character as wide
/// as it is painted.
#[gpui::test]
fn rich_text_reads_pictures_as_their_descriptions(cx: &mut TestAppContext) {
    let (composer, cx) = rich_composer(
        "<div>before <img src=\"https://e.com/x.png\" alt=\"a red car\" width=\"40\" height=\"20\"> after</div>",
        cx,
    );
    let (runs, picture) = composer.read_with(cx, |c, cx| {
        let r = c.rich.read(cx);
        (r.accessible_runs(), r.picture_rects()[0])
    });
    assert_eq!(runs.len(), 1);
    let (text, bounds, positions) = &runs[0];
    assert_eq!(text, "before a red car after");
    let bounds = bounds.unwrap();
    // "before " is seven characters; the picture the eighth.
    let at = bounds.left() + px(positions[7]);
    assert!((at - picture.left()).abs() < px(1.), "{at:?} {picture:?}");
    assert!(positions[8] - positions[7] >= 40. - 0.5, "{positions:?}");
    assert!(bounds.top() <= picture.top() && bounds.bottom() >= picture.bottom() - px(1.));
}

/// An organization's policy offers only the cloud storages it allows, or
/// none, and says so.
#[gpui::test]
fn an_organizations_policy_limits_cloud_storage(cx: &mut TestAppContext) {
    use crate::manage::composing::CloudKind;
    use crate::manage::policy::{Policy, testing};
    let only = testing::set(Policy {
        allowed_cloud_storage: Some(vec![CloudKind::Nextcloud]),
        ..Policy::default()
    });
    let (view, cx, _) = two_accounts(cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Composing), cx);
    frame(cx);
    assert!(cx.debug_bounds("cloud-policy").is_some());
    assert!(cx.debug_bounds("cloud-kind-0").is_some(), "Nextcloud");
    assert!(cx.debug_bounds("cloud-kind-1").is_none(), "nothing else");
    drop(only);
    let _none = testing::set(Policy {
        disable_cloud_storage: true,
        ..Policy::default()
    });
    frame(cx);
    assert!(cx.debug_bounds("cloud-policy").is_some());
    assert!(cx.debug_bounds("cloud-kind-0").is_none());
}

/// Dictating: words still being recognized show in the footer, settled
/// ones are typed at the caret, spaced from what's written, in plain and
/// formatted drafts alike; the end (or why it failed) stops it.
#[gpui::test]
fn dictated_words_are_typed_where_the_caret_is(cx: &mut TestAppContext) {
    use crate::manage::speech::dictation::Heard;
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(false, w, cx);
        c.body.update(cx, |s, cx| s.set_text("", w, cx));
        c.dictate_for_tests();
        c.dictated(Heard::Partial("hello th".into()), w, cx);
    });
    frame(cx);
    assert!(cx.debug_bounds("composer-dictation").is_some());
    composer.update_in(cx, |c, w, cx| {
        c.dictated(Heard::Final("Hello there.".into()), w, cx);
        c.dictated(Heard::Final("How are you?".into()), w, cx);
    });
    cx.run_until_parked();
    composer.read_with(cx, |c, cx| {
        assert_eq!(
            c.body.read(cx).value().as_ref(),
            "Hello there. How are you?"
        );
        assert!(c.dictating());
    });
    composer.update_in(cx, |c, w, cx| {
        c.dictated(
            Heard::Ended(Some("No microphone could be used.".into())),
            w,
            cx,
        );
    });
    frame(cx);
    assert!(cx.debug_bounds("composer-dictation").is_none());
    composer.read_with(cx, |c, _| {
        assert!(!c.dictating());
        assert_eq!(c.error.as_deref(), Some("No microphone could be used."));
    });

    // The formatted editor, at its caret.
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(true, w, cx);
        c.rich.update(cx, |r, cx| {
            r.set_doc(crate::manage::richtext::Doc::empty(), cx);
            r.insert_text("Dear Ana,", Some(w), cx);
        });
        c.dictate_for_tests();
        c.dictated(Heard::Final("thanks".into()), w, cx);
        c.dictated(Heard::Ended(None), w, cx);
    });
    cx.run_until_parked();
    let d = composer.update(cx, |c, cx| c.snapshot(cx));
    assert!(d.html.contains("Dear Ana, thanks"), "{}", d.html);
}

#[gpui::test]
fn tuta_messages_take_a_password_and_hold_the_end_of_the_undo_delay(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    // The first account is Tuta's.
    view.update(cx, |this, _| this.accounts[0].provider = Provider::Tuta);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    type_into(&composer, "ana@example.com", "Secret", cx);
    composer.update_in(cx, |c, w, cx| c.open_proton_options(w, cx));
    frame(cx);
    assert!(cx.debug_bounds("compose-proton").is_some());
    // A password alone: Tuta has no expiration.
    assert!(cx.debug_bounds("proton-expiry-3600").is_none());
    composer.update_in(cx, |c, w, cx| c.type_message_password("short", w, cx));
    cx.run_until_parked();
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    composer.read_with(cx, |c, _| {
        assert!(c.error.is_some(), "refused before sending");
    });
    composer.update_in(cx, |c, w, cx| c.type_message_password("long enough", w, cx));
    cx.run_until_parked();
    let saved = composer.read_with(cx, |c, _| serde_json::to_string(&c.draft).unwrap());
    assert!(!saved.contains("long enough"));
    composer.update(cx, |c, cx| c.close_proton_options(cx));
    frame(cx);
    assert!(cx.debug_bounds("compose-proton-summary").is_some());
    // Tuta holds the last of the undo delay; Picacho waits the rest.
    view.update(cx, |this, _| this.compose_options.undo_send_seconds = 30);
    let hold = view.read_with(cx, |this, cx| this.server_hold(&composer, cx));
    assert_eq!(hold, crate::sync::tuta::sending::UNDO_SECONDS);
    view.update(cx, |this, _| this.compose_options.undo_send_seconds = 5);
    let hold = view.read_with(cx, |this, cx| this.server_hold(&composer, cx));
    assert_eq!(hold, 5);
    view.update(cx, |this, _| this.compose_options.undo_send_seconds = 0);
    let hold = view.read_with(cx, |this, cx| this.server_hold(&composer, cx));
    assert_eq!(hold, 0);
    // Elsewhere, Picacho waits all of it.
    view.update(cx, |this, _| {
        this.compose_options.undo_send_seconds = 30;
        this.accounts[0].provider = Provider::Imap;
    });
    let hold = view.read_with(cx, |this, cx| this.server_hold(&composer, cx));
    assert_eq!(hold, 0);
}

#[gpui::test]
fn the_reader_offers_tutas_scheduled_and_protected_mail(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update(cx, |this, _| this.accounts[0].provider = Provider::Tuta);
    let account = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let scheduled = Mail {
        id: format!("{account}:tuta:l/e"),
        account: account.as_str().into(),
        folder: Folder::Other,
        remote_folder: "Scheduled".into(),
        ..Default::default()
    };
    let shown = view.update(cx, |this, cx| this.proton_banners(&scheduled, cx).len());
    assert_eq!(shown, 1, "Take back");
    // Elsewhere in the account: nothing to take back.
    let filed = Mail {
        id: format!("{account}:tuta:l/f"),
        remote_folder: "Work".into(),
        ..scheduled.clone()
    };
    let shown = view.update(cx, |this, cx| this.proton_banners(&filed, cx).len());
    assert_eq!(shown, 0);
    // A Tuta link to a password-protected message, in any account's mail.
    let link = "https://app.tuta.com/mail#mail/Lk3mF7------AAECAwQFBgcICQoLDA0ODw1";
    let notice = Mail {
        id: "other:1".into(),
        account: "other".into(),
        body: format!("Read it at {link}").into(),
        ..Default::default()
    };
    let shown = view.update(cx, |this, cx| this.proton_banners(&notice, cx).len());
    assert_eq!(shown, 1, "the password field and Open");
    let kept = view.read_with(cx, |this, _| {
        this.proton_ui.eo_links.borrow().get("other:1").cloned()
    });
    assert_eq!(kept, Some(Some((link.to_owned(), true))));
}

#[gpui::test]
fn replies_to_protected_mail_keep_their_files_to_their_message(cx: &mut TestAppContext) {
    use crate::display::ui::proton_settings::ProtonAction;
    let (view, cx, _) = two_accounts(cx);
    let (a, b) = (
        std::path::PathBuf::from("a.pdf"),
        std::path::PathBuf::from("b.pdf"),
    );
    view.update(cx, |this, _| {
        this.proton_ui.eo_files = vec![a.clone(), b.clone()];
        this.proton_ui.eo_files_for = "other:1".into();
    });
    view.update_in(cx, |this, w, cx| {
        this.proton_action(ProtonAction::RemoveEoFile(0), w, cx);
        // Past the end: nothing.
        this.proton_action(ProtonAction::RemoveEoFile(5), w, cx);
    });
    view.read_with(cx, |this, _| {
        assert_eq!(this.proton_ui.eo_files, vec![b.clone()])
    });
    // The reply field is several lines.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.eo_reply, "Thanks,\nAna", w, cx);
    });
    view.read_with(cx, |this, cx| {
        assert_eq!(MailApp::value(&this.eo_reply, cx), "Thanks,\nAna");
    });
}

#[gpui::test]
fn proton_messages_take_a_password_and_an_expiration(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    // The first account is Proton's.
    view.update(cx, |this, _| this.accounts[0].provider = Provider::Proton);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    type_into(&composer, "ana@example.com", "Secret", cx);
    composer.update_in(cx, |c, w, cx| c.open_proton_options(w, cx));
    frame(cx);
    assert!(cx.debug_bounds("compose-proton").is_some());
    // Too short a password isn't sent.
    composer.update_in(cx, |c, w, cx| c.type_message_password("short", w, cx));
    cx.run_until_parked();
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    composer.read_with(cx, |c, _| {
        assert!(c.error.is_some(), "refused before sending");
        assert_eq!(c.draft.message_password.get(), Some("short"));
    });
    composer.update_in(cx, |c, _, cx| c.set_expiry(86_400, cx));
    composer.read_with(cx, |c, _| assert_eq!(c.draft.expires_after, Some(86_400)));
    // The password is never written with the draft.
    let saved = composer.read_with(cx, |c, _| serde_json::to_string(&c.draft).unwrap());
    assert!(!saved.contains("short"));
    assert!(saved.contains("expires_after"));
    // Closed, the message says what it carries.
    composer.update(cx, |c, cx| c.close_proton_options(cx));
    frame(cx);
    assert!(cx.debug_bounds("compose-proton-summary").is_some());
}

/// An account's default sending address starts its new messages (answers
/// still go from the address they came to), and an account kept to plain
/// text starts them plain whatever Settings → Composing says.
#[gpui::test]
fn new_messages_start_from_the_default_sender_in_its_format(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let alias = crate::manage::model::Identity {
        id: "alias".into(),
        email: "Alias@Example.org".into(),
        name: "Alias".into(),
        ..Default::default()
    };
    view.update(cx, |this, _| {
        let id = this.current_account().unwrap().id;
        let a = this.accounts.iter_mut().find(|a| a.id == id).unwrap();
        a.identities.push(alias.clone());
        a.default_sender = "alias@example.org".into();
        a.plain_text_only = true;
        this.compose_options.formatted = true;
    });
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    view.read_with(cx, |this, cx| {
        let draft = &this.composers[0].read(cx).draft;
        assert_eq!(draft.identity, "alias");
        assert!(!draft.formatted);
    });
    // An answer to mail sent to the account's own address goes from it.
    let id = view.read_with(cx, |this, _| {
        let account = this.current_account().unwrap().id;
        this.messages
            .iter()
            .find(|m| *m.account == *account)
            .unwrap()
            .id
            .clone()
    });
    act(&view, Action::Select(id), cx);
    act(&view, Action::Reply(false), cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(this.composers.last().unwrap().read(cx).draft.identity, "");
    });
    // Without either, as before.
    view.update(cx, |this, _| {
        let id = this.current_account().unwrap().id;
        let a = this.accounts.iter_mut().find(|a| a.id == id).unwrap();
        a.default_sender.clear();
        a.plain_text_only = false;
    });
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    view.read_with(cx, |this, cx| {
        let draft = &this.composers.last().unwrap().read(cx).draft;
        assert_eq!(draft.identity, "");
        assert!(draft.formatted);
    });
}

#[test]
fn the_default_sender_is_one_of_the_sending_addresses() {
    let mut a = Account::new(Provider::Tuta);
    a.email = "ann@tuta.com".into();
    a.default_sender = "work@tuta.io".into();
    assert!(compose::default_identity(&a).is_none(), "not one of them");
    a.identities.push(crate::manage::model::Identity {
        id: "w".into(),
        email: "Work@tuta.io ".into(),
        ..Default::default()
    });
    assert_eq!(
        compose::default_identity(&a).map(|i| i.id.as_str()),
        Some("w")
    );
    a.default_sender.clear();
    assert!(compose::default_identity(&a).is_none());
}
