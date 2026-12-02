// Whether a hardware keyboard is connected, for Rust (src/ios.rs,
// src/display/hardware_keyboard.rs): a Magic Keyboard, a Smart Keyboard
// Folio, a Bluetooth or USB keyboard. GameController knows of each one
// (iPadOS 14 and later) and says when one connects or goes away; a tablet
// then offers Settings → Keyboard Shortcuts.

import Foundation
import GameController

@MainActor
enum PicachoKeyboards {
    private static var watching = false

    /// Tells Rust what is connected now, and from then on of each change.
    static func watch() {
        guard !watching else { return }
        watching = true
        let center = NotificationCenter.default
        for name in [Notification.Name.GCKeyboardDidConnect, .GCKeyboardDidDisconnect] {
            center.addObserver(forName: name, object: nil, queue: .main) { _ in
                // Asked once the notification is through: the keyboard
                // going away may still be `coalesced` during it.
                DispatchQueue.main.async {
                    MainActor.assumeIsolated { tell() }
                }
            }
        }
        tell()
    }

    private static func tell() {
        picacho_ios_hardware_keyboard(GCKeyboard.coalesced != nil)
    }
}
