//! Scripts that ask which extensions the server has as they run (`ihave`,
//! RFC 5463): which ones a script may use at each point, for checking one
//! written by hand. An extension is available from an `ihave` that found it
//! to the script's end, as if `require` had named it there; tests run left
//! to right and no further than needed (§4).
//!
//! Only sure mistakes are refused: a use no way through the script comes to
//! with the extension there, and one that every message gets to on a server
//! without it. A script can keep what `ihave` said in a variable, which
//! can't be followed here.
use super::sieve_needs::{self, Need};
use super::sieve_parse::{Arg, Command, Test, offered, shown};
use super::{sieve_convert, sieve_delivery, sieve_environment};
use anyhow::{Result, bail, ensure};
use std::collections::BTreeMap;
use std::rc::Rc;

/// Extensions that change how a script is read, which `ihave` never finds
/// (§4).
const NOT_AT_RUN_TIME: [&str; 2] = ["encoded-character", "variables"];

/// What is known where the script has got to.
#[derive(Clone, Default)]
pub(super) struct Reach {
    /// The extensions that may be available, lowercase, and whether
    /// `require` named each (rather than an `ihave`). Shared, as most tests
    /// and blocks add none.
    extensions: Rc<BTreeMap<String, bool>>,
    /// On this server, every message gets here.
    pub(super) always: bool,
}
impl Reach {
    pub(super) fn start() -> Self {
        Self {
            always: true,
            ..Self::default()
        }
    }
    pub(super) fn require(&mut self, extension: &str) {
        Rc::make_mut(&mut self.extensions).insert(extension.to_ascii_lowercase(), true);
    }
    /// The same, where only some messages may get to.
    pub(super) fn sometimes(&self) -> Self {
        Self {
            always: false,
            ..self.clone()
        }
    }
    /// Where two ways through the script meet.
    pub(super) fn or(mut self, other: Self) -> Self {
        if !Rc::ptr_eq(&self.extensions, &other.extensions) {
            let extensions = Rc::make_mut(&mut self.extensions);
            for (extension, required) in other.extensions.iter() {
                extensions.entry(extension.clone()).or_insert(*required);
            }
        }
        self.always |= other.always;
        self
    }
    /// Refuses `need` where nothing it could use is available. `server` is
    /// what the server listed, empty where it didn't.
    pub(super) fn check(&self, need: &Need, server: &[String]) -> Result<()> {
        let mut found = need
            .any
            .iter()
            .filter_map(|e| self.extensions.get(e).map(|required| (e, *required)))
            .peekable();
        let Some((first, _)) = found.peek().copied() else {
            bail!(t!(
                "sync-sieve-parse-needs-the-extension",
                command = need.what.as_str(),
                extension = shown(need.any.first().map_or("", String::as_str))
            ));
        };
        ensure!(
            !self.always
                || server.is_empty()
                || found.any(|(e, required)| required || offered(e, server)),
            t!(
                "sync-sieve-parse-this-server-doesnt-have",
                extension = shown(first)
            )
        );
        Ok(())
    }
}

/// Checks a test and those in it: what it needs, and its arguments where
/// known. Returns what holds after it, where it matched and where not.
pub(super) fn after_test(t: &Test, at: &Reach, server: &[String]) -> Result<(Reach, Reach)> {
    for need in sieve_needs::of_test(t) {
        at.check(&need, server)?;
    }
    match t.name.as_str() {
        "environment" => sieve_environment::check(t)?,
        "envelope" => sieve_delivery::check_envelope(t)?,
        "convert" => sieve_convert::check(&t.args)?,
        _ => {}
    }
    Ok(match t.name.as_str() {
        "true" => (at.clone(), at.sometimes()),
        "false" => (at.sometimes(), at.clone()),
        "ihave" => after_ihave(t, at, server)?,
        "not" => match t.tests.first() {
            Some(inner) => {
                let (yes, no) = after_test(inner, at, server)?;
                (no, yes)
            }
            None => (at.sometimes(), at.sometimes()),
        },
        name @ ("allof" | "anyof") => {
            let all = name == "allof";
            // The way on to the next test, and the ways out before it.
            let mut on = at.clone();
            let mut out: Option<Reach> = None;
            for inner in &t.tests {
                let (yes, no) = after_test(inner, &on, server)?;
                let (next, left) = if all { (yes, no) } else { (no, yes) };
                out = Some(match out {
                    Some(before) => before.or(left),
                    None => left,
                });
                on = next;
            }
            let out = out.unwrap_or_else(|| at.sometimes());
            if all { (on, out) } else { (out, on) }
        }
        _ => {
            // Checked for what they need, though no such test takes tests.
            for inner in &t.tests {
                after_test(inner, &at.sometimes(), server)?;
            }
            (at.sometimes(), at.sometimes())
        }
    })
}

fn after_ihave(t: &Test, at: &Reach, server: &[String]) -> Result<(Reach, Reach)> {
    let names = match t.args.as_slice() {
        // §4: constant strings, no match type or comparator.
        [Arg::Strings(names)]
            if t.tests.is_empty()
                && !names.is_empty()
                && names.iter().all(|n| !super::sieve_args::is_dynamic(n)) =>
        {
            names
        }
        _ => bail!(t!("sync-sieve-parse-ihave-names-extensions")),
    };
    let (mut yes, mut no) = (at.sometimes(), at.sometimes());
    let required = |n: &str| at.extensions.get(n) == Some(&true);
    let lowercase: Vec<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
    if lowercase
        .iter()
        .any(|n| NOT_AT_RUN_TIME.contains(&n.as_str()) && !required(n))
    {
        no.always = at.always;
        return Ok((yes, no));
    }
    if !server.is_empty() {
        let has_all = lowercase.iter().all(|n| required(n) || offered(n, server));
        yes.always = at.always && has_all;
        no.always = at.always && !has_all;
    }
    let extensions = Rc::make_mut(&mut yes.extensions);
    for name in lowercase {
        extensions.entry(name).or_insert(false);
    }
    Ok((yes, no))
}

/// §5: `error` takes its message.
pub(super) fn check_error(c: &Command) -> Result<()> {
    ensure!(
        matches!(c.args.as_slice(), [Arg::Strings(message)] if message.len() == 1)
            && c.block.is_none(),
        t!("sync-sieve-parse-error-takes-a-message")
    );
    Ok(())
}

/// Whether a command ends the script for the message it runs on.
pub(super) fn ends(c: &Command) -> bool {
    matches!(c.name.as_str(), "stop" | "error" | "return")
}
/// Whether something in `commands` may keep what follows them from running.
pub(super) fn may_end(commands: &[Command]) -> bool {
    commands.iter().any(|c| {
        ends(c) || c.name == "break" || c.block.as_ref().is_some_and(|block| may_end(block))
    })
}

#[cfg(test)]
mod tests {
    use crate::sync::sieve_parse::{check, read};

    fn error(script: &str, server: &[&str]) -> Option<String> {
        let server: Vec<String> = server.iter().map(|s| s.to_string()).collect();
        check(&format!("require \"ihave\";\n{script}"), &server)
            .err()
            .map(|e| format!("{e:#}"))
    }
    fn passes(script: &str) {
        // Whatever the server has, or without its saying.
        for server in [&[][..], &["ihave"], &["ihave", "fileinto", "copy", "body"]] {
            assert_eq!(error(script, server), None, "{script} on {server:?}");
        }
    }
    fn refused(script: &str, why: &str) {
        for server in [&[][..], &["ihave"], &["ihave", "fileinto", "copy", "body"]] {
            let e = error(script, server).unwrap_or_else(|| panic!("passed: {script}"));
            assert!(e.starts_with("Line ") && e.contains(why), "{script}: {e}");
        }
    }

    #[test]
    fn an_extension_found_needs_no_require() {
        passes("if ihave \"fileinto\" { fileinto \"A\"; } else { keep; }");
        passes("if ihave [\"FileInto\", \"copy\"] { fileinto :copy \"A\"; }");
        passes("if not ihave \"fileinto\" { keep; } else { fileinto \"A\"; }");
        passes("if not ihave \"fileinto\" { keep; } elsif true { fileinto \"A\"; }");
        // In the same test, left to right.
        passes("if allof (ihave \"body\", body :contains \"x\") { discard; }");
        passes("if anyof (not ihave \"body\", body :contains \"x\") { discard; }");
        passes("if not anyof (not ihave \"body\", not body :contains \"x\") { discard; }");
        // Down in blocks, and by a comparator's name.
        passes("if ihave \"fileinto\" { if true { if size :over 1 { fileinto \"A\"; } } }");
        passes(
            "if ihave \"comparator-i;ascii-numeric\" { if header :comparator \"i;ascii-numeric\" \"x\" \"5\" { discard; } }",
        );
        // Whatever the script made of what it found (§4, 1).
        passes("if ihave \"fileinto\" { } if header \"x\" \"y\" { fileinto \"A\"; }");
        // The guard §5's `error` is for.
        passes("if not ihave \"fileinto\" { error \"No folders here.\"; } fileinto \"A\";");
    }

    #[test]
    fn uses_no_ihave_covers_are_mistakes() {
        for script in [
            "fileinto \"A\";",
            "fileinto \"A\"; if ihave \"fileinto\" { keep; }",
            "if ihave \"fileinto\" { keep; } else { fileinto \"A\"; }",
            "if ihave \"fileinto\" { keep; } elsif true { fileinto \"A\"; }",
            "if not ihave \"fileinto\" { fileinto \"A\"; }",
            // Another extension's, and one of several where they all lead out.
            "if ihave \"body\" { fileinto \"A\"; }",
            "if ihave \"fileinto\" { stop; } fileinto \"A\";",
        ] {
            refused(script, "“fileinto”");
        }
        refused(
            "if allof (body :contains \"x\", ihave \"body\") { discard; }",
            "“body”",
        );
        refused(
            "if anyof (ihave \"body\", body :contains \"x\") { discard; }",
            "“body”",
        );
        let e = error(
            "if ihave \"fileinto\" {\n  keep;\n} else {\n  fileinto \"A\";\n}",
            &[],
        );
        assert!(e.unwrap().starts_with("Line 5: "));
        // `ihave` and `error` need the extension themselves.
        for script in ["if ihave \"ihave\" { keep; }", "error \"x\";"] {
            let e = format!("{:#}", check(script, &[]).unwrap_err());
            assert!(e.contains("“ihave”"), "{e}");
        }
    }

    /// §4: extensions that change how the script is read fail the test, and
    /// so does a list with one of them; required, they're simply there.
    #[test]
    fn ihave_never_turns_on_variables() {
        refused("if ihave \"variables\" { set \"a\" \"b\"; }", "“variables”");
        refused(
            "if ihave [\"fileinto\", \"encoded-character\"] { fileinto \"A\"; }",
            "“fileinto”",
        );
        check(
            "require [\"ihave\", \"variables\"]; if ihave [\"variables\", \"fileinto\"] { set \"a\" \"b\"; fileinto \"A\"; }",
            &[],
        )
        .unwrap();
    }

    /// A use every message gets to fails on a server without the extension.
    #[test]
    fn a_server_without_the_extension_is_told_of() {
        let lacking = &["ihave", "copy"][..];
        for script in [
            "if ihave \"fileinto\" { fileinto \"A\"; } fileinto \"B\";",
            "if anyof (ihave \"fileinto\", ihave \"copy\") { fileinto \"A\"; }",
        ] {
            let e = error(script, lacking).unwrap();
            assert!(e.contains("server doesn't have the “fileinto”"), "{e}");
            assert_eq!(error(script, &["ihave", "copy", "fileinto"]), None);
        }
    }

    #[test]
    fn ihave_and_error_take_strings_alone() {
        for script in [
            "if ihave { keep; }",
            "if ihave [] { keep; }",
            "if ihave :is \"fileinto\" { keep; }",
            "if ihave \"${name}\" { keep; }",
            "if ihave \"a\" \"b\" { keep; }",
        ] {
            refused(script, "“ihave” takes");
        }
        passes("if true { error \"Kein Umschlag für „Post“.\"; }");
        passes("error text:\nTwo\nlines\n.\n;");
        for script in [
            "error;",
            "error 5;",
            "error [\"a\", \"b\"];",
            "error :x \"a\";",
        ] {
            refused(script, "“error” takes");
        }
    }

    /// What depends on `ihave`, or gives up with `error`, isn't a rule.
    #[test]
    fn scripts_asking_what_there_is_arent_rules() {
        for (script, left_out) in [
            ("if ihave \"fileinto\" { discard; }", 1),
            ("if not ihave \"fileinto\" { discard; }", 1),
            (
                "if allof (ihave \"fileinto\", header :is \"subject\" \"x\") { discard; }",
                1,
            ),
            (
                "if anyof (header :is \"subject\" \"x\", ihave \"fileinto\") { discard; }",
                1,
            ),
            (
                "if header :is \"subject\" \"x\" { discard; error \"x\"; }",
                1,
            ),
            // The other branches run only where it isn't there.
            (
                "if ihave \"fileinto\" { keep; } elsif header :is \"subject\" \"x\" { discard; } else { keep; }",
                3,
            ),
            // Nothing after it runs.
            (
                "error \"x\"; if header :is \"subject\" \"x\" { discard; }",
                2,
            ),
        ] {
            let read = read(script).unwrap();
            assert!(read.filters.rules.is_empty(), "{script}");
            assert_eq!(read.left_out, left_out, "{script}");
        }
    }
}
