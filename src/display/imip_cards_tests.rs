use super::super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

/// Shows message 0 with `inv` as what it carries.
fn show(view: &Entity<MailApp>, inv: Invitation, cx: &mut VisualTestContext) {
    let id = view.read_with(cx, |this, _| this.messages[0].id.clone());
    view.update(cx, |this, cx| {
        this.invitations.insert(id.clone(), Some(inv));
        cx.notify();
    });
    act(view, Action::Select(id), cx);
    frame(cx);
}

#[gpui::test]
fn tasks_notes_and_free_busy_by_mail_show_their_cards(cx: &mut gpui::TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let me = view.read_with(cx, |this, _| this.accounts[0].email.clone());
    let cal = ical::parse(&format!(
        "BEGIN:VCALENDAR\nMETHOD:REQUEST\nBEGIN:VTODO\nUID:t-1\nDUE:20261124T090000Z\nSUMMARY:Report\nPRIORITY:1\nORGANIZER;CN=Ana:mailto:ana@example.org\nATTENDEE:mailto:{me}\nEND:VTODO\nEND:VCALENDAR\n"
    ));
    show(
        &view,
        Invitation {
            method: "REQUEST".into(),
            task: cal.events.into_iter().next(),
            ..Default::default()
        },
        cx,
    );
    assert!(cx.debug_bounds("invitation").is_some());
    let note = crate::sync::caldav::parse_journal(
        "BEGIN:VCALENDAR\r\nBEGIN:VJOURNAL\r\nUID:n-1\r\nSUMMARY:Minutes\r\nDESCRIPTION:We agreed.\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n",
    );
    show(
        &view,
        Invitation {
            method: "PUBLISH".into(),
            note,
            ..Default::default()
        },
        cx,
    );
    assert!(cx.debug_bounds("invitation").is_some());
    assert!(cx.debug_bounds("note-add").is_some());
    let asked = imip::BusyTimes {
        uid: "fb".into(),
        organizer: Some(ical::Attendee {
            email: "ana@example.org".into(),
            ..Default::default()
        }),
        busy: vec![imip::Busy {
            start: 1_795_510_800,
            end: 1_795_514_400,
            kind: imip::BusyKind::Tentative,
        }],
        ..Default::default()
    };
    show(
        &view,
        Invitation {
            method: "REQUEST".into(),
            free_busy: Some(asked.clone()),
            ..Default::default()
        },
        cx,
    );
    assert!(cx.debug_bounds("free-busy-send").is_some());
    show(
        &view,
        Invitation {
            method: "REPLY".into(),
            free_busy: Some(asked),
            ..Default::default()
        },
        cx,
    );
    assert!(cx.debug_bounds("invitation").is_some());
    assert!(cx.debug_bounds("free-busy-send").is_none());
}

#[gpui::test]
fn the_contact_editor_edits_labels_and_further_properties(cx: &mut gpui::TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update(cx, |this, cx| {
        this.app_view = Some(super::super::calendar_views::AppView::Contacts);
        cx.notify();
    });
    act(&view, Action::NewContact, cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-keys").is_some());
    assert!(cx.debug_bounds("contact-role").is_some());
    view.update_in(cx, |this, w, cx| {
        this.contact_name
            .update(w, cx, |i, w, cx| i.set_text("Rae Park", w, cx));
        this.contact_emails.set_values(
            [
                "work, pref: rae@work.example".into(),
                "rae@example.com".into(),
            ],
            w,
            cx,
        );
        this.contact_phones
            .set_values(["cell: +1 555 0100".into()], w, cx);
        let x = &mut this.contact_extras;
        x.role.update(w, cx, |i, w, cx| i.set_text("Chair", w, cx));
        x.gender
            .update(w, cx, |i, w, cx| i.set_text("O; nonbinary", w, cx));
        x.tz.update(w, cx, |i, w, cx| i.set_text("Europe/Oslo", w, cx));
        // Not a position: not saved.
        x.geo.update(w, cx, |i, w, cx| i.set_text("here", w, cx));
        x.alt_names.set_values(["ko: 박래".into()], w, cx);
        x.langs.set_values(["en".into(), "ko".into()], w, cx);
        x.keys
            .set_values(["https://example.com/rae.asc".into()], w, cx);
        x.cal_adr_uris
            .set_values(["rae@work.example".into()], w, cx);
        x.expertise.set_values(["expert: chemistry".into()], w, cx);
    });
    act(&view, Action::SaveContact, cx);
    assert!(view.read_with(cx, |this, _| this.backend.contacts().is_empty()));
    view.update_in(cx, |this, w, cx| {
        this.contact_extras
            .geo
            .update(w, cx, |i, w, cx| i.set_text("59.9, 10.75", w, cx));
    });
    act(&view, Action::SaveContact, cx);
    let cards = view.read_with(cx, |this, _| this.backend.contacts());
    assert_eq!(cards.len(), 1);
    let card = &cards[0];
    assert_eq!(card.emails, ["rae@work.example", "rae@example.com"]);
    assert_eq!(card.email_types_of("rae@work.example"), "pref,work");
    assert_eq!(card.phone_types_of("+1 555 0100"), "cell");
    assert_eq!(card.role, "Chair");
    assert_eq!(
        (card.gender.as_str(), card.gender_identity.as_str()),
        ("O", "nonbinary")
    );
    assert_eq!(card.tz, "Europe/Oslo");
    assert_eq!(card.geo, "geo:59.9,10.75");
    assert_eq!(card.alt_names, [("ko".to_owned(), "박래".to_owned())]);
    assert_eq!(card.langs, ["en", "ko"]);
    assert_eq!(card.keys, ["https://example.com/rae.asc"]);
    assert_eq!(card.cal_adr_uris, ["mailto:rae@work.example"]);
    assert_eq!(
        card.expertise,
        [("expert".to_owned(), "chemistry".to_owned())]
    );
    // Opened again, each shows as it was written.
    act(&view, Action::EditContact(card.uid.clone()), cx);
    view.read_with(cx, |this, cx| {
        let rows: Vec<String> = this
            .contact_emails
            .rows()
            .iter()
            .map(|r| r.read(cx).value().to_string())
            .collect();
        assert_eq!(rows, ["pref, work: rae@work.example", "rae@example.com"]);
        assert_eq!(
            this.contact_extras.gender.read(cx).value().to_string(),
            "O; nonbinary"
        );
    });
}
