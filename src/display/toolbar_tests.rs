//! Toolbars laid out in Settings → Appearance → Toolbars, drawn as laid
//! out above the open message and below it on a phone, and notification
//! sounds chosen in Settings, for every account and each's own.
use super::inbox_control::ControlAction;
use super::tests::{act, frame, two_accounts};
use super::toolbar::ToolbarAction;
use super::*;
use crate::manage::sounds::{Builtin, Sound};
use crate::manage::toolbar::{Bar, Labels, Tool, Toolbars};
use std::prelude::v1::test;

fn tool(action: ToolbarAction) -> Action {
    Action::Toolbar(action)
}

#[gpui::test]
fn the_reader_toolbar_is_drawn_as_laid_out_and_kept(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    cx.simulate_resize(size(px(1440.), px(1000.)));
    view.update_in(cx, |this, _, cx| {
        this.selected = Some(this.messages[0].id.clone());
        cx.notify();
    });
    frame(cx);
    // Picacho's own layout, as before toolbars could be laid out.
    for s in ["reply", "reply-all", "forward", "print", "archive", "trash"] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    assert!(cx.debug_bounds("star").is_none());
    assert!(cx.debug_bounds("reader-more").is_none());

    // Print off, Star and More on, Star moved to the front.
    let print = view.read_with(cx, |this, _| {
        this.toolbars
            .tools(Bar::Reader)
            .iter()
            .position(|t| *t == Tool::Print)
            .unwrap()
    });
    act(&view, tool(ToolbarAction::Remove(Bar::Reader, print)), cx);
    act(&view, tool(ToolbarAction::Add(Bar::Reader, Tool::Star)), cx);
    act(&view, tool(ToolbarAction::Add(Bar::Reader, Tool::More)), cx);
    let star = view.read_with(cx, |this, _| this.toolbars.tools(Bar::Reader).len() - 2);
    for i in (1..=star).rev() {
        act(&view, tool(ToolbarAction::Shift(Bar::Reader, i, -1)), cx);
    }
    frame(cx);
    assert!(cx.debug_bounds("print").is_none());
    let star = cx.debug_bounds("star").expect("Star is on the toolbar");
    let reply = cx.debug_bounds("reply").unwrap();
    assert!(star.left() < reply.left(), "Star comes first");
    // More opens the message's whole menu.
    let more = cx.debug_bounds("reader-more").expect("More");
    cx.simulate_click(more.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(this.menu.is_some()));

    // Kept, and read back as it was.
    let saved = Toolbars::load(&store);
    assert_eq!(saved.tools(Bar::Reader)[0], Tool::Star);
    assert!(!saved.tools(Bar::Reader).contains(&Tool::Print));

    // Back to the default: following it again.
    act(&view, tool(ToolbarAction::Reset(Bar::Reader)), cx);
    frame(cx);
    assert!(cx.debug_bounds("print").is_some());
    assert!(cx.debug_bounds("star").is_none());
    assert_eq!(Toolbars::load(&store).reader, None);
}

#[gpui::test]
fn names_beside_icons_follow_the_labels_setting(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.simulate_resize(size(px(1440.), px(1000.)));
    view.update_in(cx, |this, _, cx| {
        this.selected = Some(this.messages[0].id.clone());
        cx.notify();
    });
    frame(cx);
    let width = |cx: &mut VisualTestContext, s: &'static str| {
        frame(cx);
        cx.debug_bounds(s).unwrap().size.width
    };
    // Automatic: Reply is named, Archive is an icon.
    let reply_named = width(cx, "reply");
    let archive_icon = width(cx, "archive");
    act(&view, tool(ToolbarAction::SetLabels(Labels::IconsOnly)), cx);
    assert!(width(cx, "reply") < reply_named);
    act(
        &view,
        tool(ToolbarAction::SetLabels(Labels::IconsAndText)),
        cx,
    );
    assert!(width(cx, "archive") > archive_icon);
}

#[gpui::test]
fn settings_lay_out_the_toolbar(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.simulate_resize(size(px(1440.), px(1000.)));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Appearance), cx);
    frame(cx);
    assert!(cx.debug_bounds("toolbar-preview-reader").is_some());
    assert!(cx.debug_bounds("toolbar-reader-0").is_some());
    assert!(cx.debug_bounds("toolbar-reader-add").is_some());
    assert!(cx.debug_bounds("toolbar-labels-0").is_some());
    // Laid out as the default: nothing to reset.
    assert!(cx.debug_bounds("toolbar-reader-reset").is_none());
    // Reply moved after Reply all (its row's Move later).
    assert!(cx.debug_bounds("toolbar-reader-0-later").is_some());
    act(&view, tool(ToolbarAction::Shift(Bar::Reader, 0, 1)), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.toolbars.tools(Bar::Reader)[..2],
            [Tool::ReplyAll, Tool::Reply]
        );
    });
    assert!(cx.debug_bounds("toolbar-reader-reset").is_some());
    // Add lists what isn't on it yet.
    act(&view, tool(ToolbarAction::AddMenu(Bar::Reader)), cx);
    view.read_with(cx, |this, _| {
        let menu = this.menu.as_ref().expect("the menu of buttons to add");
        let labels: Vec<&str> = menu
            .entries
            .iter()
            .filter_map(|e| match e {
                Entry::Item { label, .. } => Some(label.as_ref()),
                Entry::Separator => None,
            })
            .collect();
        assert!(labels.contains(&Tool::Star.label()));
        assert!(!labels.contains(&Tool::Reply.label()));
    });
}

#[gpui::test]
fn a_phones_bar_is_drawn_as_laid_out(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update(cx, |this, _| this.mobile.on = true);
    cx.simulate_resize(size(px(390.), px(844.)));
    view.update_in(cx, |this, _, cx| {
        this.selected = Some(this.messages[0].id.clone());
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("mobile-reader-archive").is_some());
    assert!(cx.debug_bounds("mobile-reader-star").is_none());
    // Archive off, Star on.
    act(&view, tool(ToolbarAction::Remove(Bar::MobileReader, 0)), cx);
    act(
        &view,
        tool(ToolbarAction::Add(Bar::MobileReader, Tool::Star)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("mobile-reader-archive").is_none());
    assert!(cx.debug_bounds("mobile-reader-star").is_some());
    // The desktop's toolbar keeps its own layout.
    view.read_with(cx, |this, _| assert!(this.toolbars.is_default(Bar::Reader)));
}

#[gpui::test]
fn a_phone_replies_to_a_list_from_its_bar_and_reply_menu(cx: &mut TestAppContext) {
    use crate::manage::list_headers::{ListLink, ListLinkKind};
    let (view, cx, _) = two_accounts(cx);
    view.update(cx, |this, _| this.mobile.on = true);
    cx.simulate_resize(size(px(390.), px(844.)));
    view.update_in(cx, |this, _, cx| {
        this.messages.edit(0).set_list_links(vec![ListLink {
            kind: ListLinkKind::Post,
            uri: "mailto:users@example.org".into(),
        }]);
        this.selected = Some(this.messages[0].id.clone());
        cx.notify();
    });
    frame(cx);
    // Not on the bar until laid out there; in the Reply menu meanwhile.
    assert!(cx.debug_bounds("mobile-reader-reply-list").is_none());
    let reply = cx.debug_bounds("mobile-reader-reply").expect("Reply");
    cx.simulate_click(reply.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let menu = this.menu.as_ref().expect("the ways to answer");
        assert!(menu.entries.iter().any(|e| matches!(
            e,
            Entry::Item { label, .. } if label.as_ref() == t!("mobile-reader-reply-list")
        )));
    });
    view.update(cx, |this, _| this.menu = None);
    act(&view, tool(ToolbarAction::Remove(Bar::MobileReader, 0)), cx);
    act(
        &view,
        tool(ToolbarAction::Add(Bar::MobileReader, Tool::ReplyList)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("mobile-reader-reply-list").is_some());
    // Mail from no list leaves it off.
    view.update_in(cx, |this, _, cx| {
        this.selected = Some(this.messages[1].id.clone());
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("mobile-reader-reply-list").is_none());
}

#[gpui::test]
fn sounds_are_chosen_for_every_notification_and_each_account(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    cx.simulate_resize(size(px(1440.), px(1000.)));
    let (work, home) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::InboxControl), cx);
    frame(cx);
    // The default's chooser, and one for each account.
    assert!(cx.debug_bounds("sound-default").is_some());
    assert!(
        cx.debug_bounds("sound-play-default").is_none(),
        "the system's"
    );
    let work_sound: &'static str = format!("sound-{work}").leak();
    assert!(cx.debug_bounds(work_sound).is_some());

    act(
        &view,
        Action::Control(ControlAction::SetSound(
            None,
            Some(Sound::Builtin(Builtin::Chime)),
        )),
        cx,
    );
    act(
        &view,
        Action::Control(ControlAction::SetSound(
            Some(home.clone()),
            Some(Sound::Silent),
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("sound-play-default").is_some());
    view.read_with(cx, |this, _| {
        let sounds = &this.control.notifications.sounds;
        assert_eq!(
            sounds.for_account(Some(&work)),
            Sound::Builtin(Builtin::Chime)
        );
        assert_eq!(sounds.for_account(Some(&home)), Sound::Silent);
    });
    // Kept for the background process's notifications.
    let kept = crate::manage::inbox_control::InboxControl::load(&store);
    assert_eq!(
        kept.notifications.sounds.default,
        Sound::Builtin(Builtin::Chime)
    );

    // An account's menu offers the default first, checked while it has
    // no sound of its own.
    act(
        &view,
        Action::Control(ControlAction::SoundMenu(Some(work.clone()))),
        cx,
    );
    view.read_with(cx, |this, _| {
        let menu = this.menu.as_ref().expect("the sounds");
        assert!(matches!(
            &menu.entries[0],
            Entry::Item { checked: true, label, .. } if label.contains("Chime")
        ));
    });
    // Back to the default.
    act(
        &view,
        Action::Control(ControlAction::SetSound(Some(home.clone()), None)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.control.notifications.sounds.accounts.is_empty());
    });

    // The account's own page has its chooser too.
    act(&view, Action::SettingsPage(Page::Account(work.clone())), cx);
    frame(cx);
    assert!(cx.debug_bounds(work_sound).is_some());
}
