//! Development-only driver for visual checks (debug macOS builds).
//!
//! Set `PICACHO_DEV_DIR` to a folder, then append lines to `<dir>/cmd`:
//! `snap <name> <window-number>` saves `<dir>/<name>.png` of this window,
//! `size <w> <h>`, `syncing` (toggles the sync spinner), `action <name>`, `select <index>`, `scroll <index>`,
//! `drag <sidebar|reader> <from-x> <to-x>`, `log <name>`, `tutadrive`,
//! `rscroll <y|end>`, `sscroll <y|end>` (Settings), `mouse <move|down|up|click|dclick|rclick|drag> <x> <y>` (window coordinates)
//! and `eml <path>` (opens a message file at the top of the list). End a line with
//! ` &` to run the next one without waiting. Capturing its own window needs no
//! screen-recording permission. Release builds do not include this module.
use super::*;

pub(super) fn start(window: &mut Window, cx: &mut Context<MailApp>) {
    let Some(dir) = std::env::var_os("PICACHO_DEV_DIR").map(std::path::PathBuf::from) else {
        return;
    };
    cx.spawn_in(window, async move |this, cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(150))
                .await;
            let path = dir.join("cmd");
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let _ = std::fs::remove_file(&path);
            for line in text.lines() {
                let words: Vec<&str> = line.split_whitespace().filter(|w| *w != "&").collect();
                let dir = dir.clone();
                #[cfg(target_os = "macos")]
                let result = if words.first() == Some(&"mouse") {
                    // AppKit delivers the event synchronously; GPUI ignores
                    // input that arrives while the app is being updated.
                    this.update_in(cx, |_, w, _| f32::from(w.viewport_size().height))
                        .map(|height| mouse(&words, height))
                } else {
                    this.update_in(cx, |this, w, cx| run(this, &words, &dir, w, cx))
                };
                #[cfg(not(target_os = "macos"))]
                let result = this.update_in(cx, |this, w, cx| run(this, &words, &dir, w, cx));
                if result.is_err() {
                    return;
                }
                // A trailing `&` runs the next line right away (mid-animation).
                if !line.trim_end().ends_with('&') {
                    cx.background_executor()
                        .timer(Duration::from_millis(400))
                        .await;
                } else {
                    cx.background_executor()
                        .timer(Duration::from_millis(90))
                        .await;
                }
            }
        }
    })
    .detach();
}

fn run(
    this: &mut MailApp,
    words: &[&str],
    dir: &std::path::Path,
    w: &mut Window,
    cx: &mut Context<MailApp>,
) {
    let number = |i: usize| {
        words
            .get(i)
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(0.)
    };
    match words.first().copied() {
        #[cfg(target_os = "macos")]
        Some("snap") => {
            let name = words.get(1).copied().unwrap_or("snap");
            let id = match number(2) as u32 {
                0 => key_window(),
                id => id,
            };
            let result = capture(id, &dir.join(format!("{name}.png")));
            let _ = std::fs::write(dir.join(format!("{name}.log")), format!("{result:?}"));
        }
        Some("log") => {
            let name = words.get(1).copied().unwrap_or("log");
            let offset = this.list_scroll.0.borrow().base_handle.offset();
            let _ = std::fs::write(
                dir.join(format!("{name}.txt")),
                format!("offset={offset:?} selected={:?}", this.selected),
            );
        }
        // Shows the list's sync spinner, as during a long sync.
        Some("syncing") => this.syncing = !this.syncing,
        // Writes this app's window numbers, for `snap <name> <number>`.
        #[cfg(target_os = "macos")]
        Some("windows") => {
            let _ = std::fs::write(dir.join("windows.txt"), window_numbers());
        }
        // Opens an empty composer in a window of its own.
        Some("composewindow") => {
            let draft = Draft {
                id: uuid::Uuid::new_v4().to_string(),
                account: this.account.clone().unwrap_or_else(|| "demo".into()),
                formatted: true,
                subject: "Lunch on Friday?".into(),
                ..Draft::default()
            };
            this.open_composer(draft, Placement::Window, None, w, cx);
        }
        Some("size") => w.resize(size(px(number(1)), px(number(2)))),
        Some("select") => {
            if let Some(i) = this.visible.get(number(1) as usize) {
                let id = this.messages.id(*i).to_owned();
                this.handle(Action::Select(id), w, cx);
            }
        }
        Some("scroll") => this
            .list_scroll
            .scroll_to_item(number(1) as usize, ScrollStrategy::Top),
        Some("rscroll") => {
            // Scrolls the reader; `end` goes to the bottom.
            if words.get(1) == Some(&"end") {
                this.reader_scroll.scroll_to_bottom();
            } else {
                this.reader_scroll.set_offset(point(px(0.), px(-number(1))));
            }
        }
        Some("sscroll") => {
            // Scrolls the Settings page; `end` goes to the bottom.
            if words.get(1) == Some(&"end") {
                this.settings_scroll.scroll_to_bottom();
            } else {
                this.settings_scroll
                    .set_offset(point(px(0.), px(-number(1))));
            }
        }
        Some("drag") => {
            let pane = if words.get(1) == Some(&"reader") {
                Pane::Reader
            } else {
                Pane::Sidebar
            };
            this.begin_resize(pane, number(2), cx);
            this.resize_to(number(3), cx);
            this.end_resize(cx);
        }
        Some("action") => {
            let action = match words.get(1).copied() {
                Some("sidebar") => Action::ToggleSidebar,
                Some("reader") => Action::ToggleReader,
                Some("settings") => Action::Settings,
                Some("account") => match this.accounts.first() {
                    Some(a) => Action::AccountSettings(a.id.clone()),
                    None => return,
                },
                Some("close") => Action::Close,
                Some("compose") => Action::Compose,
                Some("window") => match this.selected.clone() {
                    Some(id) => Action::OpenWindow(id),
                    None => return,
                },
                Some("reply") => Action::Reply(false),
                Some("replyall") => Action::Reply(true),
                Some("forward") => Action::Forward,
                Some("editasnew") => match this.selected.clone() {
                    Some(id) => Action::ReplyTo(id, super::compose::EDIT_AS_NEW),
                    None => return,
                },
                Some("composing") => Action::SettingsPage(Page::Composing),
                Some("forwarding") => Action::SettingsPage(Page::Forwarding),
                Some("contacts") => Action::SettingsPage(Page::Contacts),
                Some("calendar") => Action::SettingsPage(Page::Calendar),
                Some("encryption") => Action::SettingsPage(Page::Encryption),
                Some("privacy") => Action::SettingsPage(Page::Privacy),
                Some("sendericons") => {
                    use crate::manage::sender_pictures::Source;
                    Action::SetSenderPictures(
                        Source::Icon,
                        !this.senders.on.contains(&Source::Icon),
                    )
                }
                Some("network") => Action::SettingsPage(Page::Network),
                Some("translation") => Action::SettingsPage(Page::Translation),
                Some("developer") => Action::SettingsPage(Page::Developer),
                Some("fwdopen") => match this.forwarding.first() {
                    Some(f) => Action::ToggleForwarding(f.id.clone()),
                    None => return,
                },
                Some("fwdadd") => Action::AddForwarding,
                Some("maxsettings") => Action::PlaceSettings(SettingsPlace::Maximized),
                Some("popsettings") => Action::PlaceSettings(SettingsPlace::Window),
                Some("docksettings") => Action::PlaceSettings(SettingsPlace::Dialog),
                Some("connect") => Action::Connect,
                Some("gmail") => Action::ChooseService(Service::Gmail),
                Some("outlook") => Action::ChooseService(Service::Outlook),
                Some("allmail") => Action::OpenMailbox(ALL_MAIL.into(), Folder::Inbox.into()),
                Some("inbox") => match this.accounts.first() {
                    Some(a) => Action::OpenMailbox(a.id.clone(), Folder::Inbox.into()),
                    None => return,
                },
                Some("subs") => match this.accounts.first() {
                    Some(a) => Action::OpenSubscriptions(a.id.clone()),
                    None => return,
                },
                Some("unsub") => match this.subs_shown().first().and_then(|&i| this.subs.get(i)) {
                    Some(sub) => Action::Unsubscribe(sub.clone()),
                    None => return,
                },
                Some("theme") => Action::Theme,
                Some("theme-editor") => Action::CustomTheme(super::theme_editor::ThemeAction::New),
                Some("light") => Action::SetAppearance(Appearance::Light),
                Some("dark") => Action::SetAppearance(Appearance::Dark),
                Some("accent") => {
                    Action::SetAccent(Accent::from_key(words.get(2).copied().unwrap_or("")))
                }
                Some("summary") => Action::OpenSummary(ALL_MAIL.into()),
                Some("alltab") => Action::Categories(super::categories::CatAction::AllMail),
                Some(
                    view @ ("calendar-view" | "tasks" | "notes" | "contacts-view" | "attachments"),
                ) => {
                    use super::calendar_views::{AppView, CalAction};
                    Action::Calendar(CalAction::Open(match view {
                        "calendar-view" => AppView::Calendar,
                        "tasks" => AppView::Tasks,
                        "notes" => AppView::Notes,
                        "contacts-view" => AppView::Contacts,
                        _ => AppView::Attachments,
                    }))
                }
                Some("about") => Action::About,
                Some("finish") => Action::Finish,
                Some("aboutpage") => Action::SettingsPage(Page::About),
                Some("details") => Action::ToggleDetails,
                Some("original") => Action::ShowOriginal,
                Some("remote") => Action::ToggleRemote,
                Some("emailtheme") => Action::ToggleEmailTheme,
                Some("plain") => Action::ShowHtml(false),
                Some("formatted") => Action::ShowHtml(true),
                #[cfg(feature = "sample-data")]
                Some("sample") => Action::Sample,
                _ => return,
            };
            this.handle(action, w, cx);
        }
        // Tuta Drive set up for the first account with two links sent, in
        // memory only, to look at Settings → Composing without Tuta.
        Some("tutadrive") => this.stage_tuta_drive(),
        Some("eml") => {
            let Some(raw) = words.get(1).and_then(|p| std::fs::read(p).ok()) else {
                return;
            };
            let mut account = crate::manage::model::Account::new(Provider::Imap);
            account.id = "demo".into();
            let id = format!("eml-{}", this.messages.len());
            if let Ok(mut mail) =
                crate::sync::mime::parse_message(&raw, &account, &id, Folder::Inbox, "INBOX", 0)
            {
                mail.date = chrono::Utc::now().timestamp();
                let mut details = crate::sync::mime::details(&raw, false);
                crate::sync::auth::check(&raw, &mut details);
                this.details = Some(MessageInfo {
                    id: id.clone(),
                    result: Some(Ok(Rc::new(Original::new(details, &raw)))),
                });
                this.messages.push(mail.clone().into());
                this.messages.sort_newest();
                this.demo.insert(0, mail.into());
                this.filter(cx);
            }
        }
        _ => {}
    }
    cx.notify();
}

#[cfg(target_os = "macos")]
fn capture(window: u32, path: &std::path::Path) -> anyhow::Result<()> {
    use objc2_core_foundation::{CGPoint, CGRect, CGSize};
    use objc2_core_graphics::{CGDataProvider, CGImage, CGWindowImageOption, CGWindowListOption};
    // CGRectNull: the window's own bounds.
    let null = CGRect::new(
        CGPoint::new(f64::INFINITY, f64::INFINITY),
        CGSize::new(0., 0.),
    );
    // Deprecated for ScreenCaptureKit, which is async and asks for
    // screen-recording permission; this captures only the app's own window.
    #[allow(deprecated)]
    let image = objc2_core_graphics::CGWindowListCreateImage(
        null,
        CGWindowListOption::OptionIncludingWindow,
        window,
        CGWindowImageOption::BoundsIgnoreFraming,
    )
    .ok_or_else(|| anyhow::anyhow!("no image"))?;
    let image = Some(&*image);
    let (width, height, row) = (
        CGImage::width(image),
        CGImage::height(image),
        CGImage::bytes_per_row(image),
    );
    let data = CGDataProvider::data(CGImage::data_provider(image).as_deref())
        .ok_or_else(|| anyhow::anyhow!("no image data"))?;
    let bytes = data.to_vec();
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let p = &bytes[y * row + x * 4..y * row + x * 4 + 4];
            // BGRA, premultiplied.
            rgba.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    image::RgbaImage::from_raw(width as u32, height as u32, rgba)
        .ok_or_else(|| anyhow::anyhow!("bad image"))?
        .save(path)?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn mouse(words: &[&str], height: f32) {
    use objc2_app_kit::NSEventType as E;
    let number = |i: usize| {
        words
            .get(i)
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.)
    };
    let (x, y) = (number(2), height as f64 - number(3));
    let kinds: &[(E, isize)] = match words.get(1).copied() {
        Some("down") => &[(E::LeftMouseDown, 1)],
        Some("up") => &[(E::LeftMouseUp, 1)],
        Some("click") => &[(E::LeftMouseDown, 1), (E::LeftMouseUp, 1)],
        Some("dclick") => &[
            (E::LeftMouseDown, 1),
            (E::LeftMouseUp, 1),
            (E::LeftMouseDown, 2),
            (E::LeftMouseUp, 2),
        ],
        Some("rclick") => &[(E::RightMouseDown, 1), (E::RightMouseUp, 1)],
        // Moves with the left button held, as while dragging.
        Some("drag") => {
            send_mouse(E::LeftMouseDragged, 1, x, y);
            return;
        }
        _ => &[],
    };
    // Move first so hover state is current, like a real pointer.
    send_mouse(E::MouseMoved, 0, x, y);
    for (kind, count) in kinds {
        send_mouse(*kind, *count, x, y);
    }
}

#[cfg(target_os = "macos")]
fn app() -> Option<objc2::rc::Retained<objc2_app_kit::NSApplication>> {
    objc2::MainThreadMarker::new().map(objc2_app_kit::NSApplication::sharedApplication)
}

#[cfg(target_os = "macos")]
/// Every window of this app, frontmost first, one number per line.
fn window_numbers() -> String {
    let mut out = String::new();
    if let Some(app) = app() {
        let windows = app.orderedWindows();
        for i in 0..windows.count() {
            out.push_str(&format!("{}\n", windows.objectAtIndex(i).windowNumber()));
        }
    }
    out
}

#[cfg(target_os = "macos")]
/// The frontmost window of this app.
fn key_window() -> u32 {
    app()
        .and_then(|app| app.orderedWindows().firstObject())
        .map_or(0, |window| window.windowNumber() as u32)
}

#[cfg(target_os = "macos")]
/// Delivers a mouse event to this app's window through AppKit, so it takes
/// the same path as a real pointer. `y` counts up from the window's bottom.
fn send_mouse(kind: objc2_app_kit::NSEventType, clicks: isize, x: f64, y: f64) {
    use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
    use objc2_core_graphics::{CGEvent, CGEventField};
    let Some(app) = app() else {
        return;
    };
    let number = key_window() as isize;
    let Some(event) = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        kind,
        objc2_core_foundation::CGPoint::new(x, y),
        NSEventModifierFlags::empty(),
        0.,
        number,
        None,
        0,
        clicks,
        if kind == NSEventType::MouseMoved { 0. } else { 1. },
    ) else {
        return;
    };
    // AppKit leaves the button number unset on synthesized secondary
    // clicks; GPUI reads it, so set it on the underlying CGEvent.
    let event = if kind == NSEventType::RightMouseDown || kind == NSEventType::RightMouseUp {
        event
            .CGEvent()
            .and_then(|cg| {
                CGEvent::set_integer_value_field(
                    Some(&*cg),
                    CGEventField::MouseEventButtonNumber,
                    1,
                );
                NSEvent::eventWithCGEvent(&cg)
            })
            .unwrap_or(event)
    } else {
        event
    };
    if let Some(window) = app.windowWithWindowNumber(number) {
        // The window's own dispatch skips AppKit's inactive-app filtering.
        window.sendEvent(&event);
    }
}
