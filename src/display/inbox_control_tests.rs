//! Inbox control in the window: VIPs marked and gathered in their view,
//! the Screener holding first-time senders with its decisions (approve,
//! block, route to a category), what's announced, Settings → Inbox Control,
//! and putting together a rule of several conditions and actions.
use super::inbox_control::{ControlAction, Lens};
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::categories::Category;
use crate::manage::organize::{RuleAction, RuleField, RuleOp};
use std::prelude::v1::test;

/// A store whose one account's inbox is the sample inbox.
fn inbox() -> (Arc<Store>, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let mut mails = demo_mail();
    for m in &mut mails {
        m.account = a.id.clone();
        m.id = format!("{}:{}", a.id, m.id);
    }
    store.save_messages(&mails).unwrap();
    (store, a.id)
}

fn listed(this: &MailApp) -> Vec<String> {
    this.visible
        .iter()
        .map(|&i| this.messages[i].sender.clone())
        .collect()
}

fn id_of(this: &MailApp, sender: &str) -> String {
    this.messages
        .iter()
        .find(|m| m.sender == sender)
        .unwrap()
        .id
        .clone()
}

fn type_in(
    view: &Entity<MailApp>,
    field: fn(&MailApp) -> &Entity<InputState>,
    text: &str,
    cx: &mut VisualTestContext,
) {
    view.update_in(cx, |this, w, cx| {
        let state = field(this).clone();
        MailApp::set(&state, text.to_owned(), w, cx);
    });
}

#[gpui::test]
fn vips_are_marked_gathered_and_announced(cx: &mut TestAppContext) {
    let (store, id) = inbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(
        &view,
        Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
        cx,
    );
    let alex = view.read_with(cx, |this, _| id_of(this, "Alex Morgan"));
    let linear = view.read_with(cx, |this, _| id_of(this, "Linear"));
    act(
        &view,
        Action::Control(ControlAction::ToggleVip(alex.clone())),
        cx,
    );
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.control.is_vip("alex@studio.design"));
        assert!(listed(this).len() > 1);
    });
    let mark: &'static str = Box::leak(format!("vip-mark-{alex}").into_boxed_str());
    assert!(cx.debug_bounds(mark).is_some(), "the crown beside a VIP");
    assert!(cx.debug_bounds("sidebar-vips").is_some());
    // Saved for the background and the next launch.
    assert!(crate::manage::inbox_control::InboxControl::load(&store).is_vip("alex@studio.design"));
    // The VIPs view: only their mail, the tabs and the way back above it.
    act(&view, Action::Control(ControlAction::Lens(Lens::Vips)), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.lens, Lens::Vips);
        assert!(
            listed(this).iter().all(|s| s == "Alex Morgan"),
            "{:?}",
            listed(this)
        );
    });
    assert!(cx.debug_bounds("vips-bar").is_some());
    // Only VIPs announced: Alex is, Linear isn't.
    view.update(cx, |this, _| {
        this.control.notifications.mode = crate::manage::inbox_control::NotifyMode::VipsOnly;
        let a = this.messages.iter().find(|m| m.id == alex).unwrap().clone();
        let l = this
            .messages
            .iter()
            .find(|m| m.id == linear)
            .unwrap()
            .clone();
        assert!(this.announces(&a));
        assert!(!this.announces(&l));
        // Paused: nobody, VIPs included.
        this.control.notifications.quiet.paused_until = chrono::Utc::now().timestamp() + 600;
        assert!(!this.announces(&a));
    });
    act(&view, Action::Control(ControlAction::Lens(Lens::Inbox)), cx);
    view.read_with(cx, |this, _| assert!(listed(this).len() > 1));
    // Another mailbox leaves the lens.
    act(&view, Action::Control(ControlAction::Lens(Lens::Vips)), cx);
    act(
        &view,
        Action::OpenMailbox(id.clone(), Folder::Sent.into()),
        cx,
    );
    view.read_with(cx, |this, _| assert_eq!(this.lens, Lens::Inbox));
}

#[gpui::test]
fn the_screener_holds_first_time_senders_until_decided(cx: &mut TestAppContext) {
    let (store, id) = inbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(
        &view,
        Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
        cx,
    );
    let everyone = view.read_with(cx, |this, _| listed(this).len());
    act(&view, Action::Control(ControlAction::ToggleScreener), cx);
    // The sample mail is older than the Screener: as if it had all just
    // arrived.
    view.update(cx, |this, cx| {
        this.control.screener.since = 0;
        this.filter(cx);
    });
    cx.run_until_parked();
    frame(cx);
    let known = view.read_with(cx, |this, _| {
        assert!(this.sorting.known_ready());
        // Only Sophie, written to before, is known: everyone else waits
        // in the Screener.
        assert_eq!(listed(this), ["Sophie Chen"]);
        assert_eq!(this.screened_waiting, everyone - 1);
        listed(this).len()
    });
    assert!(cx.debug_bounds("screener-waiting").is_some());
    assert!(cx.debug_bounds("sidebar-screener").is_some());
    act(
        &view,
        Action::Control(ControlAction::Lens(Lens::Screener)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("screener-approve").is_some());
    let (alex, linear, figma) = view.read_with(cx, |this, _| {
        assert_eq!(listed(this).len(), everyone - known);
        assert!(!listed(this).contains(&"Sophie Chen".to_owned()));
        (
            id_of(this, "Alex Morgan"),
            id_of(this, "Linear"),
            id_of(this, "Figma"),
        )
    });
    // Waiting mail isn't announced.
    view.read_with(cx, |this, _| {
        let m = this.messages.iter().find(|m| m.id == alex).unwrap();
        assert!(this.screened(m) && !this.announces(m));
    });
    // Approve: their mail joins the inbox.
    act(
        &view,
        Action::Control(ControlAction::Approve(vec![alex.clone()])),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(!listed(this).contains(&"Alex Morgan".to_owned()));
        assert!(this.control.approved("alex@studio.design"));
    });
    // Route to a category: approved and sorted there from now on.
    act(
        &view,
        Action::Control(ControlAction::Route(
            vec![linear.clone()],
            Category::Updates,
        )),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(!listed(this).contains(&"Linear".to_owned()));
        assert_eq!(
            this.sorting.prefs().sender_choice("updates@linear.app"),
            Some(Category::Updates)
        );
    });
    // Block: their mail goes to Trash.
    act(
        &view,
        Action::Control(ControlAction::Block(vec![figma.clone()])),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.org.is_blocked("news@figma.com")));
    // Back in the inbox: the approved sender's mail is there.
    act(&view, Action::Control(ControlAction::Lens(Lens::Inbox)), cx);
    view.read_with(cx, |this, _| {
        assert!(listed(this).contains(&"Alex Morgan".to_owned()))
    });
    // Turned off, nothing is held back.
    act(&view, Action::Control(ControlAction::ToggleScreener), cx);
    view.read_with(cx, |this, _| assert_eq!(this.screened_waiting, 0));
}

#[gpui::test]
fn settings_show_vips_screener_and_quiet_hours(cx: &mut TestAppContext) {
    let (store, _) = inbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(1000.)));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::InboxControl), cx);
    frame(cx);
    for s in [
        "add-vip",
        "screener-on",
        "notify-mode-0",
        "quiet-on",
        "quiet-pause-hour",
    ] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    type_in(&view, |this| &this.control_ui.vip, "Boss@Work.example", cx);
    act(&view, Action::Control(ControlAction::AddVip), cx);
    act(&view, Action::Control(ControlAction::ToggleQuiet), cx);
    type_in(&view, |this| &this.control_ui.quiet_start, "12:00", cx);
    type_in(&view, |this| &this.control_ui.quiet_end, "1pm", cx);
    act(
        &view,
        Action::Control(ControlAction::NewDays(
            crate::manage::inbox_control::WEEKDAYS,
        )),
        cx,
    );
    act(&view, Action::Control(ControlAction::AddWindow), cx);
    act(&view, Action::Control(ControlAction::ToggleDay(1, 0)), cx);
    frame(cx);
    assert!(cx.debug_bounds("vip-row-0").is_some());
    assert!(cx.debug_bounds("quiet-row-1").is_some());
    view.read_with(cx, |this, _| {
        assert_eq!(this.control.vips, ["boss@work.example"]);
        let q = &this.control.notifications.quiet;
        assert!(q.enabled);
        assert_eq!((q.windows[1].start, q.windows[1].end), (12 * 60, 13 * 60));
        assert_eq!(
            q.windows[1].days,
            crate::manage::inbox_control::WEEKDAYS & !1,
            "Monday turned off"
        );
    });
    // A time that isn't one is refused.
    type_in(&view, |this| &this.control_ui.quiet_start, "lunch", cx);
    act(&view, Action::Control(ControlAction::AddWindow), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.control.notifications.quiet.windows.len(), 2)
    });
    act(&view, Action::Control(ControlAction::Pause(60)), cx);
    frame(cx);
    assert!(cx.debug_bounds("quiet-resume").is_some());
    let saved = crate::manage::inbox_control::InboxControl::load(&store);
    assert!(
        saved
            .notifications
            .quiet
            .paused(chrono::Utc::now().timestamp())
    );
}

#[gpui::test]
fn a_rule_of_several_conditions_and_actions_is_put_together(cx: &mut TestAppContext) {
    let (store, _) = inbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(1200.)));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Organizing), cx);
    use organize::OrgAction as O;
    // From ends with @shop.example…
    act(&view, Action::Organize(O::RuleField(RuleField::From)), cx);
    act(&view, Action::Organize(O::RuleOp(RuleOp::EndsWith)), cx);
    type_in(&view, |this| &this.org_ui.rule_text, "@shop.example", cx);
    act(&view, Action::Organize(O::AddCondition), cx);
    // …and has attachments…
    act(
        &view,
        Action::Organize(O::RuleField(RuleField::Attachment)),
        cx,
    );
    act(&view, Action::Organize(O::AddCondition), cx);
    // …a pattern that doesn't compile is refused.
    act(
        &view,
        Action::Organize(O::RuleField(RuleField::Subject)),
        cx,
    );
    act(&view, Action::Organize(O::RuleOp(RuleOp::Regex)), cx);
    type_in(&view, |this| &this.org_ui.rule_text, "(", cx);
    act(&view, Action::Organize(O::AddCondition), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.org_ui.draft.conditions.len(), 2)
    });
    type_in(&view, |this| &this.org_ui.rule_text, "", cx);
    // Label, mark read, archive.
    act(
        &view,
        Action::Organize(O::RuleKind(organize::RuleKind::Label)),
        cx,
    );
    type_in(&view, |this| &this.org_ui.rule_name, "Receipts", cx);
    act(&view, Action::Organize(O::AddAction), cx);
    act(
        &view,
        Action::Organize(O::RuleKind(organize::RuleKind::MarkRead)),
        cx,
    );
    act(&view, Action::Organize(O::AddAction), cx);
    act(
        &view,
        Action::Organize(O::RuleKind(organize::RuleKind::Archive)),
        cx,
    );
    act(&view, Action::Organize(O::AddAction), cx);
    // A second move is refused.
    act(
        &view,
        Action::Organize(O::RuleKind(organize::RuleKind::Trash)),
        cx,
    );
    act(&view, Action::Organize(O::AddAction), cx);
    frame(cx);
    assert!(cx.debug_bounds("rule-condition-1").is_some());
    assert!(cx.debug_bounds("rule-action-2").is_some());
    assert!(
        cx.debug_bounds("rule-any-0").is_some(),
        "all or any, with two conditions"
    );
    act(&view, Action::Organize(O::SaveRule), cx);
    view.read_with(cx, |this, _| {
        let rule = &this.org.rules[0];
        assert_eq!(rule.conditions.len(), 2);
        assert_eq!(
            rule.actions,
            [
                RuleAction::Label("Receipts".into()),
                RuleAction::MarkRead,
                RuleAction::Archive
            ]
        );
        assert!(rule.enabled);
        assert!(
            this.org_ui.draft.conditions.is_empty(),
            "the form is cleared"
        );
    });
    // Edited: any condition is enough now.
    act(&view, Action::Organize(O::EditRule(0)), cx);
    act(&view, Action::Organize(O::RuleAny(true)), cx);
    act(&view, Action::Organize(O::RemoveAction(1)), cx);
    act(&view, Action::Organize(O::SaveRule), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.org.rules.len(), 1);
        assert!(this.org.rules[0].any);
        assert_eq!(this.org.rules[0].actions.len(), 2);
    });
    let saved = crate::manage::organize::Organizing::load(&store);
    assert_eq!(
        saved.rules,
        view.read_with(cx, |this, _| this.org.rules.clone())
    );
}

#[gpui::test]
fn rules_forward_run_commands_and_apply_after_sending(cx: &mut TestAppContext) {
    use crate::manage::organize::RuleWhen;
    use crate::manage::rule_effects::commands;
    let (store, _) = inbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(1200.)));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Organizing), cx);
    use organize::OrgAction as O;
    // After sending: replying with a template isn't offered there.
    act(&view, Action::Organize(O::RuleWhen(RuleWhen::Sent)), cx);
    act(
        &view,
        Action::Organize(O::RuleKind(organize::RuleKind::AutoReply)),
        cx,
    );
    act(&view, Action::Organize(O::AddAction), cx);
    view.read_with(cx, |this, _| assert!(this.org_ui.draft.actions.is_empty()));
    act(&view, Action::Organize(O::RuleField(RuleField::To)), cx);
    type_in(&view, |this| &this.org_ui.rule_text, "client.example", cx);
    act(&view, Action::Organize(O::AddCondition), cx);
    // Addresses that aren't are refused; good ones are kept as checked.
    act(
        &view,
        Action::Organize(O::RuleKind(organize::RuleKind::Forward)),
        cx,
    );
    type_in(&view, |this| &this.org_ui.rule_to, "not an address", cx);
    act(&view, Action::Organize(O::AddAction), cx);
    view.read_with(cx, |this, _| assert!(this.org_ui.draft.actions.is_empty()));
    type_in(
        &view,
        |this| &this.org_ui.rule_to,
        "CRM <crm@example.org>, crm@example.org",
        cx,
    );
    act(&view, Action::Organize(O::AddAction), cx);
    act(
        &view,
        Action::Organize(O::RuleKind(organize::RuleKind::CopyTo)),
        cx,
    );
    type_in(&view, |this| &this.org_ui.rule_name, "Clients", cx);
    act(&view, Action::Organize(O::AddAction), cx);
    if commands::AVAILABLE {
        act(
            &view,
            Action::Organize(O::RuleKind(organize::RuleKind::RunCommand)),
            cx,
        );
        type_in(
            &view,
            |this| &this.org_ui.rule_command,
            "notify-send 'Sent to a client'",
            cx,
        );
    }
    frame(cx);
    act(&view, Action::Organize(O::SaveRule), cx);
    let rule = view.read_with(cx, |this, _| this.org.rules[0].clone());
    assert_eq!(rule.when, RuleWhen::Sent);
    assert_eq!(
        rule.actions[0],
        RuleAction::Forward("crm@example.org".into())
    );
    assert_eq!(rule.actions[1], RuleAction::CopyTo("Clients".into()));
    if commands::AVAILABLE {
        assert_eq!(
            rule.actions[2],
            RuleAction::RunCommand("notify-send 'Sent to a client'".into())
        );
        // Put together here: allowed here.
        assert!(commands::approved(&store, "notify-send 'Sent to a client'"));
        // A rule from another computer asks first.
        view.update(cx, |this, _| {
            this.org.rules.push(crate::manage::organize::Rule {
                actions: vec![RuleAction::RunCommand("rm -rf ~/elsewhere".into())],
                ..rule.clone()
            })
        });
        frame(cx);
        assert!(cx.debug_bounds("allow-commands-1").is_some());
        assert!(cx.debug_bounds("allow-commands-0").is_none());
        act(&view, Action::Organize(O::AllowCommands(1)), cx);
        assert!(commands::approved(&store, "rm -rf ~/elsewhere"));
        // Removed, it's forgotten.
        act(&view, Action::Organize(O::RemoveRule(1)), cx);
        assert!(!commands::approved(&store, "rm -rf ~/elsewhere"));
    }
    let saved = crate::manage::organize::Organizing::load(&store);
    assert_eq!(saved.rules[0], rule);
}

#[gpui::test]
fn watched_conversations_are_marked_and_always_announced(cx: &mut TestAppContext) {
    use super::organize::OrgAction;
    let (store, id) = inbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(
        &view,
        Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
        cx,
    );
    let linear = view.read_with(cx, |this, _| id_of(this, "Linear"));
    // Only VIPs announced, and a rule silencing Linear: kept quiet.
    view.update(cx, |this, _| {
        this.control.notifications.mode = crate::manage::inbox_control::NotifyMode::VipsOnly;
        this.org.rules.push(crate::manage::organize::Rule::simple(
            RuleField::From,
            "linear",
            RuleAction::Silence,
        ));
        let m = this.messages.iter().find(|m| m.id == linear).unwrap();
        assert!(!this.announces(m));
        let entries = this.org_entries(m);
        assert!(entries.iter().any(|e| matches!(
            e,
            Entry::Item { action: Action::Organize(OrgAction::ToggleWatch(x)), .. } if *x == linear
        )));
    });
    act(
        &view,
        Action::Organize(OrgAction::ToggleWatch(linear.clone())),
        cx,
    );
    frame(cx);
    view.read_with(cx, |this, _| {
        let m = this.messages.iter().find(|m| m.id == linear).unwrap();
        assert!(this.org.is_watched(m));
        assert!(this.announces(m), "watching overrides the mode and rules");
    });
    let mark: &'static str = Box::leak(format!("watch-mark-{linear}").into_boxed_str());
    assert!(
        cx.debug_bounds(mark).is_some(),
        "the bell beside a watched row"
    );
    // Saved for the background and the next launch.
    let saved = crate::manage::organize::Organizing::load(&store);
    assert_eq!(saved.watched.len(), 1);
    // Paused by hand: not even watched conversations.
    view.update(cx, |this, _| {
        this.control.notifications.quiet.paused_until = chrono::Utc::now().timestamp() + 600;
        let m = this.messages.iter().find(|m| m.id == linear).unwrap();
        assert!(!this.announces(m));
        this.control.notifications.quiet.paused_until = 0;
    });
    // Muting stops watching.
    act(
        &view,
        Action::Organize(OrgAction::ToggleMute(linear.clone())),
        cx,
    );
    frame(cx);
    view.read_with(cx, |this, _| {
        let m = this.messages.iter().find(|m| m.id == linear).unwrap();
        assert!(this.org.is_muted(m) && !this.org.is_watched(m));
        assert!(!this.announces(m));
    });
    assert!(cx.debug_bounds(mark).is_none());
    // And watching again unmutes.
    act(
        &view,
        Action::Organize(OrgAction::ToggleWatch(linear.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        let m = this.messages.iter().find(|m| m.id == linear).unwrap();
        assert!(this.org.is_watched(m) && !this.org.is_muted(m));
    });
}

/// Delivery on, once a day two minutes from now (so the last was almost a
/// day ago), and delivered by hand at `delivered_at`: what came since waits.
fn deliver_daily(this: &mut MailApp, delivered_at: i64) {
    let local = chrono::Local::now();
    let minute = chrono::Timelike::hour(&local) * 60 + chrono::Timelike::minute(&local);
    let d = &mut this.control.delivery;
    d.set_enabled(true, 0);
    d.times = vec![((minute + 2) % (24 * 60)) as u16];
    d.days = crate::manage::inbox_control::EVERY_DAY;
    d.delivered_at = delivered_at;
}

#[gpui::test]
fn scheduled_delivery_holds_new_mail_until_it_is_delivered(cx: &mut TestAppContext) {
    let (store, id) = inbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(
        &view,
        Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
        cx,
    );
    let everyone = view.read_with(cx, |this, _| listed(this).len());
    // In front: what's delivered is seen, not announced.
    view.update(cx, |this, _| this.active = true);
    let now = chrono::Utc::now().timestamp();
    // The sample mail is an hour apart: what came in the last two and a
    // half hours waits.
    let since = now - 9000;
    view.update(cx, |this, cx| {
        deliver_daily(this, since);
        this.control.save(&this.backend.store);
        assert!(this.delivery_tick(cx), "delivery turned on");
        assert!(!this.delivery_tick(cx), "nothing more till its time");
    });
    // The counts' refresh it asked for, after any already running.
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    frame(cx);
    let held: Vec<(String, String)> = view.read_with(cx, |this, _| {
        let held: Vec<&Mail> = this
            .messages
            .iter()
            .filter(|m| m.folder == Folder::Inbox && m.date > since)
            .collect();
        assert!(!held.is_empty());
        assert_eq!(this.held_waiting, held.len());
        assert_eq!(listed(this).len(), everyone - held.len());
        for m in &held {
            assert!(this.held(m), "{}", m.sender);
            assert!(!this.announces(m), "held mail isn't announced");
            assert!(!this.visible.iter().any(|&i| this.messages[i].id == m.id));
        }
        // Nor counted as unread.
        let unread = this
            .messages
            .iter()
            .filter(|m| m.unread && !this.held(m))
            .count();
        assert_eq!(this.mailbox_unread(), unread);
        held.iter()
            .map(|m| (m.id.clone(), m.from.clone()))
            .collect()
    });
    assert!(cx.debug_bounds("delivery-waiting").is_some());
    assert!(cx.debug_bounds("deliver-now").is_some());
    // A VIP's mail comes straight through.
    let (vip_id, vip_from) = held[0].clone();
    let from_vip = held.iter().filter(|(_, f)| *f == vip_from).count();
    act(
        &view,
        Action::Control(ControlAction::ToggleVip(vip_id.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.held_waiting, held.len() - from_vip);
        assert!(this.visible.iter().any(|&i| this.messages[i].id == vip_id));
    });
    // Mail arriving now waits, and is noted to be announced when delivered.
    let fresh = Mail {
        id: format!("{id}:fresh"),
        account: id.clone(),
        from: "deals@shop.example".into(),
        sender: "Shop".into(),
        folder: Folder::Inbox,
        unread: true,
        date: chrono::Utc::now().timestamp(),
        ..Mail::default()
    };
    view.update(cx, |this, cx| {
        assert!(this.held(&fresh));
        this.hold_arrivals(std::slice::from_ref(&fresh), cx);
    });
    cx.run_until_parked();
    let record = store
        .preference(crate::manage::delivery::HELD_PREFERENCE)
        .unwrap_or_default();
    assert!(record.contains(&fresh.id), "{record}");
    // Marking the inbox read leaves what waits unread: it wasn't seen.
    view.update_in(cx, |this, w, cx| {
        let waiting: Vec<String> = this
            .messages
            .iter()
            .filter(|m| m.unread && this.held(m))
            .map(|m| m.id.clone())
            .collect();
        assert!(!waiting.is_empty(), "some held mail is unread");
        this.handle(Action::MarkAllRead(id.clone(), Folder::Inbox.into()), w, cx);
        for m in this.messages.iter().filter(|m| m.folder == Folder::Inbox) {
            assert_eq!(m.unread, waiting.contains(&m.id), "{}", m.sender);
        }
    });
    cx.run_until_parked();
    // Deliver now: everything surfaces.
    act(&view, Action::Control(ControlAction::DeliverNow), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.held_waiting, 0);
        assert_eq!(listed(this).len(), everyone);
        assert!(!this.held(&fresh));
    });
    assert!(cx.debug_bounds("delivery-waiting").is_none());
    let saved = crate::manage::inbox_control::InboxControl::load(&store);
    assert!(saved.delivery.delivered_at >= now);
    // The delivered mail was taken from the record (seen, in front).
    assert!(
        store
            .preference(crate::manage::delivery::HELD_PREFERENCE)
            .is_none()
    );
    // Searching finds held mail: it was asked for.
    view.update(cx, |this, cx| {
        deliver_daily(this, since);
        this.control.save(&this.backend.store);
        this.delivery_tick(cx);
        this.keep_lens(true);
        assert!(this.held_waiting > 0);
    });
    // Off: nothing waits.
    act(&view, Action::Control(ControlAction::ToggleDelivery), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.held_waiting, 0);
        assert_eq!(listed(this).len(), everyone);
    });
}

#[gpui::test]
fn settings_schedule_deliveries(cx: &mut TestAppContext) {
    let (store, _) = inbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(1400.)));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::InboxControl), cx);
    frame(cx);
    assert!(cx.debug_bounds("delivery-on").is_some());
    assert!(cx.debug_bounds("add-delivery-time").is_none(), "off");
    act(&view, Action::Control(ControlAction::ToggleDelivery), cx);
    frame(cx);
    for s in [
        "add-delivery-time",
        "delivery-time-540",
        "delivery-time-780",
        "delivery-time-1020",
        "delivery-days-row",
        "delivery-day-0",
        "delivery-vips",
        "settings-deliver-now",
    ] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    let started = view.read_with(cx, |this, _| {
        let d = &this.control.delivery;
        assert!(d.enabled && d.active());
        assert_eq!(d.times, [9 * 60, 13 * 60, 17 * 60]);
        assert!(d.since > 0, "only what arrives from now waits");
        d.since
    });
    // Times are added (as typed any way a time is) and taken away.
    type_in(&view, |this| &this.control_ui.delivery_time, "11:30am", cx);
    act(&view, Action::Control(ControlAction::AddDeliveryTime), cx);
    type_in(&view, |this| &this.control_ui.delivery_time, "13:00", cx);
    act(&view, Action::Control(ControlAction::AddDeliveryTime), cx);
    type_in(&view, |this| &this.control_ui.delivery_time, "teatime", cx);
    act(&view, Action::Control(ControlAction::AddDeliveryTime), cx);
    act(
        &view,
        Action::Control(ControlAction::RemoveDeliveryTime(9 * 60)),
        cx,
    );
    // Days: weekdays, then Friday off.
    act(
        &view,
        Action::Control(ControlAction::DeliveryDays(
            crate::manage::inbox_control::WEEKDAYS,
        )),
        cx,
    );
    act(
        &view,
        Action::Control(ControlAction::ToggleDeliveryDay(4)),
        cx,
    );
    act(
        &view,
        Action::Control(ControlAction::ToggleDeliveryVips),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("delivery-time-690").is_some());
    assert!(cx.debug_bounds("delivery-time-540").is_none());
    view.read_with(cx, |this, cx| {
        let d = &this.control.delivery;
        assert_eq!(d.times, [11 * 60 + 30, 13 * 60, 17 * 60], "each once");
        assert_eq!(d.days, crate::manage::inbox_control::WEEKDAYS & !(1 << 4));
        assert!(!d.vips_immediate);
        assert_eq!(
            MailApp::value(&this.control_ui.delivery_time, cx),
            "teatime",
            "what isn't a time stays to be put right"
        );
    });
    // Saved for the background and the next launch; turning it off and on
    // again holds from then.
    let saved = crate::manage::inbox_control::InboxControl::load(&store);
    assert_eq!(saved.delivery.times, [11 * 60 + 30, 13 * 60, 17 * 60]);
    act(&view, Action::Control(ControlAction::ToggleDelivery), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.control.delivery.enabled);
        assert_eq!(this.control.delivery.since, started);
    });
}

#[gpui::test]
fn waiting_mail_is_left_out_of_all_mail_and_starred_too(cx: &mut TestAppContext) {
    let (store, id) = inbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    view.update(cx, |this, _| this.active = true);
    let since = chrono::Utc::now().timestamp() - 9000;
    // Star everything, so Starred lists the waiting mail too.
    let starred: Vec<Mail> = store
        .messages(&id, Folder::Inbox, 100)
        .unwrap()
        .into_iter()
        .map(|m| Mail { starred: true, ..m })
        .collect();
    store.save_messages(&starred).unwrap();
    for folder in [Folder::All, Folder::Starred] {
        act(&view, Action::OpenMailbox(id.clone(), folder.into()), cx);
        let everyone = view.read_with(cx, |this, _| listed(this).len());
        view.update(cx, |this, cx| {
            deliver_daily(this, since);
            this.control.save(&this.backend.store);
            this.delivery_tick(cx);
        });
        cx.run_until_parked();
        frame(cx);
        view.read_with(cx, |this, _| {
            let waiting = this
                .messages
                .iter()
                .filter(|m| m.folder == Folder::Inbox && m.date > since)
                .count();
            assert!(waiting > 0);
            assert_eq!(this.held_waiting, waiting, "{folder:?}");
            assert_eq!(listed(this).len(), everyone - waiting, "{folder:?}");
            assert!(this.visible.iter().all(|&i| !this.held(&this.messages[i])));
            assert!(this.hides_held(false) && !this.hides_held(true));
        });
        assert!(cx.debug_bounds("delivery-waiting").is_some(), "{folder:?}");
        // A search typed finds it.
        view.update(cx, |this, _| {
            this.visible = (0..this.messages.len()).collect();
            this.keep_lens(true);
            assert_eq!(this.held_waiting, 0);
        });
        act(&view, Action::Control(ControlAction::DeliverNow), cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.held_waiting, 0);
            assert_eq!(listed(this).len(), everyone, "{folder:?}");
        });
    }
}
