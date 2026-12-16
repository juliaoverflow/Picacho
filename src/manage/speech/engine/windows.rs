//! Windows: WinRT's `SpeechSynthesizer` (Windows 10 and later; the voices
//! in Settings → Time & language → Speech, on the device). Each utterance
//! is synthesized to a WAV in memory, with its word boundaries
//! (`SpeechCue`s, where the voice gives them), and played with rodio, whose
//! sink pauses and goes on where it was; `tick` reports each word as the
//! sound reaches it, and the end once the sink has played everything.
//!
//! The synthesizer's speaking rate (0.5 to 6 times normal) takes the
//! speed; the voice is the first of the person's installed voices for the
//! utterance's language (their default voice where it is one), else their
//! default. A synthesized utterance's sound is held to `AUDIO_BYTES`.
//!
//! COM is set up (multithreaded) on the player's thread for the engine's
//! life; everything here runs there.
use super::{Engine, Event, utf16_to_byte};
use crate::manage::speech::Rate;
use crate::manage::speech::player::Events;
use std::time::Duration;
use windows::Media::Core::SpeechCue;
use windows::Media::SpeechSynthesis::{SpeechSynthesizer, VoiceInformation};
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::core::{HSTRING, Interface};

/// The most sound one utterance may make, in bytes: minutes of 16-bit
/// audio, far more than `script::UTTERANCE_CHARS` takes to say.
const AUDIO_BYTES: u64 = 64 * 1024 * 1024;
/// The most word boundaries kept for one utterance.
const CUES: usize = 4096;
/// The track of word boundaries in a synthesized stream.
const WORD_TRACK: &str = "SpeechWord";

/// An utterance synthesized: its WAV, and where each word starts (in the
/// sound, and in the text, in bytes).
type Synthesized = (Vec<u8>, Vec<(Duration, usize)>);

/// COM, on this thread, for as long as it is held.
struct Apartment(bool);

impl Apartment {
    fn new() -> Self {
        // SAFETY: paired with CoUninitialize in Drop when it succeeded
        // (S_FALSE, already initialized, counts and is paired too).
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: CoInitializeEx succeeded on this thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// The utterance being played.
struct Playing {
    id: u64,
    sink: rodio::Player,
    /// Where each word starts (in the sound, and in the text, in bytes),
    /// in order.
    cues: Vec<(Duration, usize)>,
    /// The next word to report.
    next: usize,
}

pub(in crate::manage::speech) struct WinRt {
    playing: Option<Playing>,
    /// The sound output; opened with the engine and kept with it.
    output: rodio::MixerDeviceSink,
    synthesizer: SpeechSynthesizer,
    /// The installed voices, with their languages in lowercase.
    voices: Vec<(String, VoiceInformation)>,
    /// The language whose voice is set now.
    voice_for: Option<String>,
    events: Events,
    // Last: COM is let go after everything using it.
    _apartment: Apartment,
}

impl WinRt {
    pub(in crate::manage::speech) fn open(events: Events) -> anyhow::Result<Self> {
        let apartment = Apartment::new();
        let synthesizer =
            SpeechSynthesizer::new().map_err(|_| anyhow::anyhow!(t!("read-aloud-no-voices")))?;
        let voices = SpeechSynthesizer::AllVoices()
            .map(|all| {
                (0..all.Size().unwrap_or(0))
                    .filter_map(|i| all.GetAt(i).ok())
                    .filter_map(|v| {
                        let language = v.Language().ok()?.to_string_lossy().to_ascii_lowercase();
                        Some((language, v))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut output = rodio::DeviceSinkBuilder::open_default_sink()
            .map_err(|_| anyhow::anyhow!(t!("read-aloud-no-sound")))?;
        output.log_on_drop(false);
        Ok(Self {
            playing: None,
            output,
            synthesizer,
            voices,
            voice_for: None,
            events,
            _apartment: apartment,
        })
    }

    /// Sets the voice for `language`: the default voice where it speaks
    /// it, else the first installed voice that does, else the default.
    fn choose_voice(&mut self, language: Option<&str>) {
        let language = language.map(str::to_ascii_lowercase);
        if language == self.voice_for {
            return;
        }
        let speaks = |voice_language: &str, wanted: &str| {
            voice_language == wanted
                || voice_language
                    .strip_prefix(wanted)
                    .is_some_and(|rest| rest.starts_with('-'))
                || wanted
                    .strip_prefix(voice_language)
                    .is_some_and(|rest| rest.starts_with('-'))
        };
        let default = SpeechSynthesizer::DefaultVoice().ok();
        let chosen = match &language {
            Some(wanted) => {
                let default_speaks = default.as_ref().is_some_and(|v| {
                    v.Language()
                        .is_ok_and(|l| speaks(&l.to_string_lossy().to_ascii_lowercase(), wanted))
                });
                if default_speaks {
                    default.clone()
                } else {
                    self.voices
                        .iter()
                        .find(|(l, _)| speaks(l, wanted))
                        .map(|(_, v)| v.clone())
                        .or(default)
                }
            }
            None => default,
        };
        if let Some(voice) = chosen {
            let _ = self.synthesizer.SetVoice(&voice);
        }
        self.voice_for = language;
    }

    /// `text` synthesized: its WAV, and where its words start.
    fn synthesize(&self, text: &str, rate: Rate) -> anyhow::Result<Synthesized> {
        let failed = || anyhow::anyhow!(t!("read-aloud-synthesis-failed"));
        if let Ok(options) = self.synthesizer.Options() {
            // Windows 10 1709 and later; earlier, the normal speed.
            let _ = options.SetSpeakingRate(f64::from(rate.factor()).clamp(0.5, 6.));
            let _ = options.SetIncludeWordBoundaryMetadata(true);
        }
        let stream = self
            .synthesizer
            .SynthesizeTextToStreamAsync(&HSTRING::from(text))
            .and_then(|op| op.join())
            .map_err(|_| failed())?;
        let size = stream.Size().map_err(|_| failed())?;
        if size == 0 || size > AUDIO_BYTES {
            return Err(failed());
        }
        let input = stream.GetInputStreamAt(0).map_err(|_| failed())?;
        let reader = DataReader::CreateDataReader(&input).map_err(|_| failed())?;
        let loaded = reader
            .LoadAsync(size as u32)
            .and_then(|op| op.join())
            .map_err(|_| failed())?;
        let mut wav = vec![0u8; loaded.min(size as u32) as usize];
        reader.ReadBytes(&mut wav).map_err(|_| failed())?;
        let mut cues = Vec::new();
        if let Ok(tracks) = stream.TimedMetadataTracks() {
            for track in (0..tracks.Size().unwrap_or(0)).filter_map(|i| tracks.GetAt(i).ok()) {
                if track.Id().is_ok_and(|id| id != WORD_TRACK) {
                    continue;
                }
                let Ok(list) = track.Cues() else {
                    continue;
                };
                for cue in (0..list.Size().unwrap_or(0)).filter_map(|i| list.GetAt(i).ok()) {
                    if cues.len() >= CUES {
                        break;
                    }
                    let Ok(cue) = cue.cast::<SpeechCue>() else {
                        continue;
                    };
                    let Ok(start) = cue.StartTime() else {
                        continue;
                    };
                    let Some(position) = cue
                        .StartPositionInInput()
                        .and_then(|p| p.Value())
                        .ok()
                        .and_then(|p| usize::try_from(p).ok())
                    else {
                        continue;
                    };
                    let Some(byte) = utf16_to_byte(text, position).filter(|b| *b < text.len())
                    else {
                        continue;
                    };
                    // TimeSpan counts 100-nanosecond ticks.
                    let at = Duration::from_nanos(u64::try_from(start.duration).unwrap_or(0) * 100);
                    cues.push((at, byte));
                }
            }
        }
        cues.sort_by_key(|(at, _)| *at);
        Ok((wav, cues))
    }
}

impl Engine for WinRt {
    fn speak(
        &mut self,
        id: u64,
        text: &str,
        language: Option<&str>,
        rate: Rate,
    ) -> anyhow::Result<()> {
        self.stop();
        self.choose_voice(language);
        let (wav, cues) = self.synthesize(text, rate)?;
        let source = rodio::Decoder::new(std::io::Cursor::new(wav))
            .map_err(|_| anyhow::anyhow!(t!("read-aloud-synthesis-failed")))?;
        let sink = rodio::Player::connect_new(self.output.mixer());
        sink.append(source);
        sink.play();
        self.events.send(Event::Started(id));
        self.playing = Some(Playing {
            id,
            sink,
            cues,
            next: 0,
        });
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(playing) = self.playing.take() {
            playing.sink.stop();
        }
    }

    fn pause(&mut self) -> bool {
        match &self.playing {
            Some(playing) => {
                playing.sink.pause();
                true
            }
            None => false,
        }
    }

    fn resume(&mut self) -> bool {
        match &self.playing {
            Some(playing) => {
                playing.sink.play();
                true
            }
            None => false,
        }
    }

    fn ticks(&self) -> bool {
        true
    }

    fn tick(&mut self) {
        let Some(playing) = self.playing.as_mut() else {
            return;
        };
        let heard = playing.sink.get_pos();
        while let Some(&(at, start)) = playing.cues.get(playing.next) {
            if at > heard {
                break;
            }
            playing.next += 1;
            // Only the latest word reached matters; the rest were passed.
            let latest = playing
                .cues
                .get(playing.next)
                .is_none_or(|(next_at, _)| *next_at > heard);
            if latest {
                self.events.send(Event::Word {
                    id: playing.id,
                    start,
                    len: None,
                });
            }
        }
        if playing.sink.empty() {
            let id = playing.id;
            self.playing = None;
            self.events.send(Event::Done(id));
        }
    }
}

/// Whether Windows has a voice installed to read with. Asked on whatever
/// thread draws Settings; where WinRT can't be asked there, it is assumed
/// to have one (and reading says so if not).
pub(super) fn availability() -> crate::manage::speech::Availability {
    use crate::manage::speech::Availability;
    match SpeechSynthesizer::AllVoices().and_then(|all| all.Size()) {
        Ok(0) => Availability::Missing(t!("read-aloud-no-voices").to_owned()),
        _ => Availability::Ready,
    }
}
