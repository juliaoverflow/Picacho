// Apple's Foundation Models, for summarizing mail on the device
// (src/manage/summarize/system.rs). Linked into the iOS app
// (packaging/ios/project.yml) and, on macOS, built by scripts/bundle.sh into
// Picacho.app/Contents/Frameworks/libpicacho_summarize.dylib, which Picacho
// loads when it is there.
//
// The system's model needs macOS 26 / iOS 26, a device that runs Apple
// Intelligence, and Apple Intelligence turned on
// (`SystemLanguageModel.default.availability`); elsewhere summaries come
// from Picacho's own model (Qwen3). The model writes only the languages the
// system lists, asked per language. Its context is 4,096 tokens, what
// Picacho budgets every service to.
//
// Requests and answers are JSON (UTF-8):
//   {"op": "status", "language": "de"}
//       → "ready" (the model writes it now), "preparing" (the system is
//         still downloading its model, or Apple Intelligence is off) or
//         "unsupported"
//   {"op": "version"}
//       → the system's version, which its model comes with (summaries are
//         kept per model)
//   {"op": "summarize", "language": "de", "instructions": "…", "text": "…",
//    "max_tokens": 256, …}
//       → {"summary": "…"} or {"error": "too-long" | "refused" |
//         "language" | "unavailable" | "busy" | "failed"}
//   {"op": "write", "language": "de", "instructions": "…", "text": "…",
//    "max_tokens": 1024}
//       → the same, for writing help (src/manage/compose_assist): the text
//         is the person's draft, and any mail it answers, fenced apart; the
//         answer may be longer (`longestWriting`)
// The instructions are Picacho's (the session's); the text is the mail,
// fenced off as untrusted data, as the prompt. Each request has a session
// of its own, so nothing of one thread's mail reaches another's summary,
// and the session has no tools: what the model writes is only text, which
// Picacho cleans into display text and never acts on.
// The answer is given once to `done`, from any thread: nil where it failed.
import Foundation
#if canImport(FoundationModels)
@_weakLinked import FoundationModels
#endif

public typealias PicachoSummarizeDone = @convention(c) (
    UnsafeMutableRawPointer?, UnsafePointer<UInt8>?, Int
) -> Void

private struct SummarizeRequest: Decodable {
    let op: String
    let language: String?
    let instructions: String?
    let text: String?
    let max_tokens: Int?
}

/// The longest request read, in bytes (src/manage/summarize/system.rs's
/// `REQUEST_BYTES`; Picacho's largest is about 32 KiB). Longer ones are
/// answered "too-long" without being decoded.
private let longestRequest = 256 * 1024

/// The longest summary asked for, in tokens, whatever the request says.
private let longestSummary = 512

/// The shortest summary asked for, in tokens.
private let shortestSummary = 16

/// The longest answer writing help asks for, in tokens, whatever the
/// request says (src/manage/summarize/system.rs's `WRITING_TOKENS`).
private let longestWriting = 1536

/// Whether `language` is a base language as Picacho sends it: two or three
/// lowercase ASCII letters.
private func wellFormed(_ language: String) -> Bool {
    (2...3).contains(language.utf8.count) && language.utf8.allSatisfy { (0x61...0x7a).contains($0) }
}

/// Whether the system's model can be asked for here: macOS 26 / iOS 26 and
/// later, on a device that runs it. Whether it is ready, and writes a
/// language, is asked per language (`status`).
@_cdecl("picacho_summarize_available")
public func picachoSummarizeAvailable() -> Bool {
    #if canImport(FoundationModels) && compiler(>=6.2)
    if #available(macOS 26.0, iOS 26.0, *) {
        if case .unavailable(.deviceNotEligible) = SystemLanguageModel.default.availability {
            return false
        }
        return true
    }
    #endif
    return false
}

/// Answers the request in `json` (`len` bytes, copied before returning)
/// through `done`, with `context`.
@_cdecl("picacho_summarize_request")
public func picachoSummarizeRequest(
    _ json: UnsafePointer<UInt8>?,
    _ len: Int,
    _ done: PicachoSummarizeDone,
    _ context: UnsafeMutableRawPointer?
) {
    // An oversized request isn't copied, only answered.
    let data = json.flatMap { len >= 0 && len <= longestRequest ? Data(bytes: $0, count: len) : nil }
    let oversized = json != nil && data == nil
    // The context is Rust's; it is only handed back.
    let context = UInt(bitPattern: context)
    Task.detached {
        var reply: String?
        if let data {
            reply = await answer(data)
        } else if oversized {
            reply = "{\"error\": \"too-long\"}"
        }
        let pointer = UnsafeMutableRawPointer(bitPattern: context)
        guard var answer = reply else {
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
    guard let request = try? JSONDecoder().decode(SummarizeRequest.self, from: data) else {
        return nil
    }
    #if canImport(FoundationModels) && compiler(>=6.2)
    if #available(macOS 26.0, iOS 26.0, *) {
        switch request.op {
        case "status":
            guard let language = request.language, wellFormed(language) else { return nil }
            guard writes(language) else { return "unsupported" }
            switch SystemLanguageModel.default.availability {
            case .available:
                return "ready"
            case .unavailable(.deviceNotEligible):
                return "unsupported"
            case .unavailable:
                return "preparing"
            }
        case "version":
            return ProcessInfo.processInfo.operatingSystemVersionString
        case "summarize":
            guard let language = request.language, wellFormed(language),
                  let instructions = request.instructions, let text = request.text else {
                return nil
            }
            return await summarize(
                language: language,
                instructions: instructions,
                text: text,
                maxTokens: min(max(request.max_tokens ?? 256, shortestSummary), longestSummary)
            )
        case "write":
            guard let language = request.language, wellFormed(language),
                  let instructions = request.instructions, let text = request.text else {
                return nil
            }
            return await summarize(
                language: language,
                instructions: instructions,
                text: text,
                maxTokens: min(max(request.max_tokens ?? 512, shortestSummary), longestWriting)
            )
        default:
            return nil
        }
    }
    #endif
    return nil
}

#if canImport(FoundationModels) && compiler(>=6.2)
/// Whether the system's model writes `language` (a base language).
@available(macOS 26.0, iOS 26.0, *)
private func writes(_ language: String) -> Bool {
    SystemLanguageModel.default.supportedLanguages.contains {
        $0.languageCode?.identifier == language
    }
}

/// The answer to a summary request, as JSON: the summary, or why there is
/// none. Mail is summarized as it is written (Apple's guardrails for
/// transforming content the person gave, not for writing anew), at a low
/// temperature, by a session with no tools, and nothing the model writes
/// is acted on.
@available(macOS 26.0, iOS 26.0, *)
private func summarize(
    language: String,
    instructions: String,
    text: String,
    maxTokens: Int
) async -> String {
    func reply(_ object: [String: String]) -> String {
        guard let data = try? JSONSerialization.data(withJSONObject: object),
              let json = String(data: data, encoding: .utf8) else {
            return "{\"error\": \"failed\"}"
        }
        return json
    }
    guard case .available = SystemLanguageModel.default.availability else {
        return reply(["error": "unavailable"])
    }
    guard writes(language) else {
        return reply(["error": "language"])
    }
    let model = SystemLanguageModel(guardrails: .permissiveContentTransformations)
    let session = LanguageModelSession(model: model, instructions: instructions)
    let options = GenerationOptions(temperature: 0.2, maximumResponseTokens: maxTokens)
    do {
        let response = try await session.respond(to: text, options: options)
        return reply(["summary": response.content])
    } catch let error as LanguageModelSession.GenerationError {
        switch error {
        case .exceededContextWindowSize:
            return reply(["error": "too-long"])
        case .guardrailViolation, .refusal:
            return reply(["error": "refused"])
        case .unsupportedLanguageOrLocale:
            return reply(["error": "language"])
        case .assetsUnavailable:
            return reply(["error": "unavailable"])
        case .rateLimited, .concurrentRequests:
            return reply(["error": "busy"])
        default:
            return reply(["error": "failed"])
        }
    } catch {
        return reply(["error": "failed"])
    }
}
#endif
