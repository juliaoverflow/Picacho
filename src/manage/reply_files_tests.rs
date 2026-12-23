use super::*;

fn folder() -> std::path::PathBuf {
    let dir = crate::sys::temp_dir().join(format!("picacho-reply-files-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn files_are_read_named_and_typed() {
    let dir = folder();
    let pdf = dir.join("report.pdf");
    crate::sys::fs::write(&pdf, b"%PDF-1.7").unwrap();
    let odd = dir.join("\u{202E}fdp.exe");
    crate::sys::fs::write(&odd, b"x").unwrap();
    let read = read_reply_files(&[pdf, odd]).unwrap();
    assert_eq!(read[0].name, "report.pdf");
    assert_eq!(read[0].mime_type, "application/pdf");
    assert_eq!(read[0].data, b"%PDF-1.7");
    // Direction-changing characters don't make it look like another file.
    assert_eq!(read[1].name, "fdp.exe");
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn folders_missing_files_and_too_many_are_refused() {
    let dir = folder();
    assert!(read_reply_files(std::slice::from_ref(&dir)).is_err());
    assert!(read_reply_files(&[dir.join("gone.txt")]).is_err());
    let one = dir.join("a.txt");
    crate::sys::fs::write(&one, b"a").unwrap();
    assert!(read_reply_files(&vec![one.clone(); MAX_REPLY_FILES]).is_ok());
    assert!(read_reply_files(&vec![one; MAX_REPLY_FILES + 1]).is_err());
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn files_together_are_kept_to_the_limit() {
    let dir = folder();
    let big = dir.join("big.bin");
    crate::sys::fs::write(&big, vec![0u8; MAX_REPLY_FILE_BYTES / 2 + 1]).unwrap();
    assert!(read_reply_files(std::slice::from_ref(&big)).is_ok());
    assert!(read_reply_files(&[big.clone(), big]).is_err());
    let _ = crate::sys::fs::remove_dir_all(&dir);
}
