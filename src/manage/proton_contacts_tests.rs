use super::*;
use crate::sync::proton::contact_pgp::{Mime, Scheme};

fn backend() -> Backend {
    let path =
        crate::sys::temp_dir().join(format!("picacho-proton-contacts-{}", uuid::Uuid::new_v4()));
    let keys = std::sync::Arc::new(crate::manage::vault::MemoryKeys::default());
    Backend::new(std::sync::Arc::new(
        Store::open_with_keys(&path, keys).expect("a store"),
    ))
}

/// Only Proton's contacts (and new ones in a Proton book) have them;
/// groups don't.
#[test]
fn sending_preferences_are_proton_contacts_own() {
    let b = backend();
    let kept = Card {
        href: "proton:c1".into(),
        vcard: "BEGIN:VCARD\r\nVERSION:4.0\r\nitem1.EMAIL:bo@example.org\r\nitem1.X-PM-SIGN:false\r\nEND:VCARD\r\n".into(),
        ..Default::default()
    };
    assert_eq!(
        b.proton_contact_pgp(&kept, "").map(|e| e.shown().sign),
        Some(Some(false))
    );
    let new = Card::default();
    assert_eq!(
        b.proton_contact_pgp(&new, "proton:contacts"),
        Some(ContactPgpEdit::default())
    );
    assert_eq!(
        b.proton_contact_pgp(&new, "https://dav.example/books/a/"),
        None
    );
    let group = Card {
        href: "proton-group:g1".into(),
        group: true,
        ..Default::default()
    };
    assert_eq!(b.proton_contact_pgp(&group, "proton:contacts"), None);
}

/// Changed for all addresses, each takes it (one added in the editor
/// too); changed for one, only it; untouched, nothing is written.
#[test]
fn edits_apply_to_all_addresses_or_one() {
    let read = vec![
        ("a@x.org".to_owned(), ContactPgp::default()),
        (
            "b@x.org".to_owned(),
            ContactPgp {
                sign: Some(true),
                ..Default::default()
            },
        ),
    ];
    let emails = ["A@x.org".to_owned(), "b@x.org".into(), "new@x.org".into()];
    let mut edit = ContactPgpEdit::of(read.clone());
    assert_eq!(edit.for_save(&emails), None);
    edit.change(|p| p.encrypt = Some(true));
    let all = edit.for_save(&emails).unwrap();
    assert_eq!(all.len(), 3);
    assert!(all.iter().all(|(_, p)| p.encrypt == Some(true)));
    assert_eq!(all[1].1.sign, Some(true), "its own kept");
    let mut one = ContactPgpEdit::of(read);
    one.chosen = Some(1);
    one.change(|p| p.mime = Some(Mime::Plain));
    assert_eq!(one.shown().mime, Some(Mime::Plain));
    let saved = one.for_save(&emails).unwrap();
    assert_eq!(saved.len(), 2, "the new address keeps Proton's defaults");
    assert_eq!(saved[0].1.mime, None);
    assert_eq!(saved[1].1.mime, Some(Mime::Plain));
}

/// Written into the card as saved, for each address, with the key Picacho
/// keeps for an address pinned when encrypting; saving it again changes
/// nothing of them.
#[test]
fn settings_and_pinned_keys_go_with_the_card() -> Result<()> {
    use crate::manage::openpgp::{Keyring, test_key};
    use pgp::composed::SignedPublicKey;
    let b = backend();
    let mut ring = Keyring::default();
    let theirs = test_key("Bo <bo@example.org>", "");
    ring.import(
        &SignedPublicKey::from(theirs).to_armored_string(Default::default())?,
        "",
    )?;
    b.set_keyring(ring)?;
    let card = Card {
        uid: "b1".into(),
        name: "Bo".into(),
        emails: vec!["bo@example.org".into(), "bo@nokey.example".into()],
        href: "proton:c1".into(),
        ..Default::default()
    };
    let pgp = ContactPgp {
        encrypt: Some(true),
        sign: Some(true),
        scheme: Some(Scheme::Mime),
        ..Default::default()
    };
    let each: Vec<(String, ContactPgp)> = card.emails.iter().map(|e| (e.clone(), pgp)).collect();
    let saved = b.with_contact_pgp(card.clone(), &each)?;
    assert!(contact_pgp::pinned(&saved.vcard, "bo@example.org"));
    assert!(!contact_pgp::pinned(&saved.vcard, "bo@nokey.example"));
    assert_eq!(
        saved.vcard.matches("X-PM-ENCRYPT:true").count(),
        2,
        "{}",
        saved.vcard
    );
    // As the save writes it: the details and the settings, unchanged.
    let written = carddav::to_vcard4(&carddav::write_vcard(&saved));
    assert_eq!(contact_pgp::read_each(&written)[0].1.sign, Some(true));
    assert!(contact_pgp::pinned(&written, "bo@example.org"));
    let parsed = carddav::parse_vcards(&written).remove(0);
    assert_eq!(parsed.emails, card.emails);
    // Off again: the settings go, the pinned key stays.
    let off: Vec<(String, ContactPgp)> = card
        .emails
        .iter()
        .map(|e| (e.clone(), ContactPgp::default()))
        .collect();
    let off = b.with_contact_pgp(saved, &off)?;
    assert!(!off.vcard.contains("X-PM-"), "{}", off.vcard);
    assert!(contact_pgp::pinned(&off.vcard, "bo@example.org"));
    Ok(())
}
