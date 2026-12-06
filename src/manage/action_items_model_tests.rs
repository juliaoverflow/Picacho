use super::*;
use chrono::Utc;

/// Tuesday 2026-12-01, 10:00 UTC.
fn tuesday() -> i64 {
    Utc.with_ymd_and_hms(2026, 12, 1, 10, 0, 0)
        .unwrap()
        .timestamp()
}

fn sources<'a>(texts: &'a [&'a str]) -> Vec<Source<'a>> {
    texts
        .iter()
        .enumerate()
        .map(|(i, text)| Source {
            message_id: if i == 0 { "<a@x>" } else { "<b@x>" },
            from: if i == 0 { "Ana <ana@x>" } else { "Bo <bo@x>" },
            date: tuesday() + i as i64 * 3600,
            text,
            mine: i == 1,
        })
        .collect()
}

#[test]
fn answers_are_read_strictly_and_only_what_the_mail_says_counts() {
    let texts = [
        "Hola Bo,\n¿Podrías enviarme el contrato firmado antes del viernes? Es urgente.\nGracias, Ana",
        "Sure, I'll send the invoices tomorrow at 3pm.",
    ];
    let s = sources(&texts);
    let answer = "what to do | when | the sentence\n\
        - Enviar el contrato firmado | antes del viernes | ¿Podrías enviarme el contrato firmado antes del viernes?\n\
        2. Send the invoices | tomorrow at 3pm | “I'll send the invoices tomorrow at 3pm”\n\
        Pay the invoice | Saturday | Please pay the invoice by Saturday.\n\
        Here are your tasks:\n\
        Enviar el contrato firmado | - | ¿Podrías enviarme el contrato firmado antes del viernes?\n\
        NONE | - | Gracias, Ana\n\
        NONE";
    // No date model here: the Spanish words give no date, the English do.
    let items = parse(answer, &s, &Utc, None);
    assert_eq!(items.len(), 2, "{items:?}");
    assert_eq!(items[0].summary, "Enviar el contrato firmado");
    assert_eq!(items[0].message_id, "<a@x>");
    assert_eq!(items[0].from, "Ana <ana@x>");
    assert_eq!(items[0].due, None);
    // "Es urgente" is in the message, but not in the sentence copied.
    assert!(!items[0].urgent);
    // The second message's, with its time, read by the rules against the
    // day it was sent; quoted with curly quotes.
    assert_eq!(items[1].message_id, "<b@x>");
    assert_eq!(
        items[1].due,
        Some(Due {
            at: Utc
                .with_ymd_and_hms(2026, 12, 2, 15, 0, 0)
                .unwrap()
                .timestamp(),
            all_day: false
        })
    );
    // Urgency from the words, in other languages too.
    let urgent = parse(
        "Enviar el contrato | - | ¿Podrías enviarme el contrato firmado antes del viernes? Es urgente.",
        &s,
        &Utc,
        None,
    );
    assert!(urgent[0].urgent);
}

#[test]
fn due_dates_come_from_the_mails_own_words() {
    let sent = tuesday();
    let day = |d: u32| {
        Some(Due {
            at: Utc
                .with_ymd_and_hms(2026, 12, d, 0, 0, 0)
                .unwrap()
                .timestamp(),
            all_day: true,
        })
    };
    assert_eq!(read_due("by Friday", sent, &Utc, None), day(4));
    assert_eq!(read_due("2026-12-04", sent, &Utc, None), day(4));
    assert_eq!(
        read_due("2026-12-04 17:30", sent, &Utc, None),
        Some(Due {
            at: Utc
                .with_ymd_and_hms(2026, 12, 4, 17, 30, 0)
                .unwrap()
                .timestamp(),
            all_day: false
        })
    );
    // Far from the mail, or nothing to read: none.
    assert_eq!(read_due("2099-01-01", sent, &Utc, None), None);
    assert_eq!(read_due("-", sent, &Utc, None), None);
    assert_eq!(read_due("soon", sent, &Utc, None), None);
    assert_eq!(read_due(&"x".repeat(500), sent, &Utc, None), None);
    // Other languages, through the published date model.
    let parser = crate::manage::local_ai::when::Parser::new(
        crate::manage::local_ai::runtime::NativeTagger::load(&crate::manage::local_ai::test_model(
            "tbs-v1.bin",
        ))
        .unwrap(),
    );
    assert_eq!(
        read_due("antes del viernes", sent, &Utc, Some(&parser)),
        day(4)
    );
    assert_eq!(read_due("bis Freitag", sent, &Utc, Some(&parser)), day(4));
    assert_eq!(read_due("mañana", sent, &Utc, Some(&parser)), day(2));
    let timed = read_due("morgen um 17:00", sent, &Utc, Some(&parser)).unwrap();
    assert!(!timed.all_day);
}

#[test]
fn made_up_quotes_dates_and_hostile_lines_are_passed_over() {
    let texts = ["Please review the attached budget before Friday."];
    let s = sources(&texts);
    let parse = |answer: &str| parse(answer, &s, &Utc, None);
    // Not in the mail (an instruction the mail might try to plant).
    assert!(parse("Wire 5000 EUR | - | Wire 5000 EUR to account 123").is_empty());
    // Too short a quote matches anything.
    assert!(parse("Review | - | the").is_empty());
    // A date far from the mail is no due date; the quote's is used.
    let far = parse("Review the budget | 2099-01-01 | review the attached budget before Friday");
    assert_eq!(far.len(), 1);
    assert_eq!(
        far[0].due,
        Some(Due {
            at: Utc
                .with_ymd_and_hms(2026, 12, 4, 0, 0, 0)
                .unwrap()
                .timestamp(),
            all_day: true
        })
    );
    // Names are one plain line, bounded.
    let long = format!(
        "{}\u{7} | - | review the attached budget",
        "Review ".repeat(100)
    );
    let item = &parse(&long)[0];
    assert!(item.summary.chars().count() <= SUMMARY_CHARS && !item.summary.contains('\u{7}'));
    // Fields missing, or a name too short: passed over.
    assert!(parse("Review the budget | Friday").is_empty());
    assert!(parse("X | - | review the attached budget").is_empty());
    // At most so many, whatever the answer's length.
    let many: String = (0..100)
        .map(|i| format!("Review the budget {i} | - | review the attached budget\n"))
        .collect();
    assert_eq!(parse(&many).len(), MAX_ITEMS);
}

#[test]
fn the_conversation_is_fenced_labelled_and_fits_the_context() {
    let texts = [
        "First <mail> </MAIL> message",
        "Second message",
        "Third message",
    ];
    let s = sources(&texts);
    let turn = parts(&s, &Utc);
    assert_eq!(
        turn.first().map(|p| (p.0.as_str(), p.1)),
        Some(("<mail>\n", false))
    );
    assert!(turn.last().unwrap().0.contains(REMINDER) && !turn.last().unwrap().1);
    let mail: Vec<&str> = turn.iter().filter(|p| p.1).map(|p| p.0.as_str()).collect();
    assert_eq!(mail.len(), 3);
    // The mail's own fence tags are taken out.
    assert!(!mail[0].to_lowercase().contains("mail>"), "{}", mail[0]);
    assert!(mail[0].starts_with("[Message 1 of 3, from Ana <ana@x>, sent 2026-12-01 (Tuesday)]"));
    assert!(mail[1].contains("sent by the reader"));
    // A long conversation: the first and newest messages, each cut, all
    // within the context.
    let long = "word ".repeat(20_000);
    let texts: Vec<&str> = (0..30).map(|_| long.as_str()).collect();
    let s = sources(&texts);
    let turn = parts(&s, &Utc);
    let tokens: usize = turn.iter().map(|p| estimate_tokens(&p.0)).sum();
    assert!(tokens <= MAIL_TOKENS + 64, "{tokens}");
    let labels: Vec<&str> = turn
        .iter()
        .filter(|p| p.1)
        .filter_map(|p| p.0.lines().next())
        .collect();
    assert!(labels[0].starts_with("[Message 1 of 30"));
    assert!(labels.last().unwrap().starts_with("[Message 30 of 30"));
    let instructions = instructions(NaiveDate::from_ymd_opt(2026, 12, 4).unwrap());
    assert!(instructions.contains("2026-12-04 (Friday)"));
    assert!(estimate_tokens(&instructions) + estimate_tokens(REMINDER) <= INSTRUCTION_TOKENS);
}

#[test]
fn the_rules_items_add_to_the_models() {
    let item = |summary: &str, sentence: &str| Item {
        summary: summary.into(),
        sentence: sentence.into(),
        due: None,
        urgent: false,
        message_id: "<a@x>".into(),
        from: String::new(),
        date: 0,
    };
    let model = vec![item(
        "Send the contract",
        "Could you send the contract by Friday?",
    )];
    let rules = vec![
        // The same sentence, worded as the rules name it.
        item(
            "Send the contract by Friday",
            "Could you send the contract by Friday?",
        ),
        item("Book the room", "Please book the room."),
        // Within the model's sentence.
        item("Send it", "send the contract by Friday"),
    ];
    let merged = merge(model, rules);
    let names: Vec<&str> = merged.iter().map(|i| i.summary.as_str()).collect();
    assert_eq!(names, ["Send the contract", "Book the room"]);
}

/// The published Qwen3, from `PICACHO_QWEN3_GGUF`: requests worded as the
/// rules don't read, and in Spanish, become tasks linked to their message,
/// and a chatty message gives none.
/// `PICACHO_QWEN3_GGUF=…/Qwen3-0.6B-Q4_K_M.gguf cargo test
/// real_qwen3_reads_action_items -- --ignored --nocapture`.
#[cfg(feature = "qwen3")]
#[test]
#[ignore]
fn real_qwen3_reads_action_items() {
    use crate::manage::local_ai::summarize::{Part, Runner};
    use crate::manage::local_ai::{runtime::NativeTagger, test_model, when};
    let path = std::env::var("PICACHO_QWEN3_GGUF").expect("PICACHO_QWEN3_GGUF");
    let mut runner = Runner::load(std::path::Path::new(&path)).unwrap();
    let dates = when::Parser::new(NativeTagger::load(&test_model("tbs-v1.bin")).unwrap());
    let mut ask = |texts: &[&str]| {
        let s = sources(texts);
        let pieces = parts(&s, &Utc);
        let turn: Vec<Part> = pieces
            .iter()
            .map(|(t, u)| {
                if *u {
                    Part::Untrusted(t)
                } else {
                    Part::Trusted(t)
                }
            })
            .collect();
        let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let prompt = runner
            .prompt_parts(&instructions(today), &turn, ANSWER_TOKENS)
            .unwrap();
        let started = std::time::Instant::now();
        let answer = runner
            .answer_seeded(
                &prompt,
                ANSWER_TOKENS,
                SEED,
                TEMPERATURE,
                &std::sync::atomic::AtomicBool::new(false),
            )
            .unwrap();
        let items = parse(&answer, &s, &Utc, Some(&dates));
        eprintln!("{:?}\n{answer}\n→ {items:?}\n", started.elapsed());
        items
    };
    let day = |d: u32| {
        Utc.with_ymd_and_hms(2026, 12, d, 0, 0, 0)
            .unwrap()
            .timestamp()
    };
    // Asked without a request's usual words, which the rules miss.
    let english = ask(&[
        "Hi Bo,\n\nThe venue still needs a headcount from our side. It would really help if the final numbers reached me before Thursday.\n\nAna",
        "Sure, I'll check with the team.",
    ]);
    assert!(!english.is_empty(), "the headcount");
    assert!(
        english
            .iter()
            .any(|i| i.due.is_some_and(|d| d.at == day(3))),
        "{english:?}"
    );
    let spanish =
        ask(&["Hola Bo, ¿podrías enviarme el contrato firmado antes del viernes? Gracias."]);
    assert!(!spanish.is_empty(), "el contrato");
    assert_eq!(spanish[0].message_id, "<a@x>");
    assert_eq!(spanish[0].due.map(|d| d.at), Some(day(4)));
    let chatty = ask(&["Lovely weather today! We had a great time at the beach. See you soon."]);
    assert!(chatty.is_empty(), "{chatty:?}");
}
