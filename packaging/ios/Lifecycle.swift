// The host app's moments (main.m), for the Swift side.

import Foundation

/// The app is launching (in front, or in the background for a refresh or a
/// notification's button): before it finishes, where the store is (the App
/// Group container, shared with the Notification Service Extension), the
/// notification center's delegate, the background refresh's handler, the
/// device's push token asked for (instant notifications), and the copies
/// in the iPhone's own apps watched.
@_cdecl("picacho_ios_app_launched")
public func picachoIosAppLaunched() {
    PicachoShared.prepare()
    PicachoNotifications.install()
    PicachoBackground.register()
    PicachoSystemBridge.shared.start()
    MainActor.assumeIsolated {
        PicachoPush.register()
        PicachoKeyboards.watch()
    }
}

/// The first scene is up, with the mail window: asks to notify (the first
/// time), and takes a share that was waiting.
@_cdecl("picacho_ios_scene_started")
public func picachoIosSceneStarted() {
    PicachoNotifications.requestPermission()
    PicachoShares.collectInBackground()
}

/// Picacho left the screen (the last of its scenes did): asks to be woken
/// to check for mail.
@_cdecl("picacho_ios_scene_backgrounded")
public func picachoIosSceneBackgrounded() {
    PicachoBackground.schedule()
}
