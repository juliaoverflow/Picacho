//! Risky changes confirmed with the person before they're done.
//!
//! Tool annotations only hint at what a tool does; a client may act on
//! them or not. So the server itself asks the person, through the client
//! (MCP's elicitation, `elicitation/create`, 2025-06-18 on), before a
//! change that can't be taken back or reaches far (`risk`): deleting or
//! rewriting a draft, moving mail to Trash or Junk, changing an event,
//! saving over a file, and any triage of `BULK` messages or more. A dry run
//! is never confirmed, nor is a change that only adds (a new draft, event
//! or task) or that Picacho's undo token takes back one message at a time.
//!
//! Before asking, the change is checked as a dry run, so nobody is asked
//! to allow what Picacho would refuse anyway. The question says what
//! would be done in Picacho's words, never what mail says (no subjects or
//! senders), with what the agent named (a folder, a file) quoted and cut
//! short. The person allows it (`accept` with `confirm` true) or not
//! (`decline`, `cancel`, `confirm` false, no answer within
//! `CONFIRM_WITHIN`, the agent cancelling the call); anything but allowing
//! leaves the change undone, answered as a tool error (`declined`).
//!
//! Where the client can't be asked (it doesn't take elicitation, or speaks
//! an older MCP), `Confirm::Ask` lets the call through, leaving it to the
//! client's own confirmation (most ask before a destructive tool), and
//! `Confirm::Require` (`picacho mcp --require-confirmation`) refuses it
//! (`confirmation_required`).
use super::Version;
use crate::manage::automation::{self, Asked, Request};
use serde_json::{Map, Value, json};
use std::time::Duration;

/// Triage of this many messages or more at once is confirmed, whatever
/// it does.
pub const BULK: usize = 25;
/// How long the person has to answer before the change is left undone.
pub const CONFIRM_WITHIN: Duration = Duration::from_secs(5 * 60);
/// The most of anything the agent named shown in a question, in
/// characters.
const MAX_SHOWN: usize = 120;

/// What a call refused for want of confirmation says (`code`).
pub const DECLINED: &str = "declined";
pub const REQUIRED: &str = "confirmation_required";
/// What those refusals say to the model, in English as the tools'
/// descriptions are.
pub const DECLINED_MESSAGE: &str = "The person did not allow this change, so nothing was done. Don't ask again unless they say so.";
pub const REQUIRED_MESSAGE: &str = "This change needs the person's confirmation, and this MCP client can't ask for it (elicitation), so nothing was done. The person can make it in Picacho.";

/// What to do where a risky change can't be confirmed with the person.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Confirm {
    /// Ask where the client can; elsewhere leave it to the client.
    #[default]
    Ask,
    /// Ask where the client can; elsewhere refuse it.
    Require,
}

/// A change to confirm: the question for the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Risk {
    pub question: String,
}

/// `text` the agent gave, cleaned of control characters, quoted, at most
/// `MAX_SHOWN` characters.
fn shown(text: &str) -> String {
    let text = automation::clean(text.trim());
    let text = match text.char_indices().nth(MAX_SHOWN) {
        Some((cut, _)) => format!("{}\u{2026}", &text[..cut]),
        None => text,
    };
    format!("\u{201c}{text}\u{201d}")
}

/// `n` messages, in words.
fn messages(n: usize) -> String {
    if n == 1 {
        "1 message".to_owned()
    } else {
        format!("{n} messages")
    }
}

/// The distinct ids among `ids` (as Picacho counts them: trimmed).
fn distinct(ids: &[String]) -> usize {
    let mut seen: Vec<&str> = ids.iter().map(|id| id.trim()).collect();
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

/// Whether `to` names Trash or Junk: `triage::destination`'s keys, or a
/// server folder (`remote:NAME`, or its name) called so, as servers name
/// them in English (`Deleted Items`, `[Gmail]/Spam`, `INBOX.Trash`). Taken
/// broadly: asking once too often costs less than a folder missed.
fn throws_away(to: &str) -> bool {
    let to = to.trim().to_lowercase();
    ["trash", "junk", "spam", "deleted", "bin"]
        .iter()
        .any(|word| {
            to.split(|c: char| !c.is_alphanumeric())
                .any(|part| part == *word)
        })
}

/// The confirmation `asked` needs before it's done, if any.
pub fn risk(asked: &Asked) -> Option<Risk> {
    if asked.dry_run {
        return None;
    }
    let ask = |what: String| {
        Some(Risk {
            question: format!("An AI agent wants Picacho to {what}. Allow it?"),
        })
    };
    match &asked.request {
        Request::DraftDelete(draft) => ask(format!(
            "delete a draft (id {}), here and on its server. This can't be undone",
            shown(&draft.id)
        )),
        Request::DraftUpdate(draft) => {
            let mut fields = Vec::new();
            for (name, given) in [
                (
                    "recipients",
                    draft.to.is_some() || draft.cc.is_some() || draft.bcc.is_some(),
                ),
                ("subject", draft.subject.is_some()),
                ("text", draft.body.is_some()),
                ("attachments", draft.attachments.is_some()),
            ] {
                if given {
                    fields.push(name);
                }
            }
            let fields = if fields.is_empty() {
                "nothing".to_owned()
            } else {
                fields.join(", ")
            };
            ask(format!(
                "rewrite a draft (id {}): its {fields}. What it says now isn't kept",
                shown(&draft.id)
            ))
        }
        Request::MessageTrash(m) => ask(format!("move {} to Trash", messages(distinct(&m.ids)))),
        Request::MessageMove(m) if throws_away(&m.to) || distinct(&m.ids) >= BULK => ask(format!(
            "move {} to {}",
            messages(distinct(&m.ids)),
            shown(&m.to)
        )),
        Request::MessageArchive(m) if distinct(&m.ids) >= BULK => {
            ask(format!("archive {}", messages(distinct(&m.ids))))
        }
        Request::MessageMark(m) if distinct(&m.ids) >= BULK => {
            ask(format!("mark {}", messages(distinct(&m.ids))))
        }
        Request::MessageSnooze(m) if distinct(&m.ids) >= BULK => {
            ask(format!("snooze {}", messages(distinct(&m.ids))))
        }
        Request::AttachmentSave(save) if save.overwrite => ask(format!(
            "save an attachment over the file at {}, replacing it",
            shown(&save.out.to_string_lossy())
        )),
        Request::CalendarEventUpdate(event) => ask(format!(
            "change an event on your calendar (UID {}). Its server is changed too",
            shown(&event.uid)
        )),
        _ => None,
    }
}

/// Whether a client that said `capabilities` in `initialize` can be asked
/// to confirm, in protocol `version`: it takes elicitation (2025-06-18
/// on) in form mode (an empty `elicitation` is form mode alone).
pub fn can_ask(capabilities: Option<&Value>, version: Version) -> bool {
    if !version.has_elicitation() {
        return false;
    }
    match capabilities.and_then(|c| c.get("elicitation")) {
        Some(Value::Object(modes)) => modes.is_empty() || modes.contains_key("form"),
        _ => false,
    }
}

/// `elicitation/create`'s parameters asking `risk`, in protocol
/// `version`.
pub fn question(risk: &Risk, version: Version) -> Value {
    let mut params = json!({
        "message": risk.question,
        "requestedSchema": {
            "type": "object",
            "properties": {
                "confirm": {
                    "type": "boolean",
                    "title": "Allow",
                    "description": "Allow the AI agent to do this",
                    "default": false,
                },
            },
            "required": ["confirm"],
        },
    });
    if version.has_elicitation_modes() {
        params["mode"] = "form".into();
    }
    params
}

/// What the person answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Allowed,
    /// Declined, cancelled, or an answer that doesn't allow it.
    NotAllowed,
}

/// The person's answer in the client's `result` (`None`: the client
/// answered with an error).
pub fn answer(result: Option<&Value>) -> Answer {
    let Some(Value::Object(result)) = result else {
        return Answer::NotAllowed;
    };
    let allowed = result.get("action").and_then(Value::as_str) == Some("accept")
        && result
            .get("content")
            .and_then(Value::as_object)
            .and_then(|c: &Map<String, Value>| c.get("confirm"))
            == Some(&Value::Bool(true));
    if allowed {
        Answer::Allowed
    } else {
        Answer::NotAllowed
    }
}

#[cfg(test)]
#[path = "confirm_tests.rs"]
mod tests;
