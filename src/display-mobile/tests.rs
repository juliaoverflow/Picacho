//! The phone presentation, laid out by GPUI's real layout engine at phone
//! and tablet sizes on the test platform.
use super::super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

const PHONE: (f32, f32) = (390., 844.);
const TABLET: (f32, f32) = (1024., 768.);
/// A notched phone: status bar above, home indicator below.
const NOTCH: Insets = Insets {
    top: 47.,
    bottom: 34.,
    left: 0.,
    right: 0.,
    keyboard: 0.,
};

/// Two accounts' demo mail, shown as on a phone of `size`.
fn phone(size_: (f32, f32), cx: &mut TestAppContext) -> (Entity<MailApp>, &mut VisualTestContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update(cx, |this, cx| {
        this.mobile.on = true;
        this.mobile.fake_insets = Some(NOTCH);
        cx.notify();
    });
    cx.simulate_resize(size(px(size_.0), px(size_.1)));
    cx.run_until_parked();
    frame(cx);
    (view, cx)
}

/// Lets slides and sheets finish moving, then lays out a frame.
fn settle(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    frame(cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    frame(cx);
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    settle(cx);
    cx.debug_bounds(name)
        .unwrap_or_else(|| panic!("{name} is missing"))
}

fn shown(cx: &mut VisualTestContext, name: &'static str) -> bool {
    settle(cx);
    cx.debug_bounds(name).is_some()
}

fn screen(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> Screen {
    view.read_with(cx, |this, _| this.mobile_screen())
}

fn first_message(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |this, _| {
        this.visible
            .first()
            .map(|&i| this.messages[i].id.clone())
            .expect("the inbox lists mail")
    })
}

/// Every control here takes a fingertip: at least `TOUCH` square.
fn touchable(cx: &mut VisualTestContext, name: &'static str) {
    let b = bounds(cx, name);
    assert!(
        b.size.width >= px(TOUCH - 0.5) && b.size.height >= px(TOUCH - 0.5),
        "{name} is {:?}, smaller than a fingertip",
        b.size
    );
}

#[gpui::test]
fn a_phone_goes_from_mailboxes_to_a_message_and_back(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    assert_eq!(screen(&view, cx), Screen::List);
    assert!(shown(cx, "mobile-list"));
    // Back from the list: the mailboxes.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_eq!(screen(&view, cx), Screen::Mailboxes);
    assert!(shown(cx, "mobile-mailboxes"));
    // A folder opens its list again.
    // The first mailboxes listed: All Accounts, when shown.
    let inbox = view.read_with(cx, |this, _| {
        let first = if this.shows_all_mail() {
            ALL_MAIL.to_owned()
        } else {
            this.accounts[0].id.clone()
        };
        format!("mobile-nav-{first}-inbox")
    });
    let inbox: &'static str = Box::leak(inbox.into_boxed_str());
    let row = bounds(cx, inbox);
    assert!(row.bottom() <= bounds(cx, "mobile-mailboxes").bottom());
    cx.simulate_click(row.center(), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(screen(&view, cx), Screen::List);
    // A message opens over the list, and goes back to it.
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    assert_eq!(screen(&view, cx), Screen::Reader);
    assert!(shown(cx, "mobile-reader"));
    assert!(
        !shown(cx, "mobile-list"),
        "a phone shows one screen at a time"
    );
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_eq!(screen(&view, cx), Screen::List);
}

/// A message opened from search results goes back to them: Back used to
/// close the search under the message and leave the message open.
#[gpui::test]
fn back_from_a_searched_message_returns_to_the_results(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    act(&view, Action::OpenSearch, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    assert_eq!(screen(&view, cx), Screen::Reader);
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_eq!(screen(&view, cx), Screen::List);
    assert!(
        view.read_with(cx, |this, _| this.search_open),
        "the results are still there"
    );
    // The back chevron too, sliding over the results.
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    assert_eq!(screen(&view, cx), Screen::Reader);
    view.update_in(cx, |this, w, cx| this.mobile_animate_back(w, cx));
    cx.executor().advance_clock(PUSH * 2);
    cx.run_until_parked();
    assert_eq!(screen(&view, cx), Screen::List);
    assert!(view.read_with(cx, |this, _| this.search_open));
    // Back again closes the search.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert!(view.read_with(cx, |this, _| !this.search_open));
}

#[gpui::test]
fn bars_stay_out_of_the_notch_and_home_indicator(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let (w, h) = PHONE;
    let top = bounds(cx, "mobile-list-bar");
    assert!(top.top() <= px(0.5), "the bar's background reaches the top");
    let back = bounds(cx, "mobile-to-mailboxes");
    assert!(
        back.top() >= px(NOTCH.top),
        "{back:?} is under the status bar"
    );
    let toolbar = bounds(cx, "mobile-list-toolbar");
    assert!((toolbar.bottom() - px(h)).abs() <= px(0.5));
    for control in ["mobile-compose", "mobile-search"] {
        let b = bounds(cx, control);
        assert!(
            b.bottom() <= px(h - NOTCH.bottom),
            "{control} is under the home indicator: {b:?}"
        );
        // Frequent actions sit in the bottom third, within a thumb's reach.
        assert!(
            b.top() >= px(h * 2. / 3.),
            "{control} is out of reach: {b:?}"
        );
        assert!(b.right() <= px(w));
    }
    // With the keyboard up, the search field rides on top of it.
    act(&view, Action::OpenSearch, cx);
    view.update(cx, |this, cx| {
        this.mobile.fake_insets = Some(Insets {
            keyboard: 336.,
            ..NOTCH
        });
        cx.notify();
    });
    let search = bounds(cx, "mobile-search-bar");
    assert!(
        (search.bottom() - px(h)).abs() <= px(0.5)
            && search.bottom() - search.top() >= px(TOOLBAR + 336. - 1.),
        "the search bar is not above the keyboard: {search:?}"
    );
}

#[gpui::test]
fn controls_are_fingertip_sized(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    for name in [
        "mobile-compose",
        "mobile-search",
        "mobile-to-mailboxes",
        "mobile-select",
        "mobile-filter-unread",
    ] {
        touchable(cx, name);
    }
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    for name in [
        "mobile-reader-back",
        "mobile-reader-archive",
        "mobile-reader-trash",
        "mobile-reader-move",
        "mobile-reader-reply",
        "mobile-reader-more",
        "mobile-reader-next",
    ] {
        touchable(cx, name);
    }
}

#[gpui::test]
fn menus_open_as_sheets_from_the_bottom(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    act(&view, Action::FilterMenu, cx);
    let (w, h) = PHONE;
    let panel = bounds(cx, "menu-panel");
    let cancel = bounds(cx, "menu-cancel");
    assert!(
        panel.size.width >= px(w - 20.),
        "the sheet spans the screen: {panel:?}"
    );
    assert!(
        cancel.bottom() <= px(h - NOTCH.bottom) && cancel.bottom() >= px(h - NOTCH.bottom - 20.)
    );
    let item = bounds(cx, "menu-item-0");
    assert!(item.size.height >= px(TOUCH));
    // Tapping above the sheet closes it.
    cx.simulate_click(point(px(w / 2.), px(80.)), Modifiers::none());
    cx.run_until_parked();
    assert!(view.read_with(cx, |this, _| this.menu.is_none()));
}

#[gpui::test]
fn a_tablet_shows_the_list_beside_the_message(cx: &mut TestAppContext) {
    let (view, cx) = phone(TABLET, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    let list = bounds(cx, "mobile-list");
    let reader = bounds(cx, "mobile-reader");
    assert!(
        list.right() <= reader.left() + px(1.),
        "{list:?} | {reader:?}"
    );
    assert!(
        !shown(cx, "mobile-reader-back"),
        "beside the list, nothing to go back to"
    );
}

#[gpui::test]
fn swiping_a_row_archives_it(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    let row: &'static str = Box::leak(format!("mobile-row-{id}").into_boxed_str());
    let at = bounds(cx, row).center();
    let pan = |dx: f32, phase: TouchPhase, cx: &mut VisualTestContext| {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
            modifiers: Modifiers::none(),
            touch_phase: phase,
            ..Default::default()
        });
    };
    pan(-30., TouchPhase::Started, cx);
    pan(-50., TouchPhase::Moved, cx);
    pan(-40., TouchPhase::Moved, cx);
    view.read_with(cx, |this, _| {
        let (swiping, dx) = this
            .mobile
            .swipe
            .clone()
            .expect("the row follows the finger");
        assert_eq!(swiping, id);
        assert!(dx <= -100.);
        // Not yet far enough to act: a good part of the row's width.
        assert!(
            dx.abs() < this.mobile.swipe_reach,
            "{dx} of {}",
            this.mobile.swipe_reach
        );
    });
    pan(-60., TouchPhase::Moved, cx);
    view.read_with(cx, |this, _| {
        let (_, dx) = this.mobile.swipe.clone().expect("still swiping");
        assert!(
            dx.abs() >= this.mobile.swipe_reach,
            "{dx} of {}",
            this.mobile.swipe_reach
        );
    });
    // Toward the leading edge archives; the other way marks read.
    view.read_with(cx, |this, _| {
        assert!(matches!(
            this.swipe_action(&id, false),
            Some(Action::Apply(ids, Change::Move(Folder::Archive))) if ids == [id.clone()]
        ));
        assert!(matches!(
            this.swipe_action(&id, true),
            Some(Action::Apply(_, Change::Read(_)))
        ));
    });
    let account = view.read_with(cx, |this, _| {
        this.messages.find(&id).unwrap().account.clone()
    });
    pan(0., TouchPhase::Ended, cx);
    view.read_with(cx, |this, _| {
        assert!(this.mobile.swipe.is_none());
        // The test accounts have no server: the move was sent, and failed.
        assert!(
            this.account_issues
                .get(&*account)
                .is_some_and(|issues| issues.contains_key(&IssueSource::Change)),
            "letting go past the threshold did not archive"
        );
    });
}

/// A sideways brush on the way to scrolling, or a swipe let go of short of
/// the row's middle, archives nothing.
#[gpui::test]
fn a_half_swipe_or_a_slanted_pan_archives_nothing(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    let row: &'static str = Box::leak(format!("mobile-row-{id}").into_boxed_str());
    let at = bounds(cx, row).center();
    let pan = |dx: f32, dy: f32, phase: TouchPhase, cx: &mut VisualTestContext| {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(dx), px(dy))),
            modifiers: Modifiers::none(),
            touch_phase: phase,
            source: ScrollSource::Touch,
        });
    };
    // Mostly sideways, but not enough so: the list's.
    pan(0., 0., TouchPhase::Started, cx);
    pan(-30., -24., TouchPhase::Moved, cx);
    assert!(view.read_with(cx, |this, _| this.mobile.swipe.is_none()));
    pan(0., 0., TouchPhase::Ended, cx);
    // A swipe past the old 88-point mark, short of the row's middle.
    cx.run_until_parked();
    view.update(cx, |this, _| this.mobile.swipe_ended = None);
    pan(0., 0., TouchPhase::Started, cx);
    pan(-60., 0., TouchPhase::Moved, cx);
    pan(-50., 0., TouchPhase::Moved, cx);
    assert!(view.read_with(cx, |this, _| this.mobile.swipe.is_some()));
    pan(0., 0., TouchPhase::Ended, cx);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.mobile.swipe.is_none());
        assert!(
            this.visible.iter().any(|&i| this.messages[i].id == id),
            "still listed"
        );
        assert!(this.undo.is_none(), "nothing was moved: {}", this.status);
    });
}

#[gpui::test]
fn a_short_swipe_springs_back(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    let row: &'static str = Box::leak(format!("mobile-row-{id}").into_boxed_str());
    let at = bounds(cx, row).center();
    for (dx, phase) in [
        (20., TouchPhase::Started),
        (20., TouchPhase::Moved),
        (0., TouchPhase::Ended),
    ] {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
            modifiers: Modifiers::none(),
            touch_phase: phase,
            ..Default::default()
        });
    }
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.mobile.swipe.is_none());
        let m = this.messages.find(&id).unwrap();
        assert!(this.visible.iter().any(|&i| this.messages[i].id == id));
        let _ = m;
    });
}

#[gpui::test]
fn settings_list_pages_then_open_one_full_screen(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    view.update_in(cx, |this, w, cx| this.mobile_open_settings(w, cx));
    assert_eq!(screen(&view, cx), Screen::Settings);
    assert!(shown(cx, "mobile-settings-list"));
    let reading = bounds(cx, "mobile-settings-reading");
    cx.simulate_click(reading.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(shown(cx, "settings-page"));
    assert!(!shown(cx, "mobile-settings-list"));
    let page = bounds(cx, "settings-page");
    assert!(page.right() <= px(PHONE.0) && page.left() >= px(0.));
    // Back goes to the list of pages, then out of Settings.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert!(shown(cx, "mobile-settings-list"));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_ne!(screen(&view, cx), Screen::Settings);
    // A page chosen by an action (a menu, a shortcut) opens over the list.
    view.update_in(cx, |this, w, cx| this.mobile_open_settings(w, cx));
    assert!(shown(cx, "mobile-settings-list"));
    act(&view, Action::SettingsPage(Page::Composing), cx);
    assert!(shown(cx, "settings-page"));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_ne!(screen(&view, cx), Screen::Settings);
    // An account's menu opens its page directly.
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(&view, Action::AccountSettings(id), cx);
    assert!(shown(cx, "settings-page"));
}

#[gpui::test]
fn a_contact_editor_covers_the_screen_and_back_closes_it(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    act(&view, Action::NewContact, cx);
    settle(cx);
    let (w, h) = PHONE;
    assert_eq!(bounds(cx, "contact-editor-panel").size, size(px(w), px(h)));
    assert!(bounds(cx, "contact-editor-header").top() >= px(NOTCH.top));
    // Only its X: no panel, full size or window on a phone.
    assert!(shown(cx, "contact-editor-close"));
    assert!(!shown(cx, "contact-editor-to-window"));
    view.update(cx, |this, cx| {
        this.mobile.fake_insets = Some(Insets {
            keyboard: 300.,
            ..NOTCH
        });
        cx.notify();
    });
    let save = bounds(cx, "contact-save");
    assert!(
        save.bottom() <= px(h - 300.),
        "Save is under the keyboard: {save:?}"
    );
    // Back closes it, without saving.
    view.update(cx, |this, _| this.mobile.keyboard_for = None);
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    settle(cx);
    view.read_with(cx, |this, _| assert!(this.contact_editing.is_none()));
    assert!(!shown(cx, "contact-editor-panel"));
}

#[gpui::test]
fn the_composer_covers_the_screen_with_send_above_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    act(&view, Action::Compose, cx);
    let (w, h) = PHONE;
    let panel = bounds(cx, "compose-panel");
    assert_eq!(panel.size, size(px(w), px(h)));
    view.read_with(cx, |this, cx| {
        let composer = this.mobile_composer(cx).expect("a composer is open");
        assert_eq!(composer.read(cx).placement, Placement::Maximized);
        assert!(composer.read(cx).mobile);
    });
    view.update(cx, |this, cx| {
        this.mobile.fake_insets = Some(Insets {
            keyboard: 300.,
            ..NOTCH
        });
        cx.notify();
    });
    let send = bounds(cx, "compose-send");
    assert!(
        send.bottom() <= px(h - 300.),
        "Send is under the keyboard: {send:?}"
    );
    assert!(send.size.height >= px(TOUCH - 0.5));
    let header = bounds(cx, "compose-header");
    assert!(header.top() >= px(NOTCH.top));
    // Back first lets go of the keyboard, then closes it, keeping the draft.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert!(view.read_with(cx, |this, cx| this.mobile_composer(cx).is_some()));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |this, cx| this.mobile_composer(cx).is_none()));
}

#[gpui::test]
fn fields_ask_for_the_keyboard_they_need(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    // A field made when first needed is listed once it is (its page shown).
    view.update_in(cx, |this, w, cx| {
        this.key_passphrase.get(w, cx);
    });
    view.read_with(cx, |this, cx| {
        let fields = this.keyboard_fields(cx);
        let keys = |state: &Entity<InputState>| {
            let focus = state.read(cx).focus_handle(cx);
            fields.iter().find(|(f, _)| *f == focus).map(|(_, k)| *k)
        };
        assert_eq!(keys(&this.form[EMAIL]), Some(Keys::Email));
        assert_eq!(keys(&this.form[IMAP_PORT]), Some(Keys::Number));
        assert_eq!(keys(&this.form[TOTP]), Some(Keys::Number));
        assert_eq!(keys(&this.form[SMTP_HOST]), Some(Keys::Url));
        assert_eq!(keys(&this.search), Some(Keys::Search));
        // Passwords, PINs, keys and passphrases: the password keyboard.
        for state in [
            &this.form[PASSWORD],
            &this.form[MAILBOX_PASSWORD],
            &this.form[KEY_PIN],
            &this.unlock_input,
            &this.fwd_key,
            &this.calendar_password,
            &this.contacts_password,
            this.key_passphrase.made().unwrap(),
            &this.identity_inputs[6],
        ] {
            assert_eq!(keys(state), Some(Keys::Password));
        }
    });
    // Focusing a field is followed; scrolling away lets go of it.
    act(&view, Action::OpenSearch, cx);
    frame(cx);
    assert!(view.read_with(cx, |this, _| this.mobile.keyboard_for.is_some()));
    act(&view, Action::CloseSearch, cx);
    frame(cx);
    assert!(view.read_with(cx, |this, _| this.mobile.keyboard_for.is_none()));
}

#[gpui::test]
fn sliding_screens_keep_their_width(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    // Mid-slide: moved over, not squeezed.
    frame(cx);
    let screen = cx
        .debug_bounds("mobile-screen")
        .expect("the screen is drawn");
    assert_eq!(screen.size.width, px(PHONE.0));
    let reader = cx
        .debug_bounds("mobile-reader")
        .expect("the reader is drawn");
    assert_eq!(reader.size.width, px(PHONE.0));
}

#[gpui::test]
fn a_flings_momentum_does_not_swipe_a_row(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    let row: &'static str = Box::leak(format!("mobile-row-{id}").into_boxed_str());
    let at = bounds(cx, row).center();
    // Momentum after a pan arrives as Moved events, never Started.
    for _ in 0..6 {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(-30.), px(0.))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        });
    }
    assert!(view.read_with(cx, |this, _| this.mobile.swipe.is_none()));
}

#[gpui::test]
fn screens_title_themselves_beside_a_back_chevron(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let back = bounds(cx, "mobile-to-mailboxes");
    let bar = bounds(cx, "mobile-list-bar");
    assert!(back.left() <= px(12.), "back leads the bar: {back:?}");
    assert!(back.top() >= bar.top());
    view.update_in(cx, |this, w, cx| this.mobile_open_settings(w, cx));
    assert!(
        shown(cx, "mobile-settings-done"),
        "Settings goes back from its leading chevron"
    );
    let back = bounds(cx, "mobile-settings-done");
    assert!(back.left() <= px(12.) && back.size.width >= px(TOUCH - 0.5));
}

#[gpui::test]
fn account_folders_fold_from_the_header(cx: &mut TestAppContext) {
    // A tall phone: the account's header above the tab bar, below All
    // Accounts' rows.
    let (view, cx) = phone((PHONE.0, 1000.), cx);
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let fold: &'static str = Box::leak(format!("mobile-fold-{id}").into_boxed_str());
    let inbox: &'static str = Box::leak(format!("mobile-nav-{id}-inbox").into_boxed_str());
    assert!(shown(cx, inbox));
    let at = bounds(cx, fold).center();
    cx.simulate_click(at, Modifiers::none());
    assert!(!shown(cx, inbox), "folded away");
    // The account's menu no longer offers it.
    view.read_with(cx, |this, _| {
        let entries = super::mailboxes::without_folding(this.account_entries(&id, false));
        assert!(!entries.iter().any(|e| matches!(
            e,
            Entry::Item {
                action: Action::ToggleAccount(_),
                ..
            }
        )));
    });
}

#[gpui::test]
fn the_keyboard_goes_when_its_screen_does(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    act(&view, Action::Compose, cx);
    settle(cx);
    assert!(view.read_with(cx, |this, _| this.mobile.keyboard_for.is_some()));
    // Sending or closing takes the composer away; the field it left
    // focused lets go of the keyboard.
    view.update_in(cx, |this, _, cx| {
        let composer = this.mobile_composer(cx).unwrap();
        this.close_composer(&composer, cx);
        cx.notify();
    });
    settle(cx);
    settle(cx);
    assert!(view.read_with(cx, |this, _| this.mobile.keyboard_for.is_none()));
}

#[gpui::test]
fn snoozing_fits_a_phone(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::SnoozeMenu(vec![id]), cx);
    let picker = bounds(cx, "snooze-picker");
    let panel = bounds(cx, "modal-panel");
    assert!(
        picker.right() <= panel.right() + px(0.5) && picker.left() >= px(0.),
        "{picker:?}"
    );
    let confirm = bounds(cx, "snooze-confirm");
    assert!(confirm.right() <= px(PHONE.0) && confirm.size.height >= px(TOUCH - 0.5));
}

/// A notice for something that can be put back has Undo, well apart from
/// the close button, and Undo puts it back.
#[gpui::test]
fn notices_offer_undo_away_from_dismiss(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    let before = view.read_with(cx, |this, _| this.messages.find(&id).unwrap().clone());
    // A local POP3 account: the move and its undo need no server.
    let account = view.update(cx, |this, _| {
        let a = this
            .accounts
            .iter_mut()
            .find(|a| a.id == before.account)
            .unwrap();
        a.provider = Provider::Pop3;
        a.id.clone()
    });
    act(
        &view,
        Action::Apply(vec![id.clone()], Change::Move(Folder::Trash)),
        cx,
    );
    settle(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.messages.contains(&id), "moved out of the inbox");
        assert!(
            this.undo.is_some(),
            "the notice offers undo: {}",
            this.status
        );
    });
    // Read at once: `bounds` lets time pass, and the notice goes after a while.
    let undo = cx.debug_bounds("toast-undo").expect("the notice has Undo");
    let dismiss = cx
        .debug_bounds("toast-dismiss")
        .expect("the notice has a close button");
    for b in [undo, dismiss] {
        assert!(
            b.size.height >= px(TOUCH - 0.5) && b.size.width >= px(TOUCH - 0.5),
            "{b:?}"
        );
    }
    assert!(
        dismiss.left() - undo.right() >= px(16.),
        "Undo ends at {:?}, the close button starts at {:?}",
        undo.right(),
        dismiss.left()
    );
    // Notices without anything to put back have no Undo.
    let pending = view.update(cx, |this, cx| {
        let pending = this.undo.clone();
        this.notice("Link copied", false, cx);
        pending
    });
    assert!(!shown(cx, "toast-undo"));
    // Undo brings it back to the inbox.
    view.update(cx, |this, _| this.undo = pending);
    act(&view, Action::Undo, cx);
    settle(cx);
    view.read_with(cx, |this, _| {
        let back = this
            .messages
            .iter()
            .find(|m| m.id == id)
            .expect("back in the list");
        assert_eq!(back.folder, Folder::Inbox);
        assert!(this.undo.is_none());
    });
    let cached = view.read_with(cx, |this, _| this.backend.store.message(&id).unwrap());
    assert_eq!(cached.map(|m| m.folder), Some(Folder::Inbox), "{account}");
}

/// A message with long headers and lines, opened with its original
/// source loaded, as the development driver does.
const LONG_EML: &str = "Return-Path: <bounce-1234567890abcdef@mail.newsletter-service.example.com>\r
DKIM-Signature: v=1; a=rsa-sha256; c=relaxed/relaxed; d=newsletter-service.example.com; s=selector2026; h=from:to:subject:date:message-id; b=averylongsignaturevaluethatdoesnotwrapanywhere\r
Message-ID: <CAJ+averyveryverylongmessageidentifier.1234567890@mail.newsletter-service.example.com>\r
Date: Mon, 16 Nov 2026 08:00:00 +0000\r
From: Newsletter Service <hello@newsletter-service.example.com>\r
To: Someone With A Long Name <someone.with.a.long.address@example.com>\r
Subject: A rather long subject line that keeps going to see how the original message dialog handles it\r
Content-Type: text/html; charset=utf-8\r
\r
<html><body><table width=600><tr><td>A very long HTML line without breaks that would overflow a phone</td></tr></table></body></html>\r
";

fn open_original(view: &Entity<MailApp>, cx: &mut VisualTestContext) {
    view.update(cx, |this, cx| {
        let raw = LONG_EML.as_bytes();
        let mut account = Account::new(Provider::Imap);
        account.id = "demo".into();
        let mut mail =
            crate::sync::mime::parse_message(raw, &account, "eml-0", Folder::Inbox, "INBOX", 0)
                .unwrap();
        mail.date = chrono::Utc::now().timestamp();
        let details = crate::sync::mime::details(raw, false);
        this.details = Some(MessageInfo {
            id: "eml-0".into(),
            result: Some(Ok(Rc::new(Original::new(details, raw)))),
        });
        this.messages.insert(0, mail.clone().into());
        this.demo.insert(0, mail.into());
        this.filter(cx);
    });
    act(view, Action::Select("eml-0".into()), cx);
    act(view, Action::ShowSource(SourceView::Headers), cx);
}

#[gpui::test]
fn the_original_message_fits_a_phone(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    open_original(&view, cx);
    let panel = bounds(cx, "modal-panel");
    assert!(
        panel.left() >= px(0.) && panel.right() <= px(PHONE.0) + px(0.5),
        "{panel:?}"
    );
    for (view_, name) in [
        (SourceView::Headers, "headers"),
        (SourceView::Html, "html"),
        (SourceView::Original, "original"),
    ] {
        act(&view, Action::ShowSource(view_), cx);
        for part in [
            "original-facts",
            "original-source",
            "source-tab-headers",
            "source-tab-html",
            "source-tab-raw",
            "copy-original",
            "save-original",
        ] {
            let Some(b) = ({
                settle(cx);
                cx.debug_bounds(part)
            }) else {
                if part == "original-source" && name == "html" {
                    continue;
                }
                panic!("{part} is missing in {name}");
            };
            assert!(
                b.right() <= panel.right() + px(0.5) && b.left() >= panel.left() - px(0.5),
                "{name}: {part} overflows the sheet: {b:?} beyond {panel:?}"
            );
        }
    }
}

#[gpui::test]
fn switching_source_views_does_not_replay_the_sheet(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    open_original(&view, cx);
    let anim = view.read_with(cx, |this, _| this.anim);
    act(&view, Action::ShowSource(SourceView::Html), cx);
    act(&view, Action::ShowSource(SourceView::Original), cx);
    assert_eq!(view.read_with(cx, |this, _| this.anim), anim);
}

#[gpui::test]
fn the_bottom_bar_is_balanced(cx: &mut TestAppContext) {
    let (_, cx) = phone(PHONE, cx);
    let settings = bounds(cx, "mobile-settings");
    let compose = bounds(cx, "mobile-compose");
    let search = bounds(cx, "mobile-search");
    assert_eq!(settings.size, compose.size);
    assert!((settings.left() - (px(PHONE.0) - compose.right())).abs() <= px(0.5));
    // Search fills the middle, centered between them.
    assert!(
        (search.center().x - px(PHONE.0 / 2.)).abs() <= px(1.),
        "{search:?}"
    );
    assert!(search.left() > settings.right() && search.right() < compose.left());
}

#[gpui::test]
fn a_swipe_decided_by_its_first_movement_never_scrolls_the_list(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    let row: &'static str = Box::leak(format!("mobile-row-{id}").into_boxed_str());
    let at = bounds(cx, row).center();
    let before = view.read_with(cx, |this, _| {
        this.list_scroll.0.borrow().base_handle.offset()
    });
    let pan = |dx: f32, phase: TouchPhase, cx: &mut VisualTestContext| {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
            modifiers: Modifiers::none(),
            touch_phase: phase,
            source: ScrollSource::Touch,
        });
    };
    // As iOS can: a pan that starts without moving, then moves sideways.
    pan(0., TouchPhase::Started, cx);
    pan(-40., TouchPhase::Moved, cx);
    pan(-30., TouchPhase::Moved, cx);
    assert!(view.read_with(cx, |this, _| this.mobile.swipe.is_some()));
    pan(0., TouchPhase::Ended, cx);
    // The fling after it moves nothing: no swipe, no scroll.
    for _ in 0..5 {
        pan(-20., TouchPhase::Moved, cx);
    }
    view.read_with(cx, |this, _| {
        assert!(this.mobile.swipe.is_none());
        assert_eq!(this.list_scroll.0.borrow().base_handle.offset(), before);
    });
}

fn edge_pan(cx: &mut VisualTestContext, x: f32, steps: &[(f32, TouchPhase)]) {
    for &(dx, phase) in steps {
        cx.simulate_event(ScrollEvent {
            position: point(px(x), px(400.)),
            delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
            modifiers: Modifiers::none(),
            touch_phase: phase,
            source: ScrollSource::Touch,
        });
    }
}

#[gpui::test]
fn dragging_from_the_edge_goes_back_over_the_screen_below(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    settle(cx);
    // As iOS reports it: starts without moving, then moves.
    edge_pan(
        cx,
        6.,
        &[
            (0., TouchPhase::Started),
            (60., TouchPhase::Moved),
            (60., TouchPhase::Moved),
        ],
    );
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.mobile.back_drag, Some(120.));
        assert_eq!(
            this.mobile_screen(),
            Screen::Reader,
            "nothing applies until let go"
        );
    });
    // The list is already there beneath the dragged message.
    assert!(cx.debug_bounds("mobile-list").is_some());
    let screen = cx.debug_bounds("mobile-screen").unwrap();
    assert_eq!(screen.left(), px(120.));
    // Back toward the edge, then let go short of the middle: it returns.
    edge_pan(
        cx,
        6.,
        &[(-40., TouchPhase::Moved), (0., TouchPhase::Ended)],
    );
    settle(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.mobile_screen(), Screen::Reader);
        assert!(this.mobile.back_drag.is_none() && this.mobile.back_release.is_none());
    });
    // Far enough: it goes back once let go.
    edge_pan(
        cx,
        6.,
        &[
            (0., TouchPhase::Started),
            (120., TouchPhase::Moved),
            (120., TouchPhase::Moved),
            (0., TouchPhase::Ended),
        ],
    );
    settle(cx);
    assert_eq!(screen_of(&view, cx), Screen::List);
}

fn screen_of(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> Screen {
    view.read_with(cx, |this, _| this.mobile_screen())
}

#[gpui::test]
fn a_swipe_away_from_the_edge_is_the_rows_not_back(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    let row: &'static str = Box::leak(format!("mobile-row-{id}").into_boxed_str());
    let at = bounds(cx, row).center();
    edge_pan(cx, f32::from(at.x), &[]);
    for (dx, phase) in [(0., TouchPhase::Started), (40., TouchPhase::Moved)] {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
            modifiers: Modifiers::none(),
            touch_phase: phase,
            source: ScrollSource::Touch,
        });
    }
    view.read_with(cx, |this, _| {
        assert!(this.mobile.back_drag.is_none());
        assert!(this.mobile.swipe.is_some(), "the row took it");
    });
    // From the very edge, the same pan goes back instead.
    let (view, cx) = (view, cx);
    view.update(cx, |this, _| {
        this.mobile.swipe = None;
        this.mobile.pan = None;
    });
    edge_pan(
        cx,
        4.,
        &[(0., TouchPhase::Started), (40., TouchPhase::Moved)],
    );
    view.read_with(cx, |this, _| {
        assert!(this.mobile.back_drag.is_some());
        assert!(this.mobile.swipe.is_none());
    });
}

#[gpui::test]
fn the_back_button_slides_over_the_screen_below(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    settle(cx);
    let back = bounds(cx, "mobile-reader-back");
    cx.simulate_click(back.center(), Modifiers::none());
    frame(cx);
    // Sliding away: still the message, with the list beneath.
    assert!(view.read_with(cx, |this, _| this.mobile.back_release.is_some()));
    assert!(cx.debug_bounds("mobile-list").is_some());
    settle(cx);
    assert_eq!(screen_of(&view, cx), Screen::List);
}

#[gpui::test]
fn stepping_between_messages_is_not_a_new_screen(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    settle(cx);
    let next = bounds(cx, "mobile-reader-next");
    cx.simulate_click(next.center(), Modifiers::none());
    assert_eq!(view.read_with(cx, |this, _| this.mobile.slide), Slide::Next);
    let prev = bounds(cx, "mobile-reader-prev");
    cx.simulate_click(prev.center(), Modifiers::none());
    assert_eq!(
        view.read_with(cx, |this, _| this.mobile.slide),
        Slide::Previous
    );
}

#[gpui::test]
fn searching_done_lets_go_of_the_keyboard_and_cancel_ends_it(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let search = bounds(cx, "mobile-search");
    cx.simulate_click(search.center(), Modifiers::none());
    settle(cx);
    assert!(view.read_with(cx, |this, _| this.search_open
        && this.mobile.keyboard_for.is_some()));
    let button = bounds(cx, "mobile-search-done");
    cx.simulate_click(button.center(), Modifiers::none());
    settle(cx);
    view.read_with(cx, |this, _| {
        assert!(this.search_open, "Done keeps the search");
        assert!(this.mobile.keyboard_for.is_none());
    });
    let button = bounds(cx, "mobile-search-cancel");
    cx.simulate_click(button.center(), Modifiers::none());
    settle(cx);
    assert!(view.read_with(cx, |this, _| !this.search_open));
}

#[gpui::test]
fn the_snooze_buttons_stay_in_view(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::SnoozeMenu(vec![id]), cx);
    let panel = bounds(cx, "modal-panel");
    for part in ["snooze-confirm", "snooze-cancel"] {
        let b = bounds(cx, part);
        assert!(
            b.bottom() <= panel.bottom() && b.top() >= panel.top(),
            "{part}: {b:?} {panel:?}"
        );
    }
    // The calendar starts within the first screenful, under the choices.
    let today = chrono::Local::now().date_naive();
    let day: &'static str =
        Box::leak(format!("snooze-day-{}", today.format("%Y-%m-%d")).into_boxed_str());
    if let Some(b) = {
        settle(cx);
        cx.debug_bounds(day)
    } {
        assert!(b.top() < panel.bottom(), "{b:?}");
    }
}

/// Back goes back one screen at a time; at the mailboxes, Picacho's first
/// screen, it has nowhere to go and Android's own Back takes over.
#[gpui::test]
fn back_goes_back_a_screen_until_the_first(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let has_back = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
        view.update_in(cx, |this, w, cx| this.mobile_has_back(w, cx))
    };
    let back = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
        view.update_in(cx, |this, w, cx| this.close(w, cx));
        settle(cx);
    };
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    settle(cx);
    assert_eq!(screen(&view, cx), Screen::Reader);
    assert!(has_back(&view, cx));
    back(&view, cx);
    assert_eq!(screen(&view, cx), Screen::List);
    assert!(has_back(&view, cx));
    back(&view, cx);
    assert_eq!(screen(&view, cx), Screen::Mailboxes);
    assert!(
        !has_back(&view, cx),
        "the first screen leaves Back to Android"
    );
    // A sheet over it has somewhere to go back to again.
    act(&view, Action::Settings, cx);
    settle(cx);
    assert!(has_back(&view, cx));
}

/// In setup, Back goes to the step before, as its "Back" link does, until
/// the welcome screen.
#[gpui::test]
fn back_in_setup_returns_to_the_step_before(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    view.update(cx, |this, cx| {
        this.onboarding = true;
        this.step = Step::Email;
        cx.notify();
    });
    settle(cx);
    let step = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
        view.update_in(cx, |this, w, cx| (this.step, this.mobile_has_back(w, cx)))
    };
    assert!(step(&view, cx) == (Step::Email, true), "not back to Email");
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    settle(cx);
    assert!(
        step(&view, cx) == (Step::Provider, true),
        "not back to Provider"
    );
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    settle(cx);
    assert!(step(&view, cx) == (Step::Welcome, false), "not at Welcome");
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    settle(cx);
    assert!(step(&view, cx) == (Step::Welcome, false), "not at Welcome");
}

#[gpui::test]
fn all_accounts_lists_every_accounts_subscriptions(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    assert!(view.read_with(cx, |this, _| this.shows_all_mail()));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_eq!(screen(&view, cx), Screen::Mailboxes);
    let row = bounds(cx, "mobile-subscriptions-all-mail");
    cx.simulate_click(row.center(), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(screen(&view, cx), Screen::Subscriptions);
    view.read_with(cx, |this, _| {
        assert_eq!(this.account.as_deref(), Some(ALL_MAIL));
    });
}

#[gpui::test]
fn an_accounts_summary_opens_from_under_its_inbox_and_back_returns(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_eq!(screen(&view, cx), Screen::Mailboxes);
    let row: &'static str = Box::leak(format!("mobile-summary-{first}").into_boxed_str());
    // Listed under the Inbox (below the fold here), and tapping it pushes
    // the Summary.
    bounds(cx, row);
    view.update_in(cx, |this, w, cx| {
        this.mobile_push(Action::OpenSummary(first.clone()), w, cx)
    });
    cx.run_until_parked();
    assert_eq!(screen(&view, cx), Screen::Summary);
    assert!(shown(cx, "mobile-summary"));
    assert!(shown(cx, "summary-page"));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    settle(cx);
    assert_eq!(screen(&view, cx), Screen::Mailboxes);
    view.read_with(cx, |this, _| assert!(!this.summary_open));
}

#[gpui::test]
fn accounts_sort_by_dragging_their_handles(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    let before = view.read_with(cx, |this, _| this.mobile_sortable());
    assert_eq!(before.len(), 2);
    // Edit shows a row with a handle per account.
    let edit = bounds(cx, "mobile-reorder");
    cx.simulate_click(edit.center(), Modifiers::none());
    let handle: &'static str =
        Box::leak(format!("mobile-reorder-handle-{}", before[0]).into_boxed_str());
    touchable(cx, handle);
    // Its icon is one Picacho draws (the component library's set lacks it).
    assert!(matches!(
        gpui::AssetSource::load(&crate::display::assets::Assets, "mail/grip.svg"),
        Ok(Some(_))
    ));
    let at = bounds(cx, handle).center();
    let pan = |dy: f32, phase: TouchPhase, cx: &mut VisualTestContext| {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
            modifiers: Modifiers::none(),
            touch_phase: phase,
            ..Default::default()
        });
    };
    // Less than halfway past the next row: still in its place.
    pan(5., TouchPhase::Started, cx);
    pan(15., TouchPhase::Moved, cx);
    assert_eq!(view.read_with(cx, |this, _| this.mobile_sortable()), before);
    // Past halfway: the two swap, and the list didn't scroll.
    pan(20., TouchPhase::Moved, cx);
    pan(0., TouchPhase::Ended, cx);
    let after = view.read_with(cx, |this, _| this.mobile_sortable());
    assert_eq!(after, vec![before[1].clone(), before[0].clone()]);
    view.read_with(cx, |this, _| {
        assert!(this.mobile.reorder_drag.is_none());
        assert_eq!(this.mobile.mailboxes_scroll.offset().y, px(0.));
    });
    // Done goes back to the mailboxes, in the new order.
    let done = bounds(cx, "mobile-reorder");
    cx.simulate_click(done.center(), Modifiers::none());
    assert!(!view.read_with(cx, |this, _| this.mobile.reordering));
    let first: &'static str = Box::leak(format!("mobile-account-{}", after[0]).into_boxed_str());
    let second: &'static str = Box::leak(format!("mobile-account-{}", after[1]).into_boxed_str());
    assert!(bounds(cx, first).top() < bounds(cx, second).top());
}

#[gpui::test]
fn going_back_beside_the_list_moves_only_the_column_that_changes(cx: &mut TestAppContext) {
    let (view, cx) = phone(TABLET, cx);
    let id = first_message(&view, cx);
    view.update_in(cx, |this, w, cx| {
        this.mobile_push(Action::Select(id.clone()), w, cx)
    });
    // Opening the message: only the reader's column comes in.
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.mobile_pane_slide(), Some(Some(SplitPane::Reader)));
    });
    let list = bounds(cx, "mobile-list");
    assert_eq!(screen(&view, cx), Screen::Reader);
    // Back closes the message; the list stays where it is.
    act(&view, Action::Close, cx);
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::List);
    view.read_with(cx, |this, _| {
        assert_eq!(this.mobile_pane_slide(), Some(Some(SplitPane::Reader)));
    });
    assert_eq!(
        cx.debug_bounds("mobile-screen").map(|b| b.origin),
        Some(point(px(0.), px(0.))),
        "the whole screen moved"
    );
    assert_eq!(cx.debug_bounds("mobile-list"), Some(list));
    // An edge swipe goes back too, without dragging the screen along.
    view.update_in(cx, |this, w, cx| {
        this.mobile_push(Action::Select(id.clone()), w, cx)
    });
    settle(cx);
    let at = point(px(4.), px(400.));
    for (dx, phase) in [
        (12., TouchPhase::Started),
        (60., TouchPhase::Moved),
        (40., TouchPhase::Moved),
    ] {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
            modifiers: Modifiers::none(),
            touch_phase: phase,
            ..Default::default()
        });
        view.read_with(cx, |this, _| {
            assert!(
                this.mobile.back_drag.is_none(),
                "the screen follows the finger"
            );
            assert!(this.mobile.swipe.is_none(), "a row swipes");
        });
    }
    assert_eq!(screen(&view, cx), Screen::Reader, "back before letting go");
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(0.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Ended,
        ..Default::default()
    });
    cx.run_until_parked();
    assert_eq!(screen(&view, cx), Screen::List);
    view.read_with(cx, |this, _| {
        assert_eq!(this.mobile_pane_slide(), Some(Some(SplitPane::Reader)));
    });
    // A short one doesn't.
    view.update_in(cx, |this, w, cx| {
        this.mobile_push(Action::Select(id.clone()), w, cx)
    });
    settle(cx);
    for (dx, phase) in [(10., TouchPhase::Started), (0., TouchPhase::Ended)] {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
            modifiers: Modifiers::none(),
            touch_phase: phase,
            ..Default::default()
        });
    }
    assert_eq!(screen(&view, cx), Screen::Reader);
}

#[gpui::test]
fn the_filter_chips_fade_where_more_are_scrolled_past(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    // At the start: more to the trailing side only.
    assert!(!shown(cx, "mobile-filters-fade-leading"));
    assert!(shown(cx, "mobile-filters-fade-trailing"));
    let row = bounds(cx, "mobile-filters");
    let fade = bounds(cx, "mobile-filters-fade-trailing");
    assert_eq!(fade.right(), row.right());
    let max = view.read_with(cx, |this, _| this.mobile.filters_scroll.max_offset().x);
    assert!(max > px(0.), "the chips don't overflow a phone");
    // Partway: both sides.
    view.update(cx, |this, cx| {
        this.mobile
            .filters_scroll
            .set_offset(point(-max / 2., px(0.)));
        cx.notify();
    });
    assert!(shown(cx, "mobile-filters-fade-leading"));
    assert!(shown(cx, "mobile-filters-fade-trailing"));
    // At the end: the leading side only.
    view.update(cx, |this, cx| {
        this.mobile.filters_scroll.set_offset(point(-max, px(0.)));
        cx.notify();
    });
    assert!(shown(cx, "mobile-filters-fade-leading"));
    assert!(!shown(cx, "mobile-filters-fade-trailing"));
    assert_eq!(bounds(cx, "mobile-filters-fade-leading").left(), row.left());
    // The fades take no taps: the chip under one still turns on.
    let fade = bounds(cx, "mobile-filters-fade-leading");
    let at = point(fade.center().x, row.center().y);
    let (filter, chip) = [
        (Filter::Unread, "mobile-filter-unread"),
        (Filter::Starred, "mobile-filter-starred"),
        (Filter::Contacts, "mobile-filter-contacts"),
        (Filter::Attachments, "mobile-filter-attachments"),
        (Filter::Tags, "mobile-filter-tags"),
    ]
    .into_iter()
    .find(|(_, chip)| cx.debug_bounds(chip).is_some_and(|b| b.contains(&at)))
    .expect("a chip under the fade");
    cx.simulate_click(at, Modifiers::none());
    assert!(
        view.read_with(cx, |this, _| this.quick.criteria.is_on(filter)),
        "{chip} under the fade didn't turn on"
    );
}

#[gpui::test]
fn settings_beside_its_list_go_back_in_the_pages_column(cx: &mut TestAppContext) {
    let (view, cx) = phone(TABLET, cx);
    view.update_in(cx, |this, w, cx| this.mobile_open_settings(w, cx));
    settle(cx);
    assert_eq!(screen(&view, cx), Screen::Settings);
    // Choosing a page moves only the page's column, not the screen.
    let forwarding = bounds(cx, "mobile-settings-forwarding");
    cx.simulate_click(forwarding.center(), Modifiers::none());
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.page == Page::Forwarding);
        assert_eq!(this.mobile_pane_slide(), Some(Some(SplitPane::Reader)));
    });
    assert_eq!(
        cx.debug_bounds("mobile-screen").map(|b| b.origin),
        Some(point(px(0.), px(0.))),
        "the whole screen moved"
    );
    // A back swipe doesn't drag the screen along.
    view.update_in(cx, |this, w, cx| {
        let e = BackGestureEvent {
            phase: BackGesturePhase::Started,
            progress: 0.3,
            ..Default::default()
        };
        this.mobile_back_gesture(&e, w, cx);
    });
    view.read_with(cx, |this, _| {
        assert!(
            this.mobile.back_drag.is_none(),
            "the screen follows the finger"
        )
    });
    // Reverse aliases go back to Forwarding, in their column.
    view.update(cx, |this, cx| {
        this.fwd_reverse = Some("sl:1".into());
        cx.notify();
    });
    settle(cx);
    act(&view, Action::Close, cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.fwd_reverse.is_none());
        assert!(this.modal == Some(Modal::Settings), "Settings closed");
        assert!(this.page == Page::Forwarding);
        assert_eq!(this.mobile_pane_slide(), Some(Some(SplitPane::Reader)));
    });
    assert_eq!(
        cx.debug_bounds("mobile-screen").map(|b| b.origin),
        Some(point(px(0.), px(0.))),
        "the whole screen moved"
    );
    // Then Back leaves Settings.
    act(&view, Action::Close, cx);
    assert_ne!(screen(&view, cx), Screen::Settings);
}

#[gpui::test]
fn all_accounts_names_itself_under_the_mailbox(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(ALL_MAIL.into()), Folder::Inbox.into(), w, cx)
    });
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.mobile_list_subtitle("Inbox").as_deref(),
            Some("All Accounts")
        );
    });
    // An account's mailbox says whose it is.
    let (id, email) = view.read_with(cx, |this, _| {
        (this.accounts[1].id.clone(), this.accounts[1].email.clone())
    });
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(id), Folder::Inbox.into(), w, cx)
    });
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.mobile_list_subtitle("Inbox"), Some(email));
    });
}

#[gpui::test]
fn a_notification_opens_its_message_once_it_arrives(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    view.update(cx, |this, cx| {
        this.mobile.on = true;
        this.mobile.fake_insets = Some(NOTCH);
        cx.notify();
    });
    cx.simulate_resize(size(px(PHONE.0), px(PHONE.1)));
    let account = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(account.clone()), Folder::Inbox.into(), w, cx)
    });
    cx.run_until_parked();
    // An older message is open.
    let old = first_message(&view, cx);
    act(&view, Action::Select(old.clone()), cx);
    assert_eq!(
        view.read_with(cx, |this, _| this.selected.clone()),
        Some(old)
    );
    // A notification for mail not synced yet: the older one doesn't stay.
    let new = format!("{account}:just-in");
    view.update_in(cx, |this, w, cx| {
        let target = crate::display::notify::Target {
            account: account.clone(),
            mailbox: Folder::Inbox.into(),
            message: Some(new.clone()),
            messages: Vec::new(),
            action: None,
            join: None,
            link: None,
            reminder: None,
        };
        this.open_notified(target, w, cx)
    });
    view.read_with(cx, |this, _| {
        assert_eq!(this.selected, None, "the older message is still open");
    });
    // Once it is synced and listed, it opens.
    let mut mail = crate::manage::model::demo_mail()
        .into_iter()
        .find(|m| m.folder == Folder::Inbox)
        .unwrap();
    mail.account = account.as_str().into();
    mail.id = new.clone();
    mail.message_id = "<just-in@example.com>".into();
    mail.date = chrono::Utc::now().timestamp();
    store.save_messages(&[mail]).unwrap();
    view.update(cx, |this, cx| this.reload_cached(cx));
    cx.run_until_parked();
    frame(cx);
    assert_eq!(
        view.read_with(cx, |this, _| this.selected.clone()),
        Some(new)
    );
    assert_eq!(screen(&view, cx), Screen::Reader);
}

#[gpui::test]
fn calendar_and_contacts_open_as_views_on_phones(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    // Start at Mailboxes, where Calendar and Contacts live.
    view.update(cx, |this, cx| {
        this.mobile.mailboxes = true;
        cx.notify();
    });
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::Mailboxes);
    assert!(cx.debug_bounds("mobile-open-calendar").is_some());
    assert!(cx.debug_bounds("mobile-open-contacts").is_some());

    // Open Calendar as its own full-screen view.
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Calendar,
        )),
        cx,
    );
    frame(cx);
    assert_eq!(
        screen(&view, cx),
        Screen::AppView(calendar_views::AppView::Calendar)
    );
    assert!(cx.debug_bounds("mobile-calendar").is_some());

    // Back returns to Mailboxes.
    act(&view, Action::Close, cx);
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::Mailboxes);

    // Open Contacts as its own full-screen view.
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Contacts,
        )),
        cx,
    );
    frame(cx);
    assert_eq!(
        screen(&view, cx),
        Screen::AppView(calendar_views::AppView::Contacts)
    );
    assert!(cx.debug_bounds("mobile-contacts").is_some());

    // Back returns to Mailboxes.
    act(&view, Action::Close, cx);
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::Mailboxes);
}

#[gpui::test]
fn home_screen_widget_links_open_inbox_message_compose_and_calendar(cx: &mut TestAppContext) {
    let (view, cx, _store) = two_accounts(cx);
    view.update(cx, |this, cx| {
        this.mobile.on = true;
        this.mobile.fake_insets = Some(NOTCH);
        this.mobile.mailboxes = true;
        cx.notify();
    });
    cx.simulate_resize(size(px(PHONE.0), px(PHONE.1)));
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::Mailboxes);

    let accounts: Vec<String> = view.read_with(cx, |this, _| {
        this.accounts.iter().map(|a| a.id.clone()).collect()
    });
    assert_eq!(accounts.len(), 2);

    // 1. Open a specific account's Inbox from a widget.
    let inbox_uri = crate::manage::widgets::WidgetAction::Inbox {
        account: Some(accounts[1].clone()),
    }
    .to_uri();
    crate::display::launch::push(inbox_uri);
    view.update_in(cx, |this, w, cx| this.take_launch_requests(w, cx));
    cx.run_until_parked();
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::List);
    assert_eq!(
        view.read_with(cx, |this, _| this.account.clone()),
        Some(accounts[1].clone())
    );

    // 2. Open a specific message directly from the Inbox widget.
    let msg_id = first_message(&view, cx);
    let msg_uri = crate::manage::widgets::WidgetAction::Message {
        account: accounts[1].clone(),
        id: msg_id.clone(),
    }
    .to_uri();
    crate::display::launch::push(msg_uri);
    view.update_in(cx, |this, w, cx| this.take_launch_requests(w, cx));
    cx.run_until_parked();
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::Reader);
    assert_eq!(
        view.read_with(cx, |this, _| this.selected.clone()),
        Some(msg_id)
    );

    // 3. Open the Calendar view from the Calendar widget.
    crate::display::launch::push(crate::manage::widgets::WidgetAction::Calendar.to_uri());
    view.update_in(cx, |this, w, cx| this.take_launch_requests(w, cx));
    cx.run_until_parked();
    frame(cx);
    assert_eq!(
        screen(&view, cx),
        Screen::AppView(calendar_views::AppView::Calendar)
    );

    // 4. Open Summary → Packages and Summary → Receipts from their widgets.
    crate::display::launch::push(
        crate::manage::widgets::WidgetAction::Packages { account: None }.to_uri(),
    );
    view.update_in(cx, |this, w, cx| this.take_launch_requests(w, cx));
    cx.run_until_parked();
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::Summary);
    assert!(view.read_with(cx, |this, _| this.summary_packages
        && !this.summary_receipts));

    crate::display::launch::push(
        crate::manage::widgets::WidgetAction::Receipts { account: None }.to_uri(),
    );
    view.update_in(cx, |this, w, cx| this.take_launch_requests(w, cx));
    cx.run_until_parked();
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::Summary);
    assert!(view.read_with(cx, |this, _| this.summary_receipts
        && !this.summary_packages));

    // 5. Start composing a new message from a widget's Compose button.
    let compose_uri = crate::manage::widgets::WidgetAction::Compose {
        account: Some(accounts[0].clone()),
    }
    .to_uri();
    crate::display::launch::push(compose_uri);
    view.update_in(cx, |this, w, cx| this.take_launch_requests(w, cx));
    cx.run_until_parked();
    frame(cx);
    assert!(
        view.read_with(cx, |this, _| !this.composers.is_empty()),
        "widget compose action should open a composer"
    );
}

#[gpui::test]
fn workspaces_switch_from_mailboxes_and_open_their_page_on_a_phone(cx: &mut TestAppContext) {
    use super::super::workspaces::{Template, WsAction};
    let (view, cx) = phone(PHONE, cx);
    let (work, home) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    // No workspaces: no switcher on the Mailboxes screen.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_eq!(screen(&view, cx), Screen::Mailboxes);
    assert!(!shown(cx, "mobile-workspace"));

    // A new one opens its page full screen, with a way back.
    act(
        &view,
        Action::Workspaces(WsAction::New(Template::Blank)),
        cx,
    );
    assert_eq!(screen(&view, cx), Screen::Settings);
    let id = view.read_with(cx, |this, _| match &this.page {
        Page::Workspace(id) => id.clone(),
        other => panic!("{other:?}"),
    });
    assert!(shown(cx, "settings-page"));
    assert!(shown(cx, "mobile-settings-back"));
    touchable(cx, "workspace-color-0");
    act(
        &view,
        Action::Workspaces(WsAction::EveryAccount(id.clone(), false)),
        cx,
    );
    act(
        &view,
        Action::Workspaces(WsAction::ToggleAccount(id.clone(), home.clone())),
        cx,
    );
    let row: &'static str = Box::leak(format!("workspace-account-{work}").into_boxed_str());
    let b = bounds(cx, row);
    assert!(b.size.height >= px(TOUCH - 0.5), "a fingertip's row");
    assert!(b.right() <= px(PHONE.0));
    // Back goes to Workspaces, then to the list of pages.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    view.read_with(cx, |this, _| assert_eq!(this.page, Page::Workspaces));
    assert!(shown(cx, "workspace-row-0"));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert!(shown(cx, "mobile-settings-list"));
    assert!(shown(cx, "mobile-settings-workspaces"));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_ne!(screen(&view, cx), Screen::Settings);

    // Mailboxes: the switcher, and only the workspace's account.
    view.update_in(cx, |this, w, cx| {
        while this.mobile_screen() != Screen::Mailboxes {
            this.close(w, cx);
        }
    });
    assert!(shown(cx, "mobile-workspace"));
    let home_section: &'static str = Box::leak(format!("mobile-account-{home}").into_boxed_str());
    let work_section: &'static str = Box::leak(format!("mobile-account-{work}").into_boxed_str());
    assert!(shown(cx, work_section));
    assert!(!shown(cx, home_section), "Home is hidden");
    touchable(cx, "mobile-workspace");
    // Everything again from the switcher's menu.
    act(&view, Action::Workspaces(WsAction::Switch(None)), cx);
    assert!(shown(cx, home_section));
}

/// A tablet's keyboard opens the command palette on a phone too: it fits
/// the screen, and Back closes it without leaving the screen under it,
/// which a back swipe can't drag away meanwhile.
#[gpui::test]
fn back_closes_the_command_palette_first(cx: &mut TestAppContext) {
    use crate::display::ui::palette::PaletteAction;
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    settle(cx);
    assert_eq!(screen(&view, cx), Screen::Reader);

    act(&view, Action::Palette(PaletteAction::Toggle), cx);
    let panel = bounds(cx, "palette");
    assert!(
        panel.left() >= px(0.) && panel.right() <= px(PHONE.0),
        "{panel:?}"
    );
    assert!(
        panel.top() >= px(0.) && panel.bottom() <= px(PHONE.1),
        "{panel:?}"
    );
    let row = bounds(cx, "palette-row-0");
    assert!(
        row.right() <= panel.right() && row.size.height > px(0.),
        "{row:?}"
    );
    view.update_in(cx, |this, w, cx| {
        assert!(this.mobile_has_back(w, cx));
        assert!(!this.mobile_can_go_back(cx));
        this.close(w, cx);
    });
    settle(cx);
    view.read_with(cx, |this, _| assert!(!this.palette.open));
    assert_eq!(
        screen(&view, cx),
        Screen::Reader,
        "Back closed only the palette"
    );
    assert!(!shown(cx, "palette"));
}

/// The labels of the open menu's items.
fn menu_labels(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |this, _| {
        this.menu
            .as_ref()
            .map(|m| {
                m.entries
                    .iter()
                    .filter_map(|e| match e {
                        Entry::Item { label, .. } => Some(label.to_string()),
                        Entry::Separator => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    })
}

#[gpui::test]
fn the_readers_more_sheet_lists_each_action_once_and_no_windows(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    let more = bounds(cx, "mobile-reader-more");
    cx.simulate_click(more.center(), Modifiers::none());
    cx.run_until_parked();
    let labels = menu_labels(&view, cx);
    assert!(!labels.is_empty(), "More opened its sheet");
    let mut seen = std::collections::HashSet::new();
    for label in &labels {
        assert!(seen.insert(label), "{label} is listed twice: {labels:?}");
    }
    assert!(
        !labels.iter().any(|l| l == t!("ui-open-in-new-window")),
        "a phone has no windows: {labels:?}"
    );
}

#[gpui::test]
fn the_readers_bar_follows_the_messages_folder(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id.clone()), cx);
    assert!(shown(cx, "mobile-reader-archive"));
    assert!(shown(cx, "mobile-reader-trash"));
    // The same message as though in the Trash: Delete, which asks first.
    view.update(cx, |this, cx| {
        if let Some(mut m) = this.messages.find_mut(&id) {
            m.folder = Folder::Trash;
        }
        cx.notify();
    });
    assert!(!shown(cx, "mobile-reader-trash"));
    let delete = bounds(cx, "mobile-reader-delete");
    cx.simulate_click(delete.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(view.read_with(cx, |this, _| matches!(this.modal, Some(Modal::Erase(_)))));
}

#[gpui::test]
fn previous_at_the_first_message_does_nothing(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id.clone()), cx);
    settle(cx);
    let before = view.read_with(cx, |this, _| this.mobile.push_anim);
    let prev = bounds(cx, "mobile-reader-prev");
    cx.simulate_click(prev.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.selected.as_deref(), Some(id.as_str()));
        assert_eq!(
            this.mobile.push_anim, before,
            "the open message slid in again"
        );
    });
}

#[gpui::test]
fn selecting_from_a_message_goes_back_to_the_list(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::StartSelecting(id), cx);
    assert_eq!(screen(&view, cx), Screen::List);
    assert!(shown(cx, "mobile-selection-bar"));
}

#[gpui::test]
fn a_narrow_tablet_shows_one_screen_as_the_desktop_does(cx: &mut TestAppContext) {
    // Narrower than the desktop's breakpoint, the message beside the list
    // would be narrower than a reader may be.
    let (view, cx) = phone((800., 1000.), cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id), cx);
    assert!(
        shown(cx, "mobile-reader-back"),
        "the message covers the list"
    );
}

#[gpui::test]
fn compact_rows_drop_the_preview(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    let row = format!("mobile-row-{id}");
    let row: &'static str = Box::leak(row.into_boxed_str());
    assert_eq!(bounds(cx, row).size.height, px(list::ROW));
    act(
        &view,
        Action::Organize(super::super::organize::OrgAction::SetDensity(
            crate::manage::organize::Density::Compact,
        )),
        cx,
    );
    assert_eq!(bounds(cx, row).size.height, px(list::COMPACT_ROW));
}

#[gpui::test]
fn settings_switches_and_fields_take_a_fingertip(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    view.update_in(cx, |this, w, cx| this.mobile_open_settings(w, cx));
    act(&view, Action::SettingsPage(Page::Reading), cx);
    assert!(shown(cx, "settings-page"));
    touchable(cx, "link-warnings");
    // Tapped, it flips, its knob sliding as every switch's does.
    let warn = view.read_with(cx, |this, _| this.links.warn);
    let switch = bounds(cx, "link-warnings");
    cx.simulate_click(switch.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.links.warn, !warn);
        assert_eq!(this.switch_id.as_deref(), Some("link-warnings"));
    });
}

#[gpui::test]
fn deleting_a_calendar_asks_first(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let delete = MailApp::ask(
        "Delete Calendar?",
        "Gone.".into(),
        "Delete",
        Action::Calendar(calendar_views::CalAction::Close),
    );
    act(&view, delete, cx);
    assert!(view.read_with(cx, |this, _| matches!(this.modal, Some(Modal::Confirm(_)))));
    assert!(shown(cx, "confirm-body"));
    touchable(cx, "confirm-ok");
    // Cancel leaves it be.
    act(&view, Action::Close, cx);
    assert!(view.read_with(cx, |this, _| this.modal.is_none()));
    // Confirming runs it (here, opening Settings, to be seen).
    act(
        &view,
        MailApp::ask("Open?", String::new(), "Open", Action::Settings),
        cx,
    );
    let ok = bounds(cx, "confirm-ok");
    cx.simulate_click(ok.center(), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(screen(&view, cx), Screen::Settings);
}

#[gpui::test]
fn a_phones_month_is_days_a_fingertip_can_open(cx: &mut TestAppContext) {
    use calendar_views::{AppView, CalAction, CalendarView};
    let (view, cx) = phone(PHONE, cx);
    // A calendar server (out of reach: nothing is read), so the page shows
    // its views rather than the form to add one.
    view.update(cx, |this, _| {
        let server = crate::sync::caldav::Server {
            url: "http://127.0.0.1:9".into(),
            user: "ana".into(),
            ..Default::default()
        };
        this.backend
            .store
            .set_preference("calendar_server", &serde_json::to_string(&server).unwrap())
            .unwrap();
    });
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    act(
        &view,
        Action::Calendar(CalAction::View(CalendarView::Month)),
        cx,
    );
    let today = chrono::Local::now().date_naive();
    let name: &'static str = Box::leak(format!("month-{today}").into_boxed_str());
    let cell = bounds(cx, name);
    assert!(cell.size.height >= px(TOUCH), "{cell:?}");
    assert!(
        cell.right() <= px(PHONE.0),
        "the month fits the screen: {cell:?}"
    );
    cx.simulate_click(cell.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.cal.view, CalendarView::Day);
        assert_eq!(this.cal.anchor, today);
    });
}

/// Add Account's services fit a tall phone or an open folding phone
/// without scrolling into nothing, and a shorter screen scrolls just far
/// enough to show the last of them.
#[gpui::test]
fn add_account_scrolls_only_as_far_as_its_services(cx: &mut TestAppContext) {
    for (size_, fits) in [
        ((411., 960.), true),
        ((882., 840.), true),
        ((904., 832.), true),
        ((390., 844.), false),
    ] {
        let (view, cx) = phone(size_, cx);
        act(&view, Action::Connect, cx);
        settle(cx);
        let max = view.read_with(cx, |this, _| this.modal_scroll.max_offset().y);
        let body = view.read_with(cx, |this, _| this.modal_scroll.bounds());
        let last = bounds(cx, "service-Other");
        // The content's padding below the last link.
        let overflow = (last.bottom() + px(16.) - body.bottom()).max(px(0.));
        assert!(
            (max - overflow).abs() <= px(1.),
            "{size_:?}: scrolls {max:?} for {overflow:?} of content below"
        );
        if fits {
            assert_eq!(max, px(0.), "{size_:?}: everything fits");
        }
    }
}

/// Settings' list keeps every mailbox above About: the rows' card used to
/// shrink in the scrolling list and cut its last rows off.
#[gpui::test]
fn settings_lists_every_mailbox_above_about(cx: &mut TestAppContext) {
    for size_ in [PHONE, TABLET] {
        let (view, cx) = phone(size_, cx);
        act(&view, Action::Settings, cx);
        if size_ == PHONE {
            view.update(cx, |this, _| this.mobile.settings_page = false);
        }
        settle(cx);
        let ids = view.read_with(cx, |this, _| {
            this.accounts
                .iter()
                .map(|a| a.id.clone())
                .collect::<Vec<_>>()
        });
        let about = bounds(cx, "mobile-settings-about");
        let add = bounds(cx, "mobile-settings-add-account");
        assert!(
            add.bottom() <= about.top(),
            "{size_:?}: {add:?} runs into {about:?}"
        );
        assert!(
            add.size.height >= px(TOUCH),
            "{size_:?}: Add Account is cut: {add:?}"
        );
        for id in ids {
            let name: &'static str =
                Box::leak(format!("mobile-settings-account-{id}").into_boxed_str());
            let row = bounds(cx, name);
            assert!(
                row.size.height >= px(TOUCH),
                "{size_:?}: {name} is cut: {row:?}"
            );
            assert!(row.bottom() <= add.top() + px(1.));
        }
    }
}

/// Settings opening beside its list on a wide screen brings the list in
/// from the leading edge and the page from the trailing one, rather than
/// sliding the whole screen in from the right.
#[gpui::test]
fn settings_beside_its_list_comes_in_from_both_sides(cx: &mut TestAppContext) {
    let (view, cx) = phone(TABLET, cx);
    view.update_in(cx, |this, w, cx| this.mobile_push(Action::Settings, w, cx));
    frame(cx);
    assert_eq!(screen(&view, cx), Screen::Settings);
    view.read_with(cx, |this, _| {
        assert_eq!(this.mobile_pane_slide(), Some(Some(SplitPane::Both)));
    });
    // Partway: the screen stays put, the list is still coming from the left.
    cx.executor().advance_clock(PUSH / 4);
    frame(cx);
    assert_eq!(
        cx.debug_bounds("mobile-screen").map(|b| b.origin),
        Some(point(px(0.), px(0.))),
        "the whole screen moved"
    );
    let list = cx.debug_bounds("mobile-settings-list").expect("the list");
    assert!(
        list.left() < px(0.),
        "the list comes from the left: {list:?}"
    );
    settle(cx);
    let list = bounds(cx, "mobile-settings-list");
    assert!(list.left() >= px(0.));
    // Another page moves only the page's column.
    act(&view, Action::SettingsPage(Page::Reading), cx);
    view.update(cx, |this, cx| this.mobile_pushed(cx));
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.mobile_pane_slide(), Some(Some(SplitPane::Reader)));
    });
}

/// Beside the list on an open folding phone, the reader's controls row
/// shows icons where its labels don't fit, and stays inside the reader.
#[gpui::test]
fn email_controls_fit_beside_the_list_on_a_folding_phone(cx: &mut TestAppContext) {
    for size_ in [(904., 832.), (1024., 768.), (1366., 1024.)] {
        let (view, cx) = phone(size_, cx);
        let id = first_message(&view, cx);
        act(&view, Action::Select(id.clone()), cx);
        view.update(cx, |this, cx| {
            // An HTML email, so every control shows.
            if let Some(mut m) = this.messages.find_mut(&id) {
                m.html = "<p>Hello</p>".into();
            }
            cx.notify();
        });
        settle(cx);
        let reader = bounds(cx, "mobile-reader");
        let remote = bounds(cx, "toggle-email-remote");
        assert!(
            remote.right() <= reader.right() + px(0.5),
            "{size_:?}: remote images at {remote:?} past the reader {reader:?}"
        );
        let plain = bounds(cx, "show-plain");
        let labelled = plain.size.width > px(TOUCH);
        if size_.0 < 1000. {
            assert!(!labelled, "{size_:?}: labels don't fit beside the list");
        } else if size_.0 > 1300. {
            assert!(labelled, "{size_:?}: a wide tablet keeps the labels");
        }
    }
}

/// An email file opened in Picacho (an .eml from Files, say) covers a
/// phone's screen in its one window, rather than opening a window of its
/// own no one would see: its bars inside the safe area, its answers within
/// a thumb's reach. A reply covers it; Back closes the reply, then it.
#[gpui::test]
fn an_email_file_covers_a_phone_until_closed(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    let dir = crate::sys::temp_dir().join(format!("picacho-file-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let eml = dir.join("note.eml");
    crate::sys::fs::write(
        &eml,
        "From: Ana <ana@example.com>\r\nTo: bo@example.com\r\nSubject: From a file\r\n\r\nHello from a file.\r\n",
    )
    .unwrap();
    let before = screen(&view, cx);
    view.update_in(cx, |this, w, cx| this.open_eml_file(&eml, w, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |this, _| this.mobile.mail_file.is_some()));
    // Shown over the screen it was opened on, which stays beneath.
    assert_eq!(screen(&view, cx), before);
    let layer = bounds(cx, "mobile-file");
    assert_eq!(layer.size, size(px(PHONE.0), px(PHONE.1)));
    let bar = bounds(cx, "mobile-file-bar");
    assert!(bar.top() <= px(0.5) && bar.size.height >= px(NOTCH.top + TOUCH - 0.5));
    let actions = bounds(cx, "mobile-file-actions");
    assert!(actions.bottom() >= px(PHONE.1 - 0.5), "{actions:?}");
    assert!(shown(cx, "message-file"));
    for control in [
        "mobile-file-close",
        "mobile-file-reply",
        "mobile-file-reply-all",
        "mobile-file-forward",
    ] {
        touchable(cx, control);
    }
    // Reply: a composer over it, answering the file's sender.
    let reply = bounds(cx, "mobile-file-reply");
    cx.simulate_click(reply.center(), Modifiers::none());
    settle(cx);
    let (to, subject) = view.read_with(cx, |this, cx| {
        let draft = &this
            .mobile_composer(cx)
            .expect("a reply is open")
            .read(cx)
            .draft;
        (draft.to.clone(), draft.subject.clone())
    });
    assert!(to.contains("ana@example.com"), "{to}");
    assert!(subject.starts_with("Re:"), "{subject}");
    // Back lets go of the keyboard, closes the reply (keeping its draft),
    // then the file.
    for _ in 0..2 {
        if view.read_with(cx, |this, cx| this.mobile_composer(cx).is_some()) {
            view.update_in(cx, |this, w, cx| this.close(w, cx));
            cx.run_until_parked();
        }
    }
    assert!(view.read_with(cx, |this, cx| this.mobile_composer(cx).is_none()));
    assert!(view.read_with(cx, |this, _| this.mobile.mail_file.is_some()));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert!(view.read_with(cx, |this, _| this.mobile.mail_file.is_none()));
    assert!(!shown(cx, "mobile-file"));
    assert_eq!(screen(&view, cx), before);
    crate::sys::fs::remove_dir_all(&dir).unwrap();
}

/// The command palette has a button of its own on a touch screen, on the
/// mailboxes and on the list: tapped, it opens with rows a fingertip tall,
/// fitting above the keyboard, and key hints only for a hardware keyboard.
#[gpui::test]
fn a_tap_opens_the_command_palette(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    assert_eq!(screen(&view, cx), Screen::List);
    touchable(cx, "mobile-palette");
    let button = bounds(cx, "mobile-palette");
    cx.simulate_click(button.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(this.palette.open));
    touchable(cx, "palette-row-0");
    assert!(!shown(cx, "palette-hints"), "no keys to hint at");
    // With the keyboard up, the panel stays above it.
    view.update(cx, |this, cx| {
        this.mobile.fake_insets = Some(Insets {
            keyboard: 336.,
            ..NOTCH
        });
        cx.notify();
    });
    let panel = bounds(cx, "palette");
    assert!(panel.top() >= px(NOTCH.top), "{panel:?}");
    assert!(panel.bottom() <= px(PHONE.1 - 336.), "{panel:?}");
    // A hardware keyboard: its hints too.
    view.update(cx, |this, cx| {
        this.mobile.fake_hardware_keyboard = Some(true);
        cx.notify();
    });
    assert!(shown(cx, "palette-hints"));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    view.read_with(cx, |this, _| assert!(!this.palette.open));

    // From the mailboxes too.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_eq!(screen(&view, cx), Screen::Mailboxes);
    let button = bounds(cx, "mobile-palette");
    cx.simulate_click(button.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(this.palette.open));
}

/// Settings offers Keyboard Shortcuts on a tablet with a hardware
/// keyboard, and not on a phone or without one; a key only a hardware
/// keyboard sends shows there is one before the system says.
#[gpui::test]
fn a_tablet_with_a_keyboard_offers_keyboard_shortcuts(cx: &mut TestAppContext) {
    let (view, cx) = phone(TABLET, cx);
    view.update(cx, |this, cx| {
        this.mobile.fake_hardware_keyboard = Some(false);
        cx.notify();
    });
    act(&view, Action::Settings, cx);
    assert!(shown(cx, "mobile-settings-list"));
    assert!(!shown(cx, "mobile-settings-shortcuts"));

    view.update(cx, |this, cx| {
        this.mobile.fake_hardware_keyboard = Some(true);
        cx.notify();
    });
    touchable(cx, "mobile-settings-shortcuts");
    act(&view, Action::SettingsPage(Page::Shortcuts), cx);
    view.read_with(cx, |this, _| assert_eq!(this.page, Page::Shortcuts));
    // Its controls take a fingertip; the file has no editor to open in.
    touchable(cx, "shortcut-reply");
    assert!(!shown(cx, "open-shortcuts"));

    // Not on a phone, keyboard or not.
    cx.simulate_resize(size(px(PHONE.0), px(PHONE.1)));
    view.update_in(cx, |this, w, cx| {
        this.handle(Action::SettingsPage(Page::General), w, cx);
        this.mobile.settings_page = false;
        this.mobile.settings_last = Some(Page::General);
    });
    assert!(shown(cx, "mobile-settings-list"));
    assert!(!shown(cx, "mobile-settings-shortcuts"));
}

#[gpui::test]
fn a_key_only_a_hardware_keyboard_sends_shows_there_is_one(cx: &mut TestAppContext) {
    let (view, cx) = phone(TABLET, cx);
    view.read_with(cx, |this, _| {
        assert!(!this.hardware_keyboard());
        assert!(!this.shows_shortcuts());
    });
    view.update_in(cx, |this, w, cx| w.focus(&this.focus, cx));
    // Typed text could be a software keyboard's.
    cx.simulate_keystrokes("a");
    settle(cx);
    view.read_with(cx, |this, _| assert!(!this.hardware_keyboard()));
    cx.simulate_keystrokes("f13");
    settle(cx);
    view.read_with(cx, |this, _| {
        assert!(this.hardware_keyboard());
        assert!(this.shows_shortcuts());
    });
}

/// The desktop's preview of a phone reaches no security keys (it has no
/// USB or NFC of a phone's): Settings → Encryption leaves them out.
#[gpui::test]
fn security_keys_are_left_out_of_the_desktops_preview(cx: &mut TestAppContext) {
    let (view, cx) = phone(TABLET, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Encryption), cx);
    assert!(shown(cx, "settings-page"));
    assert!(!shown(cx, "security-key-pin"));
    assert!(!shown(cx, "security-keys-find"));
    view.read_with(cx, |this, _| assert!(!this.security_keys_available()));
}

/// A phone reaches security keys plugged in or held to it: Settings →
/// Encryption lists them, without the PKCS#11 module's field (a phone
/// loads none; PIV cards are read themselves).
#[gpui::test]
fn a_phone_offers_security_keys_without_modules(cx: &mut TestAppContext) {
    let (view, cx) = phone(PHONE, cx);
    view.update(cx, |this, cx| {
        this.mobile.fake_phone_keys = Some(true);
        cx.notify();
    });
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Encryption), cx);
    assert!(shown(cx, "security-key-pin"));
    touchable(cx, "security-keys-find");
    assert!(shown(cx, "security-keys-add-token"));
    assert!(!shown(cx, "security-key-module"));
    // Nothing is waited for: no prompt over the screen.
    assert!(!shown(cx, "security-key-prompt"));
    view.update(cx, |this, cx| {
        this.hw.waiting = Some(crate::sync::phone_cards::Waiting::PlugIn);
        cx.notify();
    });
    assert!(shown(cx, "security-key-prompt"));
    touchable(cx, "security-key-prompt-cancel");
    act(
        &view,
        Action::SecurityKey(super::super::security_keys::SecurityKeyAction::CancelWait),
        cx,
    );
}

/// On a tablet a new message takes the reader's place beside the list, as
/// the desktop's docked composer does; its button covers the screen with
/// it, and back. A phone's covers the screen, with no such button.
#[gpui::test]
fn a_tablet_writes_beside_the_list(cx: &mut TestAppContext) {
    let (view, cx) = phone(TABLET, cx);
    act(&view, Action::Compose, cx);
    let panel = bounds(cx, "compose-panel");
    assert!(shown(cx, "mobile-list"), "the list stays");
    assert!(
        panel.left() >= px(SPLIT_LIST - 0.5) && panel.right() <= px(TABLET.0 + 0.5),
        "beside the list: {panel:?}"
    );
    touchable(cx, "compose-full-screen");
    let full = bounds(cx, "compose-full-screen");
    cx.simulate_click(full.center(), Modifiers::none());
    cx.run_until_parked();
    let panel = bounds(cx, "compose-panel");
    assert_eq!(panel.size, size(px(TABLET.0), px(TABLET.1)));
    // And back beside the list.
    let back = bounds(cx, "compose-full-screen");
    cx.simulate_click(back.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(bounds(cx, "compose-panel").left() >= px(SPLIT_LIST - 0.5));
    // Back closes it, keeping the draft, and the reader's place is empty.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    settle(cx);
    view.read_with(cx, |this, cx| assert!(this.mobile_composer(cx).is_none()));

    let (view, cx) = phone(PHONE, cx);
    act(&view, Action::Compose, cx);
    assert_eq!(
        bounds(cx, "compose-panel").size,
        size(px(PHONE.0), px(PHONE.1))
    );
    assert!(!shown(cx, "compose-full-screen"));
    let _ = view;
}

/// On a tablet with room, an editor opens beside Calendar, Tasks or
/// Contacts, the view keeping the rest of the screen; upright on a small
/// tablet, and on a phone, it covers the screen.
#[gpui::test]
fn a_tablet_edits_beside_the_view(cx: &mut TestAppContext) {
    use calendar_views::{AppView, CalAction};
    for (size_, beside) in [
        ((1366., 1024.), true),
        (TABLET, true),
        ((768., 1024.), false),
    ] {
        let (view, cx) = phone(size_, cx);
        act(
            &view,
            Action::Calendar(CalAction::Open(AppView::Contacts)),
            cx,
        );
        act(&view, Action::NewContact, cx);
        settle(cx);
        let editor = bounds(cx, "contact-editor-panel");
        if beside {
            let contacts = bounds(cx, "mobile-contacts");
            assert!(
                contacts.right() <= editor.left() + px(0.5),
                "{size_:?}: Contacts {contacts:?} beside the editor {editor:?}"
            );
            assert!(editor.right() <= px(size_.0 + 0.5));
            assert!(editor.size.width < px(size_.0 / 2.));
        } else {
            assert_eq!(editor.size, size(px(size_.0), px(size_.1)), "{size_:?}");
        }
        // Back closes it, leaving the view.
        view.update(cx, |this, _| this.mobile.keyboard_for = None);
        view.update_in(cx, |this, w, cx| this.close(w, cx));
        settle(cx);
        view.read_with(cx, |this, _| assert!(this.contact_editing.is_none()));
        assert_eq!(
            screen(&view, cx),
            Screen::AppView(AppView::Contacts),
            "{size_:?}"
        );
    }
}

/// A tablet's calendar is the desktop's: a week's seven columns side by
/// side rather than scrolling sideways, and 4 Weeks offered. A phone's
/// keeps its own.
#[gpui::test]
fn a_tablet_lays_the_calendar_out_as_the_desktop(cx: &mut TestAppContext) {
    use calendar_views::{AppView, CalAction, CalendarView};
    for (size_, compact) in [(TABLET, false), ((768., 1024.), false), (PHONE, true)] {
        let (view, cx) = phone(size_, cx);
        // A calendar server out of reach, so the views show.
        view.update(cx, |this, _| {
            let server = crate::sync::caldav::Server {
                url: "http://127.0.0.1:9".into(),
                user: "ana".into(),
                ..Default::default()
            };
            this.backend
                .store
                .set_preference("calendar_server", &serde_json::to_string(&server).unwrap())
                .unwrap();
        });
        act(
            &view,
            Action::Calendar(CalAction::Open(AppView::Calendar)),
            cx,
        );
        act(
            &view,
            Action::Calendar(CalAction::View(CalendarView::Week)),
            cx,
        );
        settle(cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.calendar_compact(), compact, "{size_:?}")
        });
        assert!(shown(cx, "calendar-time-grid"));
        assert_eq!(shown(cx, "calendar-week-scroll"), compact, "{size_:?}");
        if !compact {
            let grid = bounds(cx, "calendar-time-grid");
            assert!(grid.right() <= px(size_.0), "{size_:?}: {grid:?}");
        }
    }
}

/// A tablet's Tasks keep their rail beside the tasks, with fingertip rows,
/// as a wide window does; a phone's choices sit above them.
#[gpui::test]
fn a_tablet_keeps_the_tasks_rail(cx: &mut TestAppContext) {
    use calendar_views::{AppView, CalAction};
    for (size_, rail) in [(TABLET, true), (PHONE, false)] {
        let (view, cx) = phone(size_, cx);
        act(&view, Action::Calendar(CalAction::Open(AppView::Tasks)), cx);
        assert_eq!(shown(cx, "tasks-rail"), rail, "{size_:?}");
        if rail {
            touchable(cx, "tasks-filter-0");
        }
        let _ = view;
    }
}

/// Reading a message aloud on a phone: the player sits above the
/// message's bar, its controls a fingertip's size.
#[gpui::test]
fn the_read_aloud_player_sits_above_the_bar(cx: &mut TestAppContext) {
    use super::super::read_aloud::ReadAloudAction;
    let (view, cx) = phone(PHONE, cx);
    let id = first_message(&view, cx);
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::ReadAloud(ReadAloudAction::Message(id)), cx);
    let started = web_time::Instant::now();
    loop {
        cx.run_until_parked();
        let playing = view.update(cx, |this, cx| {
            this.read_aloud_changed(cx);
            this.read_aloud.status.state == crate::manage::speech::State::Playing
        });
        if playing {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(5));
        crate::sys::thread::sleep(Duration::from_millis(5));
    }
    let player = bounds(cx, "read-aloud-bar");
    let bar = bounds(cx, "mobile-reader-toolbar");
    assert!(player.bottom() <= bar.top(), "{player:?} over {bar:?}");
    for control in ["read-aloud-previous", "read-aloud-next", "read-aloud-close"] {
        touchable(cx, control);
    }
}
