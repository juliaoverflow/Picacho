//! Formatted text on iOS's pasteboard, for copying from the formatted
//! composer: GPUI writes only a plain string. One item carries the text in
//! the forms other apps read: HTML (`public.html`, Gmail, Outlook and web
//! views), a web archive (`com.apple.webarchive`, as Safari copies, which
//! Notes, Mail and Pages paste with its formatting) and plain text.
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use objc2_foundation::{
    NSArray, NSData, NSDictionary, NSPropertyListFormat, NSPropertyListSerialization, NSString,
    ns_string,
};

/// `Retained<T>` as `Retained<AnyObject>`, for a dictionary's values.
fn object<T: objc2::Message>(value: Retained<T>) -> Retained<AnyObject> {
    // Safety: every Objective-C object is an `AnyObject`; the reference
    // count moves over with it.
    unsafe { Retained::cast_unchecked(value) }
}

/// A web archive of `html`: a binary property list whose main resource is
/// the page, as WebKit writes one.
fn web_archive(html: &Retained<NSData>) -> Option<Retained<NSData>> {
    let resource = NSDictionary::<NSString, AnyObject>::from_retained_objects(
        &[
            ns_string!("WebResourceData"),
            ns_string!("WebResourceFrameName"),
            ns_string!("WebResourceMIMEType"),
            ns_string!("WebResourceTextEncodingName"),
            ns_string!("WebResourceURL"),
        ],
        &[
            object(html.clone()),
            object(NSString::from_str("")),
            object(NSString::from_str("text/html")),
            object(NSString::from_str("UTF-8")),
            object(NSString::from_str("about:blank")),
        ],
    );
    let archive = NSDictionary::<NSString, AnyObject>::from_retained_objects(
        &[ns_string!("WebMainResource")],
        &[object(resource)],
    );
    // Safety: the property list is dictionaries of strings and data, which
    // the binary format holds.
    unsafe {
        NSPropertyListSerialization::dataWithPropertyList_format_options_error(
            &archive,
            NSPropertyListFormat::BinaryFormat_v1_0,
            0,
        )
    }
    .ok()
}

/// Puts `html`, and `text` for apps that take only text, on the general
/// pasteboard as one item (replacing what was there). False where it
/// couldn't: off the main thread, to which UIKit's pasteboard belongs, or
/// without a pasteboard.
pub(super) fn write_html(html: &str, text: &str) -> bool {
    if objc2::MainThreadMarker::new().is_none() {
        return false;
    }
    objc2::rc::autoreleasepool(|_| {
        let html = NSData::with_bytes(html.as_bytes());
        let mut kinds = vec![
            ns_string!("public.html"),
            ns_string!("public.utf8-plain-text"),
        ];
        let mut values = vec![object(html.clone()), object(NSString::from_str(text))];
        if let Some(archive) = web_archive(&html) {
            kinds.push(ns_string!("com.apple.webarchive"));
            values.push(object(archive));
        }
        let item = NSDictionary::<NSString, AnyObject>::from_retained_objects(&kinds, &values);
        let items = NSArray::from_retained_slice(&[item]);
        // Safety: UIKit messages with their documented argument and return
        // types (`setItems:` takes an array of dictionaries from type
        // identifiers to values); objects are owned by `Retained`s or the
        // autorelease pool above.
        unsafe {
            let board: *mut AnyObject = msg_send![class!(UIPasteboard), generalPasteboard];
            if board.is_null() {
                return false;
            }
            let _: () = msg_send![board, setItems: &*items];
        }
        true
    })
}
