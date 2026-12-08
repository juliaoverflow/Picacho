//! Where the contact, task and event editors are shown: in panels over the
//! main window (moved, made full size) and in windows of their own, moving
//! between them with what was written.
use super::calendar_views::AppView;
use super::item_editors::{ItemAction, ItemKind, ItemOpen, ItemPlace};
use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

fn place(kind: ItemKind, place: ItemPlace) -> Action {
    Action::Items(ItemAction::Place(kind, place))
}

#[gpui::test]
fn editors_open_as_panels_by_default_over_what_was_shown(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    // From the mail: a panel over it, the mail staying.
    act(&view, Action::NewContact, cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, None);
        assert_eq!(
            this.item_place(ItemKind::Contact),
            Some(ItemPlace::Floating)
        );
    });
    assert!(cx.debug_bounds("contact-editor").is_some());
    assert!(cx.debug_bounds("contact-editor-panel").is_some());
    // Closed with its X.
    let close = cx.debug_bounds("contact-editor-close").unwrap().center();
    cx.simulate_click(close, Modifiers::none());
    frame(cx);
    view.read_with(cx, |this, _| assert!(this.contact_editing.is_none()));
    assert!(cx.debug_bounds("contact-editor").is_none());
}

#[gpui::test]
fn a_panel_floats_over_the_view_and_moves_between_places(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    act(
        &view,
        Action::Items(ItemAction::SetOpen(ItemOpen::Panel)),
        cx,
    );
    act(
        &view,
        Action::Calendar(super::calendar_views::CalAction::Open(AppView::Contacts)),
        cx,
    );
    act(&view, Action::NewContact, cx);
    frame(cx);
    // Over the list, which stays.
    assert!(cx.debug_bounds("contact-editor-panel").is_some());
    assert!(cx.debug_bounds("contact-editor-header").is_some());
    assert!(cx.debug_bounds("contacts-list").is_some());
    // Its buttons stay in view under its fields.
    let panel = cx.debug_bounds("contact-editor-panel").unwrap();
    let save = cx.debug_bounds("contact-save").unwrap();
    assert!(panel.contains(&save.center()), "Save is inside the panel");
    // Full size, then a panel again: the text stays.
    view.update_in(cx, |this, w, cx| {
        this.contact_name
            .update(w, cx, |i, w, cx| i.set_text("Rae Park", w, cx))
    });
    act(&view, place(ItemKind::Contact, ItemPlace::Maximized), cx);
    frame(cx);
    let full = cx.debug_bounds("contact-editor-panel").unwrap();
    assert!(full.size.width > panel.size.width);
    assert!(cx.debug_bounds("contact-editor-to-panel").is_some());
    act(&view, place(ItemKind::Contact, ItemPlace::Floating), cx);
    frame(cx);
    assert_eq!(cx.debug_bounds("contact-editor-panel").unwrap(), panel);
    view.read_with(cx, |this, cx| {
        assert_eq!(this.contact_name.read(cx).value().as_ref(), "Rae Park");
    });
    // Where they open is kept.
    act(
        &view,
        Action::Items(ItemAction::SetOpen(ItemOpen::Window)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.backend.store.preference("item_editors").as_deref(),
            Some("window")
        );
    });
    act(
        &view,
        Action::Items(ItemAction::SetOpen(ItemOpen::Panel)),
        cx,
    );
    // Closed with its X.
    let close = cx.debug_bounds("contact-editor-close").unwrap().center();
    cx.simulate_click(close, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("contact-editor-panel").is_none());
    view.read_with(cx, |this, _| assert!(this.contact_editing.is_none()));
}

#[gpui::test]
fn a_panel_opened_from_the_mail_stays_over_the_mail(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    act(
        &view,
        Action::Items(ItemAction::SetOpen(ItemOpen::Panel)),
        cx,
    );
    act(&view, Action::NewEvent, cx);
    frame(cx);
    view.read_with(cx, |this, _| assert_eq!(this.app_view, None));
    assert!(cx.debug_bounds("event-editor-panel").is_some());
    // Two at once: the one pressed last on top.
    act(&view, Action::NewContact, cx);
    frame(cx);
    assert!(cx.debug_bounds("event-editor-panel").is_some());
    assert!(cx.debug_bounds("contact-editor-panel").is_some());
    act(&view, Action::CancelEventEdit, cx);
    frame(cx);
    assert!(cx.debug_bounds("event-editor-panel").is_none());
    assert!(cx.debug_bounds("contact-editor-panel").is_some());
}

#[gpui::test]
fn a_panel_is_moved_by_its_header_and_kept_in_the_window(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    act(
        &view,
        Action::Items(ItemAction::SetOpen(ItemOpen::Panel)),
        cx,
    );
    act(
        &view,
        Action::Tasks(super::tasks::TaskAction::New(None)),
        cx,
    );
    frame(cx);
    let before = cx.debug_bounds("task-editor-panel").unwrap();
    let header = cx.debug_bounds("task-editor-header").unwrap();
    // Taken by the header's empty middle, not one of its buttons.
    let from = point(header.origin.x + px(60.), header.center().y);
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    let to = from - point(px(120.), px(0.)) + point(px(0.), px(40.));
    cx.simulate_mouse_move(
        from + point(px(10.), px(0.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    frame(cx);
    let after = cx.debug_bounds("task-editor-panel").unwrap();
    assert!(after.origin.x < before.origin.x, "moved left");
    assert!(after.origin.y > before.origin.y, "moved down");
    // Far past the window's edge: kept where its header can be taken again.
    let from = point(after.origin.x + px(60.), after.origin.y + px(20.));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        from + point(px(10.), px(0.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    let far = point(px(-5000.), px(-5000.));
    cx.simulate_mouse_move(far, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(far, MouseButton::Left, Modifiers::none());
    frame(cx);
    let kept = cx.debug_bounds("task-editor-panel").unwrap();
    assert!(kept.origin.x >= px(0.));
    assert!(kept.origin.y >= px(TITLEBAR_HEIGHT));
}

#[gpui::test]
fn an_editor_moves_to_its_own_window_and_back_with_what_was_written(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    act(
        &view,
        Action::Items(ItemAction::SetOpen(ItemOpen::Panel)),
        cx,
    );
    act(&view, Action::NewEvent, cx);
    view.update_in(cx, |this, w, cx| {
        this.event_title
            .update(w, cx, |i, w, cx| i.set_text("Standup", w, cx))
    });
    let windows = cx.update(|_, cx| cx.windows().len());
    let made_here = view.read_with(cx, |this, _| this.event_title.entity_id());
    act(&view, place(ItemKind::Event, ItemPlace::Window), cx);
    frame(cx);
    assert_eq!(cx.update(|_, cx| cx.windows().len()), windows + 1);
    assert!(cx.debug_bounds("event-editor-panel").is_none());
    view.read_with(cx, |this, cx| {
        // Made again in its window, with its text.
        assert_ne!(this.event_title.entity_id(), made_here);
        assert_eq!(this.event_title.read(cx).value().as_ref(), "Standup");
        assert_eq!(this.item_place(ItemKind::Event), Some(ItemPlace::Window));
    });
    view.update_in(cx, |this, w, cx| {
        this.event_location
            .update(w, cx, |i, w, cx| i.set_text("Room 4", w, cx))
    });
    // Back into the main window: its window closes, its fields made here.
    let in_window = view.read_with(cx, |this, _| this.event_title.entity_id());
    act(&view, place(ItemKind::Event, ItemPlace::Floating), cx);
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    assert_eq!(cx.update(|_, cx| cx.windows().len()), windows);
    assert!(cx.debug_bounds("event-editor-panel").is_some());
    view.read_with(cx, |this, cx| {
        assert_ne!(this.event_title.entity_id(), in_window);
        assert_eq!(this.event_title.read(cx).value().as_ref(), "Standup");
        assert_eq!(this.event_location.read(cx).value().as_ref(), "Room 4");
    });
}

#[gpui::test]
fn an_editor_in_its_own_window_closes_it_when_done(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    act(
        &view,
        Action::Items(ItemAction::SetOpen(ItemOpen::Window)),
        cx,
    );
    let windows = cx.update(|_, cx| cx.windows().len());
    act(&view, Action::NewContact, cx);
    frame(cx);
    cx.run_until_parked();
    assert_eq!(cx.update(|_, cx| cx.windows().len()), windows + 1);
    view.read_with(cx, |this, _| {
        // Not moved to Contacts: it opened beside the mail.
        assert_eq!(this.app_view, None);
    });
    act(&view, Action::CancelContactEdit, cx);
    frame(cx);
    cx.run_until_parked();
    assert_eq!(cx.update(|_, cx| cx.windows().len()), windows);
    // Opened again: a window again, with fields that work there.
    act(&view, Action::NewContact, cx);
    frame(cx);
    cx.run_until_parked();
    assert_eq!(cx.update(|_, cx| cx.windows().len()), windows + 1);
    act(&view, Action::CancelContactEdit, cx);
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    // Its fields are the main window's again.
    view.update_in(cx, |this, w, cx| {
        this.contact_name
            .update(w, cx, |i, w, cx| i.set_text("Bo", w, cx))
    });
    view.read_with(cx, |this, cx| {
        assert_eq!(this.contact_name.read(cx).value().as_ref(), "Bo");
    });
}

/// Types `text` into field `i` of a field of several values.
fn type_row(
    view: &Entity<MailApp>,
    field: super::multi_input::MultiField,
    i: usize,
    text: &str,
    cx: &mut VisualTestContext,
) {
    let text = text.to_owned();
    view.update_in(cx, |this, w, cx| {
        let row = this.multi(field).rows()[i].clone();
        row.update(cx, |r, cx| r.set_text(text, w, cx));
    });
}

#[gpui::test]
fn several_values_get_a_field_each_with_add_and_remove(cx: &mut TestAppContext) {
    use super::multi_input::MultiField;
    let (view, cx, _) = two_accounts(cx);
    act(&view, Action::NewContact, cx);
    frame(cx);
    // One phone field, and nothing to remove from it while it's empty.
    assert!(cx.debug_bounds("contact-phones-0").is_some());
    assert!(cx.debug_bounds("contact-phones-1").is_none());
    assert!(cx.debug_bounds("contact-phones-remove-0").is_none());
    // Plus: another field, focused.
    let add = cx.debug_bounds("contact-phones-add").unwrap().center();
    cx.simulate_click(add, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("contact-phones-1").is_some());
    view.update_in(cx, |this, w, cx| {
        let row = this.contact_phones.rows()[1].clone();
        assert!(row.read(cx).focus_handle(cx).is_focused(w));
    });
    type_row(&view, MultiField::ContactPhones, 0, "+1 555 0100", cx);
    type_row(&view, MultiField::ContactPhones, 1, "+1 555 0199", cx);
    act(
        &view,
        Action::Items(ItemAction::AddRow(MultiField::ContactPhones)),
        cx,
    );
    type_row(&view, MultiField::ContactPhones, 2, "+1 555 0142", cx);
    // Minus: that one goes.
    frame(cx);
    let remove = cx.debug_bounds("contact-phones-remove-1").unwrap().center();
    cx.simulate_click(remove, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("contact-phones-2").is_none());
    // Commas are part of a value: an address stays one address.
    type_row(
        &view,
        MultiField::ContactAddresses,
        0,
        "1 Main St, Springfield",
        cx,
    );
    type_row(&view, MultiField::ContactEmails, 0, "rae@example.com", cx);
    view.update_in(cx, |this, w, cx| {
        this.contact_name
            .update(w, cx, |i, w, cx| i.set_text("Rae Park", w, cx))
    });
    act(&view, Action::SaveContact, cx);
    let cards = view.read_with(cx, |this, _| this.backend.contacts());
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].phones, ["+1 555 0100", "+1 555 0142"]);
    assert_eq!(cards[0].addresses, ["1 Main St, Springfield"]);
    assert_eq!(cards[0].emails, ["rae@example.com"]);
    // Opened again: a field each, and one for none.
    act(&view, Action::EditContact(cards[0].uid.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-phones-1").is_some());
    assert!(cx.debug_bounds("contact-phones-2").is_none());
    assert!(cx.debug_bounds("contact-nicknames-1").is_none());
    view.read_with(cx, |this, cx| {
        assert_eq!(
            this.contact_phones.values(cx),
            ["+1 555 0100", "+1 555 0142"]
        );
        assert_eq!(this.contact_nicknames.values(cx), Vec::<String>::new());
    });
    // The only field, removed: emptied.
    act(
        &view,
        Action::Items(ItemAction::RemoveRow(MultiField::ContactEmails, 0)),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert_eq!(this.contact_emails.rows().len(), 1);
        assert!(this.contact_emails.values(cx).is_empty());
    });
}

#[gpui::test]
fn several_values_move_to_a_window_and_back(cx: &mut TestAppContext) {
    use super::multi_input::MultiField;
    let (view, cx, _) = two_accounts(cx);
    act(&view, Action::NewEvent, cx);
    type_row(&view, MultiField::EventGuests, 0, "ana@example.com", cx);
    act(&view, place(ItemKind::Event, ItemPlace::Window), cx);
    frame(cx);
    cx.run_until_parked();
    // Added in the window: made there, as its other fields are.
    act(
        &view,
        Action::Items(ItemAction::AddRow(MultiField::EventGuests)),
        cx,
    );
    type_row(&view, MultiField::EventGuests, 1, "bo@example.com", cx);
    act(&view, place(ItemKind::Event, ItemPlace::Floating), cx);
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(
            this.event_guests.values(cx),
            ["ana@example.com", "bo@example.com"]
        );
    });
    assert!(cx.debug_bounds("event-guests-1").is_some());
}

#[gpui::test]
fn task_tags_are_a_field_each(cx: &mut TestAppContext) {
    use super::multi_input::MultiField;
    let (view, cx, _) = two_accounts(cx);
    act(
        &view,
        Action::Tasks(super::tasks::TaskAction::New(None)),
        cx,
    );
    act(
        &view,
        Action::Items(ItemAction::AddRow(MultiField::TaskTags)),
        cx,
    );
    type_row(&view, MultiField::TaskTags, 0, "#home", cx);
    type_row(&view, MultiField::TaskTags, 1, "Home", cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(
            crate::manage::backend::calendar::tasks::TaskDraft::tags_from_each(
                this.tasks.tags.values(cx)
            ),
            ["home"]
        );
    });
}

/// An event's notes are several lines, kept as written when the editor
/// moves to its own window and back; Ctrl+Enter in them saves.
#[gpui::test]
fn event_notes_keep_their_lines_in_a_window_and_back(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    act(
        &view,
        Action::Items(ItemAction::SetOpen(ItemOpen::Panel)),
        cx,
    );
    act(&view, Action::NewEvent, cx);
    frame(cx);
    assert!(cx.debug_bounds("event-notes").is_some());
    view.update_in(cx, |this, w, cx| {
        this.event_notes.update(cx, |i, cx| {
            i.set_text("Agenda:\n1. Budget\n2. Hiring", w, cx)
        })
    });
    let made_here = view.read_with(cx, |this, _| this.event_notes.entity_id());
    act(&view, place(ItemKind::Event, ItemPlace::Window), cx);
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert_ne!(this.event_notes.entity_id(), made_here);
        assert_eq!(
            this.event_notes.read(cx).value().as_ref(),
            "Agenda:\n1. Budget\n2. Hiring"
        );
        assert!(this.event_notes.read(cx).is_multi_line());
    });
    act(&view, place(ItemKind::Event, ItemPlace::Floating), cx);
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(
            this.event_notes.read(cx).value().as_ref(),
            "Agenda:\n1. Budget\n2. Hiring"
        );
    });
    view.update_in(cx, |this, w, cx| {
        this.event_notes.update(cx, |n, cx| n.focus(w, cx))
    });
    frame(cx);
    cx.simulate_keystrokes("secondary-enter");
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert!(this.event_editing.is_none(), "saved");
        assert_eq!(
            this.event_notes.read(cx).value().as_ref(),
            "Agenda:\n1. Budget\n2. Hiring",
            "no line added"
        );
    });
}

/// A contact's fields aren't made with the window, but the first frame the
/// editor is shown in has them, typed into as any field; read before, they
/// are empty.
#[gpui::test]
fn editor_fields_are_made_when_first_shown(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.read_with(cx, |this, cx| {
        assert!(
            this.contact_name.made().is_none(),
            "not made with the window"
        );
        assert!(this.contact_org.made().is_none());
        assert_eq!(this.contact_name.text(cx), "");
        assert_eq!(MailApp::value(&this.contact_org, cx), "");
    });
    act(&view, Action::NewContact, cx);
    frame(cx);
    // The frame drawn shows the real field, with its placeholder.
    assert!(cx.debug_bounds("contact-name").is_some());
    view.read_with(cx, |this, cx| {
        let made = this.contact_name.made().expect("made when shown");
        assert_eq!(
            made.read(cx).presentation().placeholder().as_ref(),
            t!("ui-name").as_ref() as &str
        );
        assert!(this.contact_org.made().is_some());
        // Fields of pages never opened still aren't made.
        assert!(this.calendar_url.made().is_none());
    });
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.contact_name, "Rae Park", w, cx)
    });
    view.read_with(cx, |this, cx| {
        assert_eq!(this.contact_name.text(cx), "Rae Park");
    });
}
