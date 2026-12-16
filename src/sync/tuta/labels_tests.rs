use super::*;
use std::collections::HashMap;

#[test]
fn colours_read_as_tuta_writes_them() {
    assert_eq!(parse_color("#2196f3"), Some(0x2196f3));
    assert_eq!(parse_color(" #A1B2C3 "), Some(0xa1b2c3));
    assert_eq!(parse_color("a1b2c3"), Some(0xa1b2c3));
    for bad in ["", "#", "#12345", "#1234567", "#12345g", "red", "#+12345"] {
        assert_eq!(parse_color(bad), None, "{bad}");
    }
    assert_eq!(color_text(0x2196f3), "#2196f3");
    assert_eq!(color_text(0x00000a), "#00000a");
    // Only the colour's own bits.
    assert_eq!(color_text(0xff2196f3), "#2196f3");
    assert_eq!(parse_color(&color_text(0x123456)), Some(0x123456));
}

#[test]
fn label_names_are_one_line_without_slashes() {
    assert_eq!(label_name("  Work  ").unwrap(), "Work");
    assert_eq!(label_name("To\ndo").unwrap(), "To do");
    assert!(label_name("").is_err());
    assert!(label_name("   ").is_err());
    assert!(label_name("Work/Clients").is_err());
    assert!(label_name(&"x".repeat(MAX_LABEL_NAME)).is_ok());
    assert!(label_name(&"x".repeat(MAX_LABEL_NAME + 1)).is_err());
}

fn set(id: &str, parent: Option<&str>) -> MailSet {
    MailSet {
        id: IdTuple::new("sets", id),
        name: id.to_owned(),
        kind: Some(MailSetKind::Custom),
        color: None,
        parent: parent.map(|p| IdTuple::new("sets", p)),
        entries: format!("entries-{id}"),
    }
}

#[test]
fn a_folder_never_goes_inside_itself() {
    let sets: HashMap<String, MailSet> = [
        set("a", None),
        set("b", Some("a")),
        set("c", Some("b")),
        set("d", None),
    ]
    .into_iter()
    .map(|s| (s.id.element_id.clone(), s))
    .collect();
    let id = |s: &str| IdTuple::new("sets", s);
    assert!(inside_or_same(&sets, &id("a"), &id("a")));
    assert!(inside_or_same(&sets, &id("a"), &id("c")));
    assert!(inside_or_same(&sets, &id("b"), &id("c")));
    assert!(!inside_or_same(&sets, &id("c"), &id("a")));
    assert!(!inside_or_same(&sets, &id("a"), &id("d")));
}

#[test]
fn parents_that_loop_count_as_inside() {
    let sets: HashMap<String, MailSet> = [set("x", Some("y")), set("y", Some("x"))]
        .into_iter()
        .map(|s| (s.id.element_id.clone(), s))
        .collect();
    let id = |s: &str| IdTuple::new("sets", s);
    assert!(inside_or_same(&sets, &id("z"), &id("x")));
}
