use super::super::{Card, parse_vcards, to_vcard4, write_vcard};
use super::*;

const V4: &str = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN;ALTID=1;LANGUAGE=en:Ana Ek\r\nFN;ALTID=1;LANGUAGE=sv:Ana Ek på svenska\r\nN:Ek;Ana;;;\r\nCLIENTPIDMAP:1;urn:uuid:3df403f4-5924-4bb7-b077-3c711d9eb34b\r\nEMAIL;TYPE=work;PREF=1;PID=1.1:ana@work.example\r\nEMAIL;TYPE=home;PID=2.1:ana@home.example\r\nTEL;VALUE=uri;TYPE=\"cell,voice\";PID=3.1:tel:+46701234567\r\nADR;TYPE=home:;;Storgatan 1;Lund;;222 22;Sweden\r\nKEY:data:application/pgp-keys;base64,AAAA\r\nKEY;MEDIATYPE=application/pkix-cert:https://example.com/ana.cer\r\nLOGO:https://example.com/logo.png\r\nSOUND:data:audio/ogg;base64,BBBB\r\nGENDER:F;woman\r\nCATEGORIES:friends,board\r\nROLE:Chair\r\nGEO:geo:55.7,13.19\r\nTZ:Europe/Stockholm\r\nLANG;PREF=2:en\r\nLANG;PREF=1:sv\r\nFBURL:https://example.com/fb/ana.ifb\r\nCALURI:https://example.com/cal/ana\r\nCALADRURI:mailto:ana@work.example\r\nEXPERTISE;LEVEL=expert;INDEX=1:chemistry\r\nHOBBY;LEVEL=high:sailing\r\nINTEREST;LEVEL=medium:jazz\r\nORG-DIRECTORY:https://example.com/directory\r\nJSPROP;JSPTR=\"example.com:foo\":\"bar\"\r\nTITLE;ALTID=2;LANGUAGE=en:Chair of the board\r\nTITLE;ALTID=2;LANGUAGE=sv:Styrelseordförande\r\nUID:urn:uuid:ana\r\nEND:VCARD\r\n";

fn one(text: &str) -> Card {
    parse_vcards(text).into_iter().next().expect("a card")
}

/// The card's lines, unfolded.
fn lines(text: &str) -> Vec<String> {
    text.replace("\r\n ", "")
        .split("\r\n")
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_vcard4_cards_further_properties_are_modelled() {
    let card = one(V4);
    assert_eq!(card.name, "Ana Ek");
    assert_eq!(
        card.alt_names,
        [("sv".to_owned(), "Ana Ek på svenska".to_owned())]
    );
    assert_eq!(
        card.title, "Chair of the board",
        "another form isn't the title"
    );
    assert_eq!(card.emails, ["ana@work.example", "ana@home.example"]);
    assert_eq!(card.email_types_of("ANA@work.example"), "pref,work");
    assert_eq!(card.email_types_of("ana@home.example"), "home");
    assert_eq!(card.phones, ["+46701234567"]);
    assert_eq!(card.phone_types_of("+46701234567"), "cell");
    assert_eq!(card.address_types_of(&card.addresses[0]), "home");
    assert_eq!(
        card.keys,
        [
            "data:application/pgp-keys;base64,AAAA",
            "https://example.com/ana.cer"
        ]
    );
    assert_eq!(card.logo, "https://example.com/logo.png");
    assert_eq!(card.sound, "data:audio/ogg;base64,BBBB");
    assert_eq!(
        (card.gender.as_str(), card.gender_identity.as_str()),
        ("F", "woman")
    );
    assert_eq!(card.categories, ["friends", "board"]);
    assert_eq!(card.role, "Chair");
    assert_eq!(card.geo, "geo:55.7,13.19");
    assert_eq!(card.tz, "Europe/Stockholm");
    assert_eq!(card.langs, ["sv", "en"], "the preferred first");
    assert_eq!(card.fb_urls, ["https://example.com/fb/ana.ifb"]);
    assert_eq!(card.cal_uris, ["https://example.com/cal/ana"]);
    assert_eq!(card.cal_adr_uris, ["mailto:ana@work.example"]);
    assert_eq!(
        card.client_pids,
        [(
            "1".to_owned(),
            "urn:uuid:3df403f4-5924-4bb7-b077-3c711d9eb34b".to_owned()
        )]
    );
    assert_eq!(
        card.expertise,
        [("expert".to_owned(), "chemistry".to_owned())]
    );
    assert_eq!(card.hobbies, [("high".to_owned(), "sailing".to_owned())]);
    assert_eq!(card.interests, [("medium".to_owned(), "jazz".to_owned())]);
    assert_eq!(card.org_directories, ["https://example.com/directory"]);
    assert_eq!(
        card.js_props,
        [("example.com:foo".to_owned(), "\"bar\"".to_owned())]
    );
}

#[test]
fn an_unchanged_card_keeps_every_line() {
    let card = one(V4);
    let written = lines(&write_vcard(&card));
    for line in lines(V4) {
        assert!(written.contains(&line), "{line} kept: {written:#?}");
    }
    assert_eq!(written.len(), lines(V4).len());
}

#[test]
fn changed_labels_are_written_with_the_pid_kept() {
    let mut card = one(V4);
    card.email_types = vec![
        ("ana@work.example".into(), "work".into()),
        ("ana@home.example".into(), "home,pref".into()),
    ];
    let written = lines(&write_vcard(&card));
    assert!(
        written.contains(&"EMAIL;TYPE=work;PID=1.1:ana@work.example".to_owned()),
        "{written:#?}"
    );
    assert!(
        written.contains(&"EMAIL;TYPE=home;PID=2.1;PREF=1:ana@home.example".to_owned()),
        "{written:#?}"
    );
    // The number didn't change: its line stays as it was.
    assert!(
        written.contains(&"TEL;VALUE=uri;TYPE=\"cell,voice\";PID=3.1:tel:+46701234567".to_owned())
    );
    let back = one(&written.join("\r\n"));
    assert_eq!(back.email_types_of("ana@home.example"), "home,pref");
    assert_eq!(back.emails[0], "ana@home.example", "the preferred first");
}

#[test]
fn an_address_changed_in_place_keeps_its_pid() {
    let mut card = one(V4);
    card.emails[1] = "ana@new.example".into();
    card.email_types = vec![
        ("ana@work.example".into(), "pref,work".into()),
        ("ana@new.example".into(), "home".into()),
    ];
    let written = lines(&write_vcard(&card));
    assert!(written.contains(&"EMAIL;TYPE=work;PREF=1;PID=1.1:ana@work.example".to_owned()));
    assert!(
        written.contains(&"EMAIL;TYPE=home;PID=2.1:ana@new.example".to_owned()),
        "{written:#?}"
    );
    assert!(!written.iter().any(|l| l.contains("ana@home.example")));
}

#[test]
fn names_in_other_languages_are_edited() {
    let mut card = one(V4);
    card.name = "Ana Maria Ek".into();
    card.alt_names = vec![("de".into(), "Ana Ek auf Deutsch".into())];
    let written = lines(&write_vcard(&card));
    assert!(
        written.contains(&"FN;ALTID=1:Ana Maria Ek".to_owned()),
        "{written:#?}"
    );
    assert!(written.contains(&"FN;ALTID=1;LANGUAGE=de:Ana Ek auf Deutsch".to_owned()));
    assert!(!written.iter().any(|l| l.contains("svenska")));
    let back = one(&written.join("\r\n"));
    assert_eq!(back.name, "Ana Maria Ek");
    assert_eq!(back.alt_names, card.alt_names);
    // A name in another language added to a card with none: the name
    // gets the ALTID too.
    let mut plain = one("BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Bo\r\nUID:bo\r\nEND:VCARD\r\n");
    plain.alt_names = vec![("ja".into(), "ボー".into())];
    let written = lines(&write_vcard(&plain));
    assert!(
        written.contains(&"FN;ALTID=1:Bo".to_owned()),
        "{written:#?}"
    );
    assert!(written.contains(&"FN;ALTID=1;LANGUAGE=ja:ボー".to_owned()));
}

#[test]
fn other_forms_go_with_the_value_they_are_of() {
    let mut card = one(V4);
    card.title = "Treasurer".into();
    let written = lines(&write_vcard(&card));
    assert!(
        !written.iter().any(|l| l.starts_with("TITLE;ALTID=2")),
        "{written:#?}"
    );
    assert!(written.contains(&"TITLE:Treasurer".to_owned()));
}

#[test]
fn further_properties_are_edited() {
    let mut card = one(V4);
    card.keys.remove(1);
    card.keys
        .push("data:application/pkix-cert;base64,MIIB".into());
    card.logo.clear();
    card.gender = "O".into();
    card.gender_identity = "non-binary".into();
    card.categories = vec!["board".into()];
    card.role = "Member".into();
    card.geo = "geo:59.33,18.07".into();
    card.tz = "+01:00".into();
    card.langs = vec!["en".into()];
    card.fb_urls.clear();
    card.cal_adr_uris = vec!["mailto:ana@home.example".into()];
    card.expertise = vec![("average".into(), "chemistry".into())];
    card.hobbies.clear();
    card.js_props
        .push(("example.com:a/b".into(), "[1,2]".into()));
    let written = lines(&write_vcard(&card));
    let has = |l: &str| written.iter().any(|w| w == l);
    assert!(has("KEY:data:application/pgp-keys;base64,AAAA"));
    assert!(!written.iter().any(|l| l.contains("ana.cer")));
    assert!(
        has("KEY:data:application/pkix-cert;base64,MIIB"),
        "{written:#?}"
    );
    assert!(!written.iter().any(|l| l.starts_with("LOGO")));
    assert!(has("GENDER:O;non-binary"));
    assert!(has("CATEGORIES:board"));
    assert!(has("ROLE:Member"));
    assert!(has("GEO:geo:59.33,18.07"));
    assert!(has("TZ:+01:00"));
    assert!(has("LANG:en"));
    assert!(!written.iter().any(|l| l.starts_with("FBURL")));
    assert!(has("CALURI:https://example.com/cal/ana"));
    assert!(has("CALADRURI:mailto:ana@home.example"));
    assert!(has("EXPERTISE;LEVEL=average:chemistry"));
    assert!(!written.iter().any(|l| l.starts_with("HOBBY")));
    assert!(has("INTEREST;LEVEL=medium:jazz"));
    assert!(has("JSPROP;JSPTR=\"example.com:foo\":\"bar\""));
    assert!(
        has("JSPROP;JSPTR=\"example.com:a/b\":[1\\,2]"),
        "{written:#?}"
    );
    assert!(has(
        "CLIENTPIDMAP:1;urn:uuid:3df403f4-5924-4bb7-b077-3c711d9eb34b"
    ));
    let back = one(&written.join("\r\n"));
    assert_eq!(back.keys, card.keys);
    assert_eq!(back.js_props, card.js_props);
    assert_eq!(back.gender_identity, "non-binary");
    assert_eq!(back.expertise, card.expertise);
}

#[test]
fn a_vcard3_cards_labels_keys_and_position_are_read_and_kept() {
    let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bo Lund\r\nN:Lund;Bo;;;\r\nitem1.EMAIL;type=INTERNET;type=WORK;type=pref:bo@work.example\r\nitem1.X-ABLabel:_$!<Work>!$_\r\nTEL;type=CELL;type=VOICE;type=pref:+46 70 000\r\nKEY;TYPE=PGP;ENCODING=b:QUJD\r\nLOGO;ENCODING=b;TYPE=PNG:iVBO\r\nGEO:55.7;13.19\r\nTZ:-05:00\r\nUID:bo\r\nEND:VCARD\r\n";
    let card = one(text);
    assert_eq!(card.email_types_of("bo@work.example"), "pref,work");
    assert_eq!(card.phone_types_of("+46 70 000"), "cell,pref");
    assert_eq!(card.keys, ["data:application/pgp-keys;base64,QUJD"]);
    assert_eq!(card.logo, "data:image/png;base64,iVBO");
    assert_eq!(card.geo, "geo:55.7,13.19");
    assert_eq!(card.tz, "-05:00");
    assert_eq!(lines(&write_vcard(&card)), lines(text));
    // Its labels changed: written in 3.0's way, its own label dropped.
    let mut changed = card.clone();
    changed.email_types = vec![("bo@work.example".into(), "home".into())];
    let written = lines(&write_vcard(&changed));
    assert!(
        written.contains(&"EMAIL;TYPE=home:bo@work.example".to_owned()),
        "{written:#?}"
    );
    assert!(!written.iter().any(|l| l.contains("X-ABLabel")));
}

#[test]
fn a_card_made_here_reads_back_as_it_was() {
    let card = Card {
        uid: "new".into(),
        name: "Cy Berg".into(),
        emails: vec!["cy@example.com".into()],
        email_types: vec![("cy@example.com".into(), "pref,work".into())],
        phones: vec!["+1 555 0100".into()],
        phone_types: vec![("+1 555 0100".into(), "cell".into())],
        addresses: vec!["Main St 1, Springfield, IL, 62701, USA".into()],
        address_types: vec![(
            "Main St 1, Springfield, IL, 62701, USA".into(),
            "work".into(),
        )],
        alt_names: vec![("fr".into(), "Cy Montagne".into())],
        keys: vec![
            "data:application/pgp-keys;base64,AAAA".into(),
            "https://example.com/cy.asc".into(),
        ],
        logo: "data:image/png;base64,iVBO".into(),
        sound: "https://example.com/cy.ogg".into(),
        gender: "M".into(),
        categories: vec!["a, b".into(), "c".into()],
        role: "Lead".into(),
        geo: "geo:40.7,-74.0".into(),
        tz: "America/New_York".into(),
        langs: vec!["en".into(), "fr".into()],
        fb_urls: vec!["https://example.com/fb".into()],
        cal_uris: vec!["https://example.com/cal".into()],
        cal_adr_uris: vec!["mailto:cy@example.com".into()],
        expertise: vec![("expert".into(), "law".into())],
        hobbies: vec![("low".into(), "golf".into())],
        interests: vec![(String::new(), "maps".into())],
        org_directories: vec!["ldap://ldap.example.com/o=Example".into()],
        js_props: vec![("example.com:x".into(), "{\"y\":1}".into())],
        ..Default::default()
    };
    let text = write_vcard(&card);
    let back = one(&text);
    for (field, a, b) in [
        (
            "emails",
            format!("{:?}", card.emails),
            format!("{:?}", back.emails),
        ),
        (
            "email_types",
            format!("{:?}", card.email_types),
            format!("{:?}", back.email_types),
        ),
        (
            "phone_types",
            format!("{:?}", card.phone_types),
            format!("{:?}", back.phone_types),
        ),
        (
            "address_types",
            format!("{:?}", card.address_types),
            format!("{:?}", back.address_types),
        ),
        (
            "alt_names",
            format!("{:?}", card.alt_names),
            format!("{:?}", back.alt_names),
        ),
        (
            "keys",
            format!("{:?}", card.keys),
            format!("{:?}", back.keys),
        ),
        ("logo", card.logo.clone(), back.logo.clone()),
        ("sound", card.sound.clone(), back.sound.clone()),
        ("gender", card.gender.clone(), back.gender.clone()),
        (
            "categories",
            format!("{:?}", card.categories),
            format!("{:?}", back.categories),
        ),
        ("role", card.role.clone(), back.role.clone()),
        ("geo", card.geo.clone(), back.geo.clone()),
        ("tz", card.tz.clone(), back.tz.clone()),
        (
            "langs",
            format!("{:?}", card.langs),
            format!("{:?}", back.langs),
        ),
        (
            "fb_urls",
            format!("{:?}", card.fb_urls),
            format!("{:?}", back.fb_urls),
        ),
        (
            "cal_uris",
            format!("{:?}", card.cal_uris),
            format!("{:?}", back.cal_uris),
        ),
        (
            "cal_adr_uris",
            format!("{:?}", card.cal_adr_uris),
            format!("{:?}", back.cal_adr_uris),
        ),
        (
            "expertise",
            format!("{:?}", card.expertise),
            format!("{:?}", back.expertise),
        ),
        (
            "hobbies",
            format!("{:?}", card.hobbies),
            format!("{:?}", back.hobbies),
        ),
        (
            "interests",
            format!("{:?}", card.interests),
            format!("{:?}", back.interests),
        ),
        (
            "org_directories",
            format!("{:?}", card.org_directories),
            format!("{:?}", back.org_directories),
        ),
        (
            "js_props",
            format!("{:?}", card.js_props),
            format!("{:?}", back.js_props),
        ),
    ] {
        assert_eq!(a, b, "{field} in {text}");
    }
    // Written again unchanged, nothing moves.
    assert_eq!(write_vcard(&back), text);
    // As vCard 4.0, in its forms.
    let v4 = lines(&to_vcard4(&text));
    let has = |l: &str| v4.iter().any(|w| w == l);
    assert!(has("EMAIL;TYPE=work;PREF=1:cy@example.com"), "{v4:#?}");
    assert!(has("KEY:data:application/pgp-keys;base64,AAAA"));
    assert!(has("KEY:https://example.com/cy.asc"));
    assert!(has("LOGO:data:image/png;base64,iVBO"));
    assert!(has("SOUND:https://example.com/cy.ogg"));
    assert!(has("GEO:geo:40.7,-74.0"));
    let back4 = one(&v4.join("\r\n"));
    assert_eq!(back4.keys, card.keys);
    assert_eq!(back4.email_types, card.email_types);
    assert_eq!(back4.geo, "geo:40.7,-74.0");
}

#[test]
fn a_key_written_as_text_is_kept_as_data() {
    let card = one(
        "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Di\r\nKEY;TYPE=PGP:-----BEGIN PGP PUBLIC KEY BLOCK-----\\n\\nmQ\\n-----END PGP PUBLIC KEY BLOCK-----\r\nEND:VCARD\r\n",
    );
    let key = &card.keys[0];
    assert!(
        key.starts_with("data:application/pgp-keys;base64,"),
        "{key}"
    );
    let data = super::super::photo_data(key).unwrap();
    assert!(
        String::from_utf8(data)
            .unwrap()
            .starts_with("-----BEGIN PGP")
    );
    assert_eq!(key_kind(key), KeyKind::OpenPgp);
    // Written unchanged, the line stays as it was.
    assert!(write_vcard(&card).contains("KEY;TYPE=PGP:-----BEGIN"));
}

#[test]
fn social_profiles_are_written_with_caret_escapes() {
    let card = Card {
        name: "Ed".into(),
        social: vec![("My \"Site\"^2".into(), "ed".into())],
        ..Default::default()
    };
    let text = write_vcard(&card);
    assert!(
        text.contains("SOCIALPROFILE;SERVICE-TYPE=My ^'Site^'^^2;VALUE=text:ed"),
        "{text}"
    );
    assert_eq!(one(&text).social, card.social);
    assert_eq!(param_text("a,b\nc", false), "\"a,b^nc\"");
    assert_eq!(param_text("x", true), "\"x\"");
}

#[test]
fn labels_are_normalised() {
    assert_eq!(normalize_types("Work, PREF  cell,work"), "cell,pref,work");
    assert_eq!(normalize_types("a;b <x>"), "");
    assert_eq!(line_types("EMAIL", "EMAIL;TYPE=INTERNET,HOME"), "home");
    assert_eq!(line_types("TEL", "TEL;TYPE=voice;PREF=3"), "pref");
    assert_eq!(type_param("pref,work"), ";TYPE=pref,work");
    assert_eq!(type_param(""), "");
    assert_eq!(
        pref_v4("EMAIL;TYPE=work,pref").as_deref(),
        Some("EMAIL;TYPE=work;PREF=1")
    );
    assert_eq!(
        pref_v4("TEL;TYPE=pref;PREF=2").as_deref(),
        Some("TEL;PREF=2")
    );
    assert_eq!(pref_v4("TEL;TYPE=cell"), None);
}

#[test]
fn positions_genders_and_zones_are_read() {
    assert_eq!(geo_uri("59.33, 18.07").as_deref(), Some("geo:59.33,18.07"));
    assert_eq!(geo_uri("GEO:1,2,3;u=10").as_deref(), Some("geo:1,2,3;u=10"));
    assert_eq!(geo_uri("91,0"), None);
    assert_eq!(geo_uri("here"), None);
    assert_eq!(geo_line("geo:1.5,2,3;u=1").as_deref(), Some("GEO:1.5;2"));
    assert_eq!(geo_line_v4("GEO:1;2").as_deref(), Some("GEO:geo:1,2"));
    assert_eq!(geo_line_v4("GEO:geo:1,2"), None);
    assert_eq!(
        gender_value("O;it's complicated"),
        ("O".into(), "it's complicated".into())
    );
    assert_eq!(gender_value(";agender"), (String::new(), "agender".into()));
    assert_eq!(gender_value("x"), (String::new(), String::new()));
    assert_eq!(gender_line("f", "").as_deref(), Some("GENDER:F"));
    assert_eq!(gender_line("", "a;b").as_deref(), Some("GENDER:;a\\;b"));
    assert_eq!(gender_line("", ""), None);
    assert_eq!(tz_line("-0500"), "TZ:-0500");
    assert_eq!(tz_line("Europe/Oslo"), "TZ;VALUE=text:Europe/Oslo");
    assert!(known_level("EXPERTISE", "Expert"));
    assert!(!known_level("HOBBY", "expert"));
    assert_eq!(language_tag(" de-CH "), Some("de-CH".into()));
    assert_eq!(language_tag("de CH"), None);
}

#[test]
fn keys_are_told_apart() {
    assert_eq!(
        key_kind("data:application/pgp-keys;base64,AA"),
        KeyKind::OpenPgp
    );
    assert_eq!(key_kind("https://example.com/k.asc"), KeyKind::OpenPgp);
    assert_eq!(key_kind("openpgp4fpr:ABCD"), KeyKind::OpenPgp);
    assert_eq!(
        key_kind("data:application/pkix-cert;base64,AA"),
        KeyKind::Smime
    );
    assert_eq!(key_kind("https://example.com/c.cer"), KeyKind::Smime);
    assert_eq!(key_kind("https://example.com/k"), KeyKind::Other);
    assert_eq!(
        data_media_type("data:Text/Plain;charset=x,hi").as_deref(),
        Some("text/plain")
    );
    assert_eq!(
        media_line(Media::Sound, "SOUND", "data:audio/ogg;base64,AA"),
        "SOUND;ENCODING=b;TYPE=OGG:AA"
    );
    assert_eq!(
        media_line(Media::Key, "KEY", "data:a/b\";x;base64,AA"),
        "KEY;ENCODING=b;TYPE=BX:AA"
    );
    assert_eq!(
        media_line_v4("SOUND;ENCODING=b;TYPE=OGG:AA").as_deref(),
        Some("SOUND:data:audio/ogg;base64,AA")
    );
    assert_eq!(media_line_v4("KEY;TYPE=PGP:AA"), None);
}

#[test]
fn a_card_kept_from_before_loses_nothing() {
    // As a card read by an older Picacho is kept: its vCard, and only
    // what was read from it then.
    let read = one(V4);
    let kept = Card {
        uid: read.uid.clone(),
        name: read.name.clone(),
        emails: read.emails.clone(),
        phones: read.phones.clone(),
        addresses: read.addresses.clone(),
        title: read.title.clone(),
        vcard: read.vcard.clone(),
        ..Default::default()
    };
    // Written as it is, every line stays.
    let written = lines(&write_vcard(&kept));
    for line in lines(V4) {
        assert!(written.contains(&line), "{line} kept: {written:#?}");
    }
    // Shown or edited, its properties are read first.
    let mut shown = kept.clone();
    super::super::upgrade(&mut shown);
    assert_eq!(shown.model, MODEL);
    assert_eq!(shown.keys, read.keys);
    assert_eq!(shown.email_types, read.email_types);
    assert_eq!(shown.alt_names, read.alt_names);
    assert_eq!(shown.js_props, read.js_props);
    // One read now isn't read again.
    let mut again = read.clone();
    again.keys.clear();
    super::super::upgrade(&mut again);
    assert!(again.keys.is_empty());
}

#[test]
fn lines_added_to_a_card_with_pids_get_picachos() {
    let mut card = one(V4);
    card.emails.push("ana@new.example".into());
    card.phones.push("+46 8 999".into());
    let written = write_vcard(&card);
    let has = |l: &str| lines(&written).iter().any(|w| w == l);
    // Picacho named as the next source, its PIDs numbered under it.
    let map = format!("CLIENTPIDMAP:2;{PICACHO_CLIENT}");
    assert!(has(&map), "{written}");
    assert!(has("EMAIL;PID=1.2:ana@new.example"), "{written}");
    assert!(has("TEL;PID=2.2:+46 8 999"), "{written}");
    // The others' lines and map stay.
    assert!(has(
        "CLIENTPIDMAP:1;urn:uuid:3df403f4-5924-4bb7-b077-3c711d9eb34b"
    ));
    // Edited again from the card as it was first read (before Picacho's
    // map was there): the map stays, and numbering goes on.
    let mut again = card.clone();
    again.vcard = written.clone();
    again.emails.push("ana@third.example".into());
    let written = write_vcard(&again);
    let has = |l: &str| lines(&written).iter().any(|w| w == l);
    assert!(has(&map), "{written}");
    assert_eq!(written.matches("CLIENTPIDMAP").count(), 2, "{written}");
    assert!(has("EMAIL;PID=3.2:ana@third.example"), "{written}");
    // A card without PIDs gets none.
    let mut plain =
        one("BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Bo\r\nEMAIL:bo@a.example\r\nUID:bo\r\nEND:VCARD\r\n");
    plain.emails.push("bo@b.example".into());
    let written = write_vcard(&plain);
    assert!(
        !written.contains("PID") && written.contains("EMAIL:bo@b.example"),
        "{written}"
    );
}
