// What the Notification Service Extension gives the Rust library, and how
// it turns the library's notifications into what iOS shows.

import Foundation
import UserNotifications

enum PicachoExtension {
    private static let once: Void = {
        let info = Bundle.main.infoDictionary ?? [:]
        let app = appBundle
        let container = FileManager.default
            .containerURL(forSecurityApplicationGroupIdentifier: "group.\(app)")?
            .path ?? ""
        let keychain = info["PicachoKeychainGroup"] as? String ?? ""
        withNSEUTF8(container) { c, cLen in
            withNSEUTF8(keychain) { k, kLen in
                withNSEUTF8(app) { b, bLen in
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

    /// The app's bundle ID: Info.plist's PicachoAppBundleID, else this
    /// extension's without its last part.
    static var appBundle: String {
        if let id = Bundle.main.infoDictionary?["PicachoAppBundleID"] as? String, !id.isEmpty {
            return id
        }
        let own = Bundle.main.bundleIdentifier ?? "tech.pinal.picacho.notifications"
        return own.split(separator: ".").dropLast().joined(separator: ".")
    }

    /// Whether this build may drop a notification (Apple's filtering
    /// entitlement).
    static var mayFilter: Bool {
        switch Bundle.main.infoDictionary?["PicachoPushFiltering"] {
        case let on as Bool: return on
        case let on as String: return ["yes", "true", "1"].contains(on.lowercased())
        default: return false
        }
    }

    /// Fills `content` with a notification the library described: `title`,
    /// `subtitle` (the account), `body`, `target` (where a tap goes, for the
    /// app's Notifications.swift), `category` (its buttons) and `thread`.
    /// The push's own payload goes: the app reads only `target`, and
    /// `instant`, which keeps it from showing while the app is in front
    /// (Notifications.swift).
    static func fill(_ content: UNMutableNotificationContent, with note: [String: Any]) {
        let text = { (key: String) in note[key] as? String ?? "" }
        content.title = text("title")
        content.subtitle = text("subtitle")
        content.body = text("body")
        content.threadIdentifier = text("thread")
        content.categoryIdentifier = text("category")
        var info: [String: Any] = ["instant": true]
        if !text("target").isEmpty {
            info["target"] = text("target")
        }
        content.userInfo = info
        content.sound = .default
        content.interruptionLevel = .active
    }

    /// What's shown for a push that brought nothing new: nothing, where
    /// this build may drop it; otherwise a quiet note in Notification
    /// Center (no sound, no banner).
    static func nothingToShow(_ base: UNMutableNotificationContent) -> UNNotificationContent {
        if mayFilter {
            return UNNotificationContent()
        }
        base.title = String(localized: "Picacho")
        base.subtitle = ""
        base.body = String(localized: "Checked for new mail: nothing new.")
        base.sound = nil
        base.interruptionLevel = .passive
        base.relevanceScore = 0
        base.userInfo = [:]
        return base
    }
}

/// Calls `body` with `text`'s UTF-8 bytes and their length (never a nil
/// pointer: the library takes nil for "nothing").
func withNSEUTF8<R>(_ text: String, _ body: (UnsafePointer<UInt8>?, Int) -> R) -> R {
    var text = text
    return text.withUTF8 { buffer in
        if let base = buffer.baseAddress {
            return body(base, buffer.count)
        }
        var empty: UInt8 = 0
        return withUnsafePointer(to: &empty) { body($0, 0) }
    }
}

/// Schedules the notifications the library described for the next
/// delivery of held mail (src/ios.rs `schedule_delivery`), as the app's
/// Notifications.swift does: a push that brought mail scheduled delivery
/// holds is announced at the delivery's time, which the library has
/// marked as promised, so the extension must schedule it itself.
@_cdecl("picacho_ios_schedule_notifications")
public func picachoNSEScheduleNotifications(_ ptr: UnsafePointer<UInt8>?, _ len: Int) {
    guard let ptr, len > 0,
          let plan = (try? JSONSerialization.jsonObject(with: Data(bytes: ptr, count: len))) as? [String: Any],
          let prefix = plan["prefix"] as? String, !prefix.isEmpty
    else { return }
    let notes = plan["notes"] as? [[String: Any]] ?? []
    let center = UNUserNotificationCenter.current()
    // The extension may end once its push is answered: wait (briefly) for
    // the requests to be made.
    let done = DispatchSemaphore(value: 0)
    center.getPendingNotificationRequests { pending in
        let stale = pending.map(\.identifier).filter { $0.hasPrefix(prefix) }
        center.removePendingNotificationRequests(withIdentifiers: stale)
        let group = DispatchGroup()
        for note in notes {
            let text = { (key: String) in note[key] as? String ?? "" }
            guard text("id").hasPrefix(prefix),
                  let at = (note["at"] as? NSNumber)?.doubleValue
            else { continue }
            let content = UNMutableNotificationContent()
            content.title = text("title")
            content.subtitle = text("subtitle")
            content.body = text("body")
            content.sound = .default
            content.threadIdentifier = text("thread")
            content.categoryIdentifier = text("category")
            var info: [String: Any] = ["delivery": true]
            if !text("target").isEmpty {
                info["target"] = text("target")
            }
            content.userInfo = info
            let wait = max(1, at - Date().timeIntervalSince1970)
            let trigger = UNTimeIntervalNotificationTrigger(timeInterval: wait, repeats: false)
            let request = UNNotificationRequest(identifier: text("id"), content: content, trigger: trigger)
            group.enter()
            center.add(request) { error in
                if let error {
                    NSLog("Picacho: a delivery's notification couldn't be scheduled: %@", error.localizedDescription)
                }
                group.leave()
            }
        }
        group.notify(queue: .global()) { done.signal() }
    }
    _ = done.wait(timeout: .now() + 2)
}
