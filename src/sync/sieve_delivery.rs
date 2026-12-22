//! Delivery reports and time limits in filters (RFC 6009): what a message's
//! envelope asked for (`envelope-dsn`, `envelope-deliverby`) and what mail
//! sent on asks for (`redirect-dsn`, `redirect-deliverby`). A rule can send
//! mail on with no failure notices; the rest is checked in a script written
//! by hand, and left as it is otherwise.
use super::sieve::Rule;
use super::sieve_args::{Args, check_value, doesnt_fit, one};
use super::sieve_parse::{Arg, Command, Test};
use anyhow::{Result, ensure};

/// The extension an envelope part of RFC 6009 needs (§4, §5).
pub(super) fn part_extension(part: &str) -> Option<&'static str> {
    Some(match part {
        "notify" | "orcpt" | "ret" | "envid" => "envelope-dsn",
        "bytimeabsolute" | "bytimerelative" | "bymode" | "bytrace" => "envelope-deliverby",
        _ => return None,
    })
}
/// The extension one of RFC 6009's tags on `redirect` needs (§6, §7).
pub(super) fn tag_extension(tag: &str) -> Option<&'static str> {
    Some(match tag {
        "notify" | "ret" => "redirect-dsn",
        "bytimerelative" | "bytimeabsolute" | "bymode" | "bytrace" => "redirect-deliverby",
        _ => return None,
    })
}

const ENVELOPE_VALUED: [&str; 4] = ["comparator", "count", "value", "zone"];

/// The parts an `envelope` test looks at, lowercase.
pub(super) fn parts(t: &Test) -> Vec<String> {
    match Args::of(&t.args, &ENVELOPE_VALUED).positional.first() {
        Some(Arg::Strings(parts)) => parts.iter().map(|p| p.to_ascii_lowercase()).collect(),
        _ => Vec::new(),
    }
}

/// §4 and §5: none of the new parts is an address to take a part of, and
/// `:zone` is an offset from UTC.
pub(super) fn check_envelope(t: &Test) -> Result<()> {
    let args = Args::of(&t.args, &ENVELOPE_VALUED);
    args.once(&t.name)?;
    if let Some((_, zone)) = args.tags.iter().find(|(tag, _)| *tag == "zone") {
        check_value(":zone", *zone, "\"+0100\"", |z| {
            z.strip_prefix(['+', '-'])
                .is_some_and(|d| d.len() == 4 && d.bytes().all(|b| b.is_ascii_digit()))
        })?;
    }
    if parts(t).iter().any(|p| part_extension(p).is_some())
        && let Some((tag, _)) = args
            .tags
            .iter()
            .find(|(tag, _)| matches!(*tag, "localpart" | "domain" | "all" | "user" | "detail"))
    {
        return doesnt_fit(&t.name, tag);
    }
    Ok(())
}

const REDIRECT_VALUED: [&str; 5] = [
    "notify",
    "ret",
    "bytimerelative",
    "bytimeabsolute",
    "bymode",
];

/// §6 and §7: the values `redirect`'s new tags take, and which go together.
pub(super) fn check_redirect(c: &Command) -> Result<()> {
    let args = Args::of(&c.args, &REDIRECT_VALUED);
    args.once(&c.name)?;
    for (tag, value) in &args.tags {
        let what = format!(":{tag}");
        match *tag {
            "notify" => check_value(&what, *value, "\"NEVER\", \"FAILURE,DELAY\"", is_notify)?,
            "ret" => check_value(&what, *value, "\"FULL\", \"HDRS\"", |v| {
                ["FULL", "HDRS"].iter().any(|r| r.eq_ignore_ascii_case(v))
            })?,
            "bymode" => check_value(&what, *value, "\"notify\", \"return\"", |v| {
                ["notify", "return"]
                    .iter()
                    .any(|m| m.eq_ignore_ascii_case(v))
            })?,
            "bytimeabsolute" => {
                check_value(&what, *value, "\"2026-12-24T18:00:00Z\"", is_time)?;
            }
            "bytimerelative" => ensure!(
                matches!(value, Some(Arg::Number(_))),
                t!(
                    "sync-sieve-parse-write-it-like",
                    argument = what,
                    example = "600"
                )
            ),
            _ => {}
        }
    }
    let timed = args.has("bytimerelative") || args.has("bytimeabsolute");
    if args.has("bytimerelative") && args.has("bytimeabsolute") {
        return doesnt_fit(&c.name, "bytimeabsolute");
    }
    for tag in ["bymode", "bytrace"] {
        ensure!(
            timed || !args.has(tag),
            t!(
                "sync-sieve-parse-needs-a-time-limit",
                argument = format!(":{tag}")
            )
        );
    }
    Ok(())
}

/// RFC 3461 §4.1's `notify-esmtp-value`: `NEVER` alone, or a list.
fn is_notify(text: &str) -> bool {
    text.eq_ignore_ascii_case("NEVER")
        || text.split(',').all(|word| {
            ["SUCCESS", "FAILURE", "DELAY"]
                .iter()
                .any(|w| w.eq_ignore_ascii_case(word))
        })
}

/// RFC 3339's `date-time` with §5's limits: `T` and `Z` in capitals, and no
/// other way to write UTC.
fn is_time(text: &str) -> bool {
    text.as_bytes().get(10) == Some(&b'T')
        && !text.ends_with('z')
        && !text.ends_with("+00:00")
        && !text.ends_with("-00:00")
        && chrono::DateTime::parse_from_rfc3339(text).is_ok()
}

/// The tags `rule`'s `redirect` is written with.
pub(super) fn redirect_tags(
    rule: &Rule,
    has: &impl Fn(&str) -> bool,
    require: &mut Vec<&'static str>,
) -> Result<String> {
    let mut tags = String::new();
    if rule.keep_copy {
        ensure!(has("copy"), t!("sync-sieve-this-server-cant-send-a-copy"));
        require.push("copy");
        tags.push_str(" :copy");
    }
    if rule.no_failure_notices {
        ensure!(
            has("redirect-dsn"),
            t!("sync-sieve-this-server-cant-leave-out-failure-notices")
        );
        require.push("redirect-dsn");
        tags.push_str(" :notify \"NEVER\"");
    }
    Ok(tags)
}

/// What a rule can say of a `redirect`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Redirected<'a> {
    pub(super) to: &'a str,
    pub(super) keep_copy: bool,
    pub(super) no_failure_notices: bool,
}
/// `args` of a `redirect` to one address, `None` where they say more than a
/// rule can.
pub(super) fn read_redirect(args: &[Arg]) -> Option<Redirected<'_>> {
    let args = Args::of(args, &REDIRECT_VALUED);
    args.once("redirect").ok()?;
    let [to] = args.positional.as_slice() else {
        return None;
    };
    let mut out = Redirected {
        to: one(Some(*to))?,
        keep_copy: false,
        no_failure_notices: false,
    };
    for (tag, value) in &args.tags {
        match *tag {
            "copy" => out.keep_copy = true,
            "notify" if one(*value)?.eq_ignore_ascii_case("NEVER") => {
                out.no_failure_notices = true;
            }
            _ => return None,
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use crate::sync::sieve::{Act, Field, Filters, Match, Rule, read_script, script};
    use crate::sync::sieve_parse::{check, read};

    /// §4.1, §5.1, §6.2 and §7.2's examples, §5.1's last with the `{` it
    /// lacks and its `fileinto` required.
    const EXAMPLES: [&str; 9] = [
        r#"require ["envelope", "envelope-dsn"];
if envelope "notify" "SUCCESS" { discard; }"#,
        r#"require ["envelope", "envelope-dsn", "relational",
         "comparator-i;ascii-numeric"];
if allof ( envelope "notify" "FAILURE",
           envelope :comparator "i;ascii-numeric"
                    :count "eq" "notify" "1"
         ) { discard; }"#,
        r#"require ["envelope", "envelope-dsn"];
if envelope :matches "orcpt" "rfc822;*@example.com" { discard; }"#,
        r#"require ["envelope", "envelope-deliverby", "relational",
         "comparator-i;ascii-numeric"];
if anyof (envelope :contains "bytimerelative" "-",
          envelope :value "eq" :comparator "i;ascii-numeric"
                   "bytimerelative" "0") { discard; }"#,
        r#"require ["envelope", "envelope-deliverby", "relational", "date",
         "variables"];
if currentdate :matches "iso8601" "*" {
    set "cdate" "${0}";
    if envelope :value "ge" "bytimeabsolute" "${cdate}" { discard; }
}"#,
        r#"require ["envelope", "envelope-deliverby", "relational", "date",
         "variables", "fileinto"];
if envelope :matches :zone "+0000" "bytimeabsolute" "*T*:*:*" {
    set "bdate" "${0}";
    set "bhour" "${2}";
    if currentdate :zone "+0000" :value "lt" "iso8601" "${bdate}" {
        fileinto "missed-${bhour}";
    }
}"#,
        r#"require ["copy", "redirect-dsn"];
if address "from" "user@example.com"
{
    redirect :copy :notify "NEVER" "elsewhere@example.com";
}"#,
        r#"require ["copy", "redirect-deliverby"];
if address "from" "user@example.com"
{
    redirect :copy :bytimerelative 600 "cellphone@example.com";
}"#,
        r#"require ["copy", "redirect-deliverby", "date", "variables",
         "relational", "comparator-i;ascii-numeric"];
if currentdate :value "lt"
               :comparator "i;ascii-numeric" "hour" "22"
{
    if currentdate :matches "date" "*" {set "date" "${0}";}
    if currentdate :matches "zone" "*" {set "zone" "${0}";}
    redirect :copy :bytimeabsolute "${date}T20:00:00${zone}"
             :bymode "return" "cellphone@example.com";
}"#,
    ];

    fn without_failure_notices() -> Filters {
        Filters {
            rules: vec![Rule {
                field: Field::From,
                value: "user@example.com".into(),
                matching: Match::Is,
                act: Act::Redirect("elsewhere@example.com".into()),
                keep_copy: true,
                no_failure_notices: true,
                ..Rule::default()
            }],
            ..Filters::default()
        }
    }

    #[test]
    fn the_rfcs_examples_pass_and_one_is_a_rule() {
        for (i, example) in EXAMPLES.iter().enumerate() {
            check(example, &[]).unwrap_or_else(|e| panic!("{example}: {e:#}"));
            let read = read(example).unwrap();
            if i == 6 {
                assert_eq!(read.filters.rules, without_failure_notices().rules);
                assert_eq!(read.left_out, 0);
            } else {
                assert!(read.filters.rules.is_empty(), "{example}");
                assert_eq!(read.left_out, 1, "{example}");
            }
        }
    }

    #[test]
    fn mail_is_sent_on_without_failure_notices() {
        let ext = ["copy", "redirect-dsn"].map(String::from);
        let mut filters = without_failure_notices();
        let text = script(&filters, &ext, &[]).unwrap();
        assert!(
            text.contains("redirect :copy :notify \"NEVER\" \"elsewhere@example.com\";"),
            "{text}"
        );
        assert!(
            text.contains("require [\"copy\", \"redirect-dsn\"];"),
            "{text}"
        );
        check(&text, &ext).unwrap();
        assert_eq!(read_script(&text), Some(filters.clone()));
        assert_eq!(read(&text).unwrap().filters.rules, filters.rules);
        let e = script(&filters, &ext[..1], &[]).unwrap_err();
        assert!(format!("{e:#}").contains("failure notices"), "{e:#}");
        filters.rules[0].no_failure_notices = false;
        let text = script(&filters, &ext, &[]).unwrap();
        assert!(!text.contains("redirect-dsn") && !text.contains("NEVER"));
        assert!(!text.contains("no_failure_notices"), "{text}");
        // Rules kept before there was a choice.
        let old = text.replace("\"keep_copy\":true", "\"keep_copy\":false");
        assert!(!read_script(&old).unwrap().rules[0].no_failure_notices);
    }

    /// Mail sent on in ways a rule can't say isn't shown as sent on.
    #[test]
    fn other_ways_of_sending_on_arent_rules() {
        for action in [
            "redirect :notify \"FAILURE\" \"a@x.example\";",
            "redirect :notify \"SUCCESS,DELAY\" \"a@x.example\";",
            "redirect :notify \"NEVER\" :ret \"HDRS\" \"a@x.example\";",
            "redirect :ret \"FULL\" \"a@x.example\";",
            "redirect :bytimerelative 600 \"a@x.example\";",
            "redirect :bytimeabsolute \"2026-12-24T18:00:00Z\" :bymode \"notify\" :bytrace \"a@x.example\";",
            "redirect :example \"a@x.example\";",
            "redirect [\"a@x.example\", \"b@x.example\"];",
            // A rule has one choice for all it sends on.
            "redirect :notify \"NEVER\" \"a@x.example\"; redirect \"b@x.example\";",
            "redirect \"a@x.example\"; redirect :copy \"b@x.example\";",
        ] {
            let read = read(&format!("if header :is \"subject\" \"x\" {{ {action} }}")).unwrap();
            assert!(read.filters.rules.is_empty(), "{action}");
            assert_eq!(read.left_out, 1, "{action}");
        }
        for test in [
            "envelope \"ret\" \"FULL\"",
            "envelope [\"to\", \"orcpt\"] \"rfc822;a@x.example\"",
            "envelope :zone \"+0100\" \"to\" \"a@x.example\"",
            "not envelope \"bytrace\" \"trace\"",
        ] {
            let read = read(&format!("if {test} {{ discard; }}")).unwrap();
            assert!(read.filters.rules.is_empty(), "{test}");
            assert_eq!(read.left_out, 1, "{test}");
        }
    }

    #[test]
    fn values_and_combinations_are_checked() {
        let result = |script: &str| {
            check(
                &format!(
                    "require [\"envelope\", \"envelope-dsn\", \"envelope-deliverby\", \"redirect-dsn\", \"redirect-deliverby\", \"variables\"];\n{script}"
                ),
                &[],
            )
            .map_err(|e| format!("{e:#}"))
        };
        for tags in [
            ":notify \"never\"",
            ":notify \"Success,FAILURE,delay\" :ret \"hdrs\"",
            ":notify \"${when}\"",
            ":bytimerelative 0 :bymode \"notify\" :bytrace",
            ":bytrace :bytimeabsolute \"2026-12-24T18:00:00+01:00\"",
        ] {
            result(&format!("redirect {tags} \"a@x.example\";"))
                .unwrap_or_else(|e| panic!("{tags}: {e}"));
        }
        for (tags, why) in [
            (":notify \"NEVER,FAILURE\"", ":notify"),
            (":notify \"FAILURE, DELAY\"", ":notify"),
            (":notify \"\"", ":notify"),
            (":notify \"BOUNCE\"", ":notify"),
            (":ret \"BODY\"", ":ret"),
            (":ret \"FULL\" :ret \"HDRS\"", ":ret"),
            (":bytimerelative \"600\"", ":bytimerelative"),
            (":bytimeabsolute 600", ":bytimeabsolute"),
            (":bytimeabsolute \"2026-12-24\"", ":bytimeabsolute"),
            (
                ":bytimeabsolute \"2026-12-24t18:00:00Z\"",
                ":bytimeabsolute",
            ),
            (
                ":bytimeabsolute \"2026-12-24T18:00:00+00:00\"",
                ":bytimeabsolute",
            ),
            (
                ":bytimerelative 60 :bytimeabsolute \"2026-12-24T18:00:00Z\"",
                ":bytimeabsolute",
            ),
            (":bytimerelative 60 :bymode \"R\"", ":bymode"),
            (":bymode \"return\"", "“:bymode” needs"),
            (":bytrace", "“:bytrace” needs"),
        ] {
            let e = result(&format!("redirect {tags} \"a@x.example\";")).unwrap_err();
            assert!(e.starts_with("Line 2: ") && e.contains(why), "{tags}: {e}");
        }
        for (test, why) in [
            ("envelope :domain \"orcpt\" \"x.example\"", ":domain"),
            ("envelope :all [\"to\", \"NOTIFY\"] \"x\"", ":all"),
            ("envelope :zone \"CET\" \"bytimeabsolute\" \"x\"", ":zone"),
        ] {
            let e = result(&format!("if {test} {{ keep; }}")).unwrap_err();
            assert!(e.contains(why), "{test}: {e}");
        }
        result("if envelope :domain \"to\" \"x.example\" { keep; }").unwrap();
    }

    #[test]
    fn each_part_and_tag_needs_its_extension() {
        for (extension, script) in [
            ("envelope-dsn", "if envelope \"envid\" \"x\" { keep; }"),
            (
                "envelope-deliverby",
                "if envelope \"ByMode\" \"x\" { keep; }",
            ),
            (
                "envelope-deliverby",
                "if envelope :zone \"+0100\" \"to\" \"x\" { keep; }",
            ),
            ("redirect-dsn", "redirect :ret \"FULL\" \"a@x.example\";"),
            (
                "redirect-deliverby",
                "redirect :bytimerelative 60 \"a@x.example\";",
            ),
        ] {
            let e = check(&format!("require \"envelope\"; {script}"), &[]).unwrap_err();
            assert!(format!("{e:#}").contains(extension), "{script}: {e:#}");
            check(
                &format!("require [\"envelope\", \"{extension}\"]; {script}"),
                &[],
            )
            .unwrap();
            // Found by `ihave` instead (RFC 5463).
            check(
                &format!(
                    "require [\"envelope\", \"ihave\"]; if ihave \"{extension}\" {{ {script} }}"
                ),
                &[],
            )
            .unwrap();
        }
    }
}
