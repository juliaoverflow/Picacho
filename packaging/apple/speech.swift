// AVSpeechSynthesizer, for reading messages and daily digests aloud
// (src/manage/speech/engine/apple.rs). Linked into the iOS app
// (packaging/ios/project.yml) and, on macOS, built by scripts/bundle.sh into
// Picacho.app/Contents/Frameworks/libpicacho_speech.dylib, which Picacho
// loads when it is there.
//
// One synthesizer speaks one utterance at a time, used on the main queue
// only. Rust gives each utterance an id; the callback it passes is called
// (from the main thread) with that id as the utterance starts (1), as each
// word is about to be spoken (2, with its range in the text in UTF-16 code
// units), when it ends (3), when it was stopped (4), when the system
// interrupted it (5: a call, Siri, another app's audio) and when it
// couldn't be spoken (6). Pausing and going on happen at a word boundary.
//
// On iOS the audio session is the playback category's spoken-audio mode
// while reading (other apps' spoken audio pauses for it), given back with
// `picacho_speech_idle` once there is nothing more to read.
import AVFoundation
import Foundation

public typealias PicachoSpeechCallback = @convention(c) (UInt64, Int32, Int64, Int64) -> Void

private enum Kind: Int32 {
    case started = 1
    case word = 2
    case finished = 3
    case cancelled = 4
    case interrupted = 5
    case failed = 6
}

/// The longest text or language accepted, in bytes; Rust's utterances are a
/// few hundred characters (`script::UTTERANCE_CHARS`).
private let longestText = 64 * 1024
private let longestLanguage = 32
/// How long pausing and going on are waited for on the main queue.
private let mainWait: Double = 1.0

private final class Speaker: NSObject, AVSpeechSynthesizerDelegate {
    static let shared = Speaker()

    private let synthesizer = AVSpeechSynthesizer()
    /// Each utterance being spoken (or queued), and Rust's id for it.
    private var ids: [ObjectIdentifier: UInt64] = [:]
    private var callback: PicachoSpeechCallback?
    private var current: UInt64 = 0
    #if os(iOS)
    private var sessionActive = false
    #endif

    override init() {
        super.init()
        synthesizer.delegate = self
        #if os(iOS)
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(interruption(_:)),
            name: AVAudioSession.interruptionNotification,
            object: AVAudioSession.sharedInstance()
        )
        #endif
    }

    private func report(_ id: UInt64, _ kind: Kind, _ location: Int = 0, _ length: Int = 0) {
        callback?(id, kind.rawValue, Int64(location), Int64(length))
    }

    private func id(of utterance: AVSpeechUtterance) -> UInt64? {
        ids[ObjectIdentifier(utterance)]
    }

    func speak(id: UInt64, text: String, language: String, rate: Float, callback: PicachoSpeechCallback) {
        self.callback = callback
        if synthesizer.isSpeaking || synthesizer.isPaused {
            synthesizer.stopSpeaking(at: .immediate)
        }
        #if os(iOS)
        if !sessionActive {
            let session = AVAudioSession.sharedInstance()
            do {
                try session.setCategory(.playback, mode: .spokenAudio, options: [])
                try session.setActive(true)
                sessionActive = true
            } catch {
                report(id, .failed)
                return
            }
        }
        #endif
        let utterance = AVSpeechUtterance(string: text)
        if !language.isEmpty, let voice = AVSpeechSynthesisVoice(language: language) {
            utterance.voice = voice
        }
        utterance.rate = min(max(rate, AVSpeechUtteranceMinimumSpeechRate), AVSpeechUtteranceMaximumSpeechRate)
        ids[ObjectIdentifier(utterance)] = id
        current = id
        synthesizer.speak(utterance)
    }

    func pause() -> Bool {
        synthesizer.isSpeaking && !synthesizer.isPaused && synthesizer.pauseSpeaking(at: .word)
    }

    func resume() -> Bool {
        synthesizer.isPaused && synthesizer.continueSpeaking()
    }

    func stop() {
        current = 0
        if synthesizer.isSpeaking || synthesizer.isPaused {
            synthesizer.stopSpeaking(at: .immediate)
        }
    }

    func idle() {
        stop()
        #if os(iOS)
        if sessionActive {
            try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
            sessionActive = false
        }
        #endif
    }

    #if os(iOS)
    @objc private func interruption(_ note: Notification) {
        guard let raw = note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt,
            AVAudioSession.InterruptionType(rawValue: raw) == .began,
            current != 0
        else {
            return
        }
        let id = current
        // The session is the system's now; it is asked for again on the
        // next utterance.
        sessionActive = false
        report(id, .interrupted)
    }
    #endif

    func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didStart utterance: AVSpeechUtterance) {
        if let id = id(of: utterance) {
            report(id, .started)
        }
    }

    func speechSynthesizer(
        _ synthesizer: AVSpeechSynthesizer,
        willSpeakRangeOfSpeechString characterRange: NSRange,
        utterance: AVSpeechUtterance
    ) {
        if let id = id(of: utterance), characterRange.location != NSNotFound {
            report(id, .word, characterRange.location, characterRange.length)
        }
    }

    func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        if let id = ids.removeValue(forKey: ObjectIdentifier(utterance)) {
            if current == id {
                current = 0
            }
            report(id, .finished)
        }
    }

    func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didCancel utterance: AVSpeechUtterance) {
        if let id = ids.removeValue(forKey: ObjectIdentifier(utterance)) {
            report(id, .cancelled)
        }
    }
}

/// An answer handed from the main queue to the thread waiting for it.
private final class Answer<T> {
    var value: T
    init(_ value: T) { self.value = value }
}

/// Runs `body` on the main queue and gives its answer, waiting at most
/// `mainWait` (`fallback` if it took longer).
private func onMain<T>(_ fallback: T, _ body: @escaping () -> T) -> T {
    if Thread.isMainThread {
        return body()
    }
    let box = Answer(fallback)
    let done = DispatchSemaphore(value: 0)
    DispatchQueue.main.async {
        box.value = body()
        done.signal()
    }
    if done.wait(timeout: .now() + mainWait) == .timedOut {
        return fallback
    }
    return box.value
}

/// The `len` bytes at `bytes` as a string, where they are UTF-8 within `most`.
private func string(_ bytes: UnsafePointer<UInt8>?, _ len: Int, most: Int) -> String? {
    guard len >= 0, len <= most else {
        return nil
    }
    guard let bytes, len > 0 else {
        return ""
    }
    return String(bytes: UnsafeBufferPointer(start: bytes, count: len), encoding: .utf8)
}

/// Whether there are voices to read with (always, on the systems Picacho runs on).
@_cdecl("picacho_speech_available")
public func picachoSpeechAvailable() -> Bool {
    true
}

/// Starts speaking the text (`len` bytes of UTF-8, copied before returning)
/// in the language (a BCP 47 tag, or none for the system's voice) at
/// AVSpeechUtterance's `rate`, in place of whatever was being spoken.
/// Events about it go to `callback` with `id`. False where the text can't
/// be read.
@_cdecl("picacho_speech_speak")
public func picachoSpeechSpeak(
    _ id: UInt64,
    _ text: UnsafePointer<UInt8>?,
    _ len: Int,
    _ language: UnsafePointer<UInt8>?,
    _ languageLen: Int,
    _ rate: Float,
    _ callback: PicachoSpeechCallback
) -> Bool {
    guard let text = string(text, len, most: longestText),
        let language = string(language, languageLen, most: longestLanguage)
    else {
        return false
    }
    DispatchQueue.main.async {
        Speaker.shared.speak(id: id, text: text, language: language, rate: rate, callback: callback)
    }
    return true
}

/// Pauses at the next word; false where nothing is being spoken.
@_cdecl("picacho_speech_pause")
public func picachoSpeechPause() -> Bool {
    onMain(false) { Speaker.shared.pause() }
}

/// Goes on from the pause; false where nothing is paused.
@_cdecl("picacho_speech_resume")
public func picachoSpeechResume() -> Bool {
    onMain(false) { Speaker.shared.resume() }
}

/// Stops speaking, at once.
@_cdecl("picacho_speech_stop")
public func picachoSpeechStop() {
    DispatchQueue.main.async {
        Speaker.shared.stop()
    }
}

/// Nothing more to read for now: stops, and gives the audio session back.
@_cdecl("picacho_speech_idle")
public func picachoSpeechIdle() {
    DispatchQueue.main.async {
        Speaker.shared.idle()
    }
}
