use super::*;

fn entry(name: &str, folder: bool) -> DriveEntry {
    DriveEntry {
        place: Place {
            volume: "v".into(),
            link: name.into(),
        },
        name: name.into(),
        folder,
        size: None,
        modified: 0,
    }
}

#[test]
fn folders_come_first_then_names() {
    let listed = sorted(vec![
        entry("b.txt", false),
        entry("Zeta", true),
        entry("a.txt", false),
        entry("alpha", true),
        entry("B.txt", false),
    ]);
    let names: Vec<&str> = listed.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["alpha", "Zeta", "a.txt", "B.txt", "b.txt"]);
}

#[test]
fn names_drive_takes() {
    assert_eq!(valid_name("  Report.pdf ").as_deref(), Some("Report.pdf"));
    for bad in ["", "  ", "a/b", ".", "..", "tab\there"] {
        assert_eq!(valid_name(bad), None, "{bad:?}");
    }
    assert!(valid_name(&"é".repeat(MAX_NAME)).is_some());
    assert!(valid_name(&"é".repeat(MAX_NAME + 1)).is_none());
}

#[test]
fn ids_are_checked_before_they_go_in_a_path() {
    assert!(checked_id("aB3_-x==").is_ok());
    for bad in ["", "../x", "a/b", "a b", "a?b"] {
        assert!(checked_id(bad).is_err(), "{bad:?}");
    }
    assert!(checked_id(&"a".repeat(513)).is_err());
}

#[test]
fn moves_stay_in_one_volume_and_never_into_themselves() {
    let place = |v: &str, l: &str| Place {
        volume: v.into(),
        link: l.into(),
    };
    let target = place("v1", "folder");
    assert!(movable(&[place("v1", "a"), place("v1", "b")], &target));
    assert!(!movable(&[place("v2", "a")], &target), "another volume");
    assert!(!movable(&[place("v1", "folder")], &target), "into itself");
    assert!(!movable(&[], &target));
    let many: Vec<Place> = (0..=MAX_MOVED)
        .map(|i| place("v1", &i.to_string()))
        .collect();
    assert!(!movable(&many, &target));
}
