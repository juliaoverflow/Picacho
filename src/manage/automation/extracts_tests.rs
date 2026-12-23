//! Parcels, receipts and trips read for other programs: gathered from the
//! mail programs may read alone, as the Summary lists them, a page at a
//! time.
use super::*;
use crate::manage::model::{Account, Folder, Mail, Provider};
use std::path::PathBuf;

fn temp_store() -> (Store, PathBuf) {
    let dir = crate::sys::temp_dir().join(format!("picacho-extracts-{}", uuid::Uuid::new_v4()));
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    (
        crate::manage::automation::letting_programs(Store::open_with_keys(&dir, keys).unwrap()),
        dir,
    )
}

fn account(provider: Provider, email: &str) -> Account {
    let mut a = Account::new(provider);
    a.email = email.into();
    a.name = email.into();
    a
}

fn failure(reply: Result<Reply, Reply>) -> Failure {
    match reply {
        Err(Reply::Failed { error, .. }) => error,
        other => panic!("refused: {other:?}"),
    }
}

/// A receipt from `shop` for `total`, sent at `date`.
fn receipt(id: &str, a: &Account, shop: &str, total: &str, date: i64) -> Mail {
    Mail {
        id: id.into(),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: format!("billing@{}.example", shop.to_lowercase()).into(),
        sender: shop.into(),
        subject: format!("Your receipt from {shop}"),
        body: Some(format!("Order total: {total}\nThank you for your visit.")).into(),
        message_id: format!("<{id}@{}.example>", shop.to_lowercase()),
        date,
        ..Mail::default()
    }
}

/// A shop's mail saying order `order` shipped with UPS.
fn shipped(id: &str, a: &Account, order: &str, date: i64) -> Mail {
    Mail {
        id: id.into(),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: "orders@shop.example".into(),
        sender: "Shop".into(),
        subject: format!("Your order #{order} has shipped"),
        body: Some(format!(
            "Your package for order #{order} is on the way via UPS."
        ))
        .into(),
        message_id: format!("<{id}@shop.example>"),
        date,
        ..Mail::default()
    }
}

/// An airline's confirmation of `number` from `route` on `day`.
fn flight(id: &str, a: &Account, number: &str, route: &str, day: &str, sent: i64) -> Mail {
    Mail {
        id: id.into(),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: "unitedairlines@united.com".into(),
        sender: "United".into(),
        subject: "Your flight confirmation".into(),
        body: Some(format!(
            "Confirmation number: K7XQ2M\n{day}\nFlight {number}\n{route}\nDepart 8:30 AM Arrive 4:05 PM\nGate F12"
        )).into(),
        message_id: format!("<{id}@united.com>"),
        date: sent,
        ..Mail::default()
    }
}

fn receipts_page(
    store: &Store,
    asked: ExtractsRequest,
) -> (Vec<ReceiptInfo>, Vec<AmountInfo>, usize, Option<String>) {
    let gate = Gate::load(store, Client::Cli);
    let asked = match Request::ReceiptsList(asked).checked() {
        Ok(Request::ReceiptsList(asked)) => asked,
        other => panic!("checked: {other:?}"),
    };
    match receipts_list(store, &gate, &asked) {
        Ok(Reply::Receipts {
            receipts,
            spent,
            total,
            next_cursor,
            has_more,
            untrusted_content: true,
        }) => {
            assert_eq!(has_more, next_cursor.is_some());
            (receipts, spent, total, next_cursor)
        }
        other => panic!("receipts: {other:?}"),
    }
}

#[test]
fn receipts_come_from_mail_programs_may_read() {
    let (store, dir) = temp_store();
    let work = account(Provider::Imap, "ana@work.example");
    let home = account(Provider::Imap, "ana@home.example");
    let proton = account(Provider::Proton, "ana@proton.example");
    for a in [&work, &home, &proton] {
        store.save_account(a).unwrap();
    }
    let now = chrono::Utc::now().timestamp();
    store
        .save_messages(&[
            receipt("r1", &work, "Coffee", "$7.50", now - 3600),
            receipt("r2", &work, "Bakery", "$4.25", now - 7200),
            Mail {
                folder: Folder::Other,
                remote_folder: "Private".into(),
                ..receipt("r3", &work, "Pharmacy", "$19.00", now - 60)
            },
            receipt("r4", &home, "Books", "$30.00", now - 120),
            receipt("r5", &proton, "Secret", "$99.00", now - 30),
        ])
        .unwrap();
    // Every account programs see, and every folder: newest first.
    let (listed, spent, total, next) = receipts_page(&store, ExtractsRequest::default());
    let merchants: Vec<&str> = listed.iter().map(|r| r.merchant.as_str()).collect();
    assert_eq!(
        merchants,
        ["Pharmacy", "Books", "Coffee", "Bakery"],
        "{listed:?}"
    );
    assert_eq!((total, next), (4, None));
    // Never what a zero-access mailbox says.
    assert!(listed.iter().all(|r| r.account != proton.id));
    let coffee = &listed[2];
    assert_eq!(coffee.kind, "purchase");
    assert_eq!(coffee.messages, ["r1"]);
    assert_eq!(coffee.account_email, "ana@work.example");
    assert_eq!(
        coffee.link,
        crate::manage::system_search::link(&work.id, "r1")
    );
    let paid = coffee.total.as_ref().unwrap();
    assert_eq!(
        (paid.cents, paid.currency.as_str(), paid.display.as_str()),
        (750, "USD", "$7.50")
    );
    assert_eq!(spent.len(), 1);
    assert_eq!(spent[0].cents, 750 + 425 + 1900 + 3000);

    // One account's, a page at a time.
    let one = ExtractsRequest {
        account: Some("ana@work.example".into()),
        limit: 2,
        ..ExtractsRequest::default()
    };
    let (page, _, total, next) = receipts_page(&store, one.clone());
    assert_eq!(total, 3);
    assert_eq!(page.len(), 2);
    let (rest, _, _, last) = receipts_page(
        &store,
        ExtractsRequest {
            cursor: next.clone(),
            ..one.clone()
        },
    );
    assert_eq!(rest.len(), 1);
    assert_eq!(rest[0].merchant, "Bakery");
    assert!(last.is_none());
    // A cursor is for its own list.
    assert!(matches!(
        Request::ParcelsList(ExtractsRequest {
            cursor: next,
            ..one
        })
        .checked(),
        Err(Reply::Failed {
            error: Failure::BadRequest,
            ..
        })
    ));

    // Folders and accounts kept from programs, and receipts hidden from
    // the Summary, are left out; the totals with them.
    let mut settings = AutomationSettings::load(&store);
    let ids = vec![work.id.clone(), home.id.clone(), proton.id.clone()];
    settings.set_account(&home.id, false, &ids);
    settings.set_mailbox(&work.id, "remote:Private", true);
    settings.save(&store).unwrap();
    let hidden = vec![listed[3].key.clone()];
    store
        .set_preference(
            crate::manage::receipts::HIDDEN_PREFERENCE,
            &serde_json::to_string(&hidden).unwrap(),
        )
        .unwrap();
    let (listed, spent, total, _) = receipts_page(&store, ExtractsRequest::default());
    let merchants: Vec<&str> = listed.iter().map(|r| r.merchant.as_str()).collect();
    assert_eq!(merchants, ["Coffee"]);
    assert_eq!((total, spent[0].cents), (1, 750));
    let gate = Gate::load(&store, Client::Cli);
    assert_eq!(
        failure(receipts_list(
            &store,
            &gate,
            &ExtractsRequest {
                account: Some(home.id.clone()),
                ..ExtractsRequest::default()
            }
        )),
        Failure::NoSuchAccount
    );
    // Below Read mail: refused.
    let mut settings = AutomationSettings::load(&store);
    settings.scope = Some(Scope::ReadMetadata);
    settings.save(&store).unwrap();
    let gate = Gate::load(&store, Client::Cli);
    for reply in [
        receipts_list(&store, &gate, &ExtractsRequest::default()),
        parcels_list(&store, &gate, &ExtractsRequest::default()),
        trips_list(&store, &gate, &TripsRequest::default()),
    ] {
        assert_eq!(failure(reply), Failure::Scope);
    }
    crate::sys::fs::remove_dir_all(dir).ok();
}

#[test]
fn parcels_and_trips_are_listed_as_the_summary_has_them() {
    let (store, dir) = temp_store();
    let work = account(Provider::Imap, "ana@work.example");
    store.save_account(&work).unwrap();
    let now = chrono::Utc::now();
    let day = |d: i64| {
        (now + chrono::Duration::days(d))
            .format("%a, %b %-d, %Y")
            .to_string()
    };
    let sent = now.timestamp() - 86_400;
    let mut old = flight(
        "old",
        &work,
        "UA 9",
        "SFO → SEA",
        &day(-30),
        sent - 40 * 86_400,
    );
    old.body = old.body.map(|b| b.replace("K7XQ2M", "ZZ11YY")).into();
    store
        .save_messages(&[
            shipped("s1", &work, "ORD-1001", sent),
            flight("out", &work, "UA 1234", "SFO → HNL", &day(10), sent),
            flight("back", &work, "UA 1235", "HNL → SFO", &day(17), sent),
            old,
        ])
        .unwrap();
    let gate = Gate::load(&store, Client::Cli);
    let Ok(Reply::Parcels { parcels, total, .. }) =
        parcels_list(&store, &gate, &ExtractsRequest::default())
    else {
        panic!("parcels");
    };
    assert_eq!(total, 1, "{parcels:?}");
    let p = &parcels[0];
    assert_eq!(p.order.as_deref(), Some("ORD-1001"));
    assert_eq!(p.status, "shipped");
    assert!(!p.delivered && !p.manual);
    assert_eq!(p.messages, ["s1"]);
    // A parcel hidden from the Summary is left out.
    let hide = crate::manage::parcels::Override {
        ids: vec!["x".into()],
        status: None,
        hidden: true,
        name: None,
        sender: None,
        set: 0,
    };
    let Ok(Reply::Parcels { parcels: all, .. }) =
        parcels_list(&store, &gate, &ExtractsRequest::default())
    else {
        panic!("parcels");
    };
    assert_eq!(all.len(), 1);
    let tracked_ids: Vec<String> = {
        let found = store
            .scan_findings(std::slice::from_ref(&work.id), false, || None)
            .unwrap();
        crate::manage::parcels::summarize(found.parcels)[0]
            .ids
            .clone()
    };
    store
        .set_preference(
            crate::manage::parcels::OVERRIDES_PREFERENCE,
            &serde_json::to_string(&[crate::manage::parcels::Override {
                ids: tracked_ids,
                ..hide
            }])
            .unwrap(),
        )
        .unwrap();
    let Ok(Reply::Parcels { parcels, total, .. }) =
        parcels_list(&store, &gate, &ExtractsRequest::default())
    else {
        panic!("parcels");
    };
    assert!(parcels.is_empty() && total == 0);

    // Trips: every one, or those not over.
    let trips = |upcoming: bool| match trips_list(
        &store,
        &gate,
        &TripsRequest {
            upcoming,
            ..TripsRequest::default()
        },
    ) {
        Ok(Reply::Trips { trips, .. }) => trips,
        other => panic!("trips: {other:?}"),
    };
    let all = trips(false);
    assert_eq!(all.len(), 2, "{all:#?}");
    let ahead = trips(true);
    assert_eq!(ahead.len(), 1);
    let t = &ahead[0];
    assert!(t.upcoming && !t.cancelled);
    assert_eq!(t.title, "Trip to Honolulu");
    assert_eq!(t.confirmations, ["K7XQ2M"]);
    assert_eq!(t.segments.len(), 2);
    let out = &t.segments[0];
    assert_eq!(out.kind, "flight");
    assert_eq!(out.number.as_deref(), Some("UA 1234"));
    assert_eq!(out.gate.as_deref(), Some("F12"));
    assert_eq!(
        out.from.as_ref().and_then(|p| p.code.as_deref()),
        Some("SFO")
    );
    let start = out.start.as_ref().unwrap();
    assert!(
        start.local.ends_with("T08:30") && !start.date_only,
        "{start:?}"
    );
    assert_eq!(out.messages, ["out"]);
    assert_eq!(t.first_day.as_deref().map(str::len), Some(10));
    crate::sys::fs::remove_dir_all(dir).ok();
}

#[test]
fn a_page_keeps_to_its_bytes_and_links_to_the_web() {
    let items: Vec<String> = (0..10).map(|i| format!("{i}")).collect();
    let big = MAX_EXTRACT_PAGE_BYTES / 3;
    let (page, next, more) = page_of(&items, &Start::First, 100, "parcels_list", "f", |i| {
        format!("{i}{}", "x".repeat(big))
    });
    // Two fit, a third would pass the bound.
    assert_eq!(page.len(), 2);
    assert!(more);
    let next = next.unwrap();
    let start = paging::start("parcels_list", "f", Some(&next), None).unwrap();
    assert_eq!(start, Start::Offset(2));
    // One alone is never too large to give.
    let (page, ..) = page_of(&items, &Start::Offset(9), 100, "parcels_list", "f", |_| {
        "y".repeat(2 * MAX_EXTRACT_PAGE_BYTES)
    });
    assert_eq!(page.len(), 1);
    // Small ones, by the limit.
    let (page, next, more) = page_of(&items, &Start::Offset(8), 1, "parcels_list", "f", |i| {
        i.clone()
    });
    assert_eq!((page, more), (vec!["8".to_owned()], true));
    assert!(next.is_some());
    let (page, next, more) = page_of(&items, &Start::Offset(50), 5, "parcels_list", "f", |i| {
        i.clone()
    });
    assert!(page.is_empty() && next.is_none() && !more);

    for (link, kept) in [
        ("https://www.ups.com/track?n=1", true),
        ("HTTP://example.com/x", true),
        ("javascript:alert(1)", false),
        ("file:///etc/passwd", false),
        ("https://a.example/\nInjected", false),
        ("https://a.example/ b", false),
        ("", false),
    ] {
        assert_eq!(web_link(Some(link)).is_some(), kept, "{link}");
    }
    assert!(web_link(Some(&format!("https://a.example/{}", "a".repeat(MAX_PATH)))).is_none());
    // Fields: one line, cut, invisible characters out.
    assert_eq!(opt(Some("  ")), None);
    assert_eq!(
        opt(Some("UPS\u{200b}\n Ground")).as_deref(),
        Some("UPS Ground")
    );
    assert_eq!(
        line_of(&"a".repeat(MAX_EXTRACT_FIELD + 5)).chars().count(),
        MAX_EXTRACT_FIELD
    );
}

#[test]
fn secrets_are_hidden_and_identifiers_kept() {
    let hiding = Cleaner { secrets: true };
    let token = "A".repeat(48);
    assert_eq!(
        hiding.line(&format!("Gift card {token}")),
        "Gift card <redacted>"
    );
    // Tracking numbers, orders and confirmation codes are what they are.
    for kept in ["1Z999AA10123456784", "K7XQ2M", "ORD-1001", "UA 1234"] {
        assert_eq!(hiding.line(kept), kept);
    }
    let link = hiding
        .link(Some("https://shop.example/track?order=7&token=s3cr3tvalue"))
        .unwrap();
    assert!(link.starts_with("https://shop.example/track?order=7&token="));
    assert!(!link.contains("s3cr3tvalue"), "{link}");
    assert_eq!(
        hiding.few(&["  ".into(), token.clone(), "Case".into()]),
        ["<redacted>", "Case"]
    );
    // Turned off in Settings: as found.
    let showing = Cleaner { secrets: false };
    assert!(showing.line(&format!("Gift card {token}")).contains(&token));
}

#[test]
fn the_parcel_model_is_loaded_only_to_read_mail_again() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let (store, dir) = temp_store();
    let work = account(Provider::Imap, "ana@work.example");
    store.save_account(&work).unwrap();
    store
        .save_messages(&[shipped(
            "s1",
            &work,
            "ORD-1001",
            chrono::Utc::now().timestamp(),
        )])
        .unwrap();
    let ids = std::slice::from_ref(&work.id);
    let loads = AtomicUsize::new(0);
    let load = || {
        loads.fetch_add(1, Ordering::Relaxed);
        None
    };
    // Without the model: never loaded.
    let found = store.scan_findings(ids, false, load).unwrap();
    assert_eq!(found.parcels.len(), 1);
    assert_eq!(loads.load(Ordering::Relaxed), 0);
    let listed = store.scan_rows_calls.load(Ordering::Relaxed);
    // Nothing changed: what was found is given again, nothing read.
    store.scan_findings(ids, false, load).unwrap();
    assert_eq!(store.scan_rows_calls.load(Ordering::Relaxed), listed);
    // With it: loaded once to read the mail again, and not for what's
    // kept since.
    store.scan_findings(ids, true, load).unwrap();
    assert_eq!(loads.load(Ordering::Relaxed), 1);
    store.scan_findings(ids, false, load).unwrap();
    assert_eq!(loads.load(Ordering::Relaxed), 1);
    crate::sys::fs::remove_dir_all(dir).ok();
}
