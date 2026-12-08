// Dictating a message on iOS (src/manage/speech/dictation/apple.rs), linked
// into the app (packaging/ios/project.yml): SFSpeechRecognizer, on the
// device only (`requiresOnDeviceRecognition`; a language the iPhone can't
// recognize itself fails with "language" rather than sending the voice to
// Apple), from the microphone through AVAudioEngine.
//
// Rust starts a session with an id and a callback, called (on the main
// thread) with that id and: words still being recognized (1, the whole
// phrase so far), words settled (2), the end (3), or a failure (4, with
// why: "denied", "language", "microphone", "busy" or "failed"). A phrase
// settles after a pause in speaking (`settleAfter`): its request ends, its
// final text is reported, and a new request goes on listening, so what is
// said is typed as one goes rather than only when one stops.
import AVFoundation
import Foundation
import Speech

public typealias PicachoDictationCallback = @convention(c) (
    UInt64, Int32, UnsafePointer<UInt8>?, Int
) -> Void

private enum Kind: Int32 {
    case partial = 1
    case final = 2
    case ended = 3
    case failed = 4
}

/// The longest language tag accepted, in bytes.
private let longestLanguage = 32
/// How long a pause in speaking settles the phrase said.
private let settleAfter: TimeInterval = 1.5
/// How long stopping waits for the last phrase's final text.
private let stopWait: TimeInterval = 3

private final class Dictator {
    static let shared = Dictator()

    private let engine = AVAudioEngine()
    private var recognizer: SFSpeechRecognizer?
    private var request: SFSpeechAudioBufferRecognitionRequest?
    private var task: SFSpeechRecognitionTask?
    private var id: UInt64 = 0
    private var callback: PicachoDictationCallback?
    private var stopping = false
    private var tapped = false
    private var settle: DispatchWorkItem?
    private var giveUp: DispatchWorkItem?
    /// The phrase being recognized, as heard so far.
    private var phrase = ""

    private func report(_ kind: Kind, _ text: String = "", id: UInt64? = nil) {
        guard let callback else {
            return
        }
        var text = text
        let id = id ?? self.id
        text.withUTF8 { buffer in
            callback(id, kind.rawValue, buffer.baseAddress, buffer.count)
        }
    }

    func start(id: UInt64, language: String, callback: PicachoDictationCallback) {
        if self.id != 0 {
            finish(reporting: nil)
        }
        self.id = id
        self.callback = callback
        stopping = false
        SFSpeechRecognizer.requestAuthorization { status in
            DispatchQueue.main.async {
                guard self.id == id else {
                    return
                }
                guard status == .authorized else {
                    self.finish(reporting: "denied")
                    return
                }
                AVAudioSession.sharedInstance().requestRecordPermission { granted in
                    DispatchQueue.main.async {
                        guard self.id == id else {
                            return
                        }
                        if granted {
                            self.begin(language: language)
                        } else {
                            self.finish(reporting: "denied")
                        }
                    }
                }
            }
        }
    }

    private func begin(language: String) {
        let recognizer =
            language.isEmpty
            ? SFSpeechRecognizer()
            : (SFSpeechRecognizer(locale: Locale(identifier: language)) ?? SFSpeechRecognizer())
        guard let recognizer, recognizer.isAvailable, recognizer.supportsOnDeviceRecognition else {
            finish(reporting: "language")
            return
        }
        self.recognizer = recognizer
        let session = AVAudioSession.sharedInstance()
        do {
            try session.setCategory(.playAndRecord, mode: .measurement, options: [.duckOthers, .defaultToSpeaker])
            try session.setActive(true, options: .notifyOthersOnDeactivation)
        } catch {
            finish(reporting: "busy")
            return
        }
        let input = engine.inputNode
        let format = input.outputFormat(forBus: 0)
        guard format.sampleRate > 0, format.channelCount > 0 else {
            finish(reporting: "microphone")
            return
        }
        input.installTap(onBus: 0, bufferSize: 1024, format: format) { [weak self] buffer, _ in
            // The current phrase's request (swapped on the main thread).
            self?.append(buffer)
        }
        tapped = true
        engine.prepare()
        do {
            try engine.start()
        } catch {
            finish(reporting: "microphone")
            return
        }
        newPhrase()
    }

    private let requestLock = NSLock()

    private func append(_ buffer: AVAudioPCMBuffer) {
        requestLock.lock()
        let request = self.request
        requestLock.unlock()
        request?.append(buffer)
    }

    /// Starts recognizing the next phrase.
    private func newPhrase() {
        guard let recognizer else {
            return
        }
        let request = SFSpeechAudioBufferRecognitionRequest()
        request.shouldReportPartialResults = true
        request.requiresOnDeviceRecognition = true
        request.taskHint = .dictation
        if #available(iOS 16, *) {
            request.addsPunctuation = true
        }
        requestLock.lock()
        self.request = request
        requestLock.unlock()
        phrase = ""
        let id = self.id
        task = recognizer.recognitionTask(with: request) { [weak self] result, error in
            DispatchQueue.main.async {
                self?.heard(id: id, result: result, error: error)
            }
        }
    }

    private func heard(id: UInt64, result: SFSpeechRecognitionResult?, error: Error?) {
        guard self.id == id else {
            return
        }
        if let result {
            phrase = result.bestTranscription.formattedString
            if result.isFinal {
                settled()
                return
            }
            report(.partial, phrase)
            // A pause in speaking settles what was said.
            settle?.cancel()
            let item = DispatchWorkItem { [weak self] in
                self?.endPhrase()
            }
            settle = item
            DispatchQueue.main.asyncAfter(deadline: .now() + settleAfter, execute: item)
            return
        }
        if error != nil {
            // Nothing recognized in this phrase (silence), or the
            // recognizer stopped: settle what there is.
            settled()
        }
    }

    /// Ends the phrase's audio: its final text follows.
    private func endPhrase() {
        settle?.cancel()
        settle = nil
        requestLock.lock()
        let request = self.request
        requestLock.unlock()
        request?.endAudio()
    }

    /// The phrase is final: reported, and the next begins (or, stopping,
    /// the session ends).
    private func settled() {
        settle?.cancel()
        settle = nil
        if !phrase.isEmpty {
            report(.final, phrase)
        }
        phrase = ""
        task = nil
        if stopping {
            finish(reporting: nil)
        } else {
            newPhrase()
        }
    }

    func stop(id: UInt64) {
        guard self.id == id, !stopping else {
            return
        }
        stopping = true
        if tapped {
            engine.inputNode.removeTap(onBus: 0)
            tapped = false
        }
        engine.stop()
        endPhrase()
        let item = DispatchWorkItem { [weak self] in
            guard let self, self.id == id else {
                return
            }
            self.finish(reporting: nil)
        }
        giveUp = item
        DispatchQueue.main.asyncAfter(deadline: .now() + stopWait, execute: item)
    }

    /// Ends the session: the microphone and audio session let go, and the
    /// end (or why it failed) reported.
    private func finish(reporting failure: String?) {
        let id = self.id
        guard id != 0 else {
            return
        }
        settle?.cancel()
        settle = nil
        giveUp?.cancel()
        giveUp = nil
        task?.cancel()
        task = nil
        requestLock.lock()
        request = nil
        requestLock.unlock()
        if tapped {
            engine.inputNode.removeTap(onBus: 0)
            tapped = false
        }
        if engine.isRunning {
            engine.stop()
        }
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
        recognizer = nil
        if let failure {
            report(.failed, failure, id: id)
        } else {
            report(.ended, id: id)
        }
        self.id = 0
        callback = nil
    }
}

/// Whether the device can recognize speech for dictation, on itself.
@_cdecl("picacho_dictation_available")
public func picachoDictationAvailable() -> Bool {
    SFSpeechRecognizer()?.supportsOnDeviceRecognition ?? false
}

/// Starts dictation session `id` in the language (a BCP 47 tag, `len` bytes,
/// copied before returning; empty for the device's), its results going to
/// `callback`. False where it can't be asked.
@_cdecl("picacho_dictation_start")
public func picachoDictationStart(
    _ id: UInt64,
    _ language: UnsafePointer<UInt8>?,
    _ len: Int,
    _ callback: PicachoDictationCallback
) -> Bool {
    guard id != 0, len >= 0, len <= longestLanguage else {
        return false
    }
    let tag =
        language.map { String(decoding: UnsafeBufferPointer(start: $0, count: len), as: UTF8.self) } ?? ""
    DispatchQueue.main.async {
        Dictator.shared.start(id: id, language: tag, callback: callback)
    }
    return true
}

/// Stops session `id`: what was being said settles, then it ends.
@_cdecl("picacho_dictation_stop")
public func picachoDictationStop(_ id: UInt64) {
    DispatchQueue.main.async {
        Dictator.shared.stop(id: id)
    }
}
