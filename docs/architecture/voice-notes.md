# Voice notes

Voice notes: `manage/voice_note.rs` (Ogg Opus through opus-pure, pure Rust). `Recorder` (mixed to mono, at most `LONGEST`;
level, elapsed time, samples and failure in `Shared`, read by the window; computers: cpal's default input on a `voice-note` thread;
phones: `phone`, one session at a time by id in `CURRENT`, fed by the platform through `heard` (bounded by `MOST_HEARD`, a changed rate resampled to the first) and `ended` (a failure: denied, no microphone, busy), `finish` waiting `STOP_WAIT` for the microphone to be let go: Android's `VoiceRecorder.java` (`AudioRecord`, 16-bit mono at 44.1 kHz, 100 ms blocks, through src/android.rs `voice_note_*`, `Native.voiceNoteSamples` and `Native.voiceNoteEvent`;
`RECORD_AUDIO` asked through `PicachoActivity.onRequestPermissionsResult`), iOS's `packaging/apple/voice_note.swift` (AVAudioEngine's input tap mixed to mono, `picacho_voice_note_start`/`_stop` with a C callback;
stubs in the Notification Service's `HostStubs.c`); tests stand in for the platform) and `encode` (resampled linearly to 48 kHz, VoIP at `BITRATE`, gapless: the encoder's pre-skip flushed and the final granule trimming the padding) make the file;
`decode` reads any Ogg Opus back to mono at `PLAY_RATE` (bounded by `MOST_BYTES`, `MOST_PLAYED`), `peaks` its waveform, and `Player` plays it with rodio on a `voice-note-player` thread (commands over a channel, `PlayStatus` read by the window;
silent under `cfg(test)`). `is_voice_note` tells an attachment by type and name.
The composer's side is `display/composer/voice.rs` (the footer's `voice_button`, `voice_status` with time, level, Stop and Discard;
`finish_voice_note` encodes off the window's thread and attaches through `Backend::save_pasted`;
sending waits while `voice`/`voice_saving`); the reader's is `display/voice_notes.rs` (`Action::VoiceNote`, `VoiceAction::Toggle`/`Seek`, one `VoiceNote` on `MailApp`, dropped with the message, `lock_now` and `retire`;
`voice_note_player` under the attachment's row, redrawn by `tick_voice_note` only while playing).
Phones record but don't play (`voice_note::PLAYS`): they open voice notes with the system's app.
macOS needs `NSMicrophoneUsageDescription` (`packaging/Info.plist`, each `InfoPlist.strings`) and the hardened runtime's `com.apple.security.device.audio-input` (`Picacho.entitlements`, which `scripts/bundle.sh` now signs with whenever the identity isn't ad hoc).
Tests in `display/voice_notes_tests.rs`.
