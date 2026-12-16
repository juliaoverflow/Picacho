use super::*;

fn file(element: &str, name: &str, created_ms: i64) -> DriveFile {
    DriveFile {
        id: IdTuple::new("files", element),
        name: name.into(),
        size: 10,
        mime_type: MIME.into(),
        created_ms,
        updated_ms: created_ms,
        folder: Some(IdTuple::new("folders", "f1")),
        original_parent: None,
        blobs: Vec::new(),
        share: None,
        session_key: None,
        wire: Default::default(),
        decryption_errors: false,
    }
}

/// Links name a folder by its id, a file by its folder and name; nothing
/// else (paths, other separators, Tuta ids that aren't) is taken.
#[test]
fn links_are_folders_and_names() {
    let folder = IdTuple::new("O1sKjv-----0", "O1sKjvx_---1");
    let link = id_text(&folder);
    assert_eq!(folder_id(&link), Some(folder.clone()));
    let task = format!("{link}.0a1b2c.ics");
    assert_eq!(file_of(&task), Some((folder, "0a1b2c.ics")));
    for bad in ["", "a", "a.", ".b", "a/b.c", "a:b.c", "a.b.c"] {
        assert_eq!(folder_id(bad), None, "{bad}");
    }
    for bad in [
        "a.b",
        "a.b.",
        "a.b.notes.txt",
        "a.b.x/y.ics",
        "a.b.x:y.ics",
        "a/b.c.d.ics",
    ] {
        assert_eq!(file_of(bad), None, "{bad}");
    }
}

/// A name listed twice (a file replaced elsewhere, its old one not trashed
/// yet) is its newest file; files that aren't tasks, or don't decrypt,
/// aren't listed.
#[test]
fn each_name_once_newest_first() {
    let mut broken = file("e4", "broken.ics", 9);
    broken.decryption_errors = true;
    let listed = latest_by_name(vec![
        file("e1", "b.ics", 1),
        file("e2", "b.ics", 5),
        file("e3", "a.ics", 3),
        file("e5", "photo.jpg", 2),
        broken,
    ]);
    let got: Vec<(&str, &str)> = listed
        .iter()
        .map(|f| (f.name.as_str(), f.id.element_id.as_str()))
        .collect();
    assert_eq!(got, [("a.ics", "e3"), ("b.ics", "e2")]);
}
