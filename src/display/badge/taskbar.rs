//! Windows: the unread count as an overlay on Picacho's taskbar buttons
//! (`ITaskbarList3::SetOverlayIcon`), the small picture at the corner of
//! an app's taskbar icon. Windows' own badges (`BadgeUpdateManager`) are
//! only for packaged apps; Picacho is installed from an MSI.
//!
//! Each window is followed from when it opens (`track`, which subclasses
//! it): the overlay is set again whenever the taskbar makes its button
//! (`TaskbarButtonCreated`: the button may come after the window, and
//! comes again when Explorer restarts), and the window is forgotten as it
//! goes (`WM_NCDESTROY`). All of it runs on the main thread, which made the
//! windows and has COM ready (GPUI initializes OLE there).
use super::glyphs;
use std::cell::RefCell;
use std::sync::OnceLock;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, HBITMAP, HGDIOBJ,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{
    DefSubclassProc, ITaskbarList3, RemoveWindowSubclass, SetWindowSubclass, TaskbarList,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, HICON, ICONINFO, IsWindow, RegisterWindowMessageW,
    SM_CXSMICON, WM_NCDESTROY,
};
use windows::core::{BOOL, HSTRING, PCWSTR, w};

/// Picacho's subclass among any others on the window.
const SUBCLASS_ID: usize = 0x5049_4342;
/// At most this many windows are followed; more are left without an overlay
/// (Picacho opens a handful).
const MOST_WINDOWS: usize = 256;

thread_local! {
    /// The taskbar's interface, once made (main thread).
    static TASKBAR: RefCell<Option<ITaskbarList3>> = const { RefCell::new(None) };
    /// The windows followed, by handle.
    static WINDOWS: RefCell<Vec<isize>> = const { RefCell::new(Vec::new()) };
    /// The overlay last drawn: its label, size and icon pixels.
    static DRAWN: RefCell<Option<(String, u32, Vec<u8>)>> = const { RefCell::new(None) };
}

/// The message the taskbar sends each window once it has a button for it.
fn taskbar_created() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    // SAFETY: a constant, NUL-terminated name.
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) })
}

/// Follows window `hwnd` (main thread) and shows the count on its button.
pub(super) fn track(hwnd: isize) {
    let window = HWND(hwnd as *mut _);
    // SAFETY: only asks whether the handle names a window.
    if hwnd == 0 || !unsafe { IsWindow(Some(window)) }.as_bool() {
        return;
    }
    let added = WINDOWS.with_borrow_mut(|windows| {
        if windows.contains(&hwnd) || windows.len() >= MOST_WINDOWS {
            return false;
        }
        windows.push(hwnd);
        true
    });
    if !added {
        return;
    }
    taskbar_created();
    // SAFETY: the window belongs to this (its creating) thread; the
    // subclass is removed as it is destroyed (`subclass`).
    let subclassed = unsafe { SetWindowSubclass(window, Some(subclass), SUBCLASS_ID, 0) };
    if !subclassed.as_bool() {
        WINDOWS.with_borrow_mut(|windows| windows.retain(|w| *w != hwnd));
        return;
    }
    show_on(hwnd, super::shown());
}

/// Shows `count` on every followed window's button (main thread).
pub(super) fn show(count: usize) {
    // Copied: setting an overlay is a call to Explorer, during which this
    // thread may handle messages (and come back here).
    let windows = WINDOWS.with_borrow(Clone::clone);
    for hwnd in windows {
        show_on(hwnd, count);
    }
}

unsafe extern "system" fn subclass(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    _data: usize,
) -> LRESULT {
    if message == taskbar_created() {
        show_on(hwnd.0 as isize, super::shown());
    } else if message == WM_NCDESTROY {
        let handle = hwnd.0 as isize;
        WINDOWS.with_borrow_mut(|windows| windows.retain(|w| *w != handle));
        // SAFETY: removing this subclass from its own window, as it goes.
        unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(subclass), id);
        }
    }
    // SAFETY: passes the message on, as every subclass must.
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

/// The taskbar's interface, made the first time (and again after a failure:
/// Explorer may not have been running).
fn taskbar() -> Option<ITaskbarList3> {
    if let Some(list) = TASKBAR.with_borrow(Clone::clone) {
        return Some(list);
    }
    // SAFETY: COM calls on this thread; the interface is kept for it.
    let list = unsafe {
        let made = CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER);
        let list = match made {
            Ok(list) => list,
            Err(_) => {
                // GPUI initializes OLE on the main thread; should it not
                // have, this thread joins a single-threaded apartment for
                // the rest of its life.
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER)
                    .ok()?
            }
        };
        list.HrInit().ok()?;
        list
    };
    TASKBAR.set(Some(list.clone()));
    Some(list)
}

/// Sets (or, for none, removes) the overlay on `hwnd`'s button.
fn show_on(hwnd: isize, count: usize) {
    let Some(taskbar) = taskbar() else { return };
    let window = HWND(hwnd as *mut _);
    let Some(label) = glyphs::label(count) else {
        // SAFETY: a window of this thread; no icon removes the overlay.
        let _ = unsafe { taskbar.SetOverlayIcon(window, HICON::default(), PCWSTR::null()) };
        return;
    };
    let size = icon_size(window);
    let rgba = DRAWN.with_borrow_mut(|drawn| match drawn {
        Some((l, s, pixels)) if *l == label && *s == size => pixels.clone(),
        _ => {
            let pixels = glyphs::overlay(&label, size);
            *drawn = Some((label.clone(), size, pixels.clone()));
            pixels
        }
    });
    let Some(icon) = icon_from_rgba(&rgba, size) else {
        return;
    };
    // What screen readers say of the button.
    let description = HSTRING::from(t!("badge-unread", count = count));
    // SAFETY: the icon is valid until destroyed below; the taskbar keeps a
    // copy of its own.
    unsafe {
        let _ = taskbar.SetOverlayIcon(window, icon, &description);
        let _ = DestroyIcon(icon);
    }
}

/// The size of a small icon at the window's DPI: the overlay's.
fn icon_size(window: HWND) -> u32 {
    // SAFETY: plain queries about a window of this thread.
    let dpi = match unsafe { GetDpiForWindow(window) } {
        0 => 96,
        dpi => dpi,
    };
    // SAFETY: as above.
    let size = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, dpi) };
    let size = if size > 0 { size as u32 } else { 16 * dpi / 96 };
    size.clamp(16, glyphs::MAX_SIZE)
}

/// A 32-bit icon with alpha from `rgba` (`size` pixels square, straight
/// alpha, top row first).
fn icon_from_rgba(rgba: &[u8], size: u32) -> Option<HICON> {
    let pixels = (size as usize).checked_mul(size as usize)?;
    if rgba.len() != pixels.checked_mul(4)? {
        return None;
    }
    let side = i32::try_from(size).ok()?;
    let header = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: side,
        // Negative: rows from the top.
        biHeight: -side,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let info = BITMAPINFO {
        bmiHeader: header,
        ..Default::default()
    };
    let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
    // SAFETY: `info` describes a top-down 32-bit bitmap; `bits` receives
    // its pixels, `size * size * 4` bytes, written below before use.
    let color: HBITMAP =
        unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) }.ok()?;
    if bits.is_null() {
        // SAFETY: the bitmap just made.
        unsafe {
            let _ = DeleteObject(HGDIOBJ(color.0));
        }
        return None;
    }
    // SAFETY: the section holds exactly `pixels * 4` bytes, owned by
    // `color`, which lives until the end of this function.
    let out = unsafe { std::slice::from_raw_parts_mut(bits.cast::<u8>(), pixels * 4) };
    for (to, from) in out
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(rgba.as_chunks::<4>().0)
    {
        // BGRA.
        *to = [from[2], from[1], from[0], from[3]];
    }
    // The mask goes unused where the colors have alpha, but an icon needs
    // one: all clear. Monochrome rows are padded to 16 bits.
    let stride = (size as usize).div_ceil(16) * 2;
    let mask_bits = vec![0u8; stride * size as usize];
    // SAFETY: `mask_bits` holds a whole monochrome bitmap of this size.
    let mask = unsafe { CreateBitmap(side, side, 1, 1, Some(mask_bits.as_ptr().cast())) };
    let info = ICONINFO {
        fIcon: BOOL::from(true),
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: color,
    };
    // SAFETY: both bitmaps are valid; the icon copies them, so they are
    // deleted after.
    let icon = unsafe { CreateIconIndirect(&info) };
    unsafe {
        let _ = DeleteObject(HGDIOBJ(color.0));
        let _ = DeleteObject(HGDIOBJ(mask.0));
    }
    icon.ok()
}
