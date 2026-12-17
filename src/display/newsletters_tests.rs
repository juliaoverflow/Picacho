//! The Reading stream (`newsletters.rs`).
use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

/// The ids of the inbox newsletters in `accounts`, newest first.
fn inbox_newsletters(store: &Store, accounts: &[String], skip: &HashSet<String>) -> Vec<String> {
    let mut mails: Vec<Mail> = accounts
        .iter()
        .flat_map(|a| store.messages(a, Folder::Inbox, 10_000).unwrap())
        .filter(|m| MailSubscription::of(m).is_some_and(|s| !skip.contains(&s.key())))
        .collect();
    mails.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
    mails.into_iter().map(|m| m.id).collect()
}

/// Reading lists every account's inbox newsletters newest first, leaves
/// out senders unsubscribed from, opens an article in place of the
/// stream, and Archive takes it out of the stream.
#[gpui::test]
fn reading_gathers_inbox_newsletters(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let accounts: Vec<String> = store
        .accounts()
        .unwrap()
        .into_iter()
        .map(|a| a.id)
        .collect();
    act(&view, Action::OpenSubscriptions(ALL_MAIL.into()), cx);
    frame(cx);
    assert!(cx.debug_bounds("subs-reading").is_some());
    act(&view, Action::OpenReadingStream, cx);
    frame(cx);
    let all = inbox_newsletters(&store, &accounts, &HashSet::new());
    assert!(all.len() >= 2, "the sample mail has newsletters: {all:?}");
    view.read_with(cx, |this, _| {
        assert!(this.subs_stream);
        let listed: Vec<String> = this
            .visible
            .iter()
            .map(|&i| this.messages.id(i).to_owned())
            .collect();
        assert_eq!(listed, all);
    });
    assert!(cx.debug_bounds("reading-count").is_some());
    assert!(cx.debug_bounds("article-0").is_some());
    let list = cx.debug_bounds("subscription-list").unwrap();
    let pane = cx.debug_bounds("subscription-mail-pane").unwrap();
    assert!(pane.left() >= list.right(), "{list:?} {pane:?}");

    // The place is kept for the next launch.
    view.read_with(cx, |this, _| {
        let place = this.saved_place().unwrap();
        assert!(place.subscriptions && place.reading && place.sender.is_none());
    });

    // An article opens in place of the stream.
    act(&view, Action::Select(all[0].clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("reading-article-back").is_some());
    view.read_with(cx, |this, _| assert!(this.selected_ref().is_some()));

    // Archived, it leaves the stream (and the Inbox). Local POP3
    // accounts: the move needs no server.
    view.update(cx, |this, _| {
        for a in &mut this.accounts {
            a.provider = Provider::Pop3;
        }
    });
    act(&view, Action::Move(Folder::Archive), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.selected.is_none());
        assert!(!this.messages.contains(&all[0]));
        assert_eq!(this.messages.len(), all.len() - 1);
    });
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| assert!(!this.messages.contains(&all[0])));
    assert_eq!(
        store.message(&all[0]).unwrap().map(|m| m.folder),
        Some(Folder::Archive)
    );

    // A sender unsubscribed from is left out.
    let sub = view.read_with(cx, |this, _| {
        let id = this.messages.id(this.visible[0]).to_owned();
        MailSubscription::of(&store.message(&id).unwrap().unwrap()).unwrap()
    });
    view.update(cx, |this, cx| {
        this.unsubscribed.insert(sub.key());
        this.load_reading_stream(cx);
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.messages.entries().iter().all(|e| {
            store
                .message(&e.id)
                .unwrap()
                .and_then(|m| MailSubscription::of(&m))
                .is_some_and(|s| s.key() != sub.key())
        }));
    });

    // Back to the subscriptions.
    act(&view, Action::CloseSubscription, cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.subs_stream);
        assert!(this.subs_open);
    });
    assert!(cx.debug_bounds("reading-count").is_none());
}

/// Reading has no sidebar entry of its own: the switch over the
/// subscriptions shows the stream and hides it again.
#[gpui::test]
fn the_subscriptions_switch_shows_reading(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let work = store.accounts().unwrap()[0].id.clone();
    frame(cx);
    assert!(
        cx.debug_bounds(format!("nav-{work}-reading").leak())
            .is_none()
    );
    act(&view, Action::OpenSubscriptions(work.clone()), cx);
    frame(cx);
    let switch = cx.debug_bounds("subs-reading").expect("the switch");
    cx.simulate_click(switch.center(), Modifiers::none());
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.subs_open && this.subs_stream);
        assert_eq!(this.account.as_deref(), Some(work.as_str()));
        assert!(!this.messages.is_empty());
    });
    assert!(cx.debug_bounds("reading-count").is_some());
    let switch = cx.debug_bounds("subs-reading").unwrap();
    cx.simulate_click(switch.center(), Modifiers::none());
    frame(cx);
    view.read_with(cx, |this, _| assert!(this.subs_open && !this.subs_stream));
    assert!(cx.debug_bounds("reading-count").is_none());
}

/// Off at first; on, the Inbox leaves out what Reading lists (not mail
/// of senders unsubscribed from), a search still finds it, and the
/// choice is kept.
#[gpui::test]
fn inbox_can_leave_newsletters_to_reading(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let accounts: Vec<String> = store
        .accounts()
        .unwrap()
        .into_iter()
        .map(|a| a.id)
        .collect();
    act(
        &view,
        Action::OpenMailbox(ALL_MAIL.into(), Folder::Inbox.into()),
        cx,
    );
    frame(cx);
    let newsletters = inbox_newsletters(&store, &accounts, &HashSet::new());
    assert!(newsletters.len() >= 2, "{newsletters:?}");
    let shown = |view: &Entity<MailApp>, cx: &mut VisualTestContext, id: &str| {
        view.read_with(cx, |this, _| {
            this.visible.iter().any(|&i| this.messages.id(i) == id)
        })
    };
    view.read_with(cx, |this, _| assert!(!this.reading_hides_inbox));
    for id in &newsletters {
        assert!(shown(&view, cx, id), "{id} shows while the switch is off");
    }
    let total = view.read_with(cx, |this, _| this.visible.len());

    // One sender unsubscribed from stays in the Inbox.
    let kept = MailSubscription::of(&store.message(&newsletters[0]).unwrap().unwrap()).unwrap();
    view.update(cx, |this, _| {
        this.unsubscribed.insert(kept.key());
    });
    act(&view, Action::ToggleReadingHidesInbox, cx);
    frame(cx);
    let mut hidden = 0;
    for id in &newsletters {
        let m = store.message(id).unwrap().unwrap();
        let from_kept = MailSubscription::of(&m).unwrap().key() == kept.key();
        assert_eq!(shown(&view, cx, id), from_kept, "{id}");
        hidden += usize::from(!from_kept);
    }
    assert!(hidden > 0);
    view.read_with(cx, |this, _| {
        assert_eq!(this.visible.len(), total - hidden);
        assert!(this.reading_hides_inbox);
    });
    cx.run_until_parked();
    assert_eq!(
        store.preference("reading_hides_inbox").as_deref(),
        Some("1")
    );

    // Reading still lists them.
    act(&view, Action::OpenSubscriptions(ALL_MAIL.into()), cx);
    act(&view, Action::OpenReadingStream, cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        let hidden_one = newsletters
            .iter()
            .find(|id| {
                MailSubscription::of(&store.message(id).unwrap().unwrap())
                    .is_some_and(|s| s.key() != kept.key())
            })
            .unwrap();
        assert!(this.messages.contains(hidden_one));
    });

    // Off again: back in the Inbox.
    act(
        &view,
        Action::OpenMailbox(ALL_MAIL.into(), Folder::Inbox.into()),
        cx,
    );
    act(&view, Action::ToggleReadingHidesInbox, cx);
    frame(cx);
    view.read_with(cx, |this, _| assert_eq!(this.visible.len(), total));
}
