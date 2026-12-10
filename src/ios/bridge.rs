//! The iPhone's own apps (`manage::backend::ios_bridge`), the Swift side's
//! way in: the app's passes over Calendar, Reminders and Contacts
//! (SystemBridge.swift, `picacho_ios_bridge_call`), and the Contact
//! Provider extension's pages (ContactProvider/, `picacho_ios_contacts_call`)
//! on the store in the App Group container. Both answer JSON before they
//! return; the Swift side calls them off the main thread.
use crate::manage::{self, backend::Backend, backend::ios_bridge};
use std::{
    ffi::c_void,
    sync::{Arc, Mutex},
};

/// The largest request taken: a pass lists every item's identifier and
/// fingerprint, and the fields of those changed (photos among them).
const MOST: usize = 64 * 1024 * 1024;

unsafe extern "C" {
    /// SystemBridge.swift: the bridge's settings or Picacho's items
    /// changed; a pass soon, and Contacts asked to read the extension
    /// again.
    fn picacho_ios_bridge_changed();
}

fn bridge_changed() {
    // Safety: no arguments; Swift moves to its own queue.
    unsafe { picacho_ios_bridge_changed() };
}

/// The app's backend was opened: the bridge is told where the store is,
/// and watches it.
pub(super) fn opened(backend: &Arc<Backend>) {
    ios_bridge::set_store_shared(super::push::store_in_group());
    ios_bridge::set_platform(bridge_changed);
    ios_bridge::watch(backend.clone());
}

/// Reads the request and calls `answer` with what `respond` makes of it.
///
/// # Safety
/// `request` points to `len` readable bytes for the call.
unsafe fn answer_with(
    request: *const u8,
    len: usize,
    answer: extern "C" fn(*mut c_void, *const u8, usize),
    context: *mut c_void,
    respond: impl FnOnce(&str) -> String,
) {
    let reply = if request.is_null() || len == 0 || len > MOST {
        serde_json::json!({ "error": "no request" }).to_string()
    } else {
        // Safety: as the caller promises.
        let bytes = unsafe { std::slice::from_raw_parts(request, len) };
        match std::str::from_utf8(bytes) {
            Ok(text) => respond(text),
            Err(_) => serde_json::json!({ "error": "not UTF-8" }).to_string(),
        }
    };
    answer(context, reply.as_ptr(), reply.len());
}

/// A request of the app's passes (JSON, `ios_bridge_call`); `answer` is
/// called with the reply before this returns.
///
/// # Safety
/// `request` points to `len` readable bytes for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_bridge_call(
    request: *const u8,
    len: usize,
    answer: extern "C" fn(*mut c_void, *const u8, usize),
    context: *mut c_void,
) {
    super::guarded("picacho_ios_bridge_call", (), move || {
        super::init();
        // Safety: as the caller promises.
        unsafe {
            answer_with(request, len, answer, context, |text| {
                match super::backend() {
                    Ok(backend) => backend.ios_bridge_call(text),
                    Err(e) => serde_json::json!({ "error": format!("{e:#}") }).to_string(),
                }
            })
        }
    })
}

/// The extension's backend, kept while iOS keeps it running: Contacts asks
/// for page after page.
static CONTACTS: Mutex<Option<Arc<Backend>>> = Mutex::new(None);

/// A request of the Contact Provider extension (JSON: `provider_page`,
/// `provider_done`, `provider_changes`), on the store in the App Group
/// container; `answer` is called with the reply before this returns.
///
/// # Safety
/// `request` points to `len` readable bytes for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_contacts_call(
    request: *const u8,
    len: usize,
    answer: extern "C" fn(*mut c_void, *const u8, usize),
    context: *mut c_void,
) {
    super::guarded("picacho_ios_contacts_call", (), move || {
        super::init();
        manage::store::set_constrained();
        // Safety: as the caller promises.
        unsafe {
            answer_with(request, len, answer, context, |text| {
                let op = serde_json::from_str::<serde_json::Value>(text)
                    .ok()
                    .and_then(|v| v["op"].as_str().map(str::to_owned))
                    .unwrap_or_default();
                if !op.starts_with("provider_") {
                    return serde_json::json!({ "error": "not the extension's" }).to_string();
                }
                let backend = {
                    let mut kept = CONTACTS.lock().unwrap_or_else(|e| e.into_inner());
                    match &*kept {
                        Some(b) => Ok(b.clone()),
                        None => super::push::group_backend().inspect(|b| *kept = Some(b.clone())),
                    }
                };
                match backend {
                    Ok(backend) => {
                        let reply = backend.ios_bridge_call(text);
                        // Written before iOS may suspend the extension.
                        backend.store.flush();
                        reply
                    }
                    Err(e) => serde_json::json!({ "error": format!("{e:#}") }).to_string(),
                }
            })
        }
    })
}

/// The extension is ending: its backend goes.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_contacts_release() {
    super::guarded("picacho_ios_contacts_release", (), move || {
        CONTACTS.lock().unwrap_or_else(|e| e.into_inner()).take();
    })
}
