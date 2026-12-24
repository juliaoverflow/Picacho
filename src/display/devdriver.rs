//! Development-only driver for visual checks (debug macOS builds).
//!
//! Set `PICACHO_DEV_DIR` to a folder, then append lines to `<dir>/cmd`:
//! `snap <name> <window-number>` saves `<dir>/<name>.png` of this window,
//! `size <w> <h>`, `menu <x> <y> [forward|move|conversation|sender|addto|more]`, `syncing` (toggles the sync spinner), `action <name>`, `select <index>`, `scroll <index>`,
//! `drag <sidebar|reader> <from-x> <to-x>`, `log <name>`, `tutadrive`, `tutakeys`,
//! `rscroll <y|end>`, `sscroll <y|end>` (Settings), `mouse <move|down|up|click|dclick|rclick|drag> <x> <y>` (window coordinates)
//! `eml <path>` (opens a message file at the top of the list), `invite <path>`
//! (a message or calendar file's calendar as the open message's card),
//! `abuse [free|nobody|long|feedback]` (Report Abuse for a made-up message),
//! `issuer` (account setup offered its organization's sign-in) and
//! `travelevent <minutes>` (an event today at 14:00 with that travel time,
//! kept in this profile's calendar). End a line with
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
            let Ok(text) = crate::sys::fs::read_to_string(&path) else {
                continue;
            };
            let _ = crate::sys::fs::remove_file(&path);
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
            let _ = crate::sys::fs::write(dir.join(format!("{name}.log")), format!("{result:?}"));
        }
        Some("log") => {
            let name = words.get(1).copied().unwrap_or("log");
            let offset = this.list_scroll.0.borrow().base_handle.offset();
            let _ = crate::sys::fs::write(
                dir.join(format!("{name}.txt")),
                format!("offset={offset:?} selected={:?}", this.selected),
            );
        }
        // Shows the list's sync spinner, as during a long sync.
        Some("syncing") => this.syncing = !this.syncing,
        // Writes this app's window numbers, for `snap <name> <number>`.
        #[cfg(target_os = "macos")]
        Some("windows") => {
            let _ = crate::sys::fs::write(dir.join("windows.txt"), window_numbers());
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
        // The open message's right-click menu, at x y, or one of its
        // submenus.
        Some("menu") => {
            if let Some(id) = this.selected.clone() {
                let group = match words.get(3).copied() {
                    Some("forward") => Some(MailGroup::Forward),
                    Some("move") => Some(MailGroup::Move),
                    Some("conversation") => Some(MailGroup::Conversation),
                    Some("sender") => Some(MailGroup::Sender),
                    Some("addto") => Some(MailGroup::AddTo),
                    Some("more") => Some(MailGroup::More),
                    Some("starcolor") => Some(MailGroup::StarColor),
                    _ => None,
                };
                let entries = match group {
                    Some(g) => this.mail_group(Some(&id), g),
                    None => this.mail_entries(&id),
                };
                this.open_menu(point(px(number(1)), px(number(2))), entries, cx);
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
                Some("appearance") => Action::SettingsPage(Page::Appearance),
                Some("composing") => Action::SettingsPage(Page::Composing),
                Some("forwarding") => Action::SettingsPage(Page::Forwarding),
                Some("contacts") => Action::SettingsPage(Page::Contacts),
                Some("calendar") => Action::SettingsPage(Page::Calendar),
                Some("encryption") => Action::SettingsPage(Page::Encryption),
                Some("privacy") => Action::SettingsPage(Page::Privacy),
                Some("organizing") => Action::SettingsPage(Page::Organizing),
                Some("sendericons") => {
                    use crate::manage::sender_pictures::Source;
                    Action::SetSenderPictures(
                        Source::Icon,
                        !this.senders.on.contains(&Source::Icon),
                    )
                }
                Some("network") => Action::SettingsPage(Page::Network),
                Some("dnstls") => {
                    Action::Network(network::NetworkAction::DnsOver(crate::sync::dns::Over::Tls))
                }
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
                // On a new theme, or a saved one's id.
                Some("theme-editor") => Action::CustomTheme(match words.get(2) {
                    Some(id) => super::theme_editor::ThemeAction::Edit((*id).to_owned()),
                    None => super::theme_editor::ThemeAction::New,
                }),
                // The theme editor's emoji font, once it's open.
                Some("emoji") => {
                    let role = super::theme_editor::FontRole::Emoji;
                    this.set_theme_font(role, Some(words[2..].join(" ")), w, cx);
                    return;
                }
                Some("light") => Action::SetAppearance(Appearance::Light),
                Some("dark") => Action::SetAppearance(Appearance::Dark),
                Some("accent") => {
                    Action::SetAccent(Accent::from_key(words.get(2).copied().unwrap_or("")))
                }
                Some("summary") => Action::OpenSummary(ALL_MAIL.into()),
                Some("alltab") => Action::Categories(super::categories::CatAction::AllMail),
                Some("catmove") => {
                    use super::categories::Tab;
                    use crate::manage::categories::Category;
                    // A category's key, or `all` for All Mail.
                    let named = |i: usize| match words.get(i).copied() {
                        Some("all") => Some(Tab::All),
                        k => k.and_then(Category::parse).map(Tab::Is),
                    };
                    match (named(2), named(3)) {
                        (Some(c), Some(to)) => {
                            Action::Categories(super::categories::CatAction::MoveTab(c, to))
                        }
                        _ => return,
                    }
                }
                Some("cattab") => {
                    match words
                        .get(2)
                        .and_then(|k| crate::manage::categories::Category::parse(k))
                    {
                        Some(c) => Action::Categories(super::categories::CatAction::ToggleTab(c)),
                        None => return,
                    }
                }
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
                Some(span @ ("day-view" | "week-view")) => {
                    use super::calendar_views::{CalAction, CalendarView};
                    Action::Calendar(CalAction::View(if span == "day-view" {
                        CalendarView::Day
                    } else {
                        CalendarView::Week
                    }))
                }
                Some("newcontact") => Action::NewContact,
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
        // A sign-in waiting for another device, a custom encrypted DNS
        // service, and a feedback report on the open message, in memory
        // only.
        Some("devicecode") => this.stage_device_code(),
        Some("codemail") => this.stage_device_code_mail(),
        // `signedfile`: the open message's first attachment signed; `asked`
        // as after Check Online.
        Some("signedfile") => this.stage_signed_document(words.get(1) == Some(&"asked")),
        Some("dohcustom") => this.stage_doh_custom(),
        // Account setup where the address's domain named its sign-in
        // service.
        Some("issuer") => match words.get(1) {
            Some(email) => this.stage_exchange_issuer(email, w, cx),
            None => this.stage_found_issuer(w, cx),
        },
        // `feedback dkim`: a DKIM failure's report rather than spam's.
        Some("feedback") => this.stage_feedback_report(words.get(1) == Some(&"dkim")),
        // The first account's Settings page with server filters, in memory
        // only; `filters redirect` and `filters snooze`: a new one sending
        // mail on, or snoozing it.
        Some("filters") => this.stage_filters(words.get(1).copied(), w, cx),
        Some("tutakeys") => this.stage_tuta_keys(),
        Some("invite") => {
            let Some(raw) = words.get(1).and_then(|p| crate::sys::fs::read(p).ok()) else {
                return;
            };
            let cal = crate::sync::ical::from_message(&raw).unwrap_or_else(|| {
                let mut cal = crate::sync::ical::parse_file(&raw);
                let lines = crate::sync::ical::unfold(&cal.text);
                crate::sync::ical::imip::read_other_components(&mut cal, &lines);
                cal
            });
            this.stage_invitation(cal);
        }
        Some("travelevent") => {
            let minutes: i64 = words.get(1).and_then(|m| m.parse().ok()).unwrap_or(30);
            let day = chrono::Local::now().date_naive();
            let at = |h: u32| {
                day.and_hms_opt(h, 0, 0)
                    .and_then(|t| t.and_local_timezone(chrono::Local).single())
                    .map_or(0, |t| t.timestamp())
            };
            let mut event = crate::sync::ical::Event {
                uid: "dev-travel".into(),
                summary: "Dentist".into(),
                location: "Storgatan 1".into(),
                start: at(14),
                end: at(15),
                ..Default::default()
            };
            event.set_travel_time(Some(minutes * 60));
            let stored = crate::sync::caldav::Stored {
                event,
                calendar: "local:dev".into(),
                href: "local:dev/dev-travel.ics".into(),
                ..Default::default()
            };
            // A calendar server that isn't there, its one calendar holding it.
            let server = crate::sync::caldav::Server {
                url: "http://127.0.0.1:9".into(),
                user: "dev".into(),
                ..Default::default()
            };
            let calendar = crate::sync::caldav::Calendar {
                href: "local:dev".into(),
                name: "Home".into(),
                writable: true,
                ..Default::default()
            };
            let store = &this.backend.store;
            for (key, json) in [
                ("calendar_server", serde_json::to_string(&server)),
                ("calendars", serde_json::to_string(&[calendar])),
                ("calendar_events", serde_json::to_string(&[stored])),
            ] {
                if let Ok(json) = json {
                    let _ = store.set_preference(key, &json);
                }
            }
        }
        Some("abuse") => {
            let mut a = crate::manage::model::Account::new(Provider::Imap);
            let kind = words.get(1).copied().unwrap_or_default();
            a.email = match kind {
                "free" | "nobody" => "ana@gmail.com",
                _ => "ana@harbor.example",
            }
            .into();
            let mut raw = b"Return-Path: <bounce@mailer.example.net>\r\nReceived: from out.example.net (out.example.net [192.0.2.25]) by mx.harbor.example with ESMTPS; Mon, 21 Dec 2026 09:14:03 +0000\r\nFrom: Prizes <win@prizes.example.org>\r\nTo: ana@harbor.example\r\nSubject: You have won\r\n\r\nClaim it now.\r\n".to_vec();
            if kind == "long" {
                raw.extend([b'x'; 2000]);
            }
            if kind == "feedback" {
                let fields = b"Message-ID: <1@prizes.example.org>\r\nCFBL-Address: complaints@prizes.example.org\r\n";
                raw.splice(0..0, *fields);
            }
            let mut details = crate::sync::mime::details(&raw, false);
            details.signatures = vec![crate::sync::cfbl::DkimSignature {
                domain: "prizes.example.org".into(),
                headers: vec!["From".into(), "CFBL-Address".into()],
                partial: false,
            }];
            if kind != "nobody" {
                details.dkim = Some("pass".into());
                details.signed_by = vec!["prizes.example.org".into(), "example.net".into()];
                details.spf = Some("pass".into());
                details.mailed_by = Some("mailer.example.net".into());
                details.dmarc = Some("pass".into());
            }
            let m = Mail::default();
            let plan =
                crate::manage::backend::abuse_reports::plan(&a, &m, &raw, &details, |_| true);
            let sender = plan
                .recipients
                .iter()
                .position(|r| r.reason == crate::manage::backend::abuse_reports::Reason::Feedback);
            this.show_abuse_plan(m, plan);
            if let Some(i) = sender {
                use super::report_cards::abuse_report::AbuseAction;
                this.handle(Action::AbuseReport(AbuseAction::To(i)), w, cx);
            }
        }
        Some("eml") => {
            let Some(raw) = words.get(1).and_then(|p| crate::sys::fs::read(p).ok()) else {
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
