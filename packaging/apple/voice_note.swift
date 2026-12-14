// Recording a voice note on iOS (src/manage/voice_note.rs), linked into the
// app (packaging/ios/project.yml): the microphone through AVAudioEngine's
// input tap, mixed to one channel and handed to Rust as it comes.
//
// Rust starts a session with an id and a callback, called (from any thread)
// with that id and: samples (kind 0, `len` floats at `rate` Hz), or how the
// microphone was let go: ended (1), or failed because the permission was
// refused (2), there was no microphone to use (3) or another app has the
// audio (4).
import AVFoundation
import Foundation

public typealias PicachoVoiceNoteCallback = @convention(c) (
    UInt64, Int32, UnsafePointer<Float>?, Int, UInt32
) -> Void

private enum Ended: Int32 {
    case ended = 1
    case denied = 2
    case microphone = 3
    case busy = 4
}

/// The most frames one tap hands over at a time.
private let tapFrames: AVAudioFrameCount = 4096

private final class VoiceRecorder {
    static let shared = VoiceRecorder()

    private let engine = AVAudioEngine()
    private var id: UInt64 = 0
    private var callback: PicachoVoiceNoteCallback?
    private var tapped = false

    private func report(_ kind: Ended, id: UInt64) {
        callback?(id, kind.rawValue, nil, 0, 0)
    }

    func start(id: UInt64, callback: PicachoVoiceNoteCallback) {
        if self.id != 0 {
            finish(.ended)
        }
        self.id = id
        self.callback = callback
        AVAudioSession.sharedInstance().requestRecordPermission { granted in
            DispatchQueue.main.async {
                guard self.id == id else {
                    return
                }
                if granted {
                    self.begin()
                } else {
                    self.finish(.denied)
                }
            }
        }
    }

    private func begin() {
        let session = AVAudioSession.sharedInstance()
        do {
            try session.setCategory(.playAndRecord, mode: .default, options: [.defaultToSpeaker])
            try session.setActive(true, options: .notifyOthersOnDeactivation)
        } catch {
            finish(.busy)
            return
        }
        guard session.isInputAvailable else {
            finish(.microphone)
            return
        }
        let input = engine.inputNode
        let format = input.outputFormat(forBus: 0)
        guard format.sampleRate > 0, format.channelCount > 0 else {
            finish(.microphone)
            return
        }
        let id = self.id
        let callback = self.callback
        let rate = UInt32(format.sampleRate.rounded())
        input.installTap(onBus: 0, bufferSize: tapFrames, format: format) { buffer, _ in
            guard let callback, let mono = Self.mono(buffer) else {
                return
            }
            mono.withUnsafeBufferPointer { samples in
                callback(id, 0, samples.baseAddress, samples.count, rate)
            }
        }
        tapped = true
        engine.prepare()
        do {
            try engine.start()
        } catch {
            finish(.microphone)
        }
    }

    /// The buffer's channels averaged into one.
    private static func mono(_ buffer: AVAudioPCMBuffer) -> [Float]? {
        let frames = Int(buffer.frameLength)
        let channels = Int(buffer.format.channelCount)
        guard frames > 0, channels > 0, let data = buffer.floatChannelData else {
            return nil
        }
        let stride = buffer.stride
        var out = [Float](repeating: 0, count: frames)
        for c in 0..<channels {
            let channel = data[c]
            for i in 0..<frames {
                out[i] += channel[i * stride]
            }
        }
        if channels > 1 {
            let scale = 1 / Float(channels)
            for i in 0..<frames {
                out[i] *= scale
            }
        }
        return out
    }

    func stop(id: UInt64) {
        guard self.id == id else {
            return
        }
        finish(.ended)
    }

    /// Lets go of the microphone and the audio session, and says how.
    private func finish(_ kind: Ended) {
        let id = self.id
        guard id != 0 else {
            return
        }
        if tapped {
            engine.inputNode.removeTap(onBus: 0)
            tapped = false
        }
        if engine.isRunning {
            engine.stop()
        }
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
        report(kind, id: id)
        self.id = 0
        callback = nil
    }
}

/// Starts recording session `id`, its samples and end going to `callback`.
/// False where it can't be asked.
@_cdecl("picacho_voice_note_start")
public func picachoVoiceNoteStart(_ id: UInt64, _ callback: PicachoVoiceNoteCallback) -> Bool {
    guard id != 0 else {
        return false
    }
    DispatchQueue.main.async {
        VoiceRecorder.shared.start(id: id, callback: callback)
    }
    return true
}

/// Stops session `id`: the microphone is let go, then it ends.
@_cdecl("picacho_voice_note_stop")
public func picachoVoiceNoteStop(_ id: UInt64) {
    DispatchQueue.main.async {
        VoiceRecorder.shared.stop(id: id)
    }
}
