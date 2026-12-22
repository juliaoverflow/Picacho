//! Tests of where a script runs (`environment`, RFC 5183): checked in a
//! script written by hand, and left as they are otherwise. None of the items
//! is offered for rules: `domain`, `host`, `location`, `name`, `phase` and
//! `version` are the same for all of an account's mail, and `remote-host`
//! and `remote-ip` usually name the provider's own relay, the first from a
//! DNS record anyone can write (§5).
use super::sieve_args::{Args, check_value, doesnt_fit, one};
use super::sieve_parse::{Arg, Test};
use anyhow::{Result, ensure};

/// RFC 5231 §4.
const RELATIONS: [&str; 6] = ["gt", "ge", "lt", "le", "eq", "ne"];

/// §4: `environment [COMPARATOR] [MATCH-TYPE] <name: string> <key-list:
/// string-list>`. Any item's name is right: one the server doesn't know
/// makes the test fail, not the script.
pub(super) fn check(t: &Test) -> Result<()> {
    let args = Args::of(&t.args, &["comparator", "count", "value"]);
    args.once(&t.name)?;
    let mut match_types = 0;
    for (tag, value) in &args.tags {
        match *tag {
            "is" | "contains" | "matches" | "regex" => match_types += 1,
            "count" | "value" => {
                match_types += 1;
                check_value(&format!(":{tag}"), *value, "\"ge\"", |v| {
                    RELATIONS.iter().any(|r| r.eq_ignore_ascii_case(v))
                })?;
            }
            "comparator" => {
                check_value(":comparator", *value, "\"i;octet\"", |v| !v.is_empty())?;
            }
            other => return doesnt_fit(&t.name, other),
        }
        if match_types > 1 {
            return doesnt_fit(&t.name, tag);
        }
    }
    let written = match args.positional.as_slice() {
        [name, Arg::Strings(keys)] => one(Some(*name)).is_some() && !keys.is_empty(),
        _ => false,
    };
    ensure!(
        written && t.tests.is_empty(),
        t!("sync-sieve-parse-environment-takes")
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::sync::sieve_parse::{check, read};

    fn checked(test: &str) -> Result<(), String> {
        check(
            &format!(
                "require [\"environment\", \"relational\", \"variables\", \"comparator-i;ascii-numeric\"];\nif {test} {{ discard; }}"
            ),
            &[],
        )
        .map(|_| ())
        .map_err(|e| format!("{e:#}"))
    }

    #[test]
    fn environment_tests_pass_the_check() {
        // §4.1's items, §4.2's vendors' own, and §4's example of one that
        // isn't there.
        for item in [
            "domain",
            "host",
            "location",
            "name",
            "phase",
            "remote-host",
            "remote-ip",
            "version",
            "vnd.acme.rocket-sled-status",
            "imap.user",
            "item",
        ] {
            checked(&format!("environment :contains \"{item}\" \"\"")).unwrap();
        }
        for test in [
            "environment \"location\" [\"MDA\", \"MS\"]",
            "environment :matches \"remote-host\" \"*.example.com\"",
            "environment :comparator \"i;octet\" :is \"phase\" \"during\"",
            "environment :value \"ge\" :comparator \"i;ascii-numeric\" \"version\" \"2\"",
            "environment :count \"eq\" \"remote-ip\" \"0\"",
            "environment :is \"${item}\" \"${value}\"",
            "not environment \"name\" \"x\"",
        ] {
            checked(test).unwrap_or_else(|e| panic!("{test}: {e}"));
        }
        let e = check("if environment \"name\" \"x\" { stop; }", &[]).unwrap_err();
        assert!(format!("{e:#}").contains("“environment” needs"), "{e:#}");
    }

    #[test]
    fn environment_mistakes_are_named() {
        for (test, why) in [
            ("environment \"location\"", "“environment” takes"),
            (
                "environment [\"host\", \"name\"] \"x\"",
                "“environment” takes",
            ),
            ("environment \"version\" 2", "“environment” takes"),
            ("environment \"a\" \"b\" \"c\"", "“environment” takes"),
            ("environment :domain \"host\" \"x\"", ":domain"),
            ("environment :is :contains \"host\" \"x\"", ":contains"),
            ("environment :is :is \"host\" \"x\"", ":is"),
            ("environment :value \"over\" \"version\" \"2\"", ":value"),
        ] {
            let e = checked(test).unwrap_err();
            assert!(e.starts_with("Line 2: ") && e.contains(why), "{test}: {e}");
        }
    }

    /// Never taken for a test of a header by the same words.
    #[test]
    fn environment_tests_arent_rules() {
        for test in [
            "environment :contains \"subject\" \"x\"",
            "environment :is \"from\" \"a@x.example\"",
            "not environment :is \"location\" \"MS\"",
            "allof (header :is \"subject\" \"x\", environment \"phase\" \"pre\")",
            "anyof (environment \"phase\" \"pre\", header :is \"subject\" \"x\")",
        ] {
            let read = read(&format!("if {test} {{ discard; }}")).unwrap();
            assert!(read.filters.rules.is_empty(), "{test}");
            assert_eq!(read.left_out, 1, "{test}");
        }
        let read = read(
            "if environment \"phase\" \"pre\" { keep; } elsif header :is \"subject\" \"x\" { discard; }",
        )
        .unwrap();
        assert!(read.filters.rules.is_empty(), "{:?}", read.filters.rules);
        assert_eq!(read.left_out, 2);
    }
}
