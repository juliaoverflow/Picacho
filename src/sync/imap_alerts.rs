//! `[ALERT]`s IMAP servers send (RFC 9051 §7.1: their text must be shown to
//! the person), noted wherever they come: the greeting, signing in, any
//! command's replies, IDLE. They wait here by account, so one sent just
//! before a connection fails isn't lost with it, until
//! `Backend::tell_alerts` takes them.
use std::{collections::HashMap, sync::Mutex};

/// The most alerts waiting for one account.
const MAX_WAITING: usize = 16;
/// The most characters of an alert that are shown.
const MAX_TEXT: usize = 1000;

static WAITING: Mutex<Option<HashMap<String, Vec<String>>>> = Mutex::new(None);

/// Notes the alert `response` (one whole response, or a greeting) carries
/// for `account`, if any. Without an account, nobody would be told.
pub(crate) fn note(account: &str, response: &[u8]) {
    if account.is_empty() {
        return;
    }
    let Some(text) = alert(response) else { return };
    let mut waiting = WAITING.lock().unwrap_or_else(|e| e.into_inner());
    let list = waiting
        .get_or_insert_default()
        .entry(account.to_owned())
        .or_default();
    if list.len() < MAX_WAITING && !list.contains(&text) {
        list.push(text);
    }
}
/// Takes the alerts waiting for `account`, oldest first.
pub(crate) fn take(account: &str) -> Vec<String> {
    WAITING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
        .and_then(|w| w.remove(account))
        .unwrap_or_default()
}
/// The text of a status response's `[ALERT]`: `* OK [ALERT] …`, or a tagged
/// one. Nothing in other data (a message quoting one) is taken for it.
fn alert(response: &[u8]) -> Option<String> {
    let line = response.split(|b| *b == b'\n').next()?;
    let line = String::from_utf8_lossy(line);
    let mut words = line.splitn(4, ' ');
    let (_tag, status, code) = (words.next()?, words.next()?, words.next()?);
    let is = |word: &str, wanted: &[&str]| wanted.iter().any(|w| word.eq_ignore_ascii_case(w));
    if !is(status, &["OK", "NO", "BAD", "BYE", "PREAUTH"]) || !is(code, &["[ALERT]"]) {
        return None;
    }
    Some(super::health::clip(words.next()?, MAX_TEXT)).filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alerts_are_status_responses() {
        for (response, text) in [
            (&b"* OK [ALERT] Down at 18:00\r\n"[..], "Down at 18:00"),
            (b"* BYE [alert] Going down\r\n", "Going down"),
            (
                b"a3 NO [ALERT] Use an app password\r\n",
                "Use an app password",
            ),
        ] {
            assert_eq!(alert(response).as_deref(), Some(text));
        }
        for other in [
            &b"* OK [ALERT]\r\n"[..],
            b"* OK Still here\r\n",
            b"* OK [READ-ONLY] [ALERT] no\r\n",
            b"* 1 FETCH (BODY[] {20}\r\n* OK [ALERT] quoted\r\n)\r\n",
        ] {
            assert_eq!(alert(other), None);
        }
    }
    #[test]
    fn alerts_wait_once_each() {
        note("alerts-test", b"* OK [ALERT] One\r\n");
        note("alerts-test", b"* OK [ALERT] One\r\n");
        note("alerts-test", b"* NO [ALERT] Two\r\n");
        note("", b"* NO [ALERT] Nobody\r\n");
        assert_eq!(take("alerts-test"), ["One", "Two"]);
        assert!(take("alerts-test").is_empty());
    }
}
