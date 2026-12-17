//! Proton Calendar's sharing and public links, its booking pages' options,
//! and Proton contacts' sending preferences, as Settings and the contact
//! editor show them.
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::backend::booking_links::{BookingKind, BookingLink, BookingService};
use crate::sync::caldav::{Calendar, Server};
use std::prelude::v1::test;

/// A Proton account (never signed in here: nothing is read from Proton)
/// whose calendars are its own "Work" and "Team", shared with it.
fn proton_store() -> (Arc<Store>, Account) {
    let store = store();
    let mut a = Account::new(crate::manage::model::Provider::Proton);
    a.email = "ana@proton.me".into();
    a.api = true;
    store.save_account(&a).unwrap();
    for (key, value) in [
        (
            "calendar_server",
            serde_json::to_string(&Server {
                url: "https://calendar.proton.me".into(),
                user: a.email.clone(),
                proton_account: a.id.clone(),
                ..Default::default()
            })
            .unwrap(),
        ),
        (
            "calendars",
            serde_json::to_string(&[
                Calendar {
                    href: "proton:own".into(),
                    name: "Work".into(),
                    writable: true,
                    ..Default::default()
                },
                Calendar {
                    href: "proton:team".into(),
                    name: "Team".into(),
                    writable: true,
                    no_sharing: true,
                    ..Default::default()
                },
            ])
            .unwrap(),
        ),
    ] {
        store.set_preference(key, &value).unwrap();
    }
    (store, a)
}

/// The account's own calendar is shared and linked to; one shared with
/// it isn't. Proton shares to see or to change, and Links opens its
/// panel with the access a new link gives.
#[gpui::test]
fn proton_calendars_are_shared_and_linked_to_where_theyre_yours(cx: &mut gpui::TestAppContext) {
    use crate::sync::dav::Access;
    let (store, _) = proton_store();
    let (view, cx) = open(store, cx);
    view.read_with(cx, |this, _| {
        let b = &this.backend;
        assert!(b.shares_calendar("proton:own") && b.has_public_links("proton:own"));
        assert!(!b.shares_calendar("proton:team") && !b.has_public_links("proton:team"));
        assert_eq!(
            b.calendar_access("proton:own"),
            [Access::Read, Access::ReadWrite]
        );
        assert!(
            b.share_calendar("proton:own", "bo@proton.me", Some(Access::FreeBusy))
                .is_err()
        );
        // Typed addresses are offered; whether they're Proton's own users
        // is found when they're invited.
        let found = b
            .find_calendar_people("proton:own", "bo@proton.me")
            .unwrap();
        assert_eq!(found[0].href, "mailto:bo@proton.me");
    });
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Calendar), cx);
    frame(cx);
    assert!(cx.debug_bounds("calendar-share-proton:own").is_some());
    assert!(cx.debug_bounds("calendar-links-proton:own").is_some());
    assert!(cx.debug_bounds("calendar-links-proton:team").is_none());
    act(
        &view,
        Action::PublicLinks(public_links::PublicLinksAction::Open(
            "proton:own".into(),
            "Work".into(),
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("public-link-access-1").is_some());
    // Not signed in: the panel says why it couldn't read the links.
    assert!(cx.debug_bounds("public-links-error").is_some());
    act(
        &view,
        Action::PublicLinks(public_links::PublicLinksAction::Close),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("public-link-access-1").is_none());
}

/// A Proton page is changed with Edit: the form opens with its notice,
/// busy calendars and Proton Meet link as they are.
#[gpui::test]
fn proton_booking_pages_open_with_their_options(cx: &mut gpui::TestAppContext) {
    use crate::manage::backend::booking_links::PREFERENCE;
    let (store, a) = proton_store();
    let services = vec![BookingService {
        id: "p".into(),
        kind: BookingKind::Proton,
        proton_account: a.id.clone(),
        links: vec![BookingLink {
            id: "uid=".into(),
            title: "Intro".into(),
            url: "https://calendar.proton.me/bookings#c2VjcmV0".into(),
            minutes: 30,
            notice: 3,
            conflicts: vec!["own".into()],
            meet: true,
            ..Default::default()
        }],
        ..Default::default()
    }];
    store
        .set_preference(PREFERENCE, &serde_json::to_string(&services).unwrap())
        .unwrap();
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Calendar), cx);
    frame(cx);
    assert!(cx.debug_bounds("booking-edit-p-uid=").is_some());
    let m = |a: meetings::MeetingsAction| Action::Meetings(a);
    act(
        &view,
        m(meetings::MeetingsAction::EditLink(
            "p".into(),
            "uid=".into(),
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("booking-link-form").is_some());
    assert!(cx.debug_bounds("booking-calendars").is_some());
    assert!(cx.debug_bounds("booking-meet").is_some());
    assert!(cx.debug_bounds("booking-link-notes").is_some());
    assert!(cx.debug_bounds("booking-link-place").is_some());
    let title = view.read_with(cx, |this, cx| this.meetings.link_title.text(cx));
    assert_eq!(title, "Intro");
}

/// A Proton contact's editor has its sending preferences, as read from
/// its card and as chosen; a contact kept elsewhere has none.
#[gpui::test]
fn proton_contacts_have_sending_preferences(cx: &mut gpui::TestAppContext) {
    use crate::sync::carddav::Card;
    use crate::sync::proton::contact_pgp::Scheme;
    use item_editors::{ContactPgpChoice, ItemAction};
    let (store, _) = proton_store();
    let cards = vec![
        Card {
            uid: "bo".into(),
            name: "Bo".into(),
            emails: vec!["bo@example.org".into()],
            href: "proton:c1".into(),
            vcard: "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Bo\r\nUID:bo\r\nitem1.EMAIL:bo@example.org\r\nitem1.X-PM-SIGN:true\r\nEND:VCARD\r\n".into(),
            ..Default::default()
        },
        Card {
            uid: "cy".into(),
            name: "Cy".into(),
            emails: vec!["cy@example.org".into()],
            ..Default::default()
        },
    ];
    store.set_records("contacts", &cards).unwrap();
    let (view, cx) = open(store, cx);
    act(&view, Action::EditContact("bo".into()), cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-pgp").is_some());
    let pgp = view.read_with(cx, |this, _| this.item_editors.contact_pgp.clone());
    assert_eq!(pgp.and_then(|p| p.shown().sign), Some(true));
    act(
        &view,
        Action::Items(ItemAction::ContactPgp(ContactPgpChoice::Scheme(Some(
            Scheme::Inline,
        )))),
        cx,
    );
    let pgp = view.read_with(cx, |this, _| this.item_editors.contact_pgp.clone());
    assert_eq!(pgp.and_then(|p| p.shown().scheme), Some(Scheme::Inline));
    act(&view, Action::CancelContactEdit, cx);
    act(&view, Action::EditContact("cy".into()), cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-pgp").is_none());
}

/// A Proton calendar's event editor offers a Proton Meet link; another
/// calendar's doesn't. An event that has one opens with it on, its block
/// kept out of the notes.
#[gpui::test]
fn proton_events_offer_a_proton_meet_link(cx: &mut gpui::TestAppContext) {
    use crate::sync::caldav::Stored;
    let (store, _) = proton_store();
    let mut with_meet = crate::sync::ical::Event {
        uid: "m1".into(),
        summary: "Planning".into(),
        description: "Agenda".into(),
        start: 1_900_000_000,
        end: 1_900_003_600,
        ..Default::default()
    };
    crate::sync::proton::meet::set_event_meet(
        &mut with_meet,
        Some(&crate::sync::proton::meet::ProtonMeet {
            id: "Ab3dE5gH9k".into(),
            url: "https://meet.proton.me/join/id-Ab3dE5gH9k#pwd-Q7wErT9yUi0p".into(),
            host: "ana@proton.me".into(),
        }),
    );
    store
        .set_records(
            "calendar_events",
            &[Stored {
                event: with_meet,
                calendar: "proton:own".into(),
                href: "proton:e1".into(),
                ..Default::default()
            }],
        )
        .unwrap();
    let (view, cx) = open(store, cx);
    act(&view, Action::NewEvent, cx);
    view.update(cx, |this, _| {
        this.item_editors.event_calendar = "proton:own".into();
        this.offer_proton_meet();
    });
    frame(cx);
    assert!(view.read_with(cx, |this, _| this.event_meet_offered));
    act(&view, Action::EventProtonMeet(true), cx);
    assert!(view.read_with(cx, |this, _| this.event_proton_meet));
    // Another calendar: not offered.
    view.update(cx, |this, _| {
        this.item_editors.event_calendar = "https://dav.example/cal/".into();
        this.offer_proton_meet();
    });
    assert!(!view.read_with(cx, |this, _| this.event_meet_offered));
    act(&view, Action::CancelEventEdit, cx);
}

/// Calendars shared with you are listed to accept or decline.
#[gpui::test]
fn calendars_shared_with_you_are_listed(cx: &mut gpui::TestAppContext) {
    let (store, _) = proton_store();
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Calendar), cx);
    view.update(cx, |this, cx| {
        this.public_links.invitations = Some(vec![(
            String::new(),
            crate::sync::proton::SharedInvitation {
                id: "i1".into(),
                calendar: "c9".into(),
                name: "Family".into(),
                from: "bo@proton.me".into(),
                to: "ana@proton.me".into(),
                writes: false,
            },
        )]);
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("shared-calendar-accept-0").is_some());
    assert!(cx.debug_bounds("shared-calendar-decline-0").is_some());
}
