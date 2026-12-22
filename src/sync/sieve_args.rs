//! The arguments of a Sieve command or test told apart (RFC 5228 §2.6):
//! tags with the value they take, and the positional ones after them.
use super::sieve_parse::{Arg, shown};
use anyhow::{Result, bail};
use std::collections::BTreeSet;

pub(super) struct Args<'a> {
    pub(super) tags: Vec<(&'a str, Option<&'a Arg>)>,
    pub(super) positional: Vec<&'a Arg>,
}
impl<'a> Args<'a> {
    /// `args`, where the tags in `valued` take the argument after them.
    pub(super) fn of(args: &'a [Arg], valued: &[&str]) -> Self {
        let mut out = Self {
            tags: Vec::new(),
            positional: Vec::new(),
        };
        let mut rest = args.iter().peekable();
        while let Some(arg) = rest.next() {
            match arg {
                Arg::Tag(tag) if valued.contains(&tag.as_str()) => out
                    .tags
                    .push((tag, rest.next_if(|a| !matches!(a, Arg::Tag(_))))),
                Arg::Tag(tag) => out.tags.push((tag, None)),
                other => out.positional.push(other),
            }
        }
        out
    }
    pub(super) fn has(&self, tag: &str) -> bool {
        self.tags.iter().any(|(t, _)| *t == tag)
    }
    /// Refuses a tag `command` has twice (RFC 5228 §2.6).
    pub(super) fn once(&self, command: &str) -> Result<()> {
        let mut seen = BTreeSet::new();
        match self.tags.iter().find(|(tag, _)| !seen.insert(*tag)) {
            Some((tag, _)) => doesnt_fit(command, tag),
            None => Ok(()),
        }
    }
}

/// `arg` where it is one string.
pub(super) fn one(arg: Option<&Arg>) -> Option<&str> {
    match arg {
        Some(Arg::Strings(list)) => match list.as_slice() {
            [text] => Some(text),
            _ => None,
        },
        _ => None,
    }
}

/// Whether what `text` stands for is known only as the script runs (RFC
/// 5229's variables) or by decoding it (RFC 5228 §2.4.2.4).
pub(super) fn is_dynamic(text: &str) -> bool {
    text.contains("${")
}

/// `:tag` isn't one `command` takes there.
pub(super) fn doesnt_fit(command: &str, tag: &str) -> Result<()> {
    bail!(t!(
        "sync-sieve-parse-argument-doesnt-fit",
        command = command,
        argument = format!(":{}", shown(tag))
    ))
}

/// Refuses `value`, given to `what`, unless it's one string that `valid`
/// takes; `example` is how one is written.
pub(super) fn check_value(
    what: &str,
    value: Option<&Arg>,
    example: &str,
    valid: impl Fn(&str) -> bool,
) -> Result<()> {
    if one(value).is_some_and(|text| is_dynamic(text) || valid(text)) {
        return Ok(());
    }
    bail!(t!(
        "sync-sieve-parse-write-it-like",
        argument = what,
        example = example
    ))
}
