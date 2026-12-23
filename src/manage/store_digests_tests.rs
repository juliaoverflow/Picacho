use super::*;

fn store() -> (Store, std::path::PathBuf) {
    let p = crate::sys::temp_dir().join(format!("picacho-digests-{}", uuid::Uuid::new_v4()));
    (Store::open(&p).unwrap(), p)
}

fn row(scope: &str, day: &str, built: i64, data: Option<&str>) -> DigestRow {
    DigestRow {
        scope: scope.into(),
        day: day.into(),
        period: "yesterday".into(),
        built,
        memory_only: data.is_none(),
        data: data.map(Into::into),
    }
}

#[test]
fn a_digest_is_claimed_once_until_its_claim_lapses() {
    let (store, p) = store();
    assert!(
        store
            .claim_digest("", "2026-11-29", "yesterday", 1_000, false)
            .unwrap()
    );
    assert!(
        !store
            .claim_digest("", "2026-11-29", "yesterday", 1_010, false)
            .unwrap()
    );
    assert!(
        store
            .digest_taken("", "2026-11-29", "yesterday", 1_010)
            .unwrap()
    );
    // A builder that ended part way: its claim lapses.
    let later = 1_000 + CLAIM_SECS;
    assert!(
        !store
            .digest_taken("", "2026-11-29", "yesterday", later)
            .unwrap()
    );
    assert!(
        store
            .claim_digest("", "2026-11-29", "yesterday", later, false)
            .unwrap()
    );
    // Failed: let go, and claimed again at once.
    store.release_digest("", "2026-11-29", "yesterday").unwrap();
    assert!(
        store
            .claim_digest("", "2026-11-29", "yesterday", later + 1, false)
            .unwrap()
    );
    // Built: never claimed again, unless to build it again.
    store
        .keep_digest(&row("", "2026-11-29", later + 2, Some("{}")), "2026-11-01")
        .unwrap();
    assert!(
        store
            .digest_taken("", "2026-11-29", "yesterday", later + 3)
            .unwrap()
    );
    assert!(
        !store
            .claim_digest("", "2026-11-29", "yesterday", later + 3, false)
            .unwrap()
    );
    assert!(
        store
            .claim_digest("", "2026-11-29", "yesterday", later + 3, true)
            .unwrap()
    );
    // Being built again: not twice at once.
    assert!(
        !store
            .claim_digest("", "2026-11-29", "yesterday", later + 4, true)
            .unwrap()
    );
    // Releasing keeps a digest built before, and it may be built again
    // at once.
    store.release_digest("", "2026-11-29", "yesterday").unwrap();
    assert_eq!(store.digests("2026-11-01").unwrap().len(), 1);
    assert!(
        store
            .claim_digest("", "2026-11-29", "yesterday", later + 5, true)
            .unwrap()
    );
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn digests_are_kept_a_week_and_encrypted_ones_hold_nothing() {
    let (store, p) = store();
    store
        .keep_digest(&row("a", "2026-11-20", 10, Some("{\"x\":1}")), "2026-11-01")
        .unwrap();
    store
        .keep_digest(&row("", "2026-11-29", 20, None), "2026-11-01")
        .unwrap();
    let kept = store.digests("2026-11-01").unwrap();
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[0].day, "2026-11-29", "newest first");
    assert!(kept[0].memory_only && kept[0].data.is_none());
    // Keeping one prunes those before the oldest day kept.
    store
        .keep_digest(&row("", "2026-11-30", 30, None), "2026-11-24")
        .unwrap();
    let kept = store.digests("2026-11-01").unwrap();
    assert_eq!(kept.len(), 2);
    assert!(kept.iter().all(|r| r.day.as_str() >= "2026-11-24"));
    // Not a digest: refused.
    assert!(
        store
            .keep_digest(&row("", "29/11/2026", 1, None), "2026-11-01")
            .is_err()
    );
    let mut both = row("", "2026-11-28", 1, Some("{}"));
    both.memory_only = true;
    assert!(
        store.keep_digest(&both, "2026-11-01").is_err(),
        "memory only holds no data"
    );
    let big = "x".repeat(DIGEST_BYTES + 1);
    assert!(
        store
            .keep_digest(&row("", "2026-11-28", 1, Some(&big)), "2026-11-01")
            .is_err()
    );
    assert!(
        store
            .claim_digest("", "2026-11-28", "never", 1, false)
            .is_err()
    );
    // Removing an account forgets its digests, and every inbox's.
    store
        .keep_digest(&row("a", "2026-11-30", 40, Some("{}")), "2026-11-24")
        .unwrap();
    store
        .keep_digest(&row("b", "2026-11-30", 40, Some("{}")), "2026-11-24")
        .unwrap();
    store.forget_summaries(Some("a")).unwrap();
    let kept = store.digests("2026-11-01").unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].scope, "b");
    store.forget_digests(None).unwrap();
    assert!(store.digests("2026-11-01").unwrap().is_empty());
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn what_the_extractors_found_is_read_by_id() {
    let (store, p) = store();
    {
        let db = store.write();
        db.execute(
            "INSERT INTO parcel_scan (id, account, state, version, data) VALUES ('m1', 'a', 1, 1, ?1)",
            [r#"[{"tracking_number":"1Z999AA10123456784","carrier":"UPS","service":null,"tracking_url":null,"expected_arrival":null,"status":"OutForDelivery","updated":null,"source":"Markup"}]"#],
        )
        .unwrap();
        db.execute(
            "INSERT INTO receipt_scan (id, account, state, version, data) VALUES ('m2', 'a', 1, 1, ?1)",
            [r#"{"merchant":"Corner Bakery","total":{"cents":1240,"currency":"USD"},"order":null,"kind":"Purchase","source":"Text"}"#],
        )
        .unwrap();
        db.execute(
            "INSERT INTO receipt_scan (id, account, state, version, data) VALUES ('m3', 'a', 1, 1, 'null')",
            [],
        )
        .unwrap();
        db.execute(
            "INSERT INTO parcel_scan (id, account, state, version, data) VALUES ('m4', 'a', 1, 1, 'not json')",
            [],
        )
        .unwrap();
    }
    let ids: Vec<String> = ["m1", "m2", "m3", "m4", "m5"].map(String::from).to_vec();
    let (parcels, receipts) = store.scanned(&ids).unwrap();
    assert_eq!(parcels.len(), 1);
    assert_eq!(parcels["m1"][0].carrier.as_deref(), Some("UPS"));
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts["m2"].total.as_ref().unwrap().cents, 1240);
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}
