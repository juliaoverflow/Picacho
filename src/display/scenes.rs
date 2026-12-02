//! Picacho's windows as scenes of their own, where the system shows them
//! that way: an iPad (multitasking, Stage Manager) shows each window in a
//! scene, which iOS may close and restore by itself (see `crate::ios::scenes`
//! and packaging/ios/main.m). A phone shows only the mail window, with
//! everything else inside it.
//!
//! The mail window remains the one that checks, sends and announces mail;
//! a message or a message being written opens in a window of its own drawing
//! from it, as on a computer. What the system needs of those windows is
//! kept here: which restored scene a window was opened for, and what would
//! show it again (a `SceneLink`: the message, or the draft). Both are
//! bounded, and forgotten as each window closes.
#![cfg_attr(not(target_os = "ios"), allow(dead_code))]

use std::{collections::HashMap, sync::Mutex};

/// Whether windows open in scenes of their own here (an iPad): a message
/// or a message being written may then open in a new window, though the
/// mail window shows the phone presentation. False elsewhere: a computer's
/// windows are no scenes, and a phone has only the one.
pub(crate) fn supported() -> bool {
    #[cfg(target_os = "ios")]
    {
        crate::ios::scenes::supported()
    }
    #[cfg(not(target_os = "ios"))]
    {
        false
    }
}

/// What a window shows, which shows it again when the system restores its
/// scene: a message kept here, or a draft (a message being written, saved
/// as it is written). Only ever read back from the system's record of
/// Picacho's own scenes, and checked as a link from anywhere would be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SceneLink {
    Message { account: String, id: String },
    Draft { account: String, id: String },
}

impl SceneLink {
    /// `picacho://scene/message?account=…&id=…` or `…/draft?…`.
    pub(crate) fn to_link(&self) -> String {
        let (kind, account, id) = match self {
            Self::Message { account, id } => ("message", account, id),
            Self::Draft { account, id } => ("draft", account, id),
        };
        let mut url = url::Url::parse("picacho://scene/").expect("a valid base");
        url.set_path(kind);
        url.query_pairs_mut()
            .append_pair("account", account)
            .append_pair("id", id);
        url.into()
    }

    /// The window `link` names, if it is a link `to_link` makes: no more
    /// than `MAX_LINK` long, on one line, naming an account and an id.
    pub(crate) fn parse(link: &str) -> Option<Self> {
        if link.is_empty() || link.len() > MAX_LINK || link.contains(['\n', '\r']) {
            return None;
        }
        let url = url::Url::parse(link).ok()?;
        if !url.scheme().eq_ignore_ascii_case("picacho")
            || !url
                .host_str()
                .is_some_and(|h| h.eq_ignore_ascii_case("scene"))
        {
            return None;
        }
        let mut account = None;
        let mut id = None;
        for (key, value) in url.query_pairs() {
            let slot = match &*key {
                "account" => &mut account,
                "id" => &mut id,
                _ => return None,
            };
            // Each once.
            if slot.replace(value.into_owned()).is_some() {
                return None;
            }
        }
        let (account, id) = (
            account.filter(|a| !a.is_empty())?,
            id.filter(|i| !i.is_empty())?,
        );
        match url.path().trim_matches('/') {
            "message" => Some(Self::Message { account, id }),
            "draft" => Some(Self::Draft { account, id }),
            _ => None,
        }
    }
}

/// A scene the system restored, asking for the window it showed: `link` is
/// what `link_of` said of that window, `token` the host's name for the
/// scene, which the window opened for it is remembered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Request {
    pub token: u64,
    pub link: String,
}

/// The most scenes waiting for their windows at once (the system restores
/// the scenes the person had open; more than this is no person's).
pub(crate) const MAX_REQUESTS: usize = 32;

/// The longest link kept for a window.
const MAX_LINK: usize = crate::display::launch::MAX_REQUEST;

/// Scenes waiting for the mail window to open their windows.
static REQUESTS: Mutex<Vec<Request>> = Mutex::new(Vec::new());
/// Tells the mail window a request is waiting.
static WAKE: Mutex<Option<futures::channel::mpsc::UnboundedSender<()>>> = Mutex::new(None);

/// Keeps `request` for the mail window and tells it. False (keeping
/// nothing) for a request with no scene, too long a link, or when too many
/// are waiting.
pub(crate) fn push(request: Request) -> bool {
    if request.token == 0 || request.link.len() > MAX_LINK {
        return false;
    }
    {
        let mut requests = REQUESTS.lock().unwrap_or_else(|e| e.into_inner());
        // The same scene asking again replaces what it asked.
        requests.retain(|r| r.token != request.token);
        if requests.len() >= MAX_REQUESTS {
            return false;
        }
        requests.push(request);
    }
    if let Some(wake) = WAKE.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = wake.unbounded_send(());
    }
    true
}

/// Requests from now on, for the mail window to `take_requests`. A window
/// opened later takes them over.
pub(crate) fn wakes() -> futures::channel::mpsc::UnboundedReceiver<()> {
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    *WAKE.lock().unwrap_or_else(|e| e.into_inner()) = Some(sender);
    receiver
}

/// The requests waiting, oldest first.
pub(crate) fn take_requests() -> Vec<Request> {
    std::mem::take(&mut *REQUESTS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The window restored scene `token` asked for won't open (its message is
/// gone, say): the system's scene goes rather than show nothing.
pub(crate) fn failed(token: u64) {
    #[cfg(target_os = "ios")]
    if token != 0 {
        crate::ios::scenes::failed(token);
    }
    #[cfg(not(target_os = "ios"))]
    let _ = token;
}

/// What is known of a window opened in a scene of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Shown {
    /// The restored scene it was opened for (0 for none).
    token: u64,
    /// What would show it again should the system restore its scene.
    link: Option<String>,
}

/// The most windows remembered: each is forgotten as it closes.
const MAX_WINDOWS: usize = 256;

/// By GPUI window id.
static WINDOWS: Mutex<Option<HashMap<u64, Shown>>> = Mutex::new(None);

/// Remembers the restored scene (`token`) `window` was opened for, if any,
/// and what would show it again (`link`, a `SceneLink`'s).
pub(crate) fn remember(window: gpui::WindowId, token: Option<u64>, link: Option<String>) {
    let link = link.filter(|l| !l.is_empty() && l.len() <= MAX_LINK);
    let mut windows = WINDOWS.lock().unwrap_or_else(|e| e.into_inner());
    let windows = windows.get_or_insert_with(HashMap::new);
    if windows.len() >= MAX_WINDOWS && !windows.contains_key(&window.as_u64()) {
        // Windows are forgotten as they close: this many means some
        // weren't. Nothing more is kept rather than growing without end.
        eprintln!("Picacho: too many windows remembered for their scenes");
        return;
    }
    windows.insert(
        window.as_u64(),
        Shown {
            token: token.unwrap_or(0),
            link,
        },
    );
}

/// Forgets a window that closed.
pub(crate) fn forget(window: gpui::WindowId) {
    if let Some(windows) = WINDOWS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        windows.remove(&window.as_u64());
    }
}

/// The restored scene `window` was opened for; 0 for none.
pub(crate) fn token_of(window: gpui::WindowId) -> u64 {
    WINDOWS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|w| w.get(&window.as_u64()))
        .map_or(0, |s| s.token)
}

/// What would show `window` again, if anything would.
pub(crate) fn link_of(window: gpui::WindowId) -> Option<String> {
    WINDOWS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()?
        .get(&window.as_u64())?
        .link
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The queue is the process's: one test drives it.
    #[test]
    fn requests_are_bounded_one_per_scene_and_wake_the_window() {
        use futures::StreamExt;
        let _ = take_requests();
        let mut wakes = wakes();
        assert!(!push(Request {
            token: 0,
            link: "picacho://widget/message?account=a&id=1".into()
        }));
        assert!(!push(Request {
            token: 1,
            link: "x".repeat(MAX_LINK + 1)
        }));
        assert!(push(Request {
            token: 1,
            link: "a".into()
        }));
        assert!(push(Request {
            token: 1,
            link: "b".into()
        }));
        assert_eq!(
            take_requests(),
            vec![Request {
                token: 1,
                link: "b".into()
            }]
        );
        assert!(futures::executor::block_on(wakes.next()).is_some());
        for token in 0..MAX_REQUESTS as u64 {
            assert!(push(Request {
                token: token + 10,
                link: String::new()
            }));
        }
        assert!(!push(Request {
            token: 999,
            link: String::new()
        }));
        // A scene already waiting may still change what it asks.
        assert!(push(Request {
            token: 10,
            link: "again".into()
        }));
        let taken = take_requests();
        assert_eq!(taken.len(), MAX_REQUESTS);
        assert_eq!(taken.last().map(|r| r.link.as_str()), Some("again"));
        assert!(take_requests().is_empty());
    }

    #[test]
    fn windows_are_remembered_until_they_close() {
        let window = gpui::WindowId::from(u64::MAX - 7);
        let link = SceneLink::Message {
            account: "acc 1".into(),
            id: "m/2?x".into(),
        }
        .to_link();
        remember(window, Some(5), Some(link.clone()));
        assert_eq!(token_of(window), 5);
        assert_eq!(link_of(window).as_deref(), Some(link.as_str()));
        // Too long a link isn't kept; the window still is.
        remember(window, None, Some("x".repeat(MAX_LINK + 1)));
        assert_eq!(token_of(window), 0);
        assert_eq!(link_of(window), None);
        forget(window);
        assert_eq!(token_of(window), 0);
        assert_eq!(link_of(window), None);
    }

    #[test]
    fn scene_links_name_a_message_or_a_draft_and_nothing_else() {
        for link in [
            SceneLink::Message {
                account: "acc 1".into(),
                id: "m/2?x&y=#z".into(),
            },
            SceneLink::Draft {
                account: "a".into(),
                id: "d1".into(),
            },
        ] {
            assert_eq!(SceneLink::parse(&link.to_link()), Some(link));
        }
        assert_eq!(
            SceneLink::parse("PICACHO://SCENE/draft?account=a&id=b"),
            Some(SceneLink::Draft {
                account: "a".into(),
                id: "b".into()
            })
        );
        for bad in [
            "",
            "picacho://scene/message?account=a",
            "picacho://scene/message?id=b",
            "picacho://scene/message?account=&id=b",
            "picacho://scene/message?account=a&id=b&id=c",
            "picacho://scene/message?account=a&id=b&more=1",
            "picacho://scene/compose?account=a&id=b",
            "picacho://widget/message?account=a&id=b",
            "https://scene/message?account=a&id=b",
            "mailto:a@example.com",
            "picacho://scene/message?account=a&id=b\nmore",
        ] {
            assert_eq!(SceneLink::parse(bad), None, "{bad}");
        }
        let long = format!(
            "picacho://scene/draft?account=a&id={}",
            "x".repeat(MAX_LINK)
        );
        assert_eq!(SceneLink::parse(&long), None);
    }

    #[test]
    fn computers_and_phones_have_no_scenes() {
        assert!(cfg!(target_os = "ios") || !supported());
    }
}
