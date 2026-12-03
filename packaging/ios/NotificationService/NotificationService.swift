// Picacho's Notification Service Extension: instant notifications.
//
// An account whose server pushes (JMAP) is subscribed to Picacho's push
// relay, which passes each push on through APNs as an alert with
// `mutable-content`. iOS runs this extension for it before showing
// anything: the Rust library (src/ios/push.rs, src/manage/apns_push.rs)
// decrypts the push, answers a verification, or checks the account's inbox
// with the store the app keeps in the App Group container, and says what to
// show: the notifications it announced (new mail, as the app's would be:
// who and what, or only how many where mail is hidden outside Picacho, one
// per account, a newer one replacing the last), shown in the push's place;
// or nothing, where nothing new arrived. The
// push's own text ("You may have new mail") shows only if the library
// couldn't handle it in time.
//
// Dropping a notification takes Apple's filtering entitlement
// (com.apple.developer.usernotifications.filtering, PicachoPushFiltering in
// Info.plist); without it, a push with nothing to tell shows quietly in
// Notification Center instead (no sound, no banner).

import Foundation
import UserNotifications

final class NotificationService: UNNotificationServiceExtension {
    private let lock = NSLock()
    private var contentHandler: ((UNNotificationContent) -> Void)?
    private var bestAttempt: UNMutableNotificationContent?

    override func didReceive(
        _ request: UNNotificationRequest,
        withContentHandler contentHandler: @escaping (UNNotificationContent) -> Void
    ) {
        let content = (request.content.mutableCopy() as? UNMutableNotificationContent) ?? UNMutableNotificationContent()
        lock.withLock {
            self.contentHandler = contentHandler
            self.bestAttempt = content
        }
        PicachoExtension.prepare()
        guard JSONSerialization.isValidJSONObject(request.content.userInfo),
              let payload = try? JSONSerialization.data(withJSONObject: request.content.userInfo)
        else {
            deliver(content)
            return
        }
        // Held until the library answers (iOS keeps the extension until
        // its content handler is called, or its time is up).
        let completion = PicachoNSECompletion { answer in
            self.handle(answer)
        }
        payload.withUnsafeBytes { buffer in
            let bytes = buffer.bindMemory(to: UInt8.self)
            picacho_nse_receive(bytes.baseAddress, bytes.count, picachoNSEDone, completion.retained())
        }
    }

    override func serviceExtensionTimeWillExpire() {
        // The check stops at its next step; the push's own text shows.
        picacho_nse_expire()
        let content = lock.withLock { bestAttempt }
        deliver(content ?? UNMutableNotificationContent())
    }

    /// Delivers `content`, once: what comes after (a late answer, or the
    /// time running out after one) is passed over.
    private func deliver(_ content: UNNotificationContent) {
        let handler: ((UNNotificationContent) -> Void)? = lock.withLock {
            let handler = contentHandler
            contentHandler = nil
            return handler
        }
        handler?(content)
    }

    /// The library's answer: `{"outcome": "quiet" | "checked" | "failed",
    /// "notifications": [...], "badge": n}` (as src/ios.rs `notify`
    /// describes each; `badge`, the app icon's count, once the inbox was
    /// checked and where Settings shows it), or nil if it had none.
    private func handle(_ answer: [String: Any]?) {
        // A copy to change: `serviceExtensionTimeWillExpire` may hand the
        // kept one to iOS at any moment, from another thread, and it must
        // never be changed under it.
        guard let base = lock.withLock({ bestAttempt?.mutableCopy() as? UNMutableNotificationContent }) else { return }
        guard let answer, let outcome = answer["outcome"] as? String, outcome != "failed" else {
            deliver(base)
            return
        }
        // The count goes on the icon whatever is shown (even nothing), and
        // with each notification, which sets it again as it's delivered.
        let badge = (answer["badge"] as? Int).map { NSNumber(value: max(0, $0)) }
        if let badge {
            UNUserNotificationCenter.current().setBadgeCount(badge.intValue) { error in
                if let error {
                    NSLog("Picacho: the app icon's count couldn't be set: %@", error.localizedDescription)
                }
            }
        }
        let notes = (answer["notifications"] as? [[String: Any]]) ?? []
        guard let first = notes.first else {
            deliver(PicachoExtension.nothingToShow(base))
            return
        }
        // Each is shown under its own id (one per account: a newer one
        // replaces the last, as the app's do), the push dropped, where this
        // build may drop it; otherwise the first takes the push's place.
        let filtering = PicachoExtension.mayFilter
        let added = DispatchGroup()
        for note in filtering ? notes : Array(notes.dropFirst()) {
            let content = UNMutableNotificationContent()
            PicachoExtension.fill(content, with: note)
            content.badge = badge
            let id = (note["id"] as? String).flatMap { $0.isEmpty ? nil : $0 } ?? UUID().uuidString
            added.enter()
            UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: id, content: content, trigger: nil)) { error in
                if let error {
                    NSLog("Picacho: a notification couldn't be shown: %@", error.localizedDescription)
                }
                added.leave()
            }
        }
        // Delivered once they're added: iOS may end the extension then.
        added.notify(queue: .global(qos: .userInitiated)) {
            if filtering {
                self.deliver(UNNotificationContent())
            } else {
                PicachoExtension.fill(base, with: first)
                base.badge = badge
                self.deliver(base)
            }
        }
    }
}

/// Work to do once the library answers, handed to it retained as the
/// context `picachoNSEDone` takes back.
final class PicachoNSECompletion {
    private let body: ([String: Any]?) -> Void
    init(_ body: @escaping ([String: Any]?) -> Void) {
        self.body = body
    }
    func retained() -> UnsafeMutableRawPointer {
        Unmanaged.passRetained(self).toOpaque()
    }
    fileprivate func run(_ answer: [String: Any]?) {
        body(answer)
    }
}

/// What `picacho_nse_receive` calls once, from any thread: the answer's
/// JSON, or null.
let picachoNSEDone: PicachoNSEDone = { context, json, len in
    guard let context else { return }
    let completion = Unmanaged<PicachoNSECompletion>.fromOpaque(context).takeRetainedValue()
    var answer: [String: Any]?
    if let json, len > 0 {
        answer = (try? JSONSerialization.jsonObject(with: Data(bytes: json, count: len))) as? [String: Any]
    }
    completion.run(answer)
}
