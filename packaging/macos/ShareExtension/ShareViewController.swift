// Picacho in macOS's Share menu: text, links, pictures and files shared from
// another app (Safari, Finder, Photos, Notes…) start a new message, as the
// iOS Share extension (packaging/ios/ShareExtension) and Android's Share
// target do.
//
// The extension is sandboxed and doesn't send mail itself (the mail engine
// is the app). It copies what was shared into the App Group container
// (Shares/<id>/: the files, then share.json naming them, with the subject and
// text) and opens Picacho with picacho://share/<id>. Picacho takes the share
// (src/manage/shares.rs) and opens the composer; if Picacho can't be opened
// from here, it takes the share when its window next opens or comes forward.
//
// Built by scripts/bundle.sh into Picacho.app/Contents/PlugIns/PicachoShare.appex;
// macOS lists it under System Settings → General → Login Items & Extensions
// → Sharing (Extensions → Sharing before macOS 13).

import AppKit
import UniformTypeIdentifiers

final class ShareViewController: NSViewController {
    private let status = NSTextField(wrappingLabelWithString: "")
    private let spinner = NSProgressIndicator()
    private var started = false

    /// The App Group Picacho shares with its extensions, named in this
    /// extension's Info.plist (`PicachoAppGroup`: "<TEAM ID>.tech.pinal.picacho",
    /// from scripts/bundle.sh). A sandboxed extension can write nowhere else.
    private var container: URL? {
        guard
            let named = (Bundle.main.object(forInfoDictionaryKey: "PicachoAppGroup") as? String)?
                .trimmingCharacters(in: .whitespaces),
            !named.isEmpty, !named.hasPrefix("$(")
        else {
            return nil
        }
        return FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: named)
    }

    /// Picacho.app: this extension is its Contents/PlugIns/PicachoShare.appex.
    private var picachoApp: URL? {
        let app = Bundle.main.bundleURL
            .deletingLastPathComponent()  // PlugIns
            .deletingLastPathComponent()  // Contents
            .deletingLastPathComponent()  // Picacho.app
        return app.pathExtension == "app" ? app : nil
    }

    /// The language Picacho shows, from the widget snapshot it writes into
    /// the App Group (empty before it has written one: the system's).
    private func picachoLanguage() -> String {
        guard
            let container,
            let data = try? Data(contentsOf: container.appendingPathComponent("widget-snapshot.json")),
            let snapshot = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any]
        else {
            return ""
        }
        return snapshot["language"] as? String ?? ""
    }

    override var nibName: NSNib.Name? { nil }

    override func loadView() {
        PicachoLanguage.use(picachoLanguage())
        status.stringValue = String(localized: "Starting a message in Picacho…", bundle: .picacho)
        status.alignment = .center
        status.font = .systemFont(ofSize: NSFont.systemFontSize)
        status.preferredMaxLayoutWidth = 280
        spinner.style = .spinning
        spinner.controlSize = .regular
        spinner.isDisplayedWhenStopped = false
        spinner.startAnimation(nil)
        let stack = NSStackView(views: [spinner, status])
        stack.orientation = .vertical
        stack.alignment = .centerX
        stack.spacing = 12
        stack.edgeInsets = NSEdgeInsets(top: 24, left: 20, bottom: 24, right: 20)
        stack.translatesAutoresizingMaskIntoConstraints = false
        let root = NSView()
        root.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: root.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: root.trailingAnchor),
            stack.topAnchor.constraint(equalTo: root.topAnchor),
            stack.bottomAnchor.constraint(equalTo: root.bottomAnchor),
            root.widthAnchor.constraint(equalToConstant: 320),
        ])
        view = root
        preferredContentSize = NSSize(width: 320, height: 120)
    }

    override func viewDidAppear() {
        super.viewDidAppear()
        guard !started else { return }
        started = true
        Task { await handOver() }
    }

    private func handOver() async {
        let files = FileManager.default
        guard let container else {
            return fail(String(localized: "Picacho couldn't take this. Open Picacho once, then share again.", bundle: .picacho))
        }
        let id = UUID().uuidString
        let shares = container.appendingPathComponent("Shares", isDirectory: true)
        let folder = shares.appendingPathComponent(id, isDirectory: true)
        do {
            try files.createDirectory(at: folder, withIntermediateDirectories: true)
            // Shared files (copies of mail-to-be) stay on this Mac: not in
            // Time Machine or other backups of the App Group's container.
            var values = URLResourceValues()
            values.isExcludedFromBackup = true
            var inbox = shares
            try? inbox.setResourceValues(values)
            var share = folder
            try? share.setResourceValues(values)
        } catch {
            return fail(String(
                localized: "Picacho couldn't take this: \(error.localizedDescription)",
                bundle: .picacho,
                comment: "After the colon: why, from the system"))
        }

        var subject = ""
        var texts: [String] = []
        var names: [String] = []
        let items = extensionContext?.inputItems.compactMap { $0 as? NSExtensionItem } ?? []
        for item in items {
            if subject.isEmpty, let title = item.attributedTitle?.string {
                subject = title.trimmingCharacters(in: .whitespacesAndNewlines)
            }
            if let content = item.attributedContentText?.string.trimmingCharacters(in: .whitespacesAndNewlines),
                !content.isEmpty
            {
                texts.append(content)
            }
            for provider in item.attachments ?? [] {
                switch await Self.load(provider, into: folder, taken: names) {
                case .text(let text) where !text.isEmpty && !texts.contains(text):
                    texts.append(text)
                case .file(let name):
                    names.append(name)
                default:
                    break
                }
            }
        }

        // share.json last: Picacho takes only finished shares.
        let manifest: [String: Any] = ["subject": subject, "text": texts.joined(separator: "\n\n"), "files": names]
        do {
            let data = try JSONSerialization.data(withJSONObject: manifest)
            try data.write(to: folder.appendingPathComponent("share.json"), options: .atomic)
        } catch {
            try? files.removeItem(at: folder)
            return fail(String(
                localized: "Picacho couldn't take this: \(error.localizedDescription)",
                bundle: .picacho,
                comment: "After the colon: why, from the system"))
        }

        if let url = URL(string: "picacho://share/\(id)"), await open(url) {
            extensionContext?.completeRequest(returningItems: nil)
        } else {
            spinner.stopAnimation(nil)
            status.stringValue = String(localized: "Open Picacho to finish your message.", bundle: .picacho)
            DispatchQueue.main.asyncAfter(deadline: .now() + 2.5) { [weak self] in
                self?.extensionContext?.completeRequest(returningItems: nil)
            }
        }
    }

    private enum Loaded: Sendable {
        case text(String)
        case file(String)
        case nothing
    }

    /// One shared item: a file (copied into `folder` under a name not in
    /// `taken`), or text (a web link, or plain text).
    nonisolated private static func load(_ provider: NSItemProvider, into folder: URL, taken: [String]) async -> Loaded {
        if provider.hasItemConformingToTypeIdentifier(UTType.fileURL.identifier) {
            let item = try? await provider.loadItem(forTypeIdentifier: UTType.fileURL.identifier)
            // macOS hands file URLs over as URLs, or as their data.
            guard let url = Self.url(item), url.isFileURL else { return .nothing }
            return copy(url, named: url.lastPathComponent, into: folder, taken: taken)
        }
        if provider.hasItemConformingToTypeIdentifier(UTType.url.identifier) {
            let item = try? await provider.loadItem(forTypeIdentifier: UTType.url.identifier)
            guard let url = Self.url(item) else { return .nothing }
            return url.isFileURL ? copy(url, named: url.lastPathComponent, into: folder, taken: taken)
                : .text(url.absoluteString)
        }
        let data = provider.registeredTypeIdentifiers.first { UTType($0)?.conforms(to: .data) == true }
        if provider.hasItemConformingToTypeIdentifier(UTType.plainText.identifier),
            data.map({ UTType($0)?.conforms(to: .text) == true }) ?? true
        {
            let item = try? await provider.loadItem(forTypeIdentifier: UTType.plainText.identifier)
            if let text = item as? String {
                return .text(text)
            }
            if let text = item as? NSAttributedString {
                return .text(text.string)
            }
            if let data = item as? Data {
                return .text(String(decoding: data, as: UTF8.self))
            }
            return .nothing
        }
        guard let type = data else { return .nothing }
        // A picture or other data without a file of its own: the system
        // writes one for as long as the handler runs.
        return await withCheckedContinuation { done in
            _ = provider.loadFileRepresentation(forTypeIdentifier: type) { url, _ in
                guard let url else { return done.resume(returning: .nothing) }
                var name = provider.suggestedName ?? url.deletingPathExtension().lastPathComponent
                let ext = url.pathExtension.isEmpty ? (UTType(type)?.preferredFilenameExtension ?? "") : url.pathExtension
                if !ext.isEmpty, (name as NSString).pathExtension.isEmpty {
                    name += "." + ext
                }
                done.resume(returning: copy(url, named: name, into: folder, taken: taken))
            }
        }
    }

    /// A URL loaded from an item provider: a URL, or a URL's data.
    nonisolated private static func url(_ item: NSSecureCoding?) -> URL? {
        if let url = item as? URL {
            return url
        }
        if let data = item as? Data {
            return URL(dataRepresentation: data, relativeTo: nil)
        }
        if let text = item as? String {
            return URL(string: text)
        }
        return nil
    }

    /// The most one share copies, per file and in all: as much as a message
    /// may attach, so a large share can't fill the disk. Picacho checks the
    /// same (src/manage/shares.rs, MAX_FILE and MAX_TOTAL).
    nonisolated private static let maxFile: Int64 = 100 * 1024 * 1024
    nonisolated private static let maxTotal: Int64 = 100 * 1024 * 1024

    /// Copies what was shared at `shared` into `folder` as `name`: a file
    /// (a link is followed to its file: Picacho takes no links), or a folder
    /// or package as a zip of it.
    nonisolated private static func copy(_ shared: URL, named name: String, into folder: URL, taken: [String]) -> Loaded {
        let scoped = shared.startAccessingSecurityScopedResource()
        defer {
            if scoped { shared.stopAccessingSecurityScopedResource() }
        }
        let url = shared.resolvingSymlinksInPath()
        guard let source = try? url.resourceValues(forKeys: [.isRegularFileKey, .isDirectoryKey]) else {
            return .nothing
        }
        if source.isDirectory == true {
            return zip(url, named: name, into: folder, taken: taken)
        }
        return source.isRegularFile == true ? copyFile(url, named: name, into: folder, taken: taken) : .nothing
    }

    /// The most a folder holds for it to be zipped: its files' sizes in all
    /// (zipped, they must still fit `maxTotal`) and how many there are.
    nonisolated private static let maxFolder: Int64 = 4 * maxTotal
    nonisolated private static let maxFolderItems = 100_000

    /// A shared folder, or a package such as a Pages document, as a zip file
    /// the system makes of it (NSFileCoordinator's `forUploading`): a message
    /// attaches files, not folders. One far larger than a message may attach
    /// isn't zipped at all.
    nonisolated private static func zip(_ directory: URL, named name: String, into folder: URL, taken: [String]) -> Loaded {
        var size: Int64 = 0
        var items = 0
        let keys: Set<URLResourceKey> = [.fileSizeKey]
        guard let walk = FileManager.default.enumerator(at: directory, includingPropertiesForKeys: Array(keys))
        else { return .nothing }
        for case let file as URL in walk {
            items += 1
            size += Int64((try? file.resourceValues(forKeys: keys).fileSize) ?? 0)
            if items > maxFolderItems || size > maxFolder {
                return .nothing
            }
        }
        var zipped = Loaded.nothing
        var failure: NSError?
        // The zip lasts as long as the block runs: copied within it.
        NSFileCoordinator().coordinate(readingItemAt: directory, options: .forUploading, error: &failure) { zip in
            zipped = copyFile(zip, named: name + ".zip", into: folder, taken: taken)
        }
        return failure == nil ? zipped : .nothing
    }

    /// Copies the regular file at `url` into `folder` as `name` (made safe,
    /// and unlike the names `taken`): within `maxFile`, and with what
    /// `folder` holds already within `maxTotal`.
    nonisolated private static func copyFile(_ url: URL, named name: String, into folder: URL, taken: [String]) -> Loaded {
        guard let source = try? url.resourceValues(forKeys: [.isRegularFileKey, .fileSizeKey]),
            source.isRegularFile == true
        else { return .nothing }
        let size = Int64(source.fileSize ?? 0)
        let held = ((try? FileManager.default.contentsOfDirectory(
            at: folder, includingPropertiesForKeys: [.fileSizeKey])) ?? [])
            .reduce(Int64(0)) { sum, file in
                sum + Int64((try? file.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0)
            }
        guard size <= maxFile, held + size <= maxTotal else { return .nothing }
        var safe = name.replacingOccurrences(of: "/", with: "_").replacingOccurrences(of: ":", with: "_")
            .replacingOccurrences(of: "\\", with: "_")
            .trimmingCharacters(in: .whitespacesAndNewlines.union(.controlCharacters))
        var scalars = String.UnicodeScalarView()
        scalars.append(contentsOf: safe.unicodeScalars.filter { !CharacterSet.controlCharacters.contains($0) })
        safe = String(scalars)
        if safe.isEmpty || safe == "." || safe == ".." || safe.hasPrefix(".") || safe == "share.json" {
            safe = "attachment" + (safe.hasPrefix(".") && safe != "." && safe != ".." ? safe : "")
        }
        // Within a file name's 255 bytes, keeping the extension.
        while safe.utf8.count > 240 {
            let ext = (safe as NSString).pathExtension
            let stem = (safe as NSString).deletingPathExtension
            guard !stem.isEmpty else {
                safe = "attachment"
                break
            }
            let shorter = String(stem.dropLast())
            safe = ext.isEmpty ? shorter : "\(shorter).\(ext)"
        }
        var unique = safe
        var n = 2
        let stem = (safe as NSString).deletingPathExtension
        let ext = (safe as NSString).pathExtension
        while taken.contains(unique) || FileManager.default.fileExists(atPath: folder.appendingPathComponent(unique).path) {
            unique = ext.isEmpty ? "\(stem) \(n)" : "\(stem) \(n).\(ext)"
            n += 1
        }
        do {
            try FileManager.default.copyItem(at: url, to: folder.appendingPathComponent(unique))
            return .file(unique)
        } catch {
            return .nothing
        }
    }

    /// Opens Picacho at `url`: the Picacho this extension came with, else
    /// whichever app the system has for the link.
    private func open(_ url: URL) async -> Bool {
        if let app = picachoApp {
            let configuration = NSWorkspace.OpenConfiguration()
            configuration.activates = true
            let opened = await withCheckedContinuation { (done: CheckedContinuation<Bool, Never>) in
                NSWorkspace.shared.open([url], withApplicationAt: app, configuration: configuration) { running, error in
                    done.resume(returning: running != nil && error == nil)
                }
            }
            if opened {
                return true
            }
        }
        return NSWorkspace.shared.open(url)
    }

    private func fail(_ message: String) {
        spinner.stopAnimation(nil)
        status.stringValue = message
        DispatchQueue.main.asyncAfter(deadline: .now() + 3) { [weak self] in
            self?.extensionContext?.cancelRequest(
                withError: NSError(domain: "tech.pinal.picacho.share", code: 1))
        }
    }
}
