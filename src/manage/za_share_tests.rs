// Zero-access calendars shared, sealed names, published busy times, and
// hearing of changes (the event stream and pushes), against the same
// loopback Pinal Mail.
use super::*;
use crate::sync::dav::Access;
use crate::sync::za::share::{self, Person, SharedKey};
use std::time::{Duration, Instant};

fn event(uid: &str, summary: &str, day: i64) -> Vec<u8> {
    let at = chrono::DateTime::from_timestamp(
        chrono::Utc::now().timestamp().div_euclid(86_400) * 86_400 + day * 86_400 + 36_000,
        0,
    )
    .unwrap();
    let to = at + chrono::Duration::hours(1);
    let f = "%Y%m%dT%H%M%SZ";
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTART:{}\r\nDTEND:{}\r\nSUMMARY:{summary}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n", at.format(f), to.format(f)).into_bytes()
}

fn ring_of(version: u64) -> (KeyRing, [u8; 32]) {
    let (private, public) = crypto::keypair();
    let mut ring = KeyRing::default();
    ring.insert(version, private);
    (ring, public)
}

/// A backend whose account's server number is known.
fn ready(base: &str, ring: &KeyRing) -> Result<(Backend, Account, std::path::PathBuf)> {
    let (b, a, path) = setup(base, ring)?;
    b.sync(&a, Folder::Inbox, 10)?;
    let a = saved(&b, &a);
    Ok((b, a, path))
}

/// The versions of `folder`'s key `who` was given that open for them.
fn given(f: &Fake, collection: i64, who: i64, ring: &KeyRing) -> Vec<u64> {
    let folder = format!("c{collection}");
    let c = f.collections.iter().find(|c| c.id == collection).unwrap();
    let mut out: Vec<u64> = c
        .shares
        .iter()
        .filter(|s| s.0 == who)
        .flat_map(|s| s.2.clone())
        .map(|k| {
            let key: SharedKey = serde_json::from_value(k).unwrap();
            let private = share::open_key(ring, ACCOUNT, &folder, who, &key).unwrap();
            let record = f
                .records
                .iter()
                .find(|r| r.folder == folder && r.version == key.version)
                .unwrap();
            assert_eq!(crypto::public_of(&private).unwrap(), record.public);
            key.version
        })
        .collect();
    out.sort_unstable();
    out
}
fn sealed_to(f: &Fake, collection: i64) -> Vec<KeyRef> {
    let c = f.collections.iter().find(|c| c.id == collection).unwrap();
    c.objects
        .values()
        .map(|(_, d)| crypto::dav_key(d).unwrap())
        .collect()
}

#[test]
fn a_calendar_is_shared_by_its_folder_key_and_gets_a_new_one_after() -> Result<()> {
    let (ring, public) = ring_of(1);
    let (bo, bo_public) = ring_of(3);
    let (cy, cy_public) = ring_of(1);
    let mut fake = Fake::new(public);
    fake.folder_keys = true;
    fake.people = vec![
        (9, "bo@sonoran.exchange".into(), 3, bo_public),
        (11, "cy@sonoran.exchange".into(), 1, cy_public),
    ];
    let cal = fake.add_collection("calendar", "Team");
    // Kept from before there were folder keys.
    fake.put_object(
        cal,
        "old.ics",
        crypto::seal_dav(&public, &KeyRef::Service(1), &event("ev1", "Planning", 1))?,
    );
    let (server, fake) = serve(fake);
    let (b, a, path) = ready(&server.base, &ring)?;
    b.connect_pinal_calendar(&a)?;
    let href = format!("za:c{cal}");
    assert!(b.shares_calendar(&href));
    assert_eq!(b.calendar_access(&href), [Access::Read, Access::ReadWrite]);
    assert!(b.calendar_shares(&href)?.is_empty());

    // Found by address alone, their key shown to compare.
    assert!(b.find_calendar_people(&href, "Bo")?.is_empty());
    assert!(
        b.find_calendar_people(&href, "no@sonoran.exchange")?
            .is_empty()
    );
    let found = b.find_calendar_people(&href, "bo@sonoran.exchange")?;
    assert_eq!(
        crate::manage::backend::offered_fingerprint(&found[0].href),
        Some(share::fingerprint(&bo_public))
    );
    b.share_calendar(&href, &found[0].href, Some(Access::ReadWrite))?;
    let folder = |v| KeyRef::Folder(format!("c{cal}"), v);
    {
        let f = fake.lock().unwrap();
        assert_eq!(given(&f, cal, 9, &bo), [1]);
        assert_eq!(sealed_to(&f, cal), [folder(1)], "what Bo couldn't open");
        assert_eq!(f.collections[0].shares[0].1, "write");
    }
    let who = b.find_calendar_people(&href, "cy@sonoran.exchange")?;
    b.share_calendar(&href, &who[0].href, Some(Access::Read))?;
    // Known by their account now, no key to compare again.
    let shares = b.calendar_shares(&href)?;
    assert_eq!(
        shares
            .iter()
            .map(|s| (s.principal.as_str(), s.access))
            .collect::<Vec<_>>(),
        [("za:a9", Access::ReadWrite), ("za:a11", Access::Read)]
    );
    b.share_calendar(&href, "za:a9", Some(Access::Read))?;
    assert_eq!(fake.lock().unwrap().collections[0].shares[0].1, "read");
    // The server names another key for Cy: said so, and nothing is sealed
    // to it when Bo is taken off.
    let (_, other) = ring_of(1);
    fake.lock().unwrap().people[1].3 = other;
    let shares = b.calendar_shares(&href)?;
    assert_eq!(
        crate::manage::backend::offered_fingerprint(&shares[1].principal),
        Some(share::fingerprint(&other))
    );
    b.share_calendar(&href, "za:a9", None)?;
    {
        let f = fake.lock().unwrap();
        assert_eq!(f.collections[0].shares.len(), 1);
        assert_eq!(
            given(&f, cal, 11, &cy),
            [1],
            "never sealed to the other key"
        );
        assert_eq!(sealed_to(&f, cal), [folder(2)], "to a key Bo never had");
    }
    // Shared with Cy again, by the key they said is theirs.
    fake.lock().unwrap().people[1].3 = cy_public;
    b.share_calendar(&href, "za:a11", Some(Access::Read))?;
    assert_eq!(given(&fake.lock().unwrap(), cal, 11, &cy), [1, 2]);
    // The owner's own reading carries on.
    b.sync_calendar()?;
    assert_eq!(b.calendar_events()[0].event.summary, "Planning");
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn a_calendar_shared_with_the_account_opens_with_its_owners_key() -> Result<()> {
    let (ring, public) = ring_of(1);
    let me = Person {
        account: ACCOUNT,
        address: String::new(),
        version: 1,
        public,
    };
    let (folder_private, folder_public) = crypto::keypair();
    let (_, owner_service) = crypto::keypair();
    let mut fake = Fake::new(public);
    let mine = fake.add_collection("calendar", "Mine");
    let cal = fake.add_collection("calendar", "Ana's");
    let id = format!("c{cal}");
    let key = KeyRef::Folder(id.clone(), 1);
    fake.put_object(
        cal,
        "a.ics",
        crypto::seal_dav(&folder_public, &key, &event("ev-shared", "Offsite", 1))?,
    );
    // Sealed to Ana's service key, of a version this account's isn't at:
    // left out, never a reason to sign in again.
    fake.put_object(
        cal,
        "b.ics",
        crypto::seal_dav(
            &owner_service,
            &KeyRef::Service(6),
            &event("ev9", "Hidden", 2),
        )?,
    );
    let keys = json!([{"version": 1, "fv": 1,
        "sealed": crypto::b64(&share::seal_key(&folder_private, 5, &id, 1, &me)?)}]);
    let c = fake.collections.iter_mut().find(|c| c.id == cal).unwrap();
    c.sealed =
        json!({"name": crypto::b64(&crypto::seal_dav(&folder_public, &key, b"Ana's plans")?)})
            .as_object()
            .cloned()
            .unwrap();
    c.from = Some((5, "ana@sonoran.exchange".into(), "write".into(), keys));
    let (server, fake) = serve(fake);
    let (b, a, path) = ready(&server.base, &ring)?;
    b.connect_pinal_calendar(&a)?;
    let href = format!("za:c{cal}");
    let listed = |b: &Backend| b.calendars().into_iter().find(|c| c.href == href);
    let shown = listed(&b).unwrap();
    assert_eq!(
        (shown.name.as_str(), shown.shared_by.as_str()),
        ("Ana's plans", "ana@sonoran.exchange")
    );
    assert!(shown.writable && shown.joined && !b.shares_calendar(&href));
    let events = b.calendar_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.summary, "Offsite");
    assert!(b.rename_calendar(&href, "Mine now", "").is_err());

    // Ana is busy then; this account isn't.
    let now = chrono::Utc::now().timestamp();
    let asked = [
        "bob@sonoran.exchange",
        "ana@sonoran.exchange",
        "x@example.org",
    ];
    let busy = b.free_busy(
        "bob@sonoran.exchange",
        &asked.map(str::to_owned),
        now,
        now + 5 * 86_400,
    )?;
    assert_eq!(
        busy.iter()
            .map(|f| (f.attendee.as_str(), f.busy.len()))
            .collect::<Vec<_>>(),
        [("bob@sonoran.exchange", 0), ("ana@sonoran.exchange", 1)]
    );

    // Changed here: sealed to Ana's folder key, which she opens.
    let mut e = events[0].event.clone();
    e.summary = "Offsite in Tucson".into();
    b.save_event(e.clone(), None)?;
    {
        let f = fake.lock().unwrap();
        let c = f.collections.iter().find(|c| c.id == cal).unwrap();
        let data = &c.objects["a.ics"].1;
        assert_eq!(crypto::dav_key(data)?, key);
        let mut hers = KeyRing::default();
        hers.insert_folder(&id, 1, folder_private.clone());
        assert!(String::from_utf8_lossy(&crypto::open_dav(&hers, data)?).contains("Tucson"));
    }
    // To read only: a change is refused before it's sent.
    fake.lock()
        .unwrap()
        .collections
        .iter_mut()
        .find(|c| c.id == cal)
        .unwrap()
        .from
        .as_mut()
        .unwrap()
        .2 = "read".into();
    b.sync_calendar()?;
    assert!(!listed(&b).unwrap().writable);
    assert!(b.save_event(e, None).is_err());
    // Left: gone here, the account's own calendar untouched.
    b.delete_calendar(&href)?;
    b.sync_calendar()?;
    assert!(listed(&b).is_none() && b.calendar_events().is_empty());
    assert!(
        fake.lock()
            .unwrap()
            .collections
            .iter()
            .any(|c| c.id == mine)
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn the_accounts_own_calendar_is_never_taken_as_someone_elses() -> Result<()> {
    let (ring, public) = ring_of(1);
    let mut fake = Fake::new(public);
    fake.folder_keys = true;
    let cal = fake.add_collection("calendar", "Mine");
    let (server, fake) = serve(fake);
    let (b, a, path) = ready(&server.base, &ring)?;
    b.connect_pinal_calendar(&a)?;
    let folder = format!("c{cal}");
    assert!(
        fake.lock()
            .unwrap()
            .records
            .iter()
            .any(|r| r.folder == folder)
    );
    // The server says it's another's, with a key it made.
    let (private, _) = crypto::keypair();
    let me = Person {
        account: ACCOUNT,
        address: String::new(),
        version: 1,
        public,
    };
    let sealed = share::seal_key(&private, 5, &format!("c{cal}"), 9, &me)?;
    fake.lock().unwrap().collections[0].from = Some((
        5,
        "eve@sonoran.exchange".into(),
        "write".into(),
        json!([{"version": 9, "fv": 1, "sealed": crypto::b64(&sealed)}]),
    ));
    b.sync_calendar()?;
    assert!(b.calendars().is_empty());
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn names_are_sealed_here_once_asked_and_busy_times_published() -> Result<()> {
    let (ring, public) = ring_of(1);
    let mut fake = Fake::new(public);
    fake.folder_keys = true;
    let cal = fake.add_collection("calendar", "Home");
    fake.put_object(
        cal,
        "a.ics",
        crypto::seal_dav(&public, &KeyRef::Service(1), &event("ev1", "Dentist", 1))?,
    );
    let (server, fake) = serve(fake);
    let (b, a, path) = ready(&server.base, &ring)?;
    b.connect_pinal_calendar(&a)?;
    assert!(b.pinal_fingerprint(&a.id).is_some());
    assert!(!b.pinal_seals_names(&a.id));
    b.set_pinal_seals_names(&a, true)?;
    assert!(b.pinal_seals_names(&a.id));
    let href = format!("za:c{cal}");
    b.rename_calendar(&href, "Clinic visits", "#112233")?;
    let made = b.create_calendar("Therapy", "")?;
    assert_eq!(made.name, "Therapy");
    let seen = server.seen.lock().unwrap().clone();
    for r in &seen {
        let body = String::from_utf8_lossy(&r.body).into_owned();
        assert!(
            !body.contains("Clinic") && !body.contains("Therapy") && !body.contains("#112233"),
            "{} {}",
            r.method,
            r.path
        );
    }
    b.sync_calendar()?;
    let names: Vec<String> = b.calendars().into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["Clinic visits", "Therapy"]);

    // Busy times: none until asked, then only when they change.
    assert!(fake.lock().unwrap().busy.is_none() && !b.pinal_busy_on(""));
    b.set_pinal_busy("", true)?;
    b.sync_calendar()?;
    {
        let f = fake.lock().unwrap();
        let sent = f.busy.as_ref().unwrap();
        assert_eq!(sent["busy"].as_array().unwrap().len(), 1);
        assert!(!sent.to_string().contains("Dentist"));
        assert_eq!(f.busy_puts, 1);
    }
    fake.lock().unwrap().put_object(
        cal,
        "b.ics",
        crypto::seal_dav(&public, &KeyRef::Service(1), &event("ev2", "Lunch", 3))?,
    );
    b.sync_calendar()?;
    assert_eq!(fake.lock().unwrap().busy_puts, 2);
    b.set_pinal_busy("", false)?;
    assert!(fake.lock().unwrap().busy.is_none());
    // Disconnected with it on: withdrawn, as nothing would keep it right.
    b.set_pinal_busy("", true)?;
    b.disconnect_calendar()?;
    assert!(fake.lock().unwrap().busy.is_none());
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

fn until(what: &str, done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < Duration::from_secs(20), "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn changes_are_heard_from_the_stream_or_asked_for_without_one() -> Result<()> {
    for events in [true, false] {
        let (ring, public) = ring_of(1);
        let mut fake = Fake::new(public);
        fake.events = events;
        let cal = fake.add_collection("calendar", "Calendar");
        fake.deliver("Projects", &mail("Plan", "One."), 1);
        let (server, fake) = serve(fake);
        let (b, a, path) = ready(&server.base, &ring)?;
        let projects = Mailbox::Remote("Projects".into());
        b.sync(&a, projects.clone(), 10)?;
        b.connect_pinal_calendar(&a)?;
        let b = Arc::new(b);
        let heard = Arc::new(M::new(Vec::new()));
        let hear = heard.clone();
        b.watch_inbox(&a, move |m| hear.lock().unwrap().push(m));
        let asked = |what: &str| {
            let seen = server.seen.lock().unwrap();
            seen.iter().filter(|r| r.path.starts_with(what)).count()
        };
        until("watching", || asked("/v1/mail/za/events") > 0);
        // Everything is as read: nothing to say.
        std::thread::sleep(Duration::from_millis(200));
        assert!(heard.lock().unwrap().is_empty());
        fake.lock()
            .unwrap()
            .deliver("Projects", &mail("Plan 2", "Two."), 1);
        until("the folder", || heard.lock().unwrap().contains(&projects));
        fake.lock()
            .unwrap()
            .deliver("INBOX", &mail("Hello", "Hi."), 1);
        let inbox = Mailbox::Standard(Folder::Inbox);
        until("the inbox", || heard.lock().unwrap().contains(&inbox));
        let said = heard.lock().unwrap().len();
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(heard.lock().unwrap().len(), said, "each change once");
        if events {
            fake.lock().unwrap().put_object(
                cal,
                "a.ics",
                crypto::seal_dav(&public, &KeyRef::Service(1), &event("e", "Standup", 1))?,
            );
            until("the calendar", || b.refresh_pushed_pim().calendars);
            assert_eq!(b.calendar_events()[0].event.summary, "Standup");
        } else {
            assert_eq!(asked("/v1/mail/za/events"), 1, "not asked again soon");
        }
        b.stop_watching(&a.id);
        let _ = crate::sys::fs::remove_dir_all(path);
    }
    Ok(())
}

#[test]
fn pushes_are_subscribed_to_verified_and_read() -> Result<()> {
    let (ring, public) = ring_of(1);
    let mut fake = Fake::new(public);
    fake.events = true;
    let (server, fake) = serve(fake);
    let (b, a, path) = ready(&server.base, &ring)?;
    // As the distributor would: a token, then its endpoint.
    b.store.set_preference(
        &format!("za_push:{}", a.id),
        &json!({"token": "t-1"}).to_string(),
    )?;
    assert_eq!(b.za_push_tokens(), ["t-1"]);
    b.web_push_endpoint("t-1", "https://push.example/abc")?;
    let sent = fake.lock().unwrap().push.clone().unwrap();
    assert_eq!(sent["url"], "https://push.example/abc");
    assert_eq!(sent["types"], json!(["mail"]));
    let push = |v: Value| {
        crate::sync::webpush::encrypt_for_test(
            sent["keys"]["p256dh"].as_str().unwrap(),
            sent["keys"]["auth"].as_str().unwrap(),
            v.to_string().as_bytes(),
        )
        .unwrap()
    };
    super::super::jmap_push::TEST_REPLACED
        .lock()
        .unwrap()
        .insert(a.id.clone());
    assert!(!b.za_push_live(&a), "not before it's verified");
    let code = push(
        json!({"@type": "PushVerification", "pushSubscriptionId": "zp4", "verificationCode": "code-1"}),
    );
    assert!(b.web_push_message("t-1", &code)?.is_none());
    assert!(fake.lock().unwrap().push_verified && b.za_push_live(&a));
    let change = |id: &str| {
        push(
            json!({"@type": "ZaStateChange", "state": "s", "changed": {id: 9}, "destroyed": [], "mailboxesChanged": false}),
        )
    };
    assert_eq!(
        b.web_push_message("t-1", &change("m1"))?.map(|x| x.id),
        Some(a.id.clone())
    );
    assert!(b.web_push_message("t-1", &change("c1"))?.is_none());
    assert!(b.web_push_message("t-1", b"not encrypted").is_err());
    // Dropped by the server: subscribed again with the next registration.
    let kept = |b: &Backend| b.store.preference(&format!("za_push:{}", a.id));
    fake.lock().unwrap().push = None;
    b.za_push_renew(&a)?;
    assert!(fake.lock().unwrap().push.is_some() && !b.za_push_live(&a));
    b.web_push_disable_all();
    assert!(fake.lock().unwrap().push.is_none() && kept(&b).is_none());
    super::super::jmap_push::TEST_REPLACED
        .lock()
        .unwrap()
        .remove(&a.id);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}
