use super::*;
use chrono::Utc;

/// Tuesday 2026-12-01, 10:00 UTC.
fn tuesday() -> i64 {
    Utc.with_ymd_and_hms(2026, 12, 1, 10, 0, 0)
        .unwrap()
        .timestamp()
}

fn source(text: &str) -> Source<'_> {
    Source {
        message_id: "<a@example.com>",
        from: "Ana <ana@example.com>",
        date: tuesday(),
        text,
        mine: false,
    }
}

fn items(text: &str) -> Vec<Item> {
    extract(&[source(text)], &Utc)
}

fn summaries(text: &str) -> Vec<String> {
    items(text).into_iter().map(|i| i.summary).collect()
}

fn day(y: i32, m: u32, d: u32) -> Option<Due> {
    Some(Due {
        at: Utc.with_ymd_and_hms(y, m, d, 0, 0, 0).unwrap().timestamp(),
        all_day: true,
    })
}

fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> Option<Due> {
    Some(Due {
        at: Utc
            .with_ymd_and_hms(y, m, d, h, min, 0)
            .unwrap()
            .timestamp(),
        all_day: false,
    })
}

fn due_of(sentence: &str) -> Option<Due> {
    items(sentence).first().and_then(|i| i.due)
}

#[test]
fn requests_become_tasks_named_by_what_to_do() {
    let text = "Hi Bo,\n\nThanks for the update. Could you please send me the revised deck by Friday? \
                Also, make sure the budget numbers match the spreadsheet.\n\nPlease review the contract.\n\nBest,\nAna";
    assert_eq!(
        summaries(text),
        [
            "Send me the revised deck by Friday",
            "The budget numbers match the spreadsheet",
            "Review the contract"
        ]
    );
    let found = items(text);
    assert_eq!(found[0].due, day(2026, 12, 4));
    assert_eq!(
        found[0].sentence,
        "Could you please send me the revised deck by Friday?"
    );
    assert_eq!(found[0].message_id, "<a@example.com>");
    assert_eq!(found[0].from, "Ana <ana@example.com>");
    assert_eq!(found[1].due, None);
}

#[test]
fn courtesies_and_stories_are_not_tasks() {
    let text = "Please find attached the minutes. Please let me know if you have any questions. \
                Feel free to forward this. Please do not reply to this email. \
                We had a great time at the offsite. Can you believe it snowed?";
    assert!(items(text).is_empty(), "{:?}", items(text));
    // Too short to say what to do.
    assert!(items("Please.").is_empty());
    assert!(items("").is_empty());
}

#[test]
fn listed_items_marks_and_checkboxes() {
    let text = "Notes from today.\n\nNext steps:\n\n- Ana: send the deck to legal\n- Bo: book the room for Thursday\n\n\
                Some closing words here.\n\nTODO: renew the certificate before 12/20\n\
                [ ] order the badges\n[x] already done thing\n- [ ] update the wiki page\n\
                Action items: confirm the caterer";
    assert_eq!(
        summaries(text),
        [
            "Ana: send the deck to legal",
            "Bo: book the room for Thursday",
            "Renew the certificate before 12/20",
            "Order the badges",
            "Update the wiki page",
            "Confirm the caterer"
        ]
    );
    let found = items(text);
    assert_eq!(found[1].due, day(2026, 12, 3));
    assert_eq!(found[2].due, day(2026, 12, 20));
    // A bullet outside a list is a sentence like another.
    assert!(items("- we met yesterday\n- the weather was fine").is_empty());
}

#[test]
fn deadlines_count_without_a_request() {
    let found =
        items("The quarterly report is due next Friday. Deadline: March 3 for the abstracts.");
    assert_eq!(found.len(), 2);
    // Next Friday from a Tuesday: the week after.
    assert_eq!(found[0].due, day(2026, 12, 11));
    assert_eq!(found[0].summary, "The quarterly report is due next Friday");
    // March 3 is long past in December: next year's.
    assert_eq!(found[1].due, day(2027, 3, 3));
    assert_eq!(found[1].summary, "Deadline: March 3 for the abstracts");
    // A date without a deadline word is only a date.
    assert!(items("We met on Friday at the station.").is_empty());
}

#[test]
fn own_commitments_count_in_ones_own_mail() {
    let text = "I'll send the slides by Monday. We will review the budget next week.";
    assert!(items(text).is_empty(), "others' plans are theirs");
    let mut mine = source(text);
    mine.mine = true;
    let found = extract(&[mine], &Utc);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].due, day(2026, 12, 7));
    assert_eq!(found[1].due, day(2026, 12, 7));
}

#[test]
fn due_dates_are_read_against_the_day_the_mail_was_sent() {
    assert_eq!(due_of("Please send it today."), day(2026, 12, 1));
    assert_eq!(due_of("Please send it tomorrow."), day(2026, 12, 2));
    assert_eq!(
        due_of("Please send it the day after tomorrow."),
        day(2026, 12, 3)
    );
    assert_eq!(due_of("Please send it by Wednesday."), day(2026, 12, 2));
    // Tuesday's "by Tuesday" is next week's.
    assert_eq!(due_of("Please send it by Tuesday."), day(2026, 12, 8));
    assert_eq!(due_of("Please send it by this Friday."), day(2026, 12, 4));
    assert_eq!(due_of("Please send it by end of week."), day(2026, 12, 4));
    assert_eq!(due_of("Please send it by EOW."), day(2026, 12, 4));
    assert_eq!(
        due_of("Please send it by the end of the month."),
        day(2026, 12, 31)
    );
    assert_eq!(due_of("Please send it next week."), day(2026, 12, 7));
    assert_eq!(due_of("Please send it next month."), day(2027, 1, 1));
    assert_eq!(due_of("Please send it by 2027-01-15."), day(2027, 1, 15));
    assert_eq!(due_of("Please send it by Dec 18th."), day(2026, 12, 18));
    assert_eq!(
        due_of("Please send it by the 18th of December 2026."),
        day(2026, 12, 18)
    );
    assert_eq!(due_of("Please send it by 18 December."), day(2026, 12, 18));
    assert_eq!(due_of("Please send it by 12/18."), day(2026, 12, 18));
    assert_eq!(due_of("Please send it by 18/12/2026."), day(2026, 12, 18));
    // With a time.
    assert_eq!(
        due_of("Please send it by Friday at 5pm."),
        at(2026, 12, 4, 17, 0)
    );
    assert_eq!(
        due_of("Please send it tomorrow at 3:30 pm."),
        at(2026, 12, 2, 15, 30)
    );
    assert_eq!(
        due_of("Please send it by 17:00 on Thursday."),
        at(2026, 12, 3, 17, 0)
    );
    assert_eq!(
        due_of("Please send it by end of day."),
        at(2026, 12, 1, 17, 0)
    );
    // A time alone: today, or tomorrow where it's gone by (sent at 10:00).
    assert_eq!(due_of("Please send it by noon."), at(2026, 12, 1, 12, 0));
    assert_eq!(due_of("Please send it by 9am."), at(2026, 12, 2, 9, 0));
    // Everyday words aren't days unless a deadline word makes them one.
    assert_eq!(due_of("Please sat down with the team and send it."), None);
    assert_eq!(due_of("Please send it by sat."), day(2026, 12, 5));
    assert_eq!(due_of("Please send what you may have."), None);
    // A date before the deadline's: the keyed one wins.
    assert_eq!(
        due_of("Following up on our call on Monday, please send it by Thursday."),
        day(2026, 12, 3)
    );
    // Nonsense isn't a date.
    assert_eq!(due_of("Please send version 1172 and 3:7 and 13/13."), None);
    assert_eq!(due_of("Please send it at 25pm."), None);
}

#[test]
fn days_are_read_in_the_time_zone_given() {
    // Late on Tuesday in New York is Wednesday in UTC.
    let tz = chrono::FixedOffset::west_opt(5 * 3600).unwrap();
    let sent = tz
        .with_ymd_and_hms(2026, 12, 1, 22, 0, 0)
        .unwrap()
        .timestamp();
    let found = extract(
        &[Source {
            date: sent,
            ..source("Please send it tomorrow at 9am.")
        }],
        &tz,
    );
    assert_eq!(
        found[0].due,
        Some(Due {
            at: tz
                .with_ymd_and_hms(2026, 12, 2, 9, 0, 0)
                .unwrap()
                .timestamp(),
            all_day: false
        })
    );
}

#[test]
fn urgency_names_and_bounds() {
    let found = items("ASAP: please fix the login page!");
    assert!(found[0].urgent);
    assert_eq!(found[0].summary, "Fix the login page");
    assert!(!items("Please fix the login page.")[0].urgent);
    // A closing "thanks" and "please" come off.
    assert_eq!(
        summaries("Can you check the logs please, thanks!"),
        ["Check the logs"]
    );
    // Long names are cut at a word.
    let long = format!(
        "Please {} now.",
        "review the very long document ".repeat(10)
    );
    let s = &summaries(&long)[0];
    assert!(
        s.chars().count() <= SUMMARY_CHARS && s.ends_with('…'),
        "{s}"
    );
    // Sentences too long to be one are passed over.
    let rambling = format!("Please {}.", "word ".repeat(200));
    assert!(items(&rambling).is_empty());
    // Each once, and at most so many.
    assert_eq!(
        summaries("Please call Bo. Please call Bo. please call bo.").len(),
        1
    );
    let many: String = (0..40)
        .map(|i| format!("Please do task number {i}.\n"))
        .collect();
    assert_eq!(items(&many).len(), MAX_PER_MESSAGE);
    let sources: Vec<String> = (0..5)
        .map(|n| {
            (0..5)
                .map(|i| format!("Please do task {n}-{i}.\n"))
                .collect()
        })
        .collect();
    let sources: Vec<Source> = sources.iter().map(|t| source(t)).collect();
    assert_eq!(extract(&sources, &Utc).len(), MAX_ITEMS);
}

#[test]
fn quotes_signatures_and_hostile_text_are_bounded() {
    let text = "Please call me.\n> Please call the bank.\n-- \nPlease visit our site.";
    assert_eq!(summaries(text), ["Call me"]);
    // Abbreviations don't end a sentence.
    assert_eq!(
        summaries("Please bring e.g. the charts and approx. ten copies. The rest is fine."),
        ["Bring e.g. the charts and approx. ten copies"]
    );
    // Huge input is read only so far, on a character boundary.
    let huge = format!("Please read this. {}", "é".repeat(TEXT_BYTES));
    assert_eq!(summaries(&huge), ["Read this"]);
    // Control characters never reach a name.
    assert_eq!(summaries("Please pay\u{7} the bill."), ["Pay the bill"]);
    // Lowercasing that changes lengths keeps the whole sentence.
    assert_eq!(
        summaries("İstanbul team: please book the hall."),
        ["İstanbul team: please book the hall"]
    );
}
