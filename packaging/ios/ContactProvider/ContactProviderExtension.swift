// Picacho's contacts in Contacts, Phone and Messages (iOS 18 and later):
// iOS runs this extension to list the address books chosen for Contacts in
// Settings → Connected Apps, read-only there. The Rust library (the app's
// own, libpicacho.a) answers each page from the store in the App Group
// container (src/ios/bridge.rs, src/manage/ios_bridge.rs); the extension
// keeps nothing of its own. The app asks iOS to run it again when its
// contacts change (SystemBridge.swift).

import Contacts
import ContactProvider
import Foundation

@main
final class PicachoContactProvider: ContactProviderExtension {
    private let root = PicachoContactEnumerator()

    required init() {
        PicachoContactsHost.prepare()
    }

    func configure(for domain: any ContactProviderDomain) {}

    func enumerator(for collection: ContactItem.Identifier) -> any ContactItemEnumerator {
        root
    }

    func invalidate() async throws {
        picacho_ios_contacts_release()
    }
}

/// Every contact of the address books chosen, in pages, and what changed
/// since Contacts last read them.
final class PicachoContactEnumerator: ContactItemEnumerator, @unchecked Sendable {
    func enumerateContent(in page: ContactItemPage, for observer: any ContactItemContentObserver) async {
        let first = page == ContactItemPage.initialPage
        let answer = PicachoContactsHost.call([
            "op": "provider_page",
            "generation": first ? "" : String(decoding: page.generationMarker, as: UTF8.self),
            "offset": first ? 0 : page.offset,
            "count": max(1, observer.suggestedPageSize),
        ])
        if answer["expired"] as? Bool == true {
            observer.didFinishEnumeratingContentWithError(ContactProviderError.pageExpired)
            return
        }
        guard let generation = answer["generation"] as? String, !generation.isEmpty else {
            observer.didFinishEnumeratingContentWithError(ContactProviderError.cannotEnumerate)
            return
        }
        observer.didEnumerate(items(answer["items"]))
        let marker = Data(generation.utf8)
        if answer["more"] as? Bool == true {
            let next = answer["next"] as? Int ?? 0
            observer.didFinishEnumeratingPage(upTo: ContactItemPage(generationMarker: marker, offset: next))
        } else {
            _ = PicachoContactsHost.call(["op": "provider_done", "generation": generation])
            observer.didFinishEnumeratingContent(upTo: marker)
        }
    }

    func enumerateChanges(startingAt anchor: ContactItemSyncAnchor, for observer: any ContactItemChangeObserver) async {
        let answer = PicachoContactsHost.call([
            "op": "provider_changes",
            "generation": String(decoding: anchor.generationMarker, as: UTF8.self),
        ])
        if answer["expired"] as? Bool == true {
            observer.didFinishEnumeratingChangesWithError(ContactProviderError.changeAnchorExpired)
            return
        }
        guard let generation = answer["generation"] as? String, !generation.isEmpty else {
            observer.didFinishEnumeratingChangesWithError(ContactProviderError.cannotEnumerate)
            return
        }
        let updated = items(answer["updated"])
        if !updated.isEmpty {
            observer.didUpdate(updated)
        }
        let deleted = (answer["deleted"] as? [String] ?? []).map { ContactItem.Identifier($0) }
        if !deleted.isEmpty {
            observer.didDelete(deleted)
        }
        observer.didFinishEnumeratingChanges(
            upTo: ContactItemSyncAnchor(generationMarker: Data(generation.utf8), offset: 0),
            moreComing: false)
    }

    func invalidate() async {}

    private func items(_ list: Any?) -> [ContactItem] {
        (list as? [[String: Any]] ?? []).compactMap { item in
            guard let id = item["id"] as? String, let fields = item["fields"] as? [String: Any] else { return nil }
            let contact = CNMutableContact()
            PicachoContactFields.fill(contact, from: fields, withNote: true)
            return .contact(contact, ContactItem.Identifier(id))
        }
    }
}

/// What the extension gives the Rust library, and its calls.
enum PicachoContactsHost {
    private static let once: Void = {
        let info = Bundle.main.infoDictionary ?? [:]
        let app = info["PicachoAppBundleID"] as? String ?? ""
        let container = FileManager.default
            .containerURL(forSecurityApplicationGroupIdentifier: "group.\(app)")?
            .path ?? ""
        let keychain = info["PicachoKeychainGroup"] as? String ?? ""
        withUTF8(container) { c, cLen in
            withUTF8(keychain) { k, kLen in
                withUTF8(app) { b, bLen in
                    picacho_ios_set_shared(c, cLen, k, kLen, b, bLen)
                }
            }
        }
    }()

    /// Names the App Group container, the shared keychain access group and
    /// the app's bundle ID for the library, once per process.
    static func prepare() {
        _ = once
    }

    static func call(_ request: [String: Any]) -> [String: Any] {
        prepare()
        guard let data = try? JSONSerialization.data(withJSONObject: request) else { return [:] }
        let box = AnswerBox()
        let context = Unmanaged.passUnretained(box).toOpaque()
        data.withUnsafeBytes { raw in
            picacho_ios_contacts_call(raw.bindMemory(to: UInt8.self).baseAddress, raw.count, answerInto, context)
        }
        if let error = box.value["error"] as? String {
            NSLog("Picacho contacts: %@", error)
        }
        return box.value
    }

    private final class AnswerBox {
        var value: [String: Any] = [:]
    }

    private static let answerInto: @convention(c) (UnsafeMutableRawPointer?, UnsafePointer<UInt8>?, Int) -> Void = {
        context, ptr, len in
        guard let context, let ptr, len > 0 else { return }
        let box = Unmanaged<AnswerBox>.fromOpaque(context).takeUnretainedValue()
        box.value = (try? JSONSerialization.jsonObject(with: Data(bytes: ptr, count: len))) as? [String: Any] ?? [:]
    }

    /// Never a nil pointer: Rust takes nil for "nothing".
    private static func withUTF8<R>(_ text: String, _ body: (UnsafePointer<UInt8>?, Int) -> R) -> R {
        var text = text
        return text.withUTF8 { buffer in
            if let base = buffer.baseAddress {
                return body(base, buffer.count)
            }
            var empty: UInt8 = 0
            return withUnsafePointer(to: &empty) { body($0, 0) }
        }
    }
}
