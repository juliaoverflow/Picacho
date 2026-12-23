//! Linux and BSD: the unread count on Picacho's icon in docks and task
//! managers (KDE Plasma's, Dash to Dock and Ubuntu's dock, Latte,
//! Plank…), told with the `com.canonical.Unity.LauncherEntry` signal they
//! all listen for, which names Picacho by its desktop entry.
//!
//! A thread of its own keeps one session-bus connection for the process's
//! life (Plasma drops a count once the connection that sent it is gone),
//! sends only the latest count when several come together, and never holds
//! up the caller. The connection is made the first time a count is sent,
//! and tried again with a later count, at most once a minute, after failing
//! (no session bus).
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::time::Duration;
use web_time::Instant;
use zbus::zvariant::Value;

const INTERFACE: &str = "com.canonical.Unity.LauncherEntry";
const PATH: &str = "/tech/pinal/picacho/LauncherEntry";
/// How long after failing to reach the session bus it is tried again.
const RETRY: Duration = Duration::from_secs(60);
/// How long quitting waits for the count to be cleared.
const CLEAR_WAIT: Duration = Duration::from_millis(500);

enum Message {
    Show(usize),
    /// Answered once every count before it was sent.
    Flush(SyncSender<()>),
}

static WORKER: Mutex<Option<Sender<Message>>> = Mutex::new(None);

/// Shows `count` on Picacho's launcher icon (none: no count). From any
/// thread; returns at once.
pub(super) fn show(count: usize) {
    let mut worker = WORKER.lock().unwrap_or_else(|e| e.into_inner());
    if worker.is_none() {
        let (tx, rx) = mpsc::channel();
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-badge".into())
            .spawn(move || run(rx));
        if spawned.is_err() {
            return;
        }
        *worker = Some(tx);
    }
    if let Some(tx) = worker.as_ref()
        && tx.send(Message::Show(count)).is_err()
    {
        *worker = None;
    }
}

/// Clears the count and waits (briefly) until it's sent, as Picacho quits
/// for good. Nothing to do if no count was ever sent.
pub(super) fn clear_now() {
    let Some(tx) = WORKER.lock().unwrap_or_else(|e| e.into_inner()).clone() else {
        return;
    };
    let (done, flushed) = mpsc::sync_channel(1);
    if tx.send(Message::Show(0)).is_ok() && tx.send(Message::Flush(done)).is_ok() {
        let _ = flushed.recv_timeout(CLEAR_WAIT);
    }
}

/// The desktop entry docks know Picacho by: the Flatpak's (beta builds
/// have an ID of their own), else Picacho's.
fn app_uri() -> String {
    let id = std::env::var("FLATPAK_ID")
        .ok()
        .filter(|id| valid_id(id))
        .unwrap_or_else(|| crate::display::desktop::APP_ID.to_owned());
    format!("application://{id}.desktop")
}

/// A desktop entry ID as the specification allows (reverse DNS: letters,
/// digits, `.`, `_` and `-`), so nothing else is sent in its place.
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 255
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn run(rx: Receiver<Message>) {
    let uri = app_uri();
    let mut connection: Option<zbus::blocking::Connection> = None;
    let mut failed_at: Option<Instant> = None;
    // A count that couldn't be sent yet (no bus): tried again with the
    // next message, no sooner than `RETRY` after failing.
    let mut unsent: Option<usize> = None;
    while let Ok(first) = rx.recv() {
        // Only the latest of the counts waiting is sent.
        let mut flushes = Vec::new();
        for message in std::iter::once(first).chain(rx.try_iter()) {
            match message {
                Message::Show(count) => unsent = Some(count),
                Message::Flush(done) => flushes.push(done),
            }
        }
        if let Some(count) = unsent {
            if connection.is_none() && failed_at.is_none_or(|at| at.elapsed() >= RETRY) {
                match zbus::blocking::Connection::session() {
                    Ok(made) => {
                        connection = Some(made);
                        failed_at = None;
                    }
                    Err(e) => {
                        if failed_at.is_none() {
                            eprintln!("Picacho: no unread count in the dock (session bus): {e}");
                        }
                        failed_at = Some(Instant::now());
                    }
                }
            }
            if let Some(bus) = &connection {
                match send(bus, &uri, count) {
                    Ok(()) => unsent = None,
                    Err(e) => {
                        eprintln!("Picacho: the unread count couldn't be sent to the dock: {e}");
                        // Made again next time.
                        connection = None;
                        failed_at = Some(Instant::now());
                    }
                }
            }
        }
        for done in flushes {
            let _ = done.try_send(());
        }
    }
}

/// `Update(app_uri, {count, count-visible})`, broadcast.
fn send(bus: &zbus::blocking::Connection, uri: &str, count: usize) -> zbus::Result<()> {
    let properties: HashMap<&str, Value> = HashMap::from([
        (
            "count",
            Value::I64(i64::try_from(count).unwrap_or(i64::MAX)),
        ),
        ("count-visible", Value::Bool(count > 0)),
    ]);
    bus.emit_signal(None::<&str>, PATH, INTERFACE, "Update", &(uri, properties))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_desktop_entry_ids_are_sent() {
        assert!(valid_id("tech.pinal.picacho"));
        assert!(valid_id("tech.pinal.picacho.beta"));
        assert!(!valid_id(""));
        assert!(!valid_id("tech/pinal"));
        assert!(!valid_id("a b"));
        assert!(!valid_id(&"a".repeat(256)));
    }
}
