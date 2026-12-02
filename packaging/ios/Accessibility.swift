// Announcements for VoiceOver, for Rust (src/ios.rs, announce;
// src/display/announce.rs): GPUI's iOS platform has no accessibility tree,
// so notices, sync progress and errors are posted as UIAccessibility
// announcements instead of live regions.

import UIKit

/// The most bytes of text taken; Rust already cuts announcements shorter.
private let maxAnnouncementBytes = 16 * 1024

/// Says the `len` bytes of UTF-8 at `text` (copied before it returns) while
/// VoiceOver runs and Picacho is in front; `assertive` speaks it ahead of
/// what VoiceOver is saying. From any thread.
@_cdecl("picacho_ios_announce")
public func picachoIosAnnounce(_ text: UnsafePointer<UInt8>?, _ len: Int, _ assertive: Bool) {
    guard let text, len > 0, len <= maxAnnouncementBytes else { return }
    let string = String(decoding: UnsafeBufferPointer(start: text, count: len), as: UTF8.self)
    DispatchQueue.main.async {
        guard UIAccessibility.isVoiceOverRunning,
              UIApplication.shared.applicationState == .active
        else { return }
        let priority: UIAccessibilityPriority = assertive ? .high : .default
        let announcement = NSAttributedString(
            string: string,
            attributes: [.accessibilitySpeechAnnouncementPriority: priority.rawValue]
        )
        UIAccessibility.post(notification: .announcement, argument: announcement)
    }
}
