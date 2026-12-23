//! The rules for paths other programs name: what they may attach, where
//! an attachment they save may go, and how it's written.
use super::*;

/// A new folder for a test, not hidden (`crate::sys::temp_dir` is `/tmp`
/// and the like), resolved.
fn folder(what: &str) -> PathBuf {
    let dir = crate::sys::temp_dir().join(format!("picacho-files-{what}-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    crate::sys::fs::canonicalize(&dir).unwrap()
}

fn reason<T: std::fmt::Debug>(result: Result<T, Refused>) -> Reason {
    match result {
        Err(refused) => refused.reason,
        Ok(found) => panic!("allowed: {found:?}"),
    }
}

#[test]
fn only_plain_absolute_paths_are_taken() {
    let rules = Rules::bare();
    for path in [
        "notes.pdf",
        "./notes.pdf",
        "/tmp/../etc/passwd",
        "/tmp/./notes.pdf",
        "/tmp/notes\n.pdf",
        "/tmp/notes\u{1b}[2J.pdf",
    ] {
        assert_eq!(
            reason(rules.attachable(Path::new(path))),
            Reason::NotPlain,
            "{path}"
        );
        assert_eq!(
            reason(rules.destination(Path::new(path), "a.pdf", false)),
            Reason::NotPlain,
            "{path}"
        );
    }
    let long = format!("/tmp/{}", "a/".repeat(MAX_PATH / 2));
    assert_eq!(reason(rules.attachable(Path::new(&long))), Reason::NotPlain);
    // Said with the reason first, the path cleaned.
    let refused = rules.attachable(Path::new("/tmp/a\u{1b}b")).unwrap_err();
    assert_eq!(refused.detail(), "not_plain: /tmp/a b");
}

#[test]
fn files_to_attach_are_regular_files_never_links() {
    let dir = folder("attach");
    let rules = Rules::bare();
    let file = dir.join("report.pdf");
    crate::sys::fs::write(&file, b"%PDF-1.4").unwrap();
    assert_eq!(
        rules.attachable(&file).unwrap(),
        Attachable {
            path: file.clone(),
            size: 8
        }
    );
    assert_eq!(reason(rules.attachable(&dir)), Reason::NotAFile);
    assert_eq!(
        reason(rules.attachable(&dir.join("missing.pdf"))),
        Reason::NotAFile
    );
    #[cfg(unix)]
    {
        // A link to a file is refused, wherever it points.
        let link = dir.join("link.pdf");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert_eq!(reason(rules.attachable(&link)), Reason::Symlink);
        // Links above it are followed, and where they lead is looked at.
        let secrets = dir.join(".ssh");
        crate::sys::fs::create_dir_all(&secrets).unwrap();
        crate::sys::fs::write(secrets.join("id_ed25519"), b"key").unwrap();
        let innocent = dir.join("documents");
        std::os::unix::fs::symlink(&secrets, &innocent).unwrap();
        assert_eq!(
            reason(rules.attachable(&innocent.join("id_ed25519"))),
            Reason::Hidden
        );
        let elsewhere = folder("elsewhere");
        let through = dir.join("through");
        std::os::unix::fs::symlink(&elsewhere, &through).unwrap();
        crate::sys::fs::write(elsewhere.join("notes.txt"), b"notes").unwrap();
        assert_eq!(
            rules.attachable(&through.join("notes.txt")).unwrap().path,
            elsewhere.join("notes.txt")
        );
        let _ = crate::sys::fs::remove_dir_all(&elsewhere);
    }
    // Too large: a sparse file, nothing written.
    let large = dir.join("large.bin");
    crate::sys::fs::File::create(&large)
        .unwrap()
        .set_len(MAX_ATTACH_FILE + 1)
        .unwrap();
    assert_eq!(reason(rules.attachable(&large)), Reason::TooLarge);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn hidden_system_and_picachos_own_paths_are_out_of_bounds() {
    let dir = folder("bounds");
    let hidden = dir.join(".config");
    crate::sys::fs::create_dir_all(&hidden).unwrap();
    crate::sys::fs::write(hidden.join("token"), b"secret").unwrap();
    let rules = Rules::bare();
    assert_eq!(
        reason(rules.attachable(&hidden.join("token"))),
        Reason::Hidden
    );
    crate::sys::fs::write(dir.join(".env"), b"KEY=1").unwrap();
    assert_eq!(reason(rules.attachable(&dir.join(".env"))), Reason::Hidden);
    #[cfg(target_os = "linux")]
    {
        assert_eq!(
            reason(rules.attachable(Path::new("/proc/self/environ"))),
            Reason::System
        );
        assert_eq!(
            reason(rules.attachable(Path::new("/etc/hostname"))),
            Reason::System
        );
        assert_eq!(
            reason(rules.destination(Path::new("/etc/cron.d/job"), "a", false)),
            Reason::System
        );
        // Removable disks aren't the system's.
        assert!(!system(Path::new("/run/media/ana/USB/notes.pdf")));
    }
    // Picacho's folders, as named and where their links lead.
    let profile = dir.join("profile");
    crate::sys::fs::create_dir_all(&profile).unwrap();
    crate::sys::fs::write(profile.join("mail.db"), b"db").unwrap();
    let rules = Rules::bare().protecting(&profile);
    assert_eq!(
        reason(rules.attachable(&profile.join("mail.db"))),
        Reason::Protected
    );
    assert_eq!(
        reason(rules.destination(&profile, "a.pdf", false)),
        Reason::Protected
    );
    #[cfg(unix)]
    {
        let alias = dir.join("alias");
        std::os::unix::fs::symlink(&profile, &alias).unwrap();
        assert_eq!(
            reason(rules.attachable(&alias.join("mail.db"))),
            Reason::Protected
        );
    }
    // This computer's rules keep Picacho's own data out.
    if let Some(data) = crate::manage::paths::default_data_dir() {
        assert!(Rules::here().out_of_bounds(&data.join("mail.db")).is_some());
    }
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn apps_data_is_kept_out_but_cloud_storage_on_macos() {
    let home = Path::new("/Users/ana");
    let library = apps_data(&home.join("Library/Keychains/login.keychain-db"), home);
    let icloud = apps_data(
        &home.join("Library/Mobile Documents/com~apple~CloudDocs/a.pdf"),
        home,
    );
    let appdata = apps_data(&home.join("AppData/Roaming/x"), home);
    let documents = apps_data(&home.join("Documents/a.pdf"), home);
    assert!(!documents && !icloud);
    assert_eq!(library, cfg!(target_os = "macos"));
    assert_eq!(appdata, cfg!(windows));
}

#[test]
fn attachments_are_saved_only_where_allowed() {
    let dir = folder("save");
    let rules = Rules::bare();
    // In a folder, under the sender's name made safe.
    let to = rules.destination(&dir, "../../.bashrc", false).unwrap();
    assert_eq!(to.path, dir.join("bashrc"));
    assert!(!to.replaces);
    let to = rules
        .destination(&dir, "invoice\u{202e}fdp.exe", false)
        .unwrap();
    assert_eq!(to.path, dir.join("invoicefdp.exe"));
    // As a new file named.
    let named = dir.join("invoice.pdf");
    assert_eq!(
        rules.destination(&named, "x", false).unwrap(),
        Destination {
            path: named.clone(),
            replaces: false
        }
    );
    // A name a file can't safely have.
    for name in [".profile", "CON", "notes.", "a:stream", "x\u{202e}y"] {
        assert_eq!(
            reason(rules.destination(&dir.join(name), "a", false)),
            Reason::Name,
            "{name}"
        );
    }
    // Long names from senders are cut, their extension kept.
    let long = format!("{}.pdf", "é".repeat(300));
    let to = rules.destination(&dir, &long, false).unwrap();
    let name = to.path.file_name().unwrap().to_str().unwrap();
    assert!(name.len() <= 255 && name.ends_with(".pdf"), "{name}");
    // A folder that isn't there, or isn't one.
    assert_eq!(
        reason(rules.destination(&dir.join("missing/a.pdf"), "a", false)),
        Reason::NotAFolder
    );
    crate::sys::fs::write(&named, b"old").unwrap();
    assert_eq!(
        reason(rules.destination(&named.join("a.pdf"), "a", false)),
        Reason::NotAFolder
    );
    // Something there: only a regular file, and only when asked.
    assert_eq!(
        reason(rules.destination(&named, "a", false)),
        Reason::Exists
    );
    assert!(rules.destination(&named, "a", true).unwrap().replaces);
    assert_eq!(
        reason(rules.destination(&dir, "invoice.pdf", false)),
        Reason::Exists
    );
    crate::sys::fs::create_dir_all(dir.join("taken")).unwrap();
    assert_eq!(
        reason(rules.destination(&dir, "taken", true)),
        Reason::NotAFile
    );
    #[cfg(unix)]
    {
        // Never through a link: named, or in the folder.
        let target = dir.join("target.txt");
        crate::sys::fs::write(&target, b"keep").unwrap();
        let link = dir.join("link.txt");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert_eq!(reason(rules.destination(&link, "a", true)), Reason::Symlink);
        assert_eq!(
            reason(rules.destination(&dir, "link.txt", true)),
            Reason::Symlink
        );
        let linked_folder = dir.join("linked");
        std::os::unix::fs::symlink(&dir, &linked_folder).unwrap();
        assert_eq!(
            reason(rules.destination(&linked_folder, "a.pdf", false)),
            Reason::Symlink
        );
        // A hidden folder, however it's reached.
        let autostart = dir.join(".config/autostart");
        crate::sys::fs::create_dir_all(&autostart).unwrap();
        assert_eq!(
            reason(rules.destination(&autostart.join("update.desktop"), "a", false)),
            Reason::Hidden
        );
        let innocent = dir.join("innocent");
        std::os::unix::fs::symlink(&autostart, &innocent).unwrap();
        assert_eq!(
            reason(rules.destination(&innocent.join("update.desktop"), "a", false)),
            Reason::Hidden
        );
    }
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn saved_files_are_new_private_and_replaced_whole() {
    let dir = folder("write");
    let new = Destination {
        path: dir.join("a.pdf"),
        replaces: false,
    };
    let written = write(&new, b"%PDF-1.4").unwrap();
    assert_eq!(written.size, 8);
    use sha2::Digest as _;
    let expected: String = sha2::Sha256::digest(b"%PDF-1.4")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(written.sha256, expected);
    assert_eq!(crate::sys::fs::read(&new.path).unwrap(), b"%PDF-1.4");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = crate::sys::fs::metadata(&new.path)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    // Something there meanwhile: never written over unasked.
    let again = write(&new, b"other").unwrap_err();
    assert_eq!(again.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(crate::sys::fs::read(&new.path).unwrap(), b"%PDF-1.4");
    // Replaced whole, nothing left beside it.
    let replacing = Destination {
        replaces: true,
        ..new.clone()
    };
    write(&replacing, b"second").unwrap();
    assert_eq!(crate::sys::fs::read(&new.path).unwrap(), b"second");
    let left: Vec<_> = crate::sys::fs::read_dir(&dir).unwrap().flatten().collect();
    assert_eq!(left.len(), 1, "{left:?}");
    #[cfg(unix)]
    {
        // A link put where it was checked: refused, and where it points
        // isn't touched.
        let target = dir.join("target.txt");
        crate::sys::fs::write(&target, b"keep").unwrap();
        let swapped = dir.join("swapped.txt");
        std::os::unix::fs::symlink(&target, &swapped).unwrap();
        for replaces in [false, true] {
            let to = Destination {
                path: swapped.clone(),
                replaces,
            };
            assert!(write(&to, b"evil").is_err());
            assert_eq!(crate::sys::fs::read(&target).unwrap(), b"keep");
        }
        let left = crate::sys::fs::read_dir(&dir).unwrap().flatten().count();
        assert_eq!(left, 3, "no partial file left");
    }
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn request_paths_resolve_the_folders_above_the_file() {
    let dir = folder("request");
    let sub = dir.join("sub");
    crate::sys::fs::create_dir_all(&sub).unwrap();
    assert_eq!(request_path(&sub.join("../a.pdf")), dir.join("a.pdf"));
    assert_eq!(request_path(&sub.join("..")), dir);
    #[cfg(unix)]
    {
        // The file itself is left as it is: a link is for the rules.
        let link = dir.join("link.pdf");
        std::os::unix::fs::symlink(dir.join("a.pdf"), &link).unwrap();
        assert_eq!(request_path(&link), link);
    }
    assert!(request_path(Path::new("relative.pdf")).is_absolute());
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn saved_parts_are_the_attachments_listed() {
    let raw = b"From: bo@example.org\r\nSubject: Invoice\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=b\r\n\r\n\
--b\r\nContent-Type: text/plain\r\n\r\nAttached.\r\n\
--b\r\nContent-Type: application/pdf; name=\"invoice.pdf\"\r\n\
Content-Disposition: attachment; filename=\"invoice.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQ=\r\n--b--\r\n";
    assert_eq!(
        saved_part(raw, 1, "invoice.pdf", "application/PDF").unwrap(),
        Ok(b"%PDF-1.4".to_vec())
    );
    assert_eq!(
        saved_part(raw, 1, "other.pdf", "application/pdf").unwrap(),
        Err(PartMissing::Changed)
    );
    assert_eq!(
        saved_part(raw, 1, "invoice.pdf", "text/plain").unwrap(),
        Err(PartMissing::Changed)
    );
    assert_eq!(
        saved_part(raw, 7, "invoice.pdf", "application/pdf").unwrap(),
        Err(PartMissing::NoPart)
    );
    // A part without a name is listed as "attachment".
    let unnamed = b"Content-Type: multipart/mixed; boundary=b\r\n\r\n\
--b\r\nContent-Type: text/plain\r\n\r\nHi\r\n\
--b\r\nContent-Type: application/zip\r\nContent-Disposition: attachment\r\n\r\nPK\r\n--b--\r\n";
    assert_eq!(
        saved_part(unnamed, 1, "attachment", "application/zip").unwrap(),
        Ok(b"PK".to_vec())
    );
}

#[test]
fn hard_linked_files_are_never_attached() {
    let dir = folder("links");
    let rules = Rules::bare();
    let hidden = dir.join(".ssh");
    crate::sys::fs::create_dir_all(&hidden).unwrap();
    let key = hidden.join("id_ed25519");
    crate::sys::fs::write(&key, b"key").unwrap();
    let innocent = dir.join("notes.txt");
    crate::sys::fs::hard_link(&key, &innocent).unwrap();
    #[cfg(unix)]
    assert_eq!(reason(rules.attachable(&innocent)), Reason::HardLinked);
    assert_eq!(reason(rules.open_attachable(&innocent)), Reason::HardLinked);
    // Alone again, it's an ordinary file.
    crate::sys::fs::remove_file(&key).unwrap();
    assert!(rules.open_attachable(&innocent).is_ok());
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn folders_the_person_allows_lift_the_hidden_rule_for_their_own_path() {
    let dir = folder("allowed");
    let work = dir.join(".local/share/work");
    crate::sys::fs::create_dir_all(work.join(".git")).unwrap();
    crate::sys::fs::write(work.join("report.pdf"), b"%PDF").unwrap();
    crate::sys::fs::write(work.join(".git/config"), b"[core]").unwrap();
    assert_eq!(
        reason(Rules::bare().attachable(&work.join("report.pdf"))),
        Reason::Hidden
    );
    let rules = Rules::bare().allowing(&work);
    assert!(rules.attachable(&work.join("report.pdf")).is_ok());
    assert!(rules.destination(&work, "copy.pdf", false).is_ok());
    // What's hidden inside it stays refused.
    assert_eq!(
        reason(rules.attachable(&work.join(".git/config"))),
        Reason::Hidden
    );
    // Nor does it reach beside it.
    crate::sys::fs::write(dir.join(".local/token"), b"t").unwrap();
    assert_eq!(
        reason(rules.attachable(&dir.join(".local/token"))),
        Reason::Hidden
    );
    // Deferred, hidden paths pass for a later check that knows.
    let deferred = Rules::bare().deferring_hidden();
    assert!(deferred.attachable(&work.join(".git/config")).is_ok());
    // What may be allowed: a folder, not the system's, Picacho's or the
    // root; kept as where its links lead.
    let profile = dir.join("profile");
    crate::sys::fs::create_dir_all(&profile).unwrap();
    let rules = Rules::bare().protecting(&profile);
    assert_eq!(rules.allowable_folder(&work).unwrap(), work);
    assert_eq!(reason(rules.allowable_folder(&profile)), Reason::Protected);
    assert_eq!(
        reason(rules.allowable_folder(&work.join("report.pdf"))),
        Reason::NotAFolder
    );
    assert_eq!(
        reason(rules.allowable_folder(Path::new("relative"))),
        Reason::NotPlain
    );
    #[cfg(unix)]
    {
        assert_eq!(
            reason(rules.allowable_folder(Path::new("/"))),
            Reason::System
        );
        #[cfg(target_os = "linux")]
        assert_eq!(
            reason(rules.allowable_folder(Path::new("/etc"))),
            Reason::System
        );
        // An allowed folder never opens the system's folders.
        #[cfg(target_os = "linux")]
        assert_eq!(
            reason(
                Rules::bare()
                    .allowing(Path::new("/etc"))
                    .attachable(Path::new("/etc/hostname"))
            ),
            Reason::System
        );
    }
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn stores_opened_are_kept_from_programs_wherever_they_are() {
    let dir = folder("protect");
    let store = dir.join("custom-profile");
    crate::sys::fs::create_dir_all(&store).unwrap();
    crate::sys::fs::write(store.join("mail.db"), b"db").unwrap();
    protect(&store);
    assert_eq!(
        reason(Rules::here().attachable(&store.join("mail.db"))),
        Reason::Protected
    );
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn files_opened_are_the_ones_checked() {
    let dir = folder("opened");
    let rules = Rules::bare();
    let file = dir.join("report.pdf");
    crate::sys::fs::write(&file, b"%PDF-1.4").unwrap();
    let (mut opened, found) = rules.open_attachable(&file).unwrap();
    assert_eq!(found.size, 8);
    let mut read = Vec::new();
    std::io::Read::read_to_end(&mut opened, &mut read).unwrap();
    assert_eq!(read, b"%PDF-1.4");
    // Changed after it was opened: what was opened is what's read.
    crate::sys::fs::remove_file(&file).unwrap();
    crate::sys::fs::write(&file, b"other").unwrap();
    let (mut opened, _) = rules.open_attachable(&file).unwrap();
    crate::sys::fs::remove_file(&file).unwrap();
    crate::sys::fs::write(&file, b"swapped later").unwrap();
    let mut read = Vec::new();
    std::io::Read::read_to_end(&mut opened, &mut read).unwrap();
    assert_eq!(read, b"other");
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// A folder swapped for a link after it was checked: nothing is written
/// where the link leads.
#[cfg(any(
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd"
))]
#[test]
fn a_folder_swapped_for_a_link_after_the_check_is_never_written_through() {
    let dir = folder("swap");
    let rules = Rules::bare();
    let downloads = dir.join("downloads");
    crate::sys::fs::create_dir_all(&downloads).unwrap();
    let to = rules
        .destination(&downloads, "update.desktop", false)
        .unwrap();
    // Swapped: the folder moved away, a link to a hidden one in its place.
    let autostart = dir.join(".config/autostart");
    crate::sys::fs::create_dir_all(&autostart).unwrap();
    crate::sys::fs::rename(&downloads, dir.join("moved")).unwrap();
    std::os::unix::fs::symlink(&autostart, &downloads).unwrap();
    assert!(write(&to, b"[Desktop Entry]").is_err());
    assert_eq!(crate::sys::fs::read_dir(&autostart).unwrap().count(), 0);
    // So too for reading: a folder above the file swapped after the check.
    crate::sys::fs::remove_file(&downloads).unwrap();
    crate::sys::fs::rename(dir.join("moved"), &downloads).unwrap();
    crate::sys::fs::write(downloads.join("notes.txt"), b"notes").unwrap();
    crate::sys::fs::write(autostart.join("notes.txt"), b"secret").unwrap();
    let found = rules.attachable(&downloads.join("notes.txt")).unwrap();
    crate::sys::fs::rename(&downloads, dir.join("moved")).unwrap();
    std::os::unix::fs::symlink(&autostart, &downloads).unwrap();
    let folder = at::Folder::open(found.path.parent().unwrap());
    assert!(folder.is_err(), "the link isn't followed");
    let _ = crate::sys::fs::remove_dir_all(&dir);
}
