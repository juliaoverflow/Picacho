//! Mail a filter snoozes as it arrives: Sieve's `snooze`
//! (draft-ietf-extra-email-snooze §5). It waits in the server's snoozed
//! mailbox until the next of the times given, then goes to the folder the
//! same rule moves mail into, or else to the inbox.
use super::sieve_args::{Args, check_value, doesnt_fit, is_dynamic, one};
use super::sieve_parse::Arg;
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};

const VALUED: [&str; 7] = [
    "mailbox",
    "weekdays",
    "tzid",
    "addflags",
    "removeflags",
    "specialuse",
    "mailboxid",
];

/// When mail a filter snoozes comes back.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snooze {
    /// The time of day (`08:00`).
    pub time: String,
    /// The days it may be, from 0 (Sunday) to 6; every day where empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weekdays: Vec<u8>,
    /// The time zone (`Europe/Berlin`); the server's own where empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub zone: String,
}

impl Snooze {
    /// The arguments after the folder's.
    pub(super) fn arguments(&self) -> Result<String> {
        let time = time(&self.time)
            .ok_or_else(|| anyhow::anyhow!(t!("sync-sieve-enter-the-time-mail-comes-back")))?;
        let mut out = String::new();
        if !self.weekdays.is_empty() {
            let days: Vec<String> = self
                .weekdays
                .iter()
                .map(|d| format!("\"{}\"", d % 7))
                .collect();
            out.push_str(&format!(" :weekdays [{}]", days.join(", ")));
        }
        if is_zone(&self.zone) {
            out.push_str(&format!(" :tzid \"{}\"", self.zone));
        }
        Ok(format!("{out} \"{}\"", time.format("%H:%M:%S")))
    }
}

/// A time of day as the draft writes them: `hh:mm:ss`, or `hh:mm` as in its
/// §5.1.3.1.1.
pub fn time(text: &str) -> Option<chrono::NaiveTime> {
    let text = text.trim();
    let shaped = matches!(text.len(), 5 | 8)
        && text.bytes().enumerate().all(|(i, b)| match i % 3 {
            2 => b == b':',
            _ => b.is_ascii_digit(),
        });
    let time = |format| chrono::NaiveTime::parse_from_str(text, format).ok();
    shaped.then(|| time("%H:%M").or_else(|| time("%H:%M:%S")))?
}

fn is_zone(name: &str) -> bool {
    name.parse::<chrono_tz::Tz>().is_ok()
}

fn weekday(text: &str) -> Option<u8> {
    text.parse().ok().filter(|d| text.len() == 1 && *d < 7)
}

/// Checks a `snooze` in a script written by hand.
pub(super) fn check(args: &[Arg]) -> Result<()> {
    let args = Args::of(args, &VALUED);
    args.once("snooze")?;
    for (tag, value) in &args.tags {
        match *tag {
            "create" if !args.has("mailbox") => return doesnt_fit("snooze", "create"),
            "create" => {}
            "tzid" => check_value(":tzid", *value, "\"Europe/Berlin\"", is_zone)?,
            "weekdays" => check_list(":weekdays", *value, "[\"1\", \"5\"]", |d| {
                weekday(d).is_some()
            })?,
            "addflags" | "removeflags" => {
                check_list(&format!(":{tag}"), *value, "\"\\\\Seen\"", |_| true)?;
            }
            tag if VALUED.contains(&tag) => {
                check_value(&format!(":{tag}"), *value, "\"…\"", |_| true)?;
            }
            tag => return doesnt_fit("snooze", tag),
        }
    }
    ensure!(
        args.positional.len() == 1,
        t!("sync-sieve-parse-snooze-takes-times")
    );
    check_list(
        "snooze",
        args.positional.first().copied(),
        "\"08:00:00\"",
        |t| time(t).is_some(),
    )
}

/// `check_value` where a list of strings may be given.
fn check_list(
    what: &str,
    value: Option<&Arg>,
    example: &str,
    valid: impl Fn(&str) -> bool,
) -> Result<()> {
    if let Some(Arg::Strings(list)) = value
        && !list.is_empty()
        && list.iter().all(|text| is_dynamic(text) || valid(text))
    {
        return Ok(());
    }
    bail!(t!(
        "sync-sieve-parse-write-it-like",
        argument = what,
        example = example
    ))
}

/// The folder a `snooze` names (its role, `\\Trash`, where it gives one) and
/// when mail comes back. `None` where it says more than a rule can.
pub(super) fn read(args: &[Arg]) -> Option<(Option<String>, Snooze)> {
    check(args).ok()?;
    let args = Args::of(args, &VALUED);
    let [at] = args.positional.as_slice() else {
        return None;
    };
    let at = time(one(Some(*at))?)?;
    let mut out = Snooze {
        time: at.format("%H:%M").to_string(),
        ..Snooze::default()
    };
    // A rule's times have no seconds.
    if time(&out.time) != Some(at) {
        return None;
    }
    let (mut folder, mut role) = (None, None);
    for (tag, value) in &args.tags {
        match (*tag, *value) {
            ("mailbox", value) => folder = Some(super::transport::encode_name(one(value)?)),
            ("specialuse", value) => role = Some(one(value)?.to_owned()),
            ("tzid", value) => out.zone = one(value)?.to_owned(),
            ("weekdays", Some(Arg::Strings(list))) => {
                out.weekdays = list.iter().map(|d| weekday(d)).collect::<Option<_>>()?;
            }
            // The folder's, found by its name again.
            ("create" | "mailboxid", _) => {}
            _ => return None,
        }
    }
    let inbox = folder
        .as_ref()
        .is_some_and(|f| f.eq_ignore_ascii_case("INBOX"));
    Some((role.or(folder.filter(|_| !inbox)), out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::sieve::{Act, Filters, Rule, read_script, script};
    use crate::sync::sieve_parse::{check, read};

    fn all() -> Vec<String> {
        [
            "snooze",
            "mailbox",
            "mailboxid",
            "special-use",
            "imap4flags",
            "fileinto",
            "variables",
        ]
        .map(String::from)
        .to_vec()
    }
    fn snoozing(acts: Vec<Act>) -> Filters {
        let mut rule = Rule {
            value: "news@example.com".into(),
            ..Rule::default()
        };
        rule.set_acts(acts);
        Filters {
            rules: vec![rule],
            mailbox_ids: [("Work".to_owned(), "F1".to_owned())].into(),
            ..Filters::default()
        }
    }
    fn weekday_mornings() -> Snooze {
        Snooze {
            time: "08:00".into(),
            weekdays: vec![1, 2, 3, 4, 5],
            zone: "America/New_York".into(),
        }
    }

    #[test]
    fn filters_snooze_mail() {
        let plain = Snooze {
            time: "17:30".into(),
            ..Snooze::default()
        };
        for (acts, line) in [
            (vec![Act::Snooze(plain.clone())], "snooze \"17:30:00\";"),
            (
                vec![Act::Snooze(weekday_mornings())],
                "snooze :weekdays [\"1\", \"2\", \"3\", \"4\", \"5\"] :tzid \"America/New_York\" \"08:00:00\";",
            ),
            // The folder it's also moved to is where it comes back.
            (
                vec![Act::Folder("Work".into()), Act::Snooze(plain.clone())],
                "snooze :mailboxid \"F1\" :create :mailbox \"Work\" \"17:30:00\";",
            ),
            (
                vec![Act::Folder("\\Archive".into()), Act::Snooze(plain.clone())],
                "snooze :specialuse \"\\\\Archive\" :mailbox \"Archive\" \"17:30:00\";",
            ),
        ] {
            let filters = snoozing(acts);
            let text = script(&filters, &all(), &[]).unwrap();
            assert!(text.contains(line), "{text}");
            assert!(!text.contains("fileinto"), "{text}");
            check(&text, &all()).unwrap_or_else(|e| panic!("{e:#}\n{text}"));
            assert_eq!(read_script(&text).unwrap(), filters);
            let read = read(&text).unwrap();
            assert_eq!(read.left_out, 0, "{text}");
            assert_eq!(read.filters.rules, filters.rules);
        }
    }

    #[test]
    fn what_a_server_would_refuse_isnt_written() {
        let refused = |acts: Vec<Act>, ext: &[String]| script(&snoozing(acts), ext, &[]).is_err();
        assert!(refused(vec![Act::Snooze(weekday_mornings())], &[]));
        assert!(refused(vec![Act::Snooze(Snooze::default())], &all()));
        let mut both = all();
        both.push("reject".into());
        assert!(refused(
            vec![Act::Snooze(weekday_mornings()), Act::Reject("No.".into())],
            &both
        ));
    }

    /// The draft's examples, §5.1.3.1.1's with its slips put right.
    #[test]
    fn scripts_written_by_hand_are_checked() {
        for good in [
            r#"require "snooze"; snooze :weekdays ["1", "3", "5", "2", "4"] :tzid "Australia/Melbourne" ["12:00:00", "08:00:00", "16:00:00"];"#,
            r#"require "snooze"; snooze :tzid "America/New_York" "01:30:00";"#,
            r#"require ["snooze", "imap4flags"]; setflag "\\Important"; snooze :removeflags "\\Seen" :weekdays ["1", "2"] :tzid "America/New_York" "09:00";"#,
            r#"require ["snooze", "variables"]; set "at" "08:00"; snooze "${at}";"#,
        ] {
            check(good, &all()).unwrap_or_else(|e| panic!("{e:#}\n{good}"));
        }
        for bad in [
            r#"snooze "08:00";"#,
            r#"require "snooze"; snooze;"#,
            r#"require "snooze"; snooze [];"#,
            r#"require "snooze"; snooze "8:00";"#,
            r#"require "snooze"; snooze "25:00";"#,
            r#"require "snooze"; snooze "08:00" "09:00";"#,
            r#"require "snooze"; snooze :weekdays "7" "08:00";"#,
            r#"require "snooze"; snooze :weekdays "1" :weekdays "2" "08:00";"#,
            r#"require "snooze"; snooze :tzid "American/New_York" "08:00";"#,
            r#"require "snooze"; snooze :addflags "\\Seen" "08:00";"#,
            r#"require ["snooze", "mailbox"]; snooze :create "08:00";"#,
            r#"require "snooze"; snooze :copy "08:00";"#,
        ] {
            assert!(check(bad, &all()).is_err(), "{bad}");
        }
    }

    /// More than a rule says: left to the script.
    #[test]
    fn a_snooze_a_rule_cant_say_is_left_out() {
        for arguments in [
            r#"["08:00", "12:00"]"#,
            r#""08:00:30""#,
            r#":removeflags "\\Seen" "08:00""#,
        ] {
            let text = format!(
                "require [\"snooze\", \"imap4flags\"];\r\nif header :is \"subject\" \"x\" {{ snooze {arguments}; }}"
            );
            assert_eq!(read(&text).unwrap().left_out, 1, "{text}");
        }
    }
}
