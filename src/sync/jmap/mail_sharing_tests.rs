use super::*;

#[test]
fn mailbox_rights_read_as_acl_letters_and_back() {
    let all = json!({ "mayReadItems": true, "mayAddItems": true, "mayRemoveItems": true,
        "maySetSeen": true, "maySetKeywords": true, "mayCreateChild": true, "mayRename": true,
        "mayDelete": true, "maySubmit": true, "mayShare": true });
    assert_eq!(letters_of(&all), "lrswipkxtea");
    assert_eq!(
        letters_of(&json!({ "mayReadItems": true, "maySetSeen": true })),
        "lrs"
    );
    // An older server's name for the sharing right.
    assert_eq!(
        letters_of(&json!({ "mayReadItems": true, "mayAdmin": true })),
        "lra"
    );
    assert_eq!(letters_of(&json!({})), "");
    // Back: every right said, posting with adding, the sharing right by
    // the server's name, what has no letter kept.
    let kept = json!({ "maySubmit": true, "mayShare": true });
    let rights = rights_of("lrswipte", "mayShare", Some(&kept));
    assert_eq!(rights["mayAddItems"], true);
    assert_eq!(rights["mayRemoveItems"], true);
    assert_eq!(rights["mayCreateChild"], false);
    assert_eq!(rights["mayShare"], false);
    assert_eq!(rights["maySubmit"], true);
    assert_eq!(letters_of(&rights), "lrswipte");
    let admin = rights_of("lrswipkxtea", "mayAdmin", None);
    assert_eq!(admin["mayAdmin"], true);
    assert_eq!(admin["maySubmit"], false);
    assert!(admin.get("mayShare").is_none());
    assert_eq!(letters_of(&admin), "lrswipkxtea");
    // Half a right isn't one: `r` without `l`, `t` without `e`.
    let half = rights_of("rt", "mayShare", None);
    assert_eq!(half["mayReadItems"], false);
    assert_eq!(half["mayRemoveItems"], false);
    assert_eq!(share_right(&json!({ "mayAdmin": false })), "mayAdmin");
    assert_eq!(share_right(&json!({})), "mayShare");
}

#[test]
fn ids_are_checked_before_they_go_in_a_patch() {
    assert!(fit_id("P1"));
    assert!(!fit_id(""));
    assert!(!fit_id("a\nb"));
    assert!(!fit_id(&"x".repeat(256)));
    assert_eq!(pointer_part("a/b~c"), "a~1b~0c");
}
