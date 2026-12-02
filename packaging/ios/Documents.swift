// Email files other apps open in Picacho: an .eml or Outlook .msg chosen in
// Files, a Mail attachment, or "Open in Picacho" from a share sheet
// (Info.plist's CFBundleDocumentTypes). main.m hands each file URL here.
//
// Each file is copied into Picacho's caches (Caches/opened/<UUID>/<name>),
// keeping an extension Rust goes by, read no further than the largest
// email file Picacho opens, and handed to the window as `file:` and its
// path (src/display/launch.rs), which shows it as a message
// (src/display/message_window.rs). The copy is made off the main thread,
// coordinated with whatever provides the file (iCloud Drive, another app's
// File Provider), inside the file's security scope when iOS gives one.
// A copy iOS made into Documents/Inbox for Picacho goes once taken; copies
// older than a day go as more files arrive.

import Foundation
import UniformTypeIdentifiers

enum PicachoDocuments {
    /// The largest .eml copied: the largest message Picacho reads back
    /// (src/manage/store.rs, `MAX_SOURCE`).
    private static let mostEml: Int64 = 200 * 1024 * 1024
    /// The largest Outlook .msg copied (src/display/message_window.rs,
    /// `MAX_MSG_FILE`).
    private static let mostMsg: Int64 = 64 * 1024 * 1024
    /// Copies (and leftovers in Documents/Inbox) go after a day.
    private static let stale: TimeInterval = 24 * 60 * 60
    /// The longest name kept for a copy, before its extension.
    private static let longestName = 120
    /// Copies are made here, one at a time, off the main thread.
    private static let queue = DispatchQueue(label: "tech.pinal.picacho.documents", qos: .userInitiated)
    /// Outlook's .msg (declared in Info.plist's UTImportedTypeDeclarations).
    private static let msgType = UTType("com.microsoft.outlook.msg")

    /// Copies the email file at `url` and hands the copy to the window.
    /// Called on the main thread with the URL iOS gave the scene: its
    /// security scope (an Open in Place file) is entered here, while the
    /// URL is the one iOS made, and left once the copy is made.
    static func open(_ url: NSURL) {
        guard url.isFileURL else { return }
        let scoped = url.startAccessingSecurityScopedResource()
        queue.async {
            defer {
                if scoped {
                    url.stopAccessingSecurityScopedResource()
                }
            }
            take(url as URL)
        }
    }

    private static func take(_ url: URL) {
        let files = FileManager.default
        guard let caches = files.urls(for: .cachesDirectory, in: .userDomainMask).first?
            .appendingPathComponent("opened", isDirectory: true)
        else {
            return
        }
        prune(caches)
        let inbox = inboxFolder()
        if let inbox {
            prune(inbox)
        }
        var copied: URL?
        var refused: NSError?
        // Coordinated, so a file still being written (or downloaded from
        // iCloud Drive) is read whole.
        NSFileCoordinator(filePresenter: nil).coordinate(
            readingItemAt: url, options: [.withoutChanges], error: &refused
        ) { readable in
            copied = copy(readable, named: url, into: caches)
        }
        if let refused {
            NSLog("Picacho couldn't read an email file it was given: %@", refused)
        }
        // iOS's own copy for Picacho: not needed once copied (nor if it
        // couldn't be).
        if let inbox, isInside(url, inbox) {
            try? files.removeItem(at: url)
        }
        guard let copied else {
            return
        }
        withPicachoUTF8("file:" + copied.path) { picacho_ios_launch($0, $1) }
    }

    /// Copies the regular file at `from` into a folder of its own in
    /// `caches`, named after `original` with an email file's extension.
    /// None past the largest Picacho opens: the size is checked before it is
    /// read, and the copy stops there whatever the file grows to meanwhile.
    private static func copy(_ from: URL, named original: URL, into caches: URL) -> URL? {
        let files = FileManager.default
        let values = try? from.resourceValues(forKeys: [.isRegularFileKey, .fileSizeKey, .contentTypeKey])
        guard values?.isRegularFile == true else {
            return nil
        }
        let ext = emailExtension(of: original, type: values?.contentType)
        let most = ext == "msg" ? mostMsg : mostEml
        if let size = values?.fileSize, Int64(size) > most {
            NSLog("Picacho didn't open an email file larger than it opens (%lld bytes)", Int64(size))
            return nil
        }
        let folder = caches.appendingPathComponent(UUID().uuidString, isDirectory: true)
        let to = folder.appendingPathComponent(name(of: original, ext: ext))
        do {
            try files.createDirectory(at: folder, withIntermediateDirectories: true)
            // Readable once the device has been unlocked since it started,
            // as the rest of Picacho's data.
            guard
                files.createFile(
                    atPath: to.path, contents: nil,
                    attributes: [.protectionKey: FileProtectionType.completeUntilFirstUserAuthentication])
            else {
                throw CocoaError(.fileWriteUnknown)
            }
            let input = try FileHandle(forReadingFrom: from)
            defer { try? input.close() }
            let output = try FileHandle(forWritingTo: to)
            defer { try? output.close() }
            var total: Int64 = 0
            while let chunk = try input.read(upToCount: 256 * 1024), !chunk.isEmpty {
                total += Int64(chunk.count)
                if total > most {
                    throw CocoaError(.fileReadTooLarge)
                }
                try output.write(contentsOf: chunk)
            }
            try output.synchronize()
            return to
        } catch {
            NSLog("Picacho couldn't copy an email file it was given: %@", error as NSError)
            try? files.removeItem(at: folder)
            return nil
        }
    }

    /// "eml" or "msg": the file's own, else its type's (Outlook's .msg, or
    /// any other email message).
    static func emailExtension(of url: URL, type: UTType?) -> String {
        let own = url.pathExtension.lowercased()
        if own == "eml" || own == "msg" {
            return own
        }
        if let type, let msgType, type.conforms(to: msgType) {
            return "msg"
        }
        return "eml"
    }

    /// A file name for the copy: the original's, without path separators,
    /// control characters or leading dots, shortened, with `ext`.
    static func name(of url: URL, ext: String) -> String {
        let own = url.pathExtension.lowercased()
        let base = own == ext ? url.deletingPathExtension().lastPathComponent : url.lastPathComponent
        let disallowed = CharacterSet.controlCharacters
            .union(.illegalCharacters)
            .union(CharacterSet(charactersIn: "/\\:"))
        let underscore: Unicode.Scalar = "_"
        var stem = String(String.UnicodeScalarView(base.unicodeScalars.map { disallowed.contains($0) ? underscore : $0 }))
        stem = String(stem.drop(while: { $0 == "." || $0.isWhitespace }).prefix(longestName))
            .trimmingCharacters(in: .whitespaces)
        return (stem.isEmpty ? "message" : stem) + "." + ext
    }

    /// Where iOS copies a file opened in Picacho that it doesn't open in
    /// place: Documents/Inbox.
    private static func inboxFolder() -> URL? {
        FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first?
            .appendingPathComponent("Inbox", isDirectory: true)
    }

    /// Whether `url` is inside `folder` (symbolic links resolved: iOS's
    /// /var is /private/var).
    private static func isInside(_ url: URL, _ folder: URL) -> Bool {
        let path = url.resolvingSymlinksInPath().standardizedFileURL.path
        let folderPath = folder.resolvingSymlinksInPath().standardizedFileURL.path
        return path.hasPrefix(folderPath + "/")
    }

    /// Removes what's in `folder` from over a day ago.
    private static func prune(_ folder: URL) {
        let files = FileManager.default
        guard
            let items = try? files.contentsOfDirectory(
                at: folder, includingPropertiesForKeys: [.creationDateKey], options: [])
        else {
            return
        }
        for item in items {
            let created = (try? item.resourceValues(forKeys: [.creationDateKey]).creationDate) ?? .distantPast
            if created.timeIntervalSinceNow < -stale {
                try? files.removeItem(at: item)
            }
        }
    }
}

/// main.m: iOS opened an email file in Picacho. `url` is the NSURL iOS
/// gave the scene, unretained, valid for the call.
@_cdecl("picacho_ios_open_document")
public func picachoIosOpenDocument(_ url: UnsafeRawPointer?) {
    guard let url else { return }
    PicachoDocuments.open(Unmanaged<NSURL>.fromOpaque(url).takeUnretainedValue())
}
