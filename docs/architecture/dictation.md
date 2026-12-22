# Dictation

Dictation: `manage/speech/dictation/` gives the composer the system's speech recognition.
`way()` (cached 30 s) says how: `Way::System` on macOS (`start_system` sends `startDictation:` along the responder chain, and macOS types through GPUI's `NSTextInputClient`), `Way::Session` on iOS (`apple.rs` → `packaging/apple/dictation.swift`: SFSpeechRecognizer with `requiresOnDeviceRecognition`, AVAudioEngine's tap, a phrase settled after 1.5 s of silence by ending its request and starting the next), Android (`Dictation.java` through src/android.rs `dictation_*` and `Native.dictationEvent`: the on-device recognizer on 12+, else the system's with `EXTRA_PREFER_OFFLINE`, listening again after each phrase;
`RECORD_AUDIO` asked through `PicachoActivity.onRequestPermissionsResult`) and Windows (`windows.rs`: WinRT `SpeechRecognizer` continuous dictation on a thread of its own in the MTA, hypotheses as partials, results as finals, its privacy HRESULT as `privacy`);
Linux has none. A `Session` registers its hearer in `CURRENT` (one at a time; a new one ends the old);
platforms `report(id, kind, text)` (partial, final, ended, failed with a reason), cleaned (`clean`: one line, no control or direction marks, `HEARD_CHARS`) and dropped when stale;
dropping a session stops it. `display/composer/dictation.rs` is the footer's button (`dictation_button`, `Dictate` action, shortcut `dictate`), the footer's "Listening…" (`dictation_status`) and `dictated`, which types each final phrase at the caret with `type_at_caret` after `spaced` (by the character before the caret, `char_before_caret`, in either editor);
`LONGEST` stops a session; tests in `compose_tests.rs`.
