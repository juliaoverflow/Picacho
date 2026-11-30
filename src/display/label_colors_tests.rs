//! Labels' colors in the window (`label_colors`): rows tinted, striped and
//! showing their labels, the table's Labels column, the label picker's
//! dots, the colors offered for a label, the reader's chips, and Settings
//! → Rules & Layout → Labels, all kept for the next start.
use super::label_colors::LabelAction;
use super::organize::OrgAction;
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::label_colors::{LabelColors, PALETTE};
use crate::manage::list_columns::{ColumnKind, ListView};
use std::prelude::v1::test;

/// A store with one account whose inbox has a message labeled Work, one
/// with Thunderbird's Important tag and Home, and one without labels.
fn labeled_store() -> (Arc<Store>, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let mail = |key: &str, subject: &str, date: i64, labels: &[&str]| {
        let mut m = Mail {
            id: format!("{}:{key}", a.id),
            account: a.id.clone(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            from: format!("{key}@example.com"),
            sender: key.to_owned(),
            subject: subject.into(),
            snippet: "Hello".into(),
            message_id: format!("<{key}@x>"),
            date,
            ..Mail::default()
        };
        m.set_labels(labels.iter().map(|l| (*l).to_owned()).collect());
        m
    };
    store
        .save_messages(&[
            mail("work", "Quarterly plan", 1_700_000_300, &["Work"]),
            mail(
                "tagged",
                "Call me back",
                1_700_000_200,
                &["$label1", "Home"],
            ),
            mail("plain", "Nothing much", 1_700_000_100, &[]),
        ])
        .unwrap();
    (store, a.id)
}

/// Whether the element with this debug selector was drawn.
fn drawn(cx: &mut VisualTestContext, selector: String) -> bool {
    cx.debug_bounds(Box::leak(selector.into_boxed_str()))
        .is_some()
}

fn labels(view: &Entity<MailApp>, action: LabelAction, cx: &mut VisualTestContext) {
    act(view, Action::Labels(action), cx);
    frame(cx);
}

/// What's kept for the next start.
fn saved(store: &Store) -> LabelColors {
    store.flush();
    LabelColors::load(store)
}

fn open_labeled(
    cx: &mut TestAppContext,
) -> (Entity<MailApp>, &mut VisualTestContext, Arc<Store>, String) {
    let (store, id) = labeled_store();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(1200.)));
    cx.run_until_parked();
    frame(cx);
    (view, cx, store, id)
}

#[gpui::test]
fn rows_take_their_labels_colors_and_show_their_labels(cx: &mut TestAppContext) {
    let (view, cx, store, id) = open_labeled(cx);
    let (work, tagged, plain) = (
        format!("{id}:work"),
        format!("{id}:tagged"),
        format!("{id}:plain"),
    );
    // Thunderbird's Important is colored from the start; Work isn't yet.
    assert!(drawn(cx, format!("label-stripe-{tagged}")));
    assert!(!drawn(cx, format!("label-stripe-{work}")));
    assert!(!drawn(cx, format!("label-stripe-{plain}")));
    // Every labeled row shows its labels; the unlabeled one none.
    assert!(drawn(cx, format!("row-labels-{work}")));
    assert!(drawn(cx, format!("row-labels-{tagged}")));
    assert!(!drawn(cx, format!("row-labels-{plain}")));
    // Colored first, Thunderbird's tag by its name; and spoken so.
    view.read_with(cx, |this, _| {
        let m = this.messages.iter().find(|m| m.id == tagged).unwrap();
        assert_eq!(
            this.spoken_labels(m).as_deref(),
            Some("labels: Important, Home")
        );
        assert!(
            this.spoken_row(m, "tagged")
                .contains("labels: Important, Home")
        );
    });

    // Colored whatever its case: "work" colors the row labeled Work,
    // tinted and striped with it, and kept.
    let blue = PALETTE[7].color;
    labels(&view, LabelAction::SetColor("work".into(), blue), cx);
    assert!(drawn(cx, format!("label-stripe-{work}")));
    view.read_with(cx, |this, _| {
        let c = this.colors();
        let m = this.messages.iter().find(|m| m.id == work).unwrap();
        assert_eq!(this.row_label_color(m), Some(blue));
        let (fill, _) = this.row_fill(m, false);
        assert_ne!(fill, c.surface);
        // Selected, the selection's color shows instead.
        assert_eq!(this.row_fill(m, true).0, c.soft);
        let m = this.messages.iter().find(|m| m.id == plain).unwrap();
        assert_eq!(this.row_fill(m, false).0, c.surface);
    });
    assert_eq!(saved(&store).color_of("Work"), Some(blue));

    // With several colored labels, the first in order wins.
    labels(
        &view,
        LabelAction::SetColor("Home".into(), PALETTE[4].color),
        cx,
    );
    let color = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
        view.read_with(cx, |this, _| {
            let m = this.messages.iter().find(|m| m.id == tagged).unwrap();
            this.row_label_color(m)
        })
    };
    assert_eq!(color(&view, cx), Some(0xff0000));
    labels(&view, LabelAction::Shift("home".into(), -1), cx);
    // Home is now before Work but still after Important.
    assert_eq!(color(&view, cx), Some(0xff0000));
    // To the top, past Thunderbird's tags (a shift past it does nothing).
    for _ in 0..8 {
        labels(&view, LabelAction::Shift("Home".into(), -1), cx);
    }
    assert_eq!(color(&view, cx), Some(PALETTE[4].color));
    assert_eq!(saved(&store).entries()[0].label, "Home");

    // Rows without color: no tint, no stripe; the labels still shown.
    labels(&view, LabelAction::ToggleTintRows, cx);
    assert!(!drawn(cx, format!("label-stripe-{work}")));
    assert!(drawn(cx, format!("row-labels-{work}")));
    view.read_with(cx, |this, _| {
        let m = this.messages.iter().find(|m| m.id == work).unwrap();
        assert_eq!(this.row_fill(m, false).0, this.colors().surface);
    });
    // Without labels in the list.
    labels(&view, LabelAction::ToggleShowInList, cx);
    assert!(!drawn(cx, format!("row-labels-{work}")));
    let kept = saved(&store);
    assert!(!kept.tint_rows && !kept.show_in_list);
}

#[gpui::test]
fn the_table_has_a_labels_column(cx: &mut TestAppContext) {
    let (view, cx, _, id) = open_labeled(cx);
    act(
        &view,
        Action::Organize(OrgAction::SetView(ListView::Table)),
        cx,
    );
    frame(cx);
    // Not shown at first: the subject's cell doesn't hold them either.
    assert!(!drawn(cx, format!("row-labels-{id}:work")));
    act(
        &view,
        Action::Organize(OrgAction::ToggleColumn(ColumnKind::Labels)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("column-labels").is_some());
    assert!(drawn(cx, format!("row-labels-{id}:work")));
    // The tint and stripe as in the cards.
    assert!(drawn(cx, format!("label-stripe-{id}:tagged")));
}

#[gpui::test]
fn menus_offer_labels_colors(cx: &mut TestAppContext) {
    let (view, cx, _, id) = open_labeled(cx);
    let tagged = format!("{id}:tagged");
    // The label picker: each label with a dot of its color, by its name,
    // and a way to Settings' colors.
    let entries = view.read_with(cx, |this, _| {
        this.label_entries(&MoveTarget::Mail(vec![tagged.clone()]))
    });
    let important = entries.iter().find_map(|e| match e {
        Entry::Item {
            label,
            swatch,
            checked,
            ..
        } if label.as_ref() == "Important" => Some((*swatch, *checked)),
        _ => None,
    });
    assert_eq!(important, Some((Some(0xff0000), true)));
    let home = entries.iter().find_map(|e| match e {
        Entry::Item { label, swatch, .. } if label.as_ref() == "Home" => Some(*swatch),
        _ => None,
    });
    assert_eq!(home, Some(None));
    let Some(Entry::Item { action, .. }) = entries.last() else {
        panic!("no entries");
    };
    assert!(
        matches!(action, Action::Labels(LabelAction::OpenSettings)),
        "the picker ends with Label Colors…"
    );

    // A label's colors: the palette's, its own checked, a custom color,
    // and taking it away once it has one.
    let entries = view.read_with(cx, |this, _| this.label_color_entries("$label1"));
    let checked: Vec<Option<u32>> = entries
        .iter()
        .filter_map(|e| match e {
            Entry::Item {
                checked: true,
                swatch,
                ..
            } => Some(*swatch),
            _ => None,
        })
        .collect();
    // Thunderbird's red isn't the palette's: it's listed as itself.
    assert_eq!(checked, [Some(0xff0000)]);
    let actions: Vec<LabelAction> = entries
        .iter()
        .filter_map(|e| match e {
            Entry::Item {
                action: Action::Labels(a),
                ..
            } => Some(a.clone()),
            _ => None,
        })
        .collect();
    assert!(actions.contains(&LabelAction::Customize("$label1".into())));
    assert!(actions.contains(&LabelAction::RemoveColor("$label1".into())));
    let entries = view.read_with(cx, |this, _| this.label_color_entries("Home"));
    assert_eq!(
        entries
            .iter()
            .filter(|e| matches!(
                e,
                Entry::Item {
                    swatch: Some(_),
                    ..
                }
            ))
            .count(),
        PALETTE.len()
    );
    assert!(!entries.iter().any(|e| matches!(
        e,
        Entry::Item {
            action: Action::Labels(LabelAction::RemoveColor(_)),
            ..
        }
    )));

    // Label Colors… opens Settings at the labels.
    labels(&view, LabelAction::OpenSettings, cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Settings));
        assert_eq!(this.page, Page::Organizing);
    });
    assert!(cx.debug_bounds("label-row-0").is_some());
}

#[gpui::test]
fn settings_choose_order_and_remove_colors(cx: &mut TestAppContext) {
    let (view, cx, store, _) = open_labeled(cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Organizing), cx);
    frame(cx);
    frame(cx);
    for s in [
        "label-show-in-list",
        "label-tint-rows",
        "label-name",
        "label-add",
    ] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    // Thunderbird's five tags, in order.
    for i in 0..5 {
        assert!(drawn(cx, format!("label-row-{i}")), "{i}");
    }
    // The labels found in the mail without colors are offered.
    view.read_with(cx, |this, _| {
        assert!(this.label_ui.known.iter().any(|l| l == "Work"));
        assert!(this.label_ui.known.iter().any(|l| l == "Home"));
    });
    assert!(cx.debug_bounds("label-known").is_some());

    // A tag's swatch opens its editor; a palette color recolors it.
    labels(&view, LabelAction::Edit(Some("$LABEL2".into())), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.label_ui.editing.as_deref(), Some("$label2"))
    });
    assert!(cx.debug_bounds("label-editor").is_some());
    assert!(cx.debug_bounds("label-editor-swatch-0").is_some());
    labels(
        &view,
        LabelAction::SetColor("$label2".into(), PALETTE[0].color),
        cx,
    );
    assert_eq!(saved(&store).color_of("$label2"), Some(PALETTE[0].color));
    view.read_with(cx, |this, cx| {
        assert_eq!(MailApp::value(&this.label_ui.hex, cx), "#e5484d")
    });
    // Choosing it again closes the editor.
    labels(&view, LabelAction::Edit(Some("$label2".into())), cx);
    assert!(cx.debug_bounds("label-editor").is_none());

    // A color of one's own, typed as hex (short or long); others refused.
    labels(&view, LabelAction::Customize("Home".into()), cx);
    assert!(cx.debug_bounds("label-editor-hex").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.label_ui.hex, "teal", w, cx);
        this.handle(Action::Labels(LabelAction::ApplyCustom), w, cx);
        assert!(this.error);
        assert_eq!(this.labels.color_of("home"), None);
        MailApp::set(&this.label_ui.hex, "#f80", w, cx);
        this.handle(Action::Labels(LabelAction::ApplyCustom), w, cx);
        assert_eq!(this.labels.color_of("home"), Some(0xff8800));
        assert_eq!(MailApp::value(&this.label_ui.hex, cx), "#ff8800");
    });
    assert_eq!(saved(&store).color_of("Home"), Some(0xff8800));

    // A label typed is colored with a color not in use, and opened.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.label_ui.name, "", w, cx);
        this.handle(Action::Labels(LabelAction::AddTyped), w, cx);
        assert!(this.error, "nothing typed");
        let next = this.labels.next_color();
        MailApp::set(&this.label_ui.name, "Receipts", w, cx);
        this.handle(Action::Labels(LabelAction::AddTyped), w, cx);
        assert_eq!(this.labels.color_of("receipts"), Some(next));
        assert_eq!(this.label_ui.editing.as_deref(), Some("Receipts"));
        assert_eq!(MailApp::value(&this.label_ui.name, cx), "");
        // Typed again, it keeps its color.
        MailApp::set(&this.label_ui.name, "RECEIPTS", w, cx);
        this.handle(Action::Labels(LabelAction::AddTyped), w, cx);
        assert_eq!(this.labels.color_of("receipts"), Some(next));
        let names: Vec<&str> = this
            .labels
            .entries()
            .iter()
            .map(|e| e.label.as_str())
            .collect();
        assert_eq!(
            names
                .iter()
                .filter(|n| n.eq_ignore_ascii_case("receipts"))
                .count(),
            1
        );
    });
    frame(cx);

    // Ordered and taken away.
    let n = view.read_with(cx, |this, _| this.labels.entries().len());
    labels(&view, LabelAction::Shift("Receipts".into(), -1), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.labels.rank("receipts"), Some(n - 2))
    });
    labels(&view, LabelAction::RemoveColor("RECEIPTS".into()), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.labels.color_of("receipts"), None);
        assert!(this.label_ui.editing.is_none());
    });
    labels(&view, LabelAction::RemoveColor("$label1".into()), cx);
    let kept = saved(&store);
    assert_eq!(kept.color_of("$label1"), None);
    assert_eq!(kept.color_of("receipts"), None);
    assert_eq!(kept.entries().len(), n - 2);
}

#[gpui::test]
fn the_reader_shows_labels_in_their_colors(cx: &mut TestAppContext) {
    let (view, cx, _, id) = open_labeled(cx);
    act(&view, Action::Select(format!("{id}:tagged")), cx);
    frame(cx);
    assert!(cx.debug_bounds("reader-labels").is_some());
    assert!(cx.debug_bounds("reader-label-0").is_some());
    // Right-clicking a chip offers its colors.
    labels(&view, LabelAction::ColorMenu("Home".into()), cx);
    view.read_with(cx, |this, _| {
        let menu = this.menu.as_ref().expect("the color menu");
        assert!(menu.entries.iter().any(|e| matches!(
            e,
            Entry::Item {
                action: Action::Labels(LabelAction::Customize(l)),
                ..
            } if l == "Home"
        )));
    });
}

#[gpui::test]
fn custom_color_opens_settings_scrolled_to_the_editor(cx: &mut TestAppContext) {
    let (view, cx, _, _) = open_labeled(cx);
    cx.simulate_resize(size(px(1200.), px(760.)));
    cx.run_until_parked();
    labels(&view, LabelAction::Customize("Home".into()), cx);
    // Drawn, then scrolled on the next frame, then drawn there.
    for _ in 0..3 {
        frame(cx);
        cx.run_until_parked();
    }
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Settings));
        assert_eq!(this.label_ui.editing.as_deref(), Some("Home"));
        assert!(this.label_ui.reveal.get().is_none(), "revealed once");
    });
    let page = view.read_with(cx, |this, _| this.settings_scroll.bounds());
    let editor = cx.debug_bounds("label-editor").expect("the editor");
    assert!(
        editor.top() >= page.top() && editor.top() < page.bottom(),
        "{editor:?} in {page:?}"
    );
}
