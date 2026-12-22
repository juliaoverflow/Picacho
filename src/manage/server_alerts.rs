//! Tells the person what their IMAP server marks as an alert
//! (`sync::imap_alerts`; RFC 9051 §7.1 has it shown).
use super::*;

/// An alert said again within this long isn't told again: servers repeat
/// theirs at each sign-in.
const TOLD_FOR: i64 = 24 * 60 * 60;
/// The most alerts remembered for an account.
const MOST_TOLD: usize = 32;

/// Held while the alerts told are read and written back.
static TELLING: Mutex<()> = Mutex::new(());

impl Backend {
    /// Shows the alerts `a`'s server sent since last asked, even where its
    /// notifications of new mail are off.
    pub(super) fn tell_alerts(&self, a: &Account) {
        let Some(hear) = self.proton_notice.lock().unwrap().clone() else {
            return;
        };
        let mut alerts = crate::sync::imap_alerts::take(&a.id);
        if alerts.is_empty() {
            return;
        }
        {
            let _telling = TELLING.lock().unwrap_or_else(|e| e.into_inner());
            let key = format!("server_alerts:{}", a.id);
            let now = chrono::Utc::now().timestamp();
            let mut told: Vec<(i64, String)> = self
                .store
                .preference(&key)
                .and_then(|j| serde_json::from_str(&j).ok())
                .unwrap_or_default();
            told.retain(|(at, _)| (now - TOLD_FOR..=now).contains(at));
            alerts.retain(|t| !told.iter().any(|(_, before)| before == t));
            if alerts.is_empty() {
                return;
            }
            told.extend(alerts.iter().map(|t| (now, t.clone())));
            told.drain(..told.len().saturating_sub(MOST_TOLD));
            if let Ok(json) = serde_json::to_string(&told) {
                let _ = self.store.set_preference(&key, &json);
            }
        }
        let mut shown = a.clone();
        shown.sync.notify = true;
        // Together: a notice replaces the one before with the same title.
        hear(
            &shown,
            t!("manage-connection-message-from-your-mail-server"),
            &alerts.join("\n"),
        );
    }
}
