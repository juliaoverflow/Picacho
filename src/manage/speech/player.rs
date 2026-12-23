//! The read-aloud player: a thread of its own that speaks a `Script` one
//! utterance at a time through the system's engine (`super::engine`), and
//! the handle the window keeps (`Player`), which only sends it commands and
//! reads its latest `Status`.
//!
//! The thread waits on one channel for both the window's commands and the
//! engine's events (each tagged with the utterance it is about, so an event
//! from one stopped is ignored). The engine is opened when first needed and
//! let go after `RELEASE` with nothing to read (Speech Dispatcher's
//! connection, Android's engine), or at once when it fails, so the next
//! play opens it anew (Speech Dispatcher started meanwhile).
use super::Rate;
use super::engine::{Control, Engine, Event};
use super::script::{Script, word_at};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use web_time::Instant;

/// How often an engine that is asked where it got to (Windows') is asked.
const TICK: Duration = Duration::from_millis(50);
/// How long an engine is kept open with nothing to read.
const RELEASE: Duration = Duration::from_secs(60);
/// A word this far into its sentence (in bytes) or further: Previous goes
/// back to the sentence's start rather than to the sentence before.
const RESTART_WITHIN: usize = 12;

/// What the player is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// Nothing to read.
    #[default]
    Idle,
    Playing,
    Paused,
    /// Read to the end.
    Finished,
    /// The engine couldn't speak (`Status::error` says why).
    Failed,
}

/// What the window shows of the player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub state: State,
    /// Which play it is about: one more with each `Player::play`.
    pub run: u64,
    /// The utterance being read (`count` once finished).
    pub index: usize,
    pub count: usize,
    /// The utterance's text.
    pub text: String,
    /// The word being spoken, as a byte range of `text`.
    pub word: Option<(usize, usize)>,
    pub rate: Rate,
    pub error: Option<String>,
}

/// What the window asks of the player.
pub(super) enum Command {
    Play {
        script: Box<Script>,
        start: usize,
        rate: Rate,
    },
    Toggle,
    Stop,
    Skip(isize),
    SetRate(Rate),
}

/// What the player's thread waits for.
pub(super) enum Input {
    Command(Command),
    Event(Event),
    Shutdown,
}

/// Where an engine sends its events, from any thread.
#[derive(Clone)]
pub(super) struct Events(mpsc::Sender<Input>);

impl Events {
    pub(super) fn send(&self, event: Event) {
        // The player gone: nothing is listening, and nothing need be.
        let _ = self.0.send(Input::Event(event));
    }
}

// Used by the Speech Dispatcher engine's tests only.
#[cfg(all(
    test,
    all(
        unix,
        not(any(target_os = "android", target_os = "ios", target_os = "macos"))
    )
))]
impl Events {
    /// Events, and where they arrive: for engines' tests.
    pub(super) fn for_tests() -> (Self, mpsc::Receiver<Input>) {
        let (sender, received) = mpsc::channel();
        (Self(sender), received)
    }
}

// Used by the Speech Dispatcher engine's tests only.
#[cfg(all(
    test,
    all(
        unix,
        not(any(target_os = "android", target_os = "ios", target_os = "macos"))
    )
))]
impl Input {
    /// The event this is, if it is one.
    pub(super) fn into_event(self) -> Option<Event> {
        match self {
            Self::Event(event) => Some(event),
            _ => None,
        }
    }
}

/// Opens the system's engine for a player, with where it sends its events.
pub(super) type Opener = Box<dyn Fn(Events) -> anyhow::Result<Box<dyn Engine>> + Send>;

/// The window's handle on its player. Dropping it stops reading and ends
/// the thread (without waiting for it).
pub struct Player {
    inputs: mpsc::Sender<Input>,
    status: Arc<Mutex<Status>>,
}

impl Player {
    /// A player speaking with the system's voices; `wake` is called (on the
    /// player's thread) whenever its `status` changed. (The window's tests
    /// use `silent`.)
    #[cfg_attr(test, allow(dead_code))]
    pub fn new(wake: impl Fn() + Send + 'static) -> Self {
        Self::with_engine(Box::new(super::engine::open), wake)
    }

    /// A player for the window's tests: its engine makes no sound, says
    /// each utterance started at its first word, and never ends one by
    /// itself (the test moves on with `skip`).
    #[cfg(test)]
    pub fn silent(wake: impl Fn() + Send + 'static) -> Self {
        struct Silent(Events);
        impl Engine for Silent {
            fn speak(
                &mut self,
                id: u64,
                text: &str,
                _: Option<&str>,
                _: Rate,
            ) -> anyhow::Result<()> {
                self.0.send(Event::Started(id));
                if let Some((start, end)) = word_at(text, 0) {
                    self.0.send(Event::Word {
                        id,
                        start,
                        len: Some(end - start),
                    });
                }
                Ok(())
            }
            fn stop(&mut self) {}
        }
        Self::with_engine(
            Box::new(|events| Ok(Box::new(Silent(events)) as Box<dyn Engine>)),
            wake,
        )
    }

    /// A player whose engine `open` opens (tests' engines).
    pub(super) fn with_engine(open: Opener, wake: impl Fn() + Send + 'static) -> Self {
        let (inputs, received) = mpsc::channel();
        let status = Arc::new(Mutex::new(Status::default()));
        let events = Events(inputs.clone());
        let shared = status.clone();
        let wake: Box<dyn Fn() + Send> = Box::new(wake);
        // Made on its thread: the engine it opens needn't be `Send`.
        let started = crate::sys::thread::Builder::new()
            .name("read-aloud".into())
            .spawn(move || {
                Driver {
                    open,
                    events,
                    engine: None,
                    script: None,
                    shared,
                    wake,
                    status: Status::default(),
                    base: 0,
                    speaking: 0,
                    native_pause: false,
                    next_id: 0,
                    last_tick: Instant::now(),
                    titled: 0,
                }
                .run(received)
            });
        if let Err(e) = started {
            let mut shown = status.lock().unwrap_or_else(|e| e.into_inner());
            shown.state = State::Failed;
            shown.error = Some(e.to_string());
        }
        Self { inputs, status }
    }

    /// The latest status.
    pub fn status(&self) -> Status {
        self.status
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    fn send(&self, command: Command) {
        let _ = self.inputs.send(Input::Command(command));
    }

    /// Reads `script` from its `start`th utterance at `rate`, in place of
    /// whatever was being read.
    pub fn play(&self, script: Script, start: usize, rate: Rate) {
        self.send(Command::Play {
            script: Box::new(script),
            start,
            rate,
        });
    }

    /// Pauses what's being read, or goes on (from the start again once
    /// finished; from where it failed after a failure).
    pub fn toggle(&self) {
        self.send(Command::Toggle);
    }

    /// Stops reading, forgetting the script.
    pub fn stop(&self) {
        self.send(Command::Stop);
    }

    /// Goes `by` utterances on (negative: back; back once from within the
    /// first words of one goes to the one before, else to its start).
    pub fn skip(&self, by: isize) {
        self.send(Command::Skip(by));
    }

    /// Reads at `rate` from now on (from the word it got to).
    pub fn set_rate(&self, rate: Rate) {
        self.send(Command::SetRate(rate));
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.inputs.send(Input::Shutdown);
    }
}

/// The player's thread.
struct Driver {
    open: Opener,
    events: Events,
    engine: Option<Box<dyn Engine>>,
    script: Option<Box<Script>>,
    /// Where the window reads the status.
    shared: Arc<Mutex<Status>>,
    wake: Box<dyn Fn() + Send>,
    status: Status,
    /// Where in the utterance the engine was given its text from (a byte
    /// offset): the engine's offsets count from here.
    base: usize,
    /// The id of the utterance the engine is speaking (or paused in); 0 for
    /// none.
    speaking: u64,
    /// Paused by the engine itself, which can go on where it paused.
    native_pause: bool,
    next_id: u64,
    last_tick: Instant,
    /// The run whose title the engine was told (Now Playing).
    titled: u64,
}

impl Driver {
    fn run(mut self, inputs: mpsc::Receiver<Input>) {
        loop {
            let input = match self.wait() {
                Some(wait) => inputs.recv_timeout(wait),
                None => inputs
                    .recv()
                    .map_err(|_| mpsc::RecvTimeoutError::Disconnected),
            };
            match input {
                Ok(Input::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Ok(Input::Command(command)) => self.command(command),
                Ok(Input::Event(event)) => self.event(event),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if !self.ticking() {
                        // Nothing read for a while: let the engine go.
                        if self.speaking == 0 {
                            self.engine = None;
                            self.titled = 0;
                        }
                    }
                }
            }
            // Events arriving faster than `TICK` mustn't keep the engine
            // from being asked where it got to.
            if self.ticking() && self.last_tick.elapsed() >= TICK {
                self.last_tick = Instant::now();
                if let Some(engine) = self.engine.as_mut() {
                    engine.tick();
                }
            }
        }
        if let Some(mut engine) = self.engine.take() {
            engine.stop();
            engine.idle();
        }
    }

    /// Whether the engine is asked where it got to now.
    fn ticking(&self) -> bool {
        self.status.state == State::Playing
            && self.speaking != 0
            && self.engine.as_ref().is_some_and(|e| e.ticks())
    }

    /// How long to wait for the next input: a tick while one is due, the
    /// release of an idle engine, else as long as it takes.
    fn wait(&self) -> Option<Duration> {
        if self.ticking() {
            Some(TICK.saturating_sub(self.last_tick.elapsed()))
        } else if self.engine.is_some()
            && !matches!(self.status.state, State::Playing | State::Paused)
        {
            Some(RELEASE)
        } else {
            None
        }
    }

    fn publish(&mut self) {
        {
            let mut shared = self.shared.lock().unwrap_or_else(|e| e.into_inner());
            if *shared == self.status {
                return;
            }
            *shared = self.status.clone();
        }
        (self.wake)();
    }

    fn command(&mut self, command: Command) {
        match command {
            Command::Play {
                script,
                start,
                rate,
            } => self.play(script, start, rate),
            Command::Toggle => match self.status.state {
                State::Playing => self.pause(),
                State::Paused => self.resume(),
                State::Finished => {
                    if self.script.is_some() {
                        self.status.index = 0;
                        self.base = 0;
                        self.speak();
                    }
                }
                State::Failed => {
                    if self.script.is_some() {
                        self.speak();
                    }
                }
                State::Idle => {}
            },
            Command::Stop => self.stop(),
            Command::Skip(by) => self.skip(by),
            Command::SetRate(rate) => self.set_rate(rate),
        }
        self.publish();
    }

    fn play(&mut self, script: Box<Script>, start: usize, rate: Rate) {
        self.halt();
        self.status.run += 1;
        self.status.rate = rate;
        self.status.error = None;
        self.status.word = None;
        self.status.count = script.len();
        self.base = 0;
        if script.is_empty() {
            self.script = None;
            self.status.index = 0;
            self.status.text.clear();
            self.status.state = State::Finished;
            return;
        }
        self.status.index = start.min(script.len() - 1);
        self.script = Some(script);
        self.speak();
    }

    /// Speaks the current utterance from `base`.
    fn speak(&mut self) {
        let Some(script) = self.script.as_ref() else {
            return;
        };
        let Some(utterance) = script.utterances.get(self.status.index) else {
            self.finish();
            return;
        };
        if self.engine.is_none() {
            match (self.open)(self.events.clone()) {
                Ok(engine) => self.engine = Some(engine),
                Err(e) => {
                    self.fail(format!("{e:#}"));
                    return;
                }
            }
        }
        if self.titled != self.status.run
            && let Some(engine) = self.engine.as_mut()
        {
            engine.now_playing(&script.title);
            self.titled = self.status.run;
        }
        let text = &utterance.text;
        if self.base >= text.len() || !text.is_char_boundary(self.base) {
            self.base = 0;
        }
        self.next_id += 1;
        self.speaking = self.next_id;
        self.native_pause = false;
        self.status.text.clone_from(text);
        self.status.word = None;
        self.status.error = None;
        let spoken = self.engine.as_mut().map(|engine| {
            engine.speak(
                self.speaking,
                &text[self.base..],
                utterance.language.as_deref(),
                self.status.rate,
            )
        });
        match spoken {
            Some(Ok(())) => {
                self.status.state = State::Playing;
                self.last_tick = Instant::now();
            }
            Some(Err(e)) => self.fail(format!("{e:#}")),
            None => {}
        }
    }

    /// Stops the engine speaking (or paused in) an utterance, if it is.
    fn halt(&mut self) {
        if self.speaking != 0 {
            if let Some(engine) = self.engine.as_mut() {
                engine.stop();
            }
            self.speaking = 0;
        }
        self.native_pause = false;
    }

    /// Where to speak the current utterance again from: the word it got to.
    fn resume_point(&self) -> usize {
        self.status.word.map_or(self.base, |(start, _)| start)
    }

    fn pause(&mut self) {
        if self.status.state != State::Playing {
            return;
        }
        let native = self.engine.as_mut().is_some_and(|e| e.pause());
        if native {
            self.native_pause = true;
        } else {
            self.base = self.resume_point();
            self.halt();
        }
        self.status.state = State::Paused;
    }

    fn resume(&mut self) {
        if self.status.state != State::Paused {
            return;
        }
        if self.native_pause
            && self.speaking != 0
            && self.engine.as_mut().is_some_and(|e| e.resume())
        {
            self.native_pause = false;
            self.status.state = State::Playing;
            self.last_tick = Instant::now();
            return;
        }
        if self.speaking != 0 {
            self.base = self.resume_point();
            self.halt();
        }
        self.speak();
    }

    fn stop(&mut self) {
        self.halt();
        self.script = None;
        self.base = 0;
        self.status.state = State::Idle;
        self.status.index = 0;
        self.status.count = 0;
        self.status.text.clear();
        self.status.word = None;
        self.status.error = None;
        if let Some(engine) = self.engine.as_mut() {
            engine.idle();
        }
    }

    fn skip(&mut self, by: isize) {
        let Some(count) = self.script.as_ref().map(|s| s.len()) else {
            return;
        };
        let was = self.status.state;
        let into = self.resume_point();
        self.halt();
        let index = if was == State::Finished {
            count
        } else {
            self.status.index
        };
        let target = if by < 0 && was != State::Finished && into >= RESTART_WITHIN {
            // Back to the start of the sentence being read, then before.
            index.checked_add_signed(by + 1)
        } else {
            index.checked_add_signed(by)
        };
        let target = target.unwrap_or(0);
        if target >= count {
            self.status.index = count.saturating_sub(1);
            self.finish();
            return;
        }
        self.status.index = target;
        self.base = 0;
        self.status.word = None;
        self.status.error = None;
        if let Some(text) = self
            .script
            .as_ref()
            .and_then(|s| s.utterances.get(target))
            .map(|u| u.text.clone())
        {
            self.status.text = text;
        }
        match was {
            State::Playing | State::Finished => self.speak(),
            _ => self.status.state = State::Paused,
        }
    }

    fn set_rate(&mut self, rate: Rate) {
        if self.status.rate == rate {
            return;
        }
        self.status.rate = rate;
        match self.status.state {
            State::Playing => {
                self.base = self.resume_point();
                self.halt();
                self.speak();
            }
            State::Paused if self.native_pause => {
                // The engine can't take a new speed where it paused.
                self.base = self.resume_point();
                self.halt();
            }
            _ => {}
        }
    }

    fn finish(&mut self) {
        self.halt();
        self.base = 0;
        self.status.state = State::Finished;
        self.status.index = self.status.count;
        self.status.word = None;
        if let Some(engine) = self.engine.as_mut() {
            engine.idle();
        }
    }

    fn fail(&mut self, error: String) {
        self.halt();
        if let Some(mut engine) = self.engine.take() {
            engine.idle();
        }
        self.titled = 0;
        self.status.state = State::Failed;
        self.status.error = Some(error);
    }

    fn event(&mut self, event: Event) {
        if let Event::Remote(control) = event {
            self.remote(control);
            self.publish();
            return;
        }
        let id = event.id();
        if id == 0 || id != self.speaking {
            // About an utterance stopped since.
            return;
        }
        match event {
            Event::Started(_) => {}
            Event::Word { start, len, .. } => {
                let text = &self.status.text;
                let start = self.base.saturating_add(start);
                let word = match len {
                    Some(len) if len > 0 => {
                        let end = start.saturating_add(len).min(text.len());
                        (start < end && text.is_char_boundary(start) && text.is_char_boundary(end))
                            .then_some((start, end))
                    }
                    _ => word_at(text, start),
                };
                if word.is_some() {
                    self.status.word = word;
                }
            }
            Event::Done(_) => {
                self.speaking = 0;
                self.native_pause = false;
                self.base = 0;
                self.status.word = None;
                self.status.index += 1;
                match self.status.state {
                    State::Playing => self.speak(),
                    // Ended just as it was paused: the next one waits.
                    _ => {
                        if self.status.index >= self.status.count {
                            self.finish();
                        } else if let Some(text) = self
                            .script
                            .as_ref()
                            .and_then(|s| s.utterances.get(self.status.index))
                            .map(|u| u.text.clone())
                        {
                            self.status.text = text;
                        }
                    }
                }
            }
            Event::Interrupted(_) => {
                // The system took the sound (a call, another app, a screen
                // reader): paused where it got to.
                self.base = self.resume_point();
                self.halt();
                if self.status.state == State::Playing {
                    self.status.state = State::Paused;
                }
            }
            Event::Failed(_, error) => self.fail(error),
            Event::Remote(_) => {}
        }
        self.publish();
    }

    /// The system's media controls: as the player's own buttons.
    fn remote(&mut self, control: Control) {
        if self.script.is_none() {
            return;
        }
        match control {
            Control::Toggle => self.command(Command::Toggle),
            Control::Play if self.status.state != State::Playing => self.command(Command::Toggle),
            Control::Pause => self.pause(),
            Control::Play => {}
            Control::Next => self.skip(1),
            Control::Previous => self.skip(-1),
        }
    }
}

#[cfg(test)]
#[path = "player_tests.rs"]
mod tests;
