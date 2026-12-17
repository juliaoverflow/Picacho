//! Windows' notifications: toasts. A toast's click or button calls back as
//! it comes (on a system thread, while the toast is shown and this process
//! runs), so a toast waiting for one holds no thread: any number wait at
//! once, as many as Windows keeps.
//!
//! Each toast is tagged by its notification's key (`tag`), in Picacho's
//! group, so it can be taken back (`withdraw`) from the screen and the
//! notification center: a reminder dismissed on another device.

use windows::Data::Xml::Dom::{XmlDocument, XmlElement};
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    ToastActivatedEventArgs, ToastNotification, ToastNotificationManager,
};
use windows::core::{HSTRING, IInspectable, Interface};

/// A toast to show.
pub(super) struct Note<'a> {
    /// The AppUserModelID it's shown as (see `windows::set_app_identity`).
    pub app_id: &'a str,
    /// The notification's key: a toast of the same key replaces it.
    pub key: &'a str,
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

/// The group Picacho's toasts are in.
const GROUP: &str = "picacho";

/// A toast's tag for notification key `key`: Windows takes at most 64
/// characters, so a hash of it.
fn tag(key: &str) -> String {
    use sha2::Digest as _;
    let hash = sha2::Sha256::digest(key.as_bytes());
    hash.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

fn element(
    doc: &XmlDocument,
    name: &str,
    attributes: &[(&str, &str)],
) -> windows::core::Result<XmlElement> {
    let el = doc.CreateElement(&HSTRING::from(name))?;
    for (k, v) in attributes {
        el.SetAttribute(&HSTRING::from(*k), &HSTRING::from(*v))?;
    }
    Ok(el)
}

/// The toast's content (ToastGeneric): its texts, picture, sound and
/// buttons.
fn content(note: &Note<'_>) -> windows::core::Result<XmlDocument> {
    let doc = XmlDocument::new()?;
    let toast = element(&doc, "toast", &[("duration", "short")])?;
    let visual = element(&doc, "visual", &[])?;
    let binding = element(&doc, "binding", &[("template", "ToastGeneric")])?;
    if let Some(image) = note.image {
        // Kept round or rounded already (`manage::sender_pictures`).
        let src = format!("file:///{}", image.display());
        binding.AppendChild(&element(
            &doc,
            "image",
            &[("src", &src), ("placement", "appLogoOverride")],
        )?)?;
    }
    for text in [note.title, note.subtitle, note.body] {
        let el = element(&doc, "text", &[])?;
        el.SetInnerText(&HSTRING::from(text))?;
        binding.AppendChild(&el)?;
    }
    visual.AppendChild(&binding)?;
    toast.AppendChild(&visual)?;
    // No sound named: silent; "Default": the system's, as Windows plays
    // it without an audio element.
    match note.sound {
        Some("Default") => {}
        Some(name) => {
            let src = format!("ms-winsoundevent:Notification.{name}");
            toast.AppendChild(&element(&doc, "audio", &[("src", &src)])?)?;
        }
        None => {
            toast.AppendChild(&element(&doc, "audio", &[("silent", "true")])?)?;
        }
    }
    if !note.target.is_empty() && !note.buttons.is_empty() {
        let actions = element(&doc, "actions", &[])?;
        for (key, label) in note.buttons {
            actions.AppendChild(&element(
                &doc,
                "action",
                &[("content", label), ("arguments", key)],
            )?)?;
        }
        toast.AppendChild(&actions)?;
    }
    doc.AppendChild(&toast)?;
    Ok(doc)
}

/// Shows `note`; its click and buttons reach `respond`.
pub(super) fn show(note: Note<'_>, respond: fn(&str, &str)) -> windows::core::Result<()> {
    let toast = ToastNotification::CreateToastNotification(&content(&note)?)?;
    toast.SetTag(&HSTRING::from(tag(note.key)))?;
    toast.SetGroup(&HSTRING::from(GROUP))?;
    if !note.target.is_empty() {
        let target = note.target;
        toast.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(
            move |_, args| {
                let action = args
                    .as_ref()
                    .and_then(|a| a.cast::<ToastActivatedEventArgs>().ok())
                    .and_then(|a| a.Arguments().ok())
                    .map(|a| a.to_string_lossy())
                    .filter(|a| !a.is_empty());
                respond(&target, action.as_deref().unwrap_or("default"));
                Ok(())
            },
        ))?;
    }
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(note.app_id))?.Show(&toast)
}

/// Takes back the toast of notification key `key`, on screen or in the
/// notification center.
pub(super) fn withdraw(app_id: &str, key: &str) -> windows::core::Result<()> {
    ToastNotificationManager::History()?.RemoveGroupedTagWithId(
        &HSTRING::from(tag(key)),
        &HSTRING::from(GROUP),
        &HSTRING::from(app_id),
    )
}
