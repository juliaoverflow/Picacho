use super::*;
use crate::manage::store::Store;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.0);
    }
}

fn backend() -> (Dir, Backend) {
    let dir =
        crate::sys::temp_dir().join(format!("picacho-senders-{}", uuid::Uuid::new_v4().simple()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = std::sync::Arc::default();
    let store = Store::open_with_keys(&dir, keys).unwrap();
    (Dir(dir), Backend::new(std::sync::Arc::new(store)))
}

/// Every sender's picture `b` finds for `wanted`, by address.
fn find(b: &Backend, wanted: &[(&str, &str)]) -> Vec<(String, Option<Picture>)> {
    let wanted: Vec<(String, String)> = wanted
        .iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect();
    let found = Mutex::new(Vec::new());
    b.find_sender_pictures(&wanted, &|address, picture| {
        found.lock().unwrap().push((address, picture));
    });
    let mut found = found.into_inner().unwrap();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Only what needs no network: Gravatar, Libravatar and organizations'
/// directories off, website icons too.
fn offline(b: &Backend) {
    for source in [Source::Directory, Source::Icon] {
        b.set_sender_picture_on(source, false).unwrap();
    }
}

fn png_data_uri() -> String {
    use base64::Engine as _;
    let mut png = Vec::new();
    image::DynamicImage::new_rgb8(4, 4)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    )
}

#[test]
fn addresses_are_read_from_from_lines() {
    assert_eq!(
        sender_address("Bo Lee <Bo.Lee@Example.ORG>").as_deref(),
        Some("bo.lee@example.org")
    );
    assert_eq!(
        sender_address(" ana@shop.example ").as_deref(),
        Some("ana@shop.example")
    );
    for bad in [
        "",
        "Bo Lee",
        "<@example.org>",
        "bo@localhost",
        "a b@c.example",
    ] {
        assert_eq!(sender_address(bad), None, "{bad}");
    }
}

#[test]
fn icons_are_the_registrable_domains_never_a_mailbox_providers() {
    assert_eq!(
        icon_domain("news@mail.shop.com").as_deref(),
        Some("shop.com")
    );
    assert_eq!(icon_domain("ana@gmail.com"), None);
    assert_eq!(icon_domain("ana@outlook.com"), None);
}

#[test]
fn directories_are_asked_only_about_colleagues() {
    let mut work = Account::new(crate::manage::model::Provider::Imap);
    work.email = "me@corp.example.com".into();
    assert!(colleague(&work, "bo@example.com"));
    assert!(!colleague(&work, "bo@other.com"));
    let mut personal = Account::new(crate::manage::model::Provider::Imap);
    personal.email = "me@gmail.com".into();
    assert!(!colleague(&personal, "bo@gmail.com"));
}

#[test]
fn gravatar_and_libravatar_are_off_until_turned_on() {
    let (_dir, b) = backend();
    assert!(b.sender_picture_on(Source::Contact));
    assert!(b.sender_picture_on(Source::Directory));
    assert!(b.sender_picture_on(Source::Icon));
    assert!(b.sender_picture_on(Source::Own));
    assert!(!b.sender_picture_on(Source::Gravatar));
    assert!(!b.sender_picture_on(Source::Libravatar));
    b.set_sender_picture_on(Source::Libravatar, true).unwrap();
    assert!(b.sender_picture_on(Source::Libravatar));
    assert!(b.set_sender_picture_on(Source::Own, false).is_err());
}

#[test]
fn icons_come_through_duckduckgo_unless_another_way_is_chosen() {
    let (_dir, b) = backend();
    assert_eq!(b.icon_route(), IconRoute::DuckDuckGo);
    assert!(
        b.set_icon_route(&IconRoute::Service("https://icons.example/".into()))
            .is_err(),
        "no {{domain}}"
    );
    assert_eq!(b.icon_route(), IconRoute::DuckDuckGo);
    // A kept icon is fetched again the new way.
    b.note_found(
        "news@shop.com",
        Entry {
            file: Some("icon.png".into()),
            source: Some(Source::Icon),
            asked: vec![Source::Icon],
            checked: now(),
            key: 0,
        },
    );
    let mine = IconRoute::Service("https://icons.example/{domain}.png".into());
    b.set_icon_route(&mine).unwrap();
    assert_eq!(b.icon_route(), mine);
    assert!(b.entry(ADDRESS, "news@shop.com").is_none());
    b.set_icon_route(&IconRoute::Direct).unwrap();
    assert_eq!(b.icon_route(), IconRoute::Direct);
    // The service given stays, to choose again.
    assert_eq!(b.icon_service(), "https://icons.example/{domain}.png");
}

#[test]
fn contacts_photos_are_shown_and_forgotten_when_turned_off() {
    let (_dir, b) = backend();
    offline(&b);
    b.save_contact(carddav::Card {
        uid: "bo".into(),
        name: "Bo Lee".into(),
        emails: vec!["Bo@Example.org".into()],
        photo: png_data_uri(),
        ..Default::default()
    })
    .unwrap();
    let found = find(
        &b,
        &[("Bo Lee <bo@example.org>", "a1"), ("ana@example.org", "a1")],
    );
    assert_eq!(found.len(), 2);
    assert_eq!(found[0], ("ana@example.org".into(), None));
    let (address, picture) = &found[1];
    assert_eq!(address, "bo@example.org");
    let picture = picture.clone().unwrap();
    assert_eq!(picture.source, Source::Contact);
    // Cut round: its corners are see-through, its middle isn't.
    let kept = image::open(&picture.path).unwrap().to_rgba8();
    assert_eq!(kept.dimensions(), (SIDE, SIDE));
    assert_eq!(kept.get_pixel(0, 0)[3], 0);
    assert_eq!(kept.get_pixel(SIDE / 2, SIDE / 2)[3], 255);
    assert_eq!(b.sender_pictures().get("bo@example.org"), Some(&picture));
    // Asked again, the same file serves.
    let again = find(&b, &[("bo@example.org", "a1")]);
    assert_eq!(again[0].1.as_ref(), Some(&picture));

    b.set_sender_picture_on(Source::Contact, false).unwrap();
    assert!(b.sender_pictures().is_empty());
    assert!(!picture.path.exists());
}

#[test]
fn your_own_addresses_show_your_accounts_picture() {
    let (_dir, b) = backend();
    offline(&b);
    let mut a = Account::new(crate::manage::model::Provider::Imap);
    a.id = "me".into();
    a.email = "Me@Example.org".into();
    b.store.save_account(&a).unwrap();
    let mut png = Vec::new();
    image::DynamicImage::new_rgb8(8, 8)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    b.set_avatar("me", &png, "custom").unwrap();
    let found = find(&b, &[("Me <me@example.org>", "me")]);
    assert_eq!(found[0].1.as_ref().map(|p| p.source), Some(Source::Own));
}

#[test]
fn hidden_senders_show_none_and_clearing_forgets_all() {
    let (_dir, b) = backend();
    offline(&b);
    b.save_contact(carddav::Card {
        uid: "bo".into(),
        emails: vec!["bo@example.org".into()],
        photo: png_data_uri(),
        ..Default::default()
    })
    .unwrap();
    b.set_sender_picture_hidden("Bo@Example.org", true).unwrap();
    assert!(b.hidden_senders().contains("bo@example.org"));
    assert_eq!(find(&b, &[("bo@example.org", "a1")])[0].1, None);
    b.set_sender_picture_hidden("bo@example.org", false)
        .unwrap();
    let picture = find(&b, &[("bo@example.org", "a1")])[0].1.clone().unwrap();
    b.clear_sender_pictures().unwrap();
    assert!(b.sender_pictures().is_empty());
    assert!(!picture.path.exists());
    b.set_sender_picture_hidden("bo@example.org", true).unwrap();
    b.clear_sender_pictures().unwrap();
    assert!(
        b.hidden_senders().contains("bo@example.org"),
        "hiding stays"
    );
}

#[test]
fn what_was_found_lately_isnt_asked_again() {
    let (_dir, b) = backend();
    offline(&b);
    b.set_sender_picture_on(Source::Gravatar, true).unwrap();
    b.note_found(
        "ana@example.org",
        Entry {
            asked: vec![Source::Gravatar],
            checked: now(),
            ..Entry::default()
        },
    );
    // Gravatar isn't asked (tests are offline): what was noted answers.
    assert_eq!(
        find(&b, &[("ana@example.org", "a1")]),
        [("ana@example.org".into(), None)]
    );
    // Turning a source off and on again asks it again.
    b.set_sender_picture_on(Source::Gravatar, false).unwrap();
    assert!(
        b.entry(ADDRESS, "ana@example.org")
            .unwrap()
            .asked
            .is_empty()
    );
}

#[test]
fn failing_sources_rest_across_restarts() {
    let (_dir, b) = backend();
    assert!(!b.resting("gravatar"));
    b.rest("gravatar");
    assert!(b.resting("gravatar"));
    let reopened = Backend::new(b.store.clone());
    assert!(reopened.resting("gravatar"));
}

#[test]
fn website_icons_fill_their_square_on_white_with_rounded_corners() {
    let (_dir, b) = backend();
    // A 16-pixel icon, see-through but for a black middle.
    let mut icon = image::RgbaImage::new(16, 16);
    icon.put_pixel(8, 8, image::Rgba([0, 0, 0, 255]));
    let file = b.keep_image(icon.into(), true).unwrap();
    let kept = image::open(b.senders_folder().join(file))
        .unwrap()
        .to_rgba8();
    assert_eq!(kept.dimensions(), (SIDE, SIDE));
    // Rounded corners; the edges' middles and what was see-through, white.
    assert_eq!(kept.get_pixel(0, 0)[3], 0);
    assert_eq!(*kept.get_pixel(SIDE / 2, 0), image::Rgba([255; 4]));
    assert_eq!(*kept.get_pixel(SIDE / 8, SIDE / 2), image::Rgba([255; 4]));
}

/// The composer's suggestions show contacts' photos, embedded or fetched
/// from their address, and pictures found for senders, never website
/// icons; nothing else is looked up.
#[test]
fn recipients_show_contacts_photos_embedded_or_by_address() {
    use crate::sync::rest::test_server;
    let (_dir, b) = backend();
    let mut png = Vec::new();
    image::DynamicImage::new_rgb8(4, 4)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let server =
        test_server::start_raw(move |_| (200, "image/png".into(), png.clone(), Vec::new()));
    b.save_contact(carddav::Card {
        uid: "bo".into(),
        name: "Bo Lee".into(),
        emails: vec!["bo@example.org".into()],
        photo: png_data_uri(),
        ..Default::default()
    })
    .unwrap();
    b.save_contact(carddav::Card {
        uid: "cy".into(),
        name: "Cy".into(),
        emails: vec!["cy@example.org".into()],
        photo: format!("{}/cy.png", server.base),
        ..Default::default()
    })
    .unwrap();
    let found = b.recipient_pictures(&[
        "bo@example.org".into(),
        "Cy@Example.org".into(),
        "nobody@example.org".into(),
    ]);
    assert_eq!(found.len(), 2, "{found:?}");
    for address in ["bo@example.org", "cy@example.org"] {
        assert!(found[address].is_file(), "{address}");
    }
    assert_eq!(server.seen.lock().unwrap().len(), 1);
    // Kept: the reader's lookup finds the same file without asking again.
    assert_eq!(
        b.sender_pictures().get("cy@example.org").map(|p| &p.path),
        Some(&found["cy@example.org"])
    );
    assert_eq!(b.recipient_pictures(&["cy@example.org".into()]), {
        let mut m = HashMap::new();
        m.insert("cy@example.org".to_owned(), found["cy@example.org"].clone());
        m
    });
    assert_eq!(server.seen.lock().unwrap().len(), 1);
    // Hidden, none; turned off, none.
    b.set_sender_picture_hidden("bo@example.org", true).unwrap();
    assert!(b.recipient_pictures(&["bo@example.org".into()]).is_empty());
    b.set_sender_picture_on(Source::Contact, false).unwrap();
    assert!(b.recipient_pictures(&["cy@example.org".into()]).is_empty());
}
