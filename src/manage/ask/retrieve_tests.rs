use super::*;
use crate::manage::ask::Budget;
use crate::manage::model::Provider;

struct Fixture {
    b: Backend,
    dir: std::path::PathBuf,
    account: Account,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}

fn fixture() -> Fixture {
    let dir = crate::sys::temp_dir().join(format!("picacho-ask-{}", uuid::Uuid::new_v4()));
    let store =
        Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default())).unwrap();
    let b = Backend::new(Arc::new(store));
    let mut account = Account::new(Provider::Imap);
    account.email = "me@example.com".into();
    b.store.save_account(&account).unwrap();
    Fixture { b, dir, account }
}

const DAY: i64 = 86_400;

fn mail(a: &Account, n: u32, folder: Folder, age_days: i64, subject: &str, body: &str) -> Mail {
    Mail {
        id: format!("{}:{}:1:{n}", a.id, folder.key()),
        account: a.id.as_str().into(),
        folder,
        remote_folder: folder.key().into(),
        uid: n,
        from: "Ana Ruiz <ana@roofs.example>".into(),
        sender: "Ana Ruiz".into(),
        subject: subject.into(),
        body: body.into(),
        date: chrono::Utc::now().timestamp() - age_days * DAY,
        message_id: format!("<{n}@roofs.example>"),
        ..Default::default()
    }
}

fn found_titles(pool: &Pool) -> Vec<String> {
    let mut seen = Vec::new();
    for p in &pool.passages {
        if p.score >= MIN_SCORE && !seen.contains(&p.title) {
            seen.push(p.title.clone());
        }
    }
    seen
}

#[test]
fn question_words_are_not_what_is_asked_about() {
    assert_eq!(
        keywords("When does my car insurance renew?"),
        vec!["car", "insurance", "renew"]
    );
    assert_eq!(
        keywords("Compare the three contractor quotes"),
        vec!["compare", "three", "contractor", "quot"]
    );
    assert_eq!(keywords("renewed renewing renews"), vec!["renew"]);
    assert_eq!(keywords("glasses bus"), vec!["glass", "bus"]);
}

#[test]
fn passages_hold_their_words() {
    assert_eq!(
        share_of_words("Your Insurance renewal", &keywords("insurance renew")),
        1.
    );
    assert_eq!(share_of_words("insurer", &keywords("insurance")), 0.);
    assert_eq!(
        share_of_words("先月の請求書です", &["請求書".to_owned()]),
        1.
    );
    assert_eq!(share_of_words("anything", &[]), 0.);
}

#[test]
fn long_text_is_cut_into_passages() {
    let line = "word ".repeat(PASSAGE_WORDS * 2 + 10);
    let text = format!("Short opening.\n\n{line}\nClosing line.");
    let parts = passages(&text);
    assert!(parts.len() >= 3, "{}", parts.len());
    for p in &parts {
        assert!(p.split_whitespace().count() <= PASSAGE_WORDS);
    }
    assert_eq!(parts[0], "Short opening.");
    assert!(passages("").is_empty());
}

#[test]
fn mail_is_found_by_its_words_outside_spam_and_trash() {
    let f = fixture();
    let a = &f.account;
    f.b.store
        .save_messages(&[
            mail(
                a,
                1,
                Folder::Inbox,
                20,
                "Roof repair quote",
                "Our quote for the roof repair is €4,200, valid 30 days.",
            ),
            mail(
                a,
                2,
                Folder::Inbox,
                15,
                "Plumbing quote",
                "The quote for the bathroom plumbing is €3,900.",
            ),
            mail(
                a,
                3,
                Folder::Junk,
                10,
                "Cheap quote!!!",
                "Best quote ever, click now.",
            ),
            mail(a, 4, Folder::Trash, 10, "Old quote", "A quote you deleted."),
            mail(a, 5, Folder::Inbox, 5, "Lunch", "Pizza on Friday?"),
        ])
        .unwrap();
    let pool = gather_with(
        &f.b,
        "contractor quotes",
        None,
        &Within::everything(),
        None,
        &AtomicBool::new(false),
    )
    .unwrap();
    let titles = found_titles(&pool);
    assert!(
        titles.contains(&"Roof repair quote".to_owned()),
        "{titles:?}"
    );
    assert!(titles.contains(&"Plumbing quote".to_owned()), "{titles:?}");
    assert!(
        !titles
            .iter()
            .any(|t| t.contains("Cheap") || t.contains("Old") || t == "Lunch")
    );
}

#[test]
fn the_time_named_narrows_what_is_found() {
    let f = fixture();
    let a = &f.account;
    f.b.store
        .save_messages(&[
            mail(
                a,
                1,
                Folder::Inbox,
                400,
                "Insurance renewal 2025",
                "Your car insurance renews on 1 May 2025.",
            ),
            mail(
                a,
                2,
                Folder::Inbox,
                10,
                "Insurance renewal 2026",
                "Your car insurance renews on 1 May 2026.",
            ),
        ])
        .unwrap();
    let now = chrono::Utc::now().timestamp();
    let period = Period {
        start: now - 60 * DAY,
        end: now,
    };
    let pool = gather_with(
        &f.b,
        "car insurance renew",
        Some(period),
        &Within::everything(),
        None,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(found_titles(&pool), vec!["Insurance renewal 2026"]);
}

#[test]
fn a_message_kept_twice_is_read_once() {
    let f = fixture();
    let a = &f.account;
    let inbox = mail(
        a,
        1,
        Folder::Inbox,
        3,
        "Invoice",
        "Invoice for the gutters.",
    );
    let mut archived = mail(
        a,
        2,
        Folder::Archive,
        3,
        "Invoice",
        "Invoice for the gutters.",
    );
    archived.message_id = inbox.message_id.clone();
    f.b.store.save_messages(&[inbox, archived]).unwrap();
    let pool = gather_with(
        &f.b,
        "gutters invoice",
        None,
        &Within::everything(),
        None,
        &AtomicBool::new(false),
    )
    .unwrap();
    let ids: HashSet<String> = pool.passages.iter().map(|p| p.target.key()).collect();
    assert_eq!(ids.len(), 1);
}

#[test]
fn sign_in_codes_and_secrets_are_hidden_from_the_model() {
    let f = fixture();
    let a = &f.account;
    f.b.store
        .save_messages(&[mail(
            a,
            1,
            Folder::Inbox,
            1,
            "Your verification code",
            "Your verification code for the insurance portal is 482913. password: hunter2hunter2",
        )])
        .unwrap();
    let pool = gather_with(
        &f.b,
        "insurance portal",
        None,
        &Within::everything(),
        None,
        &AtomicBool::new(false),
    )
    .unwrap();
    let text: String = pool.passages.iter().map(|p| p.text.clone()).collect();
    assert!(!text.is_empty());
    assert!(!text.contains("482913"), "{text}");
    assert!(!text.contains("hunter2hunter2"), "{text}");
}

#[test]
fn notes_holding_the_words_are_found() {
    let f = fixture();
    f.b.add_user_note(&crate::manage::backend::journal::NoteDraft {
        title: "Car".into(),
        body: "Insurance policy number AB-12, renews every May.".into(),
        ..Default::default()
    })
    .unwrap();
    let pool = gather_with(
        &f.b,
        "car insurance",
        None,
        &Within::everything(),
        None,
        &AtomicBool::new(false),
    )
    .unwrap();
    let note = pool
        .passages
        .iter()
        .find(|p| p.kind == SourceKind::Note)
        .expect("the note");
    assert_eq!(note.title, "Car");
    assert!(matches!(note.target, Target::Note { .. }));
}

/// Words about insurance point one way, any other word elsewhere.
fn fake_embed(text: &str, _query: bool) -> Result<Vec<f32>> {
    let mut v = vec![0.05f32; 8];
    for w in text.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
        match w {
            "insurance" | "policy" | "premium" | "renewal" | "coverage" => v[0] += 1.,
            "" => {}
            _ => v[1 + w.len() % 7] += 0.3,
        }
    }
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    Ok(v.into_iter().map(|x| x / norm).collect())
}

#[test]
fn mail_is_found_by_meaning_where_its_words_differ() {
    let f = fixture();
    let a = &f.account;
    let policy = mail(
        a,
        1,
        Folder::Inbox,
        30,
        "Your premium for next year",
        "The new premium and coverage start on 1 May.",
    );
    let other = mail(a, 2, Folder::Inbox, 30, "Lunch", "Pizza on Friday?");
    f.b.store
        .save_messages(&[policy.clone(), other.clone()])
        .unwrap();
    let vectors: Vec<(String, Vec<u8>)> = [&policy, &other]
        .iter()
        .map(|m| {
            let v = fake_embed(
                &format!("{}: {}", m.subject, m.body.as_deref().unwrap_or_default()),
                false,
            )
            .unwrap();
            (m.id.clone(), semantic::encode(&v))
        })
        .collect();
    f.b.store.save_vectors(semantic::MODEL, &vectors).unwrap();
    let pool = gather_with(
        &f.b,
        "when does my insurance renew",
        None,
        &Within::everything(),
        Some(&fake_embed),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(
        found_titles(&pool).first().map(String::as_str),
        Some("Your premium for next year")
    );
}

fn passage(title: &str, date: i64, score: f32, sensitive: bool, text: &str) -> Passage {
    Passage {
        kind: SourceKind::Message,
        target: Target::Message {
            account: "a".into(),
            id: title.into(),
            mailbox: Mailbox::Standard(Folder::Inbox),
        },
        title: title.into(),
        who: "Ana".into(),
        date,
        header: format!("subject \"{title}\""),
        text: text.into(),
        sensitive,
        words: score,
        similarity: None,
        prior: 0.,
        score,
    }
}

fn budget(sources: usize, most: usize) -> Budget {
    Budget {
        sources,
        per_source: 400,
        most_sources: most,
        answer: 400,
    }
}

#[test]
fn sources_are_the_best_that_fit_numbered_by_date() {
    let pool = Pool {
        passages: vec![
            passage("best", 300, 1.0, false, "best text"),
            passage("second", 100, 0.8, false, "second text"),
            passage("third", 200, 0.6, false, "third text"),
            passage("weak", 50, 0.1, false, "weak text"),
        ],
    };
    let chosen = select(&pool, &budget(10_000, 2), true);
    let titles: Vec<(usize, &str)> = chosen
        .iter()
        .map(|s| (s.number, s.title.as_str()))
        .collect();
    assert_eq!(titles, vec![(1, "second"), (2, "best")]);
    let all = select(&pool, &budget(10_000, 10), true);
    assert!(!all.iter().any(|s| s.title == "weak"));
    // Nothing fits a budget too small for one.
    assert!(select(&pool, &budget(5, 10), true).is_empty());
}

#[test]
fn passages_of_one_source_are_joined() {
    let mut second = passage("quote", 10, 0.9, false, "second part");
    second.words = 0.9;
    let pool = Pool {
        passages: vec![
            passage("quote", 10, 1.0, false, "first part"),
            second,
            passage("quote", 10, 0.8, false, "third part"),
        ],
    };
    let chosen = select(&pool, &budget(10_000, 10), true);
    assert_eq!(chosen.len(), 1);
    assert_eq!(chosen[0].text, "first part\n…\nsecond part");
}

#[test]
fn what_stays_in_memory_never_goes_to_a_server_elsewhere() {
    let pool = Pool {
        passages: vec![
            passage("proton", 10, 1.0, true, "sealed mail"),
            passage("plain", 20, 0.9, false, "plain mail"),
        ],
    };
    let here = select(&pool, &budget(10_000, 10), true);
    assert_eq!(here.len(), 2);
    let elsewhere = select(&pool, &budget(10_000, 10), false);
    assert_eq!(elsewhere.len(), 1);
    assert_eq!(elsewhere[0].title, "plain");
    assert_eq!(pool.withheld(false), 1);
    assert_eq!(pool.withheld(true), 0);
}

#[test]
fn a_downloaded_messages_attachment_is_read_as_its_own_source() {
    let f = fixture();
    let a = &f.account;
    let mut m = mail(
        a,
        1,
        Folder::Inbox,
        3,
        "Quotes attached",
        "See the attached quote.",
    );
    m.set_attachments(vec![crate::manage::model::Attachment {
        name: "roof-quote.txt".into(),
        size: 64,
        mime: "text/plain".into(),
        part: 1,
        section: String::new(),
        encoding: String::new(),
    }]);
    let raw = "From: Ana Ruiz <ana@roofs.example>\r\nSubject: Quotes attached\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\n\
See the attached quote.\r\n--b\r\nContent-Type: text/plain; name=\"roof-quote.txt\"\r\n\
Content-Disposition: attachment; filename=\"roof-quote.txt\"\r\n\r\n\
Roof repair total: 4,200 EUR including scaffolding.\r\n--b--\r\n";
    f.b.store.save_messages(std::slice::from_ref(&m)).unwrap();
    f.b.store.save_raw(&m.id, raw.as_bytes()).unwrap();
    let pool = gather_with(
        &f.b,
        "quote scaffolding",
        None,
        &Within::everything(),
        None,
        &AtomicBool::new(false),
    )
    .unwrap();
    let attached = pool
        .passages
        .iter()
        .find(|p| p.kind == SourceKind::Attachment)
        .expect("the attachment's passage");
    assert_eq!(attached.title, "roof-quote.txt");
    assert!(attached.text.contains("4,200 EUR"));
    assert!(matches!(
        attached.target,
        Target::Attachment {
            index: 0,
            page: None,
            ..
        }
    ));
    assert!(
        attached
            .header
            .contains("attached to an email from Ana Ruiz")
    );
}
