use super::*;
use crate::manage::speech::script::Utterance;

/// What the test engine was asked.
#[derive(Clone, Debug, PartialEq)]
enum Call {
    Speak {
        id: u64,
        text: String,
        language: Option<String>,
        rate: Rate,
    },
    Stop,
    Pause,
    Resume,
    Idle,
}

#[derive(Default)]
struct Log {
    calls: Vec<Call>,
    events: Option<Events>,
    opened: usize,
}

/// An engine that writes down what it's asked, and pauses itself where
/// `native` (else, as Android's and Speech Dispatcher's, it can't).
struct Fake {
    log: Arc<Mutex<Log>>,
    native: bool,
}

impl Engine for Fake {
    fn speak(
        &mut self,
        id: u64,
        text: &str,
        language: Option<&str>,
        rate: Rate,
    ) -> anyhow::Result<()> {
        self.log.lock().unwrap().calls.push(Call::Speak {
            id,
            text: text.to_owned(),
            language: language.map(str::to_owned),
            rate,
        });
        Ok(())
    }
    fn stop(&mut self) {
        self.log.lock().unwrap().calls.push(Call::Stop);
    }
    fn pause(&mut self) -> bool {
        self.log.lock().unwrap().calls.push(Call::Pause);
        self.native
    }
    fn resume(&mut self) -> bool {
        self.log.lock().unwrap().calls.push(Call::Resume);
        self.native
    }
    fn idle(&mut self) {
        self.log.lock().unwrap().calls.push(Call::Idle);
    }
}

struct Rig {
    player: Player,
    log: Arc<Mutex<Log>>,
}

const WAIT: Duration = Duration::from_secs(5);

fn rig(native: bool) -> Rig {
    rig_failing(native, 0)
}

/// A player whose engine fails to open the first `failures` times.
fn rig_failing(native: bool, failures: usize) -> Rig {
    let log = Arc::new(Mutex::new(Log::default()));
    let theirs = log.clone();
    let open: Opener = Box::new(move |events| {
        let mut log = theirs.lock().unwrap();
        log.opened += 1;
        if log.opened <= failures {
            anyhow::bail!("no voices here");
        }
        log.events = Some(events);
        Ok(Box::new(Fake {
            log: theirs.clone(),
            native,
        }) as Box<dyn Engine>)
    });
    Rig {
        player: Player::with_engine(open, || {}),
        log,
    }
}

impl Rig {
    /// Waits until `until` holds of the status.
    fn status(&self, until: impl Fn(&Status) -> bool) -> Status {
        let started = Instant::now();
        loop {
            let status = self.player.status();
            if until(&status) {
                return status;
            }
            assert!(started.elapsed() < WAIT, "status stayed {status:?}");
            crate::sys::thread::sleep(Duration::from_millis(2));
        }
    }

    /// Waits for the engine's `n`th call (from 0), and gives it.
    fn call(&self, n: usize) -> Call {
        let started = Instant::now();
        loop {
            if let Some(call) = self.log.lock().unwrap().calls.get(n).cloned() {
                return call;
            }
            assert!(
                started.elapsed() < WAIT,
                "no call {n}: {:?}",
                self.log.lock().unwrap().calls
            );
            crate::sys::thread::sleep(Duration::from_millis(2));
        }
    }

    fn calls(&self) -> Vec<Call> {
        self.log.lock().unwrap().calls.clone()
    }

    /// Waits for the `n`th call to be a Speak, and gives its id and text.
    fn spoken(&self, n: usize) -> (u64, String) {
        match self.call(n) {
            Call::Speak { id, text, .. } => (id, text),
            other => panic!("call {n} is {other:?}, not Speak"),
        }
    }

    fn emit(&self, event: Event) {
        let events = self.log.lock().unwrap().events.clone().expect("opened");
        events.send(event);
    }
}

fn script(sentences: &[&str]) -> Script {
    let mut s = Script::new("Lunch");
    for sentence in sentences {
        s.utterances.push(Utterance {
            text: (*sentence).to_owned(),
            language: Some("en".into()),
        });
    }
    s
}

#[test]
fn utterances_are_read_in_order_to_the_end() {
    let rig = rig(false);
    rig.player
        .play(script(&["One fish.", "Two fish."]), 0, Rate::NORMAL);
    let (first, text) = rig.spoken(0);
    assert_eq!(text, "One fish.");
    let status = rig.status(|s| s.state == State::Playing);
    assert_eq!((status.index, status.count), (0, 2));
    assert_eq!(status.text, "One fish.");

    rig.emit(Event::Started(first));
    rig.emit(Event::Word {
        id: first,
        start: 4,
        len: None,
    });
    let status = rig.status(|s| s.word.is_some());
    assert_eq!(status.word, Some((4, 9)), "the word to the next space");

    rig.emit(Event::Done(first));
    let (second, text) = rig.spoken(1);
    assert_eq!(text, "Two fish.");
    assert!(second > first);
    rig.status(|s| s.index == 1 && s.word.is_none());

    rig.emit(Event::Done(second));
    let status = rig.status(|s| s.state == State::Finished);
    assert_eq!(status.index, 2);
    assert_eq!(rig.call(2), Call::Idle, "the sound is given back");
}

#[test]
fn a_pause_the_engine_cant_make_stops_and_goes_on_from_the_word() {
    let rig = rig(false);
    rig.player
        .play(script(&["Hello there world."]), 0, Rate::NORMAL);
    let (id, _) = rig.spoken(0);
    rig.emit(Event::Word {
        id,
        start: 6,
        len: Some(5),
    });
    rig.status(|s| s.word == Some((6, 11)));
    rig.player.toggle();
    rig.status(|s| s.state == State::Paused);
    assert_eq!(rig.call(1), Call::Pause);
    assert_eq!(rig.call(2), Call::Stop);

    rig.player.toggle();
    let (again, text) = rig.spoken(3);
    assert_eq!(text, "there world.");
    rig.status(|s| s.state == State::Playing);
    // The engine counts from where it was given the text.
    rig.emit(Event::Word {
        id: again,
        start: 6,
        len: Some(6),
    });
    let status = rig.status(|s| s.word == Some((12, 18)));
    assert_eq!(&status.text[12..18], "world.");
    // The first utterance's events no longer count.
    rig.emit(Event::Done(id));
    crate::sys::thread::sleep(Duration::from_millis(30));
    assert_eq!(rig.player.status().index, 0);
}

#[test]
fn an_engine_that_pauses_itself_goes_on_where_it_paused() {
    let rig = rig(true);
    rig.player.play(script(&["One.", "Two."]), 0, Rate::NORMAL);
    rig.spoken(0);
    rig.player.toggle();
    rig.status(|s| s.state == State::Paused);
    rig.player.toggle();
    rig.status(|s| s.state == State::Playing);
    assert_eq!(
        rig.calls()[1..],
        [Call::Pause, Call::Resume],
        "neither stopped nor spoken again"
    );
}

#[test]
fn a_new_speed_speaks_the_sentence_again_from_its_word() {
    let rig = rig(false);
    rig.player
        .play(script(&["Read this slowly please."]), 0, Rate::NORMAL);
    let (id, _) = rig.spoken(0);
    rig.emit(Event::Word {
        id,
        start: 10,
        len: Some(6),
    });
    rig.status(|s| s.word.is_some());
    rig.player.set_rate(Rate::new(150));
    match rig.call(2) {
        Call::Speak { text, rate, .. } => {
            assert_eq!(text, "slowly please.");
            assert_eq!(rate, Rate::new(150));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(rig.call(1), Call::Stop);
    assert_eq!(
        rig.status(|s| s.rate == Rate::new(150)).state,
        State::Playing
    );
}

#[test]
fn a_speed_set_while_paused_by_the_engine_applies_on_going_on() {
    let rig = rig(true);
    rig.player
        .play(script(&["Some words here."]), 0, Rate::NORMAL);
    let (id, _) = rig.spoken(0);
    rig.emit(Event::Word {
        id,
        start: 5,
        len: Some(5),
    });
    rig.status(|s| s.word.is_some());
    rig.player.toggle();
    rig.status(|s| s.state == State::Paused);
    rig.player.set_rate(Rate::new(200));
    rig.status(|s| s.rate == Rate::new(200));
    rig.player.toggle();
    match rig.call(3) {
        Call::Speak { text, rate, .. } => {
            assert_eq!(text, "words here.");
            assert_eq!(rate, Rate::new(200));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn skipping_moves_by_sentences_and_back_restarts_one_begun() {
    let rig = rig(false);
    rig.player.play(
        script(&["First one.", "Second one here.", "Third."]),
        0,
        Rate::NORMAL,
    );
    rig.spoken(0);
    rig.player.skip(1);
    let (id, text) = rig.spoken(2);
    assert_eq!(text, "Second one here.");
    rig.status(|s| s.index == 1);

    // Well into it: back to its start.
    rig.emit(Event::Word {
        id,
        start: 13,
        len: None,
    });
    rig.status(|s| s.word.is_some());
    rig.player.skip(-1);
    let (_, text) = rig.spoken(4);
    assert_eq!(text, "Second one here.");
    // At its start: to the one before.
    rig.player.skip(-1);
    let (_, text) = rig.spoken(6);
    assert_eq!(text, "First one.");
    rig.status(|s| s.index == 0);
    // Past the end: finished.
    rig.player.skip(5);
    rig.status(|s| s.state == State::Finished);
    // Back from the end: the last sentence.
    rig.player.skip(-1);
    rig.status(|s| s.state == State::Playing && s.index == 2);
}

#[test]
fn skipping_while_paused_stays_paused() {
    let rig = rig(false);
    rig.player
        .play(script(&["A one.", "A two."]), 0, Rate::NORMAL);
    rig.spoken(0);
    rig.player.toggle();
    rig.status(|s| s.state == State::Paused);
    rig.player.skip(1);
    let status = rig.status(|s| s.index == 1);
    assert_eq!(status.state, State::Paused);
    assert_eq!(status.text, "A two.");
    assert!(
        !rig.calls()[1..]
            .iter()
            .any(|c| matches!(c, Call::Speak { .. }))
    );
    let next = rig.calls().len();
    rig.player.toggle();
    assert_eq!(rig.spoken(next).1, "A two.");
}

#[test]
fn an_engine_that_cant_open_fails_and_is_opened_again_on_retry() {
    let rig = rig_failing(false, 1);
    rig.player.play(script(&["Hi there."]), 0, Rate::NORMAL);
    let status = rig.status(|s| s.state == State::Failed);
    assert_eq!(status.error.as_deref(), Some("no voices here"));
    rig.player.toggle();
    assert_eq!(rig.spoken(0).1, "Hi there.");
    let status = rig.status(|s| s.state == State::Playing);
    assert_eq!(status.error, None);
    assert_eq!(rig.log.lock().unwrap().opened, 2);
}

#[test]
fn a_failure_while_speaking_is_shown_and_lets_the_engine_go() {
    let rig = rig(false);
    rig.player.play(script(&["Hi there."]), 0, Rate::NORMAL);
    let (id, _) = rig.spoken(0);
    rig.emit(Event::Failed(id, "the voice broke".into()));
    let status = rig.status(|s| s.state == State::Failed);
    assert_eq!(status.error.as_deref(), Some("the voice broke"));
    rig.player.toggle();
    rig.status(|s| s.state == State::Playing);
    assert_eq!(rig.log.lock().unwrap().opened, 2);
}

#[test]
fn an_interruption_pauses_at_the_word_reached() {
    let rig = rig(false);
    rig.player
        .play(script(&["Call me back later."]), 0, Rate::NORMAL);
    let (id, _) = rig.spoken(0);
    rig.emit(Event::Word {
        id,
        start: 8,
        len: Some(4),
    });
    rig.status(|s| s.word.is_some());
    rig.emit(Event::Interrupted(id));
    rig.status(|s| s.state == State::Paused);
    rig.player.toggle();
    let (_, text) = rig.spoken(2);
    assert_eq!(text, "back later.");
}

#[test]
fn stopping_forgets_the_script_and_gives_the_sound_back() {
    let rig = rig(false);
    rig.player.play(script(&["One.", "Two."]), 1, Rate::NORMAL);
    assert_eq!(rig.spoken(0).1, "Two.");
    rig.player.stop();
    let status = rig.status(|s| s.state == State::Idle);
    assert_eq!((status.count, status.text.as_str()), (0, ""));
    assert_eq!(rig.call(1), Call::Stop);
    assert_eq!(rig.call(2), Call::Idle);
    // Nothing to go on with.
    rig.player.toggle();
    crate::sys::thread::sleep(Duration::from_millis(30));
    assert_eq!(rig.calls().len(), 3);
}

#[test]
fn playing_again_replaces_what_was_read_and_counts_a_new_run() {
    let rig = rig(false);
    rig.player.play(script(&["Old."]), 0, Rate::NORMAL);
    let (old, _) = rig.spoken(0);
    let first = rig.status(|s| s.state == State::Playing).run;
    rig.player.play(script(&["New one."]), 0, Rate::new(125));
    assert_eq!(rig.call(1), Call::Stop);
    assert_eq!(rig.spoken(2).1, "New one.");
    let status = rig.status(|s| s.text == "New one.");
    assert_eq!(status.run, first + 1);
    // The old utterance's end changes nothing.
    rig.emit(Event::Done(old));
    crate::sys::thread::sleep(Duration::from_millis(30));
    assert_eq!(rig.player.status().state, State::Playing);
}

#[test]
fn an_empty_script_is_finished_at_once() {
    let rig = rig(false);
    rig.player.play(Script::new("Nothing"), 0, Rate::NORMAL);
    let status = rig.status(|s| s.state == State::Finished);
    assert_eq!(status.count, 0);
    assert!(rig.calls().is_empty());
    assert_eq!(rig.log.lock().unwrap().opened, 0);
}

#[test]
fn words_outside_the_text_are_ignored() {
    let rig = rig(false);
    rig.player.play(script(&["Short."]), 0, Rate::NORMAL);
    let (id, _) = rig.spoken(0);
    rig.emit(Event::Word {
        id,
        start: 400,
        len: Some(3),
    });
    rig.emit(Event::Word {
        id,
        start: 0,
        len: Some(5),
    });
    let status = rig.status(|s| s.word.is_some());
    assert_eq!(status.word, Some((0, 5)));
}

#[test]
fn dropping_the_player_stops_the_engine() {
    let rig = rig(false);
    rig.player.play(script(&["Going."]), 0, Rate::NORMAL);
    rig.spoken(0);
    let log = rig.log.clone();
    drop(rig.player);
    let started = Instant::now();
    while !log.lock().unwrap().calls.contains(&Call::Stop) {
        assert!(started.elapsed() < WAIT);
        crate::sys::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn languages_are_handed_to_the_engine() {
    let rig = rig(false);
    let mut s = script(&["Hallo."]);
    s.utterances[0].language = Some("de".into());
    rig.player.play(s, 0, Rate::NORMAL);
    match rig.call(0) {
        Call::Speak { language, .. } => assert_eq!(language.as_deref(), Some("de")),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_systems_media_controls_drive_the_player() {
    use crate::manage::speech::engine::Control;
    let rig = rig(true);
    rig.player
        .play(script(&["One.", "Two.", "Three."]), 0, Rate::NORMAL);
    rig.spoken(0);
    rig.emit(Event::Remote(Control::Pause));
    rig.status(|s| s.state == State::Paused);
    rig.emit(Event::Remote(Control::Play));
    rig.status(|s| s.state == State::Playing);
    // Play while playing changes nothing.
    rig.emit(Event::Remote(Control::Play));
    rig.emit(Event::Remote(Control::Toggle));
    rig.status(|s| s.state == State::Paused);
    rig.emit(Event::Remote(Control::Toggle));
    rig.status(|s| s.state == State::Playing);
    rig.emit(Event::Remote(Control::Next));
    rig.status(|s| s.index == 1);
    rig.emit(Event::Remote(Control::Previous));
    rig.status(|s| s.index == 0);
    assert_eq!(
        rig.calls()
            .iter()
            .filter(|c| matches!(c, Call::Pause))
            .count(),
        2
    );
}

#[test]
fn the_engine_is_told_what_is_read_once_a_run() {
    #[derive(Default)]
    struct Titles(Vec<String>);
    struct Titled(Arc<Mutex<Titles>>);
    impl Engine for Titled {
        fn speak(&mut self, _: u64, _: &str, _: Option<&str>, _: Rate) -> anyhow::Result<()> {
            Ok(())
        }
        fn stop(&mut self) {}
        fn now_playing(&mut self, title: &str) {
            self.0.lock().unwrap().0.push(title.to_owned());
        }
    }
    let titles = Arc::new(Mutex::new(Titles::default()));
    let theirs = titles.clone();
    let player = Player::with_engine(
        Box::new(move |_| Ok(Box::new(Titled(theirs.clone())) as Box<dyn Engine>)),
        || {},
    );
    player.play(script(&["One.", "Two."]), 0, Rate::NORMAL);
    player.skip(1);
    let mut other = script(&["Else."]);
    other.title = "Dinner".into();
    player.play(other, 0, Rate::NORMAL);
    let started = Instant::now();
    while titles.lock().unwrap().0.len() < 2 {
        assert!(started.elapsed() < WAIT);
        crate::sys::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(titles.lock().unwrap().0, ["Lunch", "Dinner"]);
}
