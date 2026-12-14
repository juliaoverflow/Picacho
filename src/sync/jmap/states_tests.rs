use super::*;

fn ids(list: &[&str]) -> HashSet<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn what_changed_since_is_told_apart() {
    let wanted: Vec<String> = vec!["a".into(), "b".into(), "c".into()];
    let since = ChangedSince {
        state: "s2".into(),
        ids: Some((ids(&["b", "x"]), ids(&["c"]))),
    };
    assert_eq!(since.touched(&wanted), ["b", "c"]);
    assert!(!since.nothing());
    // Where the server can't say, everything may have.
    let unknown = ChangedSince {
        state: "s2".into(),
        ids: None,
    };
    assert_eq!(unknown.touched(&wanted), wanted);
    assert!(!unknown.nothing());
    let quiet = ChangedSince {
        state: "s2".into(),
        ids: Some((HashSet::new(), HashSet::new())),
    };
    assert!(quiet.touched(&wanted).is_empty());
    assert!(quiet.nothing());
}

#[test]
fn a_conflict_reads_as_one() {
    let e = anyhow::Error::new(StateConflict);
    assert!(e.downcast_ref::<StateConflict>().is_some());
    assert!(!e.to_string().is_empty());
    let mismatch = anyhow::Error::new(MethodError {
        method: "Email/set".into(),
        kind: "stateMismatch".into(),
        description: String::new(),
        arguments: Vec::new(),
    });
    assert!(state_mismatch(&mismatch));
    assert!(!state_mismatch(&e));
}
