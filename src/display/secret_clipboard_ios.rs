//! A secret on iOS's pasteboard: on this device only (not on Universal
//! Clipboard) and removed by iOS when it expires.
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use objc2_foundation::{NSArray, NSDate, NSDictionary, NSNumber, NSString, ns_string};
use std::time::Duration;

#[link(name = "UIKit", kind = "framework")]
unsafe extern "C" {
    static UIPasteboardOptionLocalOnly: &'static NSString;
    static UIPasteboardOptionExpirationDate: &'static NSString;
}

/// Puts `text` on the general pasteboard as plain text, local to this
/// device, for `lifetime`. False where it couldn't (off the main thread, to
/// which UIKit's pasteboard belongs, or without a pasteboard).
pub(super) fn write(text: &str, lifetime: Duration) -> bool {
    if objc2::MainThreadMarker::new().is_none() {
        return false;
    }
    objc2::rc::autoreleasepool(|_| {
        // Safety: UIKit messages with their documented argument and return
        // types (`setItems:options:` takes an array of dictionaries from type
        // identifiers to values, and a dictionary of options); objects are
        // owned by `Retained`s or the autorelease pool above. The option keys
        // are UIKit's constants, static NSStrings.
        unsafe {
            let board: *mut AnyObject = msg_send![class!(UIPasteboard), generalPasteboard];
            if board.is_null() {
                return false;
            }
            let string: Retained<AnyObject> =
                Retained::into_super(Retained::into_super(NSString::from_str(text)));
            let item = NSDictionary::<NSString, AnyObject>::from_retained_objects(
                &[ns_string!("public.utf8-plain-text")],
                &[string],
            );
            let items = NSArray::from_retained_slice(&[item]);
            let local: Retained<AnyObject> = Retained::into_super(Retained::into_super(
                Retained::into_super(NSNumber::numberWithBool(true)),
            ));
            let expires: Retained<AnyObject> = Retained::into_super(Retained::into_super(
                NSDate::dateWithTimeIntervalSinceNow(lifetime.as_secs_f64()),
            ));
            let options = NSDictionary::<NSString, AnyObject>::from_retained_objects(
                &[
                    UIPasteboardOptionLocalOnly,
                    UIPasteboardOptionExpirationDate,
                ],
                &[local, expires],
            );
            let _: () = msg_send![board, setItems: &*items, options: &*options];
            true
        }
    })
}
