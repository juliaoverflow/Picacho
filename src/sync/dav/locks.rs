//! The write locks this computer holds (RFC 4918 §6, §9.10), by the
//! resource's URL. Every request to a resource held here submits its lock
//! token (`If: <url> (<token>)`, §10.4), so the holder's own writes to it
//! aren't refused as another's would be (423 Locked); whatever writes it
//! (an edit, an attachment, a delete) needs to know nothing of the lock.
//!
//! Locks are taken by `Client::lock` and kept here by `hold`; `forget`
//! takes one out before it is unlocked, so no request starts with a token
//! the server is about to forget. A request whose token the server no
//! longer knows (the lock timed out) is sent again without it
//! (`Client::send`), and the token forgotten.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Instant;

/// The most locks held at once: an editor holds one; past this, the oldest
/// is let go of here (the server's timeout ends it there).
const MOST: usize = 32;
/// The longest lock token taken: they are URIs (`urn:uuid:…`,
/// `opaquelocktoken:…`), far shorter.
const LONGEST_TOKEN: usize = 512;

struct Held {
    token: String,
    since: Instant,
}

static HELD: LazyLock<Mutex<HashMap<String, Held>>> = LazyLock::new(Default::default);

fn held_locks() -> std::sync::MutexGuard<'static, HashMap<String, Held>> {
    HELD.lock().unwrap_or_else(|e| e.into_inner())
}

/// A resource's URL as locks are kept by: without its query (a managed
/// attachment's `?action=…` is a request to the event itself, RFC 8607
/// §3.3) or fragment.
pub(super) fn key(url: &url::Url) -> String {
    let mut url = url.clone();
    url.set_query(None);
    url.set_fragment(None);
    url.to_string()
}

/// Whether `token` can be a lock token (a URI, RFC 4918 §6.5) that is
/// safe in the `If` and `Lock-Token` headers: visible ASCII without the
/// characters that end a token or list there.
pub fn is_token(token: &str) -> bool {
    !token.is_empty()
        && token.len() <= LONGEST_TOKEN
        && token.contains(':')
        && token
            .bytes()
            .all(|b| b.is_ascii_graphic() && !b"<>()[]\"\\".contains(&b))
}

/// Keeps the lock `token` on `url`, so requests to it submit it.
pub fn hold(url: &url::Url, token: &str) {
    if !is_token(token) {
        return;
    }
    let mut held = held_locks();
    if held.len() >= MOST
        && !held.contains_key(&key(url))
        && let Some(oldest) = held
            .iter()
            .min_by_key(|(_, h)| h.since)
            .map(|(k, _)| k.clone())
    {
        held.remove(&oldest);
    }
    held.insert(
        key(url),
        Held {
            token: token.to_owned(),
            since: Instant::now(),
        },
    );
}

/// The lock held on `url`: the resource it is on, and its token.
pub(crate) fn held(url: &url::Url) -> Option<(String, String)> {
    let at = key(url);
    let token = held_locks().get(&at)?.token.clone();
    Some((at, token))
}

/// Stops submitting the lock `token` on `url`: before it is unlocked, or
/// once the server says it no longer knows it. A lock taken again
/// meanwhile (another token) stays.
pub fn forget(url: &url::Url, token: &str) {
    let mut held = held_locks();
    let at = key(url);
    if held.get(&at).is_some_and(|h| h.token == token) {
        held.remove(&at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_kept_by_resource() {
        let event = url::Url::parse("https://dav.example/cal/home/locks-e.ics").unwrap();
        let attach =
            url::Url::parse("https://dav.example/cal/home/locks-e.ics?action=attachment-add")
                .unwrap();
        assert!(held(&event).is_none());
        hold(&event, "urn:uuid:1");
        assert_eq!(
            held(&attach),
            Some((event.to_string(), "urn:uuid:1".to_owned()))
        );
        forget(&event, "urn:uuid:other");
        assert!(held(&event).is_some(), "another token is another lock");
        forget(&event, "urn:uuid:1");
        assert!(held(&event).is_none());
        hold(&event, "urn:uuid:2");
        hold(&event, "urn:uuid:3");
        assert_eq!(held(&event).map(|(_, t)| t).as_deref(), Some("urn:uuid:3"));
    }

    #[test]
    fn only_tokens_safe_in_headers_are_held() {
        assert!(is_token("urn:uuid:e71d4fae-5dec-22d6-fea5-00a0c91e6be4"));
        assert!(is_token(
            "opaquelocktoken:f81d4fae-7dec-11d0-a765-00a0c91e6bf6"
        ));
        for bad in [
            "",
            "no-scheme",
            "urn:a>b",
            "urn:a b",
            "urn:a\r\nX-Evil: 1",
            "urn:(a)",
            &format!("urn:{}", "x".repeat(600)),
        ] {
            assert!(!is_token(bad), "{bad:?}");
        }
        let at = url::Url::parse("https://dav.example/locks-bad.ics").unwrap();
        hold(&at, "urn:a>b");
        assert!(held(&at).is_none());
    }
}
