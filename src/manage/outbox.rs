//! The Outbox: messages sent while their server couldn't be reached.
//!
//! Sending a message offline (no network, the server down, a connection
//! that dropped before the server took it) doesn't hand it back to its
//! composer to try again by hand: it goes to the Outbox, saved with the
//! drafts (`Draft::outbox`), and is sent as soon as a connection lets it,
//! however long that takes, and whether Picacho is open (the window's
//! timer, and at once when one of the account's checks gets through) or
//! only running in the background (`background::send_due`).
//!
//! It is a draft due to be sent now (`send_at` is when it was put in the
//! Outbox), so it goes the way Send Later's do: the window and the
//! background monitor never both send it (`Backend::send_scheduled`), it
//! isn't sent while it is open in a composer, and it waits while its
//! account can't sign in. A try that fails for want of a connection is
//! counted and tried again a little later each time (`retry_after`); one
//! the server refuses (a recipient it won't take, a message too large)
//! stops it, saying why (`send_error`), until it is fixed and sent again.
//!
//! Until it goes, it can be opened and changed (sending it from its
//! composer puts it back in the Outbox if still offline), sent again at
//! once, moved back to Drafts, or deleted.
use super::*;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// The most of a reason a waiting message keeps.
const REASON_TEXT: usize = 300;

/// A message waiting in the Outbox: since when, and how its tries went.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outboxed {
    /// When it was put in the Outbox (seconds since the epoch).
    pub queued: i64,
    /// Tries since, that couldn't reach the server.
    pub attempts: u32,
    /// When it was last tried; 0 before any.
    pub last_try: i64,
    /// Why the last try didn't go (no connection, the server away).
    pub waiting: String,
}

/// Where a message in the Outbox stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// Waiting for a connection; why the last try didn't go, if tried.
    Waiting(Option<String>),
    /// The server refused it: it waits to be fixed and sent again.
    Failed(String),
}

/// Where `d` stands, if it is in the Outbox.
pub fn status(d: &Draft) -> Option<Status> {
    let o = d.outbox.as_ref()?;
    Some(if !d.send_error.is_empty() {
        Status::Failed(d.send_error.clone())
    } else if o.attempts > 0 && !o.waiting.is_empty() {
        Status::Waiting(Some(o.waiting.clone()))
    } else {
        Status::Waiting(None)
    })
}

/// `d` put in the Outbox at `now`, `reason` being why it couldn't go.
pub fn put_in(d: &mut Draft, reason: &str, now: i64) {
    let mut o = d.outbox.take().unwrap_or(Outboxed {
        queued: now,
        ..Outboxed::default()
    });
    o.attempts = o.attempts.saturating_add(1);
    o.last_try = now;
    o.waiting = short(reason);
    d.outbox = Some(o);
    d.send_at = Some(now);
    d.send_error.clear();
}

/// `d` back in Drafts: sent only when sent again.
pub fn take_out(d: &mut Draft) {
    d.outbox = None;
    d.send_at = None;
    d.send_error.clear();
}

/// `d`, failed or waiting, to be tried again now.
pub fn retry(d: &mut Draft, now: i64) {
    if d.outbox.is_some() {
        d.send_at = Some(now);
        d.send_error.clear();
    }
}

/// How long after its `attempts`-th try that couldn't reach the server a
/// message is tried again: soon at first, then less often, at most every
/// quarter hour. A check of its account getting through tries it at once.
pub fn retry_after(attempts: u32) -> Duration {
    Duration::from_secs(match attempts {
        0 | 1 => 60,
        2 => 2 * 60,
        3 => 5 * 60,
        4 => 10 * 60,
        _ => 15 * 60,
    })
}

fn short(reason: &str) -> String {
    let line = reason.lines().next().unwrap_or_default().trim();
    match line.char_indices().nth(REASON_TEXT) {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line.to_owned(),
    }
}

/// The messages in the Outbox, every account's, oldest first.
pub fn list(store: &Store) -> Result<Vec<Draft>> {
    let mut drafts: Vec<Draft> = store
        .scheduled_drafts()?
        .into_iter()
        .filter(|d| d.outbox.is_some())
        .collect();
    drafts.sort_by_key(|d| d.outbox.as_ref().map_or(0, |o| o.queued));
    Ok(drafts)
}

impl Backend {
    /// Changes draft `id` as `change` says, if it is still here (not sent
    /// or discarded meanwhile). Whether it was.
    fn change_outboxed(&self, id: &str, change: impl FnOnce(&mut Draft)) -> Result<bool> {
        let Some(mut d) = self.store.draft(id)? else {
            return Ok(false);
        };
        change(&mut d);
        self.store.update_draft(&d)
    }
    /// A try at sending `id` from the Outbox couldn't reach the server:
    /// counted, with why, and tried again later.
    pub fn outbox_deferred(&self, id: &str, reason: &str) {
        let now = chrono::Utc::now().timestamp();
        let _ = self.change_outboxed(id, |d| {
            if d.outbox.is_some() {
                put_in(d, reason, now);
            }
        });
    }
    /// Sends `id` from the Outbox again at the next chance: a failed one
    /// is tried once more.
    pub fn outbox_retry(&self, id: &str) -> Result<bool> {
        let now = chrono::Utc::now().timestamp();
        self.change_outboxed(id, |d| retry(d, now))
    }
    /// Moves `id` from the Outbox back to Drafts.
    pub fn outbox_release(&self, id: &str) -> Result<bool> {
        self.change_outboxed(id, take_out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_waits_counts_its_tries_and_can_go_back_to_drafts() {
        let mut d = Draft {
            id: "d".into(),
            ..Draft::default()
        };
        assert_eq!(status(&d), None);
        put_in(&mut d, "no route to host\nmore", 100);
        assert_eq!(d.send_at, Some(100));
        assert_eq!(
            status(&d),
            Some(Status::Waiting(Some("no route to host".into())))
        );
        // Tried again later: when it was put there stays.
        put_in(&mut d, "timed out", 200);
        let o = d.outbox.clone().unwrap();
        assert_eq!((o.queued, o.attempts, o.last_try), (100, 2, 200));
        assert_eq!(d.send_at, Some(200));
        // Refused: it stops until sent again.
        d.send_error = "550 no such user".into();
        assert_eq!(status(&d), Some(Status::Failed("550 no such user".into())));
        retry(&mut d, 300);
        assert!(d.send_error.is_empty());
        assert_eq!(d.send_at, Some(300));
        take_out(&mut d);
        assert!(d.outbox.is_none() && d.send_at.is_none());
        // A draft not in the Outbox isn't scheduled by retrying it.
        retry(&mut d, 400);
        assert!(d.send_at.is_none());
    }

    #[test]
    fn tries_come_less_often() {
        let waits: Vec<Duration> = (1..8).map(retry_after).collect();
        assert!(waits.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(retry_after(100), Duration::from_secs(15 * 60));
    }

    #[test]
    fn the_outbox_lists_only_its_own() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-outbox-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&dir)?;
        let mut waiting = Draft {
            id: "w".into(),
            account: "a".into(),
            ..Draft::default()
        };
        put_in(&mut waiting, "offline", 10);
        let scheduled = Draft {
            id: "s".into(),
            account: "a".into(),
            send_at: Some(5),
            ..Draft::default()
        };
        store.save_draft(&waiting)?;
        store.save_draft(&scheduled)?;
        let listed: Vec<String> = list(&store)?.into_iter().map(|d| d.id).collect();
        assert_eq!(listed, ["w"]);
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }
}
