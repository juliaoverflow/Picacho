// Apple's Translation framework, for translating mail on the device
// (src/manage/translate/system.rs). Linked into the iOS app
// (packaging/ios/project.yml) and, on macOS, built by scripts/bundle.sh into
// Picacho.app/Contents/Frameworks/libpicacho_translation.dylib, which Picacho
// loads when it is there.
//
// A TranslationSession made outside SwiftUI (`init(installedSource:target:)`)
// needs macOS 26 / iOS 26; earlier systems say translation isn't available,
// and Picacho uses the next service. Only languages already downloaded in the
// system's settings are used: downloading one needs a prompt only SwiftUI can
// show.
//
// Requests and answers are JSON (UTF-8):
//   {"op": "status", "from": "de", "to": "en"}
//       → "installed", "supported" or "unsupported"
//   {"op": "translate", "from": "de", "to": "en", "texts": ["…", …]}
//       → ["…", …], one translation per text, in order
// The answer is given once to `done`, from any thread: nil where it failed.
import Foundation
#if canImport(Translation)
@_weakLinked import Translation
#endif

public typealias PicachoTranslationDone = @convention(c) (
    UnsafeMutableRawPointer?, UnsafePointer<UInt8>?, Int
) -> Void

private struct TranslationRequest: Decodable {
    let op: String
    let from: String
    let to: String
    let texts: [String]?
}

/// Whether translation can be asked for here (macOS 26 / iOS 26 and later).
@_cdecl("picacho_translation_available")
public func picachoTranslationAvailable() -> Bool {
    #if canImport(Translation) && compiler(>=6.2)
    if #available(macOS 26.0, iOS 26.0, *) {
        return true
    }
    #endif
    return false
}

/// Answers the request in `json` (`len` bytes, copied before returning)
/// through `done`, with `context`.
@_cdecl("picacho_translation_request")
public func picachoTranslationRequest(
    _ json: UnsafePointer<UInt8>?,
    _ len: Int,
    _ done: PicachoTranslationDone,
    _ context: UnsafeMutableRawPointer?
) {
    let data = json.map { Data(bytes: $0, count: len) } ?? Data()
    // The context is Rust's; it is only handed back.
    let context = UInt(bitPattern: context)
    Task.detached {
        let answer = await answer(data)
        let pointer = UnsafeMutableRawPointer(bitPattern: context)
        guard var answer else {
            done(pointer, nil, 0)
            return
        }
        answer.withUTF8 { buffer in
            if let base = buffer.baseAddress {
                done(pointer, base, buffer.count)
            } else {
                var empty: UInt8 = 0
                withUnsafePointer(to: &empty) { done(pointer, $0, 0) }
            }
        }
    }
}

private func answer(_ data: Data) async -> String? {
    guard let request = try? JSONDecoder().decode(TranslationRequest.self, from: data) else {
        return nil
    }
    #if canImport(Translation) && compiler(>=6.2)
    if #available(macOS 26.0, iOS 26.0, *) {
        let source = Locale.Language(identifier: request.from)
        let target = Locale.Language(identifier: request.to)
        switch request.op {
        case "status":
            switch await LanguageAvailability().status(from: source, to: target) {
            case .installed: return "installed"
            case .supported: return "supported"
            default: return "unsupported"
            }
        case "translate":
            let texts = request.texts ?? []
            do {
                let session = TranslationSession(installedSource: source, target: target)
                let requests = texts.enumerated().map {
                    TranslationSession.Request(sourceText: $0.element, clientIdentifier: String($0.offset))
                }
                let responses = try await session.translations(from: requests)
                var out = texts
                for response in responses {
                    if let id = response.clientIdentifier, let i = Int(id), out.indices.contains(i) {
                        out[i] = response.targetText
                    }
                }
                let json = try JSONEncoder().encode(out)
                return String(data: json, encoding: .utf8)
            } catch {
                return nil
            }
        default:
            return nil
        }
    }
    #endif
    return nil
}
