//! Settings' search (`settings_search`): what it finds and in what order,
//! the field above the pages, results in place of a page, and a result
//! opening its page with the setting marked and in view.
use super::settings_search::{Entry, FindAction, Kind, Piece, entries, matching};
use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

fn entry(page: Page, place: &str, group: &str, title: &str, caption: &str) -> Entry {
    Entry {
        page,
        place: place.into(),
        group: group.into(),
        title: title.into(),
        caption: caption.into(),
        near: String::new(),
        under: String::new(),
        tab: None,
        kind: Kind::Setting,
    }
}

fn titles(entries: &[Entry], query: &str) -> Vec<String> {
    matching(entries, query)
        .into_iter()
        .map(|e| e.title.clone())
        .collect()
}

#[test]
fn every_word_must_be_found_and_the_name_counts_most() {
    let entries = vec![
        entry(
            Page::Privacy,
            "Privacy",
            "App lock",
            "Lock Picacho",
            "Asks for a passcode when Picacho opens.",
        ),
        entry(
            Page::General,
            "General",
            "Background",
            "Keep running in the background",
            "Checks for mail and notifies.",
        ),
        entry(
            Page::Privacy,
            "Privacy",
            "",
            "Hide mail outside Picacho",
            "Notifications say how many.",
        ),
        Entry::page(Page::Network, "Network".into()),
    ];
    // In a name before in a description.
    assert_eq!(
        titles(&entries, "notif"),
        [
            "Hide mail outside Picacho",
            "Keep running in the background"
        ]
    );
    // Every word, wherever it is: the group's and page's names count.
    assert_eq!(titles(&entries, "privacy lock"), ["Lock Picacho"]);
    assert_eq!(
        titles(&entries, "background mail"),
        ["Keep running in the background"]
    );
    assert!(titles(&entries, "lock nowhere").is_empty());
    // Pages by their names.
    assert_eq!(titles(&entries, "netw"), ["Network"]);
    // Nothing typed finds nothing.
    assert!(titles(&entries, "   ").is_empty());
}

#[test]
fn matching_ignores_case_and_accents() {
    let entries = vec![
        entry(Page::General, "Général", "", "Thème", ""),
        entry(Page::General, "General", "", "Other", ""),
    ];
    assert_eq!(titles(&entries, "THEME"), ["Thème"]);
    assert_eq!(titles(&entries, "general theme"), ["Thème"]);
}

#[test]
fn a_word_starting_the_name_comes_before_one_inside_it() {
    let entries = vec![
        entry(Page::General, "General", "", "Unread count on app icon", ""),
        entry(Page::General, "General", "", "Count", ""),
        entry(Page::General, "General", "", "Recount", ""),
    ];
    assert_eq!(
        titles(&entries, "count"),
        ["Count", "Unread count on app icon", "Recount"]
    );
}

/// Types into Settings' search field.
fn search(view: &Entity<MailApp>, query: &str, cx: &mut VisualTestContext) {
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.settings_find.input, query.to_owned(), w, cx)
    });
    cx.run_until_parked();
    frame(cx);
}

#[gpui::test]
fn settings_finds_settings_on_every_page_and_opens_the_one_chosen(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.simulate_resize(size(px(1200.), px(800.)));
    act(&view, Action::Settings, cx);
    frame(cx);
    assert!(cx.debug_bounds("settings-search").is_some(), "the field");
    assert!(cx.debug_bounds("settings-page").is_some());

    // Every page is searched, not only the one open, accounts' too.
    let index = view.update_in(cx, |this, _, cx| this.settings_index(cx));
    let on = |page: Page| {
        index
            .iter()
            .filter(|e| e.page == page && e.kind != Kind::Page)
            .count()
    };
    assert!(on(Page::General) > 0);
    assert!(on(Page::Privacy) > 0);
    assert!(on(Page::Reading) > 0);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    assert!(on(Page::Account(work.clone())) > 0);
    assert!(
        index
            .iter()
            .any(|e| e.title == t!("settings-check-for-new-mail")
                && e.page == Page::Account(work.clone())),
        "an account's own settings"
    );

    // Each setting is in its own group, though Privacy builds every
    // group's rows before the groups.
    let group_of = |title: String| {
        index
            .iter()
            .find(|e| e.kind == Kind::Setting && e.title == title)
            .map(|e| e.group.clone())
    };
    assert_eq!(
        group_of(t!("sender-pictures-icons").into()),
        Some(t!("bimi-senders").into())
    );
    assert_eq!(
        group_of(t!("bimi-check-senders-when-messages-open").into()),
        Some(t!("bimi-senders").into())
    );
    assert_eq!(
        group_of(t!("applock-hide-mail-outside-picacho").into()),
        Some(t!("applock-notifications-widgets").into())
    );

    // Results in place of the page, found on a page that isn't open.
    search(&view, "hide mail outside", cx);
    assert!(cx.debug_bounds("settings-page").is_none());
    assert!(cx.debug_bounds("settings-search-page").is_some());
    assert!(cx.debug_bounds("settings-found-0").is_some());

    // Choosing one opens its page with it marked and in view.
    cx.simulate_resize(size(px(1000.), px(420.)));
    view.update_in(cx, |this, w, cx| {
        this.handle(Action::SettingsSearch(FindAction::OpenFirst), w, cx)
    });
    for _ in 0..3 {
        frame(cx);
        cx.run_until_parked();
    }
    view.read_with(cx, |this, cx| {
        assert_eq!(this.page, Page::Privacy);
        assert!(!this.settings_find.searching(cx), "the field emptied");
        assert!(!this.settings_find.reveal.get(), "revealed once");
    });
    let page = view.read_with(cx, |this, _| this.settings_scroll.bounds());
    let marked = cx
        .debug_bounds("settings-marked")
        .expect("the setting marked");
    assert!(
        marked.top() >= page.top() && marked.bottom() <= page.bottom(),
        "{marked:?} in {page:?}"
    );

    // Another page lets go of the mark.
    act(&view, Action::SettingsPage(Page::General), cx);
    act(&view, Action::SettingsPage(Page::Privacy), cx);
    frame(cx);
    assert!(cx.debug_bounds("settings-marked").is_none());

    // Nothing found says so; emptying the field shows the page again.
    search(&view, "zzqx nothing like it", cx);
    assert!(cx.debug_bounds("settings-search-heading").is_some());
    assert!(cx.debug_bounds("settings-found-0").is_none());
    act(&view, Action::SettingsSearch(FindAction::Clear), cx);
    frame(cx);
    assert!(cx.debug_bounds("settings-page").is_some());
}

#[gpui::test]
fn settings_search_fits_narrow_windows(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    act(&view, Action::Settings, cx);
    for (width, height) in [(1440., 1000.), (640., 480.), (360., 320.)] {
        cx.simulate_resize(size(px(width), px(height)));
        search(&view, "mail", cx);
        let panel = cx.debug_bounds("modal-panel").unwrap();
        let field = cx.debug_bounds("settings-search").unwrap();
        assert!(field.left() >= panel.left() && field.right() <= panel.right());
        let first = cx.debug_bounds("settings-found-0").unwrap();
        assert!(first.left() >= panel.left() && first.right() <= panel.right());
        assert!(first.top() < panel.bottom());
    }
}

fn text(text: &str, group: &str, under: Option<&str>) -> Piece {
    Piece::Text {
        text: text.into(),
        group: Some(group.into()),
        under: under.map(Into::into),
        tab: None,
        choice: false,
    }
}

fn setting(title: &str, caption: &str, group: &str) -> Piece {
    Piece::Setting {
        title: title.into(),
        caption: caption.into(),
        group: Some(group.into()),
        under: None,
        tab: None,
    }
}

#[test]
fn a_pages_text_goes_with_the_setting_it_belongs_to() {
    // As `settings_group(t!(group), rows)` with `setting_row(t!(name),
    // t!(caption), button)` builds them: the group's name, the setting's
    // name and caption, its button's label, then the setting itself.
    let pieces = vec![
        text("Background", "Background", None),
        text("Keep running", "Background", None),
        text("Checks for mail.", "Background", None),
        text("Run Now", "Background", None),
        setting("Keep running", "Checks for mail.", "Background"),
        text("Learn more", "Background", None),
        text("Sound", "Background", None),
        setting("Sound", "", "Background"),
        text("Run Now", "Background", None),
        text("Dropbox", "Background", Some("Proxy")),
    ];
    let found = entries(&Page::General, "General", &pieces);
    let shown: Vec<(&str, Kind, &str, &str)> = found
        .iter()
        .map(|e| (e.title.as_str(), e.kind, e.near.as_str(), e.under.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            ("Run Now", Kind::Text, "Keep running", ""),
            ("Keep running", Kind::Setting, "", ""),
            ("Learn more", Kind::Text, "Keep running", ""),
            ("Sound", Kind::Setting, "", ""),
            ("Dropbox", Kind::Text, "Sound", "Proxy"),
        ],
        "names, captions and groups once; the same text in a group once"
    );
}

#[gpui::test]
fn settings_finds_what_another_setting_shows_and_marks_that_one(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.simulate_resize(size(px(1200.), px(800.)));
    view.update_in(cx, |this, _, cx| {
        this.junk.settings.enabled = false;
        cx.notify();
    });
    act(&view, Action::Settings, cx);
    frame(cx);

    // Shown only while the junk filter is on, which it isn't.
    search(&view, t!("junk-sensitivity"), cx);
    let first = view.update_in(cx, |this, _, cx| {
        let index = this.settings_index(cx);
        matching(&index, &this.settings_find.query(cx))
            .first()
            .map(|e| (*e).clone())
    });
    let first = first.expect("found");
    assert_eq!(first.title, t!("junk-sensitivity"));
    assert_eq!(first.under, t!("junk-filter-on-this-computer"));
    assert!(cx.debug_bounds("settings-found-0").is_some());

    // Opening it marks the setting that shows it, and says so.
    view.update_in(cx, |this, w, cx| {
        this.handle(Action::SettingsSearch(FindAction::OpenFirst), w, cx)
    });
    for _ in 0..3 {
        frame(cx);
        cx.run_until_parked();
    }
    view.read_with(cx, |this, _| {
        assert_eq!(this.page, Page::Organizing);
        let mark = this.settings_find.mark.clone().expect("marked");
        assert_eq!(mark.setting, t!("junk-filter-on-this-computer"));
        assert!(
            this.status.contains(t!("junk-sensitivity")),
            "{}",
            this.status
        );
    });
    assert!(cx.debug_bounds("settings-marked").is_some());
}

#[gpui::test]
fn settings_finds_buttons_and_other_subtabs(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.simulate_resize(size(px(1200.), px(800.)));
    act(&view, Action::Settings, cx);
    frame(cx);
    let index = view.update_in(cx, |this, _, cx| this.settings_index(cx));

    // A button shown only while the app lock is on.
    let lock_now = index
        .iter()
        .find(|e| e.title == t!("applock-lock-now"))
        .expect("Lock Now");
    assert_eq!(lock_now.kind, Kind::Text);
    assert_eq!(lock_now.page, Page::Privacy);
    assert_eq!(lock_now.under, t!("applock-lock-picacho"));

    // A button on Developer's Logs, which isn't the subtab shown.
    let refresh = index
        .iter()
        .find(|e| e.title == t!("developer-refresh-logs") && e.page == Page::Developer)
        .expect("Refresh")
        .clone();
    assert_eq!(refresh.tab, Some(super::diagnostics::DevTab::Logs));
    assert_eq!(refresh.near, t!("developer-logs"));
    act(
        &view,
        Action::SettingsSearch(FindAction::Open(Box::new(refresh))),
        cx,
    );
    for _ in 0..3 {
        frame(cx);
        cx.run_until_parked();
    }
    view.read_with(cx, |this, _| {
        assert_eq!(this.page, Page::Developer);
        assert_eq!(this.developer_tab(), super::diagnostics::DevTab::Logs);
    });
    assert!(cx.debug_bounds("settings-marked").is_some());

    // Nothing is noted, nor heard, once gathering is done.
    assert!(!super::settings_search::gathering());
}
