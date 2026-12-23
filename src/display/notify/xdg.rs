//! Linux's and FreeBSD's notifications: the Desktop Notifications
//! specification's, over the session bus.
//!
//! Every notification goes out on one connection, which also hears every
//! notification's clicks and buttons (the server's `ActionInvoked` and
//! `NotificationClosed` signals): a notification waiting for a click holds
//! no thread or connection of its own, so any number wait at once. The
//! connection stays open while Picacho runs, as some servers drop a
//! notification's buttons once the connection that sent it is gone.
//!
//! What each notification opens is kept until it is closed (or acted on).
//! A server that never says one closed (or forgets it, as it restarts)
//! would leave it kept forever, so at most `MOST_WAITING` are: past them
//! the oldest is forgotten, and a click on it opens nothing.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::Duration,
};
use web_time::Instant;
use zbus::{
    MatchRule,
    blocking::{Connection, MessageIterator},
    message::Type,
    names::{OwnedUniqueName, UniqueName},
    zvariant::Value,
};

/// The notification server's well-known name, object and interface.
const BUS: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const INTERFACE: &str = "org.freedesktop.Notifications";

/// The most notifications whose clicks are heard at once: far more than
/// any notification center keeps on screen or in its history.
pub(super) const MOST_WAITING: usize = 1024;
/// The most signals kept for notifications not yet known (`Registry::early`),
/// and for how long: a server may close a notification before its id is
/// back from `Notify`.
const MOST_EARLY: usize = 32;
const EARLY_FOR: Duration = Duration::from_secs(10);
/// The longest summary and body sent: more than any notification shows,
/// and a mail's subject can be any length.
const MOST_SUMMARY: usize = 1024;
const MOST_BODY: usize = 8 * 1024;
/// The longest action key heard back: every key Picacho sets is shorter.
const MOST_ACTION: usize = 64;

/// What a notification's sound is to be.
pub(super) enum Sound {
    /// The sound theme's sound of this name.
    Named(&'static str),
    /// None from the server (Picacho may play its own).
    Silent,
}

/// A notification to show.
pub(super) struct Note<'a> {
    pub app_name: &'a str,
    pub icon: &'a str,
    pub summary: &'a str,
    pub body: &'a str,
    pub sound: Sound,
    /// Action keys and labels, "default" for a click on the notification.
    pub actions: &'a [(&'a str, &'a str)],
    /// What its actions act on (`Target`'s JSON), handed back with the
    /// action's key; empty for a notification no click is heard on.
    pub target: String,
    /// A picture shown with it (the sender's), a file.
    pub image: Option<&'a std::path::Path>,
}

/// Something a notification's server said of it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Event {
    Action(String),
    Closed,
}

/// A notification waiting for a click.
struct Entry {
    /// The server that showed it: only it is heard about it.
    server: Option<OwnedUniqueName>,
    target: Arc<str>,
    /// Which time this id was registered (`Registry::order`).
    serial: u64,
}

/// Notifications waiting for a click, by id.
#[derive(Default)]
struct Registry {
    waiting: HashMap<u32, Entry>,
    /// Ids and serials as registered, oldest first, at most `MOST_WAITING`:
    /// which to forget when there are too many. Ones closed since stay
    /// until their turn, then are passed over (their serial no longer
    /// matches, or they're gone).
    order: VecDeque<(u32, u64)>,
    serial: u64,
    /// Signals about notifications not (yet) known, newest last: one of
    /// ours closed (or clicked) before its id came back.
    early: VecDeque<(Instant, Option<OwnedUniqueName>, u32, Event)>,
}

impl Registry {
    /// Keeps `target` for notification `id` from `server`. What was
    /// heard of it already comes back: an action to act on now, or
    /// nothing to keep once it's closed.
    fn register(
        &mut self,
        id: u32,
        server: Option<OwnedUniqueName>,
        target: Arc<str>,
        now: Instant,
    ) -> Option<String> {
        self.early
            .retain(|(at, ..)| now.duration_since(*at) < EARLY_FOR);
        if let Some(i) = self
            .early
            .iter()
            .position(|(_, from, early_id, _)| *early_id == id && *from == server)
        {
            let (_, _, _, event) = self.early.remove(i)?;
            return match event {
                Event::Action(action) => Some(action),
                Event::Closed => None,
            };
        }
        self.serial += 1;
        let serial = self.serial;
        self.waiting.insert(
            id,
            Entry {
                server,
                target,
                serial,
            },
        );
        self.order.push_back((id, serial));
        while self.order.len() > MOST_WAITING {
            if let Some((old, old_serial)) = self.order.pop_front()
                && self
                    .waiting
                    .get(&old)
                    .is_some_and(|e| e.serial == old_serial)
            {
                self.waiting.remove(&old);
            }
        }
        None
    }

    /// `event` was heard about notification `id` from `sender`: the target
    /// to act on if it's an action on one of ours. An unknown id may be one
    /// of ours not yet registered, or anyone's; kept a while either way.
    fn heard(
        &mut self,
        id: u32,
        sender: Option<&UniqueName<'_>>,
        event: Event,
        now: Instant,
    ) -> Option<(Arc<str>, String)> {
        let ours = self
            .waiting
            .get(&id)
            .map(|e| e.server.as_ref().map(|s| s.as_str()) == sender.map(|s| s.as_str()));
        match ours {
            Some(true) => {
                let entry = self.waiting.remove(&id)?;
                match event {
                    Event::Action(action) => Some((entry.target, action)),
                    Event::Closed => None,
                }
            }
            // Someone other than the server that showed it: ignored.
            Some(false) => None,
            None => {
                self.early
                    .retain(|(at, ..)| now.duration_since(*at) < EARLY_FOR);
                if self.early.len() >= MOST_EARLY {
                    self.early.pop_front();
                }
                self.early
                    .push_back((now, sender.map(|s| s.to_owned().into()), id, event));
                None
            }
        }
    }
}

/// What hears a notification's action: its target and the action's key.
type Respond = fn(&str, &str);

/// The connection notifications go out on, and what waits on them.
struct Notifier {
    connection: Connection,
    /// The well-known name notifications go to (another only in tests).
    bus: String,
    registry: Mutex<Registry>,
    /// Whether the server takes markup in bodies, which is then escaped;
    /// asked until it answers (it may start after the first notification).
    markup: Mutex<Option<bool>>,
    respond: Respond,
}

/// The notifier, once connected; cleared when its connection ends.
static NOTIFIER: Mutex<Option<Arc<Notifier>>> = Mutex::new(None);

impl Notifier {
    /// Connects to the session bus and starts hearing the server's signals,
    /// before any notification goes out.
    fn connect(bus: &str, respond: Respond) -> zbus::Result<Arc<Self>> {
        let connection = Connection::session()?;
        // The server's signals, broadcast or sent to this connection alone;
        // who sent each is checked against the notification's server.
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .path(PATH)?
            .interface(INTERFACE)?
            .build();
        let messages = MessageIterator::for_match_rule(rule, &connection, None)?;
        let notifier = Arc::new(Notifier {
            connection,
            bus: bus.to_owned(),
            registry: Mutex::new(Registry::default()),
            markup: Mutex::new(None),
            respond,
        });
        let n = notifier.clone();
        crate::sys::thread::Builder::new()
            .name("notifications".into())
            .spawn(move || n.listen(messages))
            .map_err(|e| zbus::Error::InputOutput(Arc::new(e)))?;
        Ok(notifier)
    }

    /// Hears the server's signals until the connection ends. Never calls
    /// on the connection: a stalled listener stalls its replies.
    fn listen(self: Arc<Self>, messages: MessageIterator) {
        for message in messages {
            let Ok(message) = message else {
                continue;
            };
            let header = message.header();
            let event = match header.member().map(|m| m.as_str()) {
                Some("ActionInvoked") => match message.body().deserialize::<(u32, &str)>() {
                    Ok((id, action)) if action.len() <= MOST_ACTION => {
                        Some((id, Event::Action(action.to_owned())))
                    }
                    _ => None,
                },
                Some("NotificationClosed") => message
                    .body()
                    .deserialize::<(u32, u32)>()
                    .ok()
                    .map(|(id, _reason)| (id, Event::Closed)),
                _ => None,
            };
            let Some((id, event)) = event else {
                continue;
            };
            let heard = self
                .registry
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .heard(id, header.sender(), event, Instant::now());
            if let Some((target, action)) = heard {
                (self.respond)(&target, &action);
            }
        }
        // The connection is gone (the bus restarted, or went away): what
        // waited on it is never heard. The next notification reconnects.
        self.registry
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .waiting
            .clear();
        let mut current = NOTIFIER.lock().unwrap_or_else(|e| e.into_inner());
        if current.as_ref().is_some_and(|c| Arc::ptr_eq(c, &self)) {
            *current = None;
        }
    }

    /// Whether the server takes markup in bodies. Until it answers, taken
    /// to: escaped text shows (at worst) its entities, unescaped text in a
    /// server that takes markup shows whatever a subject's markup says.
    fn markup(&self) -> bool {
        let mut markup = self.markup.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(known) = *markup {
            return known;
        }
        let caps = self
            .connection
            .call_method(
                Some(self.bus.as_str()),
                PATH,
                Some(INTERFACE),
                "GetCapabilities",
                &(),
            )
            .ok()
            .and_then(|reply| reply.body().deserialize::<Vec<String>>().ok());
        match caps {
            Some(caps) => *markup.insert(caps.iter().any(|c| c == "body-markup")),
            None => true,
        }
    }

    /// Shows `note`, and keeps its target to act on its actions.
    fn show(&self, note: Note<'_>) -> zbus::Result<u32> {
        let mut hints: HashMap<&str, Value<'_>> = HashMap::new();
        match note.sound {
            Sound::Named(name) => {
                hints.insert("sound-name", Value::from(name));
            }
            Sound::Silent => {
                hints.insert("suppress-sound", Value::from(true));
            }
        }
        // The specification's `image-path`: a file's URI.
        let image = note
            .image
            .and_then(|p| url::Url::from_file_path(p).ok())
            .map(String::from);
        if let Some(image) = &image {
            hints.insert("image-path", Value::from(image.as_str()));
        }
        // A click is only heard with a target to open.
        let actions: Vec<&str> = if note.target.is_empty() {
            Vec::new()
        } else {
            note.actions.iter().flat_map(|(k, l)| [*k, *l]).collect()
        };
        let summary = clip(note.summary, MOST_SUMMARY);
        let body = clip(note.body, MOST_BODY);
        // A server taking markup would read a subject's `<a href=…>` or
        // `<img src=…>` as its own.
        let body = if self.markup() {
            escape(body)
        } else {
            body.to_owned()
        };
        let reply = self.connection.call_method(
            Some(self.bus.as_str()),
            PATH,
            Some(INTERFACE),
            "Notify",
            &(
                note.app_name,
                0u32,
                note.icon,
                summary,
                body.as_str(),
                actions.as_slice(),
                hints,
                -1i32,
            ),
        )?;
        let id: u32 = reply.body().deserialize()?;
        if !actions.is_empty() {
            let server = reply.header().sender().map(|s| s.to_owned().into());
            let target: Arc<str> = note.target.into();
            let early = self
                .registry
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .register(id, server, target.clone(), Instant::now());
            // Clicked before its id came back: acted on now.
            if let Some(action) = early {
                (self.respond)(&target, &action);
            }
        }
        Ok(id)
    }
}

/// Shows `note` on the session bus's notification server; its actions
/// reach `respond`. A failure (no session bus, no server) shows nothing.
pub(super) fn show(note: Note<'_>, respond: Respond) -> zbus::Result<u32> {
    show_at(BUS, note, respond)
}

/// As `show`, with the server at `bus`.
fn show_at(bus: &str, note: Note<'_>, respond: Respond) -> zbus::Result<u32> {
    let notifier = {
        let mut current = NOTIFIER.lock().unwrap_or_else(|e| e.into_inner());
        match current.as_ref() {
            Some(n) if n.bus == bus => n.clone(),
            _ => {
                let n = Notifier::connect(bus, respond)?;
                *current = Some(n.clone());
                n
            }
        }
    };
    notifier.show(note)
}

/// Closes notification `id`, as its server showed it
/// (`CloseNotification`): one taken back (a reminder dismissed on another
/// device). Nothing where none was shown on this connection.
pub(super) fn close(id: u32) {
    let notifier = NOTIFIER.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(n) = notifier {
        let _ = n.connection.call_method(
            Some(n.bus.as_str()),
            PATH,
            Some(INTERFACE),
            "CloseNotification",
            &(id,),
        );
    }
}

/// `text`, cut to at most `most` bytes at a character's boundary.
fn clip(text: &str, most: usize) -> &str {
    if text.len() <= most {
        return text;
    }
    let mut end = most;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// `text` as markup that shows it as it is.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(n: &str) -> Option<OwnedUniqueName> {
        Some(UniqueName::try_from(n).unwrap().into())
    }

    #[test]
    fn actions_reach_the_notification_from_its_server_once() {
        let now = Instant::now();
        let mut r = Registry::default();
        assert_eq!(r.register(7, name(":1.5"), "t7".into(), now), None);
        let server = UniqueName::try_from(":1.5").unwrap();
        let stranger = UniqueName::try_from(":1.9").unwrap();
        // Someone else's signal about it is ignored, and it stays.
        let event = Event::Action("trash".into());
        assert_eq!(r.heard(7, Some(&stranger), event.clone(), now), None);
        let (target, action) = r.heard(7, Some(&server), event.clone(), now).unwrap();
        assert_eq!((&*target, action.as_str()), ("t7", "trash"));
        // Heard once: the next is for no one known.
        assert_eq!(r.heard(7, Some(&server), event, now), None);
        assert!(r.waiting.is_empty());
        // Closed: forgotten, without acting.
        r.register(8, name(":1.5"), "t8".into(), now);
        assert_eq!(r.heard(8, Some(&server), Event::Closed, now), None);
        assert!(r.waiting.is_empty());
    }

    #[test]
    fn what_comes_before_the_id_is_kept_a_while() {
        let now = Instant::now();
        let server = UniqueName::try_from(":1.5").unwrap();
        let mut r = Registry::default();
        // Closed before `Notify` returned: never kept.
        r.heard(3, Some(&server), Event::Closed, now);
        assert_eq!(r.register(3, name(":1.5"), "t3".into(), now), None);
        assert!(r.waiting.is_empty());
        // Clicked before: acted on as it's registered.
        r.heard(4, Some(&server), Event::Action("default".into()), now);
        assert_eq!(
            r.register(4, name(":1.5"), "t4".into(), now),
            Some("default".into())
        );
        assert!(r.waiting.is_empty());
        // From another sender, or too long ago: not ours.
        r.heard(5, Some(&server), Event::Closed, now);
        assert_eq!(r.register(5, name(":1.6"), "t5".into(), now), None);
        assert!(r.waiting.contains_key(&5));
        r.heard(6, Some(&server), Event::Closed, now);
        r.register(6, name(":1.5"), "t6".into(), now + EARLY_FOR);
        assert!(r.waiting.contains_key(&6));
        // Anyone's signals are bounded.
        for id in 100..100 + 10 * MOST_EARLY as u32 {
            r.heard(id, Some(&server), Event::Closed, now);
        }
        assert!(r.early.len() <= MOST_EARLY);
    }

    #[test]
    fn the_oldest_are_forgotten_past_the_most() {
        let now = Instant::now();
        let server = UniqueName::try_from(":1.5").unwrap();
        let mut r = Registry::default();
        for id in 0..MOST_WAITING as u32 + 10 {
            r.register(id, name(":1.5"), id.to_string().into(), now);
            // Some close along the way: their places are passed over.
            if id % 3 == 0 {
                r.heard(id, Some(&server), Event::Closed, now);
            }
        }
        assert!(r.waiting.len() <= MOST_WAITING);
        assert!(r.order.len() <= MOST_WAITING);
        assert!(!r.waiting.contains_key(&1));
        assert!(r.waiting.contains_key(&(MOST_WAITING as u32 + 9)));
        // An id the server gives again (it restarted) is the newest one's:
        // the older registration's place doesn't forget it.
        let again = MOST_WAITING as u32 + 9;
        r.register(again, name(":1.7"), "again".into(), now);
        for id in 0..(MOST_WAITING as u32) - 1 {
            r.register(50_000 + id, name(":1.7"), "filler".into(), now);
        }
        assert_eq!(r.waiting.get(&again).map(|e| &*e.target), Some("again"));
    }

    #[test]
    fn text_is_bounded_and_markup_shown_as_is() {
        assert_eq!(clip("abc", 5), "abc");
        assert_eq!(clip("aé", 2), "a");
        assert_eq!(clip(&"x".repeat(MOST_BODY * 2), MOST_BODY).len(), MOST_BODY);
        assert_eq!(
            escape(r#"<a href="x">Tom & 'Jerry'</a>"#),
            "&lt;a href=&quot;x&quot;&gt;Tom &amp; &apos;Jerry&apos;&lt;/a&gt;"
        );
    }

    /// What a test server's notifications responded with.
    static RESPONDED: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
    fn record(target: &str, action: &str) {
        RESPONDED
            .lock()
            .unwrap()
            .push((target.to_owned(), action.to_owned()));
    }

    /// A notification server: numbers notifications from 1, and keeps
    /// the last body it was sent.
    struct FakeServer(Arc<Mutex<(u32, String)>>);

    #[zbus::interface(name = "org.freedesktop.Notifications")]
    impl FakeServer {
        fn get_capabilities(&self) -> Vec<String> {
            vec!["actions".into(), "body-markup".into()]
        }
        #[allow(clippy::too_many_arguments)]
        fn notify(
            &self,
            _app_name: String,
            _replaces_id: u32,
            _app_icon: String,
            _summary: String,
            body: String,
            _actions: Vec<String>,
            _hints: HashMap<String, zbus::zvariant::OwnedValue>,
            _expire_timeout: i32,
        ) -> u32 {
            let mut state = self.0.lock().unwrap();
            state.0 += 1;
            state.1 = body;
            state.0
        }
        fn close_notification(&self, id: u32) {
            CLOSED.lock().unwrap().push(id);
        }
    }

    /// The notifications a test server was asked to close.
    static CLOSED: Mutex<Vec<u32>> = Mutex::new(Vec::new());

    fn wait_until(what: &str, done: &dyn Fn() -> bool) {
        let until = Instant::now() + Duration::from_secs(5);
        while !done() {
            assert!(Instant::now() < until, "timed out waiting for {what}");
            crate::sys::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Many notifications wait at once on one connection: each one's
    /// action reaches it, only from its server. Needs a session bus
    /// (`cargo test -- --ignored`).
    #[test]
    #[ignore = "needs a session bus"]
    fn many_notifications_are_heard_on_one_connection() {
        let bus = format!(
            "tech.pinal.picacho.test.Notifications{}",
            std::process::id()
        );
        let state = Arc::new(Mutex::new((0, String::new())));
        let server = zbus::blocking::connection::Builder::session()
            .unwrap()
            .serve_at(PATH, FakeServer(state.clone()))
            .unwrap()
            .name(bus.as_str())
            .unwrap()
            .build()
            .unwrap();
        const MANY: u32 = 200;
        for i in 1..=MANY {
            let id = show_at(
                &bus,
                Note {
                    app_name: "Picacho",
                    icon: "",
                    summary: "s",
                    body: "<b>&</b>",
                    sound: Sound::Silent,
                    actions: &[("default", "Open"), ("trash", "Delete")],
                    target: format!("target-{i}"),
                    image: None,
                },
                record,
            )
            .unwrap();
            assert_eq!(id, i);
        }
        // The server takes markup: the body is shown as written.
        assert_eq!(state.lock().unwrap().1, "&lt;b&gt;&amp;&lt;/b&gt;");
        let emit = |connection: &Connection, member: &str, id: u32| {
            if member == "ActionInvoked" {
                connection
                    .emit_signal(None::<()>, PATH, INTERFACE, member, &(id, "trash"))
                    .unwrap();
            } else {
                connection
                    .emit_signal(None::<()>, PATH, INTERFACE, member, &(id, 2u32))
                    .unwrap();
            }
        };
        // Someone other than the server: ignored.
        let stranger = Connection::session().unwrap();
        emit(&stranger, "ActionInvoked", 1);
        // The server: the first and the last notification's buttons, and
        // one closed (forgotten, so a later action on it does nothing).
        emit(&server, "ActionInvoked", 1);
        emit(&server, "NotificationClosed", 2);
        emit(&server, "ActionInvoked", 2);
        emit(&server, "ActionInvoked", MANY);
        wait_until("both actions", &|| RESPONDED.lock().unwrap().len() >= 2);
        crate::sys::thread::sleep(Duration::from_millis(200));
        assert_eq!(
            *RESPONDED.lock().unwrap(),
            vec![
                ("target-1".to_owned(), "trash".to_owned()),
                (format!("target-{MANY}"), "trash".to_owned()),
            ]
        );
        let notifier = NOTIFIER.lock().unwrap().clone().unwrap();
        assert_eq!(
            notifier.registry.lock().unwrap().waiting.len(),
            MANY as usize - 3
        );
        // One taken back (a reminder dismissed elsewhere): closed by its id.
        close(MANY - 1);
        wait_until("the close", &|| {
            CLOSED.lock().unwrap().contains(&(MANY - 1))
        });
    }
}
