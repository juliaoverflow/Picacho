//! Where pages start, and the cursors that say so: made for one request,
//! refused for any other, and bounded however they're written.
use super::*;

fn bad(what: &str) -> Result<Start, Reply> {
    Err(Reply::failed(Failure::BadRequest, what))
}

#[test]
fn a_page_starts_at_an_offset_or_after_a_cursor() {
    let asked = fingerprint(&["search", "invoice", "", ""]);
    assert_eq!(start("search", &asked, None, None), Ok(Start::First));
    assert_eq!(start("search", &asked, None, Some(0)), Ok(Start::First));
    assert_eq!(
        start("search", &asked, None, Some(40)),
        Ok(Start::Offset(40))
    );
    assert_eq!(
        start("search", &asked, None, Some(MAX_OFFSET)),
        Ok(Start::Offset(MAX_OFFSET))
    );
    assert_eq!(
        start("search", &asked, None, Some(MAX_OFFSET + 1)),
        bad("offset")
    );
    let cursor = cursor_after("search", &asked, 1_700_000_000, "m9");
    assert_eq!(
        start("search", &asked, Some(&cursor), None),
        Ok(Start::After {
            date: 1_700_000_000,
            id: "m9".into()
        })
    );
    // Not both.
    assert_eq!(
        start("search", &asked, Some(&cursor), Some(3)),
        bad("cursor")
    );
    // A list's cursor is a place in it.
    let listed = fingerprint(&["accounts"]);
    let at = cursor_at("accounts", &listed, 100);
    assert_eq!(
        start("accounts", &listed, Some(&at), None),
        Ok(Start::Offset(100))
    );
    assert_eq!(Start::Offset(7).skipped(), 7);
    assert_eq!(
        Start::After {
            date: 0,
            id: "x".into()
        }
        .skipped(),
        0
    );
}

#[test]
fn a_cursor_is_for_its_own_request_alone() {
    let asked = fingerprint(&["search", "invoice", "", ""]);
    let other = fingerprint(&["search", "lunch", "", ""]);
    assert_ne!(asked, other);
    // Parts can't run into each other.
    assert_ne!(
        fingerprint(&["search", "ab", "c"]),
        fingerprint(&["search", "a", "bc"])
    );
    let cursor = cursor_after("search", &asked, 5, "m1");
    assert_eq!(start("search", &other, Some(&cursor), None), bad("cursor"));
    assert_eq!(
        start("accounts", &asked, Some(&cursor), None),
        bad("cursor")
    );
    // A search's cursor names a message; a list's, a place.
    let at = cursor_at("search", &asked, 3);
    assert_eq!(start("search", &asked, Some(&at), None), bad("cursor"));
    let after = cursor_after("accounts", &asked, 5, "m1");
    assert_eq!(start("accounts", &asked, Some(&after), None), bad("cursor"));
}

#[test]
fn what_isnt_a_cursor_is_refused() {
    let asked = fingerprint(&["accounts"]);
    let encode_json = |json: &str| URL_SAFE_NO_PAD.encode(json.as_bytes());
    let long = "A".repeat(MAX_CURSOR + 1);
    for cursor in [
        String::new(),
        "not a cursor".to_owned(),
        "eyJ2IjoxfQ==".to_owned(),
        "a\u{1b}[2J".to_owned(),
        long,
        encode_json("not json"),
        encode_json(&format!(r#"{{"v":2,"k":"accounts","f":"{asked}","o":1}}"#)),
        encode_json(&format!(
            r#"{{"v":1,"k":"accounts","f":"{asked}","o":1,"x":1}}"#
        )),
        encode_json(&format!(r#"{{"v":1,"k":"accounts","f":"{asked}"}}"#)),
        encode_json(&format!(r#"{{"v":1,"k":"accounts","f":"{asked}","o":-1}}"#)),
        encode_json(&format!(
            r#"{{"v":1,"k":"search","f":"{asked}","d":1,"i":""}}"#
        )),
    ] {
        assert_eq!(
            start("accounts", &asked, Some(&cursor), None),
            bad("cursor"),
            "{cursor}"
        );
    }
    let empty_id = encode_json(&format!(
        r#"{{"v":1,"k":"search","f":"{asked}","d":1,"i":""}}"#
    ));
    assert_eq!(
        start("search", &asked, Some(&empty_id), None),
        bad("cursor")
    );
}

#[test]
fn pages_of_a_list_end_with_the_next_ones_cursor() {
    let asked = fingerprint(&["workspaces"]);
    let items: Vec<u32> = (0..5).collect();
    let (page, next, more) = page_of(items.clone(), &Start::First, 2, "workspaces", &asked);
    assert_eq!(page, [0, 1]);
    assert!(more);
    let next = next.unwrap();
    let from = start("workspaces", &asked, Some(&next), None).unwrap();
    assert_eq!(from, Start::Offset(2));
    let (page, next, more) = page_of(items.clone(), &from, 2, "workspaces", &asked);
    assert_eq!(page, [2, 3]);
    assert!(more);
    let from = start("workspaces", &asked, next.as_deref(), None).unwrap();
    let (page, next, more) = page_of(items.clone(), &from, 2, "workspaces", &asked);
    assert_eq!((page, next, more), (vec![4], None, false));
    // Exactly a page: no next one.
    let (page, next, more) = page_of(items.clone(), &Start::First, 5, "workspaces", &asked);
    assert_eq!((page.len(), next, more), (5, None, false));
    // Past the end: nothing, and no more.
    let (page, next, more) = page_of(items, &Start::Offset(50), 5, "workspaces", &asked);
    assert!(page.is_empty() && next.is_none() && !more);
    // Cursors are short URL-safe text.
    let cursor = cursor_after("search", &asked, i64::MIN, &"m".repeat(500));
    assert!(cursor.len() < MAX_CURSOR);
    assert!(
        cursor
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    );
}
