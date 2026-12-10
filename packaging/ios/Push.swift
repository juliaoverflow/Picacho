// Instant notifications, the app's side (src/ios/push.rs, and
// src/manage/apns_push.rs for what they do): the App Group container the
// store lives in, which the Notification Service Extension opens too, and
// the device's APNs token.

import Foundation
import UIKit

enum PicachoShared {
    /// Names the App Group container, the keychain access group shared with
    /// the extension (Info.plist's PicachoKeychainGroup) and the bundle ID
    /// for Rust, which moves the store into the container if it isn't
    /// there yet; then keeps the data directory out of iCloud and computer
    /// backups: the mail downloads again, and backups would otherwise keep
    /// a copy of it outside this device. Before anything opens the store or
    /// reads the keychain.
    static func prepare() {
        handOverManagedConfiguration()
        let bundle = Bundle.main.bundleIdentifier ?? ""
        let container = picachoGroupContainer()?.path ?? ""
        let keychain = Bundle.main.infoDictionary?["PicachoKeychainGroup"] as? String ?? ""
        withPicachoUTF8(container) { c, cLen in
            withPicachoUTF8(keychain) { k, kLen in
                withPicachoUTF8(bundle) { b, bLen in
                    picacho_ios_set_shared(c, cLen, k, kLen, b, bLen)
                }
            }
        }
        var buffer = [UInt8](repeating: 0, count: 4096)
        let len = buffer.withUnsafeMutableBufferPointer { picacho_ios_data_dir($0.baseAddress, $0.count) }
        guard len > 0 else {
            NSLog("Picacho: no data directory.")
            return
        }
        var data = URL(fileURLWithPath: String(decoding: buffer[..<len], as: UTF8.self), isDirectory: true)
        var values = URLResourceValues()
        values.isExcludedFromBackup = true
        do {
            try data.setResourceValues(values)
        } catch {
            NSLog("Couldn't keep the mail cache out of backups: %@", error.localizedDescription)
        }
    }
}

extension PicachoShared {
    /// The app's managed configuration, which an organization's device
    /// management sends with the app, as JSON for Rust's policy
    /// (src/manage/policy.rs), before it's first read. Values JSON has no
    /// form for (dates, data) are left out.
    static func handOverManagedConfiguration() {
        guard let managed = UserDefaults.standard.dictionary(forKey: "com.apple.configuration.managed"),
              !managed.isEmpty
        else { return }
        let usable = managed.compactMapValues(jsonValue)
        guard let data = try? JSONSerialization.data(withJSONObject: usable) else { return }
        data.withUnsafeBytes { raw in
            picacho_ios_set_managed(raw.bindMemory(to: UInt8.self).baseAddress, raw.count)
        }
    }

    private static func jsonValue(_ value: Any) -> Any? {
        switch value {
        case let v as String: return v
        case let v as NSNumber: return v
        case let v as [Any]: return v.compactMap(jsonValue)
        case let v as [String: Any]: return v.compactMapValues(jsonValue)
        default: return nil
        }
    }
}

enum PicachoPush {
    /// Asks iOS for the device's APNs token (every launch: it may change).
    /// The app delegate hands it to `picacho_ios_push_registered`.
    @MainActor
    static func register() {
        UIApplication.shared.registerForRemoteNotifications()
    }

    /// Whether this build is signed for APNs' development environment: its
    /// provisioning profile says so (`aps-environment`). App Store and
    /// TestFlight builds carry no profile, and use production.
    static let sandbox: Bool = {
        guard let path = Bundle.main.path(forResource: "embedded", ofType: "mobileprovision"),
              let raw = FileManager.default.contents(atPath: path),
              let text = String(data: raw, encoding: .isoLatin1),
              let start = text.range(of: "<?xml"),
              let end = text.range(of: "</plist>", range: start.lowerBound..<text.endIndex)
        else {
            return false
        }
        let plist = String(text[start.lowerBound..<end.upperBound])
        guard let data = plist.data(using: .isoLatin1),
              let profile = try? PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any],
              let entitlements = profile["Entitlements"] as? [String: Any]
        else {
            return false
        }
        return entitlements["aps-environment"] as? String == "development"
    }()
}

/// The app delegate got the device's APNs token (an NSData, unretained).
@_cdecl("picacho_ios_push_registered")
public func picachoIosPushRegistered(_ token: UnsafeMutableRawPointer?) {
    guard let token else { return }
    let data = Unmanaged<NSData>.fromOpaque(token).takeUnretainedValue() as Data
    data.withUnsafeBytes { buffer in
        let bytes = buffer.bindMemory(to: UInt8.self)
        picacho_ios_push_token(bytes.baseAddress, bytes.count, PicachoPush.sandbox)
    }
}

/// iOS couldn't give a token (the Simulator, no network, or a build signed
/// without the Push Notifications capability): instant notifications wait
/// for the next launch; background refresh still checks.
@_cdecl("picacho_ios_push_failed")
public func picachoIosPushFailed(_ error: UnsafeMutableRawPointer?) {
    guard let error else { return }
    let failure = Unmanaged<NSError>.fromOpaque(error).takeUnretainedValue()
    NSLog("Picacho: no push token: %@", failure.localizedDescription)
}

/// Background time while the store is written (src/manage/store.rs
/// `WriteActivity`): the store is in the App Group container, and iOS ends
/// an app it suspends while it holds a lock on a file there, as a write
/// does. Rust says when writes begin and when they've stopped a while;
/// both are passed to the main thread in order, never waited for (the main
/// thread may be waiting on the store).
enum PicachoWrites {
    @MainActor private static var task = UIBackgroundTaskIdentifier.invalid

    @MainActor
    static func begin() {
        guard task == .invalid else { return }
        task = UIApplication.shared.beginBackgroundTask(withName: "picacho-write") {
            // Out of time (iOS calls this on the main thread).
            MainActor.assumeIsolated { end() }
        }
    }

    @MainActor
    static func end() {
        guard task != .invalid else { return }
        UIApplication.shared.endBackgroundTask(task)
        task = .invalid
    }
}

@_cdecl("picacho_ios_write_begin")
public func picachoIosWriteBegin() {
    DispatchQueue.main.async { MainActor.assumeIsolated { PicachoWrites.begin() } }
}

@_cdecl("picacho_ios_write_end")
public func picachoIosWriteEnd() {
    DispatchQueue.main.async { MainActor.assumeIsolated { PicachoWrites.end() } }
}
