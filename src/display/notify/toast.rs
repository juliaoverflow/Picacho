//! Windows' notifications: toasts. A toast's click or button calls back as
//! it comes (on a system thread, while the toast is shown and this process
//! runs), so a toast waiting for one holds no thread: any number wait at
//! once, as many as Windows keeps.

use tauri_winrt_notification::{Duration, IconCrop, Sound, Toast};

/// A toast to show.
pub(super) struct Note<'a> {
    /// The AppUserModelID it's shown as (see `windows::set_app_identity`).
    pub app_id: &'a str,
    pub title: &'a str,
    pub subtitle: &'a str,
    pub body: &'a str,
    /// The system's sound of this name ("Default"), or none.
    pub sound: Option<&'a str>,
    /// Action keys and labels of its buttons.
    pub buttons: &'a [(&'a str, &'a str)],
    /// What its click and buttons act on (`Target`'s JSON), handed back
    /// with the action's key ("default" for a click); empty for a toast
    /// no click is heard on.
    pub target: String,
    /// A picture shown with it (the sender's), a file.
    pub image: Option<&'a std::path::Path>,
}

/// Shows `note`; its click and buttons reach `respond`.
pub(super) fn show(
    note: Note<'_>,
    respond: fn(&str, &str),
) -> Result<(), tauri_winrt_notification::Error> {
    let mut toast = Toast::new(note.app_id)
        .title(note.title)
        .text1(note.subtitle)
        .text2(note.body)
        .sound(note.sound.and_then(|s| s.parse::<Sound>().ok()))
        .duration(Duration::Short);
    // Kept round or rounded already (`manage::sender_pictures`).
    if let Some(image) = note.image {
        toast = toast.icon(image, IconCrop::Square, "");
    }
    if !note.target.is_empty() {
        for (key, label) in note.buttons {
            toast = toast.add_button(label, key);
        }
        let target = note.target;
        toast = toast.on_activated(move |action| {
            respond(&target, action.as_deref().unwrap_or("default"));
            Ok(())
        });
    }
    toast.show()
}
