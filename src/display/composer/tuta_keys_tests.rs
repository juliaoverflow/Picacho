use super::*;
use std::prelude::v1::test;

#[test]
fn recipients_are_checked_once_each_and_bounded() {
    let lists: [SharedString; 3] = [
        "Ana <ana@tuta.com>, bo@tuta.com".into(),
        "ANA@tuta.com".into(),
        "".into(),
    ];
    assert_eq!(recipients_of(&lists), ["ana@tuta.com", "bo@tuta.com"]);
    let many: String = (0..80)
        .map(|i| format!("p{i:02}@tuta.com"))
        .collect::<Vec<_>>()
        .join(", ");
    assert_eq!(recipients_of(&[many.into()]).len(), MOST);
}

#[test]
fn a_field_still_being_written_adds_nobody() {
    let lists: [SharedString; 2] = ["\"Ana".into(), "bo@tuta.com".into()];
    assert_eq!(recipients_of(&lists), ["bo@tuta.com"]);
}
