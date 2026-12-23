//! macOS's notifications, through UNUserNotificationCenter. Each carries
//! what it acts on (`Target`'s JSON) in its userInfo, and its buttons come
//! from a category named after them, as on iOS (packaging/ios/
//! Notifications.swift): a click or button reaches the center's delegate,
//! which hands it to `respond` on the main queue. Nothing is kept per
//! notification, so any number wait at once, also across restarts.
//!
//! The center needs an app bundle: run from a bare binary (`cargo run`),
//! Picacho shows no notifications.

use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{AllocAnyThread, define_class, msg_send};
use objc2_foundation::{
    NSArray, NSBundle, NSDictionary, NSError, NSObject, NSObjectProtocol, NSSet, NSString, NSURL,
};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotification, UNNotificationAction,
    UNNotificationActionOptions, UNNotificationAttachment, UNNotificationCategory,
    UNNotificationCategoryOptions, UNNotificationDefaultActionIdentifier,
    UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
    UNNotificationSound, UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};
use std::sync::{Mutex, OnceLock};

/// A notification to show.
pub(super) struct Note<'a> {
    /// The notification's key, by which it's taken back (`withdraw`).
    pub key: &'a str,
    pub title: &'a str,
    pub subtitle: &'a str,
    pub body: &'a str,
    /// Whether it plays the system's notification sound.
    pub sound: bool,
    /// Action keys and labels of its buttons.
    pub buttons: &'a [(&'static str, &'static str)],
    /// What its click and buttons act on (`Target`'s JSON), handed back
    /// with the action's key ("default" for a click); empty for a
    /// notification no click is heard on.
    pub target: String,
    /// A picture shown with it (the sender's), a file.
    pub image: Option<&'a std::path::Path>,
}

const TARGET_KEY: &str = "target";

static RESPOND: OnceLock<fn(&str, &str)> = OnceLock::new();

/// The categories registered so far, by identifier, with their buttons:
/// the center takes them all at once, replacing those it had.
static CATEGORIES: Mutex<Vec<(String, Buttons)>> = Mutex::new(Vec::new());

/// Action keys and labels.
type Buttons = Vec<(&'static str, &'static str)>;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "PicachoNotificationDelegate"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        // Shown while Picacho is in front too: it notifies only while its
        // window isn't, or from the background process.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            completion: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            completion.call((UNNotificationPresentationOptions::Banner
                | UNNotificationPresentationOptions::List
                | UNNotificationPresentationOptions::Sound,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            completion: &block2::DynBlock<dyn Fn()>,
        ) {
            answered(response);
            completion.call(());
        }
    }
);

impl Delegate {
    fn new() -> Retained<Self> {
        let this = Self::alloc().set_ivars(());
        // SAFETY: NSObject's init, on a freshly allocated object.
        unsafe { msg_send![super(this), init] }
    }
}

/// A click or button: its target and action go to `RESPOND` on the main
/// queue's next turn, outside the center's callback, so a response that
/// shows a notification doesn't wait on the center.
fn answered(response: &UNNotificationResponse) {
    let action = response.actionIdentifier();
    // SAFETY: a static NSString the framework exports.
    let action = if &*action == unsafe { UNNotificationDefaultActionIdentifier } {
        "default".to_owned()
    } else {
        action.to_string()
    };
    let info = response.notification().request().content().userInfo();
    let target = info
        .objectForKey(&NSString::from_str(TARGET_KEY))
        .and_then(|value| value.downcast::<NSString>().ok())
        .map(|value| value.to_string())
        .unwrap_or_default();
    // The dismiss action, and notifications that act on nothing.
    if target.is_empty() || action.starts_with("com.apple.") {
        return;
    }
    let Some(respond) = RESPOND.get().copied() else {
        return;
    };
    DispatchQueue::main().exec_async(move || {
        // A panic mustn't unwind into libdispatch.
        let _ = std::panic::catch_unwind(|| respond(&target, &action));
    });
}

/// The notification center, where Picacho runs from its app bundle.
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    NSBundle::mainBundle().bundleIdentifier()?;
    Some(UNUserNotificationCenter::currentNotificationCenter())
}

/// Becomes the center's delegate and asks to notify, once. Called as
/// Picacho starts, so a click that launched it is heard.
pub(super) fn install(respond: fn(&str, &str)) {
    static DONE: OnceLock<()> = OnceLock::new();
    let _ = RESPOND.set(respond);
    DONE.get_or_init(|| {
        let Some(center) = center() else {
            return;
        };
        // The center holds its delegate weakly: this one lives as long as
        // the process.
        let delegate = Delegate::new();
        center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        std::mem::forget(delegate);
        let asked = RcBlock::new(|allowed: Bool, error: *mut NSError| {
            if !allowed.as_bool() {
                // SAFETY: the error the framework hands over, or null.
                let reason = unsafe { error.as_ref() }
                    .map(|e| e.localizedDescription().to_string())
                    .unwrap_or_default();
                eprintln!("Picacho: notifications weren't allowed: {reason}");
            }
        });
        center.requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert
                | UNAuthorizationOptions::Sound
                | UNAuthorizationOptions::Badge,
            &asked,
        );
    });
}

/// The identifier of the category with these buttons, registered first
/// where it's new.
fn category(center: &UNUserNotificationCenter, buttons: &[(&'static str, &'static str)]) -> String {
    let id = buttons
        .iter()
        .fold(String::from("picacho"), |mut id, (key, label)| {
            id.push_str(&format!(".{key}={label}"));
            id
        });
    let mut known = CATEGORIES.lock().unwrap_or_else(|e| e.into_inner());
    if known.iter().any(|(k, _)| *k == id) {
        return id;
    }
    known.push((id.clone(), buttons.to_vec()));
    let categories: Vec<Retained<UNNotificationCategory>> = known
        .iter()
        .map(|(id, buttons)| {
            let actions: Vec<Retained<UNNotificationAction>> = buttons
                .iter()
                .map(|(key, label)| {
                    UNNotificationAction::actionWithIdentifier_title_options(
                        &NSString::from_str(key),
                        &NSString::from_str(label),
                        UNNotificationActionOptions::empty(),
                    )
                })
                .collect();
            UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(
                &NSString::from_str(id),
                &NSArray::from_retained_slice(&actions),
                &NSArray::new(),
                UNNotificationCategoryOptions::empty(),
            )
        })
        .collect();
    center.setNotificationCategories(&NSSet::from_retained_slice(&categories));
    id
}

/// The picture as an attachment. The center moves the file it's given into
/// its own store, so it gets a copy.
fn attachment(image: &std::path::Path) -> Option<Retained<UNNotificationAttachment>> {
    let extension = image.extension().and_then(|e| e.to_str()).unwrap_or("png");
    let copy = crate::sys::temp_dir().join(format!(
        "picacho-notification-{}.{extension}",
        uuid::Uuid::new_v4()
    ));
    crate::sys::fs::copy(image, &copy).ok()?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(&copy.to_string_lossy()));
    // SAFETY: no options.
    let attachment = unsafe {
        UNNotificationAttachment::attachmentWithIdentifier_URL_options_error(
            &NSString::from_str(""),
            &url,
            None,
        )
    };
    if attachment.is_err() {
        let _ = crate::sys::fs::remove_file(&copy);
    }
    attachment.ok()
}

/// Shows `note`; its click and buttons reach `respond`.
pub(super) fn show(note: Note<'_>, respond: fn(&str, &str)) -> Result<(), String> {
    install(respond);
    let center = center().ok_or("not running from the app bundle")?;
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(note.title));
    content.setBody(&NSString::from_str(note.body));
    if !note.subtitle.is_empty() {
        content.setSubtitle(&NSString::from_str(note.subtitle));
    }
    if note.sound {
        content.setSound(Some(&UNNotificationSound::defaultSound()));
    }
    if let Some(attachment) = note.image.and_then(attachment) {
        content.setAttachments(&NSArray::from_retained_slice(&[attachment]));
    }
    if !note.target.is_empty() {
        let info = NSDictionary::<NSString, NSString>::from_slices(
            &[&*NSString::from_str(TARGET_KEY)],
            &[&*NSString::from_str(&note.target)],
        );
        // SAFETY: string keys and values, as userInfo must hold
        // (property-list types).
        unsafe { content.setUserInfo(&Retained::cast_unchecked::<NSDictionary>(info)) };
        if !note.buttons.is_empty() {
            content.setCategoryIdentifier(&NSString::from_str(&category(&center, note.buttons)));
        }
    }
    let identifier = uuid::Uuid::new_v4().to_string();
    {
        let mut shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        shown.retain(|(k, _)| k != note.key);
        shown.push_back((note.key.to_owned(), identifier.clone()));
        while shown.len() > MOST_SHOWN {
            shown.pop_front();
        }
    }
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &NSString::from_str(&identifier),
        &content,
        None,
    );
    let added = RcBlock::new(|error: *mut NSError| {
        // SAFETY: the error the framework hands over, or null.
        if let Some(error) = unsafe { error.as_ref() } {
            eprintln!(
                "Picacho: a notification couldn't be shown: {}",
                error.localizedDescription()
            );
        }
    });
    center.addNotificationRequest_withCompletionHandler(&request, Some(&added));
    Ok(())
}

/// The notifications shown lately: (key, identifier), oldest first.
static SHOWN: Mutex<std::collections::VecDeque<(String, String)>> =
    Mutex::new(std::collections::VecDeque::new());
/// How many are remembered to take back.
const MOST_SHOWN: usize = 256;

/// Takes back the notification of key `key`, on screen or in the
/// notification center.
pub(super) fn withdraw(key: &str) {
    let identifier = {
        let mut shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        let Some(at) = shown.iter().position(|(k, _)| k == key) else {
            return;
        };
        shown.remove(at).map(|(_, id)| id)
    };
    let (Some(identifier), Some(center)) = (identifier, center()) else {
        return;
    };
    let ids = NSArray::from_retained_slice(&[NSString::from_str(&identifier)]);
    center.removeDeliveredNotificationsWithIdentifiers(&ids);
}
