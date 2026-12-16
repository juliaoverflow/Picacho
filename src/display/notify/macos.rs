//! macOS's notifications, through NSUserNotificationCenter. A
//! notification's click or button calls back as it comes (on the main
//! thread, whose run loop the app runs), so one waiting for a click holds
//! no thread: any number wait at once. mac-notification-sys keeps what each
//! calls back with until it's answered, for at most its `MAX_HANDLERS`
//! (patched, see Picacho-Patches' mac-notification-sys).

use mac_notification_sys::{MainButton, Notification, NotificationResponse};

/// A notification to show.
pub(super) struct Note<'a> {
    pub title: &'a str,
    pub subtitle: &'a str,
    pub body: &'a str,
    /// Whether it plays the system's notification sound.
    pub sound: bool,
    /// Action keys and labels of its buttons.
    pub buttons: &'a [(&'static str, &'static str)],
    /// The label of the button that shows several as a menu.
    pub actions_label: &'a str,
    /// What its click and buttons act on (`Target`'s JSON), handed back
    /// with the action's key ("default" for a click); empty for a
    /// notification no click is heard on.
    pub target: String,
    /// A picture shown with it (the sender's), a file.
    pub image: Option<&'a std::path::Path>,
}

/// Shows `note`; its click and buttons reach `respond`.
pub(super) fn show(
    note: Note<'_>,
    respond: fn(&str, &str),
) -> Result<(), mac_notification_sys::error::Error> {
    static APP: std::sync::Once = std::sync::Once::new();
    APP.call_once(|| {
        // Outside the app bundle macOS has no identity to show; keep the default.
        if std::env::current_exe()
            .is_ok_and(|p| p.to_string_lossy().contains(".app/Contents/MacOS"))
        {
            let _ = mac_notification_sys::set_application("tech.pinal.picacho");
        }
    });
    let mut n = Notification::new();
    n.title(note.title).message(note.body);
    if !note.subtitle.is_empty() {
        n.subtitle(note.subtitle);
    }
    if note.sound {
        n.default_sound();
    }
    let image = note.image.map(|p| p.to_string_lossy().into_owned());
    if let Some(image) = &image {
        n.content_image(image);
    }
    if note.target.is_empty() {
        n.asynchronous(true);
        return n.send().map(|_| ());
    }
    let labels: Vec<&str> = note.buttons.iter().map(|(_, label)| *label).collect();
    match labels.as_slice() {
        [] => {}
        [one] => {
            n.main_button(MainButton::SingleAction(one));
        }
        // Several show as a menu on one button.
        several => {
            n.main_button(MainButton::DropdownActions(note.actions_label, several));
        }
    }
    let buttons = note.buttons.to_vec();
    let target = note.target;
    n.send_with_handler(move |response| match response {
        NotificationResponse::Click => respond(&target, "default"),
        NotificationResponse::ActionButton(label) => {
            // The menu's own button (not one of its items) answers with
            // its label: taken for the first action, as before.
            if let Some((key, _)) = buttons
                .iter()
                .find(|(_, l)| *l == label)
                .or_else(|| buttons.first())
            {
                respond(&target, key);
            }
        }
        NotificationResponse::Reply(_)
        | NotificationResponse::CloseButton(_)
        | NotificationResponse::None => {}
    })
}
