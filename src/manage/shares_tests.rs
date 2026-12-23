use super::*;

/// A temporary folder holding an inbox (the App Group's `Shares/`) and a
/// destination (Picacho's cache's `shared/`), removed when dropped.
struct Dirs {
    root: PathBuf,
    inbox: PathBuf,
    dest: PathBuf,
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.root);
    }
}

fn dirs() -> Dirs {
    let root = crate::sys::temp_dir().join(format!("picacho-shares-{}", uuid::Uuid::new_v4()));
    let inbox = root.join("group").join(INBOX);
    let dest = root.join("cache").join(SHARED_DIR);
    crate::sys::fs::create_dir_all(&inbox).unwrap();
    Dirs { root, inbox, dest }
}

/// A share folder as the extension writes it: `files` (name, contents),
/// then the manifest (`None`: not written yet).
fn share(inbox: &Path, files: &[(&str, &[u8])], manifest: Option<serde_json::Value>) -> PathBuf {
    let folder = inbox.join(uuid::Uuid::new_v4().to_string().to_uppercase());
    crate::sys::fs::create_dir_all(&folder).unwrap();
    for (name, bytes) in files {
        crate::sys::fs::write(folder.join(name), bytes).unwrap();
    }
    if let Some(manifest) = manifest {
        crate::sys::fs::write(folder.join(MANIFEST), manifest.to_string()).unwrap();
    }
    folder
}

#[test]
fn only_the_extensions_links_are_shares() {
    // What `launch` keeps for the window is a link of its own.
    assert!(is_link(LINK));
    assert!(is_link("picacho://share"));
    assert!(is_link("picacho://share/"));
    assert!(is_link(
        "PICACHO://SHARE/6F9619FF-8B86-D011-B42D-00C04FC964FF"
    ));
    assert!(is_link(
        "tech.pinal.picacho://share/6f9619ff-8b86-d011-b42d-00c04fc964ff"
    ));
    assert!(!is_link("picacho://share/../../etc/passwd"));
    assert!(!is_link("picacho://share/not-a-uuid"));
    assert!(!is_link("picacho://share?files=/etc/passwd"));
    assert!(!is_link("picacho://share#x"));
    assert!(!is_link("picacho://user@share"));
    assert!(!is_link("picacho://share:80"));
    assert!(!is_link("picacho://widget/compose"));
    assert!(!is_link("picacho://callback?code=1"));
    assert!(!is_link("https://share/"));
    assert!(!is_link("mailto:share"));
    assert!(!is_link(""));
}

#[test]
fn a_finished_share_becomes_a_message_with_its_files() {
    let d = dirs();
    let folder = share(
        &d.inbox,
        &[("photo.jpg", b"jpeg"), ("notes.txt", b"hello")],
        Some(serde_json::json!({
            "subject": "  A trip\nto the sea  ",
            "text": "Look at this\r\nhttps://example.com",
            "files": ["photo.jpg", "notes.txt"],
        })),
    );
    assert!(waiting_in(&d.inbox));
    let shares = collect_from(&d.inbox, &d.dest, SystemTime::now());
    assert_eq!(shares.len(), 1);
    let s = &shares[0];
    assert_eq!(s.subject, "A trip to the sea");
    assert_eq!(s.text, "Look at this\nhttps://example.com");
    assert_eq!(s.files.len(), 2);
    for (file, (name, bytes)) in s
        .files
        .iter()
        .zip([("photo.jpg", &b"jpeg"[..]), ("notes.txt", &b"hello"[..])])
    {
        assert_eq!(file.file_name().unwrap(), name);
        assert_eq!(crate::sys::fs::read(file).unwrap(), bytes);
        // Each in a folder of its own, under the destination: what a draft
        // adopts.
        assert_eq!(file.parent().unwrap().parent().unwrap(), d.dest);
    }
    assert_ne!(s.files[0].parent(), s.files[1].parent());
    // Taken once: the share's folder is gone.
    assert!(!folder.exists());
    assert!(!waiting_in(&d.inbox));
    assert!(collect_from(&d.inbox, &d.dest, SystemTime::now()).is_empty());
}

#[test]
fn a_share_being_written_waits_and_an_abandoned_one_goes() {
    let d = dirs();
    let folder = share(&d.inbox, &[("a.txt", b"a")], None);
    assert!(!waiting_in(&d.inbox));
    assert!(collect_from(&d.inbox, &d.dest, SystemTime::now()).is_empty());
    assert!(folder.exists(), "still being written");
    let later = SystemTime::now() + STALE + Duration::from_secs(60);
    assert!(collect_from(&d.inbox, &d.dest, later).is_empty());
    assert!(!folder.exists(), "left by an extension that ended");
}

#[test]
fn names_are_names_never_paths_links_or_other_files() {
    let d = dirs();
    let secret = d.root.join("secret.txt");
    crate::sys::fs::write(&secret, b"private").unwrap();
    let folder = share(
        &d.inbox,
        &[("ok.txt", b"ok")],
        Some(serde_json::json!({
            "files": [
                "../../secret.txt",
                "/etc/passwd",
                secret.to_str().unwrap(),
                ".hidden",
                "..",
                ".",
                "",
                MANIFEST,
                "link.txt",
                "hard.txt",
                "folder",
                "missing.txt",
                "ok.txt",
                "ok.txt",
            ],
        })),
    );
    crate::sys::fs::write(folder.join(".hidden"), b"h").unwrap();
    crate::sys::fs::create_dir(folder.join("folder")).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&secret, folder.join("link.txt")).unwrap();
        crate::sys::fs::hard_link(&secret, folder.join("hard.txt")).unwrap();
    }
    let shares = collect_from(&d.inbox, &d.dest, SystemTime::now());
    assert_eq!(shares.len(), 1);
    let names: Vec<_> = shares[0]
        .files
        .iter()
        .map(|f| f.file_name().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["ok.txt"]);
    // What lay outside the share is untouched.
    assert_eq!(crate::sys::fs::read(&secret).unwrap(), b"private");
    assert!(!folder.exists());
}

#[cfg(unix)]
#[test]
fn a_linked_share_folder_or_manifest_is_not_followed() {
    let d = dirs();
    // A share folder that is a link to somewhere else.
    let elsewhere = d.root.join("elsewhere");
    crate::sys::fs::create_dir_all(&elsewhere).unwrap();
    crate::sys::fs::write(elsewhere.join("a.txt"), b"a").unwrap();
    crate::sys::fs::write(
        elsewhere.join(MANIFEST),
        serde_json::json!({"files": ["a.txt"]}).to_string(),
    )
    .unwrap();
    std::os::unix::fs::symlink(&elsewhere, d.inbox.join(uuid::Uuid::new_v4().to_string())).unwrap();
    // A manifest that is a link.
    let folder = share(&d.inbox, &[("b.txt", b"b")], None);
    std::os::unix::fs::symlink(elsewhere.join(MANIFEST), folder.join(MANIFEST)).unwrap();
    assert!(collect_from(&d.inbox, &d.dest, SystemTime::now()).is_empty());
    assert!(elsewhere.join("a.txt").exists(), "never moved");
    assert!(!folder.exists(), "a linked manifest isn't the extension's");
}

#[test]
fn sizes_and_counts_are_bounded() {
    let d = dirs();
    // Twenty-five files named: twenty taken at most.
    let names: Vec<String> = (0..25).map(|n| format!("f{n}.txt")).collect();
    let files: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), &b"x"[..])).collect();
    share(
        &d.inbox,
        &files,
        Some(
            serde_json::json!({"subject": "s".repeat(2000), "text": "t".repeat(MAX_TEXT + 100), "files": names}),
        ),
    );
    let shares = collect_from(&d.inbox, &d.dest, SystemTime::now());
    assert_eq!(shares[0].files.len(), MAX_FILES);
    assert_eq!(shares[0].subject.chars().count(), MAX_SUBJECT);
    assert_eq!(shares[0].text.len(), MAX_TEXT);

    // A file over the limit, sparse so the test writes nothing.
    let folder = share(
        &d.inbox,
        &[("small.txt", b"s")],
        Some(serde_json::json!({"files": ["big.bin", "small.txt"]})),
    );
    crate::sys::fs::File::create(folder.join("big.bin"))
        .unwrap()
        .set_len(MAX_FILE + 1)
        .unwrap();
    let shares = collect_from(&d.inbox, &d.dest, SystemTime::now());
    let names: Vec<_> = shares[0]
        .files
        .iter()
        .map(|f| f.file_name().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["small.txt"]);

    // A manifest over its limit isn't read; the share goes.
    let folder = share(&d.inbox, &[], None);
    crate::sys::fs::File::create(folder.join(MANIFEST))
        .unwrap()
        .set_len(MAX_MANIFEST + 1)
        .unwrap();
    assert!(collect_from(&d.inbox, &d.dest, SystemTime::now()).is_empty());
    assert!(!folder.exists());
}

#[test]
fn shares_come_oldest_first_a_few_at_a_time() {
    let d = dirs();
    for n in 0..(MAX_SHARES + 2) {
        share(
            &d.inbox,
            &[],
            Some(serde_json::json!({"subject": format!("share {n:02}")})),
        );
        // Creation times apart, on file systems that keep them coarsely.
        crate::sys::thread::sleep(Duration::from_millis(15));
    }
    let first = collect_from(&d.inbox, &d.dest, SystemTime::now());
    assert_eq!(first.len(), MAX_SHARES);
    let mut subjects: Vec<_> = first.iter().map(|s| s.subject.clone()).collect();
    let sorted = {
        let mut s = subjects.clone();
        s.sort();
        s
    };
    assert_eq!(subjects, sorted);
    let rest = collect_from(&d.inbox, &d.dest, SystemTime::now());
    assert_eq!(rest.len(), 2);
    subjects.extend(rest.into_iter().map(|s| s.subject));
    assert_eq!(subjects.len(), MAX_SHARES + 2);
}

#[test]
fn bad_and_empty_shares_go_without_a_message() {
    let d = dirs();
    let empty = share(&d.inbox, &[], Some(serde_json::json!({})));
    let garbage = share(&d.inbox, &[], None);
    crate::sys::fs::write(garbage.join(MANIFEST), b"{not json").unwrap();
    let wrong = share(&d.inbox, &[], Some(serde_json::json!({"files": "a.txt"})));
    // Not a share's folder (not named by a UUID): left alone.
    let other = d.inbox.join("not-a-share");
    crate::sys::fs::create_dir_all(&other).unwrap();
    crate::sys::fs::write(other.join(MANIFEST), b"{}").unwrap();
    assert!(collect_from(&d.inbox, &d.dest, SystemTime::now()).is_empty());
    assert!(!empty.exists() && !garbage.exists() && !wrong.exists());
    assert!(other.exists());
}

#[test]
fn subjects_and_text_lose_control_and_bidi_characters() {
    assert_eq!(one_line("a\u{202E}b\u{7}c\u{2066}d"), "abcd");
    assert_eq!(one_line("one\r\ntwo\tthree"), "one  two three");
    assert_eq!(text("a\rb\r\nc\u{0}d\u{202D}e"), "a\nb\ncde");
    // Cut at a character, never inside one.
    let long = "é".repeat(MAX_TEXT);
    let cut = text(&long);
    assert!(cut.len() <= MAX_TEXT && cut.chars().all(|c| c == 'é'));
}

#[test]
fn taken_files_no_draft_adopted_go_after_a_week() {
    let d = dirs();
    share(
        &d.inbox,
        &[("a.txt", b"a")],
        Some(serde_json::json!({"files": ["a.txt"]})),
    );
    let shares = collect_from(&d.inbox, &d.dest, SystemTime::now());
    let file = shares[0].files[0].clone();
    assert!(file.is_file());
    // A week isn't up: kept for the draft.
    collect_from(&d.inbox, &d.dest, SystemTime::now());
    assert!(file.is_file());
    // An adopted file's folder is left empty, and goes at once.
    let adopted = d.dest.join(uuid::Uuid::new_v4().to_string());
    crate::sys::fs::create_dir_all(&adopted).unwrap();
    crate::sys::fs::write(d.dest.join("stray"), b"x").unwrap();
    collect_from(&d.inbox, &d.dest, SystemTime::now());
    assert!(!adopted.exists());
    assert!(!d.dest.join("stray").exists());
    let later = SystemTime::now() + KEPT + Duration::from_secs(60);
    collect_from(&d.inbox, &d.dest, later);
    assert!(!file.exists());
}

#[test]
fn the_cache_holds_shared_files_and_nothing_else() {
    let d = dirs();
    let data = d.root.join("data");
    crate::sys::fs::create_dir_all(dest_for(&data)).unwrap();
    assert!(holds(&data, &dest_for(&data)));
    assert!(!holds(&data, &data));
    assert!(!holds(&data, &d.root.join("picked")));
    assert!(!holds(&data, Path::new("/")));
}

/// The macOS project, its Share extension and the bundle script stay wired
/// to what Picacho reads.
#[test]
fn the_macos_share_extension_is_wired() {
    const PROJECT: &str = include_str!("../../packaging/macos/project.yml");
    const SWIFT: &str =
        include_str!("../../packaging/macos/ShareExtension/ShareViewController.swift");
    const ENTITLEMENTS: &str = include_str!("../../packaging/macos/PicachoShare.entitlements");
    const BUNDLE: &str = include_str!("../../scripts/bundle.sh");
    const PLIST: &str = include_str!("../../packaging/Info.plist");
    // The project builds the extension, sandboxed, in the App Group.
    for wanted in [
        "PicachoShare:",
        "com.apple.share-services",
        "$(PRODUCT_MODULE_NAME).ShareViewController",
        "ShareExtension/ShareViewController.swift",
        "../ios/ShareExtension/Localizable.xcstrings",
        "../ios/Shared/PicachoLanguage.swift",
        "PicachoAppGroup: $(PICACHO_APP_GROUP)",
        "PRODUCT_BUNDLE_IDENTIFIER: $(PICACHO_BUNDLE_ID).share",
        "NSExtensionActivationSupportsFileWithMaxCount: 20",
    ] {
        assert!(PROJECT.contains(wanted), "project.yml: {wanted}");
    }
    assert!(ENTITLEMENTS.contains("com.apple.security.app-sandbox"));
    assert!(ENTITLEMENTS.contains("$(PICACHO_APP_GROUP)"));
    // The extension writes what `collect_from` reads, and opens the link
    // `is_link` takes.
    assert!(SWIFT.contains(&format!("\"{INBOX}\"")));
    assert!(SWIFT.contains(&format!("\"{MANIFEST}\"")));
    assert!(SWIFT.contains("\"picacho://share/\\(id)\""));
    assert!(is_link(&format!(
        "picacho://share/{}",
        uuid::Uuid::new_v4()
    )));
    assert!(SWIFT.contains(&format!(
        "maxFile: Int64 = {} * 1024 * 1024",
        MAX_FILE >> 20
    )));
    assert!(SWIFT.contains(&format!(
        "maxTotal: Int64 = {} * 1024 * 1024",
        MAX_TOTAL >> 20
    )));
    // Picacho answers its scheme.
    assert!(PLIST.contains("<string>picacho</string>"));
    // The bundle embeds and signs it with its own entitlements.
    for wanted in [
        "build_extension PicachoShare",
        "PlugIns/PicachoShare.appex",
        "PicachoShare.entitlements",
        "PicachoMacExtensions.xcodeproj",
    ] {
        assert!(BUNDLE.contains(wanted), "bundle.sh: {wanted}");
    }
}
