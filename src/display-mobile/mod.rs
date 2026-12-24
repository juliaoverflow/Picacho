//! Picacho on phones and tablets: the same mail, accounts and settings as
//! the desktop window, presented for touch.
//!
//! This is a presentation, not a second app. It is a child of `display::ui`
//! (declared there with `#[path]`), so it renders the one `MailApp` state,
//! dispatches the same `Action`s and reuses the desktop's views where their
//! content fits a phone: the message body, Settings pages, the setup
//! flow, the composer, subscriptions and dialogs. What changes is the frame
//! around them:
//!
//! - Navigation is a stack (mailboxes → messages → message) with a back
//!   button, the iOS edge swipe and Android's Back, instead of panes. Wide
//!   screens (tablets, large phones in landscape) show the list and the
//!   message side by side.
//! - Frequent actions sit in bars at the bottom, within reach of a thumb;
//!   menus open as sheets from the bottom edge.
//! - Every control is at least `TOUCH` points square.
//! - Content stays inside the safe area and above the software keyboard,
//!   which opens with the layout each field wants (see `platform`).
//! - Rows swipe to archive or mark read, and a long press opens a row's
//!   actions (iOS) or starts selecting (Android).
//!
//! The presentation is on for iOS and Android builds. On a desktop,
//! `PICACHO_MOBILE=1` previews it in a phone-sized window.
use super::*;

mod chrome;
mod compose;
mod files;
mod items;
mod list;
mod mailboxes;
mod platform;
mod reader;
mod reorder;
mod settings;
mod sheets;
#[cfg(test)]
mod tests;

pub(super) use platform::Keys;

/// The smallest a touch target may be: Apple's 44 points, Material's 48dp.
pub(super) const TOUCH: f32 = if cfg!(target_os = "android") {
    48.
} else {
    44.
};
/// Content's distance from the screen's sides.
pub(super) const GUTTER: f32 = 16.;
/// A navigation bar's height, below the status bar.
const NAV_BAR: f32 = 52.;
/// A bottom toolbar's height, above the home indicator or navigation bar.
const TOOLBAR: f32 = 56.;
/// Screens at least this wide (and tall) show the list and the open
/// message side by side, as a tablet in landscape. The desktop window's
/// breakpoint (`panes`): narrower, the message beside the list would be
/// narrower than the desktop lets a reader be (`panes::READER_MIN`).
const SPLIT_WIDTH: f32 = 900.;
const SPLIT_HEIGHT: f32 = 480.;
/// The message list's width beside the reader.
pub(super) const SPLIT_LIST: f32 = 360.;
/// A screen whose shorter side is at least this is a tablet's (Android's
/// `sw600dp`; the smallest iPad, the mini, is 744 points across). A
/// tablet's full-screen views, Attachments and Local Folders, lay their
/// panes side by side where its window has room, and a tablet with a
/// hardware keyboard offers Keyboard Shortcuts.
pub(super) const TABLET_SIDE: f32 = 600.;
/// How long screens take to slide in.
const PUSH: Duration = Duration::from_millis(260);
/// On a tablet whose window is at least this wide, an event, task or
/// contact editor opens beside Calendar, Tasks, Contacts or Notes, the view
/// keeping the rest; narrower, it covers the screen as on a phone.
const EDITOR_BESIDE: f32 = 960.;
/// The editor's width beside a view.
const EDITOR_PANE: f32 = 400.;

/// Whether this build shows the phone presentation on a desktop: as
/// Settings → Developer chose, else as `PICACHO_MOBILE` says.
pub(super) fn desktop_preview() -> bool {
    !cfg!(any(target_os = "android", target_os = "ios")) && crate::manage::developer::preview_on()
}

/// The touch presentation's own state. Everything about mail, accounts and
/// settings stays in `MailApp`, shared with the desktop.
pub(super) struct Mobile {
    /// The phone presentation is shown.
    pub(super) on: bool,
    /// The mailboxes screen is shown in place of the message list: the
    /// bottom of the navigation stack.
    pub(super) mailboxes: bool,
    /// On a phone, Settings shows a page (true) or its list of pages.
    pub(super) settings_page: bool,
    /// Settings has been on screen since it opened: whether it opened at a
    /// page (an account's, from its menu) was worked out.
    pub(super) settings_seen: bool,
    /// The Settings page last drawn: a page chosen any other way (a menu,
    /// a shortcut) opens over the list too.
    pub(super) settings_last: Option<Page>,
    /// The list and the open message are side by side (a wide screen).
    pub(super) split: bool,
    /// The screen is a tablet's (`TABLET_SIDE`), whatever the size of the
    /// window on it.
    pub(super) tablet: bool,
    /// The window size `tablet` was worked out at: the screens are asked
    /// again only when it changes (turned, moved, resized).
    pub(super) tablet_at: Option<Size<Pixels>>,
    /// On a tablet, the width full-screen views have for panes side by
    /// side: the window's, within the safe area. 0 on a phone, where they
    /// show one pane at a time.
    pub(super) pane_room: f32,
    /// A key only a hardware keyboard sends was pressed (`hardware_keyboard::
    /// from_hardware`): one is connected, until the system says otherwise.
    pub(super) keys_seen: bool,
    /// A row being swiped: (message, horizontal offset).
    pub(super) swipe: Option<(String, f32)>,
    /// A pan that started on this row and hasn't moved yet: whether it
    /// swipes the row is decided by its first movement.
    pub(super) pan: Option<String>,
    /// When the last swipe ended; its fling must not start another.
    pub(super) swipe_ended: Option<web_time::Instant>,
    /// How far the row being swiped must go for letting go to act (see
    /// `list::swipe_reach`).
    pub(super) swipe_reach: f32,
    /// How far a pull-to-refresh has been dragged down at the list's top.
    pub(super) pull: f32,
    /// The current touch began with the list at its top, so pulling past
    /// it may refresh. A fling that scrolls up to the top doesn't count.
    pub(super) pull_armed: bool,
    /// A pull let go of past the point: since when its box has said
    /// Refreshing. It hides once mail is no longer being checked.
    pub(super) refreshing: Option<web_time::Instant>,
    /// The pull box going back up out of sight: where it starts, and its
    /// animation's key.
    pub(super) pull_hide: Option<(f32, u64)>,
    /// The pull box settling from where it was let go of into its
    /// Refreshing place: where it starts, and its animation's key.
    pub(super) pull_settle: Option<(f32, u64)>,
    /// Bumped for each time the pull box settles or hides.
    pub(super) pull_anim: u64,
    /// The mailboxes screen is sorting accounts: each is a row with a handle.
    pub(super) reordering: bool,
    /// The account being dragged by its handle, and how far its row has
    /// been dragged from its place.
    pub(super) reorder_drag: Option<(String, f32)>,
    /// Where the person is: the screen, dialog, composer and setup step.
    /// When it changes, a field left focused behind lets go of the keyboard.
    pub(super) place: Option<Place>,
    /// The text field the keyboard was last opened for.
    pub(super) keyboard_for: Option<FocusHandle>,
    /// Status bar contents last set dark (false) or light (true).
    pub(super) chrome_dark: Option<bool>,
    /// Bumped when a screen changes; keys its entrance.
    pub(super) push_anim: u64,
    /// How the screen that just came in enters, and when it started.
    pub(super) slide: Slide,
    /// The screen last drawn.
    pub(super) drawn: Option<Screen>,
    /// The `push_anim` the last change of screen was worked out for.
    pub(super) seen_anim: u64,
    /// On a wide screen, a change between the mailboxes, the list and the
    /// message moves only the column that changed: which one (none when
    /// neither did), for this `push_anim`. The screen stays in place.
    pub(super) pane_slide: Option<(Option<SplitPane>, u64)>,
    /// A pan from the leading edge on a wide screen, where the screen
    /// doesn't follow the finger: how far it has gone.
    pub(super) split_edge: Option<f32>,
    pub(super) slide_at: Option<web_time::Instant>,
    /// A pan that started at the leading edge and hasn't moved yet.
    pub(super) edge_pending: bool,
    /// How far the screen has been dragged from the leading edge to go back.
    pub(super) back_drag: Option<f32>,
    /// A let-go back drag (or back button) finishing its slide: where it
    /// starts, whether it goes back, and its animation's key.
    pub(super) back_release: Option<(f32, bool, u64)>,
    /// The back drag's speed (points a second) and when it last moved,
    /// to tell a flick from a slow drag.
    pub(super) back_flick: f32,
    pub(super) back_moved: Option<web_time::Instant>,
    pub(super) mailboxes_scroll: ScrollHandle,
    pub(super) settings_scroll: ScrollHandle,
    pub(super) sheet_scroll: ScrollHandle,
    /// The filter chips' sideways scroll.
    pub(super) filters_scroll: ScrollHandle,
    /// The inbox's category chips, sideways.
    pub(super) categories_scroll: ScrollHandle,
    /// An email file opened in Picacho (or a message shown whole, as one
    /// is), covering the screen until closed (`files`).
    pub(super) mail_file: Option<Entity<super::message_window::MessageWindow>>,
    /// Stands in for the system's insets in tests.
    #[cfg(test)]
    pub(super) fake_insets: Option<Insets>,
    /// On a split screen, the open composer covers it rather than sitting
    /// beside the list (its expand button).
    pub(super) composer_full: bool,
    /// The open editor sits beside the view this frame
    /// (`mobile_editor_beside`), not covering it.
    pub(super) editor_beside: bool,
    /// Stands in for the system's word on a hardware keyboard in tests.
    #[cfg(test)]
    pub(super) fake_hardware_keyboard: Option<bool>,
    /// Stands in for whether this phone reaches security keys, in tests.
    #[cfg(test)]
    pub(super) fake_phone_keys: Option<bool>,
}

impl Mobile {
    pub(super) fn new() -> Self {
        Self {
            on: cfg!(any(target_os = "android", target_os = "ios")) || desktop_preview(),
            mailboxes: false,
            settings_page: false,
            settings_seen: false,
            settings_last: None,
            split: false,
            tablet: false,
            tablet_at: None,
            pane_room: 0.,
            keys_seen: false,
            swipe: None,
            swipe_ended: None,
            swipe_reach: 88.,
            pan: None,
            pull: 0.,
            pull_armed: false,
            refreshing: None,
            pull_hide: None,
            pull_settle: None,
            pull_anim: 0,
            reordering: false,
            reorder_drag: None,
            keyboard_for: None,
            place: None,
            chrome_dark: None,
            push_anim: 0,
            drawn: None,
            seen_anim: 0,
            pane_slide: None,
            split_edge: None,
            slide: Slide::None,
            slide_at: None,
            edge_pending: false,
            back_drag: None,
            back_release: None,
            back_flick: 0.,
            back_moved: None,
            mailboxes_scroll: ScrollHandle::new(),
            settings_scroll: ScrollHandle::new(),
            sheet_scroll: ScrollHandle::new(),
            filters_scroll: ScrollHandle::new(),
            categories_scroll: ScrollHandle::new(),
            mail_file: None,
            composer_full: false,
            editor_beside: false,
            #[cfg(test)]
            fake_insets: None,
            #[cfg(test)]
            fake_hardware_keyboard: None,
            #[cfg(test)]
            fake_phone_keys: None,
        }
    }
}

/// Space the system keeps: status bar, notch, home indicator, navigation
/// bar and the software keyboard, in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Insets {
    pub(super) top: f32,
    pub(super) bottom: f32,
    pub(super) left: f32,
    pub(super) right: f32,
    /// The keyboard's height, when it is up (0 otherwise).
    pub(super) keyboard: f32,
}

impl Insets {
    /// The space below content: the keyboard when it is up, else the
    /// home indicator's area.
    pub(super) fn below(&self) -> f32 {
        self.keyboard.max(self.bottom)
    }

    /// These insets (the screen's own sides) for a layout in `direction`:
    /// a right-to-left layout is mirrored, so what it pads on the left
    /// lands on the right, and the screen's right inset goes there.
    pub(super) fn in_direction(self, direction: gpui::LayoutDirection) -> Self {
        if direction.is_rtl() {
            Self {
                left: self.right,
                right: self.left,
                ..self
            }
        } else {
            self
        }
    }
}

/// Where the person is: the screen, dialog, composer (and whether its Send
/// Later page is open) and setup step.
pub(super) type Place = (Screen, Option<Modal>, Option<(EntityId, bool)>, Step);

/// How a screen enters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slide {
    /// Already in place (as after a back drag finished).
    None,
    /// Deeper: from the trailing edge.
    Push,
    /// Back: from just past the leading edge, fading in.
    Pop,
    /// The next or previous message: from below or above.
    Next,
    Previous,
}

/// A column of the wide screen's list and message, side by side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SplitPane {
    /// The mailboxes or the message list.
    Leading,
    /// The open message, or the empty space for one.
    Reader,
    /// Both, coming in from their own sides: Settings opening beside its
    /// list on a wide screen, the list from the leading edge and the page
    /// from the trailing one, rather than the whole screen from the right.
    Both,
}

/// How far a pan from the leading edge of a wide screen goes to go back.
const SPLIT_EDGE: f32 = 80.;

/// Pans starting this close to the leading edge go back.
const EDGE: f32 = 24.;

/// Which navigation level is on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Screen {
    Setup,
    Mailboxes,
    List,
    Reader,
    Subscriptions,
    /// An account's Summary.
    Summary,
    /// Calendar or Contacts opened as its own full-screen view.
    AppView(calendar_views::AppView),
    Settings,
}

impl MailApp {
    /// The screen the stack shows now, worked out from the shared state.
    pub(super) fn mobile_screen(&self) -> Screen {
        if self.onboarding {
            Screen::Setup
        } else if self.modal == Some(Modal::Settings) {
            Screen::Settings
        } else if self.subs_open {
            Screen::Subscriptions
        } else if self.summary_open {
            Screen::Summary
        } else if let Some(view) = self.app_view {
            Screen::AppView(view)
        } else if self.selected.is_some() && self.selection.len() <= 1 {
            Screen::Reader
        } else if self.mobile.mailboxes {
            Screen::Mailboxes
        } else {
            Screen::List
        }
    }

    /// Whether the screen is wide enough for the list beside the reader.
    pub(super) fn mobile_split(window: &Window) -> bool {
        let size = window::content_size(window);
        size.width >= px(SPLIT_WIDTH) && size.height >= px(SPLIT_HEIGHT)
    }

    /// Whether this is a tablet: the screen's shorter side is at least
    /// `TABLET_SIDE`. On a phone or tablet that is the device's screen, so
    /// an iPad stays one with Picacho in a narrow window beside another
    /// app; a desktop's preview goes by its window.
    pub(super) fn mobile_tablet(window: &Window, cx: &App) -> bool {
        let screen = if cfg!(any(target_os = "android", target_os = "ios")) {
            window
                .display(cx)
                .map(|d| d.bounds().size)
                .unwrap_or_else(|| window::content_size(window))
        } else {
            window::content_size(window)
        };
        screen.width.min(screen.height) >= px(TABLET_SIDE)
    }

    /// Whether a hardware keyboard is connected: as the system says, else
    /// whether one was typed on. A desktop's preview has its keyboard.
    pub(super) fn hardware_keyboard(&self) -> bool {
        #[cfg(test)]
        if let Some(connected) = self.mobile.fake_hardware_keyboard {
            return connected;
        }
        // Tests leave the process's own state alone (others change it).
        let told = if cfg!(test) {
            None
        } else {
            crate::display::hardware_keyboard::connected()
        };
        told.unwrap_or(self.mobile.keys_seen || desktop_preview())
    }

    /// Whether Settings offers Keyboard Shortcuts: always on a desktop; on a
    /// phone or tablet, on a tablet with a hardware keyboard.
    pub(super) fn shows_shortcuts(&self) -> bool {
        !self.mobile.on || (self.mobile.tablet && self.hardware_keyboard())
    }

    /// Notes a key pressed: one only a hardware keyboard sends shows
    /// there is one.
    fn mobile_key_seen(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        if !self.mobile.keys_seen && crate::display::hardware_keyboard::from_hardware(&e.keystroke)
        {
            self.mobile.keys_seen = true;
            cx.notify();
        }
    }

    /// The phone's root element, in place of the desktop window's `root`.
    pub(super) fn mobile_root(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let insets = self.mobile_insets(window);
        // Back is Picacho's while it has somewhere to go back to.
        #[cfg(target_os = "android")]
        crate::android::set_back_enabled(self.mobile_has_back(window, cx));
        // A frame is being drawn: the display runs at its fastest meanwhile.
        #[cfg(target_os = "android")]
        crate::android::drawing();
        if self.mobile_screen() != Screen::Settings {
            self.mobile.settings_seen = false;
            self.mobile.settings_last = None;
        }
        self.sync_system_chrome();
        self.follow_keyboard(window, cx);
        let screen = self.mobile_screen();
        let split = Self::mobile_split(window);
        self.mobile.split = split;
        let viewport = window::content_size(window);
        if self.mobile.tablet_at != Some(viewport) {
            self.mobile.tablet_at = Some(viewport);
            self.mobile.tablet = Self::mobile_tablet(window, cx);
        }
        self.mobile.pane_room = if self.mobile.tablet {
            (f32::from(viewport.width) - insets.left - insets.right).max(0.)
        } else {
            0.
        };
        // An editor beside the view takes its room from the view's panes.
        let editor_beside = self.mobile_editor_beside(screen);
        self.mobile.editor_beside = editor_beside;
        if editor_beside {
            self.mobile.pane_room = (self.mobile.pane_room - EDITOR_PANE).max(0.);
        }
        self.follow_split_slide(screen);
        let content = match screen {
            Screen::Setup => self.mobile_setup(insets, window, cx),
            Screen::Settings => self.mobile_settings(insets, window, cx),
            Screen::Subscriptions => self.mobile_subscriptions(insets, window, cx),
            Screen::Summary => self.mobile_summary(insets, cx),
            Screen::AppView(view) if editor_beside => div()
                .size_full()
                .flex()
                .child(div().flex_1().min_w_0().h_full().flex().flex_col().child(
                    self.mobile_app_view(
                        view,
                        Insets {
                            right: 0.,
                            ..insets
                        },
                        cx,
                    ),
                ))
                .children(self.mobile_item_editor_pane(insets, cx))
                .into_any_element(),
            Screen::AppView(view) => self.mobile_app_view(view, insets, cx),
            _ if split => self.mobile_split_view(screen, insets, window, cx),
            Screen::Mailboxes => self.mobile_mailboxes(insets, cx),
            Screen::List => self.mobile_list(insets, window, cx),
            Screen::Reader => self.mobile_reader(insets, true, window, cx),
        };
        // Pushed screens slide in; an edge swipe drags the screen along,
        // over the screen it goes back to.
        let size = window::content_size(window);
        let (width, height) = (f32::from(size.width), f32::from(size.height));
        self.window_width.set(width);
        self.window_height.set(height);
        let dragged = match (self.mobile.back_drag, self.mobile.back_release) {
            (Some(x), _) => Some(x),
            (None, Some((x, _, _))) => Some(x),
            _ => None,
        };
        // A screen pushed just now slides in over the one it came from.
        // (Not when only columns move: the screen stays, covering it.)
        let pushing = dragged.is_none()
            && self.mobile.slide == Slide::Push
            && self.mobile.slide_at.is_some()
            && self.mobile_pane_slide().is_none();
        let beneath = if dragged.is_some() || pushing {
            self.mobile_beneath(screen, insets, window, cx)
        } else {
            None
        };
        // Moved by its corner at a fixed size, so a sliding screen keeps
        // its layout rather than being squeezed.
        let slide = div()
            .id("mobile-screen")
            .debug_selector(|| "mobile-screen".into())
            .absolute()
            .top_0()
            .left_0()
            .w(px(width))
            .h(px(height))
            .flex()
            .flex_col()
            .bg(rgb(c.bg))
            .child(content);
        let ease = |t: f32| 1. - (1. - t).powi(3);
        let slide = match (self.mobile.back_drag, self.mobile.back_release) {
            (Some(x), _) => slide.left(px(x)).shadow_2xl().into_any_element(),
            (None, Some((from, commit, key))) => {
                let to = if commit { width } else { 0. };
                slide
                    .shadow_2xl()
                    .with_animation(
                        ("mobile-back", key),
                        Animation::new(PUSH).with_easing(ease),
                        move |d, t| d.left(px(from + (to - from) * t)),
                    )
                    .into_any_element()
            }
            _ => {
                // A column moving on its own leaves the screen in place.
                let kind = if self.mobile_pane_slide().is_some() {
                    Slide::None
                } else {
                    self.mobile.slide
                };
                slide
                    .with_animation(
                        ("mobile-push", self.mobile.push_anim),
                        Animation::new(PUSH).with_easing(ease),
                        move |d, t| match kind {
                            Slide::None => d,
                            Slide::Push => d.left(px(width * (1. - t))),
                            Slide::Pop => d.left(px(-60. * (1. - t))).opacity(0.5 + 0.5 * t),
                            Slide::Next => d.top(px(48. * (1. - t))).opacity(t),
                            Slide::Previous => d.top(px(-48. * (1. - t))).opacity(t),
                        },
                    )
                    .into_any_element()
            }
        };
        // Beneath a dragged screen: the one it goes back to, slightly
        // behind and dimmed, catching up as the drag goes on.
        let push_key = self.mobile.push_anim;
        let beneath = beneath.map(|under| {
            if pushing {
                // Eases left and dims as the new screen covers it.
                return div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(width))
                    .h(px(height))
                    .flex()
                    .flex_col()
                    .child(under)
                    .child(
                        div()
                            .id("mobile-push-dim")
                            .absolute()
                            .inset_0()
                            .with_animation(
                                ("mobile-push-dim", push_key),
                                Animation::new(PUSH).with_easing(ease),
                                |d, t| d.bg(rgba(0x0a121c00 | (t * 40.) as u32)),
                            ),
                    )
                    .with_animation(
                        ("mobile-push-under", push_key),
                        Animation::new(PUSH).with_easing(ease),
                        move |d, t| d.left(px(-0.3 * width * t)),
                    )
                    .into_any_element();
            }
            // Let go: it finishes moving along with the screen on top.
            if let Some((from, commit, key)) = self.mobile.back_release {
                let start = from / width.max(1.);
                let end = if commit { 1. } else { 0. };
                return div()
                    .absolute()
                    .top_0()
                    .w(px(width))
                    .h(px(height))
                    .flex()
                    .flex_col()
                    .child(under)
                    .with_animation(
                        ("mobile-back-under", key),
                        Animation::new(PUSH).with_easing(ease),
                        move |d, t| {
                            let p = start + (end - start) * t;
                            d.left(px(-0.3 * width * (1. - p)))
                        },
                    )
                    .into_any_element();
            }
            let progress = dragged.unwrap_or_default() / width.max(1.);
            div()
                .absolute()
                .top_0()
                .left(px(-0.3 * width * (1. - progress)))
                .w(px(width))
                .h(px(height))
                .flex()
                .flex_col()
                .child(under)
                .child(div().absolute().inset_0().bg(rgba(
                    0x0a121c00 | ((1. - progress).clamp(0., 1.) * 40.) as u32,
                )))
                .into_any_element()
        });
        let edge = self.edge_listener(cx);
        div()
            .id("mail-app")
            .key_context(if self.browsing() {
                "Mail Browse"
            } else {
                "Mail"
            })
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgb(c.bg))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(px(16.))
            .map(|d| self.app_actions(d, cx))
            // Before anything focused takes it: whether a hardware keyboard
            // sent it.
            .capture_key_down(
                cx.listener(|this, e: &KeyDownEvent, _, cx| this.mobile_key_seen(e, cx)),
            )
            .on_back_gesture(
                cx.listener(|this, e: &BackGestureEvent, w, cx| this.mobile_back_gesture(e, w, cx)),
            )
            .child(edge)
            .children(beneath)
            .child(slide)
            // Under a reply written to it, which covers it in turn.
            .children(self.mobile_mail_file(insets, cx))
            .children(self.mobile_composers(insets, cx))
            .children(self.mobile_item_editor(insets, cx))
            .when(
                self.modal.is_some() && self.modal != Some(Modal::Settings),
                |d| d.child(self.modal(window, cx)),
            )
            .when(self.menu.is_some(), |d| {
                d.child(self.action_sheet(insets, window, cx))
            })
            .children(self.link_sheet(insets, window, cx))
            .children(self.mobile_toast(insets, screen, cx))
            // A tablet's keyboard opens the command palette too.
            .children(self.palette_layer(window, cx))
            // Over everything while a security key is waited for.
            .children(self.key_prompt(cx))
    }

    /// The system's insets: safe area and keyboard. Their sides are the
    /// layout's: right to left, `left` is the screen's right edge, as the
    /// layout padding them is mirrored.
    pub(super) fn mobile_insets(&self, window: &Window) -> Insets {
        #[cfg(test)]
        if let Some(insets) = self.mobile.fake_insets {
            return insets.in_direction(window.layout_direction());
        }
        platform::insets(window).in_direction(window.layout_direction())
    }

    /// Goes back one level, as Back or Escape does. Returns false when the
    /// desktop's own `close` should handle it.
    pub(super) fn mobile_back(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        // The keyboard goes first. One the system already put away (Android
        // closes it on Back itself) lets go of its field on the way back.
        if self.mobile.keyboard_for.is_some() {
            let shown = self.keyboard_shown(w);
            self.mobile.keyboard_for = None;
            self.focus.focus(w, cx);
            platform::hide_keyboard(w);
            cx.notify();
            if shown {
                return true;
            }
        }
        // The warning before a link: Back is Go Back.
        if self.links.confirm.take().is_some() {
            cx.notify();
            return true;
        }
        // An open contact, task or event editor closes without saving, as
        // its X does (a question over it, such as Delete?, closes first).
        if self.modal.is_none() && self.mobile_close_item(cx) {
            return true;
        }
        // An open full-screen composer closes, keeping its draft.
        if let Some(composer) = self.mobile_composer(cx) {
            composer.update(cx, |_, cx| cx.emit(composer::ComposerEvent::Close));
            return true;
        }
        if self.menu.is_some()
            || self.presets_for.is_some()
            || self.model_confirm.is_some()
            || self.theme_editor.is_some()
        {
            return false;
        }
        // An email file covering the screen closes, unless a dialog is
        // over it.
        if (self.modal.is_none() || self.modal == Some(Modal::Settings))
            && self.mobile_close_mail_file(cx)
        {
            return true;
        }
        // Settings: a page goes back to the list of pages.
        if self.modal == Some(Modal::Settings) {
            // A workspace's page goes back to Workspaces.
            if matches!(self.page, Page::Workspace(_)) {
                self.ws_ui.deleting = None;
                self.handle(Action::SettingsPage(Page::Workspaces), w, cx);
                self.mobile_popped(cx);
                return true;
            }
            // Beside the list, reverse aliases go back to Forwarding, in
            // their column; anything else leaves Settings.
            if Self::mobile_split(w) {
                self.mobile.settings_page = false;
                if self.fwd_reverse.take().is_some() {
                    self.mobile_popped(cx);
                    return true;
                }
                return false;
            }
            if self.mobile.settings_page {
                if self.fwd_reverse.take().is_none() {
                    self.mobile.settings_page = false;
                }
                self.mobile_popped(cx);
                return true;
            }
            self.mobile.settings_page = false;
            return false;
        }
        if self.modal.is_some() {
            return false;
        }
        // An open message goes back to the list, even with a search or
        // a find open: Back used to close the search under the message
        // (or the find in it, after sliding away as though going back),
        // leaving the message where it was.
        if self.mobile_screen() == Screen::Reader && !self.selecting {
            if self.find.open {
                self.tool_action(super::tools::ToolAction::FindClose, w, cx);
                return true;
            }
            self.mobile_popped(cx);
            self.handle(Action::BackToList, w, cx);
            cx.notify();
            return true;
        }
        if self.selecting || self.search_open {
            return false;
        }
        match self.mobile_screen() {
            Screen::Subscriptions if self.selected.is_none() && !self.subs_mail_open() => {
                // Subscriptions were opened from the mailboxes.
                self.open_mailbox(self.account.clone(), Folder::Inbox.into(), w, cx);
                self.mobile.mailboxes = true;
                self.mobile_popped(cx);
                true
            }
            Screen::Summary if self.summary_packages && self.summary_search => {
                // Back closes the packages' search first.
                self.search_parcels(false, w, cx);
                true
            }
            Screen::Summary if self.summary_receipts && self.receipts_search => {
                // Back closes the receipts' search first.
                self.search_receipts(false, w, cx);
                true
            }
            Screen::Summary
                if self.summary_packages
                    || self.summary_receipts
                    || self.summary_digest
                    || self.summary_trips =>
            {
                // The Packages, Receipts, Trips and Daily digest pages go
                // back to the Summary's widgets.
                self.summary_packages = false;
                self.summary_receipts = false;
                self.summary_digest = false;
                self.summary_trips = false;
                cx.notify();
                true
            }
            Screen::Summary => {
                // The Summary was opened from the mailboxes.
                self.open_mailbox(self.account.clone(), Folder::Inbox.into(), w, cx);
                self.mobile.mailboxes = true;
                self.mobile_popped(cx);
                true
            }
            Screen::AppView(view) => {
                // A pane of Attachments or Local Folders that took another's
                // place goes back to it, in place.
                if let Some(inner) = self.mobile_app_view_back(view) {
                    self.handle(inner, w, cx);
                    cx.notify();
                    return true;
                }
                // Calendar or Contacts was opened from the mailboxes.
                self.app_view = None;
                self.mobile.mailboxes = true;
                self.mobile_popped(cx);
                true
            }
            Screen::Reader | Screen::Subscriptions => {
                self.mobile_popped(cx);
                false
            }
            Screen::List => {
                self.mobile.mailboxes = true;
                self.mobile_popped(cx);
                true
            }
            Screen::Setup => {
                if self.setup_has_back() {
                    self.handle(Action::SetupBack, w, cx);
                } else {
                    Self::leave_app();
                }
                true
            }
            Screen::Mailboxes => {
                Self::leave_app();
                true
            }
            Screen::Settings => true,
        }
    }

    /// A text field has the software keyboard, and it is on screen: Android
    /// may have put it away without telling (Back closes it first).
    fn keyboard_shown(&self, w: &Window) -> bool {
        self.mobile.keyboard_for.is_some()
            && (self.mobile_insets(w).keyboard > 0. || !cfg!(target_os = "android"))
    }

    /// Setup's step has a way back, as its own "Back" link offers.
    fn setup_has_back(&self) -> bool {
        matches!(self.step, Step::Provider | Step::Email | Step::Credentials)
    }

    /// Back at the first screen leaves Picacho, as Android's Back does
    /// (where Android doesn't do it itself, see `android::leave`).
    fn leave_app() {
        #[cfg(target_os = "android")]
        crate::android::leave();
    }

    /// Whether Back has somewhere to go here: anything `mobile_back` (or
    /// the desktop's `close` after it) would close, or a screen to go back
    /// to. Android leaves Back to the system where there isn't (home).
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub(super) fn mobile_has_back(&self, w: &Window, cx: &App) -> bool {
        self.keyboard_shown(w)
            // Back closes the command palette (`MailApp::close`).
            || self.palette.open
            || self.links.confirm.is_some()
            || self.mobile_composer(cx).is_some()
            || self.mobile_item_editor_kind().is_some()
            || self.mobile.mail_file.is_some()
            || self.menu.is_some()
            || self.presets_for.is_some()
            || self.model_confirm.is_some()
            || self.modal.is_some()
            || self.selecting
            || self.search_open
            || match self.mobile_screen() {
                Screen::Mailboxes => false,
                Screen::Setup => self.setup_has_back(),
                _ => true,
            }
    }

    /// Android's Back (its back callback, see `PicachoActivity`): a back
    /// swipe drags the screen as the iOS edge swipe does; letting go past
    /// the point, or the back button, goes back.
    #[cfg(target_os = "android")]
    pub(super) fn platform_back(
        &mut self,
        back: crate::android::Back,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::android::Back;
        let gesture = |phase, progress| BackGestureEvent {
            phase,
            progress,
            ..Default::default()
        };
        match back {
            Back::Swiping { started, progress } => {
                let phase = if started {
                    BackGesturePhase::Started
                } else {
                    BackGesturePhase::Progressed
                };
                self.mobile_back_gesture(&gesture(phase, progress), w, cx);
            }
            Back::Go if self.mobile.back_drag.is_some() => {
                self.mobile_back_gesture(&gesture(BackGesturePhase::Committed, 1.), w, cx);
            }
            // A sheet or the keyboard (no drag for those), or the button.
            Back::Go if self.mobile.back_release.is_none() => self.close(w, cx),
            // Pressed again while the last one's slide finishes: that one
            // goes back now, and this one too. It used to be dropped.
            Back::Go => {
                self.mobile_finish_release(w, cx);
                self.close(w, cx);
            }
            Back::Cancelled => {
                self.mobile_back_gesture(&gesture(BackGesturePhase::Cancelled, 0.), w, cx);
            }
        }
    }

    /// Follows a platform back gesture (where the platform has one).
    fn mobile_back_gesture(
        &mut self,
        e: &BackGestureEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let width = f32::from(window::content_size(w).width);
        match e.phase {
            BackGesturePhase::Started | BackGesturePhase::Progressed
                if self.mobile_can_go_back(cx) =>
            {
                self.mobile.back_drag = Some(e.progress.clamp(0., 1.) * width);
            }
            BackGesturePhase::Committed if self.mobile.back_drag.is_some() => {
                self.mobile_release_back(true, w, cx)
            }
            _ if self.mobile.back_drag.is_some() => self.mobile_release_back(false, w, cx),
            _ => {}
        }
        cx.notify();
    }

    /// Whether a back drag can start here: a screen to go back to, and
    /// nothing (a sheet, a composer) over it.
    fn mobile_can_go_back(&self, cx: &App) -> bool {
        let screen = self.mobile_screen();
        !matches!(screen, Screen::Mailboxes | Screen::Setup)
            && !self.mobile_split_frame()
            && !self.mobile_split_settings()
            && self.menu.is_none()
            && !self.palette.open
            && (self.modal.is_none() || self.modal == Some(Modal::Settings))
            && self.mobile_composer(cx).is_none()
            && self.mobile_item_editor_kind().is_none()
            // An email file covers the screen: its own Back closes it.
            && self.mobile.mail_file.is_none()
            && self.mobile.back_release.is_none()
            && self.links.confirm.is_none()
            && !self.selecting
            // A message opened from search results goes back to them.
            && (!self.search_open || (screen == Screen::Reader && !self.find.open))
    }

    /// Listens, before anything under the finger, for pans that start at
    /// the leading edge: those drag the screen back. Pans starting anywhere
    /// else go on to what is under the finger (a row's swipe, a list).
    fn edge_listener(&self, cx: &Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let this = this.clone();
                window.on_mouse_event(move |e: &ScrollEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = this.update(cx, |this, cx| this.mobile_edge_pan(e, window, cx));
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }

    fn mobile_edge_pan(&mut self, e: &ScrollEvent, w: &mut Window, cx: &mut Context<Self>) {
        let ScrollDelta::Pixels(d) = e.delta else {
            return;
        };
        let (dx, dy) = (f32::from(d.x), f32::from(d.y));
        let frame = window::content_bounds(w);
        let width = f32::from(frame.size.width);
        // Right to left, the leading edge is the right one, and a drag back
        // moves left: worked out below as if mirrored, as the screens are.
        let rtl = w.layout_direction().is_rtl();
        let dx = if rtl { -dx } else { dx };
        // For a touch pan, the position is where it started.
        let x = f32::from(e.position.x - frame.left());
        let at_edge = if rtl { x >= width - EDGE } else { x <= EDGE };
        if self.mobile_split_edge_pan(e.touch_phase, at_edge, dx, dy, w, cx) {
            return;
        }
        match e.touch_phase {
            TouchPhase::Started if at_edge && self.mobile_can_go_back(cx) => {
                self.mobile.edge_pending = true;
                self.mobile_decide_back(dx, dy, cx);
            }
            TouchPhase::Started | TouchPhase::Moved if self.mobile.back_drag.is_some() => {
                cx.stop_propagation();
                if let Some(x) = &mut self.mobile.back_drag {
                    *x = (*x + dx).clamp(0., width);
                }
                let now = web_time::Instant::now();
                let dt = self
                    .mobile
                    .back_moved
                    .map_or(0.016, |t| now.duration_since(t).as_secs_f32().max(0.004));
                self.mobile.back_flick = dx / dt;
                self.mobile.back_moved = Some(now);
                cx.notify();
            }
            TouchPhase::Moved if self.mobile.edge_pending => self.mobile_decide_back(dx, dy, cx),
            TouchPhase::Ended | TouchPhase::Cancelled => {
                self.mobile.edge_pending = false;
                if let Some(x) = self.mobile.back_drag {
                    cx.stop_propagation();
                    // Past the middle-ish, or flicked toward it (a fast last
                    // movement, still moving when let go), goes back.
                    let moving = self
                        .mobile
                        .back_moved
                        .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(80));
                    let commit = x > width * 0.4 || (moving && self.mobile.back_flick > 500.);
                    self.mobile_release_back(commit, w, cx);
                }
            }
            _ => {}
        }
    }

    /// Settles a pan from the edge by its first movement: toward the
    /// trailing edge drags the screen back; anything else is left alone.
    fn mobile_decide_back(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) {
        if dx == 0. && dy == 0. {
            return;
        }
        self.mobile.edge_pending = false;
        if dx > 0. && dx > dy.abs() {
            cx.stop_propagation();
            // Nothing under the finger may also take this pan.
            self.mobile.pan = None;
            self.mobile.swipe = None;
            self.mobile.back_drag = Some(dx);
            self.mobile.back_flick = 0.;
            self.mobile.back_moved = Some(web_time::Instant::now());
            cx.notify();
        }
    }

    /// Lets go of a back drag: the screen slides the rest of the way (and
    /// then goes back) or returns.
    fn mobile_release_back(&mut self, commit: bool, w: &mut Window, cx: &mut Context<Self>) {
        let from = self.mobile.back_drag.take().unwrap_or_default();
        self.mobile.push_anim += 1;
        let key = self.mobile.push_anim;
        self.mobile.back_release = Some((from, commit, key));
        if commit {
            platform::haptic(platform::Haptic::Selection);
        }
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            cx.background_executor().timer(PUSH).await;
            let _ = this.update_in(cx, |this, w, cx| {
                if this.mobile.back_release.map(|(_, _, k)| k) != Some(key) {
                    return;
                }
                this.mobile.back_release = None;
                if commit {
                    this.close(w, cx);
                    // It already slid away: the screen below is in place.
                    this.mobile.slide = Slide::None;
                    this.mobile.push_anim += 1;
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Ends a let-go back drag's slide at once, going back if it was to.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    fn mobile_finish_release(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, commit, _)) = self.mobile.back_release.take() {
            if commit {
                self.close(w, cx);
                self.mobile.slide = Slide::None;
                self.mobile.push_anim += 1;
            }
            cx.notify();
        }
    }

    /// Goes back as a back button does: the screen slides away over the one
    /// below, where there is one to show, else at once.
    pub(super) fn mobile_animate_back(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let screen = self.mobile_screen();
        if self.mobile_can_go_back(cx) && self.mobile_has_beneath(screen, w) {
            self.mobile.back_drag = Some(0.);
            self.mobile_release_back(true, w, cx);
        } else {
            self.close(w, cx);
        }
    }

    /// Whether the screen below this one can be drawn under it.
    fn mobile_has_beneath(&self, screen: Screen, w: &Window) -> bool {
        if Self::mobile_split(w) {
            return false;
        }
        match screen {
            Screen::Reader => !self.subs_open,
            Screen::List => true,
            Screen::Settings => {
                self.fwd_reverse.is_none() && !matches!(self.page, Page::Workspace(_))
            }
            Screen::Subscriptions => self.selected.is_none() && !self.subs_mail_open(),
            // Not while going back stays within the view.
            Screen::AppView(view) => self.mobile_app_view_back(view).is_none(),
            Screen::Summary => true,
            Screen::Mailboxes | Screen::Setup => false,
        }
    }

    /// What Back does within a full-screen view before leaving it: a pane
    /// of Attachments or Local Folders that took another's place (on a
    /// phone, or a tablet without room for both) goes back to it.
    pub(super) fn mobile_app_view_back(&self, view: calendar_views::AppView) -> Option<Action> {
        match view {
            calendar_views::AppView::Attachments => self.attachments_back(),
            calendar_views::AppView::LocalFolders => self.local_folders_back(),
            // Calendar's and Contacts' settings go back to the view.
            calendar_views::AppView::Calendar | calendar_views::AppView::Contacts
                if self.cal.manage =>
            {
                Some(Action::Calendar(calendar_views::CalAction::Manage(false)))
            }
            calendar_views::AppView::Calendar
            | calendar_views::AppView::Contacts
            | calendar_views::AppView::Tasks
            | calendar_views::AppView::Notes
            | calendar_views::AppView::Search => None,
        }
    }

    /// The screen going back would show, drawn beneath a dragged one.
    fn mobile_beneath(
        &mut self,
        screen: Screen,
        insets: Insets,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.mobile_has_beneath(screen, window) {
            return None;
        }
        Some(match screen {
            Screen::Reader => self.mobile_list(insets, window, cx),
            Screen::List | Screen::Subscriptions | Screen::Summary | Screen::AppView(_) => {
                self.mobile_mailboxes(insets, cx)
            }
            Screen::Settings if self.mobile.settings_page => {
                self.mobile_settings_list(insets, false, cx)
            }
            Screen::Settings => {
                if self.selected.is_some() {
                    self.mobile_reader(insets, true, window, cx)
                } else if self.mobile.mailboxes {
                    self.mobile_mailboxes(insets, cx)
                } else {
                    self.mobile_list(insets, window, cx)
                }
            }
            Screen::Mailboxes | Screen::Setup => return None,
        })
    }

    /// Slides the screen below in from the leading edge.
    pub(super) fn mobile_popped(&mut self, cx: &mut Context<Self>) {
        self.mobile.push_anim += 1;
        self.mobile.slide = Slide::Pop;
        cx.notify();
    }

    /// Slides the next screen in from the trailing edge.
    pub(super) fn mobile_pushed(&mut self, cx: &mut Context<Self>) {
        // Sorting accounts ends with the mailboxes screen.
        self.mobile.reordering = false;
        self.mobile.reorder_drag = None;
        self.mobile.push_anim += 1;
        self.mobile.slide = Slide::Push;
        self.mobile.slide_at = Some(web_time::Instant::now());
        let key = self.mobile.push_anim;
        // Once it has slid in, the screen it covers is no longer drawn.
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PUSH).await;
            let _ = this.update(cx, |this, cx| {
                if this.mobile.push_anim == key {
                    this.mobile.slide_at = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// Runs a shared action, then slides in what it opened.
    pub(super) fn mobile_push(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        let before = self.mobile_screen();
        self.handle(action, w, cx);
        if self.mobile_screen() != before {
            self.mobile_pushed(cx);
        }
    }

    /// The composer covering the screen, if one is open.
    pub(super) fn mobile_composer(&self, cx: &App) -> Option<Entity<Composer>> {
        self.composers
            .iter()
            .rev()
            .find(|c| {
                let c = c.read(cx);
                c.placement != Placement::Window && !c.minimized
            })
            .cloned()
    }

    /// Keeps the status bar's text readable on the app's background.
    fn sync_system_chrome(&mut self) {
        if self.mobile.chrome_dark != Some(self.dark) {
            self.mobile.chrome_dark = Some(self.dark);
            platform::system_chrome(self.dark, self.colors().bg);
        }
    }

    /// Opens the keyboard a newly focused field wants, and closes it once
    /// no field has focus. iOS raises no keyboard by itself.
    fn follow_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let place = Some((
            self.mobile_screen(),
            self.modal.clone(),
            // Send Later opening or closing changes the place too.
            self.mobile_composer(cx)
                .map(|c| (c.entity_id(), c.read(cx).later_open())),
            self.step,
        ));
        if place != self.mobile.place {
            self.mobile.place = place;
            // Signing in, sending or going elsewhere left the field focused
            // where it no longer is: let go of it and the keyboard. A field
            // the new place focused itself keeps it.
            if self.mobile.keyboard_for.is_some() && window.focused(cx) == self.mobile.keyboard_for
            {
                self.focus.focus(window, cx);
            }
        }
        let focused = window.focused(cx);
        if focused == self.mobile.keyboard_for {
            return;
        }
        let keys = focused.as_ref().and_then(|f| {
            self.keyboard_fields(cx)
                .into_iter()
                .find(|(field, _)| field == f)
                .map(|(_, keys)| keys)
        });
        match keys {
            Some(keys) => {
                self.mobile.keyboard_for = focused;
                // After the frame, so it wins over the platform's default
                // keyboard for a newly focused field.
                window.on_next_frame(move |window, _| platform::show_keyboard(window, keys));
            }
            None if self.mobile.keyboard_for.is_some() => {
                self.mobile.keyboard_for = None;
                window.on_next_frame(|window, _| platform::hide_keyboard(window));
            }
            None => {}
        }
    }

    /// The text fields the app owns, with the keyboard each wants.
    pub(super) fn keyboard_fields(&self, cx: &App) -> Vec<(FocusHandle, Keys)> {
        let mut out = vec![];
        let mut add = |state: &Entity<InputState>, keys: Keys| {
            let state = state.read(cx);
            // Every masked field (passwords, PINs, API keys, passphrases)
            // asks for the password keyboard, whatever it was listed as: a
            // plain one learned and synced what was typed.
            let keys = if state.presentation().is_masked() {
                Keys::Password
            } else {
                keys
            };
            out.push((state.focus_handle(cx), keys));
        };
        for (i, state) in self.form.iter().enumerate() {
            add(
                state,
                match i {
                    EMAIL => Keys::Email,
                    IMAP_HOST | SMTP_HOST => Keys::Url,
                    IMAP_PORT | SMTP_PORT | TOTP => Keys::Number,
                    _ => Keys::Text,
                },
            );
        }
        add(&self.search, Keys::Search);
        add(&self.settings_find.input, Keys::Search);
        add(&self.login_input, Keys::Email);
        add(&self.reply_to_input, Keys::Email);
        add(&self.auto_cc_input, Keys::Email);
        add(&self.auto_bcc_input, Keys::Email);
        for (i, state) in self.identity_inputs.iter().enumerate() {
            add(
                state,
                match i {
                    0 | 2 | 7 | 8 => Keys::Email,
                    3 => Keys::Url,
                    4 => Keys::Number,
                    _ => Keys::Text,
                },
            );
        }
        for state in [
            &self.rename_input,
            &self.unlock_input,
            &self.label_input,
            &self.nickname_input,
            &self.fwd_key,
            &self.fwd_note,
            &self.fwd_search,
            &self.fwd_prefix,
            &self.fwd_description,
            &self.fwd_contact_search,
        ] {
            add(state, Keys::Text);
        }
        for state in self.notes.lines() {
            add(state, Keys::Text);
        }
        for (state, url) in self.ask_inbox.fields() {
            add(state, if url { Keys::Url } else { Keys::Text });
        }
        let patches = &self.patch_series;
        for state in patches.fields() {
            add(
                state,
                if state == &patches.to || state == &patches.cc {
                    Keys::Email
                } else if state == &patches.version {
                    Keys::Number
                } else {
                    Keys::Text
                },
            );
        }
        for state in self.lock.fields() {
            add(state, Keys::Password);
        }
        // Settings → Network: servers' names, ports, and the password.
        for (state, kind) in self.network.fields() {
            add(
                state,
                match kind {
                    Some(false) => Keys::Url,
                    Some(true) => Keys::Number,
                    None if state == self.network.password_field() => Keys::Password,
                    None => Keys::Text,
                },
            );
        }
        // Settings → Developer: the phone preview's room above and below.
        for state in self.developer.fields() {
            add(state, Keys::Number);
        }
        // Settings → Developer → Config: registrations, servers and keys.
        for (state, secret) in self.configuration.fields() {
            add(state, if secret { Keys::Password } else { Keys::Text });
        }
        // Settings → Network → Certificates: a server's name and port.
        for (state, port) in self.certificates.fields() {
            add(state, if port { Keys::Number } else { Keys::Url });
        }
        // Fields made when first needed (`LazyInput`) are listed once made.
        if let Some(state) = self.fwd_server.made() {
            add(state, Keys::Url);
        }
        for state in [
            self.calendar_client_id.made(),
            self.contacts_client_id.made(),
        ]
        .into_iter()
        .flatten()
        {
            add(state, Keys::Text);
        }
        for state in self.ldap_password.inputs() {
            if let Some(state) = state.made() {
                add(state, Keys::Password);
            }
        }
        add(&self.fwd_contact_new, Keys::Email);
        // Masked, so the password keyboard (see `add`): not listed before,
        // they got the platform's plain keyboard.
        for state in [
            Some(&self.calendar_password),
            Some(&self.contacts_password),
            self.key_passphrase.made(),
            Some(&self.fwd_pass_password),
        ]
        .into_iter()
        .flatten()
        {
            add(state, Keys::Password);
        }
        for state in [
            &self.cal.interval,
            &self.cal.month_day,
            &self.cal.count,
            &self.cal.until,
        ] {
            add(state, Keys::Text);
        }
        if let Some(state) = self.dav_ui.port.made() {
            add(state, Keys::Number);
        }
        if let Some(state) = self.dav_ui.app_name.made() {
            add(state, Keys::Text);
        }
        for (field, keys) in [
            (&self.meetings.poll_people, Keys::Email),
            (&self.meetings.service_server, Keys::Url),
            (&self.meetings.link_url, Keys::Url),
            (&self.meetings.poll_title, Keys::Text),
            (&self.meetings.poll_place, Keys::Text),
            (&self.meetings.service_user, Keys::Text),
            (&self.meetings.service_secret, Keys::Password),
            (&self.meetings.link_title, Keys::Text),
        ] {
            if let Some(state) = field.made() {
                add(state, keys);
            }
        }
        for state in [
            self.event_title.made(),
            self.event_start.made(),
            self.event_end.made(),
            self.event_location.made(),
            Some(&self.event_zone),
            Some(&self.tasks.title),
            Some(&self.tasks.due),
            self.task_title.made(),
            self.task_due.made(),
            self.contact_name.made(),
            self.contact_org.made(),
            self.contact_note.made(),
            self.contact_birthday.made(),
            self.contact_title.made(),
            self.contact_anniversary.made(),
            self.contact_gender.made(),
            self.contact_language.made(),
            self.contact_birth_place.made(),
            self.contact_death_place.made(),
            self.contact_death_date.made(),
            self.share_search.made(),
            self.dav_calendars.comment.made(),
            Some(&self.mailbox_acl.input),
            self.working_from.made(),
            self.working_until.made(),
            self.junk_filter_input.made(),
            self.relay_domains_input.made(),
        ]
        .into_iter()
        .flatten()
        {
            add(state, Keys::Text);
        }
        // Fields of several values: a field each.
        for multi in [
            &self.contact_phones,
            &self.contact_addresses,
            &self.contact_nicknames,
            &self.contact_members,
            &self.contact_pronouns,
            &self.contact_social,
            &self.tasks.tags,
        ] {
            for state in multi.rows() {
                add(state, Keys::Text);
            }
        }
        for multi in [&self.contact_links, &self.contact_uris] {
            for state in multi.rows() {
                add(state, Keys::Url);
            }
        }
        let extras = &self.contact_extras;
        for (field, keys) in [
            (&extras.role, Keys::Text),
            (&extras.gender, Keys::Text),
            (&extras.geo, Keys::Text),
            (&extras.tz, Keys::Text),
            (&extras.logo, Keys::Url),
            (&extras.sound, Keys::Url),
        ] {
            if let Some(state) = field.made() {
                add(state, keys);
            }
        }
        for (i, multi) in extras.multis().into_iter().enumerate() {
            // Addresses: keys, calendars and directories (`multis`' order).
            let keys = if matches!(i, 3..=6 | 10) {
                Keys::Url
            } else {
                Keys::Text
            };
            for state in multi.rows() {
                add(state, keys);
            }
        }
        for multi in [&self.event_guests, &self.contact_emails] {
            for state in multi.rows() {
                add(state, Keys::Email);
            }
        }
        // The event editor's More Details: concepts are addresses, the
        // rest text with what it is in front.
        let more = &self.event_extras;
        if let Some(state) = more.styled.made() {
            add(state, Keys::Text);
        }
        for multi in [
            &more.participants,
            &more.places,
            &more.resources,
            &more.links,
            &more.groups,
            &more.relations,
            &more.data,
            &more.nearby,
        ] {
            for state in multi.rows() {
                add(state, Keys::Text);
            }
        }
        for state in more.concepts.rows() {
            add(state, Keys::Url);
        }
        add(&self.contact_filter, Keys::Search);
        add(&self.everywhere.input, Keys::Search);
        add(&self.team.assign_input, Keys::Email);
        add(&self.team.member_input, Keys::Email);
        out.push((self.signature_input.read(cx).focus_handle(cx), Keys::Text));
        out.push((
            self.message_note_input.read(cx).focus_handle(cx),
            Keys::Text,
        ));
        out.push((self.team.note_input.read(cx).focus_handle(cx), Keys::Text));
        out.push((self.eo_reply.read(cx).focus_handle(cx), Keys::Text));
        out.push((self.notes.editor.read(cx).focus_handle_ref(), Keys::Text));
        // Events' and tasks' notes (multi-line: Return starts a line).
        for notes in [&self.event_notes, &self.tasks.notes, &self.task_notes] {
            out.push((notes.read(cx).focus_handle(cx), Keys::Text));
        }
        // A JMAP server identity open in its editor.
        if let Some(editor) = &self.server_identity_editor {
            for (focus, address) in editor.fields(cx) {
                out.push((focus, if address { Keys::Email } else { Keys::Text }));
            }
        }
        if let Some(focus) = self
            .picker
            .as_ref()
            .and_then(|p| p.read(cx).typed_focus(cx))
        {
            out.push((focus, Keys::Text));
        }
        for composer in &self.composers {
            out.extend(composer.read(cx).keyboard_fields(cx));
        }
        // A password-protected attachment's password.
        if let Some(focus) = self
            .attachment_preview
            .as_ref()
            .and_then(|p| p.read(cx).password_focus(cx))
        {
            out.push((focus, Keys::Password));
        }
        out
    }

    /// Lets go of the keyboard when the person scrolls content, as iOS
    /// lists do (keyboardDismissMode onDrag).
    pub(super) fn mobile_dismiss_keyboard(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.mobile.keyboard_for.take().is_some() {
            self.focus.focus(w, cx);
            platform::hide_keyboard(w);
            cx.notify();
        }
    }

    /// The mailboxes, the list or a message, on a wide screen: the list (or
    /// the mailboxes) and the message side by side.
    fn split_framed(screen: Screen) -> bool {
        matches!(screen, Screen::Mailboxes | Screen::List | Screen::Reader)
    }

    /// Whether the screen shows the list and the message side by side.
    fn mobile_split_frame(&self) -> bool {
        self.mobile.split && Self::split_framed(self.mobile_screen())
    }

    /// Whether Settings shows its list beside the open page (a wide
    /// screen): going back changes the page's column, not the screen.
    fn mobile_split_settings(&self) -> bool {
        self.mobile.split && self.mobile_screen() == Screen::Settings
    }

    /// Works out, once for each change of screen, whether it stays side by
    /// side, so only a column moves (and which), not the whole screen:
    /// closing the message leaves the list where it is.
    fn follow_split_slide(&mut self, screen: Screen) {
        let key = self.mobile.push_anim;
        if self.mobile.seen_anim != key {
            self.mobile.seen_anim = key;
            let framed = |s: Screen| self.mobile.split && Self::split_framed(s);
            self.mobile.pane_slide = match self.mobile.drawn {
                // Settings beside its list: only the page's column changes.
                Some(Screen::Settings) if self.mobile.split && screen == Screen::Settings => {
                    Some((Some(SplitPane::Reader), key))
                }
                Some(_)
                    if self.mobile.split
                        && screen == Screen::Settings
                        && self.mobile.slide == Slide::Push =>
                {
                    Some((Some(SplitPane::Both), key))
                }
                Some(old) if framed(old) && framed(screen) => Some((
                    match self.mobile.slide {
                        Slide::Next | Slide::Previous => Some(SplitPane::Reader),
                        _ if old == screen => None,
                        _ if (old == Screen::Reader) != (screen == Screen::Reader) => {
                            Some(SplitPane::Reader)
                        }
                        _ => Some(SplitPane::Leading),
                    },
                    key,
                )),
                _ => None,
            };
        }
        self.mobile.drawn = Some(screen);
    }

    /// The column moving on its own for the current change of screen, if
    /// the screen stays side by side (`Some(None)` when neither changed).
    fn mobile_pane_slide(&self) -> Option<Option<SplitPane>> {
        self.mobile
            .pane_slide
            .filter(|(_, key)| *key == self.mobile.push_anim)
            .map(|(pane, _)| pane)
    }

    /// `content` entering as its column of the wide screen, when it is the
    /// one that changed: a short slide and fade within the column.
    fn mobile_pane_motion(&self, pane: SplitPane, content: AnyElement) -> AnyElement {
        let both = self.mobile_pane_slide() == Some(Some(SplitPane::Both));
        if both && pane == SplitPane::Leading {
            // The list comes in from the leading edge, its whole width.
            return div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .child(content)
                .with_animation(
                    ("mobile-pane-leading-in", self.mobile.push_anim),
                    Animation::new(PUSH).with_easing(|t| 1. - (1. - t).powi(3)),
                    |d, t| d.left(px(-SPLIT_LIST * (1. - t))),
                )
                .into_any_element();
        }
        if !both && self.mobile_pane_slide() != Some(Some(pane)) {
            return content;
        }
        let kind = self.mobile.slide;
        let name = match pane {
            SplitPane::Leading => "mobile-pane-leading",
            SplitPane::Reader | SplitPane::Both => "mobile-pane-reader",
        };
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .child(content)
            .with_animation(
                (name, self.mobile.push_anim),
                Animation::new(PUSH).with_easing(|t| 1. - (1. - t).powi(3)),
                move |d, t| match kind {
                    Slide::None => d,
                    Slide::Push => d.left(px(48. * (1. - t))).opacity(t),
                    Slide::Pop => d.left(px(-48. * (1. - t))).opacity(t),
                    Slide::Next => d.top(px(48. * (1. - t))).opacity(t),
                    Slide::Previous => d.top(px(-48. * (1. - t))).opacity(t),
                },
            )
            .into_any_element()
    }

    /// Whether a pan from the leading edge of the wide screen can go back:
    /// closing the message, or from the list to the mailboxes.
    fn mobile_split_can_go_back(&self, cx: &App) -> bool {
        (self.mobile_split_frame() || self.mobile_split_settings())
            && self.mobile_screen() != Screen::Mailboxes
            && self.menu.is_none()
            && !self.palette.open
            && (self.modal.is_none() || self.modal == Some(Modal::Settings))
            && self.mobile_composer(cx).is_none()
            && self.mobile_item_editor_kind().is_none()
            && self.links.confirm.is_none()
            && !self.selecting
            && !self.search_open
    }

    /// On a wide screen, a pan from the leading edge goes back once it has
    /// gone far enough, without the screen following the finger: only a
    /// column changes. True when the pan is this one's.
    fn mobile_split_edge_pan(
        &mut self,
        phase: TouchPhase,
        at_edge: bool,
        dx: f32,
        dy: f32,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match phase {
            TouchPhase::Started if at_edge && self.mobile_split_can_go_back(cx) => {
                // Undecided until its first movement.
                self.mobile.split_edge = Some(0.);
                self.mobile_follow_split_edge(dx, dy, cx)
            }
            TouchPhase::Started | TouchPhase::Moved if self.mobile.split_edge.is_some() => {
                self.mobile_follow_split_edge(dx, dy, cx)
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                let Some(x) = self.mobile.split_edge.take() else {
                    return false;
                };
                if x <= 0. {
                    return false;
                }
                cx.stop_propagation();
                if phase == TouchPhase::Ended && x >= SPLIT_EDGE {
                    platform::haptic(platform::Haptic::Selection);
                    self.close(w, cx);
                }
                true
            }
            _ => false,
        }
    }

    /// Follows a pan from the wide screen's leading edge. Its first
    /// movement settles it: toward the trailing edge it goes back; anything
    /// else is left to what is under the finger.
    fn mobile_follow_split_edge(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) -> bool {
        let Some(x) = self.mobile.split_edge else {
            return false;
        };
        if x <= 0. {
            if dx == 0. && dy == 0. {
                return false;
            }
            if !(dx > 0. && dx > dy.abs()) {
                self.mobile.split_edge = None;
                return false;
            }
            // Nothing under the finger may also take this pan.
            self.mobile.pan = None;
            self.mobile.swipe = None;
        }
        cx.stop_propagation();
        self.mobile.split_edge = Some((x + dx).max(f32::MIN_POSITIVE));
        true
    }

    /// The list and the open message side by side, on a wide screen.
    fn mobile_split_view(
        &mut self,
        screen: Screen,
        insets: Insets,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        // The trailing inset is the reader's, at the far side.
        let list = if screen == Screen::Mailboxes {
            self.mobile_mailboxes(
                Insets {
                    right: 0.,
                    ..insets
                },
                cx,
            )
        } else {
            self.mobile_list(
                Insets {
                    right: 0.,
                    ..insets
                },
                window,
                cx,
            )
        };
        let list = self.mobile_pane_motion(SplitPane::Leading, list);
        let reader =
            if let Some(composer) = self.mobile_composer_pane(Insets { left: 0., ..insets }, cx) {
                composer
            } else if self.selected.is_some() {
                self.mobile_reader(Insets { left: 0., ..insets }, false, window, cx)
            } else {
                div()
                    .id("mobile-reader-empty")
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .bg(rgb(c.surface))
                    .text_color(rgb(c.muted))
                    .child(icon_el("mail", 44., c.border))
                    .child(t!("mobile-mod-no-message-selected"))
                    .into_any_element()
            };
        let reader = self.mobile_pane_motion(SplitPane::Reader, reader);
        div()
            .size_full()
            .flex()
            .child(
                div()
                    .w(px(SPLIT_LIST + insets.left))
                    .flex_shrink_0()
                    .h_full()
                    .border_r_1()
                    .border_color(rgb(c.border))
                    .overflow_hidden()
                    .child(list),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .child(reader),
            )
            .into_any_element()
    }
}
