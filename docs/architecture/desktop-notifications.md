# Desktop notifications

Desktop notifications: `display/notify.rs` builds them; `notify/xdg.rs` (Linux, the BSDs) sends them over D-Bus on one session-bus connection whose listener thread hears every notification's `ActionInvoked` and `NotificationClosed` (checked against the server that showed it;
targets kept by id, at most `xdg::MOST_WAITING`), `notify/toast.rs` (Windows) gives each toast a callback, and `notify/macos.rs` posts through UNUserNotificationCenter (objc2-user-notifications), each notification's target in its userInfo and its buttons from a category named after them, answered by a delegate installed as the window opens (`notify::install`) and lazily by the background process;
outside an app bundle there is no center, so nothing shows. None holds a thread while waiting for a click;
all answer through `notify::respond`.
