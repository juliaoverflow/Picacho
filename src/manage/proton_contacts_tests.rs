use super::*;
use crate::sync::proton::contact_pgp::Scheme;

fn backend() -> Backend {
    let path =
        std::env::temp_dir().join(format!("picacho-proton-contacts-{}", uuid::Uuid::new_v4()));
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
        b.proton_contact_pgp(&kept, "").and_then(|p| p.sign),
        Some(false)
    );
    let new = Card::default();
    assert_eq!(
        b.proton_contact_pgp(&new, "proton:contacts"),
        Some(ContactPgp::default())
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
    let elsewhere = Card {
        href: "https://dav.example/books/a/1.vcf".into(),
        ..Default::default()
    };
    assert_eq!(b.proton_contact_pgp(&elsewhere, ""), None);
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
        pinned: 0,
    };
    let saved = b.with_contact_pgp(card.clone(), &pgp)?;
    assert!(contact_pgp::pinned(&saved.vcard, "bo@example.org"));
    assert!(!contact_pgp::pinned(&saved.vcard, "bo@nokey.example"));
    assert_eq!(
        saved.vcard.matches("X-PM-ENCRYPT:true").count(),
        2,
        "{}",
        saved.vcard
    );
    let read = contact_pgp::read(&saved.vcard);
    assert_eq!(
        (read.encrypt, read.sign, read.scheme),
        (Some(true), Some(true), Some(Scheme::Mime))
    );
    // As the save writes it: the details and the settings, unchanged.
    let written = carddav::to_vcard4(&carddav::write_vcard(&saved));
    assert_eq!(contact_pgp::read(&written).sign, Some(true));
    assert!(contact_pgp::pinned(&written, "bo@example.org"));
    let parsed = carddav::parse_vcards(&written).remove(0);
    assert_eq!(parsed.emails, card.emails);
    // Off again: the settings go, the pinned key stays.
    let off = b.with_contact_pgp(saved, &ContactPgp::default())?;
    assert!(!off.vcard.contains("X-PM-"), "{}", off.vcard);
    assert!(contact_pgp::pinned(&off.vcard, "bo@example.org"));
    Ok(())
}
