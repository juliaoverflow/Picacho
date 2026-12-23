use super::*;
use crate::manage::model::Mail;
use crate::manage::store::Store;

fn received(list: &[(&str, &str)], times: usize) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for _ in 0..times {
        out.extend(list.iter().map(|(f, n)| (f.to_string(), n.to_string())));
    }
    out
}

/// Ana is a contact, the boss a VIP, Bo is written to often, PayPal
/// writes often; the person is me@home.example.
fn familiar() -> Familiar {
    let mut sources = Sources {
        own: ["me@home.example".to_owned()].into(),
        vips: vec!["boss@acme-corp.com".into(), "@bigbank.com".into()],
        contacts: vec![
            ("Ana Lima".into(), "ana.lima@gmail.com".into()),
            ("cy@example.org".into(), "cy@example.org".into()),
        ],
        received: received(
            &[
                ("service@paypal.com", "PayPal"),
                ("Dana Boss <boss@acme-corp.com>", ""),
                ("deals@shop.example", "Support"),
                ("help@other.example", "Support"),
                ("hello@third.example", "Support"),
            ],
            FREQUENT_RECEIVED as usize,
        ),
        sent: vec![
            ("\"Bo Berg\" <bo@linkedin.com>".into(), String::new()),
            (
                "Bo Berg <bo@linkedin.com>, Me <me@home.example>".into(),
                "Eve <eve@once.example>".into(),
            ),
        ],
    };
    // Heard from once: not familiar yet.
    sources
        .received
        .push(("Newcomer <new@fresh.example>".into(), String::new()));
    Familiar::build(sources)
}

#[test]
fn familiar_senders_are_not_questioned() {
    let f = familiar();
    for (name, from) in [
        ("Ana Lima", "ana.lima@gmail.com"),
        ("PayPal", "service@paypal.com"),
        ("Dana Boss", "boss@acme-corp.com"),
        ("Bo Berg", "BO@linkedin.com"),
        ("Eve", "eve@once.example"),
        ("Me", "me@home.example"),
        ("Someone", "Someone <someone@nowhere.example>"),
    ] {
        assert_eq!(f.check(name, from), None, "{name} <{from}>");
    }
    assert!(f.knows("eve@once.example"), "written to once");
    assert!(!f.knows("new@fresh.example"), "heard from once");
}

#[test]
fn a_known_name_from_another_address_is_flagged() {
    let f = familiar();
    // A contact's name at a free provider.
    assert_eq!(
        f.check("Ana Lima", "ana.lima.office@gmail.com"),
        Some(Impersonation::Name {
            name: "Ana Lima".into(),
            usual: "ana.lima@gmail.com".into(),
            address: "ana.lima.office@gmail.com".into(),
        })
    );
    // Written another way: case, word order, accents, look-alike letters.
    for name in [
        "lima, ana",
        "ANA LIMA",
        "Ána Lîma",
        "Аna Lima",
        "Ana\u{200B} Lima",
    ] {
        assert!(
            matches!(
                f.check(name, "x@evil.example"),
                Some(Impersonation::Name { .. })
            ),
            "{name}"
        );
    }
    // A VIP's name, from the From's own display name.
    assert!(matches!(
        f.check("", "Dana Boss <dana.boss@evil.example>"),
        Some(Impersonation::Name { usual, .. }) if usual == "boss@acme-corp.com"
    ));
    // A frequent correspondent's, and a frequent sender's.
    assert!(f.check("Bo Berg", "bo.berg@mail.example").is_some());
    assert!(
        f.check("PayPal", "security@paypal-alerts.example")
            .is_some()
    );
    // A familiar address as the name.
    assert!(matches!(
        f.check("boss@acme-corp.com", "\"boss@acme-corp.com\" <x@evil.example>"),
        Some(Impersonation::Name { usual, .. }) if usual == "boss@acme-corp.com"
    ));
}

#[test]
fn names_that_arent_one_persons_are_not_compared() {
    let f = familiar();
    // Someone new at the same organisation.
    assert_eq!(f.check("PayPal", "receipts@paypal.com"), None);
    // A name three organisations use, and a role.
    assert_eq!(f.check("Support", "support@evil.example"), None);
    // Too short to be anyone's in particular.
    assert_eq!(name_key("Bo"), None);
    assert_eq!(name_key("Info"), None);
    assert_eq!(name_key("王伟").as_deref(), Some("王伟"));
    // A list speaking for someone.
    assert_eq!(f.check("Ana Lima via Team", "team@lists.example"), None);
    // Written to once is familiar, but doesn't protect the name.
    assert_eq!(f.check("Eve", "eve@other.example"), None);
    // A contact without a name protects none.
    assert_eq!(f.check("cy@example.org", "cy@example.org"), None);
}

#[test]
fn look_alike_domains_are_flagged() {
    let f = familiar();
    let how = |from: &str| match f.check("", from) {
        Some(Impersonation::Domain { how, .. }) => Some(how),
        _ => None,
    };
    assert_eq!(how("service@paypa1.com"), Some(Likeness::Letters));
    assert_eq!(how("service@xn--pypal-4ve.com"), Some(Likeness::Letters));
    assert_eq!(how("service@paypai.com"), Some(Likeness::Spelling));
    assert_eq!(how("service@paypal.co"), Some(Likeness::Spelling));
    assert_eq!(how("service@pyapal.com"), Some(Likeness::Spelling));
    assert_eq!(how("bo@linkedln.com"), Some(Likeness::Spelling));
    assert_eq!(how("bo@1inkedin.com"), Some(Likeness::Letters));
    assert_eq!(how("bo@linkedin-jobs.com"), Some(Likeness::Extended));
    // A VIP domain, and a subdomain under the look-alike.
    assert_eq!(how("x@blgbank.com"), Some(Likeness::Spelling));
    assert_eq!(how("x@login.blgbank.com"), Some(Likeness::Spelling));
    // Shown as they read.
    assert_eq!(
        f.check("PayPal Billing", "service@xn--pypal-4ve.com"),
        Some(Impersonation::Domain {
            domain: "p\u{0430}ypal.com".into(),
            like: "paypal.com".into(),
            how: Likeness::Letters,
        })
    );
    // Not look-alikes: unrelated, the domain itself, a shared provider, a
    // short name a letter apart.
    assert_eq!(how("x@unrelated.example"), None);
    assert_eq!(how("new@paypal.com"), None);
    assert_eq!(how("someone@mail.com"), None);
    assert_eq!(f.check("", "x@gmail.com"), None);
}

#[test]
fn short_domains_need_an_exact_twin() {
    let sources = Sources {
        received: received(&[("a@acme.com", "Acme")], FREQUENT_RECEIVED as usize),
        ..Sources::default()
    };
    let f = Familiar::build(sources);
    assert_eq!(f.check("", "b@acne.com"), None);
    assert!(matches!(
        f.check("", "b@acrne.com"),
        Some(Impersonation::Domain {
            how: Likeness::Letters,
            ..
        })
    ));
}

#[test]
fn distances_stop_past_their_limit() {
    assert_eq!(distance("paypal", "paypal", 2), 0);
    assert_eq!(distance("paypal", "paypai", 2), 1);
    assert_eq!(distance("paypal", "pyapal", 2), 1);
    assert_eq!(distance("paypal", "pal", 2), 3);
    assert_eq!(distance("", "ab", 2), 2);
    assert_eq!(distance("kitten", "sitting", 5), 3);
    assert_eq!(distance("kitten", "sitting", 1), 2);
    assert_eq!(distance(&"a".repeat(300), &"b".repeat(300), 2), 3);
}

#[test]
fn skeletons_read_look_alike_letters_as_latin() {
    assert_eq!(skeleton("аррӏе.com"), "apple.com");
    assert_eq!(skeleton("Arnazon.COM"), "amazon.com");
    assert_eq!(skeleton("g00gle.com"), "google.com");
    assert_eq!(skeleton("vvikipedia.org"), "wikipedia.org");
    assert_eq!(skeleton("café.fr"), "cafe.fr");
}

#[test]
fn what_is_read_is_bounded() {
    // Recipients a message are counted up to a limit.
    let many: Vec<String> = (0..200).map(|i| format!("p{i}@list.example")).collect();
    let sources = Sources {
        sent: vec![(many.join(", "), String::new())],
        ..Sources::default()
    };
    let f = Familiar::build(sources);
    assert!(f.knows("p0@list.example"));
    assert!(!f.knows(&format!("p{MAX_LISTED_PER_MESSAGE}@list.example")));
    // A long name, and nonsense, check without trouble.
    assert_eq!(f.check(&"x".repeat(100_000), "y@z.example"), None);
    assert_eq!(f.check("Name", "<<<>>>"), None);
    assert_eq!(f.check("Name", "no address"), None);
    assert_eq!(
        f.check("Name", &format!("a@{}.com", "b".repeat(1000))),
        None
    );
}

/// Who the person corresponds with is read from their latest mail along
/// the `mailbox` index, outside Spam and Trash.
#[test]
fn familiar_people_are_read_from_recent_mail() -> anyhow::Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-familiar-{}", uuid::Uuid::new_v4()));
    let store = Store::open(&dir)?;
    let mail = |id: usize, folder: Folder, from: &str, to: &str| Mail {
        id: format!("m{id}"),
        account: "a".into(),
        folder,
        from: from.into(),
        sender: from.split(" <").next().unwrap_or_default().into(),
        to: to.into(),
        date: 1_000 + id as i64,
        ..Default::default()
    };
    let mut messages = Vec::new();
    for i in 0..3 {
        messages.push(mail(i, Folder::Inbox, "Ana Lima <ana@acme.example>", ""));
        messages.push(mail(10 + i, Folder::Junk, "Spam <spam@junk.example>", ""));
    }
    messages.push(mail(
        20,
        Folder::Sent,
        "me@home.example",
        "Bo <bo@work.example>",
    ));
    store.save_messages(&messages)?;
    assert_eq!(store.recent_senders("a", Folder::Inbox, 2)?.len(), 2);
    assert_eq!(
        store.recent_recipients("a", 10)?,
        vec![("Bo <bo@work.example>".to_owned(), String::new())]
    );
    let mut sources = Sources::default();
    for folder in HEARD_IN {
        sources
            .received
            .extend(store.recent_senders("a", folder, RECENT_PER_FOLDER)?);
    }
    sources.sent = store.recent_recipients("a", RECENT_PER_FOLDER)?;
    let f = Familiar::build(sources);
    assert!(f.knows("ana@acme.example"));
    assert!(f.knows("bo@work.example"));
    assert!(!f.knows("spam@junk.example"));
    assert!(f.check("Ana Lima", "ana@evil.example").is_some());
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
    Ok(())
}

/// Files' names, for telling one attachment from another.
#[test]
fn file_names_that_look_the_same_are_told_to() {
    let name = file_name("Contract 1.pdf");
    for same in [
        "contract 1.PDF",
        "Contract\u{200b} 1.pdf",
        "Contract\u{a0}1.pdf",
        "\u{ff23}ontract 1.pdf",
        "Contract 1.pdf\u{e0020}",
        "Contract\u{fe0f} 1.pdf",
    ] {
        assert!(file_name(same) == name, "{same:?}");
    }
    for alike in ["Contr\u{430}ct 1.pdf", "Contract l.pdf"] {
        let other = file_name(alike);
        assert!(other.look == name.look && other.text != name.text);
    }
    assert!(file_name("Contract 2.pdf").look != name.look);
    // An accent written one way and the other.
    assert!(file_name("caf\u{e9}.pdf") == file_name("cafe\u{301}.pdf"));
}
