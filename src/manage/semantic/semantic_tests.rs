use super::*;
use crate::manage::model::Mail;
use chrono::{TimeZone, Utc};

struct Fixture {
    store: Store,
    dir: std::path::PathBuf,
}

impl Fixture {
    fn new() -> Fixture {
        let dir = crate::sys::temp_dir().join(format!("picacho-semantic-{}", uuid::Uuid::new_v4()));
        let store =
            Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default()))
                .unwrap();
        Fixture { store, dir }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}

fn mail(id: &str, account: &str, date: i64, subject: &str, body: &str) -> Mail {
    Mail {
        id: id.into(),
        account: account.into(),
        subject: subject.into(),
        from: "ana@example.com".into(),
        body: body.into(),
        date,
        ..Mail::default()
    }
}

/// A stand-in for the model: words of a few subjects point the same way
/// (travel, money, food), any other word a little in a direction of its
/// own; length one.
fn fake_embed(text: &str) -> Result<Vec<f32>> {
    const DIMS: usize = 32;
    let mut v = vec![0f32; DIMS];
    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        let w = word.to_lowercase();
        let concept = match w.as_str() {
            "flight" | "booking" | "boarding" | "airline" | "itinerary" | "confirmation"
            | "confirmed" | "departure" | "gate" => Some(0),
            "invoice" | "payment" | "receipt" | "paid" | "bill" => Some(1),
            "lunch" | "pizza" | "ramen" | "dinner" => Some(2),
            _ => None,
        };
        match concept {
            Some(c) => v[c] += 1.,
            None => {
                let h = w
                    .bytes()
                    .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
                v[3 + (h as usize % (DIMS - 3))] += 0.15;
            }
        }
    }
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0. {
        v.iter_mut().for_each(|x| *x /= norm);
    }
    Ok(v)
}

fn index_all(store: &Store) -> usize {
    let mut after = Cursor::default();
    let mut total = 0;
    loop {
        let n = index_pass(
            store,
            &mut after,
            2,
            &AtomicBool::new(false),
            &mut fake_embed,
        )
        .unwrap();
        if n == 0 {
            return total;
        }
        total += n;
    }
}

/// 2026-12-04, noon UTC.
fn now() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 4, 12, 0, 0).unwrap()
}

fn at(y: i32, m: u32, d: u32) -> i64 {
    Utc.with_ymd_and_hms(y, m, d, 9, 0, 0).unwrap().timestamp()
}

#[test]
fn a_passage_is_the_subject_and_new_text_bounded() {
    assert_eq!(
        passage(
            "Your  booking",
            "Seat 14C.\n> quoted reply\n  >> deeper\nGate B12\t\u{7}now"
        ),
        "Your booking: Seat 14C. Gate B12 now"
    );
    // Still encrypted: the subject alone.
    assert_eq!(
        passage("Secret", "-----BEGIN PGP MESSAGE-----\nhQEMA…"),
        "Secret"
    );
    assert_eq!(passage("", ""), "");
    let long = "word ".repeat(10_000);
    let p = passage("Subject", &long);
    assert!(p.chars().count() <= PASSAGE_CHARS);
    assert!(p.starts_with("Subject: word word"));
    // Without a subject, no colon.
    assert_eq!(passage("", "Just text"), "Just text");
    assert_eq!(passage("Subject only", ""), "Subject only");
    // Words never cut in half, wide characters counted as characters.
    let wide = "日本語".repeat(2_000);
    assert!(passage(&wide, "").is_empty());
    assert_eq!(
        passage("é", &"ü ".repeat(5_000)).chars().count(),
        PASSAGE_CHARS
    );
}

#[test]
fn vectors_kept_in_eight_bits_keep_their_closeness() {
    let a = fake_embed("flight booking itinerary").unwrap();
    let b = fake_embed("boarding pass for your flight").unwrap();
    let exact: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
    let kept = encode(&b);
    assert_eq!(kept.len(), 4 + b.len());
    let close = similarity(&a, &kept).unwrap();
    assert!((close - exact).abs() < 0.01, "{close} vs {exact}");
    assert!((similarity(&a, &encode(&a)).unwrap() - 1.).abs() < 0.001);
    // What isn't a vector of the query's length is passed over.
    assert_eq!(similarity(&a, &[]), None);
    assert_eq!(similarity(&a, &kept[..10]), None);
    assert_eq!(similarity(&a[..5], &kept), None);
    let mut bad = kept.clone();
    bad[..4].copy_from_slice(&f32::NAN.to_le_bytes());
    assert_eq!(similarity(&a, &bad), None);
    assert!(encode(&[]).is_empty());
    // Not a number: kept as zero.
    let odd = encode(&[f32::NAN, 1., f32::INFINITY]);
    assert_eq!(odd[4..], [0, 127, 0]);
}

#[test]
fn fusion_ranks_what_both_find_first_and_admits_only_the_close() {
    let semantic = vec![
        ("a".to_string(), 0.84),
        ("b".to_string(), 0.82),
        ("c".to_string(), 0.81),
        ("d".to_string(), 0.795),
        ("e".to_string(), 0.60),
    ];
    let keyword = vec!["c".to_string(), "d".to_string(), "z".to_string()];
    let fused = fuse(&semantic, &keyword);
    // Too few messages looked through to tell how they stand out: the
    // similarity itself decides.
    let few = |ranked: Vec<(String, f32)>| Nearest {
        scanned: ranked.len(),
        ranked,
        ..Nearest::default()
    };
    // Found by both, `c` passes `a`, found by one only.
    assert_eq!(fused[0].0, "c");
    assert_eq!(fused.len(), 6);
    let admitted = admit(&few(semantic.clone()), &keyword);
    // `d` is below the floor, but the words found it too: within the slack.
    // `e` isn't close; `z` was found only by its words (they decide on it).
    assert_eq!(admitted, ["c", "d", "a", "b"]);
    // Without the words, `d` stays out.
    assert_eq!(admit(&few(semantic.clone()), &[]), ["a", "b", "c"]);
    // Only what's within the spread of the best.
    let spread = vec![("x".to_string(), 0.95), ("y".to_string(), 0.90)];
    assert_eq!(admit(&few(spread), &[]), ["x"]);
    assert!(admit(&few(Vec::new()), &keyword).is_empty());
    let many: Vec<(String, f32)> = (0..500).map(|i| (format!("{i:03}"), 0.9)).collect();
    assert_eq!(admit(&few(many), &[]).len(), ADMITTED);
    // Enough looked through: how far each stands out from the rest decides.
    let near = Nearest {
        ranked: vec![
            ("a".to_string(), 0.86),
            ("b".to_string(), 0.85),
            ("c".to_string(), 0.832),
        ],
        scanned: 1_000,
        mean: 0.80,
        deviation: 0.02,
    };
    // `c` is 1.6 deviations above: out, unless its words were found too.
    assert_eq!(admit(&near, &[]), ["a", "b"]);
    assert_eq!(admit(&near, &["c".to_string()]), ["c", "a", "b"]);
    // Mail that all scores alike lets nothing stand out.
    let flat = Nearest {
        mean: 0.85,
        deviation: 0.01,
        ..near.clone()
    };
    assert!(admit(&flat, &[]).is_empty());
    // Close as it may score, mail under the floor never comes in.
    let low = Nearest {
        ranked: vec![("a".to_string(), 0.77)],
        scanned: 1_000,
        mean: 0.60,
        deviation: 0.02,
    };
    assert!(admit(&low, &[]).is_empty());
}

#[test]
fn keywords_leave_out_short_and_common_words() {
    assert_eq!(
        keywords("The flight confirmation, for my trip to Lisbon! flight"),
        ["flight", "confirmation", "trip", "lisbon"]
    );
    assert!(keywords("a an of").is_empty());
}

#[test]
fn messages_get_vectors_that_follow_them() {
    let f = Fixture::new();
    let s = &f.store;
    s.save_messages(&[
        mail(
            "1",
            "a",
            at(2026, 10, 12),
            "Booking confirmed",
            "Your flight LH 1172 departs at 07:25, gate B12.",
        ),
        mail(
            "2",
            "a",
            at(2026, 10, 20),
            "Invoice October",
            "Payment due within 30 days.",
        ),
        mail("3", "b", at(2026, 6, 2), "Lunch?", "Ramen on Friday?"),
        mail("4", "a", at(2026, 11, 2), "", ""),
    ])
    .unwrap();
    assert_eq!(s.vector_counts(MODEL).unwrap(), (0, 4));
    assert_eq!(index_all(s), 4);
    assert_eq!(s.vector_counts(MODEL).unwrap(), (4, 4));
    assert_eq!(index_all(s), 0, "all have one");
    let query = fake_embed("flight confirmation").unwrap();
    let near = nearest(s, &query, &Scope::default(), 10).unwrap();
    let found = near.ranked.clone();
    // The empty message has no vector to find.
    assert_eq!((found.len(), near.scanned), (3, 3));
    assert!(near.mean > 0. && near.deviation > 0.);
    assert_eq!(found[0].0, "1");
    assert!(found[0].1 > 0.8 && found[1].1 < 0.5, "{found:?}");
    // Scoped by account, by what's listed, by period.
    let scope = Scope {
        accounts: Some(["b".to_string()].into()),
        ..Scope::default()
    };
    assert_eq!(nearest(s, &query, &scope, 10).unwrap().ranked.len(), 1);
    let scope = Scope {
        listed: Some(Arc::new(["2".to_string()].into())),
        ..Scope::default()
    };
    assert_eq!(nearest(s, &query, &scope, 10).unwrap().ranked[0].0, "2");
    let scope = Scope {
        period: Some(period::Period {
            start: at(2026, 6, 1),
            end: at(2026, 7, 1),
        }),
        ..Scope::default()
    };
    assert_eq!(nearest(s, &query, &scope, 10).unwrap().ranked[0].0, "3");
    assert_eq!(
        nearest(s, &query, &Scope::default(), 1)
            .unwrap()
            .ranked
            .len(),
        1
    );
    // None kept, all looked through.
    let none = nearest(s, &query, &Scope::default(), 0).unwrap();
    assert!(none.ranked.is_empty() && none.scanned == 3);
    // Changed text: its vector goes, and is made again from what it says.
    s.save_messages(&[mail(
        "2",
        "a",
        at(2026, 10, 20),
        "Boarding pass",
        "Your itinerary and boarding pass.",
    )])
    .unwrap();
    assert_eq!(s.vector_counts(MODEL).unwrap(), (3, 4));
    assert_eq!(index_all(s), 1);
    let found = nearest(s, &query, &Scope::default(), 10).unwrap().ranked;
    assert!(found.iter().take(2).any(|(id, _)| id == "2"), "{found:?}");
    // A deleted message's goes with it.
    s.delete_ids("a", &["1".to_string()]).unwrap();
    assert_eq!(s.vector_counts(MODEL).unwrap(), (3, 3));
    assert!(
        !nearest(s, &query, &Scope::default(), 10)
            .unwrap()
            .ranked
            .iter()
            .any(|(id, _)| id == "1")
    );
    // Turned off: every vector goes.
    turn_off(s).unwrap();
    assert_eq!(s.vector_counts(MODEL).unwrap(), (0, 3));
}

#[test]
fn a_pass_stops_when_asked_and_goes_on_from_there() {
    let f = Fixture::new();
    let s = &f.store;
    let mails: Vec<Mail> = (0..5)
        .map(|i| mail(&format!("m{i}"), "a", at(2026, 1, 1), "Hello", "Some text"))
        .collect();
    s.save_messages(&mails).unwrap();
    let cancel = AtomicBool::new(true);
    let mut after = Cursor::default();
    assert_eq!(
        index_pass(s, &mut after, 10, &cancel, &mut fake_embed).unwrap(),
        0
    );
    assert_eq!(after, Cursor::default(), "nothing read, nothing passed");
    let mut calls = 0;
    let mut stop_after_two = |t: &str| {
        calls += 1;
        if calls == 2 {
            cancel.store(true, Ordering::Relaxed);
        }
        fake_embed(t)
    };
    cancel.store(false, Ordering::Relaxed);
    assert_eq!(
        index_pass(s, &mut after, 10, &cancel, &mut stop_after_two).unwrap(),
        2
    );
    // Newest first (all of one date here: by id, from the last).
    assert_eq!(after, Cursor(Some((at(2026, 1, 1), "m3".to_string()))));
    cancel.store(false, Ordering::Relaxed);
    assert_eq!(
        index_pass(s, &mut after, 10, &cancel, &mut fake_embed).unwrap(),
        3
    );
    assert_eq!(s.vector_counts(MODEL).unwrap(), (5, 5));
    // A message the model fails on is marked, not asked for again.
    s.save_messages(&[mail("m9", "a", 1, "Odd", "text")])
        .unwrap();
    let mut failing = |_: &str| -> Result<Vec<f32>> { anyhow::bail!("no") };
    let mut after = Cursor::default();
    assert_eq!(
        index_pass(s, &mut after, 10, &AtomicBool::new(false), &mut failing).unwrap(),
        1
    );
    assert_eq!(index_all(s), 0);
}

#[test]
fn a_hybrid_search_reads_the_time_and_admits_what_means_the_same() {
    let f = Fixture::new();
    let s = &f.store;
    s.save_messages(&[
        mail(
            "autumn-flight",
            "a",
            at(2026, 10, 12),
            "Your booking is confirmed",
            "Airline itinerary, departure 07:25, gate B12.",
        ),
        mail(
            "summer-flight",
            "a",
            at(2026, 7, 12),
            "Boarding pass",
            "Your airline boarding pass and itinerary.",
        ),
        mail(
            "autumn-invoice",
            "a",
            at(2026, 10, 20),
            "Invoice October",
            "Payment due within 30 days.",
        ),
        mail(
            "autumn-lunch",
            "a",
            at(2026, 9, 9),
            "Lunch",
            "Pizza or ramen?",
        ),
    ])
    .unwrap();
    // Before the vectors are made, nothing is found by meaning.
    let found = search(
        s,
        "flight confirmation",
        &now(),
        Scope::default(),
        &period::Reader::default(),
        fake_embed,
    )
    .unwrap();
    assert!(found.ids.is_empty());
    index_all(s);
    let found = search(
        s,
        "flight confirmation from last autumn",
        &now(),
        Scope::default(),
        &period::Reader::default(),
        fake_embed,
    )
    .unwrap();
    assert_eq!(found.ids, ["autumn-flight"]);
    let period = found.period.unwrap();
    assert!(period.contains(at(2026, 10, 12)) && !period.contains(at(2026, 7, 12)));
    // Without a time, both flights; never the invoice or the lunch.
    let found = search(
        s,
        "flight confirmation",
        &now(),
        Scope::default(),
        &period::Reader::default(),
        |q| {
            assert_eq!(q, "flight confirmation");
            fake_embed(q)
        },
    )
    .unwrap();
    let mut ids = found.ids.clone();
    ids.sort();
    assert_eq!(ids, ["autumn-flight", "summer-flight"]);
    assert_eq!(found.period, None);
    // The scope's listed mail only.
    let scope = Scope {
        listed: Some(Arc::new(["summer-flight".to_string()].into())),
        ..Scope::default()
    };
    assert_eq!(
        search(
            s,
            "flight",
            &now(),
            scope,
            &period::Reader::default(),
            fake_embed
        )
        .unwrap()
        .ids,
        ["summer-flight"]
    );
    // Too short to mean anything: the model isn't asked.
    let found = search(
        s,
        "in march",
        &now(),
        Scope::default(),
        &period::Reader::default(),
        |_| -> Result<Vec<f32>> { panic!("not asked") },
    )
    .unwrap();
    assert!(found.ids.is_empty() && found.period.is_some());
    // A failing model fails the search (the words still find their mail).
    assert!(
        search(
            s,
            "flight",
            &now(),
            Scope::default(),
            &period::Reader::default(),
            |_| anyhow::bail!("gone")
        )
        .is_err()
    );
}

/// Everyday mail around what the real model's test looks for: the many
/// messages a search's closest must stand out from.
#[cfg(feature = "semantic")]
const EVERYDAY: &[(&str, &str)] = &[
    (
        "Your package has shipped",
        "Order #48213 left our warehouse and should arrive Thursday. Track it with UPS 1Z999AA10123456784.",
    ),
    (
        "Password reset requested",
        "Someone asked to reset the password for your account. If this was you, use the link below within 30 minutes.",
    ),
    (
        "Quarterly planning offsite",
        "We will meet in the Oak room on the 14th to plan Q1. Please bring your team's roadmap.",
    ),
    (
        "Re: kitchen renovation quote",
        "Thanks for the quote. Can we start the tiling the week after next?",
    ),
    (
        "Your monthly statement is ready",
        "Your credit card statement for October is available. Minimum payment due November 25.",
    ),
    (
        "Weekend hiking trip",
        "Who is in for the ridge trail on Saturday? Meet at the trailhead at 8.",
    ),
    (
        "Dentist appointment reminder",
        "This is a reminder of your appointment with Dr. Silva on Tuesday at 10:30.",
    ),
    (
        "New comment on your pull request",
        "Bo commented: looks good, but please add a test for the empty case.",
    ),
    (
        "Netflix: new sign-in",
        "A new device signed in to your account from Madrid, Spain.",
    ),
    (
        "Invitation: Design review",
        "Design review for the onboarding flow, Wednesday 15:00-16:00, Room 2B.",
    ),
    (
        "School newsletter November",
        "Parent evening is on the 20th. The library needs volunteers on Fridays.",
    ),
    (
        "Your electricity bill",
        "Your bill for September is 82.40 EUR, to be debited on the 5th.",
    ),
    (
        "Coffee next week?",
        "It has been ages! Are you free for coffee on Tuesday or Wednesday morning?",
    ),
    (
        "Conference talk accepted",
        "Congratulations, your talk on database indexing was accepted for the spring edition.",
    ),
    (
        "Car service booked",
        "Your car is booked in for its annual service on Monday 8:00 at the Main Street garage.",
    ),
    (
        "Re: birthday party",
        "We'd love to come! Should we bring anything?",
    ),
    (
        "Security alert",
        "We blocked a suspicious login attempt to your account.",
    ),
    (
        "Library books due",
        r#"Two books are due back on Friday: "The Overstory" and "Piranesi"."#,
    ),
    (
        "Team retrospective notes",
        "What went well: faster deploys. What to improve: flaky tests.",
    ),
    (
        "Gym membership renewal",
        "Your membership renews automatically on December 1 at 39 EUR a month.",
    ),
    (
        "Recipe you asked for",
        "Here's the lentil soup recipe: onions, carrots, red lentils, cumin, lemon.",
    ),
    (
        "Apartment viewing",
        "The flat on Rua Augusta can be viewed on Thursday at 6pm.",
    ),
    (
        "Job application received",
        "Thank you for applying for the Backend Engineer role. We will be in touch.",
    ),
    (
        "Podcast episode is live",
        "Episode 42 on remote work is now live on all platforms.",
    ),
    (
        "Tax return reminder",
        "The deadline for filing your tax return is approaching.",
    ),
    (
        "Parking permit approved",
        "Your residential parking permit for zone C has been approved.",
    ),
    (
        "Vet appointment for Luna",
        "Luna is due for her vaccinations. Please book a visit.",
    ),
    (
        "Re: shared photo album",
        "I added the pictures from the beach day to the album.",
    ),
    (
        "Insurance policy documents",
        "Attached are your home insurance policy documents for 2027.",
    ),
    (
        "Sprint demo moved",
        "The sprint demo moves to Thursday because of the holiday.",
    ),
    (
        "Book club pick",
        r#"Next month we read "Klara and the Sun". Meeting at Ines's place."#,
    ),
    (
        "Your train ticket",
        "Alfa Pendular Lisbon to Porto, 3 December 09:00, coach 4 seat 32.",
    ),
    (
        "Open source release 2.0",
        "Version 2.0 is out with faster sync and a new plugin API.",
    ),
    (
        "Volunteer shift schedule",
        "You are on the food bank shift on Saturday mornings this month.",
    ),
    (
        "Webinar recording",
        "Thanks for attending. Here is the recording of the security webinar.",
    ),
    (
        "Moving boxes",
        "I have about twenty moving boxes if you still need them.",
    ),
    (
        "Account statement",
        "Your savings account earned 12.30 EUR in interest this quarter.",
    ),
    (
        "Concert tickets",
        "Your two tickets for the jazz night on 12 December are attached.",
    ),
    (
        "Garden furniture sale",
        "Up to 40% off garden furniture this weekend only.",
    ),
    (
        "Re: wedding seating plan",
        "Can we seat Aunt Rosa away from the speakers?",
    ),
];

/// The published search model, from `PICACHO_E5_GGUF`, on a mailbox of
/// everyday mail: conceptual searches find what they mean, and nothing
/// unrelated is let in.
/// `PICACHO_E5_GGUF=…/multilingual-e5-small-q8_0.gguf cargo test
/// real_hybrid_search -- --ignored --nocapture`.
#[cfg(feature = "semantic")]
#[test]
#[ignore]
fn real_hybrid_search_finds_what_is_meant() {
    use crate::manage::local_ai::embed::{Embedder, Role};
    let path = std::env::var("PICACHO_E5_GGUF").expect("PICACHO_E5_GGUF");
    let model = Embedder::load(std::path::Path::new(&path)).unwrap();
    let f = Fixture::new();
    let s = &f.store;
    let mut saved: Vec<Mail> = [
        ("booking", at(2026, 10, 14), "Your booking is confirmed", "Thank you for flying with us. Lufthansa LH 1172 Frankfurt to Lisbon, departing 21 October 07:25, seat 14C. Check in online 24 hours before departure."),
        ("old-booking", at(2025, 10, 2), "Reservation confirmed: LIS-FRA", "TAP Air Portugal TP 576, 9 October. Your e-ticket is attached."),
        ("hotel", at(2026, 10, 15), "Hotel reservation", "We look forward to welcoming you at Hotel Avenida, Lisbon, 21-24 October."),
        ("invoice", at(2026, 10, 20), "Invoice 2026-10", "Please find attached your invoice for October. Payment is due within 30 days."),
        ("plumber", at(2026, 9, 3), "Bill for the repair", "Hi, here is what you owe me for fixing the kitchen sink: 180 EUR, by bank transfer please."),
        ("lunch", at(2026, 9, 9), "Lunch on Friday?", "Shall we try the new ramen place near the office?"),
        ("newsletter", at(2026, 10, 1), "This week in gardening", "Ten tips for planting tulip bulbs before the first frost."),
        ("standup", at(2026, 11, 2), "Standup notes", "Ana: finishing the release notes. Bo: reviewing the login page fix."),
    ]
    .iter()
    .map(|(id, date, subject, body)| mail(id, "a", *date, subject, body))
    .collect();
    for (n, (subject, body)) in EVERYDAY.iter().enumerate() {
        saved.push(mail(
            &format!("everyday-{n}"),
            "a",
            at(2026, 8, 1) + n as i64 * 86_400,
            subject,
            body,
        ));
    }
    s.save_messages(&saved).unwrap();
    let mut after = Cursor::default();
    while index_pass(s, &mut after, 8, &AtomicBool::new(false), &mut |t| {
        model.embed(t, Role::Passage)
    })
    .unwrap()
        > 0
    {}
    let find = |q: &str| {
        let found = search(
            s,
            q,
            &now(),
            Scope::default(),
            &period::Reader::default(),
            |t| model.embed(t, Role::Query),
        )
        .unwrap();
        let query = model
            .embed(&period::split(q, &now()).0, Role::Query)
            .unwrap();
        let near = nearest(s, &query, &Scope::default(), 200).unwrap();
        let shown: Vec<String> = near
            .ranked
            .iter()
            .take(8)
            .map(|(id, sc)| format!("{id} {sc:.3} z{:.2}", (sc - near.mean) / near.deviation))
            .collect();
        eprintln!("{q:?} → {:?}\n   {shown:?}", found.ids);
        found.ids
    };
    // Only last autumn's flight, though neither word is in it.
    assert_eq!(find("flight confirmation from last autumn"), ["booking"]);
    let flights = find("flight confirmation");
    for id in ["booking", "old-booking"] {
        assert!(flights.iter().any(|f| f == id), "{flights:?}");
    }
    let unrelated =
        |found: &[String], ids: &[&str]| !found.iter().any(|f| ids.contains(&f.as_str()));
    assert!(unrelated(
        &flights,
        &["lunch", "newsletter", "standup", "invoice"]
    ));
    assert_eq!(find("money I owe for repairs"), ["plumber"]);
    let food = find("where to eat");
    assert!(food.iter().any(|f| f == "lunch"), "{food:?}");
    assert!(unrelated(&food, &["invoice", "booking", "plumber"]));
    // The dentist and the vet; Concert tickets and the train ticket.
    let medical = find("medical appointment");
    assert!(medical.iter().any(|f| f == "everyday-6"), "{medical:?}");
    assert!(unrelated(&medical, &["booking", "lunch", "invoice"]));
    let tickets = find("tickets");
    assert!(tickets.iter().any(|f| f == "everyday-37"), "{tickets:?}");
    assert!(unrelated(&tickets, &["plumber", "lunch", "standup"]));
}

#[test]
fn the_newest_mail_gets_its_vectors_first() {
    let f = Fixture::new();
    let s = &f.store;
    let mails: Vec<Mail> = (1..=6)
        .map(|d| mail(&format!("m{d}"), "a", at(2026, 3, d), "Hello", "Some text"))
        .collect();
    s.save_messages(&mails).unwrap();
    let mut at_ = Cursor::default();
    let cancel = AtomicBool::new(false);
    assert_eq!(
        index_pass(s, &mut at_, 2, &cancel, &mut fake_embed).unwrap(),
        2
    );
    let done = |s: &Store| {
        let mut ids = Vec::new();
        s.each_vector(MODEL, &mut |id, _, _, _| ids.push(id.to_owned()))
            .unwrap();
        ids.sort();
        ids
    };
    assert_eq!(done(s), ["m5", "m6"]);
    // Mail arriving meanwhile is newer than the pass: the next pass reads
    // it, this one goes on with the older.
    s.save_messages(&[mail("m9", "a", at(2026, 4, 1), "New", "Arrived now")])
        .unwrap();
    assert_eq!(
        index_pass(s, &mut at_, 2, &cancel, &mut fake_embed).unwrap(),
        2
    );
    assert_eq!(done(s), ["m3", "m4", "m5", "m6"]);
    while index_pass(s, &mut at_, 2, &cancel, &mut fake_embed).unwrap() > 0 {}
    assert!(!done(s).contains(&"m9".to_string()));
    assert_eq!(index_all(s), 1, "the next pass reads what arrived");
}
