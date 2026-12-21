# iPad windows (multitasking, Stage Manager)

iPad windows (multitasking, Stage Manager): each of Picacho's windows is a scene of its own (`UIApplicationSupportsMultipleScenes`, `NSUserActivityTypes` in `project.yml`;
iPhones keep one scene). The mail window (`MailApp`) stays the one that checks, sends and announces mail;
`MailApp::has_windows` (`display::scenes::supported`, `UIApplication.supportsMultipleScenes`) lets an iPad open the desktop's detached windows from the phone presentation: a message (`show_mail_window_in` with a `SceneWindow`;
the list's **Open in New Window**) and a message being written (`Placement::Window`, from the mobile composer's bar or **New messages open: New window**), which draw from it as on a computer.
`packaging/ios/main.m` keeps the scenes: the first shows the mail window; a scene the person adds shows it too (moving it there;
there is one mail window); a window GPUI opens gets a new scene (`activateSceneSessionForRequest` with a `.window` activity naming it;
gpui-mobile's window host, `gpui_ios_set_window_host`, says when windows open and close and when GPUI asks one forward);
a scene iOS lets go keeps its window parked until it reconnects, and the window closes with the scene (`didDiscardSceneSessions`);
URLs, notifications and Spotlight results go to the mail window's scene (activation conditions).
Each scene's window gets its own visibility and activity, size limits, title (App Exposé and Stage Manager show it;
the lock cover shows "Picacho"), insets (`window::detached_insets`; the keyboard as it covers each window) and a display link on its screen.
Restoration: a message or draft window's scene keeps a `display::scenes::SceneLink` (`picacho://scene/message?…` or `…/draft?…`, parsed strictly and accepted only here;
`display::scenes::remember`, `picacho_ios_window_link`); when Picacho starts again, `picacho_ios_open_scene` queues it (`display::scenes::push`, bounded) for the mail window's `open_restored_scenes`, which reads the message (or draft) off its thread and opens it for that scene (`picacho_ios_window_token`), or tells main.m to let the scene go (`picacho_ios_scene_failed`);
other windows aren't restored. The app lock goes by whether any scene is in front (`picacho_ios_app_active`, `ios::scenes::app_activity`, `LockUi::in_front`), not the mail window alone;
a covered window brings the mail window forward when tapped (`applock::LockOwner`).
New windows that may open on iOS should call `window::detached_opened` (the keyboard follows their text focus) and pad their root with `window::detached_insets`.
