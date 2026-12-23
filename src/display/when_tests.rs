//! Reading typed dates and times (Local AI), with the trained model copied
//! in where installing puts it (tests don't download). The model runs with
//! Picacho's own runtime everywhere, so these run on macOS too.
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::local_ai;
use std::prelude::v1::test;

/// A store with one IMAP account and a message in its inbox.
fn mailbox() -> Arc<Store> {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    store
        .save_messages(&[Mail {
            id: format!("{}:INBOX:1:1", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            uid: 1,
            from: "jo@acme.test".into(),
            sender: "Jo".into(),
            to: "work@example.com".into(),
            subject: "Lunch?".into(),
            snippet: "Are you free this week?".into(),
            body: "Are you free this week?".into(),
            date: chrono::Utc::now().timestamp() - 60,
            unread: true,
            message_id: "<1@acme.test>".into(),
            ..Mail::default()
        }])
        .unwrap();
    store
}

/// The date and time model, where installing puts it.
fn install_when(store: &Store) {
    let dir = local_ai::models_dir(store);
    crate::sys::fs::create_dir_all(&dir).unwrap();
    crate::sys::fs::copy(local_ai::test_model("tbs-v1.bin"), dir.join("tbs-v1.bin")).unwrap();
}

#[gpui::test]
fn typed_dates_are_off_until_turned_on_and_need_local_ai(cx: &mut TestAppContext) {
    let store = mailbox();
    let (view, cx) = open(store.clone(), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.understand_dates && this.when.is_none())
    });
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    assert!(cx.debug_bounds("local-ai-when").is_some());
    assert!(cx.debug_bounds("model-tbs").is_some());
    act(&view, Action::SetUnderstandDates(true), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.understand_dates && !this.when_busy)
    });
    assert!(!local_ai::models_dir(&store).exists());
}

#[gpui::test]
fn a_typed_time_sets_the_snooze_picker_and_the_model_goes_when_turned_off(cx: &mut TestAppContext) {
    let store = mailbox();
    install_when(&store);
    let (view, cx) = open(store.clone(), cx);
    // Off: the picker has no field to type in.
    let id = view.read_with(cx, |this, _| this.messages[0].id.clone());
    act(&view, Action::SnoozeMenu(vec![id.clone()]), cx);
    view.read_with(cx, |this, cx| {
        assert!(!this.picker.as_ref().unwrap().read(cx).can_type())
    });
    act(&view, Action::Close, cx);

    act(&view, Action::SetLocalAi(true), cx);
    act(&view, Action::SetUnderstandDates(true), cx);
    view.read_with(cx, |this, _| {
        assert!(this.understand_dates && this.when.is_some() && this.when_error.is_none())
    });
    assert_eq!(
        store.preference(local_ai::WHEN_PREFERENCE).as_deref(),
        Some("true")
    );
    act(&view, Action::SnoozeMenu(vec![id.clone()]), cx);
    frame(cx);
    assert!(cx.debug_bounds("snooze-typed").is_some());
    let picker = view.read_with(cx, |this, _| this.picker.clone().unwrap());
    picker.update_in(cx, |p, w, cx| p.type_time("tomorow at 6pm pls", w, cx));
    frame(cx);
    assert!(cx.debug_bounds("snooze-typed-hint").is_some());
    let want = {
        use chrono::TimeZone;
        let day = chrono::Local::now().date_naive() + chrono::Days::new(1);
        chrono::Local
            .from_local_datetime(&day.and_hms_opt(18, 0, 0).unwrap())
            .earliest()
            .unwrap()
            .timestamp()
    };
    picker.read_with(cx, |p, _| assert_eq!(p.chosen(), Some(want)));
    // Text without a time leaves the choice as it was.
    picker.update_in(cx, |p, w, cx| p.type_time("hello there", w, cx));
    picker.read_with(cx, |p, _| assert_eq!(p.chosen(), Some(want)));
    act(&view, Action::Close, cx);

    // Turning the feature off deletes the model and removes the field.
    act(&view, Action::SetUnderstandDates(false), cx);
    view.read_with(cx, |this, _| assert!(this.local_ai && this.when.is_none()));
    assert!(!local_ai::WHEN.is_installed(&store));
    assert_eq!(
        store.preference(local_ai::WHEN_PREFERENCE).as_deref(),
        Some("false")
    );
}

#[gpui::test]
fn the_date_model_loads_at_launch_and_deleting_it_turns_its_feature_off(cx: &mut TestAppContext) {
    let store = mailbox();
    install_when(&store);
    store
        .set_preference(local_ai::ENABLED_PREFERENCE, "true")
        .unwrap();
    store
        .set_preference(local_ai::WHEN_PREFERENCE, "true")
        .unwrap();
    let (view, cx) = open(store.clone(), cx);
    view.read_with(cx, |this, _| {
        assert!(this.when.is_some(), "loaded at launch");
        assert!(this.otp.is_none(), "code hiding stays off");
    });
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    assert!(cx.debug_bounds("model-delete-tbs").is_some());
    act(&view, Action::AskDeleteModel("tbs".into()), cx);
    act(&view, Action::DeleteModel("tbs".into()), cx);
    view.read_with(cx, |this, _| {
        assert!(this.local_ai && !this.understand_dates && this.when.is_none())
    });
    assert!(!local_ai::WHEN.is_installed(&store));
    // Turning Local AI off turns the feature off too.
    install_when(&store);
    act(&view, Action::SetUnderstandDates(true), cx);
    view.read_with(cx, |this, _| assert!(this.when.is_some()));
    act(&view, Action::SetLocalAi(false), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.understand_dates && this.when.is_none())
    });
    assert!(!local_ai::models_dir(&store).exists());
}

/// Tasks' Due fields read words with the model and say under the field
/// what they were read as; days (a vacation reply's, a repeat's last) read
/// words too. A task's due date is read on this computer's clock, never in
/// the zone last chosen for an event.
#[gpui::test]
fn every_date_field_reads_words_with_the_model(cx: &mut TestAppContext) {
    use chrono::{Datelike, TimeZone, Timelike};
    let store = mailbox();
    install_when(&store);
    store
        .set_preference(local_ai::ENABLED_PREFERENCE, "true")
        .unwrap();
    store
        .set_preference(local_ai::WHEN_PREFERENCE, "true")
        .unwrap();
    // Somewhere to keep tasks (out of reach: nothing is read), so the
    // Tasks view offers to add one.
    store
        .set_preference(
            "calendar_server",
            r#"{"url":"http://127.0.0.1:9","user":"ana"}"#,
        )
        .unwrap();
    store
        .set_preference(
            "calendars",
            r#"[{"href":"http://127.0.0.1:9/cal/","name":"Home","writable":true}]"#,
        )
        .unwrap();
    let (view, cx) = open(store, cx);
    view.update(cx, |this, _| {
        // An event was last edited in a zone far from this computer's.
        this.event_zone_chosen = Some(chrono_tz::Pacific::Kiritimati);
    });
    let tomorrow = chrono::Local::now().date_naive() + chrono::Days::new(1);
    let five = chrono::Local
        .from_local_datetime(&tomorrow.and_hms_opt(17, 0, 0).unwrap())
        .earliest()
        .unwrap()
        .timestamp();
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.read_when_in("tomorrow at 5pm", None).map(|(t, ..)| t),
            Some(five),
            "a task's due date, on this computer's clock"
        );
        let friday = this.read_day("next friday").expect("a day");
        assert_eq!(friday.weekday(), chrono::Weekday::Fri);
        assert!(friday > chrono::Local::now().date_naive());
        // The written format still comes first, as a date.
        assert_eq!(
            this.read_day("2027-06-30"),
            chrono::NaiveDate::from_ymd_opt(2027, 6, 30)
        );
        assert_eq!(this.read_day("not a day at all"), None);
    });
    // The Tasks view's quick Due field says what it read.
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Tasks,
        )),
        cx,
    );
    view.update_in(cx, |this, w, cx| {
        let due = this.tasks.quick_due.clone();
        due.update(cx, |s, cx| s.set_text("tomorrow at 5pm", w, cx));
    });
    frame(cx);
    assert!(cx.debug_bounds("tasks-quick-due-hint").is_some());
    // The written format needs no saying.
    view.update_in(cx, |this, w, cx| {
        let due = this.tasks.quick_due.clone();
        due.update(cx, |s, cx| s.set_text("2027-06-30", w, cx));
    });
    frame(cx);
    assert!(cx.debug_bounds("tasks-quick-due-hint").is_none());
    let read = view.read_with(cx, |this, _| this.read_when_in("tomorrow at 5pm", None));
    let at = chrono::DateTime::from_timestamp(read.unwrap().0, 0)
        .unwrap()
        .with_timezone(&chrono::Local);
    assert_eq!((at.date_naive(), at.hour()), (tomorrow, 17));
}
