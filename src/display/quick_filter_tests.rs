//! The Quick Filter bar in the window (`quick_filter`): shown and hidden
//! (and kept so), its toggles combined, Contacts from the address book,
//! Tags and the tags picked, the text in its scopes (the downloaded text
//! through the index), pinned from one mailbox to the next or not, the
//! View menu's single filters, and a tab's filters kept with it.
use super::quick_filter::{Filter, QuickAction, Scope};
use super::tabs::TabAction;
use super::tests::{act, frame, open, store};
use super::*;
use std::prelude::v1::test;

/// A store with one account whose inbox has four messages:
/// - Ana's: unread, starred, with an attachment, labeled Work;
/// - Bo's: unread, about lunch, to the team;
/// - Cy's: labeled Home, its text (downloaded) about a wombat;
/// - Di's: read, nothing else.
fn quick_store() -> (Arc<Store>, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "me@example.com".into();
    store.save_account(&a).unwrap();
    let mail = |key: &str, from: &str, subject: &str, date: i64| Mail {
        id: format!("{}:{key}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: from.into(),
        sender: key.to_owned().into(),
        to: "me@example.com".into(),
        subject: subject.into(),
        snippet: "Hello there".into(),
        message_id: format!("<{key}@x>"),
        date,
        ..Mail::default()
    };
    let mut ana = mail("ana", "ana@example.com", "Quarterly plan", 1_700_000_400);
    ana.unread = true;
    ana.starred = true;
    ana.has_attachments = true;
    ana.set_labels(vec!["Work".into()]);
    let mut bo = mail("bo", "bo@example.org", "Lunch plans", 1_700_000_300);
    bo.unread = true;
    bo.to = "team@example.com".into();
    let mut cy = mail("cy", "cy@example.net", "Field notes", 1_700_000_200);
    cy.set_labels(vec!["Home".into()]);
    cy.body = "We saw a wombat near the river.".into();
    let di = mail("di", "di@example.com", "Nothing much", 1_700_000_100);
    store.save_messages(&[ana, bo, cy, di]).unwrap();
    (store, a.id)
}

fn open_quick(
    cx: &mut TestAppContext,
) -> (Entity<MailApp>, &mut VisualTestContext, Arc<Store>, String) {
    let (store, id) = quick_store();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(1000.)));
    cx.run_until_parked();
    frame(cx);
    (view, cx, store, id)
}

fn quick(view: &Entity<MailApp>, action: QuickAction, cx: &mut VisualTestContext) {
    act(view, Action::QuickFilter(action), cx);
    frame(cx);
}

/// The listed messages' senders (their `sender`), in order.
fn listed(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |this, _| {
        this.visible
            .iter()
            .map(|&i| this.messages[i].sender.to_string())
            .collect()
    })
}

fn type_filter(view: &Entity<MailApp>, text: &str, cx: &mut VisualTestContext) {
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.quick.input, text.to_owned(), w, cx);
        // As typing does, whether or not setting the text says so.
        this.quick_typed(cx);
    });
    cx.run_until_parked();
    frame(cx);
}

fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

#[gpui::test]
fn the_bar_shows_combines_its_toggles_and_is_kept(cx: &mut TestAppContext) {
    let (view, cx, store, _) = open_quick(cx);
    assert_eq!(listed(&view, cx), ["ana", "bo", "cy", "di"]);
    assert!(!drawn(cx, "quick-filter-bar"));
    assert!(drawn(cx, "quick-filter-toggle"));

    quick(&view, QuickAction::ToggleBar, cx);
    assert!(drawn(cx, "quick-filter-bar"));
    for toggle in [
        "quick-filter-unread",
        "quick-filter-starred",
        "quick-filter-contacts",
        "quick-filter-attachments",
        "quick-filter-tags",
        "quick-filter-pin",
    ] {
        assert!(drawn(cx, toggle), "{toggle}");
    }
    // Nothing typed: no scopes yet, and nothing to clear.
    assert!(!drawn(cx, "quick-filter-scopes"));
    assert!(!drawn(cx, "quick-filter-clear"));
    // The field has the keyboard, for typing straight away.
    view.update_in(cx, |this, w, cx| {
        assert!(this.quick.input.read(cx).focus_handle(cx).is_focused(w));
    });

    quick(&view, QuickAction::Toggle(Filter::Unread), cx);
    assert_eq!(listed(&view, cx), ["ana", "bo"]);
    assert!(drawn(cx, "quick-filter-clear"));
    quick(&view, QuickAction::Toggle(Filter::Starred), cx);
    assert_eq!(listed(&view, cx), ["ana"]);
    quick(&view, QuickAction::Toggle(Filter::Unread), cx);
    quick(&view, QuickAction::Toggle(Filter::Starred), cx);
    quick(&view, QuickAction::Toggle(Filter::Attachments), cx);
    assert_eq!(listed(&view, cx), ["ana"]);
    // Clicking a toggle turns it off again.
    let at = cx
        .debug_bounds("quick-filter-attachments")
        .unwrap()
        .center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(listed(&view, cx), ["ana", "bo", "cy", "di"]);

    // Nothing passes: the empty list offers to clear them.
    quick(&view, QuickAction::Toggle(Filter::Starred), cx);
    type_filter(&view, "lunch", cx);
    assert!(listed(&view, cx).is_empty());
    assert!(drawn(cx, "empty-list-clear-filters"));
    quick(&view, QuickAction::Clear, cx);
    assert_eq!(listed(&view, cx), ["ana", "bo", "cy", "di"]);
    view.read_with(cx, |this, cx| {
        assert!(MailApp::value(&this.quick.input, cx).is_empty());
        assert!(!this.quick.criteria.active());
    });

    // Shown, kept for the next start; hidden, its filters go.
    store.flush();
    assert!(
        store
            .preference(quick_filter::PREFERENCE)
            .is_some_and(|v| v.contains("\"shown\":true"))
    );
    quick(&view, QuickAction::Toggle(Filter::Unread), cx);
    quick(&view, QuickAction::ToggleBar, cx);
    assert!(!drawn(cx, "quick-filter-bar"));
    assert_eq!(listed(&view, cx), ["ana", "bo", "cy", "di"]);
    store.flush();
    assert!(
        store
            .preference(quick_filter::PREFERENCE)
            .is_some_and(|v| v.contains("\"shown\":false"))
    );
}

#[gpui::test]
fn the_view_menu_shows_one_filter_and_the_header_says_so(cx: &mut TestAppContext) {
    let (view, cx, _, _) = open_quick(cx);
    act(&view, Action::SetFilter(Filter::Unread), cx);
    assert_eq!(listed(&view, cx), ["ana", "bo"]);
    act(&view, Action::SetFilter(Filter::Starred), cx);
    assert_eq!(listed(&view, cx), ["ana"], "only that one");
    // The bar hidden, the header's chip says what's filtered and clears it.
    frame(cx);
    assert!(drawn(cx, "filter-chip"));
    let at = cx.debug_bounds("filter-chip").unwrap().center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(listed(&view, cx), ["ana", "bo", "cy", "di"]);
    frame(cx);
    assert!(!drawn(cx, "filter-chip"));
    // The Filter menu's entries toggle, together.
    act(&view, Action::FilterMenu, cx);
    view.read_with(cx, |this, _| assert!(this.menu.is_some()));
    act(
        &view,
        Action::QuickFilter(QuickAction::Toggle(Filter::Unread)),
        cx,
    );
    act(
        &view,
        Action::QuickFilter(QuickAction::Toggle(Filter::Tags)),
        cx,
    );
    assert_eq!(listed(&view, cx), ["ana"]);
    act(&view, Action::SetFilter(Filter::All), cx);
    assert_eq!(listed(&view, cx), ["ana", "bo", "cy", "di"]);
}

#[gpui::test]
fn contacts_are_senders_in_the_address_book(cx: &mut TestAppContext) {
    let (view, cx, _, _) = open_quick(cx);
    view.update(cx, |this, _| {
        this.backend
            .save_contact(crate::sync::carddav::Card {
                name: "Bo".into(),
                emails: vec!["BO@example.org".into()],
                ..Default::default()
            })
            .unwrap();
    });
    quick(&view, QuickAction::ToggleBar, cx);
    quick(&view, QuickAction::Toggle(Filter::Contacts), cx);
    assert_eq!(listed(&view, cx), ["bo"]);
    // A card added later counts once mail is counted again.
    view.update(cx, |this, cx| {
        this.backend
            .save_contact(crate::sync::carddav::Card {
                name: "Di".into(),
                emails: vec!["di@example.com".into()],
                ..Default::default()
            })
            .unwrap();
        this.load_quick_contacts(cx);
    });
    cx.run_until_parked();
    assert_eq!(listed(&view, cx), ["bo", "di"]);
}

#[gpui::test]
fn tags_are_any_tag_or_those_picked(cx: &mut TestAppContext) {
    let (view, cx, _, _) = open_quick(cx);
    quick(&view, QuickAction::ToggleBar, cx);
    quick(&view, QuickAction::Toggle(Filter::Tags), cx);
    assert_eq!(listed(&view, cx), ["ana", "cy"]);
    assert!(drawn(cx, "quick-filter-tag-row"));
    let choices: Vec<String> = view.read_with(cx, |this, _| {
        this.quick
            .tag_choices
            .iter()
            .map(|c| c.shown.clone())
            .collect()
    });
    assert_eq!(choices, ["Home", "Work"]);
    // Picking Home (the first chip) keeps only its mail.
    let at = cx.debug_bounds("quick-filter-tag-0").unwrap().center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(listed(&view, cx), ["cy"]);
    quick(&view, QuickAction::Tag("Work".into()), cx);
    assert_eq!(listed(&view, cx), ["ana", "cy"]);
    // Tags off forgets the tags picked.
    quick(&view, QuickAction::Toggle(Filter::Tags), cx);
    assert!(!drawn(cx, "quick-filter-tag-row"));
    view.read_with(cx, |this, _| assert!(this.quick.criteria.tags().is_empty()));
}

#[gpui::test]
fn text_is_matched_in_its_scopes(cx: &mut TestAppContext) {
    let (view, cx, store, _) = open_quick(cx);
    quick(&view, QuickAction::ToggleBar, cx);
    type_filter(&view, "plan", cx);
    assert_eq!(listed(&view, cx), ["ana", "bo"]);
    assert!(drawn(cx, "quick-filter-scopes"));
    // Recipients: Bo's went to the team.
    type_filter(&view, "team", cx);
    assert_eq!(listed(&view, cx), ["bo"]);
    quick(&view, QuickAction::Scope(Scope::Recipients), cx);
    assert!(listed(&view, cx).is_empty());
    quick(&view, QuickAction::Scope(Scope::Recipients), cx);
    // Sender: by name or address.
    type_filter(&view, "example.net", cx);
    assert_eq!(listed(&view, cx), ["cy"]);
    // The text, downloaded, found through the index once Body is on.
    type_filter(&view, "wombat", cx);
    assert!(listed(&view, cx).is_empty());
    quick(&view, QuickAction::Scope(Scope::Body), cx);
    cx.run_until_parked();
    assert_eq!(listed(&view, cx), ["cy"]);
    // The scopes are kept for the next start.
    store.flush();
    assert!(
        store
            .preference(quick_filter::PREFERENCE)
            .is_some_and(|v| v.contains("body"))
    );
    // Escape empties the field, then leaves it.
    view.update_in(cx, |this, w, cx| {
        this.quick.input.update(cx, |s, cx| s.focus(w, cx));
    });
    act(&view, Action::Close, cx);
    assert_eq!(listed(&view, cx), ["ana", "bo", "cy", "di"]);
    view.read_with(cx, |this, cx| {
        assert!(MailApp::value(&this.quick.input, cx).is_empty())
    });
}

#[gpui::test]
fn pinned_filters_stay_from_one_mailbox_to_the_next(cx: &mut TestAppContext) {
    let (view, cx, store, _) = open_quick(cx);
    quick(&view, QuickAction::ToggleBar, cx);
    quick(&view, QuickAction::Toggle(Filter::Unread), cx);
    type_filter(&view, "plan", cx);
    view.update_in(cx, |this, w, cx| this.go(Folder::Archive, w, cx));
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert!(!this.quick.criteria.active(), "unpinned: cleared");
        assert!(MailApp::value(&this.quick.input, cx).is_empty());
    });
    view.update_in(cx, |this, w, cx| this.go(Folder::Inbox, w, cx));
    cx.run_until_parked();
    quick(&view, QuickAction::Sticky, cx);
    quick(&view, QuickAction::Toggle(Filter::Unread), cx);
    type_filter(&view, "plan", cx);
    view.update_in(cx, |this, w, cx| this.go(Folder::Archive, w, cx));
    cx.run_until_parked();
    view.update_in(cx, |this, w, cx| this.go(Folder::Inbox, w, cx));
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert!(this.quick.criteria.is_on(Filter::Unread), "pinned: kept");
        assert_eq!(MailApp::value(&this.quick.input, cx), "plan");
    });
    assert_eq!(listed(&view, cx), ["ana", "bo"]);
    store.flush();
    assert!(
        store
            .preference(quick_filter::PREFERENCE)
            .is_some_and(|v| v.contains("\"sticky\":true"))
    );
}

#[gpui::test]
fn a_tab_keeps_its_filters(cx: &mut TestAppContext) {
    let (view, cx, _, _) = open_quick(cx);
    quick(&view, QuickAction::ToggleBar, cx);
    quick(&view, QuickAction::Toggle(Filter::Starred), cx);
    assert_eq!(listed(&view, cx), ["ana"]);
    act(&view, Action::Tabs(TabAction::New(None)), cx);
    assert_eq!(listed(&view, cx), ["ana", "bo", "cy", "di"]);
    act(&view, Action::Tabs(TabAction::Switch(0)), cx);
    assert_eq!(listed(&view, cx), ["ana"]);
}

/// With a filter and a sort chip showing, the list's header keeps its
/// buttons inside the list and apart from each other and from the title,
/// however narrow the list: the title and chips shrink instead.
#[gpui::test]
fn the_list_header_never_overlaps_its_buttons(cx: &mut TestAppContext) {
    let (view, cx, _) = super::tests::two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let buttons = [
        "search-toggle",
        "select-toggle",
        "quick-filter-toggle",
        "filter",
        "refresh",
    ];
    // 900: the list at its narrowest beside the sidebar and reader.
    for width in [1440., 1100., 900.] {
        cx.simulate_resize(size(px(width), px(900.)));
        act(
            &view,
            Action::OpenMailbox(work.clone(), Mailbox::Remote("INBOX/Receipts".into())),
            cx,
        );
        act(&view, Action::SetFilter(Filter::Unread), cx);
        act(
            &view,
            Action::SortList(list_sort::ListSort {
                field: list_sort::SortField::Attachments,
                descending: true,
            }),
            cx,
        );
        frame(cx);
        let list = cx.debug_bounds("message-list").expect("the list");
        let title = cx.debug_bounds("list-title").expect("the title");
        let chips = ["filter-chip", "sort-chip"].map(|s| cx.debug_bounds(s).expect(s));
        let placed: Vec<Bounds<Pixels>> = buttons
            .iter()
            .map(|s| {
                cx.debug_bounds(s)
                    .unwrap_or_else(|| panic!("{s} at {width}"))
            })
            .collect();
        for (b, name) in placed.iter().zip(buttons) {
            // Icon only: a name drawn in a 28 px button spills over the
            // ones beside it (its label starts with `@`).
            let label: &'static str = Box::leak(format!("{name}-label").into_boxed_str());
            assert!(
                cx.debug_bounds(label).is_none(),
                "{name} draws its name at {width}"
            );
            assert!(
                b.left() >= list.left() && b.right() <= list.right(),
                "{name} outside the list at {width}: {b:?} in {list:?}"
            );
            assert!(
                title.right() <= b.left(),
                "the title over {name} at {width}"
            );
        }
        for pair in placed.windows(2) {
            assert!(
                pair[0].right() <= pair[1].left(),
                "buttons overlap at {width}"
            );
        }
        for chip in chips {
            assert!(
                chip.right() <= placed[0].left(),
                "a chip over the buttons at {width}"
            );
        }
    }
}

/// In the Inbox, with the Quick Filter bar (and whatever else stacks under
/// the header row) showing, the header's buttons stay on their own row,
/// above everything stacked beneath it, at any height.
#[gpui::test]
fn the_header_row_stays_above_the_quick_filter_bar(cx: &mut TestAppContext) {
    let (view, cx, _, _) = open_quick(cx);
    quick(&view, QuickAction::ToggleBar, cx);
    quick(&view, QuickAction::Toggle(Filter::Tags), cx);
    type_filter(&view, "plan", cx);
    for (w, h) in [(1440., 1000.), (1100., 700.), (900., 500.), (900., 380.)] {
        cx.simulate_resize(size(px(w), px(h)));
        frame(cx);
        let bar = cx.debug_bounds("quick-filter-bar").expect("the bar");
        let title = cx.debug_bounds("list-title").expect("the title");
        for name in [
            "search-toggle",
            "quick-filter-toggle",
            "filter",
            "refresh",
            "list-title",
        ] {
            let b = cx.debug_bounds(name).unwrap_or_else(|| panic!("{name}"));
            assert!(
                b.bottom() <= bar.top(),
                "{name} over the quick filter bar at {w}x{h}: {b:?} vs {bar:?} (title {title:?})"
            );
        }
        for row in [
            "quick-filter-toggles",
            "quick-filter-text",
            "quick-filter-scopes",
        ] {
            let r = cx.debug_bounds(row).unwrap_or_else(|| panic!("{row}"));
            assert!(
                r.top() >= title.bottom(),
                "{row} under the title at {w}x{h}: {r:?}"
            );
        }
    }
}
