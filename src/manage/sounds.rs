//! Notification sounds: the one new mail (and reminders and the rest)
//! make, and one for each account that wants its own.
//!
//! - **System** is the system's own notification sound, played by the
//!   notification itself (on Linux the notification server decides).
//! - **Silent** shows notifications without a sound.
//! - **Built-in** sounds are Picacho's own short tones, made here rather
//!   than kept as files, and a **file** is one the person chose (WAV, Ogg
//!   Vorbis, MP3 or FLAC), copied into the `sounds` folder of Picacho's
//!   settings folder so moving the original doesn't silence it. Both are
//!   played by Picacho (on desktops), the notification itself shown
//!   silently.
//!
//! The choices are kept in the `inbox-control` preference, with the rest
//! of what decides notifications (`inbox_control::Notifications::sounds`),
//! and each process that shows notifications keeps a copy (`load`, `set`)
//! for `for_account`. Phones leave sounds to the system's own settings
//! for the app.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Picacho's own sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Builtin {
    /// Two notes, rising.
    Chime,
    /// One high, short note.
    Ping,
    /// A drop of water: a quick falling note.
    Droplet,
    /// A struck bell, ringing out.
    Bell,
    /// Three soft notes, rising.
    Arpeggio,
}
impl Builtin {
    pub const ALL: [Self; 5] = [
        Self::Chime,
        Self::Ping,
        Self::Droplet,
        Self::Bell,
        Self::Arpeggio,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Chime => t!("sounds-chime"),
            Self::Ping => t!("sounds-ping"),
            Self::Droplet => t!("sounds-droplet"),
            Self::Bell => t!("sounds-bell"),
            Self::Arpeggio => t!("sounds-arpeggio"),
        }
    }
}

/// What a notification sounds like.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sound {
    /// The system's notification sound.
    #[default]
    System,
    /// No sound.
    Silent,
    Builtin(Builtin),
    /// A sound file (its path).
    File(PathBuf),
}
impl Sound {
    /// Its name, for Settings.
    pub fn label(&self) -> String {
        match self {
            Self::System => t!("sounds-system").into(),
            Self::Silent => t!("sounds-silent").into(),
            Self::Builtin(b) => b.label().into(),
            Self::File(path) => path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string()),
        }
    }
    /// Whether Picacho plays it itself (the notification shown silently).
    pub fn played_here(&self) -> bool {
        matches!(self, Self::Builtin(_) | Self::File(_))
    }
}

/// The sound for all notifications, and those accounts have of their own.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundSettings {
    #[serde(skip_serializing_if = "is_system")]
    pub default: Sound,
    /// By account id; an account without one makes the default sound.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub accounts: BTreeMap<String, Sound>,
}
fn is_system(sound: &Sound) -> bool {
    *sound == Sound::System
}
impl SoundSettings {
    /// The sound of a notification for `account` (an id), or of one that
    /// isn't any account's.
    pub fn for_account(&self, account: Option<&str>) -> Sound {
        account
            .and_then(|a| self.accounts.get(a))
            .unwrap_or(&self.default)
            .clone()
    }
    /// Gives `account` a sound of its own, or (`None`) makes it the
    /// default's again.
    pub fn set_account(&mut self, account: &str, sound: Option<Sound>) {
        match sound {
            Some(s) => {
                self.accounts.insert(account.to_owned(), s);
            }
            None => {
                self.accounts.remove(account);
            }
        }
    }
    /// Forgets the sounds of accounts no longer here.
    pub fn retain_accounts(&mut self, present: impl Fn(&str) -> bool) {
        self.accounts.retain(|a, _| present(a));
    }
}

/// This process's copy of the settings, for notifications.
static CURRENT: Mutex<Option<SoundSettings>> = Mutex::new(None);

/// Keeps `settings` for this process's notifications (Settings changed).
pub fn set(settings: &SoundSettings) {
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = Some(settings.clone());
}

/// Reads the settings from `store` for this process's notifications:
/// every process that shows them loads them as it opens the store, and the
/// background ones before each check, since Settings may change them in
/// the window meanwhile.
pub fn load(store: &super::store::Store) {
    set(&super::inbox_control::InboxControl::load(store)
        .notifications
        .sounds);
}

/// The sound of a notification for `account` (an id), as last loaded.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub fn for_account(account: Option<&str>) -> Sound {
    CURRENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|s| s.for_account(account))
        .unwrap_or_default()
}

/// The folder chosen sound files are copied into, for the store in `data`.
pub fn dir_for(data: &Path) -> PathBuf {
    super::paths::config_dir_for(data).join("sounds")
}

/// File extensions of the sounds that can be played.
pub const EXTENSIONS: [&str; 6] = ["wav", "ogg", "oga", "mp3", "flac", "m4a"];

/// Copies the sound file at `from` into `dir` (unless it is there
/// already), checking that it can be played, and returns the copy's path.
pub fn adopt(from: &Path, dir: &Path) -> anyhow::Result<PathBuf> {
    let extension = from
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    anyhow::ensure!(
        EXTENSIONS.contains(&extension.as_str()),
        t!("sounds-unsupported-file")
    );
    let size = crate::sys::fs::metadata(from)?.len();
    // A notification's sound is a few seconds long; a song isn't one.
    anyhow::ensure!(size <= MOST_BYTES, t!("sounds-file-too-large"));
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let file = crate::sys::fs::File::open(from)?;
        rodio::Decoder::try_from(file)
            .map_err(|_| anyhow::anyhow!(t!("sounds-unreadable-file")))?;
    }
    if from.parent().is_some_and(|p| same_dir(p, dir)) {
        return Ok(from.to_owned());
    }
    crate::sys::fs::create_dir_all(dir)?;
    let name = from
        .file_name()
        .ok_or_else(|| anyhow::anyhow!(t!("sounds-unsupported-file")))?;
    let mut to = dir.join(name);
    // Another file of that name already: numbered, unless it is the same.
    let stem = from
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut n = 2;
    while to.exists() {
        if crate::sys::fs::read(&to).ok() == crate::sys::fs::read(from).ok() {
            return Ok(to);
        }
        to = dir.join(format!("{stem} {n}.{extension}"));
        n += 1;
    }
    crate::sys::fs::copy(from, &to)?;
    Ok(to)
}
/// The largest sound file taken.
const MOST_BYTES: u64 = 5 * 1024 * 1024;

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// The sample rate built-in sounds are made at.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub const RATE: u32 = 44_100;

/// A built-in sound's samples (mono, `RATE`), between -1 and 1.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub fn samples(sound: Builtin) -> Vec<f32> {
    // (frequency in Hz, start in seconds, length in seconds, loudness,
    // how fast it fades: higher is quicker)
    let notes: &[(f32, f32, f32, f32, f32)] = match sound {
        // E6 then A6.
        Builtin::Chime => &[(1318.5, 0., 0.45, 0.5, 7.), (1760., 0.12, 0.6, 0.5, 6.)],
        Builtin::Ping => &[(1975.5, 0., 0.35, 0.55, 11.)],
        Builtin::Droplet => &[(0., 0., 0.18, 0.6, 16.)],
        // A5 with a bell's inharmonic partials.
        Builtin::Bell => &[
            (880., 0., 1.2, 0.45, 3.5),
            (880. * 2.76, 0., 0.8, 0.18, 6.),
            (880. * 5.4, 0., 0.4, 0.08, 10.),
        ],
        // C6, E6, G6.
        Builtin::Arpeggio => &[
            (1046.5, 0., 0.35, 0.4, 9.),
            (1318.5, 0.09, 0.35, 0.4, 9.),
            (1568., 0.18, 0.5, 0.4, 7.),
        ],
    };
    let end = notes
        .iter()
        .map(|(_, start, len, ..)| start + len)
        .fold(0., f32::max);
    let mut out = vec![0f32; (end * RATE as f32).ceil() as usize];
    for &(frequency, start, len, loudness, fade) in notes {
        let first = (start * RATE as f32) as usize;
        let count = (len * RATE as f32) as usize;
        let mut phase = 0f32;
        for i in 0..count {
            let t = i as f32 / RATE as f32;
            // A droplet falls from 1400 Hz to 500 Hz.
            let f = if frequency == 0. {
                1400. - 900. * (t / len)
            } else {
                frequency
            };
            phase += std::f32::consts::TAU * f / RATE as f32;
            // A few milliseconds' rise, so it doesn't click, then a fade.
            let attack = (t / 0.004).min(1.);
            // Silent by the note's end.
            let tail = ((len - t) / 0.02).clamp(0., 1.);
            let envelope = attack * (-fade * t).exp() * tail;
            if let Some(s) = out.get_mut(first + i) {
                *s += phase.sin() * loudness * envelope;
            }
        }
    }
    for s in &mut out {
        *s = s.clamp(-1., 1.);
    }
    out
}

/// When a sound last started, so mail announced for several accounts at
/// once makes one sound rather than a jumble.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
static LAST: Mutex<Option<web_time::Instant>> = Mutex::new(None);

/// Plays `sound` if Picacho plays it (a built-in sound or a file), on a
/// thread of its own; another sound started in the last moment keeps it
/// quiet, unless `preview` (Settings playing what was chosen).
pub fn play(sound: &Sound, preview: bool) {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let _ = (sound, preview);
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        // Tests choose sounds without hearing them.
        if !sound.played_here() || cfg!(test) {
            return;
        }
        {
            let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
            let now = web_time::Instant::now();
            if !preview
                && last.is_some_and(|t| now.duration_since(t) < std::time::Duration::from_secs(2))
            {
                return;
            }
            *last = Some(now);
        }
        let sound = sound.clone();
        crate::sys::thread::spawn(move || {
            if let Err(e) = play_now(&sound) {
                eprintln!("Picacho: couldn't play the notification sound: {e:#}");
            }
        });
    }
}

/// Plays `sound` to its end on this thread.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn play_now(sound: &Sound) -> anyhow::Result<()> {
    use rodio::Source;
    let mut stream = rodio::DeviceSinkBuilder::open_default_sink()?;
    stream.log_on_drop(false);
    let sink = rodio::Player::connect_new(stream.mixer());
    match sound {
        Sound::Builtin(b) => sink.append(rodio::buffer::SamplesBuffer::new(
            rodio::nz!(1),
            const { std::num::NonZero::new(RATE).unwrap() },
            samples(*b),
        )),
        Sound::File(path) => {
            let file = crate::sys::fs::File::open(path)?;
            // At most a few seconds of it.
            sink.append(rodio::Decoder::try_from(file)?.take_duration(LONGEST));
        }
        Sound::System | Sound::Silent => return Ok(()),
    }
    sink.sleep_until_end();
    // The device's buffer plays out before the stream closes.
    crate::sys::thread::sleep(std::time::Duration::from_millis(150));
    Ok(())
}
/// The longest a sound file plays.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const LONGEST: std::time::Duration = std::time::Duration::from_secs(8);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_without_a_sound_make_the_default_one() {
        let mut s = SoundSettings::default();
        assert_eq!(s.for_account(Some("a")), Sound::System);
        s.default = Sound::Builtin(Builtin::Chime);
        s.set_account("b", Some(Sound::Silent));
        assert_eq!(s.for_account(Some("a")), Sound::Builtin(Builtin::Chime));
        assert_eq!(s.for_account(Some("b")), Sound::Silent);
        assert_eq!(s.for_account(None), Sound::Builtin(Builtin::Chime));
        s.set_account("b", None);
        assert_eq!(s.for_account(Some("b")), Sound::Builtin(Builtin::Chime));
        s.set_account("c", Some(Sound::Silent));
        s.retain_accounts(|a| a != "c");
        assert!(s.accounts.is_empty());
    }

    #[test]
    fn settings_round_trip_and_stay_small() {
        assert_eq!(
            serde_json::to_string(&SoundSettings::default()).unwrap(),
            "{}"
        );
        let mut s = SoundSettings {
            default: Sound::File("/x/ding.ogg".into()),
            ..Default::default()
        };
        s.set_account("a", Some(Sound::Builtin(Builtin::Bell)));
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(
            json,
            r#"{"default":{"file":"/x/ding.ogg"},"accounts":{"a":{"builtin":"bell"}}}"#
        );
        assert_eq!(serde_json::from_str::<SoundSettings>(&json).unwrap(), s);
        assert_eq!(s.default.label(), "ding");
    }

    #[test]
    fn built_in_sounds_are_short_and_never_clip() {
        for b in Builtin::ALL {
            let s = samples(b);
            let seconds = s.len() as f32 / RATE as f32;
            assert!((0.1..=1.5).contains(&seconds), "{b:?}: {seconds}s");
            assert!(s.iter().all(|x| (-1. ..=1.).contains(x)));
            // They start and end silently, without a click.
            assert!(s[0].abs() < 0.05 && s[s.len() - 1].abs() < 0.05, "{b:?}");
            assert!(s.iter().any(|x| x.abs() > 0.2), "{b:?} is too quiet");
        }
    }

    #[test]
    fn chosen_files_are_copied_once() {
        let from = crate::sys::temp_dir().join(format!("picacho-sound-{}", std::process::id()));
        let dir = from.join("sounds");
        crate::sys::fs::create_dir_all(&from).unwrap();
        // Not a sound.
        let text = from.join("notes.txt");
        crate::sys::fs::write(&text, "hello").unwrap();
        assert!(adopt(&text, &dir).is_err());
        // A tiny WAV: 16-bit mono, a few samples.
        let wav = from.join("Ding.wav");
        crate::sys::fs::write(&wav, tiny_wav()).unwrap();
        let copy = adopt(&wav, &dir).unwrap();
        assert_eq!(copy, dir.join("Ding.wav"));
        // The same file again: the same copy; the copy itself: kept.
        assert_eq!(adopt(&wav, &dir).unwrap(), copy);
        assert_eq!(adopt(&copy, &dir).unwrap(), copy);
        // Another file of that name: numbered.
        let other = from.join("other");
        crate::sys::fs::create_dir_all(&other).unwrap();
        let mut bytes = tiny_wav();
        *bytes.last_mut().unwrap() = 7;
        crate::sys::fs::write(other.join("Ding.wav"), bytes).unwrap();
        assert_eq!(
            adopt(&other.join("Ding.wav"), &dir).unwrap(),
            dir.join("Ding 2.wav")
        );
        let _ = crate::sys::fs::remove_dir_all(&from);
    }

    fn tiny_wav() -> Vec<u8> {
        let data: Vec<u8> = [0i16, 1000, -1000, 0]
            .iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();
        let mut w = Vec::new();
        w.extend(b"RIFF");
        w.extend(&(36 + data.len() as u32).to_le_bytes());
        w.extend(b"WAVEfmt ");
        w.extend(&16u32.to_le_bytes());
        w.extend(&1u16.to_le_bytes()); // PCM
        w.extend(&1u16.to_le_bytes()); // mono
        w.extend(&8000u32.to_le_bytes());
        w.extend(&16000u32.to_le_bytes());
        w.extend(&2u16.to_le_bytes());
        w.extend(&16u16.to_le_bytes());
        w.extend(b"data");
        w.extend(&(data.len() as u32).to_le_bytes());
        w.extend(data);
        w
    }
}
