use super::*;
use crate::manage::model::{Attachment, Folder};
use crate::manage::store::Store;
use std::sync::Arc;

fn backend() -> (Backend, std::path::PathBuf) {
    let p =
        crate::sys::temp_dir().join(format!("picacho-summary-sources-{}", uuid::Uuid::new_v4()));
    (Backend::new(Arc::new(Store::open(&p).unwrap())), p)
}

fn mail(id: &str, body: Option<&str>) -> Mail {
    Mail {
        id: id.into(),
        account: "acct".into(),
        folder: Folder::Inbox,
        message_id: format!("<{id}@x>"),
        body: body.map(String::from).into(),
        ..Default::default()
    }
}

const ARMORED: &str = "-----BEGIN PGP MESSAGE-----\n\nhQEMA\n-----END PGP MESSAGE-----";

#[test]
fn a_long_conversation_reads_its_first_message_and_the_newest() {
    let short: Vec<u32> = (0..5).collect();
    assert_eq!(thread_reads(short.clone()), short);
    let long: Vec<usize> = (0..40).collect();
    let read = thread_reads(long);
    assert_eq!(read.len(), THREAD_READS);
    assert_eq!(read[0], 0);
    assert_eq!(read[1], 40 - (THREAD_READS - 1));
    assert_eq!(*read.last().unwrap(), 39);
}

#[test]
fn ciphertext_is_told_by_its_armor_or_encryptions_parts() {
    assert!(!ciphertext(&mail("a", Some("Hello"))));
    assert!(ciphertext(&mail("a", Some(ARMORED))));
    let part = |name: &str, mime: &str| Attachment {
        name: name.into(),
        size: 10,
        mime: mime.into(),
        part: 1,
        section: String::new(),
        encoding: String::new(),
    };
    for (name, mime) in [
        ("encrypted.asc", "application/octet-stream"),
        ("smime.p7m", "application/pkcs7-mime"),
        ("", "application/pgp-encrypted"),
    ] {
        let mut sealed = mail("a", None);
        sealed.set_attachments(vec![part(name, mime)]);
        assert!(ciphertext(&sealed), "{name} {mime}");
    }
    let mut plain = mail("a", Some("Hello"));
    plain.set_attachments(vec![part("photo.jpg", "image/jpeg")]);
    assert!(!ciphertext(&plain));
}

#[test]
fn encrypted_mail_is_kept_in_memory() {
    let (b, p) = backend();
    let plain = mail("a", Some("Hello"));
    assert!(!keep_in_memory(&b, &plain, false));
    // Kept encrypted by its mailbox (Pinal's, Proton's).
    assert!(keep_in_memory(&b, &plain, true));
    // Encrypted end to end, as an OpenPGP message shows before it's opened.
    assert!(keep_in_memory(&b, &mail("a", Some(ARMORED)), false));
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn ahead_of_time_nothing_is_decrypted_or_downloaded_unasked() {
    let (b, p) = backend();
    let mut a = Account::new(Provider::Imap);
    a.id = "acct".into();
    // Listed with its text: read as it is.
    let listed = readable(
        &b,
        mail("a", Some("Hello")),
        Some(&a),
        Reading::Ahead { fetch: false },
    );
    assert_eq!(listed.body.as_deref(), Some("Hello"));
    // Saved with its text: read from the store.
    b.store.save_messages(&[mail("b", Some("Saved"))]).unwrap();
    let saved = readable(
        &b,
        mail("b", None),
        Some(&a),
        Reading::Ahead { fetch: false },
    );
    assert_eq!(saved.body.as_deref(), Some("Saved"));
    // Still encrypted end to end: written once the person opens it.
    let sealed = readable(
        &b,
        mail("c", Some(ARMORED)),
        Some(&a),
        Reading::Ahead { fetch: true },
    );
    assert!(!has_text(&sealed));
    // Not here, and not to be downloaded: no text.
    let missing = readable(
        &b,
        mail("d", None),
        Some(&a),
        Reading::Ahead { fetch: false },
    );
    assert!(!has_text(&missing));
    // Asked for, ciphertext is what the person would see unopened.
    let asked = readable(&b, mail("c", Some(ARMORED)), Some(&a), Reading::Asked);
    assert!(has_text(&asked));
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn proton_tuta_and_encrypted_pinal_mailboxes_are_zero_access() {
    let (b, p) = backend();
    assert!(zero_access(&b, &Account::new(Provider::Proton)));
    assert!(zero_access(&b, &Account::new(Provider::Tuta)));
    assert!(!zero_access(&b, &Account::new(Provider::Imap)));
    // A zero-access Pinal Mail account (read through its REST API), whose
    // keys aren't a mail bundle.
    let mut za = Account::new(Provider::Imap);
    za.service = crate::manage::model::Service::Pinal;
    za.zero_access = Some(crate::manage::model::ZeroAccess::default());
    assert!(zero_access(&b, &za));
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}
