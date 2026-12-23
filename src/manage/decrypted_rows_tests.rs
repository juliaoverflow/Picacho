//! Security labels, writers and kinds of message through encryption, drafts
//! and sending, on a real `Backend`.
use super::super::smtp_tests::{SmtpFixture, keyring_for, no_script, smtp_account};
use super::*;
use crate::manage::message_context::MessageContext;
use crate::manage::policy;

fn secret() -> SecurityLabel {
    SecurityLabel::parse(
        b"marking=\"PROJECT SECRET\"; fgcolor=white; bgcolor=red; type=\":ess\"; label=\"MQYGASkCAQQ=\"",
    )
    .unwrap()
}

fn draft(a: &Account, id: &str) -> Draft {
    Draft {
        id: id.into(),
        account: a.id.clone(),
        to: "ana@example.com".into(),
        subject: "Plans".into(),
        body: "Meet at noon.".into(),
        security_label: Some(secret()),
        ..Draft::default()
    }
}

/// A draft's label, the kind it forwards and its voice recording come back
/// from its copy on the server, plain or sealed; changing any of them
/// uploads it again.
#[test]
fn drafts_keep_their_label_and_kind_on_the_server() -> Result<()> {
    let (b, a, path) = super::super::protocol_tests::backend(b"")?;
    let (ring, _) = keyring_for(&[])?;
    b.set_keyring(ring)?;
    let mut d = draft(&a, "kept");
    d.context = MessageContext::Fax;
    let unlabelled = Draft {
        security_label: None,
        ..d.clone()
    };
    assert_ne!(d.fingerprint(), unlabelled.fingerprint());
    for (encrypt, hide) in [(false, false), (true, false), (true, true)] {
        d.encrypt = encrypt;
        d.encrypt_subject = hide;
        let raw = b.draft_upload(&a, &d)?.context("uploaded")?;
        let outside = String::from_utf8_lossy(&raw);
        assert_eq!(outside.contains("SIO-Label:"), !hide, "{outside}");
        let back = b.draft_from(&a, "kept", &raw)?;
        assert_eq!(back.security_label, d.security_label);
        assert_eq!(back.context, MessageContext::Fax);
    }
    // Saved and opened again here.
    b.store.save_draft(&d)?;
    assert_eq!(
        b.store.draft("kept")?.unwrap().security_label,
        Some(secret())
    );
    // A recording.
    let recording = b.save_pasted("voice", "Voice note.opus", b"OggS")?;
    let d = Draft {
        id: "voice".into(),
        body: String::new(),
        attachments: vec![recording],
        voice_note: "Voice note.opus".into(),
        security_label: None,
        ..draft(&a, "voice")
    };
    let raw = b.draft_upload(&a, &d)?.context("uploaded")?;
    assert!(String::from_utf8_lossy(&raw).contains("Message-Context: voice-message\r\n"));
    let back = b.draft_from(&a, "voice-2", &raw)?;
    assert_eq!(
        crate::manage::message_context::of_draft(&back),
        MessageContext::Voice
    );
    // Someone else's message opened as new gives only what it shows.
    let copied = b.draft_parts(&a, "copy", &raw, false)?;
    assert!(copied.voice_note.is_empty() && copied.context.is_none());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A label can itself be sensitive: with the subject hidden it goes only
/// inside the encryption, stays out of the cache, and shows once decrypted.
#[test]
fn a_hidden_label_shows_only_decrypted() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, mut a, path) = smtp_account(&fixture)?;
    a.provider = Provider::Pop3;
    let (ring, _) = keyring_for(&["Ana <ana@example.com>"])?;
    b.set_keyring(ring)?;
    let d = Draft {
        encrypt: true,
        encrypt_subject: true,
        ..draft(&a, "sealed")
    };
    b.store.save_draft(&d)?;
    b.send(&a, &d)?;
    let seen = fixture.finish();
    let text = seen.transactions[0].text();
    assert!(
        !text.contains("SIO-Label") && !text.contains("SECRET"),
        "{text}"
    );
    let sent = b.store.messages(&a.id, Folder::Sent, 10)?.remove(0);
    assert!(sent.security_label().is_none());
    let read = b.read(&a, &sent)?;
    assert_eq!(read.security_label(), Some(&secret()));
    let row = b.store.message(&sent.id)?.unwrap();
    assert!(row.security_label().is_none(), "kept out of the cache");
    let shown = b.with_readable_previews(vec![row.clone()]).remove(0);
    assert_eq!(shown.security_label(), Some(&secret()));
    // Its answer starts with it, though the row has none.
    let _policy = policy::testing::set(policy::Policy {
        security_labels: vec![secret()],
        ..Default::default()
    });
    let mut answer = Draft::default();
    b.label_answer(&mut answer, &row);
    assert_eq!(answer.security_label, Some(secret()));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Which documents in encrypted mail seem to be signed is told from what
/// reading the message decrypted, with the keys gone since, as with a
/// security key not touched again. Checking one decrypts it as opening it
/// does.
#[test]
fn signed_documents_in_encrypted_mail_are_noticed_when_it_is_read() -> Result<()> {
    use crate::manage::esign::{Cancel, Coverage, Integrity};
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, mut a, path) = smtp_account(&fixture)?;
    a.provider = Provider::Pop3;
    let (ring, _) = keyring_for(&["Ana <ana@example.com>"])?;
    b.set_keyring(ring.clone())?;
    let file = |name: &str| {
        crate::sys::fs::read(format!(
            "{}/tests/fixtures/esign/later/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
    };
    let attachments = ["Contract 1.txt", "Contract 1.txt.p7s", "form-filled.pdf"]
        .iter()
        .map(|name| b.save_pasted("sealed", name, &file(name)?))
        .collect::<Result<Vec<_>>>()?;
    let d = Draft {
        encrypt: true,
        security_label: None,
        attachments,
        ..draft(&a, "sealed")
    };
    b.store.save_draft(&d)?;
    b.send(&a, &d)?;
    fixture.finish();
    let sent = b.store.messages(&a.id, Folder::Sent, 10)?.remove(0);
    // Nothing is known of one that hasn't been opened.
    assert!(b.seem_signed(&a, &sent).is_empty());
    let read = b.read(&a, &sent)?;
    b.set_keyring(crate::manage::openpgp::Keyring::default())?;
    let place = |name: &str| {
        read.attachments()
            .iter()
            .position(|x| x.name == name)
            .unwrap()
    };
    let signed = [place("Contract 1.txt.p7s"), place("form-filled.pdf")];
    for _ in 0..2 {
        let mut seem = b.seem_signed(&a, &read);
        seem.sort_unstable();
        let mut expected = signed;
        expected.sort_unstable();
        assert_eq!(seem, expected);
    }
    // One that can't be decrypted isn't one without a signature.
    let cancel = Cancel::default();
    assert!(b.check_document(&a, &read, signed[0], &cancel).is_err());
    b.set_keyring(ring)?;
    let check = |i| -> Result<_> {
        let s = b
            .check_document(&a, &read, i, &cancel)?
            .signatures
            .remove(0);
        assert_eq!((s.integrity, s.signer.as_str()), (Integrity::Intact, "Bo"));
        Ok(s)
    };
    assert_eq!(check(signed[0])?.of, ["Contract 1.txt"]);
    assert_eq!(check(signed[1])?.coverage, Coverage::AddedTo);
    cancel.cancel();
    assert!(b.check_document(&a, &read, signed[0], &cancel).is_err());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// With the subject shown, the label is outside too, as it is, and signed
/// or encrypted inside.
#[test]
fn a_label_is_protected_as_the_other_headers_are() -> Result<()> {
    let (b, a, path) = super::super::protocol_tests::backend(b"")?;
    let (ring, _) = keyring_for(&["Ana <ana@example.com>"])?;
    let certs = b.certificates();
    for (sign, encrypt) in [(true, false), (true, true)] {
        let d = Draft {
            sign,
            encrypt,
            ..draft(&a, "protected")
        };
        let built = crate::sync::smtp::build(&a, &d, false)?;
        let keys = crate::sync::smtp::Keys {
            ring: &ring,
            certs: &certs,
        };
        let raw = crate::sync::smtp::protected(&built, &d, &keys)?;
        let outer = outer_sender_fields(&raw);
        assert_eq!(outer.security_label(), Some(&secret()));
        // Changed outside, the protected one is what shows.
        let changed = String::from_utf8(raw)?.replacen("PROJECT SECRET", "PUBLIC", 1);
        let (shown, _) = crate::manage::openpgp::open(changed.as_bytes(), &ring).unwrap();
        assert_eq!(
            outer_sender_fields(&shown).security_label(),
            Some(&secret())
        );
    }
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A label is never dropped on the way out: a service that can't carry it
/// refuses the message, whichever path sends it.
#[test]
fn sending_through_proton_with_a_label_is_refused() -> Result<()> {
    let (b, mut a, path) = super::super::protocol_tests::backend(b"")?;
    a.provider = Provider::Proton;
    let error = format!("{:#}", b.send(&a, &draft(&a, "refused")).unwrap_err());
    assert!(error.contains("can’t send security labels"), "{error}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Mail to a list the account hears from says who wrote it; mail to people
/// doesn't.
#[test]
fn mail_to_a_known_list_carries_author() -> Result<()> {
    let fixture = SmtpFixture::start("250-fixture\r\n250 AUTH PLAIN\r\n", no_script())?;
    let (b, a, path) = smtp_account(&fixture)?;
    let post = b"From: bo@example.org\r\nList-Unsubscribe: <https://lists.example.net/u>\r\nList-Post: <mailto:users@lists.example.net>\r\nSubject: Hi\r\n\r\nHi\r\n";
    let id = format!("{}:INBOX:1:1", a.id);
    let m = parse_message(post, &a, &id, Folder::Inbox, "INBOX", 1)?;
    b.store.save_messages(&[m])?;
    for (id, to) in [
        ("list", "users@lists.example.net"),
        ("person", "bo@example.org"),
    ] {
        let d = Draft {
            to: to.into(),
            security_label: None,
            ..draft(&a, id)
        };
        b.store.save_draft(&d)?;
        b.send(&a, &d)?;
    }
    let seen = fixture.finish();
    let authors: Vec<bool> = seen
        .transactions
        .iter()
        .map(|t| t.text().contains("\r\nAuthor: "))
        .collect();
    assert_eq!(authors, [true, false]);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Mail downloaded before these fields were kept gets them from its source,
/// and keeps the rest of its row.
#[test]
fn older_mail_is_read_again_for_them() -> Result<()> {
    let (b, a, path) = super::super::protocol_tests::backend(b"")?;
    let raw = b"From: users@lists.example.net\r\nAuthor: Ana <ana@example.org>\r\nMessage-Context: Voice-Message\r\nSIO-Label: marking=SECRET\r\nSubject: Hi\r\n\r\nHi\r\n";
    let id = format!("{}:INBOX:1:1", a.id);
    let now = parse_message(raw, &a, &id, Folder::Inbox, "INBOX", 1)?;
    let mut old = now.clone();
    old.keep_outer_sender_fields(Mail::default());
    old.starred = true;
    b.store.save_download(&old, raw)?;
    assert!(!b.store.message(&id)?.unwrap().has_sender_fields());
    assert_eq!(b.store.backfill_sender_fields()?, 1);
    let row = b.store.message(&id)?.unwrap();
    assert_eq!(row.authors(), now.authors());
    assert_eq!(row.context(), MessageContext::Voice);
    assert_eq!(row.security_label(), now.security_label());
    assert!(row.starred && row.body.is_some());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
