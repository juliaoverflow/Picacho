use super::*;

fn store() -> (Arc<Store>, std::path::PathBuf) {
    let p = crate::sys::temp_dir().join(format!("picacho-kt-{}", uuid::Uuid::new_v4()));
    (Arc::new(Store::open(&p).unwrap()), p)
}

#[test]
fn commitments_are_kept_by_user_and_group_and_removed() {
    let (s, path) = store();
    let kept = Commitments::new(s.clone(), "acct");
    assert!(kept.groups("u1").is_empty());
    kept.save("u1", "addr-1#3", Some(vec![1, 2, 3]));
    kept.save("u1", "addr-2#1", Some(vec![4]));
    kept.save("u2", "addr-9#1", Some(vec![5]));
    assert_eq!(kept.groups("u1"), ["addr-1#3", "addr-2#1"]);
    assert_eq!(kept.load("u1", "addr-1#3"), Some(vec![1, 2, 3]));
    assert_eq!(kept.load("u2", "addr-1#3"), None);
    // Another account's are apart.
    assert!(Commitments::new(s.clone(), "other").groups("u1").is_empty());
    kept.save("u1", "addr-1#3", None);
    assert_eq!(kept.groups("u1"), ["addr-2#1"]);
    // Too large: not kept.
    kept.save("u1", "big", Some(vec![0; MAX_BLOB + 1]));
    assert_eq!(kept.load("u1", "big"), None);
    let _ = crate::sys::fs::remove_file(path);
}

#[test]
fn commitments_stay_bounded() {
    let (s, path) = store();
    let kept = Commitments::new(s, "acct");
    for i in 0..MAX_GROUPS + 3 {
        kept.save("u", &format!("g{i:05}"), Some(vec![i as u8]));
    }
    let groups = kept.groups("u");
    assert_eq!(groups.len(), MAX_GROUPS);
    assert!(groups.contains(&format!("g{:05}", MAX_GROUPS + 2)));
    assert!(!groups.contains(&"g00000".to_owned()), "the oldest went");
    let _ = crate::sys::fs::remove_file(path);
}

#[test]
fn an_audit_is_summed_up() {
    let audit = Audit {
        addresses: vec![
            ("a@proton.me".into(), AddressState::Verified),
            ("b@proton.me".into(), AddressState::Unverifiable),
            (
                "c@proton.me".into(),
                AddressState::Failed("bad proof".into()),
            ),
        ],
        commitments_failed: vec!["d@proton.me: not in the log".into()],
        pending: 2,
    };
    let s = AuditSummary::from(&audit);
    assert_eq!((s.verified, s.unverifiable, s.pending), (1, 1, 2));
    assert_eq!(
        s.failures,
        ["c@proton.me: bad proof", "d@proton.me: not in the log"]
    );
}
