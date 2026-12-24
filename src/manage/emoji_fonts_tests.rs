use super::*;
use sha2::{Digest, Sha256};
use std::cell::Cell;

fn folder() -> PathBuf {
    let dir = crate::sys::temp_dir().join(format!("picacho-emoji-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A download of `bytes`, as `sync::models::download_to` leaves it.
fn sends(bytes: &'static [u8]) -> impl FnOnce(&Path) -> Result<(u64, [u8; 32])> {
    move |to| {
        crate::sys::fs::write(to, bytes)?;
        Ok((bytes.len() as u64, Sha256::digest(bytes).into()))
    }
}

/// Released as the bytes `emoji`.
const RELEASED: EmojiFont = EmojiFont {
    name: "Sillymoji",
    id: "sillymoji",
    file: "Sillymoji-COLRv1.ttf",
    version: "0.2.0",
    local: false,
    sha256: "",
    size: 5,
};

fn released() -> EmojiFont {
    let digest: String = Sha256::digest(b"emoji")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    EmojiFont {
        sha256: Box::leak(digest.into_boxed_str()),
        ..RELEASED
    }
}

#[test]
fn themes_name_their_emoji_font() {
    let named = |name| Choice::named(Some(name));
    assert_eq!(Choice::named(None), Choice::Ours(&SILLYMOJI));
    assert_eq!(named("sillymoji"), Choice::Ours(&SILLYMOJI));
    assert_eq!(
        named("Sillymoji Extended"),
        Choice::Ours(&SILLYMOJI_EXTENDED)
    );
    assert_eq!(named("System"), Choice::System);
    let noto = Choice::Installed("Noto Color Emoji".into());
    assert_eq!(named(" Noto Color Emoji "), noto);
}

#[test]
fn a_released_font_is_downloaded_once() {
    let dir = folder();
    let font = released();
    crate::sys::fs::write(dir.join("sillymoji-0.1.0.ttf"), b"old").unwrap();
    crate::sys::fs::write(dir.join("sillymoji-extended-0.1.0.ttf"), b"other").unwrap();
    let got = font.read_from(&dir, &dir, sends(b"emoji")).unwrap();
    assert_eq!(got, b"emoji");
    let asked = Cell::new(false);
    let again = font.read_from(&dir, &dir, |_| {
        asked.set(true);
        anyhow::bail!("asked again")
    });
    assert_eq!(again.unwrap(), b"emoji");
    assert!(!asked.get());
    // The version before it is gone, the other font's file isn't.
    assert!(!dir.join("sillymoji-0.1.0.ttf").exists());
    assert!(dir.join("sillymoji-extended-0.1.0.ttf").exists());
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn another_file_than_the_released_one_isnt_kept() {
    let dir = folder();
    assert!(released().read_from(&dir, &dir, sends(b"other")).is_err());
    assert_eq!(crate::sys::fs::read_dir(&dir).unwrap().count(), 0);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn a_font_not_released_yet_is_read_where_it_was_built() {
    let dir = folder();
    let font = EmojiFont {
        local: true,
        ..released()
    };
    let never = |_: &Path| -> Result<(u64, [u8; 32])> { panic!("downloaded") };
    assert!(font.read_from(&dir, &dir, never).is_err());
    crate::sys::fs::write(dir.join(font.file), b"a newer build").unwrap();
    assert_eq!(font.read_from(&dir, &dir, never).unwrap(), b"a newer build");
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn downloads_name_a_release_and_its_digest() {
    assert_eq!(
        SILLYMOJI.url(),
        "https://github.com/pinaltech/Sillymoji/releases/download/v0.1.0/Sillymoji-COLRv1.ttf"
    );
    for font in [&SILLYMOJI, &SILLYMOJI_EXTENDED] {
        assert_eq!(font.sha256.len(), 64);
        assert!(font.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
    }
}
