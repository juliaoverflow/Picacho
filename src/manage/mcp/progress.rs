//! A tool call's steps as MCP's `notifications/progress`, for a call that
//! asked for them (`_meta.progressToken`): the session's progress frames
//! (`automation::Progress`) told as they come.
//!
//! MCP wants each notification's `progress` above the last. A check's
//! accounts are `done` of `total`; every other step (started, still
//! working) moves the count a part of the way to the next account, never
//! reaching it (`k + 1 - 1/(n + 1)` after `n` such steps since account
//! `k`), so the count only grows and stays a count of accounts done. Each
//! still-working step keeps a client that waits on progress waiting.
use super::jsonrpc::Outgoing;
use crate::manage::automation::{self, Progress, Stage, SyncOutcome};
use serde_json::{Value, json};

/// The longest progress token kept, in bytes, as text.
pub const MAX_TOKEN: usize = 256;
/// The most of an account's address told, in characters.
const MAX_ACCOUNT_CHARS: usize = 320;

/// The token `value` is, if it can be one: text (at most `MAX_TOKEN`
/// bytes) or a whole number.
pub fn token(value: &Value) -> Option<Value> {
    match value {
        Value::String(s) if s.len() <= MAX_TOKEN => Some(value.clone()),
        Value::Number(n) if n.is_i64() || n.is_u64() => Some(value.clone()),
        _ => None,
    }
}

/// One call's steps told so far.
#[derive(Debug)]
pub struct Tracker {
    token: Value,
    /// Whether notifications carry a `message` (MCP 2025-03-26 on).
    messages: bool,
    /// The last `progress` told.
    last: Option<f64>,
    /// Accounts done, as the last account step said.
    done: u32,
    /// How many accounts, once a step said.
    total: Option<u32>,
    /// Other steps since the last account.
    beats: u32,
}

impl Tracker {
    pub fn new(token: Value, messages: bool) -> Self {
        Self {
            token,
            messages,
            last: None,
            done: 0,
            total: None,
            beats: 0,
        }
    }

    /// The notification telling `step`, unless it wouldn't move the count
    /// on (a step out of order).
    pub fn step(&mut self, step: &Progress) -> Option<Outgoing> {
        // What the step would make of the count, kept only once told.
        let (mut done, mut total, mut beats) = (self.done, self.total, self.beats);
        let (progress, message) = match step.stage {
            Stage::Account => {
                done = step.done.unwrap_or(done.saturating_add(1));
                total = step.total.or(total);
                beats = 0;
                let message = match &step.account {
                    Some(account) => format!(
                        "Checked {} ({})",
                        automation::clean(&account.email)
                            .chars()
                            .take(MAX_ACCOUNT_CHARS)
                            .collect::<String>(),
                        outcome(&account.outcome)
                    ),
                    None => "Checked an account".to_owned(),
                };
                (f64::from(done), message)
            }
            Stage::Started if self.last.is_none() => (0.0, "Started".to_owned()),
            Stage::Started | Stage::Working | Stage::Other => {
                beats = beats.saturating_add(1);
                let part = 1.0 - 1.0 / (f64::from(beats) + 1.0);
                let seconds = step.elapsed_ms / 1000;
                (f64::from(done) + part, format!("Working ({seconds} s)"))
            }
        };
        if self.last.is_some_and(|last| progress <= last) {
            return None;
        }
        self.last = Some(progress);
        (self.done, self.total, self.beats) = (done, total, beats);
        let mut params = json!({
            "progressToken": self.token,
            "progress": progress,
        });
        if self.messages {
            params["message"] = message.into();
        }
        // Only while the count is within it: past the last account, the
        // answer is being written.
        if let Some(total) = self.total.filter(|t| progress <= f64::from(*t)) {
            params["total"] = total.into();
        }
        Some(Outgoing::Notification {
            method: "notifications/progress",
            params,
        })
    }
}

/// What came of checking an account, in a few words.
fn outcome(outcome: &SyncOutcome) -> String {
    match outcome {
        SyncOutcome::Checked { new: 0 } => "nothing new".to_owned(),
        SyncOutcome::Checked { new: 1 } => "1 new message".to_owned(),
        SyncOutcome::Checked { new } => format!("{new} new messages"),
        SyncOutcome::Failed { .. } => "failed".to_owned(),
        SyncOutcome::Skipped { .. } => "skipped".to_owned(),
    }
}

#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
