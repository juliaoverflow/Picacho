//! Which extension a script needs for each command, test and tag it uses
//! (RFC 5228 §2.10.5 has it name them in `require`). What isn't known here
//! is left for the server to check.
use super::sieve_args::{Args, one};
use super::sieve_delivery;
use super::sieve_parse::{BUILT_IN, Command, Test};

/// Something a script uses, and the extensions any one of which has it,
/// the usual one first.
pub(super) struct Need {
    pub(super) what: String,
    pub(super) any: Vec<String>,
}
fn need(what: &str, any: &[&str]) -> Need {
    Need {
        what: what.to_owned(),
        any: any.iter().map(|e| (*e).to_owned()).collect(),
    }
}

/// The tags whose value another argument could be taken for.
const VALUED: [&str; 3] = ["comparator", "count", "value"];

pub(super) fn of_command(c: &Command) -> Vec<Need> {
    let name = c.name.as_str();
    let by_name: &[&str] = match name {
        "fileinto" => &["fileinto"],
        "reject" => &["reject"],
        "ereject" => &["ereject"],
        // RFC 6131 §2: `vacation-seconds` implies `vacation`.
        "vacation" => &["vacation", "vacation-seconds"],
        // `imapflags` and `notify` are the drafts' names, still in use.
        "setflag" | "addflag" | "removeflag" => &["imap4flags", "imapflags"],
        "notify" => &["enotify", "notify"],
        "set" => &["variables"],
        "include" | "return" | "global" => &["include"],
        "addheader" | "deleteheader" => &["editheader"],
        "foreverypart" | "break" => &["foreverypart"],
        "replace" => &["replace"],
        "enclose" => &["enclose"],
        "extracttext" => &["extracttext"],
        "convert" => &["convert"],
        "processcalendar" => &["processcalendar"],
        "snooze" => &["snooze"],
        "error" => &["ihave"],
        _ => &[],
    };
    let mut out = Vec::new();
    if !by_name.is_empty() {
        out.push(need(name, by_name));
    }
    let args = Args::of(&c.args, &VALUED);
    for (tag, _) in &args.tags {
        let by_tag: &[&str] = match (name, *tag) {
            ("fileinto" | "redirect", "copy") => &["copy"],
            ("fileinto" | "snooze", "create") => &["mailbox"],
            ("fileinto" | "keep", "flags") => &["imap4flags", "imapflags"],
            ("snooze", "addflags" | "removeflags") => &["imap4flags"],
            ("fileinto" | "snooze", "specialuse") => &["special-use"],
            ("fileinto" | "snooze", "mailboxid") => &["mailboxid"],
            ("vacation" | "notify", "fcc") => &["fcc"],
            ("vacation", "seconds") => &["vacation-seconds"],
            ("redirect", "list") => &["extlists"],
            ("redirect", tag) => match sieve_delivery::tag_extension(tag) {
                Some(extension) => &[extension],
                None => &[],
            },
            _ => &[],
        };
        if !by_tag.is_empty() {
            out.push(need(&format!(":{tag}"), by_tag));
        }
    }
    if name == "deleteheader" {
        matching(&args, &mut out);
    }
    out
}

pub(super) fn of_test(t: &Test) -> Vec<Need> {
    let name = t.name.as_str();
    let by_name: &[&str] = match name {
        "envelope" => &["envelope"],
        "body" => &["body"],
        "date" | "currentdate" => &["date"],
        "string" => &["variables"],
        "hasflag" => &["imap4flags", "imapflags"],
        "mailboxexists" => &["mailbox"],
        "metadata" | "metadataexists" => &["mboxmetadata"],
        "servermetadata" | "servermetadataexists" => &["servermetadata"],
        "valid_notify_method" | "notify_method_capability" => &["enotify"],
        "duplicate" => &["duplicate", "vnd.dovecot.duplicate"],
        "spamtest" => &["spamtest", "spamtestplus"],
        "virustest" => &["virustest"],
        "environment" => &["environment", "vnd.dovecot.environment"],
        "specialuse_exists" => &["special-use"],
        "mailboxidexists" => &["mailboxid"],
        "valid_ext_list" => &["extlists"],
        "convert" => &["convert"],
        "ihave" => &["ihave"],
        _ => &[],
    };
    let mut out = Vec::new();
    if !by_name.is_empty() {
        out.push(need(name, by_name));
    }
    let args = Args::of(&t.args, &VALUED);
    for (tag, _) in &args.tags {
        let by_tag: &[&str] = match (name, *tag) {
            ("address" | "envelope", "user" | "detail") => &["subaddress"],
            ("header" | "address" | "date", "index") => &["index"],
            ("header" | "address" | "exists", "mime" | "anychild") => &["mime"],
            ("spamtest", "percent") => &["spamtestplus"],
            ("envelope", "zone") => &["envelope-deliverby"],
            _ => &[],
        };
        if !by_tag.is_empty() {
            out.push(need(&format!(":{tag}"), by_tag));
        }
    }
    if name == "envelope" {
        for part in sieve_delivery::parts(t) {
            if let Some(extension) = sieve_delivery::part_extension(&part) {
                out.push(need(&format!("envelope \"{part}\""), &[extension]));
            }
        }
    }
    matching(&args, &mut out);
    out
}

/// What the match types and comparator among `args` need.
fn matching(args: &Args, out: &mut Vec<Need>) {
    for (tag, value) in &args.tags {
        match *tag {
            "regex" => out.push(need(":regex", &["regex"])),
            "count" | "value" => out.push(need(&format!(":{tag}"), &["relational"])),
            "list" => out.push(need(":list", &["extlists"])),
            "comparator" => {
                let Some(name) = one(*value) else { continue };
                let extension = format!("comparator-{}", name.to_ascii_lowercase());
                if !BUILT_IN.contains(&extension.as_str()) {
                    out.push(need(":comparator", &[&extension]));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::sync::sieve::{Act, Field, Filters, Match, Notice, Rule, Test, Vacation, script};
    use crate::sync::sieve_parse::check;

    /// Each use passes with its extension required, and not without.
    #[test]
    fn what_a_script_uses_is_required() {
        for (extension, script) in [
            ("fileinto", "fileinto \"A\";"),
            ("vacation-seconds", "vacation :seconds 60 \"Away\";"),
            ("vacation", "vacation :mime \"Away\";"),
            ("imap4flags", "if hasflag \"\\\\Seen\" { stop; }"),
            ("imapflags", "addflag \"\\\\Seen\";"),
            ("imap4flags", "keep :flags \"\\\\Seen\";"),
            ("notify", "notify :method \"mailto\";"),
            ("copy", "redirect :copy \"a@x.example\";"),
            ("regex", "if header :regex \"subject\" \"a+\" { stop; }"),
            (
                "comparator-i;ascii-numeric",
                "if header :comparator \"i;ascii-numeric\" \"x\" \"5\" { stop; }",
            ),
            (
                "subaddress",
                "if address :detail \"to\" \"lists\" { stop; }",
            ),
            ("mime", "if exists :mime :anychild \"x\" { stop; }"),
            ("index", "if header :index 1 \"x\" \"y\" { stop; }"),
            (
                "relational",
                "if header :count \"ge\" \"x\" \"2\" { stop; }",
            ),
        ] {
            let required = format!("require \"{extension}\";\n{script}");
            check(&required, &[]).unwrap_or_else(|e| panic!("{script}: {e:#}"));
            let e = format!("{:#}", check(script, &[]).unwrap_err());
            assert!(e.starts_with("Line 1: ") && e.contains("require"), "{e}");
        }
        // What every server has, and what isn't known here.
        for script in [
            "if header :comparator \"i;octet\" :is \"x\" \"y\" { discard; }",
            "if address :localpart :matches \"to\" \"a*\" { redirect \"a@x.example\"; }",
            "vnd_example_archive :mailboxid \"x\" \"A\";",
        ] {
            check(script, &[]).unwrap_or_else(|e| panic!("{script}: {e:#}"));
        }
    }
    /// Every rule and reply Picacho writes requires what it uses.
    #[test]
    fn picachos_own_scripts_require_what_they_use() {
        let extensions = [
            "body",
            "copy",
            "date",
            "enotify",
            "envelope",
            "extlists",
            "fcc",
            "fileinto",
            "imap4flags",
            "include",
            "mailbox",
            "mailboxid",
            "snooze",
            "mime",
            "processcalendar",
            "redirect-dsn",
            "regex",
            "reject",
            "relational",
            "special-use",
            "vacation",
            "vacation-seconds",
        ]
        .map(String::from);
        let more = Field::ALL
            .iter()
            .flat_map(|field| {
                Match::ALL
                    .iter()
                    .filter(|m| **m != Match::List || field.is_address())
                    .map(|matching| Test {
                        field: *field,
                        value: match matching {
                            Match::List => ":addrbook:default".into(),
                            _ => "5".into(),
                        },
                        matching: *matching,
                        header: "x-test".into(),
                        ..Test::default()
                    })
            })
            .collect();
        let acts = [
            Act::Folder("A".into()),
            Act::Folder("\\Junk".into()),
            Act::MarkRead,
            Act::Star,
            Act::Label("x".into()),
            Act::Discard,
            Act::Redirect("a@x.example".into()),
            Act::Notify(Notice {
                to: "a@x.example".into(),
                text: "x".into(),
            }),
        ];
        let mut filters = Filters {
            rules: vec![Rule {
                value: "x".into(),
                more,
                also: acts.to_vec(),
                keep_copy: true,
                no_failure_notices: true,
                ..Rule::default()
            }],
            vacation: Vacation {
                on: true,
                body: "Away.".into(),
                until: Some("2027-01-05".into()),
                seconds: Some(3600),
                mime: true,
                fcc: "Sent".into(),
                ..Vacation::default()
            },
            include: Some("other".into()),
            mailbox_ids: [("A".to_owned(), "F1".to_owned())].into(),
            ..Filters::default()
        };
        let snooze = Act::Snooze(crate::sync::sieve::Snooze {
            time: "08:00".into(),
            ..Default::default()
        });
        for last in [
            Act::Reject("No.".into()),
            Act::Calendar(Default::default()),
            snooze,
        ] {
            filters.rules[0].act = last;
            let text = script(&filters, &extensions, &["me@x.example".into()]).unwrap();
            check(&text, &extensions).unwrap_or_else(|e| panic!("{e:#}\n{text}"));
        }
    }
}
