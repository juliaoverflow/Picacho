//! Voice notes: short recordings made in the composer and sent as an Ogg
//! Opus attachment (`audio/ogg`, RFC 7845), and played in the reader with
//! their waveform.
//!
//! `Recorder` takes the default microphone, mixed to one channel, at most
//! `LONGEST`: on computers through cpal (on a thread of its own: a stream
//! isn't `Send` everywhere), on phones through the system's recorder
//! (`phone`). `encode` resamples it to 48 kHz and writes it as speech at
//! `BITRATE`, its end trimmed exactly. `decode` reads any Ogg Opus file
//! back (bounded by `MOST_BYTES` and `MOST_PLAYED`) to one channel at
//! `PLAY_RATE`, `peaks` makes its waveform, and `Player` plays it with
//! rodio on a thread of its own, its position read by the window. Phones
//! have no `Player` (no rodio there): they open voice notes with the
//! system's app.
// Phones don't play voice notes themselves: `decode`, `peaks` and the
// rest of the reader's side are the desktop's.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use anyhow::{Context as _, Result, bail, ensure};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The longest recording.
pub const LONGEST: Duration = Duration::from_secs(5 * 60);
/// The rate recordings are encoded at.
const RATE: u32 = 48_000;
/// Speech, mono: about 240 KB a minute.
const BITRATE: i32 = 32_000;
/// The rate a voice note is played at: speech needs no more.
pub const PLAY_RATE: u32 = 24_000;
/// The largest attachment played.
pub const MOST_BYTES: usize = 32 << 20;
/// The most of one that's played.
const MOST_PLAYED: Duration = Duration::from_secs(15 * 60);
/// The bars of a waveform.
pub const BARS: usize = 56;

/// Whether an attachment is a recording the reader plays: Ogg Opus by its
/// type or name (an Ogg that turns out to be Vorbis fails to `decode`).
pub fn is_voice_note(mime: &str, name: &str) -> bool {
    let mime = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let name = name.to_ascii_lowercase();
    matches!(mime.as_str(), "audio/opus" | "audio/x-opus+ogg")
        || name.ends_with(".opus")
        || (matches!(mime.as_str(), "audio/ogg" | "application/ogg")
            && (name.ends_with(".oga") || name.ends_with(".ogg")))
}

/// The file name of a voice note recorded at `at`.
pub fn file_name(at: chrono::DateTime<chrono::Local>) -> String {
    let time = at.format("%Y-%m-%d %H.%M.%S").to_string();
    // `safe_file_name` takes Fluent's isolation marks out too.
    let name = t!("voice-note-file-name", time = time);
    format!(
        "{}.opus",
        crate::manage::backend::opened::safe_file_name(&name)
    )
}

/// `samples` (one channel at `from` Hz) at `to` Hz, linearly.
pub fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || samples.is_empty() || from == 0 {
        return samples.to_vec();
    }
    let len = (samples.len() as u64 * to as u64 / from as u64) as usize;
    let step = from as f64 / to as f64;
    (0..len)
        .map(|i| {
            let at = i as f64 * step;
            let j = at as usize;
            let frac = (at - j as f64) as f32;
            let a = samples[j.min(samples.len() - 1)];
            let b = samples[(j + 1).min(samples.len() - 1)];
            a + (b - a) * frac
        })
        .collect()
}

/// `samples` (one channel at `rate` Hz) as an Ogg Opus file.
pub fn encode(samples: &[f32], rate: u32) -> Result<Vec<u8>> {
    use opus_pure::{Application, MAX_PACKET_BYTES, OggOpusWriter, OpusEncoder, OpusHead, Signal};
    ensure!(!samples.is_empty(), t!("voice-note-empty"));
    let pcm = resample(samples, rate, RATE);
    let mut encoder = OpusEncoder::new(RATE as i32, 1, Application::Voip)?;
    encoder.bitrate_bps = BITRATE;
    encoder.signal_type = Some(Signal::Voice);
    let head = OpusHead::for_encoder(&encoder, rate);
    let frame = (RATE / 50) as usize;
    // The encoder runs `pre_skip` behind: that much silence more brings
    // the last of it out, and the final granule says where it ends.
    let frames = (pcm.len() + head.pre_skip as usize).div_ceil(frame);
    let end = u64::from(head.pre_skip) + pcm.len() as u64;
    let mut writer = OggOpusWriter::new(Vec::new(), head)?;
    let mut packet = vec![0u8; MAX_PACKET_BYTES];
    let mut block = vec![0f32; frame];
    for i in 0..frames {
        let start = (i * frame).min(pcm.len());
        let stop = (start + frame).min(pcm.len());
        block[..stop - start].copy_from_slice(&pcm[start..stop]);
        block[stop - start..].fill(0.);
        let n = encoder.encode(&block, frame, &mut packet)?;
        if i + 1 == frames {
            let left = end.saturating_sub(writer.granule().max(0) as u64);
            writer.write_packet_with_duration(&packet[..n], left as u32)?;
        } else {
            writer.write_packet(&packet[..n])?;
        }
    }
    Ok(writer.finish()?)
}

/// A recording decoded: one channel at `PLAY_RATE`.
#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub samples: Vec<f32>,
}

impl Clip {
    pub fn duration(&self) -> Duration {
        Duration::from_secs_f64(self.samples.len() as f64 / PLAY_RATE as f64)
    }
}

/// An Ogg Opus file decoded (its first `MOST_PLAYED`).
pub fn decode(bytes: &[u8]) -> Result<Clip> {
    use opus_pure::{MAX_PACKET_SAMPLES, OggOpusReader, Trim};
    ensure!(bytes.len() <= MOST_BYTES, t!("voice-note-too-long"));
    let mut reader =
        OggOpusReader::new(std::io::Cursor::new(bytes)).context(t!("voice-note-unreadable"))?;
    let head = reader.head().clone();
    let channels = head.channel_count as usize;
    if channels == 0 {
        bail!(t!("voice-note-unreadable"));
    }
    let rate = PLAY_RATE as i32;
    let mut decoder = head.decoder(rate).context(t!("voice-note-unreadable"))?;
    let mut trim = Trim::new(&head, rate, channels).context(t!("voice-note-unreadable"))?;
    let mut block = vec![0f32; MAX_PACKET_SAMPLES * channels];
    let most = (MOST_PLAYED.as_secs() as usize) * PLAY_RATE as usize;
    let mut samples = Vec::new();
    for packet in reader.packets() {
        let packet = packet.context(t!("voice-note-unreadable"))?;
        let n = decoder
            .decode(&packet.data, MAX_PACKET_SAMPLES, &mut block)
            .context(t!("voice-note-unreadable"))?;
        let kept = trim.keep(&packet, &block[..n * channels]);
        samples.extend(
            kept.chunks_exact(channels)
                .map(|f| (f.iter().sum::<f32>() / channels as f32).clamp(-1., 1.)),
        );
        if samples.len() >= most {
            samples.truncate(most);
            break;
        }
    }
    ensure!(!samples.is_empty(), t!("voice-note-unreadable"));
    Ok(Clip { samples })
}

/// The waveform of `samples`: `bars` heights from 0 to 1, the loudest 1,
/// on a square-root scale so quiet speech still shows.
pub fn peaks(samples: &[f32], bars: usize) -> Vec<f32> {
    if bars == 0 {
        return vec![];
    }
    if samples.is_empty() {
        return vec![0.; bars];
    }
    let per = samples.len().div_ceil(bars).max(1);
    let mut out: Vec<f32> = (0..bars)
        .map(|i| {
            let start = (i * per).min(samples.len());
            let end = (start + per).min(samples.len());
            let part = &samples[start..end];
            if part.is_empty() {
                return 0.;
            }
            let power = part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32;
            power.sqrt()
        })
        .collect();
    let loudest = out.iter().cloned().fold(0f32, f32::max);
    if loudest > 1e-4 {
        for p in &mut out {
            *p = (*p / loudest).sqrt();
        }
    } else {
        out.fill(0.);
    }
    out
}

/// "1:05": a time as the player shows it.
pub fn clock(time: Duration) -> String {
    let s = time.as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub use desktop::Player;
#[cfg(any(target_os = "android", target_os = "ios"))]
pub use phone::{ended, heard};

/// Whether the reader plays voice notes itself. Phones open them with the
/// system's app; every system records them (`Recorder`).
pub const PLAYS: bool = cfg!(not(any(target_os = "android", target_os = "ios")));

/// What a `Recorder` and whatever feeds it share.
#[derive(Default)]
struct Shared {
    /// The latest block's loudest sample, as `f32` bits.
    level: AtomicU32,
    /// Samples taken.
    taken: AtomicU64,
    /// The microphone's rate, once open.
    rate: AtomicU32,
    /// It stopped by itself at `LONGEST`.
    full: AtomicBool,
    failure: Mutex<Option<String>>,
    samples: Mutex<Vec<f32>>,
    /// The phone's recorder let go of the microphone.
    #[cfg(any(target_os = "android", target_os = "ios", test))]
    ended: (Mutex<bool>, std::sync::Condvar),
}

impl Shared {
    /// Opened at `rate`: what comes after is at that rate.
    fn open(&self, rate: u32) {
        self.rate.store(rate, Ordering::Relaxed);
    }

    /// One more block, one channel already, kept up to `LONGEST`.
    fn take(&self, block: impl Iterator<Item = f32>) {
        let most = self.rate.load(Ordering::Relaxed) as usize * LONGEST.as_secs() as usize;
        let mut kept = self.samples.lock().unwrap_or_else(|e| e.into_inner());
        let mut loudest = 0f32;
        for s in block {
            let s = if s.is_finite() { s.clamp(-1., 1.) } else { 0. };
            loudest = loudest.max(s.abs());
            if kept.len() < most {
                kept.push(s);
            }
        }
        self.level.store(loudest.to_bits(), Ordering::Relaxed);
        self.taken.store(kept.len() as u64, Ordering::Relaxed);
        if kept.len() >= most {
            self.full.store(true, Ordering::Relaxed);
        }
    }

    fn fail(&self, why: String) {
        *self.failure.lock().unwrap_or_else(|e| e.into_inner()) = Some(why);
    }

    fn recorded(&self) -> Recorded {
        Recorded {
            samples: std::mem::take(&mut *self.samples.lock().unwrap_or_else(|e| e.into_inner())),
            rate: self.rate.load(Ordering::Relaxed),
        }
    }
}

/// What was recorded: one channel at `rate` Hz.
pub struct Recorded {
    pub samples: Vec<f32>,
    pub rate: u32,
}

/// A recording from the microphone, until `finish`ed or dropped.
pub struct Recorder {
    shared: Arc<Shared>,
    inner: Option<imp::Inner>,
}

impl Recorder {
    /// Starts recording. A phone may ask first whether Picacho may use the
    /// microphone; a refusal comes back as a `failure`.
    pub fn start() -> Result<Recorder> {
        let shared = Arc::new(Shared::default());
        let inner = imp::start(&shared)?;
        Ok(Recorder {
            shared,
            inner: Some(inner),
        })
    }

    /// How loud it is now, 0 to 1.
    pub fn level(&self) -> f32 {
        f32::from_bits(self.shared.level.load(Ordering::Relaxed))
    }

    /// How long it has recorded.
    pub fn elapsed(&self) -> Duration {
        let rate = self.shared.rate.load(Ordering::Relaxed);
        if rate == 0 {
            return Duration::ZERO;
        }
        Duration::from_secs_f64(self.shared.taken.load(Ordering::Relaxed) as f64 / rate as f64)
    }

    /// Whether it reached `LONGEST` and stopped taking more.
    pub fn full(&self) -> bool {
        self.shared.full.load(Ordering::Relaxed)
    }

    /// Why it stopped, when it failed.
    pub fn failure(&self) -> Option<String> {
        self.shared
            .failure
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Stops, and gives what was recorded once the microphone is let go.
    pub fn finish(mut self) -> Result<Recorded> {
        match self.inner.take() {
            Some(inner) => imp::finish(inner, &self.shared),
            None => bail!(t!("voice-note-failed")),
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        if let Some(inner) = self.inner.take() {
            imp::stop(inner);
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use desktop as imp;
#[cfg(any(target_os = "android", target_os = "ios"))]
use phone as imp;

/// Phones record with the system's own recorder: `AudioRecord` on Android
/// (`VoiceRecorder.java`, through src/android.rs `voice_note_*`) and
/// AVAudioEngine on iOS (`packaging/apple/voice_note.swift`). Each
/// recording is a session with an id; the platform hands its samples to
/// `heard` and says it let go of the microphone with `ended`.
#[cfg(any(target_os = "android", target_os = "ios", test))]
mod phone {
    use super::*;

    /// `ended`'s kinds, as the platforms send them.
    pub const ENDED: i32 = 1;
    pub const FAILED_DENIED: i32 = 2;
    pub const FAILED_MICROPHONE: i32 = 3;
    pub const FAILED_BUSY: i32 = 4;

    /// How long `finish` waits for the platform to let go of the
    /// microphone.
    const STOP_WAIT: Duration = Duration::from_secs(3);
    /// The most samples taken from one call of `heard`: a second at the
    /// highest rate a phone records at.
    pub(super) const MOST_HEARD: usize = 192_000;
    /// The rates a phone's microphone is believed at.
    const RATES: std::ops::RangeInclusive<u32> = 8_000..=192_000;

    static NEXT: AtomicU64 = AtomicU64::new(1);
    /// The recording under way: one at a time, as there's one microphone.
    static CURRENT: Mutex<Option<(u64, Arc<Shared>)>> = Mutex::new(None);

    pub(super) struct Inner {
        id: u64,
    }
    #[cfg(test)]
    impl Inner {
        pub(super) fn id_for_tests(&self) -> u64 {
            self.id
        }
    }

    fn current(id: u64) -> Option<Arc<Shared>> {
        CURRENT
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .filter(|(at, _)| *at == id)
            .map(|(_, s)| s.clone())
    }

    fn forget(id: u64) {
        let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
        if current.as_ref().is_some_and(|(at, _)| *at == id) {
            *current = None;
        }
    }

    pub(super) fn start(shared: &Arc<Shared>) -> Result<Inner> {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = Some((id, shared.clone()));
        if !platform::start(id) {
            forget(id);
            bail!(t!("voice-note-no-microphone"));
        }
        Ok(Inner { id })
    }

    pub(super) fn finish(inner: Inner, shared: &Shared) -> Result<Recorded> {
        platform::stop(inner.id);
        let (lock, signal) = &shared.ended;
        let done = lock.lock().unwrap_or_else(|e| e.into_inner());
        let _ = signal
            .wait_timeout_while(done, STOP_WAIT, |done| !*done)
            .unwrap_or_else(|e| e.into_inner());
        forget(inner.id);
        let recorded = shared.recorded();
        if recorded.samples.is_empty()
            && let Some(why) = shared
                .failure
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone()
        {
            bail!(why);
        }
        Ok(recorded)
    }

    pub(super) fn stop(inner: Inner) {
        platform::stop(inner.id);
        forget(inner.id);
    }

    /// Samples session `id` heard: one channel at `rate` Hz. A rate that
    /// changes along the way (another microphone plugged in) is brought
    /// back to the first.
    pub fn heard(id: u64, rate: u32, samples: &[f32]) {
        let Some(shared) = current(id) else {
            return;
        };
        if !RATES.contains(&rate) {
            return;
        }
        let samples = &samples[..samples.len().min(MOST_HEARD)];
        let first = match shared.rate.load(Ordering::Relaxed) {
            0 => {
                shared.open(rate);
                rate
            }
            r => r,
        };
        if first == rate {
            shared.take(samples.iter().copied());
        } else {
            shared.take(resample(samples, rate, first).into_iter());
        }
    }

    /// Session `id` let go of the microphone: by `ENDED`, or failing.
    pub fn ended(id: u64, kind: i32) {
        let Some(shared) = current(id) else {
            return;
        };
        let why = match kind {
            ENDED => None,
            FAILED_DENIED => Some(t!("voice-note-denied")),
            FAILED_BUSY => Some(t!("voice-note-microphone-busy")),
            _ => Some(t!("voice-note-no-microphone")),
        };
        if let Some(why) = why {
            shared.fail(why.to_owned());
        }
        let (lock, signal) = &shared.ended;
        *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
        signal.notify_all();
    }

    #[cfg(target_os = "android")]
    mod platform {
        pub fn start(id: u64) -> bool {
            crate::android::voice_note_start(id)
        }
        pub fn stop(id: u64) {
            crate::android::voice_note_stop(id)
        }
    }

    #[cfg(target_os = "ios")]
    mod platform {
        /// What Swift calls back with: the session, samples (`kind` 0, `len`
        /// of them at `rate` Hz) or how it ended (`ENDED`, a failure).
        type Callback =
            extern "C" fn(id: u64, kind: i32, samples: *const f32, len: usize, rate: u32);

        unsafe extern "C" {
            fn picacho_voice_note_start(id: u64, callback: Callback) -> bool;
            fn picacho_voice_note_stop(id: u64);
        }

        extern "C" fn called(id: u64, kind: i32, samples: *const f32, len: usize, rate: u32) {
            if kind != 0 {
                super::ended(id, kind);
                return;
            }
            if samples.is_null() || len == 0 || len > super::MOST_HEARD {
                return;
            }
            // SAFETY: Swift passes `len` readable floats for the call.
            let samples = unsafe { std::slice::from_raw_parts(samples, len) };
            super::heard(id, rate, samples);
        }

        pub fn start(id: u64) -> bool {
            // SAFETY: `called` may be called from any thread, any time.
            unsafe { picacho_voice_note_start(id, called) }
        }
        pub fn stop(id: u64) {
            // SAFETY: takes a plain id (voice_note.swift).
            unsafe { picacho_voice_note_stop(id) }
        }
    }

    /// Tests stand in for the phone: `start` is asked of `STARTS`, and
    /// stopping ends the session at once.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(super) mod platform {
        pub static STARTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
        pub fn start(_: u64) -> bool {
            STARTS.load(std::sync::atomic::Ordering::Relaxed)
        }
        pub fn stop(id: u64) {
            super::ended(id, super::ENDED);
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod desktop {
    use super::*;
    use std::sync::mpsc;

    /// cpal's stream isn't `Send` everywhere: it lives on a thread of its
    /// own until told to stop.
    pub(super) struct Inner {
        stop: mpsc::Sender<()>,
        thread: crate::sys::thread::JoinHandle<Result<()>>,
    }

    pub(super) fn start(shared: &Arc<Shared>) -> Result<Inner> {
        let (stop, stopped) = mpsc::channel();
        let theirs = shared.clone();
        let thread = crate::sys::thread::Builder::new()
            .name("voice-note".into())
            .spawn(move || {
                let result = record(&theirs, stopped);
                if let Err(e) = &result {
                    theirs.fail(format!("{e:#}"));
                }
                result
            })?;
        Ok(Inner { stop, thread })
    }

    pub(super) fn finish(inner: Inner, shared: &Shared) -> Result<Recorded> {
        let _ = inner.stop.send(());
        match inner.thread.join() {
            Ok(result) => result.map(|()| shared.recorded()),
            Err(_) => bail!(t!("voice-note-failed")),
        }
    }

    pub(super) fn stop(inner: Inner) {
        let _ = inner.stop.send(());
    }

    fn record(shared: &Arc<Shared>, stopped: mpsc::Receiver<()>) -> Result<()> {
        use cpal::traits::{DeviceTrait as _, HostTrait as _, StreamTrait as _};
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .context(t!("voice-note-no-microphone"))?;
        let config = device
            .default_input_config()
            .context(t!("voice-note-no-microphone"))?;
        let rate = config.sample_rate();
        let channels = config.channels().max(1) as usize;
        shared
            .samples
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .reserve(rate as usize * 30);
        shared.open(rate);
        let format = config.sample_format();
        let config: cpal::StreamConfig = config.into();
        let stream = match format {
            cpal::SampleFormat::F32 => input::<f32>(&device, config, channels, shared),
            cpal::SampleFormat::I16 => input::<i16>(&device, config, channels, shared),
            cpal::SampleFormat::U16 => input::<u16>(&device, config, channels, shared),
            cpal::SampleFormat::I32 => input::<i32>(&device, config, channels, shared),
            cpal::SampleFormat::U8 => input::<u8>(&device, config, channels, shared),
            cpal::SampleFormat::I8 => input::<i8>(&device, config, channels, shared),
            cpal::SampleFormat::F64 => input::<f64>(&device, config, channels, shared),
            _ => bail!(t!("voice-note-no-microphone")),
        }
        .context(t!("voice-note-no-microphone"))?;
        stream.play().context(t!("voice-note-no-microphone"))?;
        // Until told to stop, or the window lets go of the recorder.
        let _ = stopped.recv();
        drop(stream);
        Ok(())
    }

    fn input<T>(
        device: &cpal::Device,
        config: cpal::StreamConfig,
        channels: usize,
        shared: &Arc<Shared>,
    ) -> std::result::Result<cpal::Stream, cpal::Error>
    where
        T: cpal::SizedSample,
        f32: cpal::FromSample<T>,
    {
        use cpal::traits::DeviceTrait as _;
        let (shared, failed) = (shared.clone(), shared.clone());
        device.build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                shared.take(data.chunks(channels).map(|frame| {
                    frame.iter().map(|s| s.to_sample::<f32>()).sum::<f32>() / frame.len() as f32
                }));
            },
            move |e| failed.fail(t!("voice-note-microphone-lost", error = e.to_string())),
            None,
        )
    }

    /// Where a `Player` is.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct PlayStatus {
        pub position: Duration,
        pub playing: bool,
        /// Played to the end (or not started).
        pub ended: bool,
        pub failed: bool,
    }

    enum Command {
        Play,
        Pause,
        Seek(Duration),
    }

    /// Plays one clip on the default output, on a thread of its own,
    /// until dropped.
    pub struct Player {
        commands: mpsc::Sender<Command>,
        status: Arc<Mutex<PlayStatus>>,
        pub duration: Duration,
    }

    impl Player {
        /// Starts playing `clip` (from `from`).
        pub fn start(clip: Clip, from: Duration) -> Result<Player> {
            let (commands, heard) = mpsc::channel();
            let duration = clip.duration();
            let status = Arc::new(Mutex::new(PlayStatus {
                position: from,
                playing: true,
                ..PlayStatus::default()
            }));
            let theirs = status.clone();
            crate::sys::thread::Builder::new()
                .name("voice-note-player".into())
                .spawn(move || {
                    if play(clip, from, heard, &theirs).is_err() {
                        let mut s = theirs.lock().unwrap_or_else(|e| e.into_inner());
                        s.failed = true;
                        s.playing = false;
                    }
                })?;
            Ok(Player {
                commands,
                status,
                duration,
            })
        }

        pub fn status(&self) -> PlayStatus {
            *self.status.lock().unwrap_or_else(|e| e.into_inner())
        }

        pub fn play(&self) {
            self.status
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .playing = true;
            let _ = self.commands.send(Command::Play);
        }

        pub fn pause(&self) {
            self.status
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .playing = false;
            let _ = self.commands.send(Command::Pause);
        }

        pub fn seek(&self, to: Duration) {
            self.status
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .position = to.min(self.duration);
            let _ = self.commands.send(Command::Seek(to.min(self.duration)));
        }
    }

    fn play(
        clip: Clip,
        from: Duration,
        heard: mpsc::Receiver<Command>,
        status: &Arc<Mutex<PlayStatus>>,
    ) -> Result<()> {
        // Tests make no sound: the player waits until it's let go.
        if cfg!(test) {
            drop(clip);
            for _ in heard {}
            return Ok(());
        }
        let mut stream = rodio::DeviceSinkBuilder::open_default_sink()?;
        stream.log_on_drop(false);
        let sink = rodio::Player::connect_new(stream.mixer());
        let source = rodio::buffer::SamplesBuffer::new(
            rodio::nz!(1),
            const { std::num::NonZero::new(PLAY_RATE).unwrap() },
            clip.samples,
        );
        sink.append(source.clone());
        if !from.is_zero() {
            let _ = sink.try_seek(from);
        }
        let mut paused = false;
        loop {
            match heard.recv_timeout(Duration::from_millis(40)) {
                Ok(Command::Play) => {
                    if sink.empty() {
                        sink.append(source.clone());
                    }
                    paused = false;
                    sink.play();
                }
                Ok(Command::Pause) => {
                    paused = true;
                    sink.pause();
                }
                Ok(Command::Seek(to)) => {
                    if sink.empty() {
                        sink.append(source.clone());
                        if paused {
                            sink.pause();
                        }
                    }
                    let _ = sink.try_seek(to);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            let ended = sink.empty();
            let mut s = status.lock().unwrap_or_else(|e| e.into_inner());
            s.ended = ended;
            s.playing = !ended && !paused;
            s.position = if ended {
                Duration::ZERO
            } else {
                sink.get_pos()
            };
        }
        sink.stop();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(seconds: f32, rate: u32) -> Vec<f32> {
        (0..(seconds * rate as f32) as usize)
            .map(|i| (i as f32 * 440. * std::f32::consts::TAU / rate as f32).sin() * 0.5)
            .collect()
    }

    #[test]
    fn a_recording_comes_back_as_long_as_it_went_in() {
        let bytes = encode(&tone(1.5, 44_100), 44_100).unwrap();
        assert!(bytes.starts_with(b"OggS"));
        assert!(bytes.windows(8).any(|w| w == b"OpusHead"));
        // Speech at 32 kb/s: about 6 KB for 1.5 s.
        assert!(bytes.len() < 12_000, "{}", bytes.len());
        let clip = decode(&bytes).unwrap();
        assert_eq!(clip.samples.len(), (1.5 * PLAY_RATE as f32) as usize);
        let loud = clip.samples.iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!(loud > 0.3, "{loud}");
    }

    #[test]
    fn nothing_recorded_isnt_a_voice_note() {
        assert!(encode(&[], 48_000).is_err());
        assert!(decode(b"not ogg at all").is_err());
    }

    #[test]
    fn resampling_keeps_the_length_in_time() {
        let out = resample(&[0., 1., 0., -1.], 16_000, 48_000);
        assert_eq!(out.len(), 12);
        assert_eq!(out[3], 1.);
        assert!((out[1] - 1. / 3.).abs() < 1e-6);
        assert_eq!(resample(&[0.5; 4], 48_000, 48_000), vec![0.5; 4]);
    }

    #[test]
    fn peaks_follow_loudness() {
        let mut samples = vec![0f32; 1000];
        samples.extend(vec![0.8f32; 1000]);
        samples.extend(vec![0.2f32; 1000]);
        let p = peaks(&samples, 3);
        assert_eq!(p[0], 0.);
        assert_eq!(p[1], 1.);
        assert!((p[2] - 0.5).abs() < 1e-3, "{p:?}");
        assert_eq!(peaks(&[], 4), vec![0.; 4]);
        assert_eq!(peaks(&[0.; 10], 2), vec![0.; 2]);
    }

    #[test]
    fn voice_notes_are_told_by_type_and_name() {
        assert!(is_voice_note("audio/ogg", "Voice note.opus"));
        assert!(is_voice_note("application/octet-stream", "memo.OPUS"));
        assert!(is_voice_note("audio/ogg; codecs=opus", "x.oga"));
        assert!(is_voice_note("audio/opus", "recording"));
        assert!(!is_voice_note("audio/mpeg", "song.mp3"));
        assert!(!is_voice_note("audio/ogg", "track.flac"));
    }

    /// The phone's sessions, with the test's stand-in for the platform.
    /// One test, as they share the one microphone (`phone::CURRENT`).
    #[test]
    fn a_phone_recording_keeps_what_its_session_heard() {
        let shared = Arc::new(Shared::default());
        let inner = phone::start(&shared).unwrap();
        let id = inner.id_for_tests();
        phone::heard(id, 16_000, &[0.5; 1600]);
        assert!((f32::from_bits(shared.level.load(Ordering::Relaxed)) - 0.5).abs() < 1e-6);
        // Another microphone at another rate: brought back to the first.
        phone::heard(id, 48_000, &[0.25; 4800]);
        // Out of bounds, or from a stale session: left out.
        phone::heard(id, 1, &[1.; 10]);
        phone::heard(id + 1000, 16_000, &[1.; 10]);
        phone::heard(id, 16_000, &[f32::NAN, 2.]);
        let recorded = phone::finish(inner, &shared).unwrap();
        assert_eq!(recorded.rate, 16_000);
        assert_eq!(recorded.samples.len(), 1600 + 1600 + 2);
        assert_eq!(recorded.samples[3200..], [0., 1.]);
        // Heard after it finished: nobody's.
        phone::heard(id, 16_000, &[0.5; 10]);
        assert!(shared.samples.lock().unwrap().is_empty());

        // Refused: the reason, and nothing to attach.
        let shared = Arc::new(Shared::default());
        let inner = phone::start(&shared).unwrap();
        phone::ended(inner.id_for_tests(), phone::FAILED_DENIED);
        assert!(shared.failure.lock().unwrap().is_some());
        assert!(phone::finish(inner, &shared).is_err());

        // At `LONGEST` it's full and takes no more.
        let shared = Arc::new(Shared::default());
        let inner = phone::start(&shared).unwrap();
        let id = inner.id_for_tests();
        let block = vec![0.1f32; 8_000];
        for _ in 0..LONGEST.as_secs() + 2 {
            phone::heard(id, 8_000, &block);
        }
        assert!(shared.full.load(Ordering::Relaxed));
        let recorded = phone::finish(inner, &shared).unwrap();
        assert_eq!(recorded.samples.len(), 8_000 * LONGEST.as_secs() as usize);

        // Let go of without finishing, by a failing microphone.
        let shared = Arc::new(Shared::default());
        let inner = phone::start(&shared).unwrap();
        let id = inner.id_for_tests();
        phone::ended(id, phone::FAILED_MICROPHONE);
        phone::stop(inner);
        assert!(shared.failure.lock().unwrap().is_some());
        phone::heard(id, 16_000, &[0.5; 10]);
        assert!(shared.samples.lock().unwrap().is_empty());

        // The phone couldn't be asked.
        phone::platform::STARTS.store(false, Ordering::Relaxed);
        assert!(phone::start(&Arc::new(Shared::default())).is_err());
        phone::platform::STARTS.store(true, Ordering::Relaxed);
    }

    #[test]
    fn names_and_clocks_read_well() {
        let at = chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 12, 13, 9, 5, 7).unwrap();
        let name = file_name(at);
        assert!(name.ends_with("2026-12-13 09.05.07.opus"), "{name}");
        assert_eq!(clock(Duration::from_secs(65)), "1:05");
        assert_eq!(clock(Duration::from_millis(999)), "0:00");
    }
}
