use super::*;
use std::prelude::v1::test;

fn plain(body: &str) -> Mail {
    Mail {
        id: "m1".into(),
        from: "ana.silva@acme.com".into(),
        sender: "Ana Silva".into(),
        body: body.into(),
        ..Mail::default()
    }
}

fn html(html: &str) -> Mail {
    Mail {
        html: html.into(),
        body: crate::manage::model::OptText::NONE,
        ..plain("")
    }
}

fn found(body: &str) -> Option<Found> {
    found_in(&plain(body), "Ana Silva", "ana.silva@acme.com")
}

#[test]
fn a_delimited_signature_gives_name_title_organization_phones_and_address() {
    let f = found(
        "Hi Bo,\n\nThe contract is attached.\n\n-- \nAna Silva\nSenior Product Manager\nAcme Corp\n\
         T: +1 (555) 010-0199 | M: +1 555 010 0123\nF: +1 555 010 0100\n\
         123 Main Street, Suite 400\nSpringfield, IL 62701\nUSA\nwww.acme.com\n",
    )
    .expect("found");
    assert_eq!(f.name, "Ana Silva");
    assert_eq!(f.title, "Senior Product Manager");
    assert_eq!(f.org, "Acme Corp");
    assert_eq!(f.phones, ["+1 (555) 010-0199", "+1 555 010 0123"], "no fax");
    assert_eq!(
        f.addresses,
        ["123 Main Street, Suite 400, Springfield, IL 62701, USA"]
    );
}

#[test]
fn a_sign_off_starts_the_signature_and_the_quote_is_never_read() {
    let f = found(
        "Sounds good, see you Monday.\n\nBest regards,\nAna Silva | Head of Sales | Acme\n\
         +44 20 7946 0958\n\nOn Mon, 2 Jun 2025 at 10:00, Bo <bo@example.org> wrote:\n\
         > Bo Berg\n> CTO, Example Ltd\n> +1 555 999 0000\n",
    )
    .expect("found");
    assert_eq!(f.title, "Head of Sales");
    // Named by the sender's domain.
    assert_eq!(f.org, "Acme");
    assert_eq!(f.phones, ["+44 20 7946 0958"]);
    assert!(f.addresses.is_empty());
}

#[test]
fn title_at_organization_and_title_comma_organization_are_split() {
    let f = found("Thanks,\nAna Silva\nStaff Engineer at Initech\n").expect("at");
    assert_eq!(
        (f.title.as_str(), f.org.as_str()),
        ("Staff Engineer", "Initech")
    );
    let f = found("Thanks,\nAna Silva, Director of Research, Globex Corporation\n").expect(",");
    assert_eq!(
        (f.title.as_str(), f.org.as_str()),
        ("Director of Research", "Globex Corporation")
    );
}

#[test]
fn credentials_and_pronouns_are_not_a_title() {
    let f = found("-- \nAna Silva, PhD (she/her)\nUniversity of Somewhere\n").expect("found");
    assert_eq!(f.name, "Ana Silva");
    assert_eq!(f.title, "");
    assert_eq!(f.org, "University of Somewhere");
}

#[test]
fn an_organization_by_its_place_after_the_title() {
    let f =
        found("-- \nAna Silva\nLead Designer\nNorthwind\nMobile: 070-123 45 67\n").expect("found");
    assert_eq!(f.org, "Northwind");
    assert_eq!(f.phones, ["070-123 45 67"]);
}

#[test]
fn an_organization_whose_name_has_a_title_word_is_one_by_its_legal_form() {
    let f = found("-- \nAna Silva\nAcme Marketing Ltd\n").expect("found");
    assert_eq!(f.org, "Acme Marketing Ltd");
    assert_eq!(f.title, "");
}

#[test]
fn european_and_british_addresses() {
    let f = found("-- \nAna Silva\nMusterstraße 12\n10115 Berlin\nDeutschland\n").expect("de");
    assert_eq!(f.addresses, ["Musterstraße 12, 10115 Berlin, Deutschland"]);
    let f = found("-- \nAna Silva\n10 Downing Street\nLondon SW1A 2AA\n").expect("uk");
    assert_eq!(f.addresses, ["10 Downing Street, London SW1A 2AA"]);
    let f = found("-- \nAna Silva\nAddress: 5 Rue de Rivoli, 75001 Paris\n").expect("label");
    assert_eq!(f.addresses, ["5 Rue de Rivoli, 75001 Paris"]);
}

#[test]
fn dates_zip_codes_and_years_are_not_phone_numbers() {
    for body in [
        "-- \nAna Silva\nSince 2014-05-06\n",
        "-- \nAna Silva\n62701-1234\n",
        "-- \nAna Silva\n1999\n",
        "-- \nAna Silva\nOrder 1234567\n",
    ] {
        assert!(found(body).is_none_or(|f| f.phones.is_empty()), "{body}");
    }
}

#[test]
fn links_addresses_and_social_networks_are_left_out() {
    let f = found(
        "-- \nAna Silva\nCTO\nana.silva@acme.com\nhttps://acme.com/team\nLinkedIn: ana-silva\n\
         acme.io\n",
    )
    .expect("found");
    assert_eq!(f.title, "CTO");
    assert!(f.org.is_empty() && f.phones.is_empty() && f.addresses.is_empty());
}

#[test]
fn a_disclaimer_ends_the_signature() {
    let f = found(
        "-- \nAna Silva\nCFO\nCONFIDENTIALITY NOTICE: This e-mail is for the recipient only.\n\
         +1 555 010 0199\n",
    )
    .expect("found");
    assert!(f.phones.is_empty(), "{f:?}");
}

#[test]
fn a_guess_needs_the_sender_or_a_number_with_a_title() {
    // Short lines ending a message, naming no one: not a signature.
    assert!(found("Can we meet at\nthe Acme Corp office\non Tuesday?\n").is_none());
    // Naming the sender: one.
    let f = found("Let me know what you think.\nAna Silva\nVP Engineering\n").expect("named");
    assert_eq!(f.title, "VP Engineering");
    // A number with a title, without the name.
    let f = found_in(
        &plain("Ana\nCEO, Acme Inc.\n+1 555 010 0199\n"),
        "",
        "a@acme.com",
    )
    .expect("shaped");
    assert_eq!(f.phones, ["+1 555 010 0199"]);
}

#[test]
fn a_name_alone_offers_nothing() {
    assert!(found("Thanks!\nAna\n").is_none());
    assert!(found("-- \nAna Silva\n").is_none());
}

#[test]
fn without_a_name_in_the_header_the_first_line_names_them() {
    let f = found_in(
        &plain("-- \nAna Silva\nAccountant\n"),
        "",
        "asilva@example.org",
    )
    .expect("found");
    assert_eq!(f.name, "Ana Silva");
    // The address's local part names them too.
    let f = found_in(
        &plain("-- \nAna Silva\nAccountant\n"),
        "",
        "ana.silva@x.org",
    )
    .expect("x");
    assert_eq!(f.name, "Ana Silva");
}

#[test]
fn marked_html_signatures_are_read_and_quotes_are_not() {
    let m = html(
        r#"<div>See you there.</div>
        <div class="gmail_signature" data-smartmail="gmail_signature"><div>Ana Silva</div>
        <div>Account Executive&nbsp;|&nbsp;Acme&nbsp;Inc.</div><div>Tel: +1 555 010 0199</div></div>
        <div class="gmail_quote"><div>Bo Berg</div><div>CTO</div><div>+1 555 999 0000</div></div>"#,
    );
    let f = found_in(&m, "Ana Silva", "ana.silva@acme.com").expect("found");
    assert_eq!(f.title, "Account Executive");
    assert_eq!(f.org, "Acme Inc.");
    assert_eq!(f.phones, ["+1 555 010 0199"]);
}

#[test]
fn unmarked_html_falls_back_to_the_text() {
    let m = html("<p>Thanks.</p><p>-- <br>Ana Silva<br>Chief of Staff<br>+1 555 010 0199</p>");
    let f = found_in(&m, "Ana Silva", "ana.silva@acme.com").expect("found");
    assert_eq!(f.title, "Chief of Staff");
}

#[test]
fn hidden_and_reordering_characters_are_removed() {
    let f = found("-- \nAna Silva\nC\u{200b}T\u{202e}O\n+1 555\u{2060} 010 0199\n").expect("found");
    assert_eq!(f.title, "CTO");
    assert_eq!(f.phones, ["+1 555 010 0199"]);
}

#[test]
fn hostile_input_stays_bounded() {
    // Very long lines are prose, and many lines are cut.
    let long = format!("-- \nAna Silva\n{}\n", "Director ".repeat(10_000));
    assert!(found(&long).is_none());
    let mut many = String::from("-- \nAna Silva\nCEO\n");
    for i in 0..10_000 {
        many.push_str(&format!("+1 555 010 {:04}\n", i % 10_000));
    }
    let f = found(&many).expect("found");
    assert_eq!(f.phones.len(), MAX_PHONES);
    // Huge input returns quickly (linear matching, bounded reading).
    let huge = "9 ".repeat(2_000_000);
    let started = web_time::Instant::now();
    let _ = found(&huge);
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
}

fn card() -> Card {
    Card {
        uid: "u1".into(),
        name: "Ana Silva".into(),
        emails: vec!["ana.silva@acme.com".into()],
        phones: vec!["(555) 010-0199".into()],
        title: "Product Manager".into(),
        org: "ACME corp".into(),
        ..Card::default()
    }
}

fn found_all() -> Found {
    Found {
        name: "Ana Silva".into(),
        title: "Senior Product Manager".into(),
        org: "Acme Corp".into(),
        phones: vec!["+1 555 010 0199".into(), "+1 555 010 0123".into()],
        addresses: vec!["1 Main St, Springfield, IL 62701".into()],
    }
}

#[test]
fn an_update_offers_only_what_the_card_lacks() {
    let s = Suggestion::new(&found_all(), Some(&card()), "Ana", "ana.silva@acme.com")
        .expect("something new");
    assert!(s.updates());
    assert_eq!(s.uid.as_deref(), Some("u1"));
    assert_eq!(s.name, None, "the card has a name");
    assert_eq!(s.title.as_deref(), Some("Senior Product Manager"));
    assert_eq!(s.org, None, "the same, as written otherwise");
    assert_eq!(
        s.phones,
        ["+1 555 010 0123"],
        "the same number written otherwise"
    );
    assert_eq!(s.addresses.len(), 1);
    let updated = s.apply(card());
    assert_eq!(updated.title, "Senior Product Manager");
    assert_eq!(updated.org, "ACME corp");
    assert_eq!(updated.phones, ["(555) 010-0199", "+1 555 010 0123"]);
    assert_eq!(updated.emails, ["ana.silva@acme.com"]);
}

#[test]
fn nothing_new_offers_nothing() {
    let mut c = card();
    c.title = "Senior Product Manager".into();
    c.phones.push("+1 555 010 0123".into());
    c.addresses.push("1 Main St., Springfield IL 62701".into());
    assert_eq!(
        Suggestion::new(&found_all(), Some(&c), "Ana", "ana.silva@acme.com"),
        None
    );
}

#[test]
fn a_new_card_has_their_name_and_address() {
    let s = Suggestion::new(&found_all(), None, "", "ana.silva@acme.com").expect("new");
    assert!(!s.updates());
    let new = s.apply(Card::default());
    assert_eq!(new.name, "Ana Silva");
    assert_eq!(new.emails, ["ana.silva@acme.com"]);
    assert_eq!(new.org, "Acme Corp");
    assert_eq!(new.phones.len(), 2);
    // Without a name in the signature, the header's.
    let f = Found {
        name: String::new(),
        ..found_all()
    };
    let s = Suggestion::new(&f, None, "Ana S.", "ana.silva@acme.com").expect("new");
    assert_eq!(s.name.as_deref(), Some("Ana S."));
}

#[test]
fn applying_compares_again_with_the_card_as_it_is_now() {
    let s = Suggestion::new(&found_all(), Some(&card()), "Ana", "ana.silva@acme.com").unwrap();
    let mut now = card();
    now.phones.push("+15550100123".into());
    let updated = s.apply(now);
    assert_eq!(updated.phones, ["(555) 010-0199", "+15550100123"]);
}

fn backend() -> Backend {
    let path = crate::sys::temp_dir().join(format!("picacho-signature-{}", uuid::Uuid::new_v4()));
    let store = crate::manage::store::Store::open_with_keys(
        &path,
        std::sync::Arc::new(crate::manage::vault::MemoryKeys::default()),
    )
    .unwrap();
    Backend::new(std::sync::Arc::new(store))
}

#[test]
fn applying_adds_a_card_then_updates_it_without_duplicating() {
    let b = backend();
    let s = Suggestion::new(&found_all(), None, "", "ana.silva@acme.com").unwrap();
    let saved = b.apply_signature(&s).unwrap();
    assert_eq!(b.contacts().len(), 1);
    assert_eq!(saved.title, "Senior Product Manager");
    // The same suggestion again (a second click): their card is updated.
    b.apply_signature(&s).unwrap();
    assert_eq!(b.contacts().len(), 1);
    // A newer title updates it.
    let f = Found {
        title: "Director of Product".into(),
        ..found_all()
    };
    let card = b.contacts().remove(0);
    let s = Suggestion::new(&f, Some(&card), "", "ana.silva@acme.com").unwrap();
    assert_eq!(s.phones, Vec::<String>::new());
    b.apply_signature(&s).unwrap();
    let cards = b.contacts();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].title, "Director of Product");
    assert_eq!(cards[0].uid, card.uid);
}

#[test]
fn the_panel_reads_their_newest_signature_and_passes_over_ciphertext() {
    let b = backend();
    let mail = |id: &str, date: i64, body: &str| Mail {
        id: id.into(),
        account: "a".into(),
        from: "ana.silva@acme.com".into(),
        sender: "Ana Silva".into(),
        date,
        body: body.into(),
        ..Mail::default()
    };
    let old = mail("old", 1, "-- \nAna Silva\nProduct Manager\n");
    let new = mail("new", 3, "-- \nAna Silva\nSenior Product Manager\n");
    let armored = mail(
        "pgp",
        4,
        "-----BEGIN PGP MESSAGE-----\n\n-- \nAna Silva\nIntern\n-----END PGP MESSAGE-----",
    );
    let quick = mail("quick", 5, "OK!");
    b.store
        .save_messages(&[old.clone(), new.clone(), armored.clone(), quick.clone()])
        .unwrap();
    let listed: Vec<Mail> = [&quick, &armored, &new, &old]
        .iter()
        .map(|m| Mail {
            body: crate::manage::model::OptText::NONE,
            ..(*m).clone()
        })
        .collect();
    let s = suggestion_for(
        &b,
        "old",
        None,
        ("Ana Silva", "ana.silva@acme.com"),
        None,
        &listed,
        || false,
    )
    .expect("from the newest signature");
    assert_eq!(s.title.as_deref(), Some("Senior Product Manager"));
    // Overtaken: nothing.
    let none = suggestion_for(
        &b,
        "old",
        None,
        ("Ana Silva", "ana.silva@acme.com"),
        None,
        &listed,
        || true,
    );
    assert_eq!(none, None);
    // Mail you sent them says nothing of them.
    let sent = Mail {
        id: "sent".into(),
        from: "me@example.org".into(),
        ..new.clone()
    };
    b.store.save_messages(&[sent]).unwrap();
    assert_eq!(
        suggestion_for(
            &b,
            "sent",
            None,
            ("", "ana.silva@acme.com"),
            None,
            &[],
            || false
        ),
        None
    );
}

/// `found_in` for a plain message from `name` at `address`.
fn found_from(body: &str, name: &str, address: &str) -> Option<Found> {
    let m = Mail {
        from: address.into(),
        sender: name.into(),
        ..plain(body)
    };
    found_in(&m, name, address)
}

#[test]
fn japanese_signatures_with_full_width_forms() {
    let f = found_from(
        "よろしくお願いいたします。\n\n山田太郎\n株式会社アクメ 営業部長\n〒100-0005 東京都千代田区丸の内1-1-1\nＴＥＬ：０３－１２３４－５６７８\nＦＡＸ：０３－１２３４－５６７９\n",
        "山田 太郎",
        "yamada@acme.co.jp",
    )
    .expect("found");
    assert_eq!(f.name, "山田太郎");
    assert_eq!(f.title, "営業部長");
    assert_eq!(f.org, "株式会社アクメ");
    assert_eq!(f.phones, ["03-1234-5678"], "no fax");
    assert_eq!(f.addresses, ["〒100-0005 東京都千代田区丸の内1-1-1"]);
}

#[test]
fn chinese_signatures() {
    let f = found_from(
        "此致\n王小明\n市场总监 | 北京阿克米科技有限公司\n地址：北京市朝阳区建国路88号\n手机：+86 138 0013 8000\n",
        "王小明",
        "wang@acme.cn",
    )
    .expect("found");
    assert_eq!(f.title, "市场总监");
    assert_eq!(f.org, "北京阿克米科技有限公司");
    assert_eq!(f.phones, ["+86 138 0013 8000"]);
    assert_eq!(f.addresses, ["北京市朝阳区建国路88号"]);
}

#[test]
fn russian_signatures() {
    let f = found_from(
        "С уважением,\nИван Петров\nГенеральный директор\nООО «Ромашка»\nТел.: +7 495 123-45-67\nФакс: +7 495 123-45-68\n125009, Москва, ул. Тверская, д. 7\nРоссия\n",
        "Иван Петров",
        "ivan@romashka.ru",
    )
    .expect("found");
    assert_eq!(f.name, "Иван Петров");
    assert_eq!(f.title, "Генеральный директор");
    assert_eq!(f.org, "ООО «Ромашка»");
    assert_eq!(f.phones, ["+7 495 123-45-67"], "no fax");
    assert_eq!(f.addresses, ["125009, Москва, ул. Тверская, д. 7, Россия"]);
}

#[test]
fn arabic_and_hebrew_signatures() {
    let f = found_from(
        "مع خالص التحية،\nأحمد علي\nمدير المبيعات\nشركة أكمي\nهاتف: +971 4 123 4567\n",
        "أحمد علي",
        "ahmed@acme.ae",
    )
    .expect("arabic");
    assert_eq!(f.name, "أحمد علي");
    assert_eq!(f.title, "مدير المبيعات");
    assert_eq!(f.org, "شركة أكمي");
    assert_eq!(f.phones, ["+971 4 123 4567"]);
    let f = found_from(
        "בברכה,\nדנה כהן\nמנהלת מוצר\nאקמי בע\"מ\nנייד: 054-123-4567\nרחוב הרצל 10, תל אביב\n",
        "דנה כהן",
        "dana@acme.co.il",
    )
    .expect("hebrew");
    assert_eq!(f.title, "מנהלת מוצר");
    assert_eq!(f.org, "אקמי בע\"מ");
    assert_eq!(f.phones, ["054-123-4567"]);
    assert_eq!(f.addresses, ["רחוב הרצל 10, תל אביב"]);
}

#[test]
fn spanish_portuguese_and_german_signatures() {
    let f = found_from(
        "Un saludo,\nLucía Gómez\nDirectora de Marketing\nAcme S.L.\nMóvil: +34 612 345 678\nCalle Mayor 5, 28013 Madrid\nEspaña\n",
        "Lucía Gómez",
        "lucia@acme.es",
    )
    .expect("es");
    assert_eq!(f.title, "Directora de Marketing");
    assert_eq!(f.org, "Acme S.L.");
    assert_eq!(f.addresses, ["Calle Mayor 5, 28013 Madrid, España"]);
    let f = found_from(
        "Atenciosamente,\nJoão Souza\nGerente de Projetos\nAcme Ltda\nCelular: +55 11 91234-5678\nAv. Paulista 1000\n01310-100 São Paulo\n",
        "João Souza",
        "joao@acme.com.br",
    )
    .expect("pt");
    assert_eq!(f.org, "Acme Ltda");
    assert_eq!(f.phones, ["+55 11 91234-5678"]);
    assert_eq!(f.addresses, ["Av. Paulista 1000, 01310-100 São Paulo"]);
    let f = found_from(
        "Mit freundlichen Grüßen\nAnna Müller\nReferentin Einkauf\nAcme GmbH\nTelefon: +49 30 1234567\n",
        "Anna Müller",
        "anna@acme.de",
    )
    .expect("de");
    assert_eq!(f.title, "Referentin Einkauf");
}

#[test]
fn disclaimers_in_other_languages_end_the_signature() {
    let f = found_from(
        "-- \nAnna Müller\nCFO\nDiese E-Mail enthält vertrauliche Informationen.\n+49 30 1234567\n",
        "Anna Müller",
        "anna@acme.de",
    )
    .expect("found");
    assert!(f.phones.is_empty(), "{f:?}");
}

#[test]
fn the_open_message_is_read_as_the_reader_holds_it() {
    let b = backend();
    // Saved without its text (kept encrypted, or not downloaded for
    // offline reading), but shown with it.
    let saved = Mail {
        id: "open".into(),
        account: "a".into(),
        from: "ana.silva@acme.com".into(),
        sender: "Ana Silva".into(),
        date: 9,
        ..Mail::default()
    };
    b.store.save_messages(std::slice::from_ref(&saved)).unwrap();
    let shown = Mail {
        body: "-- \nAna Silva\nChief Scientist\n".into(),
        ..saved.clone()
    };
    let who = ("Ana Silva", "ana.silva@acme.com");
    assert_eq!(
        suggestion_for(&b, "open", None, who, None, &[], || false),
        None,
        "nothing saved to read"
    );
    let s = suggestion_for(&b, "open", Some(shown.clone()), who, None, &[], || false)
        .expect("read as shown");
    assert_eq!(s.title.as_deref(), Some("Chief Scientist"));
    // Another message shown isn't taken for the one open.
    assert_eq!(
        suggestion_for(&b, "other", Some(shown), who, None, &[], || false),
        None
    );
}
