//! Settings view components.
use super::*;
use crate::manage::model::Delegation;

/// A sending address being added or changed in Settings.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct IdentityEdit {
    pub(super) account: String,
    /// The address being changed; `None` while adding one.
    pub(super) id: Option<String>,
    /// It goes through an outgoing server of its own.
    pub(super) own_server: bool,
    /// Whose mailbox it is: yours, or a shared or another's.
    pub(super) delegation: crate::manage::model::Delegation,
    /// A shared or another's mailbox keeps the copy of what is sent as it
    /// in its own Sent Items.
    pub(super) copy_to_mailbox: bool,
    /// That server takes TLS from the start (true) or STARTTLS (false);
    /// `None` goes by its port.
    pub(super) tls: Option<bool>,
    /// It had its own server (and password) before: an empty password
    /// keeps the saved one.
    pub(super) had_password: bool,
    pub(super) saving: bool,
    pub(super) error: Option<String>,
}

/// The shared mailboxes an Exchange account may open (Autodiscover), as
/// Settings → account → Sending offers to add them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SharedMailboxes {
    pub(super) account: String,
    pub(super) loading: bool,
    pub(super) found: Option<Result<Vec<crate::sync::ews::SharedMailbox>, String>>,
}

/// The rows of a settings group, in order, and (while Settings' search
/// gathers) the pieces of the page they offered.
#[derive(Default)]
pub(super) struct Rows(Vec<AnyElement>, Vec<usize>);

impl Rows {
    pub(super) fn new() -> Self {
        Self::default()
    }
    pub(super) fn row(mut self, row: impl IntoElement) -> Self {
        self.1.extend(settings_search::claim());
        self.0.push(row.into_any_element());
        self
    }
    pub(super) fn rows<E: IntoElement>(mut self, rows: impl IntoIterator<Item = E>) -> Self {
        self.0
            .extend(rows.into_iter().map(IntoElement::into_any_element));
        self.1.extend(settings_search::claim());
        self
    }
    /// Takes what `hidden` (rows built only to be searched) offered.
    pub(super) fn adopt_noted(mut self, hidden: Rows) -> Self {
        self.1.extend(hidden.1);
        self
    }
}

impl FluentBuilder for Rows {}

impl MailApp {
    pub(super) fn segmented(
        &self,
        id: &str,
        options: Vec<(String, Action, bool)>,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        for (label, _, _) in &options {
            settings_search::chosen(label);
        }
        let phone = self.mobile.on;
        let track = div()
            .id(SharedString::from(format!("{id}-track")))
            .role(Role::RadioGroup)
            .w_full()
            .min_w_0()
            .p(px(3.))
            .flex()
            // A phone keeps the choices on one line, scrolling sideways
            // when they don't fit, rather than dropping some to a new line.
            .when(!phone, |d| d.flex_wrap())
            .when(phone, |d| d.overflow_x_scroll())
            .gap(px(3.))
            .rounded(px(radius_md()))
            .bg(rgb(c.bg))
            .border_1()
            .border_color(rgb(c.border))
            .children(
                options
                    .into_iter()
                    .enumerate()
                    .map(|(i, (label, action, active))| {
                        let selector = format!("{id}-{i}");
                        let label_selector = format!("{selector}-label");
                        div()
                            .id(SharedString::from(selector.clone()))
                            .debug_selector(move || selector)
                            .role(Role::RadioButton)
                            .aria_label(label.clone())
                            .aria_selected(active)
                            .aria_toggled(if active {
                                Toggled::True
                            } else {
                                Toggled::False
                            })
                            .aria_position_in_set(i + 1)
                            .focusable()
                            .tab_stop(true)
                            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                            .flex_1()
                            .when(!phone, |d| d.min_w(px(76.)).h(px(28.)).text_size(c.ts(12.)))
                            // Each choice keeps its whole label; they share
                            // what room is left.
                            .when(phone, |d| {
                                d.flex_shrink_0()
                                    .h(px(36.))
                                    .px_3()
                                    .text_size(c.ts(14.))
                                    .whitespace_nowrap()
                            })
                            .px_2()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius_sm()))
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .when(active, |d| {
                                d.bg(rgb(c.raised)).text_color(rgb(c.text)).shadow_sm()
                            })
                            .when(!active, |d| {
                                d.text_color(rgb(c.muted))
                                    .hover(move |s| s.text_color(rgb(c.text)))
                            })
                            // A long label (an account's address) is cut to
                            // its share of the track, its whole text a
                            // tooltip away, rather than spilling over the
                            // choices beside it.
                            .min_w_0()
                            .overflow_hidden()
                            .when(phone, |d| d.max_w(px(260.)))
                            .when(super::has_address(&label), |d| {
                                let full = label.clone();
                                d.tooltip(move |w, cx| Tooltip::new(full.clone()).build(w, cx))
                            })
                            .child(super::one_line(label).debug_selector(move || label_selector))
                            .on_click(
                                cx.listener(move |this, _, w, cx| {
                                    this.handle(action.clone(), w, cx)
                                }),
                            )
                    }),
            );
        div().w_full().min_w_0().child(track)
    }
    /// A choice from a list whose length depends on what is set up (the
    /// languages, accounts, calendars, lists…): a button showing the
    /// chosen one that opens a menu of them all, where `segmented` would
    /// grow without end. It takes the same options as `segmented`; the
    /// button is `id`, and the menu's items are `menu-item-{i}`.
    pub(super) fn dropdown(
        &self,
        id: &str,
        options: Vec<(String, Action, bool)>,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        for (label, _, _) in &options {
            settings_search::chosen(label);
        }
        let phone = self.mobile.on;
        let id: SharedString = id.to_owned().into();
        let label = options
            .iter()
            .find(|(_, _, on)| *on)
            .map(|(label, _, _)| label.clone());
        let set = label.is_some();
        let label = label.unwrap_or_else(|| t!("settings-dropdown-unset").to_owned());
        let open = self
            .menu
            .as_ref()
            .is_some_and(|m| m.owner.as_ref() == Some(&id));
        let entries: Vec<Entry> = options
            .into_iter()
            .map(|(label, action, on)| checked(label, on, action))
            .collect();
        let anchor = Rc::new(Cell::new(Bounds::default()));
        let label_selector = format!("{id}-label");
        let button = div()
            .id(id.clone())
            .debug_selector({
                let id = id.to_string();
                move || id
            })
            .role(Role::ComboBox)
            .aria_label(label.clone())
            .aria_expanded(open)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_color(rgb(c.accent)))
            .relative()
            // As wide as it may be, so it doesn't change size with what
            // is chosen.
            .w_full()
            .max_w(px(if phone { 300. } else { 340. }))
            .min_w_0()
            .h(px(if phone { 40. } else { 30. }))
            .pl_3()
            .pr_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(if open { c.accent } else { c.border }))
            .bg(rgb(c.bg))
            .cursor_pointer()
            .hover(move |s| s.border_color(rgb(c.muted)))
            .text_size(c.ts(if phone { 14. } else { 12.5 }))
            .text_color(rgb(if set { c.text } else { c.muted }))
            .when(super::has_address(&label), |d| {
                let full = label.clone();
                d.tooltip(move |w, cx| Tooltip::new(full.clone()).build(w, cx))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(super::one_line(label).debug_selector(move || label_selector)),
            )
            .child(icon_el("chevrons-up-down", 13., c.muted))
            .child(
                canvas(
                    {
                        let anchor = anchor.clone();
                        move |bounds, _, _| anchor.set(bounds)
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .on_click(cx.listener(move |this, _, w, cx| {
                this.open_dropdown(id.clone(), anchor.get(), entries.clone(), w, cx)
            }));
        div().w_full().min_w_0().flex().child(button)
    }
    /// Opens a dropdown's menu under it (from its leading edge), in the
    /// window it is in; choosing it again closes it.
    pub(super) fn open_dropdown(
        &mut self,
        id: SharedString,
        b: Bounds<Pixels>,
        entries: Vec<Entry>,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .menu
            .as_ref()
            .is_some_and(|m| m.owner.as_ref() == Some(&id))
        {
            self.menu = None;
            cx.notify();
            return;
        }
        let x = if crate::i18n::direction().is_rtl() {
            b.right()
        } else {
            b.left()
        };
        self.open_menu(point(x, b.bottom() + px(4.)), entries, cx);
        let here = w.window_handle().window_id();
        if let Some(menu) = &mut self.menu {
            menu.owner = Some(id);
            if self.settings_window.is_some_and(|h| h.window_id() == here) {
                menu.window = Some(here);
            }
        }
    }
    pub(super) fn switch(
        &self,
        id: String,
        on: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        // A phone's switch is the size of the system's, and the area that
        // takes a tap is a whole touch target tall. The track is the one
        // every switch draws (`switch_track`), its knob sliding when flipped.
        let size = if self.mobile.on {
            (51., 31.)
        } else {
            (38., 22.)
        };
        let id: SharedString = id.into();
        let track = switch_track(on, size, self.switch_slide(&id), c);
        let flipped = id.clone();
        div()
            .id(id)
            .role(Role::Switch)
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .when(self.mobile.on, |d| {
                d.h(px(super::mobile::TOUCH))
                    .min_w(px(super::mobile::TOUCH))
            })
            .child(track)
            .on_click(cx.listener(move |this, _, w, cx| {
                this.flip_switch(flipped.clone());
                this.handle(action.clone(), w, cx)
            }))
    }
    /// A zero-access Pinal account's rows: its mode, with the way to
    /// Pinal's Privacy tab (modes are switched only there, where the root
    /// key is); in Open mode, an app password to read it over IMAP instead;
    /// read that way, signing in again to open it here.
    fn zero_access_rows(&self, a: &Account, cx: &Context<Self>) -> Vec<AnyElement> {
        use crate::sync::za::grant::Mode;
        if a.service != Service::Pinal {
            return Vec::new();
        }
        let privacy = format!("{}/account#privacy", crate::sync::oauth::pinal_origin());
        let Some(za) = &a.zero_access else {
            return vec![
                self.setting_row(
                    t!("zero-access-off"),
                    t!("zero-access-off-about"),
                    self.button(
                        format!("za-privacy-{}", a.id),
                        t!("zero-access-privacy-tab"),
                        "",
                        Action::OpenUrl(privacy),
                        false,
                        cx,
                    ),
                )
                .into_any_element(),
            ];
        };
        let c = self.colors();
        let mode = match za.mode {
            Mode::Private => t!("zero-access-mode-private"),
            Mode::Open => t!("zero-access-mode-open"),
        };
        let reading = if za.app_password {
            t!("zero-access-read-with-app-password")
        } else {
            t!("zero-access-read-sealed")
        };
        let mut rows = vec![
            self.setting_row(
                t!("zero-access-title"),
                &crate::i18n::sentences(mode, reading),
                self.button(
                    format!("za-privacy-{}", a.id),
                    t!("zero-access-privacy-tab"),
                    "",
                    Action::OpenUrl(privacy),
                    false,
                    cx,
                ),
            )
            .id(SharedString::from(format!("zero-access-{}", a.id)))
            .debug_selector(|| "account-zero-access".into())
            .into_any_element(),
        ];
        if za.app_password {
            rows.push(
                self.setting_row(
                    t!("zero-access-open-here-instead"),
                    t!("zero-access-open-here-instead-about"),
                    self.button(
                        format!("za-private-{}", a.id),
                        t!("ui-sign-in-again"),
                        "",
                        Action::Reconnect(a.id.clone()),
                        false,
                        cx,
                    ),
                )
                .into_any_element(),
            );
        } else {
            rows.push(
                self.setting(
                    t!("zero-access-app-password"),
                    t!("zero-access-app-password-about"),
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            div()
                                .id("za-app-password")
                                .debug_selector(|| "za-app-password".into())
                                .w(px(260.))
                                .max_w_full()
                                .child(field(
                                    Input::new(self.za_password_input.shown(cx)),
                                    c,
                                    false,
                                )),
                        )
                        .child(self.button(
                            format!("za-use-app-password-{}", a.id),
                            t!("zero-access-use-app-password"),
                            "",
                            Action::UsePinalAppPassword(a.id.clone()),
                            false,
                            cx,
                        )),
                )
                .into_any_element(),
            );
            rows.extend(self.pinal_sharing_rows(a, cx));
        }
        rows
    }
    /// Where a zero-access account's calendars or contacts are used here:
    /// its key, for people sharing with it to compare, and whether names
    /// are kept from the server.
    fn pinal_sharing_rows(&self, a: &Account, cx: &Context<Self>) -> Vec<AnyElement> {
        if self.backend.pinal_pim_sources(&a.id) == (false, false) {
            return Vec::new();
        }
        let mut rows = Vec::new();
        if let Some(fingerprint) = self.backend.pinal_fingerprint(&a.id) {
            rows.push(
                self.setting_row(
                    t!("zero-access-key"),
                    t!("zero-access-key-about"),
                    div()
                        .id(SharedString::from(format!("za-key-{}", a.id)))
                        .debug_selector(|| "account-za-key".into())
                        .text_size(self.ts(12.))
                        .child(fingerprint),
                )
                .into_any_element(),
            );
        }
        let on = self.backend.pinal_seals_names(&a.id);
        rows.push(
            self.switch_setting(
                t!("zero-access-seal-names"),
                t!("zero-access-seal-names-about"),
                format!("za-seal-names-{}", a.id),
                on,
                Action::PinalSealNames(a.id.clone(), !on),
                cx,
            )
            .into_any_element(),
        );
        rows
    }
    /// A setting's name, with a short caption under it when there is one.
    pub(super) fn setting_label(&self, title: &str, caption: &str) -> Div {
        let c = self.colors();
        // A phone's pages read at its size, as the list of pages does.
        let (title_size, caption_size) = (self.ts(13.), self.ts(12.));
        settings_search::noted(title, caption);
        // The setting a search result opened, shown where it is.
        let marked = self.marks_setting(title);
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .when(marked, |d| {
                d.relative()
                    .mx(px(-8.))
                    .my(px(-4.))
                    .px_2()
                    .py_1()
                    .rounded(px(radius_sm()))
                    .bg(rgba((c.accent << 8) | 0x26))
                    .debug_selector(|| "settings-marked".into())
                    .child(self.settings_mark_anchor())
            })
            .child(
                div()
                    .text_size(title_size)
                    .font_weight(FontWeight::MEDIUM)
                    .child(title.to_owned()),
            )
            .when(!caption.is_empty(), |d| {
                d.child(
                    div()
                        .text_size(caption_size)
                        .text_color(rgb(c.muted))
                        .child(caption.to_owned()),
                )
            })
    }
    /// A setting with its control below its name: for wide controls.
    pub(super) fn setting(&self, title: &str, caption: &str, control: impl IntoElement) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.setting_label(title, caption))
            .child(control)
    }
    /// A setting with its control beside its name, dropping below it when
    /// the page is too narrow.
    pub(super) fn setting_row(&self, title: &str, caption: &str, control: impl IntoElement) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_4()
            .gap_y_2()
            .child(self.setting_label(title, caption).flex_1().min_w(px(180.)))
            .child(div().flex_shrink_0().max_w_full().child(control))
    }
    /// A titled card of settings, a line between one and the next. Empty
    /// without any.
    pub(super) fn settings_group(&self, title: &str, rows: Rows) -> Div {
        let c = self.colors();
        settings_search::grouped(title, &rows.1);
        if rows.0.is_empty() {
            return div();
        }
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .when(!title.is_empty(), |d| d.child(self.section(title)))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .rounded(px(radius_lg()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.raised))
                    .children(rows.0.into_iter().enumerate().map(|(i, row)| {
                        div()
                            .min_w_0()
                            .px_4()
                            .py_3()
                            .when(i > 0, |d| d.border_t_1().border_color(rgb(c.border)))
                            .child(row)
                    })),
            )
    }
    /// A settings page: its groups one below the other, kept to a
    /// readable width.
    pub(super) fn settings_column(&self) -> Div {
        div().w_full().max_w(px(720.)).flex().flex_col().gap_6()
    }
    /// A view's settings opened from its gear (Calendar's, Contacts'): a
    /// page of their own in the view, laid out as a Settings page opened
    /// from another is (Workspaces' each), with the way back above its
    /// title. A phone's bar has its own Back (`mobile_app_view_back`).
    pub(super) fn view_settings_page(
        &self,
        back: (&'static str, &str, Action),
        heading: (&'static str, &str),
        body: AnyElement,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let (back_id, back_label, back_action) = back;
        let (heading_id, title) = heading;
        let mut column = self.settings_column();
        if !self.mobile.on {
            column = column.child(div().flex().child(self.link(
                back_id,
                &format!("‹ {back_label}"),
                back_action,
                cx,
            )));
        }
        column
            .child(
                div()
                    .id(heading_id)
                    .debug_selector(move || heading_id.into())
                    .role(Role::Heading)
                    .text_size(c.ts(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title.to_owned()),
            )
            .child(body)
            .into_any_element()
    }
    /// A setting turned on and off with a switch beside its description.
    pub(super) fn switch_setting(
        &self,
        title: &str,
        caption: &str,
        id: String,
        on: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Div {
        div()
            .flex()
            .items_center()
            .gap_4()
            // Wraps the caption instead of pushing the switch out.
            .child(self.setting_label(title, caption).flex_1().min_w_0())
            .child({
                let selector = id.clone();
                self.switch(id, on, action, cx)
                    .aria_label(title.to_owned())
                    .when(!caption.is_empty(), |s| {
                        s.aria_description(caption.to_owned())
                    })
                    .debug_selector(move || selector)
            })
    }
    /// How much of the account's server storage is used, where it has a quota.
    pub(super) fn storage(&self, a: &Account) -> Stateful<Div> {
        let c = self.colors();
        let size = |kib: u64| {
            let bytes = kib as f64 * 1024.0;
            if bytes >= 1024.0 * 1024.0 * 1024.0 {
                t!(
                    "settings-gb",
                    size = crate::i18n::decimal(bytes / (1024.0 * 1024.0 * 1024.0), 1)
                )
            } else {
                t!(
                    "settings-mb",
                    size = format!("{:.0}", bytes / (1024.0 * 1024.0))
                )
            }
        };
        let (text, share) = match self.quotas.get(&a.id) {
            None => (t!("settings-checking-with-the-server").to_owned(), None),
            Some(None) => (
                t!("settings-the-server-doesnt-limit-this-mailboxs").to_owned(),
                None,
            ),
            Some(Some(q)) if q.limit_kib == 0 => {
                (t!("settings-used", used = size(q.used_kib)), None)
            }
            Some(Some(q)) => {
                let share = (q.used_kib as f64 / q.limit_kib as f64).clamp(0., 1.);
                (
                    t!(
                        "settings-of-used",
                        used = size(q.used_kib),
                        limit = size(q.limit_kib),
                        percent = format!("{:.0}", share * 100.)
                    ),
                    Some(share),
                )
            }
        };
        div()
            .id("account-storage")
            .debug_selector(|| "account-storage".into())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(text),
            )
            .when_some(share, |d, share| {
                d.child(
                    div()
                        .h(px(6.))
                        .max_w(px(320.))
                        .rounded_full()
                        .bg(rgb(c.border))
                        .child(
                            div()
                                .h_full()
                                .w(relative(share as f32))
                                .rounded_full()
                                .bg(rgb(if share > 0.9 { c.danger } else { c.accent })),
                        ),
                )
            })
    }
    pub(super) fn section(&self, title: &str) -> Div {
        let c = self.colors();
        div()
            .px_1()
            .text_size(c.ts(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(c.muted))
            .child(title.to_uppercase())
    }
    pub(super) fn settings_nav(
        &self,
        id: String,
        label: String,
        lead: AnyElement,
        page: Page,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        // A workspace's page is within Workspaces.
        let active = self.page == page
            || (page == Page::Workspaces && matches!(self.page, Page::Workspace(_)));
        let selector = id.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .role(Role::Tab)
            .aria_label(label.clone())
            .aria_selected(active)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .max_w(px(180.))
            .h(px(32.))
            .flex_shrink_0()
            .px_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .text_size(c.ts(13.))
            .when(active, |d| d.bg(rgb(c.soft)).text_color(rgb(c.text)))
            .when(!active, |d| {
                d.text_color(rgb(c.muted))
                    .hover(move |s| s.bg(rgb(c.surface)).text_color(rgb(c.text)))
            })
            .child(lead)
            .child(div().flex_1().min_w_0().truncate().child(label))
            .on_click(cx.listener(move |this, _, w, cx| {
                this.handle(Action::SettingsPage(page.clone()), w, cx)
            }))
    }
    /// The corners of its frame that Settings, below the header, reaches:
    /// GPUI clips children only to rectangles, so what paints a background
    /// there rounds it itself.
    fn settings_corners(&self, window: &Window) -> Corners<Pixels> {
        let corners = if !self.status.is_empty() {
            // A line of its own is under it.
            Corners::default()
        } else if self.settings_place == SettingsPlace::Window {
            window::window_corners(window)
        } else {
            // Inside the dialog's outline.
            Corners::all(px((radius_xl() - 1.).max(0.)))
        };
        Corners {
            top_left: px(0.),
            top_right: px(0.),
            ..corners
        }
    }
    pub(super) fn settings_modal(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let corners = self.settings_corners(window);
        let narrow = window::content_size(window).width < px(700.);
        let mut nav = div()
            .id("settings-nav")
            .role(Role::TabList)
            .aria_label(t!("settings-settings"))
            .debug_selector(|| "settings-nav".into())
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_3()
            .flex()
            .flex_col()
            .gap(px(2.))
            .when(narrow, |d| {
                d.flex_none()
                    .h(px(56.))
                    .min_w_0()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .overflow_y_hidden()
                    .overflow_x_scroll()
            })
            .child(self.settings_nav(
                "settings-general".into(),
                t!("settings-general").into(),
                icon_el("settings", 15., c.muted).into_any_element(),
                Page::General,
                cx,
            ))
            .child(self.settings_nav(
                "settings-appearance".into(),
                t!("settings-appearance").into(),
                icon_el("palette", 15., c.muted).into_any_element(),
                Page::Appearance,
                cx,
            ))
            .child(self.settings_nav(
                "settings-reading".into(),
                t!("settings-reading").into(),
                icon_el("mail", 15., c.muted).into_any_element(),
                Page::Reading,
                cx,
            ))
            .child(self.settings_nav(
                "settings-composing".into(),
                t!("settings-composing").into(),
                icon_el("compose", 15., c.muted).into_any_element(),
                Page::Composing,
                cx,
            ))
            .child(self.settings_nav(
                "settings-forwarding".into(),
                t!("settings-forwarding").into(),
                icon_el("alias", 15., c.muted).into_any_element(),
                Page::Forwarding,
                cx,
            ))
            .child(self.settings_nav(
                "settings-contacts".into(),
                t!("settings-contacts").into(),
                icon_el("contact", 15., c.muted).into_any_element(),
                Page::Contacts,
                cx,
            ))
            .child(self.settings_nav(
                "settings-calendar".into(),
                t!("settings-calendar").into(),
                icon_el("calendar", 15., c.muted).into_any_element(),
                Page::Calendar,
                cx,
            ))
            .child(self.settings_nav(
                "settings-encryption".into(),
                t!("settings-encryption").into(),
                icon_el("lock", 15., c.muted).into_any_element(),
                Page::Encryption,
                cx,
            ))
            .child(self.settings_nav(
                "settings-privacy".into(),
                t!("settings-privacy").into(),
                icon_el("shield", 15., c.muted).into_any_element(),
                Page::Privacy,
                cx,
            ))
            .child(self.settings_nav(
                "settings-network".into(),
                t!("settings-network").into(),
                icon_el("globe", 15., c.muted).into_any_element(),
                Page::Network,
                cx,
            ))
            .child(self.settings_nav(
                "settings-translation".into(),
                t!("translate-translation").into(),
                icon_el("languages", 15., c.muted).into_any_element(),
                Page::Translation,
                cx,
            ))
            .child(self.settings_nav(
                "settings-local-ai".into(),
                t!("settings-local-ai").into(),
                icon_el("sparkle", 15., c.muted).into_any_element(),
                Page::LocalAi,
                cx,
            ))
            .child(self.settings_nav(
                "settings-organizing".into(),
                t!("settings-rules-layout").into(),
                icon_el("filter", 15., c.muted).into_any_element(),
                Page::Organizing,
                cx,
            ))
            .child(self.settings_nav(
                "settings-inbox-control".into(),
                t!("settings-inbox-control").into(),
                icon_el("vip", 15., c.muted).into_any_element(),
                Page::InboxControl,
                cx,
            ))
            .child(self.settings_nav(
                "settings-workspaces".into(),
                t!("settings-workspaces").into(),
                icon_el("workspace", 15., c.muted).into_any_element(),
                Page::Workspaces,
                cx,
            ))
            .child(self.settings_nav(
                "settings-backup".into(),
                t!("settings-backup-sync").into(),
                icon_el("cloud", 15., c.muted).into_any_element(),
                Page::Backup,
                cx,
            ))
            .child(self.settings_nav(
                "settings-storage".into(),
                t!("storage-title").into(),
                icon_el("archive", 15., c.muted).into_any_element(),
                Page::Storage,
                cx,
            ))
            .when(
                crate::manage::backend::dav_server::AVAILABLE
                    || crate::manage::backend::ios_bridge::AVAILABLE,
                |nav| {
                    nav.child(self.settings_nav(
                        "settings-connected-apps".into(),
                        t!("dav-server-title").into(),
                        icon_el("link", 15., c.muted).into_any_element(),
                        Page::ConnectedApps,
                        cx,
                    ))
                },
            )
            .when(self.shows_shortcuts(), |nav| {
                nav.child(self.settings_nav(
                    "settings-shortcuts".into(),
                    t!("settings-keyboard-shortcuts").into(),
                    icon_el("keyboard", 15., c.muted).into_any_element(),
                    Page::Shortcuts,
                    cx,
                ))
            })
            // Last of the options: for developers and bug reports.
            .child(self.settings_nav(
                "settings-developer".into(),
                t!("developer-title").into(),
                icon_el("code", 15., c.muted).into_any_element(),
                Page::Developer,
                cx,
            ))
            .when(!narrow, |nav| {
                nav.child(
                    div()
                        .mt_3()
                        .mb_1()
                        .px_2()
                        .text_size(c.ts(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(c.muted))
                        .child(t!("settings-mailboxes-heading")),
                )
            });
        // In the order the sidebar shows them, as the person arranged it.
        for (i, a) in tree::sidebar_ordered(&self.tree, &self.accounts) {
            nav = nav.child(self.settings_nav(
                format!("settings-account-{}", a.id),
                a.label().to_owned(),
                self.account_avatar(a, i, 20.),
                Page::Account(a.id.clone()),
                cx,
            ));
        }
        nav = nav.child(
            div()
                .id("settings-add-account")
                .flex_shrink_0()
                .h(px(32.))
                .px_2()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(radius_sm()))
                .cursor_pointer()
                .text_size(c.ts(13.))
                .text_color(rgb(c.muted))
                .hover(move |s| s.bg(rgb(c.surface)).text_color(rgb(c.text)))
                .child(icon_el("plus", 15., c.muted))
                .child(t!("settings-add-account"))
                .on_click(cx.listener(|this, _, w, cx| this.handle(Action::Connect, w, cx))),
        );
        // The reverse aliases subpage scrolls on its own, in place of
        // Forwarding, whose scroll is kept for coming back.
        let sub = matches!(self.page, Page::Forwarding)
            .then(|| self.reverse_page(cx))
            .flatten();
        let page = if self.settings_find.searching(cx) {
            (
                self.settings_results(cx),
                &self.settings_scroll,
                "settings-search-page",
            )
        } else if let Some(sub) = sub {
            (sub, &self.fwd_reverse_scroll, "reverse-page")
        } else {
            (
                self.settings_body(cx),
                &self.settings_scroll,
                "settings-page",
            )
        };
        let (page, scroll, page_id) = page;
        // The search field stays above the pages as they scroll.
        let nav = div()
            .w(px(210.))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .flex()
            .flex_col()
            .rounded_bl(corners.bottom_left)
            .bg(rgb(c.bg))
            .border_r_1()
            .border_color(rgb(c.border))
            // Above the page, away from the corners.
            .when(narrow, |d| {
                d.w_full()
                    .h_auto()
                    .rounded_bl(px(0.))
                    .border_r_0()
                    .border_b_1()
            })
            .child(
                div()
                    .px_3()
                    .pt_3()
                    .when(narrow, |d| d.pb_0())
                    .child(self.settings_search_field(cx)),
            )
            .child(nav);
        div()
            .size_full()
            .min_h_0()
            .relative()
            .flex()
            .when(narrow, |d| d.flex_col())
            .child(nav)
            .child(
                div()
                    .id(page_id)
                    .track_scroll(scroll)
                    .debug_selector(move || page_id.into())
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_y_scroll()
                    .p_6()
                    .when(narrow, |d| d.p_4())
                    .child(page)
                    .map(|page| super::panes::scroll_frame(page, scroll)),
            )
            .when_some(self.presets_for.as_deref(), |d, id| {
                d.child(self.presets_sheet(id, corners, cx))
            })
            .when_some(self.model_confirm.as_deref(), |d, id| {
                d.child(self.delete_model_sheet(id, corners, cx))
            })
            .when(self.theme_editor.is_some(), |d| {
                d.child(self.theme_editor_sheet(corners, cx))
            })
            .into_any_element()
    }
    pub(super) fn general_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        // Offered once Picacho has more than one language.
        let language = (crate::i18n::languages().len() > 1).then(|| {
            let chosen = self
                .backend
                .store
                .preference(crate::i18n::PREFERENCE)
                .unwrap_or_default();
            let choices = std::iter::once((
                t!("settings-language-automatic").to_owned(),
                Action::SetLanguage(String::new()),
                chosen.is_empty(),
            ))
            .chain(crate::i18n::languages().iter().map(|(code, name)| {
                (
                    language_choice(code, name),
                    Action::SetLanguage((*code).to_owned()),
                    chosen == *code,
                )
            }))
            .collect();
            let outgoing = self
                .backend
                .store
                .preference(crate::i18n::OUTGOING_PREFERENCE)
                .unwrap_or_default();
            let outgoing_choices = std::iter::once((
                t!("settings-outgoing-language-same").to_owned(),
                Action::SetOutgoingLanguage(String::new()),
                outgoing.is_empty(),
            ))
            .chain(crate::i18n::languages().iter().map(|(code, name)| {
                (
                    language_choice(code, name),
                    Action::SetOutgoingLanguage((*code).to_owned()),
                    outgoing == *code,
                )
            }))
            .collect();
            let direction = crate::i18n::direction_choice();
            let direction_choices = [
                ("", t!("settings-language-automatic")),
                ("ltr", t!("settings-layout-direction-ltr")),
                ("rtl", t!("settings-layout-direction-rtl")),
            ]
            .into_iter()
            .map(|(code, label)| {
                (
                    label.to_owned(),
                    Action::SetLayoutDirection(code.to_owned()),
                    direction == code,
                )
            })
            .collect();
            Rows::new()
                .row(self.setting(
                    t!("settings-language"),
                    "",
                    self.dropdown("language", choices, cx),
                ))
                .row(self.setting(
                    t!("settings-layout-direction"),
                    t!("settings-layout-direction-caption"),
                    self.segmented("layout-direction", direction_choices, cx),
                ))
                .row(self.setting(
                    t!("settings-outgoing-language"),
                    t!("settings-outgoing-language-caption"),
                    self.dropdown("outgoing-language", outgoing_choices, cx),
                ))
        });
        let all_mail = self
            .switch(
                "all-mail".into(),
                self.all_mail,
                Action::SetAllMail(!self.all_mail),
                cx,
            )
            .debug_selector(|| "all-mail".into());
        self.settings_column()
            .when_some(language, |d, rows| {
                d.child(self.settings_group(t!("settings-language"), rows))
            })
            .child(self.settings_group(
                t!("settings-mailboxes"),
                Rows::new().row(self.toggle_row(
                    t!("settings-all-accounts"),
                    t!("settings-with-more-than-one-account-list"),
                    all_mail,
                )),
            ))
            // A phone shows them covering the screen.
            .when(!self.mobile.on, |d| {
                use super::item_editors::{ItemAction, ItemOpen};
                let editors = self
                    .segmented(
                        "item-editors-open",
                        ItemOpen::ALL
                            .into_iter()
                            .map(|o| {
                                (
                                    o.label().to_owned(),
                                    Action::Items(ItemAction::SetOpen(o)),
                                    self.item_editors.open == o,
                                )
                            })
                            .collect(),
                        cx,
                    )
                    .max_w(px(420.));
                d.child(self.settings_group(
                    t!("item-editors-group"),
                    Rows::new().row(self.setting(
                        t!("item-editors-setting"),
                        t!("item-editors-setting-caption"),
                        editors,
                    )),
                ))
            })
            .child(self.settings_group(t!("settings-background"), self.background_settings(cx)))
            // A phone lists About in Settings' own list instead.
            .when(!self.mobile.on, |d| {
                let is_default = self.find.default_mail_app == Some(true);
                let default_label = if cfg!(windows) {
                    if is_default {
                        t!("settings-manage-in-default-apps")
                    } else {
                        t!("settings-open-default-apps")
                    }
                } else if cfg!(target_os = "macos") {
                    t!("settings-choose-default-email-reader")
                } else if is_default {
                    t!("settings-reapply-as-default-email-app")
                } else {
                    t!("settings-set-as-default-email-app")
                };
                d.child(
                    self.settings_group(
                        "Picacho",
                        Rows::new()
                            .row(self.setting_row(
                                t!("settings-default-email-app"),
                                if is_default {
                                    t!("settings-picacho-is-currently-your-default-email")
                                } else {
                                    ""
                                },
                                self.button(
                                    "set-default-app",
                                    default_label,
                                    if is_default { "check" } else { "external" },
                                    Action::Tools(super::tools::ToolAction::SetDefaultApp),
                                    !is_default,
                                    cx,
                                ),
                            ))
                            .row(
                                div()
                                    .id("open-about")
                                    .debug_selector(|| "open-about".into())
                                    .role(Role::Button)
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.8))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(c.ts(13.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(t!("settings-about-picacho")),
                                    )
                                    .child(icon_el("chevron-right", 14., c.muted))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.handle(Action::About, w, cx)
                                    })),
                            ),
                    ),
                )
            })
            .into_any_element()
    }
    /// Whether the open settings page lists an account's mail errors: only
    /// that account's own page does.
    pub(super) fn settings_page_has_errors(&self) -> bool {
        let Page::Account(id) = &self.page else {
            return false;
        };
        self.accounts.iter().any(|a| &a.id == id)
            && self
                .account_issues
                .get(id)
                .is_some_and(|issues| !issues.is_empty())
    }
    fn account_error_details(&self, a: &Account, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let mut issues: Vec<_> = self
            .account_issues
            .get(&a.id)
            .into_iter()
            .flat_map(|issues| issues.iter())
            .collect();
        issues.sort_by(|(left_source, left), (right_source, right)| {
            right
                .occurred_at
                .cmp(&left.occurred_at)
                .then_with(|| left_source.label().cmp(right_source.label()))
        });
        let busy =
            self.retrying.contains(&a.id) || self.sync_requests.iter().any(|(id, _)| id == &a.id);
        // Red for a sign-in problem; otherwise yellow warnings.
        let critical = self.issues_critical(&a.id);
        let sign_in = issues.iter().any(|(_, issue)| issue.access.is_some());
        let tone = if critical { c.danger } else { c.warning };
        div()
            .id("account-error-details")
            .debug_selector(|| "account-error-details".into())
            .w_full()
            .min_w_0()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(tone))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(13.))
                    .text_color(rgb(tone))
                    .child(icon_el("warning", 16., tone))
                    .child(if critical {
                        t!("settings-mailbox-needs-attention")
                    } else {
                        t!("settings-something-didnt-work")
                    }),
            )
            .children(issues.into_iter().map(|(source, issue)| {
                let label = match source {
                    IssueSource::Sync(mailbox) => format!("{} · {mailbox}", source.label()),
                    _ => source.label().into(),
                };
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_size(c.ts(12.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(label))
                    .child(
                        div()
                            .text_color(rgb(c.muted))
                            .child(date_full(issue.occurred_at)),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("issue-{}", source.label())))
                            .w_full()
                            .overflow_x_hidden()
                            .child(issue.details.clone()),
                    )
                    .child(div().text_color(rgb(c.muted)).child(issue.guidance(source)))
                    .when(!issue.critical(), |d| {
                        d.child(
                            div().flex().child(
                                self.button(
                                    format!("dismiss-issue-{}", source.label()),
                                    t!("settings-dismiss"),
                                    "",
                                    Action::DismissIssue(a.id.clone(), source.clone()),
                                    false,
                                    cx,
                                )
                                .h(px(28.)),
                            ),
                        )
                    })
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        self.button(
                            "account-retry",
                            if busy {
                                t!("settings-checking")
                            } else {
                                t!("settings-try-again")
                            },
                            "refresh",
                            Action::RetryAccount(a.id.clone()),
                            false,
                            cx,
                        )
                        .when(busy, |d| d.opacity(0.6)),
                    )
                    // Signing in again fixes sign-in problems, not warnings
                    // or push registrations.
                    .when(sign_in, |d| {
                        d.child(self.button(
                            "account-reconnect",
                            t!("settings-sign-in-again"),
                            "",
                            Action::Reconnect(a.id.clone()),
                            false,
                            cx,
                        ))
                    }),
            )
            .into_any_element()
    }
    pub(super) fn reading_page(&self, cx: &Context<Self>) -> AnyElement {
        let options = self.reading_defaults;
        let html = self
            .switch(
                "default-html".into(),
                options.html,
                Action::SetReadingDefaults(ReadingOptions {
                    html: !options.html,
                    ..options
                }),
                cx,
            )
            .debug_selector(|| "default-html".into());
        let remote = self
            .switch(
                "default-remote".into(),
                options.block_remote,
                Action::SetReadingDefaults(ReadingOptions {
                    block_remote: !options.block_remote,
                    ..options
                }),
                cx,
            )
            .debug_selector(|| "default-remote".into());
        let theme = self
            .segmented(
                "default-theme",
                [
                    (t!("settings-light"), EmailTheme::Light),
                    (t!("settings-dark"), EmailTheme::Dark),
                    (t!("settings-match-app"), EmailTheme::App),
                ]
                .into_iter()
                .map(|(label, theme)| {
                    (
                        label.to_string(),
                        Action::SetReadingDefaults(ReadingOptions { theme, ..options }),
                        options.theme == theme,
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(300.));
        let clean = self
            .switch(
                "clean-links".into(),
                self.clean_links,
                Action::SetCleanLinks(!self.clean_links),
                cx,
            )
            .debug_selector(|| "clean-links".into());
        let thread_tree = self
            .switch(
                "thread-tree".into(),
                self.thread_tree,
                Action::SetThreadTree(!self.thread_tree),
                cx,
            )
            .debug_selector(|| "thread-tree".into());
        // Only with a proxy set for the system (or the setting already on):
        // through one, remote content isn't fetched unless the proxy refuses
        // the local network itself (`public_net::proxy_filters_egress`).
        // Tor refuses the local network itself (Settings → Network).
        let tor = crate::sync::proxy::filters_egress();
        let fixed = crate::sync::public_net::proxy_filters_egress_fixed() || tor;
        let proxy = (crate::sync::public_net::proxy_configured()
            || self.proxy_blocks_local
            || fixed)
            .then(|| {
                self.switch(
                    "proxy-blocks-local".into(),
                    self.proxy_blocks_local || fixed,
                    Action::SetProxyBlocksLocalNetwork(!self.proxy_blocks_local),
                    cx,
                )
                .when(fixed, |d| d.opacity(0.6))
                .debug_selector(|| "proxy-blocks-local".into())
            });
        let mut rows = Rows::new()
            .row(self.toggle_row(t!("settings-render-html"), "", html))
            .row(self.setting_row(t!("settings-email-colors"), "", theme))
            .row(self.toggle_row(
                t!("settings-block-remote-content"),
                t!("settings-prevent-images-stylesheets-and-fonts-from"),
                remote,
            ));
        // Whose mail loads it anyway, while it's blocked.
        rows = self.shown_with(
            rows,
            options.block_remote || !self.remote_senders.is_empty(),
            t!("settings-block-remote-content"),
            |rows| rows.row(self.remote_sender_setting(cx)),
        );
        if let Some(proxy) = proxy {
            rows = rows.row(self.toggle_row(
                t!("settings-proxy-blocks-local-network"),
                if tor {
                    t!("settings-proxy-blocks-local-network-tor")
                } else if fixed {
                    t!("settings-proxy-blocks-local-network-set-by-environment")
                } else {
                    t!("settings-proxy-blocks-local-network-explained")
                },
                proxy,
            ));
        }
        self.settings_column()
            .child(self.settings_group(
                t!("settings-reading"),
                rows.row(self.toggle_row(
                    t!("settings-remove-tracking-from-links"),
                    t!("settings-take-campaign-and-click-identifiers-such"),
                    clean,
                )),
            ))
            // Phones warn before opening a link; desktops show its address
            // on hover instead.
            .when(self.mobile.on, |d| {
                d.child(self.settings_group(t!("settings-links"), self.link_warning_settings(cx)))
            })
            // What never loads, remote content allowed or not.
            .child(self.settings_group(
                t!("reading-choices-trackers"),
                Rows::new().row(self.tracker_setting(cx)),
            ))
            // Senders who could pass for someone else (`impersonation`).
            .child(self.settings_group(
                t!("settings-senders"),
                self.sender_warning_rows(Rows::new(), cx),
            ))
            .child(self.settings_group(
                t!("settings-conversations"),
                Rows::new().row(self.toggle_row(
                    t!("settings-thread-tree"),
                    t!("settings-thread-tree-explained"),
                    thread_tree,
                )),
            ))
            .child(self.settings_group(t!("read-aloud-settings"), self.read_aloud_settings(cx)))
            .into_any_element()
    }
    /// Warn before opening links, and the sites trusted not to (phones).
    fn link_warning_settings(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let warn = self
            .switch(
                "link-warnings".into(),
                self.links.warn,
                Action::SetLinkWarnings(!self.links.warn),
                cx,
            )
            .debug_selector(|| "link-warnings".into());
        let trusted = &self.links.trusted;
        Rows::new()
            .row(self.toggle_row(t!("settings-warn-before-opening-links"), "", warn))
            .map(|rows| {
                let parent = t!("settings-warn-before-opening-links");
                self.shown_with(rows, self.links.warn, parent, |d| {
                    d.row(
                        self.setting(
                            t!("settings-trusted-sites"),
                            if trusted.is_empty() {
                                t!("settings-links-to-sites-you-trust-open")
                            } else {
                                ""
                            },
                            div().flex().flex_col().gap_2().children(
                                trusted.iter().enumerate().map(|(i, site)| {
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .child(icon_el("shield", 16., c.muted))
                                        .child(
                                            div().flex_1().min_w_0().truncate().child(site.clone()),
                                        )
                                        .child(self.button(
                                            format!("untrust-site-{i}"),
                                            t!("settings-remove"),
                                            "",
                                            Action::UntrustSite(site.clone()),
                                            false,
                                            cx,
                                        ))
                                }),
                            ),
                        ),
                    )
                })
            })
    }
    pub(super) fn composing_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let o = self.compose_options.clone();
        let set = |change: &dyn Fn(&mut ComposeOptions)| {
            let mut next = o.clone();
            change(&mut next);
            Action::SetComposeOptions(Box::new(next))
        };
        let replies = self
            .segmented(
                "reply-placement",
                vec![
                    (
                        t!("settings-below-the-message").into(),
                        set(&|o| o.reply_placement = ReplyPlacement::Inline),
                        o.reply_placement == ReplyPlacement::Inline,
                    ),
                    (
                        t!("settings-in-a-compose-window").into(),
                        set(&|o| o.reply_placement = ReplyPlacement::Window),
                        o.reply_placement == ReplyPlacement::Window,
                    ),
                ],
                cx,
            )
            .max_w(px(380.));
        let open_in = self
            .segmented(
                "compose-open",
                [
                    (t!("settings-floating-panel"), ComposeOpen::Floating),
                    (t!("settings-full-size"), ComposeOpen::Maximized),
                    (t!("settings-new-window"), ComposeOpen::Window),
                ]
                .into_iter()
                .map(|(label, value)| {
                    (
                        label.to_string(),
                        set(&|o| o.open_in = value),
                        o.open_in == value,
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(420.));
        let format = self
            .segmented(
                "compose-format",
                vec![
                    (
                        t!("settings-formatted").into(),
                        set(&|o| o.formatted = true),
                        o.formatted,
                    ),
                    (
                        t!("settings-plain-text").into(),
                        set(&|o| o.formatted = false),
                        !o.formatted,
                    ),
                ],
                cx,
            )
            .max_w(px(300.));
        let reply_style = self
            .segmented(
                "reply-style",
                [
                    (t!("settings-above-the-quote"), ReplyStyle::AboveQuote),
                    (t!("settings-below-the-quote"), ReplyStyle::BelowQuote),
                ]
                .into_iter()
                .map(|(label, value)| {
                    (
                        label.to_string(),
                        set(&|o| o.reply_style = value),
                        o.reply_style == value,
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(380.));
        let signature_placement = self
            .segmented(
                "signature-placement",
                [
                    (
                        t!("settings-above-the-quote"),
                        SignaturePlacement::AboveQuote,
                    ),
                    (
                        t!("settings-below-the-quote"),
                        SignaturePlacement::BelowQuote,
                    ),
                ]
                .into_iter()
                .map(|(label, value)| {
                    (
                        label.to_string(),
                        set(&|o| o.signature_placement = value),
                        o.signature_placement == value,
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(380.));
        let undo = self
            .segmented(
                "undo-send",
                [0u32, 5, 10, 20, 30]
                    .into_iter()
                    .map(|secs| {
                        (
                            if secs == 0 {
                                t!("settings-off").to_string()
                            } else {
                                format!("{secs} s")
                            },
                            set(&|o| o.undo_send_seconds = secs),
                            o.undo_send_seconds == secs,
                        )
                    })
                    .collect(),
                cx,
            )
            .max_w(px(420.));
        let large_replies = self
            .segmented(
                "confirm-reply-to",
                [0u32, 5, 10, 20, 50]
                    .into_iter()
                    .map(|count| {
                        (
                            if count == 0 {
                                t!("settings-off").to_string()
                            } else {
                                count.to_string()
                            },
                            set(&|o| o.confirm_reply_to = count),
                            o.confirm_reply_to == count,
                        )
                    })
                    .collect(),
                cx,
            )
            .max_w(px(420.));
        let pictures = self
            .segmented(
                "image-size",
                crate::manage::composing::ImageSize::ALL
                    .into_iter()
                    .map(|size| {
                        (
                            size.label().to_owned(),
                            set(&|o| o.image_size = size),
                            o.image_size == size,
                        )
                    })
                    .collect(),
                cx,
            )
            .max_w(px(420.));
        let code_theme = self.dropdown(
            "code-theme",
            crate::manage::typeset::CodeTheme::ALL
                .into_iter()
                .map(|theme| {
                    (
                        theme.label().to_owned(),
                        set(&|o| o.code_theme = theme),
                        o.code_theme == theme,
                    )
                })
                .collect(),
            cx,
        );
        let toggle = |id: &str, on: bool, change: &dyn Fn(&mut ComposeOptions)| {
            let id = id.to_string();
            let selector = id.clone();
            self.switch(id, on, set(change), cx)
                .debug_selector(move || selector)
        };
        let row = |title: &str, control: Stateful<Div>| self.toggle_row(title, "", control);
        let rules_use_organization = o.recipient_rules.iter().any(|r| {
            matches!(
                r.applies_to,
                crate::manage::compose_rules::AppliesTo::Internal
                    | crate::manage::compose_rules::AppliesTo::External
            )
        });
        self.settings_column()
            .child(
                self.settings_group(
                    t!("settings-composing"),
                    Rows::new()
                        .row(self.setting_row(t!("settings-replies"), "", replies))
                        .row(self.setting_row(t!("settings-new-messages-open"), "", open_in))
                        .row(self.setting_row(t!("settings-message-format"), "", format))
                        .row(row(
                            t!("settings-reply-to-everyone-by-default"),
                            toggle("default-reply-all", o.default_reply_all, &|o| {
                                o.default_reply_all = !o.default_reply_all
                            }),
                        ))
                        .row(row(
                            t!("settings-include-the-original-message"),
                            toggle("quote-original", o.quote_original, &|o| {
                                o.quote_original = !o.quote_original
                            }),
                        ))
                        .row(self.setting_row(
                            t!("settings-write-replies"),
                            t!("settings-write-replies-caption"),
                            reply_style,
                        ))
                        .row(row(
                            t!("settings-paste-with-formatting"),
                            toggle("paste-formatted", o.paste_formatted, &|o| {
                                o.paste_formatted = !o.paste_formatted
                            }),
                        ))
                        .row(row(
                            t!("settings-check-spelling"),
                            toggle("spellcheck", o.spellcheck, &|o| {
                                o.spellcheck = !o.spellcheck
                            }),
                        ))
                        .row(self.toggle_row(
                            t!("settings-markdown-shortcuts"),
                            t!("settings-markdown-shortcuts-caption"),
                            toggle("markdown-shortcuts", o.markdown_shortcuts, &|o| {
                                o.markdown_shortcuts = !o.markdown_shortcuts
                            }),
                        )),
                ),
            )
            .child(
                self.settings_group(
                    t!("settings-code-and-math"),
                    Rows::new()
                        .row(self.toggle_row(
                            t!("settings-highlight-code"),
                            t!("settings-highlight-code-caption"),
                            toggle("highlight-code", o.highlight_code, &|o| {
                                o.highlight_code = !o.highlight_code
                            }),
                        ))
                        .map(|rows| {
                            let parent = t!("settings-highlight-code");
                            self.shown_with(rows, o.highlight_code, parent, |rows| {
                                rows.row(self.setting_row(
                                    t!("settings-code-colors"),
                                    "",
                                    code_theme,
                                ))
                            })
                        })
                        .row(self.toggle_row(
                            t!("settings-render-math"),
                            t!("settings-render-math-caption"),
                            toggle("render-math", o.render_math, &|o| {
                                o.render_math = !o.render_math
                            }),
                        )),
                ),
            )
            .child(
                self.settings_group(
                    t!("settings-sending"),
                    Rows::new()
                        .row(self.setting_row(t!("settings-undo-send"), "", undo))
                        .row(row(
                            t!("settings-attachment-reminder"),
                            toggle("attachment-reminder", o.attachment_reminder, &|o| {
                                o.attachment_reminder = !o.attachment_reminder
                            }),
                        ))
                        .row(row(
                            t!("settings-missing-subject-warning"),
                            toggle("empty-subject", o.warn_empty_subject, &|o| {
                                o.warn_empty_subject = !o.warn_empty_subject
                            }),
                        ))
                        .row(row(
                            t!("settings-external-recipients-warning"),
                            toggle("external-recipients", o.warn_external_recipients, &|o| {
                                o.warn_external_recipients = !o.warn_external_recipients
                            }),
                        ))
                        // Recipient rules for inside or outside the
                        // organization need its domains too.
                        .map(|rows| {
                            let shown = o.warn_external_recipients || rules_use_organization;
                            let parent = t!("settings-external-recipients-warning");
                            self.shown_with(rows, shown, parent, |rows| {
                                rows.row(
                                    self.setting_row(
                                        t!("settings-organization-domains"),
                                        t!("settings-organization-domains-caption"),
                                        div()
                                            .id("internal-domains")
                                            .debug_selector(|| "internal-domains".into())
                                            .w(px(300.))
                                            .max_w_full()
                                            .child(field(
                                                Input::new(&self.internal_domains_input),
                                                c,
                                                false,
                                            )),
                                    ),
                                )
                            })
                        })
                        .row(self.setting_row(
                            t!("settings-confirm-large-replies"),
                            t!("settings-confirm-large-replies-caption"),
                            large_replies,
                        ))
                        .row(self.setting_row(
                            t!("settings-send-pictures-at"),
                            t!("settings-send-pictures-at-caption"),
                            pictures,
                        ))
                        .row(self.toggle_row(
                            t!("settings-strip-picture-details"),
                            t!("settings-strip-picture-details-caption"),
                            toggle("strip-picture-details", o.strip_picture_details, &|o| {
                                o.strip_picture_details = !o.strip_picture_details
                            }),
                        )),
                ),
            )
            .child(self.settings_group(t!("settings-large-attachments"), self.cloud_settings(cx)))
            .child(self.settings_group(t!("team-settings-group"), self.team_settings()))
            .child(
                self.settings_group(
                    t!("settings-signature"),
                    Rows::new()
                        .row(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .children(self.signature_chooser(cx))
                                .child(
                                    div()
                                        .id("signature")
                                        .debug_selector(|| "signature".into())
                                        .h(px(110.))
                                        .child(
                                            textarea_field(
                                                Textarea::new(&self.signature_input),
                                                c,
                                                false,
                                            )
                                            .h_full(),
                                        ),
                                )
                                .child(div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(
                                    t!("settings-markdown-bold-links-https-pictures-https"),
                                )),
                        )
                        .row(row(
                            t!("settings-sign-replies-and-forwards"),
                            toggle("signature-replies", o.signature_on_replies, &|o| {
                                o.signature_on_replies = !o.signature_on_replies
                            }),
                        ))
                        .row(self.setting_row(
                            t!("settings-signature-in-replies"),
                            t!("settings-signature-in-replies-caption"),
                            signature_placement,
                        ))
                        .row(self.toggle_row(
                            t!("settings-signature-separator"),
                            t!("settings-signature-separator-caption"),
                            toggle("signature-delimiter", o.signature_delimiter, &|o| {
                                o.signature_delimiter = !o.signature_delimiter
                            }),
                        )),
                ),
            )
            .child(self.settings_group(
                t!("recipient-rules-title"),
                self.recipient_rules_settings(cx),
            ))
            .child(self.settings_group(t!("templates-templates"), self.templates_settings(cx)))
            .child(self.settings_group(t!("templates-snippets"), self.snippets_settings(cx)))
            .into_any_element()
    }
    pub(super) fn account_page(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let a = &self.accounts[index];
        let sync = a.sync;
        let set = |next: SyncSettings| Action::SetSync(a.id.clone(), next);
        let auth = if a.service == Service::Pinal {
            t!("settings-signed-in-with-pinal")
        } else if a.oauth {
            t!("settings-browser-sign-in")
        } else {
            a.service.password_label()
        };
        let text_field = |id: &'static str, input: &Entity<InputState>| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .w(px(260.))
                .max_w_full()
                .child(field(Input::new(input), c, false))
        };
        let choices =
            |id: String, options: Vec<(String, Action, bool)>| self.segmented(&id, options, cx);

        // Its picture, name and address, with the picture changed from here.
        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_4()
            .child(
                div()
                    .id(SharedString::from(format!("avatar-picker-{}", a.id)))
                    .debug_selector(|| "avatar-picker".into())
                    .flex_shrink_0()
                    .rounded_full()
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.85))
                    .child(self.account_avatar(a, index, 56.))
                    .tooltip(|w, cx| Tooltip::new(t!("settings-change-picture")).build(w, cx))
                    .on_click({
                        let id = a.id.clone();
                        cx.listener(move |this, _, w, cx| {
                            this.handle(Action::AvatarMenu(id.clone()), w, cx)
                        })
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(160.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(c.ts(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(a.label().to_owned()),
                    )
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .truncate()
                            .child(if a.gmail_api() {
                                format!("{} · {} · Gmail API · {auth}", a.email, a.service_label())
                            } else if a.graph() {
                                format!(
                                    "{} · {} · Microsoft Graph · {auth}",
                                    a.email,
                                    a.service_label()
                                )
                            } else {
                                format!("{} · {} · {auth}", a.email, a.service_label())
                            }),
                    ),
            )
            .child(
                self.button(
                    format!("choose-avatar-{}", a.id),
                    t!("settings-change-picture-2"),
                    "chevron-down",
                    Action::AvatarMenu(a.id.clone()),
                    false,
                    cx,
                )
                .flex_row_reverse()
                .border_1()
                .border_color(rgb(c.border)),
            );

        // Its name here, how it signs in and what it's encrypted with.
        let account = Rows::new()
            .row(self.setting_row(
                t!("settings-nickname"),
                "",
                text_field("account-nickname", &self.nickname_input),
            ))
            .when(!a.oauth && a.service != Service::Pinal, |rows| {
                rows.row(self.setting_row(
                    t!("settings-sign-in-name"),
                    "",
                    text_field("account-login", &self.login_input),
                ))
            })
            // SASL's authorization identity: IMAP and POP3 accounts reaching a
            // shared mailbox with their own sign-in.
            .when(
                matches!(a.provider, Provider::Imap | Provider::Pop3)
                    && a.service != Service::Pinal,
                |rows| {
                    rows.row(self.setting_row(
                        t!("settings-act-as"),
                        t!("settings-act-as-about"),
                        text_field("account-act-as", &self.act_as_input),
                    ))
                },
            )
            // Gmail and Outlook: their own API instead of IMAP, switched
            // with a sign-in in the browser.
            .when(
                matches!(a.provider, Provider::Gmail | Provider::Outlook)
                    && a.oauth
                    && a.sso.is_none(),
                |rows| {
                    let (title, about) = if a.provider == Provider::Gmail {
                        (
                            t!("ui-use-the-gmail-api"),
                            t!("settings-switching-signs-in-again"),
                        )
                    } else {
                        (
                            t!("ui-use-microsoft-graph"),
                            t!("settings-switching-signs-in-again"),
                        )
                    };
                    rows.row(self.switch_setting(
                        title,
                        about,
                        format!("api-{}", a.id),
                        a.api,
                        Action::ToggleApi(a.id.clone()),
                        cx,
                    ))
                },
            )
            .when_some(a.sso.as_ref(), |rows, sso| {
                rows.row(
                    self.setting_label(
                        t!("settings-single-sign-on"),
                        &t!(
                            "settings-signed-in-through-in-the-browser",
                            issuer = sso.issuer
                        ),
                    )
                    .id(SharedString::from(format!("sso-{}", a.id)))
                    .debug_selector(|| "account-sso".into()),
                )
            })
            // Zero-access Pinal Mail: its mode (switched only at Pinal),
            // and how Picacho reads it.
            .rows(self.zero_access_rows(a, cx))
            .when(
                matches!(a.provider, Provider::Imap | Provider::Pop3 | Provider::Ews)
                    && !a.oauth
                    && a.service != Service::Pinal
                    && !cfg!(any(target_os = "android", target_os = "ios")),
                |rows| {
                    rows.row(self.switch_setting(
                        t!("settings-sign-in-with-kerberos"),
                        "",
                        format!("kerberos-{}", a.id),
                        a.kerberos,
                        Action::ToggleKerberos(a.id.clone()),
                        cx,
                    ))
                },
            )
            .when(Self::takes_client_certificate(a), |rows| {
                rows.row(self.client_certificate_setting(a, cx))
            })
            .when(
                a.provider == Provider::Ews && !a.oauth && !a.kerberos && a.sso.is_none(),
                |rows| {
                    rows.row(self.switch_setting(
                        t!("settings-allow-basic-sign-in"),
                        t!("settings-basic-sign-in-sends-your-password"),
                        format!("ews-basic-{}", a.id),
                        a.ews_basic,
                        Action::ToggleEwsBasic(a.id.clone()),
                        cx,
                    ))
                },
            )
            .when(self.encrypted.contains(&a.id), |rows| {
                let locked = self.locked.contains(&a.id);
                rows.row(self.setting_row(
                    t!("settings-zero-access-encryption"),
                    if locked {
                        t!("settings-your-mail-is-stored-encrypted-open")
                    } else {
                        ""
                    },
                    if locked {
                        div().into_any_element()
                    } else {
                        self.button(
                            format!("lock-{}", a.id),
                            t!("settings-forget-key"),
                            "lock",
                            Action::LockMail(a.id.clone()),
                            false,
                            cx,
                        )
                        .border_1()
                        .border_color(rgb(c.border))
                        .into_any_element()
                    },
                ))
            })
            .when(
                a.provider == Provider::Jmap && a.credentials_of.is_empty(),
                |rows| rows.row(self.jmap_shared_setting(a, cx)),
            );

        // How much mail it keeps, and how often it checks.
        let mut sync_rows = Rows::new();
        if a.provider == Provider::Pop3 {
            sync_rows = sync_rows
                .row(
                    self.setting(
                        t!("settings-remove-from-the-server"),
                        "",
                        choices(
                            format!("pop-delete-{}", a.id),
                            [
                                (None, t!("settings-never")),
                                (Some(0), t!("settings-after-download")),
                                (Some(7), t!("settings-after-1-week")),
                                (Some(30), t!("settings-after-1-month")),
                            ]
                            .into_iter()
                            .map(|(days, label)| {
                                (
                                    label.to_owned(),
                                    set(SyncSettings {
                                        pop_delete_after_days: days,
                                        ..sync
                                    }),
                                    sync.pop_delete_after_days == days,
                                )
                            })
                            .collect(),
                        ),
                    ),
                )
                .row(self.switch_setting(
                    t!("settings-delete-on-the-server-too"),
                    "",
                    format!("pop-delete-local-{}", a.id),
                    sync.pop_delete_with_local,
                    set(SyncSettings {
                        pop_delete_with_local: !sync.pop_delete_with_local,
                        ..sync
                    }),
                    cx,
                ));
        } else {
            sync_rows = sync_rows
                .row(
                    self.setting(
                        t!("settings-keep-mail-from"),
                        "",
                        choices(
                            format!("days-{}", a.id),
                            [
                                (14, t!("settings-2-weeks")),
                                (30, t!("settings-1-month")),
                                (90, t!("settings-3-months")),
                                (365, t!("settings-1-year")),
                                (0, t!("settings-all")),
                            ]
                            .into_iter()
                            .map(|(days, label)| {
                                (
                                    label.to_owned(),
                                    set(SyncSettings { days, ..sync }),
                                    sync.days == days,
                                )
                            })
                            .collect(),
                        ),
                    ),
                )
                .row(
                    self.setting(
                        t!("settings-download-for-offline-reading"),
                        "",
                        choices(
                            format!("offline-{}", a.id),
                            [
                                (30, t!("settings-1-month")),
                                (90, t!("settings-3-months")),
                                (365, t!("settings-1-year")),
                                (0, t!("settings-all")),
                                (OFFLINE_WHEN_OPENED, t!("settings-when-opened")),
                            ]
                            .into_iter()
                            .map(|(days, label)| {
                                (
                                    label.to_owned(),
                                    set(SyncSettings {
                                        offline_days: days,
                                        ..sync
                                    }),
                                    sync.offline_days == days,
                                )
                            })
                            .collect(),
                        ),
                    ),
                )
                // Attachments download when a message is opened, unless
                // asked for ahead of time with the rest.
                .map(|rows| {
                    let shown = sync.offline_days != OFFLINE_WHEN_OPENED;
                    let parent = t!("settings-download-for-offline-reading");
                    self.shown_with(rows, shown, parent, |rows| {
                        rows.row(self.switch_setting(
                            t!("settings-download-attachments-for-offline"),
                            t!("settings-download-attachments-for-offline-help"),
                            format!("offline-attachments-{}", a.id),
                            sync.offline_attachments,
                            set(SyncSettings {
                                offline_attachments: !sync.offline_attachments,
                                ..sync
                            }),
                            cx,
                        ))
                    })
                })
                // A range of days can let go of what falls out of it.
                .map(|rows| {
                    let shown = !matches!(sync.offline_days, 0 | OFFLINE_WHEN_OPENED);
                    let parent = t!("settings-download-for-offline-reading");
                    self.shown_with(rows, shown, parent, |rows| {
                        rows.row(self.switch_setting(
                            t!("offline-policy-free-older"),
                            t!("offline-policy-free-older-help"),
                            format!("offline-trim-{}", a.id),
                            sync.offline_trim,
                            set(SyncSettings {
                                offline_trim: !sync.offline_trim,
                                ..sync
                            }),
                            cx,
                        ))
                    })
                })
                // Folders keeping more, or less, than the account does.
                .rows(self.offline_folder_rows(a, cx));
        }
        sync_rows = sync_rows
            .row(
                self.setting(
                    t!("settings-check-for-new-mail"),
                    "",
                    choices(
                        format!("refresh-{}", a.id),
                        [
                            (1, t!("settings-1-min")),
                            (5, t!("settings-5-min")),
                            (15, t!("settings-15-min")),
                            (30, t!("settings-30-min")),
                            (60, t!("settings-1-hour")),
                            (0, t!("settings-manually")),
                        ]
                        .into_iter()
                        .map(|(minutes, label)| {
                            (
                                label.to_owned(),
                                set(SyncSettings {
                                    refresh_minutes: minutes,
                                    ..sync
                                }),
                                sync.refresh_minutes == minutes,
                            )
                        })
                        .collect(),
                    ),
                ),
            )
            .when(a.provider == Provider::Proton, |rows| {
                rows.row(
                    self.setting(
                        t!("settings-check-proton-for-changes"),
                        "",
                        choices(
                            format!("proton-events-{}", a.id),
                            [
                                (15, t!("settings-15-sec")),
                                (30, t!("settings-30-sec")),
                                (60, t!("settings-1-min")),
                                (300, t!("settings-5-min")),
                                (900, t!("settings-15-min")),
                                (0, t!("settings-off")),
                            ]
                            .into_iter()
                            .map(|(seconds, label)| {
                                (
                                    label.to_owned(),
                                    set(SyncSettings {
                                        proton_events_seconds: seconds,
                                        ..sync
                                    }),
                                    sync.proton_events_seconds == seconds,
                                )
                            })
                            .collect(),
                        ),
                    ),
                )
                .row(self.switch_setting(
                    t!("settings-proton-alt-routing"),
                    t!("settings-proton-alt-routing-caption"),
                    format!("proton-alt-routing-{}", a.id),
                    sync.proton_alt_routing,
                    set(SyncSettings {
                        proton_alt_routing: !sync.proton_alt_routing,
                        ..sync
                    }),
                    cx,
                ))
            })
            .row(self.toggle_row(
                t!("settings-notifications"),
                if sync.refresh_minutes == 0 && !a.pushes_new_mail() {
                    t!("settings-announce-new-inbox-mail-only-works")
                } else {
                    ""
                },
                self.switch(
                    format!("notify-{}", a.id),
                    sync.notify,
                    // Push needs Notifications: turning them off turns it off too.
                    set(SyncSettings {
                        notify: !sync.notify,
                        proton_push: sync.proton_push && !sync.notify,
                        ..sync
                    }),
                    cx,
                ),
            ))
            // Its own notification sound (phones leave it to the system).
            .when(
                !cfg!(any(target_os = "android", target_os = "ios")),
                |rows| {
                    self.shown_with(rows, sync.notify, t!("settings-notifications"), |rows| {
                        rows.row(self.setting_row(
                            t!("sounds-account-sound"),
                            "",
                            self.sound_picker(Some(&a.id), cx),
                        ))
                    })
                },
            )
            .when(a.provider == Provider::Proton, |rows| {
                rows.row(self.proton_push_setting(a, cx))
            })
            .when(a.imap() || Backend::can_subscribe_folders(a), |rows| {
                rows.row(self.switch_setting(
                    t!("settings-only-subscribed-folders"),
                    "",
                    format!("subscribed-only-{}", a.id),
                    sync.subscribed_only,
                    set(SyncSettings {
                        subscribed_only: !sync.subscribed_only,
                        ..sync
                    }),
                    cx,
                ))
            })
            // Each folder's subscription, where the server keeps one.
            .rows(self.folder_subscriptions_setting(a, cx));

        // What its messages say about you, and what they ask for.
        let sending = Rows::new()
            .row(self.setting_row(
                t!("settings-reply-to"),
                if crate::sync::smtp::recipients(&a.reply_to).is_err() {
                    t!("settings-this-isnt-a-valid-address-messages")
                } else {
                    ""
                },
                text_field("account-reply-to", &self.reply_to_input),
            ))
            // Copies of each message written from the account's own address.
            .row(self.setting_row(
                t!("settings-automatic-cc"),
                if crate::manage::auto_copies::validate(&a.auto_cc).is_err() {
                    t!("settings-these-arent-valid-addresses-automatic")
                } else {
                    t!("settings-added-to-each-message-written-from")
                },
                text_field("account-auto-cc", &self.auto_cc_input),
            ))
            .row(self.setting_row(
                t!("settings-automatic-bcc"),
                if crate::manage::auto_copies::validate(&a.auto_bcc).is_err() {
                    t!("settings-these-arent-valid-addresses-automatic")
                } else {
                    ""
                },
                text_field("account-auto-bcc", &self.auto_bcc_input),
            ))
            .row(self.identities_setting(a, cx))
            .rows(self.server_identities_setting(a, cx))
            .rows(self.tuta_shared_rows(a, cx))
            .row(self.switch_setting(
                t!("settings-ask-for-read-receipts"),
                t!("settings-receipts-each-message"),
                format!("read-receipts-{}", a.id),
                a.read_receipts,
                Action::ToggleReadReceipts(a.id.clone()),
                cx,
            ))
            .row(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(self.switch_setting(
                        t!("settings-ask-for-delivery-receipts"),
                        t!("settings-receipts-each-message"),
                        format!("delivery-receipts-{}", a.id),
                        a.delivery_receipts,
                        Action::ToggleDeliveryReceipts(a.id.clone()),
                        cx,
                    ))
                    // RFC 3461 §4.1, §4.3: which reports, and how much of
                    // the message a failure report returns.
                    .map(|d| {
                        let parent = t!("settings-ask-for-delivery-receipts");
                        self.shown_with(d, a.delivery_receipts, parent, |d| {
                            let dsn = a.dsn;
                            let toggle = |title: &str, key: &str, on: bool, change: DsnChange| {
                                self.switch_setting(
                                    title,
                                    "",
                                    format!("dsn-{key}-{}", a.id),
                                    on,
                                    Action::SetDsn(a.id.clone(), change),
                                    cx,
                                )
                            };
                            d.child(
                                div()
                                    .pl_4()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .border_l_2()
                                    .border_color(rgb(c.border))
                                    .child(toggle(
                                        t!("settings-report-delivery"),
                                        "success",
                                        dsn.success,
                                        DsnChange::Success,
                                    ))
                                    .child(toggle(
                                        t!("settings-report-failure"),
                                        "failure",
                                        dsn.failure,
                                        DsnChange::Failure,
                                    ))
                                    .child(toggle(
                                        t!("settings-report-delays"),
                                        "delay",
                                        dsn.delay,
                                        DsnChange::Delay,
                                    ))
                                    .child(toggle(
                                        t!("settings-return-the-full-message"),
                                        "full",
                                        dsn.return_full,
                                        DsnChange::ReturnFull,
                                    )),
                            )
                        })
                    }),
            );

        // How the outgoing server handles its messages.
        let delivery = Rows::new()
            .row(self.switch_setting(
                t!("settings-require-encryption-in-transit"),
                "",
                format!("require-tls-{}", a.id),
                a.require_tls,
                Action::ToggleRequireTls(a.id.clone()),
                cx,
            ))
            // A JMAP server takes it as its submissions' BY parameter
            // (RFC 8621 §7); Proton and Tuta have no such option.
            .when(a.provider != Provider::Proton && !a.tuta(), |rows| {
                rows.row(
                    self.setting_row(
                        t!("settings-give-up-on-delivery-after"),
                        "",
                        choices(
                            format!("deliver-within-{}", a.id),
                            [
                                (0, t!("settings-days-as-usual")),
                                (4, t!("settings-4-hours")),
                                (24, t!("settings-1-day")),
                            ]
                            .into_iter()
                            .map(|(hours, label)| {
                                (
                                    label.to_owned(),
                                    Action::SetDeliverWithin(a.id.clone(), hours),
                                    a.deliver_within_hours == hours,
                                )
                            })
                            .collect(),
                        ),
                    ),
                )
            })
            // RFC 2852 §4: what a late message does, and a trace of its
            // way; only with a time limit.
            .when(
                a.provider != Provider::Proton && !a.tuta() && a.deliver_within_hours > 0,
                |rows| {
                    rows.row(
                        self.setting_row(
                            t!("settings-if-its-late"),
                            "",
                            choices(
                                format!("deliver-late-{}", a.id),
                                [
                                    (false, t!("settings-return-it")),
                                    (true, t!("settings-deliver-and-tell-me")),
                                ]
                                .into_iter()
                                .map(|(notify, label)| {
                                    (
                                        label.to_owned(),
                                        Action::SetDeliverLateNotify(a.id.clone(), notify),
                                        a.deliver_late_notify == notify,
                                    )
                                })
                                .collect(),
                            ),
                        ),
                    )
                    .row(self.switch_setting(
                        t!("settings-trace-its-delivery"),
                        "",
                        format!("deliver-by-trace-{}", a.id),
                        a.deliver_by_trace,
                        Action::ToggleDeliverByTrace(a.id.clone()),
                        cx,
                    ))
                },
            )
            .when(!a.gmail_api() && !a.activesync(), |rows| {
                rows.row(self.switch_setting(
                    t!("settings-let-the-server-send-scheduled-messages"),
                    if a.tuta() {
                        t!("settings-tuta-sends-scheduled-messages")
                    } else {
                        ""
                    },
                    format!("server-send-later-{}", a.id),
                    a.server_send_later,
                    Action::ToggleServerSendLater(a.id.clone()),
                    cx,
                ))
            })
            .when(a.tuta(), |rows| {
                rows.row(self.switch_setting(
                    t!("settings-tuta-contact-passwords"),
                    t!("settings-tuta-contact-passwords-caption"),
                    format!("tuta-contact-passwords-{}", a.id),
                    a.tuta_contact_passwords,
                    Action::ToggleTutaContactPasswords(a.id.clone()),
                    cx,
                ))
            });

        let storage = Rows::new().when(a.provider != Provider::Pop3, |rows| {
            rows.row(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.storage(a))
                    .children(self.server_notes_view(a))
                    .children(self.jmap_access_note(a, cx))
                    .children(self.offline_note(a, cx)),
            )
            .rows(self.server_extras_rows(a, cx))
        });
        let filters = Rows::new().when(Backend::may_filter(a), |rows| {
            rows.row(self.filters_setting(a, cx))
        });
        let proton = self.proton_settings_rows(a, cx);
        let tuta = self.tuta_settings_rows(a, cx);
        let tuta_templates = self.tuta_templates_rows(a, cx);
        let tuta_security = self.tuta_security_rows(a, cx);
        let security = self.proton_security_rows(a, cx);
        let drive = self.proton_drive_rows(a, cx);
        let pass = self.proton_pass_rows(a, cx);
        let remove = Rows::new().row(
            self.setting_row(
                t!("settings-remove-account"),
                t!("settings-removing-this-account-deletes-its-mail"),
                self.button(
                    format!("remove-{}", a.id),
                    t!("settings-remove-account"),
                    "trash",
                    Action::ConfirmRemove(a.id.clone()),
                    false,
                    cx,
                )
                .border_1()
                .border_color(rgb(c.border))
                .text_color(rgb(c.danger)),
            ),
        );

        self.settings_column()
            .child(header)
            .when(self.settings_page_has_errors(), |page| {
                page.child(self.account_error_details(a, cx))
            })
            .child(self.settings_group(t!("settings-account"), account))
            .child(self.settings_group(t!("settings-sync"), sync_rows))
            .child(self.settings_group(t!("settings-sending"), sending))
            .child(self.settings_group(t!("settings-delivery"), delivery))
            .child(self.settings_group(t!("settings-storage"), storage))
            .child(self.settings_group(t!("settings-filters-vacation"), filters))
            .when(a.provider == Provider::Proton, |page| {
                page.child(self.settings_group("Proton", proton))
                    .child(self.settings_group(t!("proton-security-group"), security))
                    .child(self.settings_group("Proton Drive", drive))
                    .child(self.settings_group("Proton Pass", pass))
            })
            .when(a.tuta(), |page| {
                page.child(self.settings_group("Tuta", tuta))
                    .child(self.settings_group(t!("tuta-security-group"), tuta_security))
                    .child(self.settings_group(t!("tuta-templates-group"), tuta_templates))
            })
            .child(self.settings_group("", remove))
            .into_any_element()
    }
}

impl MailApp {
    /// The JMAP accounts shared with this account's sign-in (a team's
    /// mailbox, another person's), each added as an account of its own.
    fn jmap_shared_setting(&self, a: &Account, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let looking = self.shared_looking.contains(&a.id);
        let find = self
            .button(
                format!("find-shared-{}", a.id),
                if looking {
                    t!("settings-looking")
                } else {
                    t!("settings-look-for-shared-accounts")
                },
                "",
                Action::FindShared(a.id.clone()),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border))
            .when(looking, |d| d.opacity(0.6));
        let mut list = div().flex().flex_col().gap_2();
        match self.jmap_shared.get(&a.id) {
            Some(Ok(found)) if found.is_empty() => {
                list = list.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("settings-nothing-else-is-shared-with-this")),
                );
            }
            Some(Ok(found)) => {
                for (jmap_id, name) in found {
                    let adding = self.shared_looking.contains(&format!("{}:{jmap_id}", a.id));
                    list = list.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                            .child(
                                self.button(
                                    format!("add-shared-{}-{jmap_id}", a.id),
                                    if adding {
                                        t!("settings-adding")
                                    } else {
                                        t!("settings-add")
                                    },
                                    "",
                                    Action::AddShared(a.id.clone(), jmap_id.clone(), name.clone()),
                                    false,
                                    cx,
                                )
                                .border_1()
                                .border_color(rgb(c.border))
                                .when(adding, |d| d.opacity(0.6)),
                            ),
                    );
                }
            }
            Some(Err(e)) => {
                list = list.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(e.clone()),
                );
            }
            None => {}
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.setting_row(t!("settings-shared-with-you"), "", find))
            .child(list)
    }
    /// Proton's push notifications for a Proton Direct account: offered
    /// while its Notifications are on, and announcing new mail in place of
    /// the regular checks once turned on.
    fn proton_push_setting(&self, a: &Account, cx: &Context<Self>) -> Div {
        let title = t!("settings-push-notifications");
        let sync = a.sync;
        if !crate::sync::proton_push::available() {
            return self.setting(title, t!("settings-this-copy-of-picacho-was-built"), div());
        }
        if !sync.notify {
            return self.setting(
                title,
                t!("settings-turn-on-notifications-to-receive-protons"),
                div(),
            );
        }
        self.switch_setting(
            title,
            "",
            format!("proton-push-{}", a.id),
            sync.proton_push,
            Action::SetSync(
                a.id.clone(),
                SyncSettings {
                    proton_push: !sync.proton_push,
                    ..sync
                },
            ),
            cx,
        )
    }
    /// An account's other sending addresses, and the form for adding or
    /// changing one.
    fn identities_setting(&self, a: &Account, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let editing = self.identity_edit.as_ref().filter(|e| e.account == a.id);
        let adding = editing.is_some_and(|e| e.id.is_none());
        let mut list = div().flex().flex_col().gap_2();
        for (i, identity) in a.identities.iter().enumerate() {
            if editing.is_some_and(|e| e.id.as_deref() == Some(identity.id.as_str())) {
                list = list.child(self.identity_form(cx));
                continue;
            }
            let through = match &identity.smtp {
                Some(s) => t!("settings-through", host = s.host),
                None => t!("settings-through-s-server", email = a.email),
            };
            let through = match identity.delegation {
                Delegation::Own => through,
                Delegation::SendAs => format!("{} · {through}", t!("settings-identity-send-as")),
                Delegation::OnBehalf => {
                    format!("{} · {through}", t!("settings-identity-on-behalf"))
                }
            };
            let caption = if identity.name.is_empty() {
                through
            } else {
                format!("{} · {through}", identity.name)
            };
            list = list.child(
                div()
                    .id(SharedString::from(format!("identity-{}-{i}", a.id)))
                    .debug_selector(move || format!("identity-{i}"))
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .py_2()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(c.ts(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(identity.email.clone()),
                            )
                            .child(
                                div()
                                    .text_size(c.ts(12.))
                                    .text_color(rgb(c.muted))
                                    .truncate()
                                    .child(caption),
                            ),
                    )
                    .child(
                        self.button(
                            format!("edit-identity-{i}"),
                            t!("settings-edit"),
                            "",
                            Action::EditIdentity(a.id.clone(), identity.id.clone()),
                            false,
                            cx,
                        )
                        .h(px(30.)),
                    )
                    .child(
                        self.button(
                            format!("remove-identity-{i}"),
                            t!("settings-remove-address"),
                            "trash",
                            Action::RemoveIdentity(a.id.clone(), identity.id.clone()),
                            false,
                            cx,
                        )
                        .h(px(30.)),
                    ),
            );
        }
        if adding {
            list = list.child(self.identity_form(cx));
        }
        let shared = (a.ews() && !a.activesync()).then(|| self.shared_mailboxes_offer(a, cx));
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.setting_row(
                t!("settings-other-addresses"),
                "",
                if adding {
                    div().into_any_element()
                } else {
                    self.button(
                        format!("add-identity-{}", a.id),
                        t!("settings-add-address"),
                        "",
                        Action::AddIdentity(a.id.clone()),
                        false,
                        cx,
                    )
                    .border_1()
                    .border_color(rgb(c.border))
                    .into_any_element()
                },
            ))
            .child(list)
            .children(shared)
    }

    /// An Exchange account's shared mailboxes it may open (Autodiscover),
    /// each offered to add as a sending address (Send As, to begin with):
    /// Find asks Exchange; whether it may send as one, Exchange says when
    /// it is tried.
    fn shared_mailboxes_offer(&self, a: &Account, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let state = self.shared_mailboxes.as_ref().filter(|s| s.account == a.id);
        let loading = state.is_some_and(|s| s.loading);
        let mut out = div().flex().flex_col().gap_2().child(
            self.setting_row(
                t!("settings-shared-mailboxes"),
                t!("settings-shared-mailboxes-caption"),
                self.button(
                    format!("find-shared-mailboxes-{}", a.id),
                    if loading {
                        t!("settings-shared-mailboxes-looking")
                    } else {
                        t!("settings-shared-mailboxes-find")
                    },
                    "search",
                    Action::FindSharedMailboxes(a.id.clone()),
                    false,
                    cx,
                )
                .border_1()
                .border_color(rgb(c.border))
                .when(loading, |d| d.opacity(0.6))
                .into_any_element(),
            ),
        );
        let muted = |text: String, danger: bool| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(if danger { c.danger } else { c.muted }))
                .child(text)
        };
        match state.and_then(|s| s.found.as_ref()) {
            None => {}
            Some(Err(e)) => out = out.child(muted(e.clone(), true)),
            Some(Ok(found)) => {
                // Those added meanwhile drop out.
                let left: Vec<_> = found
                    .iter()
                    .filter(|m| {
                        !a.identities
                            .iter()
                            .any(|i| i.email.eq_ignore_ascii_case(&m.email))
                    })
                    .collect();
                if left.is_empty() {
                    out = out.child(muted(t!("settings-shared-mailboxes-none").into(), false));
                }
                for (i, m) in left.into_iter().enumerate() {
                    let title = if m.name.is_empty() {
                        m.email.clone()
                    } else {
                        format!("{} <{}>", m.name, m.email)
                    };
                    out = out.child(
                        div()
                            .id(SharedString::from(format!("shared-mailbox-{}-{i}", a.id)))
                            .debug_selector(move || format!("shared-mailbox-{i}"))
                            .flex()
                            .items_center()
                            .gap_3()
                            .px_3()
                            .py_2()
                            .rounded(px(radius_md()))
                            .border_1()
                            .border_color(rgb(c.border))
                            .child(icon_el("people", 14., c.muted))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(c.ts(13.))
                                    .child(title),
                            )
                            .child(
                                self.button(
                                    format!("add-shared-mailbox-{i}"),
                                    t!("settings-shared-mailboxes-add"),
                                    "plus",
                                    Action::AddSharedMailbox(
                                        a.id.clone(),
                                        m.email.clone(),
                                        m.name.clone(),
                                    ),
                                    false,
                                    cx,
                                )
                                .h(px(30.)),
                            ),
                    );
                }
            }
        }
        out
    }

    /// The fields of the sending address being added or changed.
    fn identity_form(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(edit) = &self.identity_edit else {
            return div().into_any_element();
        };
        let labeled = |label: &str, index: usize, id: &'static str| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .min_w(px(140.))
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.muted))
                        .child(label.to_owned()),
                )
                .child(div().id(id).debug_selector(move || id.into()).child(field(
                    Input::new(&self.identity_inputs[index]),
                    c,
                    edit.saving,
                )))
        };
        let row = || div().flex().flex_wrap().gap_3();
        let mut form = div()
            .id("identity-form")
            .debug_selector(|| "identity-form".into())
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .child(
                row()
                    .child(labeled(t!("settings-address"), 0, "identity-email"))
                    .child(labeled(t!("settings-name"), 1, "identity-name")),
            )
            .child(row().child(labeled(
                t!("settings-reply-to-optional"),
                2,
                "identity-reply-to",
            )))
            .child(
                row()
                    .child(labeled(t!("settings-automatic-cc"), 7, "identity-auto-cc"))
                    .child(labeled(
                        t!("settings-automatic-bcc"),
                        8,
                        "identity-auto-bcc",
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(c.muted))
                            .child(t!("settings-identity-whose-mailbox")),
                    )
                    .child(
                        self.segmented(
                            "identity-delegation",
                            [
                                (Delegation::Own, t!("settings-identity-own")),
                                (Delegation::SendAs, t!("settings-identity-send-as")),
                                (Delegation::OnBehalf, t!("settings-identity-on-behalf")),
                            ]
                            .into_iter()
                            .map(|(d, label)| {
                                (
                                    label.to_owned(),
                                    Action::SetIdentityDelegation(d),
                                    edit.delegation == d,
                                )
                            })
                            .collect(),
                            cx,
                        ),
                    )
                    .child(div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(
                        match edit.delegation {
                            Delegation::Own => t!("settings-identity-own-caption"),
                            Delegation::SendAs => t!("settings-identity-send-as-caption"),
                            Delegation::OnBehalf => t!("settings-identity-on-behalf-caption"),
                        },
                    )),
            )
            .child(self.switch_setting(
                t!("settings-use-its-own-outgoing-server"),
                "",
                "identity-own-server".into(),
                edit.own_server,
                Action::ToggleIdentityServer,
                cx,
            ));
        // A shared mailbox through Microsoft Graph or Exchange Web Services
        // can keep the copy of what it sends in its own Sent Items.
        let graph_or_ews = self
            .accounts
            .iter()
            .find(|a| a.id == edit.account)
            .is_some_and(|a| a.graph() || (a.ews() && !a.activesync()));
        if edit.delegation != Delegation::Own && !edit.own_server && graph_or_ews {
            form = form.child(self.switch_setting(
                t!("settings-identity-copy-to-mailbox"),
                t!("settings-identity-copy-to-mailbox-caption"),
                "identity-copy-to-mailbox".into(),
                edit.copy_to_mailbox,
                Action::ToggleIdentityCopy,
                cx,
            ));
        }
        if edit.own_server {
            form = form
                .child(
                    row()
                        .child(labeled(t!("settings-outgoing-server"), 3, "identity-host"))
                        .child(
                            labeled(t!("settings-port"), 4, "identity-port")
                                .max_w(px(100.))
                                .min_w(px(80.)),
                        ),
                )
                .child(
                    row()
                        .child(labeled(t!("settings-sign-in-name"), 5, "identity-login"))
                        .child(labeled(
                            if edit.had_password {
                                t!("settings-password-empty-keeps-the-saved-one")
                            } else {
                                t!("settings-password")
                            },
                            6,
                            "identity-password",
                        )),
                )
                .child(self.switch_setting(
                    t!("settings-tls-from-the-start"),
                    t!("settings-on-for-servers-that-encrypt-from"),
                    "identity-tls".into(),
                    self.identity_tls(cx),
                    Action::ToggleIdentityTls,
                    cx,
                ));
        }
        if let Some(error) = &edit.error {
            form = form.child(
                div()
                    .id("identity-error")
                    .debug_selector(|| "identity-error".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(error.clone()),
            );
        }
        form.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1())
                .child(self.button(
                    "identity-cancel",
                    t!("settings-cancel"),
                    "",
                    Action::CancelIdentity,
                    false,
                    cx,
                ))
                .child(
                    self.button(
                        "identity-save",
                        if edit.saving {
                            t!("settings-checking")
                        } else {
                            t!("settings-save-address")
                        },
                        "",
                        Action::SaveIdentity,
                        true,
                        cx,
                    )
                    .when(edit.saving, |d| d.opacity(0.7)),
                ),
        )
        .into_any_element()
    }

    /// Running in the background once Picacho's windows close, and its tray
    /// icon (desktop); its mail service (Android); background app refresh
    /// (iOS).
    fn background_settings(&self, cx: &Context<Self>) -> Rows {
        let background = self
            .switch(
                "background".into(),
                self.background,
                Action::SetBackground(!self.background),
                cx,
            )
            .debug_selector(|| "background".into());
        if cfg!(any(target_os = "ios", target_os = "android")) {
            let rows = Rows::new().row(self.toggle_row(
                t!("settings-check-for-mail-in-the-background"),
                t!("settings-new-mail-scheduled-mail-and-snoozes"),
                background,
            ));
            #[cfg(target_os = "ios")]
            let rows = rows.row(self.instant_notifications_row(cx));
            return rows.rows(self.app_badge_row(cx));
        }
        let tray = self
            .switch(
                "tray-icon".into(),
                self.tray_icon,
                Action::SetTrayIcon(!self.tray_icon),
                cx,
            )
            .debug_selector(|| "tray-icon".into());
        let startup = self
            .switch(
                "start-in-background".into(),
                self.start_in_background,
                Action::SetStartInBackground(!self.start_in_background),
                cx,
            )
            .debug_selector(|| "start-in-background".into());
        Rows::new()
            .row(self.toggle_row(
                t!("settings-keep-running-in-the-background"),
                t!("settings-new-mail-scheduled-mail-and-snoozes"),
                background,
            ))
            .row(self.toggle_row(t!("settings-show-tray-icon-while-open"), "", tray))
            .row(self.toggle_row(
                t!("settings-start-in-the-background-at-sign-in"),
                t!("settings-picacho-starts-with-your-computer"),
                startup,
            ))
            .rows(self.desktop_instant_notifications_row(cx))
            .rows(self.app_badge_row(cx))
    }
    /// Instant notifications on desktops: through the desktop's UnifiedPush
    /// distributor (Linux and the BSDs, `unified_push`), where one was
    /// found, and through a self-hosted push relay's FCM where the desktop
    /// has none (Windows, macOS, Linux without a distributor: `relay_push`).
    fn desktop_instant_notifications_row(&self, cx: &Context<Self>) -> Option<Div> {
        #[cfg(any(
            target_os = "linux",
            target_os = "freebsd",
            target_os = "windows",
            target_os = "macos"
        ))]
        {
            use crate::manage::backend::relay_push;
            let relay = crate::sync::push_relay::configured().is_some();
            let through_fcm = relay_push::available_through_fcm();
            #[cfg(any(target_os = "linux", target_os = "freebsd"))]
            let (available, caption): (bool, String) = {
                use crate::manage::unified_push::{self, Status};
                match unified_push::status() {
                    Status::Distributor(name) if relay => (
                        true,
                        t!(
                            "settings-instant-notifications-desktop-relay-caption",
                            distributor = name
                        ),
                    ),
                    Status::Distributor(name) => (
                        true,
                        t!(
                            "settings-instant-notifications-desktop-caption",
                            distributor = name
                        ),
                    ),
                    // JMAP accounts keep their own connection here.
                    _ if through_fcm => (
                        true,
                        t!("settings-instant-notifications-relay-fcm-api-caption").into(),
                    ),
                    Status::NoSessionBus => (
                        false,
                        t!("settings-instant-notifications-no-session-bus").into(),
                    ),
                    Status::NoDistributor | Status::Starting => (
                        false,
                        t!("settings-instant-notifications-no-distributor").into(),
                    ),
                }
            };
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            let (available, caption): (bool, String) = if through_fcm {
                (
                    true,
                    t!("settings-instant-notifications-relay-fcm-caption").into(),
                )
            } else if relay {
                (
                    false,
                    t!("settings-instant-notifications-no-relay-fcm").into(),
                )
            } else {
                (false, t!("settings-instant-notifications-no-relay").into())
            };
            let mut instant = self
                .switch(
                    "instant-notifications".into(),
                    self.instant_notifications && available,
                    Action::SetInstantNotifications(!self.instant_notifications),
                    cx,
                )
                .debug_selector(|| "instant-notifications".into());
            if !available {
                instant = instant.opacity(0.5);
            }
            Some(self.toggle_row(t!("settings-instant-notifications"), &caption, instant))
        }
        #[cfg(not(any(
            target_os = "linux",
            target_os = "freebsd",
            target_os = "windows",
            target_os = "macos"
        )))]
        {
            let _ = cx;
            None
        }
    }
    /// The unread count on the app icon (`display::badge`), where the
    /// system has an icon badge Picacho sets (not Android's).
    fn app_badge_row(&self, cx: &Context<Self>) -> Option<Div> {
        if !crate::display::badge::SUPPORTED {
            return None;
        }
        let caption = if cfg!(target_os = "macos") {
            t!("badge-caption-dock")
        } else if cfg!(windows) {
            t!("badge-caption-taskbar")
        } else if cfg!(target_os = "ios") {
            t!("badge-caption-home-screen")
        } else {
            t!("badge-caption-launcher")
        };
        Some(self.switch_setting(
            t!("badge-setting"),
            caption,
            "app-badge".into(),
            self.app_badge,
            Action::SetAppBadge(!self.app_badge),
            cx,
        ))
    }
    /// Instant notifications (iOS), where a self-hosted push relay and an
    /// unencrypted store allow them (`apns_push`).
    #[cfg(target_os = "ios")]
    fn instant_notifications_row(&self, cx: &Context<Self>) -> Div {
        let available = crate::manage::apns_push::available(&self.backend.store);
        let mut instant = self
            .switch(
                "instant-notifications".into(),
                self.instant_notifications && available,
                Action::SetInstantNotifications(!self.instant_notifications),
                cx,
            )
            .debug_selector(|| "instant-notifications".into());
        if !available {
            instant = instant.opacity(0.5);
        }
        let caption = if available {
            t!("settings-instant-notifications-caption")
        } else if self.backend.store.encrypted() {
            t!("settings-instant-notifications-encrypted")
        } else {
            t!("settings-instant-notifications-no-relay")
        };
        self.toggle_row(t!("settings-instant-notifications"), caption, instant)
    }
    /// Moves Settings between a dialog, the full main window and a window
    /// of its own, keeping the page and everything on it.
    pub(super) fn place_settings(
        &mut self,
        place: SettingsPlace,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if place == SettingsPlace::Window {
            if self.settings_place == SettingsPlace::Window {
                self.reveal_settings_window(cx);
                return;
            }
            self.main_window = Some(w.window_handle());
            self.settings_place = SettingsPlace::Window;
            if self.modal == Some(Modal::Settings) {
                self.modal = None;
            }
            let app = cx.entity();
            let weak = cx.weak_entity();
            let colors = self.colors();
            // The new window draws Settings from this view, so it opens once
            // this update has finished.
            cx.defer(move |cx| {
                let bounds = Bounds::centered(None, size(px(900.), px(680.)), cx);
                let opened = cx.open_window(
                    window::detached_options(t!("settings-settings").into(), bounds),
                    move |window, cx| {
                        let view = cx.new(|cx| SettingsWindow::new(app, colors, cx));
                        {
                            let focus = view.read(cx).focus.clone();
                            focus.focus(window, cx);
                        }
                        cx.new(|cx| Root::new(view, window, cx))
                    },
                );
                cx.spawn(async move |cx| {
                    let opened = opened.await;
                    cx.update(|cx| {
                        let handle = match opened {
                            Ok(handle) => AnyWindowHandle::from(handle),
                            Err(e) => {
                                let _ = weak.update(cx, |this, cx| {
                                    this.settings_place = SettingsPlace::Dialog;
                                    this.modal = Some(Modal::Settings);
                                    this.notice(format!("{e:#}"), true, cx);
                                });
                                return;
                            }
                        };
                        let app = weak.clone();
                        let _ = handle.update(cx, |_, window, cx| {
                            window.on_window_should_close(cx, move |_, cx| {
                                let _ = app.update(cx, |this, cx| {
                                    this.settings_window = None;
                                    this.settings_place = SettingsPlace::Dialog;
                                    this.presets_for = None;
                                    cx.notify();
                                });
                                true
                            });
                        });
                        let _ = weak.update(cx, |this, cx| {
                            this.settings_window = Some(handle);
                            cx.notify();
                        });
                    })
                })
                .detach();
            });
            return;
        }
        // Back from its own window: close that window, show the dialog in
        // the main window, and bring the main window forward.
        let popped = self.settings_place == SettingsPlace::Window;
        if let Some(handle) = self.settings_window.take() {
            if handle.window_id() == w.window_handle().window_id() {
                w.remove_window();
            } else {
                let _ = handle.update(cx, |_, w, _| w.remove_window());
            }
        }
        if popped {
            if let Some(main) = self.main_window {
                let _ = main.update(cx, |_, w, _| w.activate_window());
            }
            self.anim += 1;
        }
        self.settings_place = place;
        self.modal = Some(Modal::Settings);
    }
    /// Brings popped-out Settings forward. False when Settings is not in a
    /// window of its own, so the caller shows the dialog.
    pub(super) fn reveal_settings_window(&self, cx: &mut App) -> bool {
        if let Some(handle) = self.settings_window {
            let _ = handle.update(cx, |_, w, _| w.activate_window());
        }
        self.settings_place == SettingsPlace::Window
    }
    /// Expand and pop-out controls for the Settings dialog's header, like a
    /// composer's.
    pub(super) fn settings_place_controls(&self, cx: &Context<Self>) -> Div {
        let maximized = self.settings_place == SettingsPlace::Maximized;
        div()
            .flex()
            .items_center()
            .gap(px(2.))
            .child(self.button(
                "settings-maximize",
                if maximized {
                    t!("settings-exit-full-size")
                } else {
                    t!("settings-full-size-2")
                },
                if maximized { "shrink" } else { "expand" },
                Action::PlaceSettings(if maximized {
                    SettingsPlace::Dialog
                } else {
                    SettingsPlace::Maximized
                }),
                false,
                cx,
            ))
            .child(self.button(
                "settings-popout",
                t!("settings-open-in-new-window"),
                "popout",
                Action::PlaceSettings(SettingsPlace::Window),
                false,
                cx,
            ))
    }
    /// A dialog drawn over Settings, which stays open where it was: the
    /// main dialogs' panel, header and close button, its content scrolling
    /// between them, then `footer` if it has buttons. `corners`: Settings'
    /// (`settings_corners`), which the dimming keeps to.
    pub(super) fn sheet_over_settings(
        &self,
        sheet: Sheet,
        content: impl IntoElement,
        footer: Option<Div>,
        corners: Corners<Pixels>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let Sheet {
            id,
            title,
            width,
            close,
        } = sheet;
        div()
            .absolute()
            .inset_0()
            .occlude()
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .bg(rgba(0x101c2c55))
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .on_mouse_down(MouseButton::Left, swallow_press)
            .child(
                div()
                    .id(id)
                    .debug_selector(move || id.into())
                    .w(px(width))
                    .max_w_full()
                    .max_h_full()
                    .flex()
                    .flex_col()
                    .rounded(px(radius_xl()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.surface))
                    .shadow_2xl()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .px_5()
                            .py_3()
                            .border_b_1()
                            .border_color(rgb(c.border))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(c.ts(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(self.button(
                                format!("{id}-close"),
                                t!("settings-close-dialog"),
                                "close",
                                close,
                                false,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("{id}-content")))
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .overflow_y_scroll()
                            .p_5()
                            .child(content),
                    )
                    .children(footer.map(|footer| {
                        footer
                            .flex_shrink_0()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .px_5()
                            .py_3()
                            .border_t_1()
                            .border_color(rgb(c.border))
                    })),
            )
            .with_animation(
                (id, self.menu_anim),
                Animation::new(Duration::from_millis(140)).with_easing(|t| 1. - (1. - t).powi(3)),
                |d, t| d.opacity(t),
            )
            .into_any_element()
    }
    /// Preset pictures drawn over Settings, so choosing one never closes
    /// Settings or loses its place.
    pub(super) fn presets_sheet(
        &self,
        id: &str,
        corners: Corners<Pixels>,
        cx: &Context<Self>,
    ) -> AnyElement {
        self.sheet_over_settings(
            Sheet {
                id: "presets-sheet",
                title: t!("settings-choose-a-picture"),
                width: 540.,
                close: Action::ClosePresets,
            },
            self.presets_modal(id, cx),
            None,
            corners,
            cx,
        )
    }
}

/// A dialog over Settings: its id, title, width and what closes it.
pub(super) struct Sheet {
    pub id: &'static str,
    pub title: &'static str,
    pub width: f32,
    pub close: Action,
}

/// Settings popped out into a window of its own. It draws the app's
/// Settings under a Picacho title bar, like a compose window.
pub(super) struct SettingsWindow {
    app: Entity<MailApp>,
    colors: Colors,
    focus: FocusHandle,
    _observe: Subscription,
}
impl SettingsWindow {
    fn new(app: Entity<MailApp>, colors: Colors, cx: &mut Context<Self>) -> Self {
        let _observe = cx.observe(&app, |this, app, cx| {
            this.colors = app.read(cx).colors();
            cx.notify();
        });
        Self {
            app,
            colors,
            focus: cx.focus_handle(),
            _observe,
        }
    }
    fn act(&self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        self.app.update(cx, |app, cx| app.handle(action, w, cx));
    }
}
/// Closes popped-out Settings from its own controls, which (unlike the
/// system's close button) don't ask `on_window_should_close`.
fn close_settings_window(app: &WeakEntity<MailApp>, w: &mut Window, cx: &mut App) {
    let _ = app.update(cx, |this, cx| {
        this.settings_window = None;
        this.settings_place = SettingsPlace::Dialog;
        this.presets_for = None;
        this.menu = None;
        cx.notify();
    });
    w.remove_window();
}
impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        super::window::set_title(window, t!("settings-settings"));
        if super::applock::covered(cx) {
            return super::applock::cover(c, window);
        }
        let id = window.window_handle().window_id();
        let (content, menu, status, error) = self.app.update(cx, |app, cx| {
            app.sync_nickname_input(window, cx);
            let menu = app
                .menu
                .as_ref()
                .is_some_and(|m| m.window == Some(id))
                .then(|| app.popup_menu(window, cx));
            (
                app.drawn_with_fields(window, cx, |app, w, cx| app.settings_modal(w, cx)),
                menu,
                app.status.clone(),
                app.error,
            )
        });
        let dock = window::no_drag(
            div()
                .id("settings-dock")
                .debug_selector(|| "settings-dock".into())
                .size(px(28.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius_sm()))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)))
                .active(|s| s.opacity(0.75))
                .child(icon_el("shrink", 15., c.muted))
                .tooltip(|w, cx| Tooltip::new(t!("settings-move-into-main-window")).build(w, cx))
                .on_click(cx.listener(|this, _, w, cx| {
                    this.act(Action::PlaceSettings(SettingsPlace::Dialog), w, cx)
                })),
        );
        let bar = window::detached_bar("settings-titlebar", c)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("settings-settings")),
            )
            .child(dock);
        let app = self.app.downgrade();
        let bar = window::detached_titlebar(
            bar,
            c,
            move |_, w, cx| close_settings_window(&app, w, cx),
            window,
            cx,
        );
        div()
            .key_context("Detached")
            .track_focus(&self.focus)
            .map(|d| window::window_frame(d, c, window))
            .map(|d| window::detached_insets(d, window))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(rgb(c.surface))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(c.ts(14.))
            .on_action(cx.listener(|this, _: &Close, w, cx| {
                // Escape closes a menu or the pictures first, then the window.
                let closed = this.app.update(cx, |app, cx| {
                    let closed = app.menu.take().is_some() || app.presets_for.take().is_some();
                    cx.notify();
                    closed
                });
                if !closed {
                    close_settings_window(&this.app.downgrade(), w, cx);
                }
            }))
            .child(bar)
            .child(div().flex_1().min_w_0().min_h_0().flex().child(content))
            .when(!status.is_empty(), |d| {
                d.child(
                    div()
                        .id("settings-status")
                        .flex_shrink_0()
                        .px_5()
                        .py_2()
                        .border_t_1()
                        .border_color(rgb(c.border))
                        .text_size(c.ts(12.))
                        .text_color(rgb(if error { c.danger } else { c.accent }))
                        // Announced when it was set (`notice_with`).
                        .role(Role::Status)
                        .aria_label(status.clone())
                        .child(status),
                )
            })
            .children(menu)
            .children(super::announce::live_regions(window, cx))
            .into_any_element()
    }
}

impl MailApp {
    /// The open settings page.
    pub(super) fn settings_body(&self, cx: &Context<Self>) -> AnyElement {
        self.page_body(&self.page, cx)
    }

    /// A settings page (also built, not drawn, for Settings' search).
    pub(super) fn page_body(&self, page: &Page, cx: &Context<Self>) -> AnyElement {
        match page {
            Page::Account(id) => match self.accounts.iter().position(|a| &a.id == id) {
                Some(i) => self.account_page(i, cx),
                None => self.general_page(cx),
            },
            Page::General => self.general_page(cx),
            Page::Appearance => self.appearance_page(cx),
            Page::Reading => self.reading_page(cx),
            Page::Composing => self.composing_page(cx),
            Page::Forwarding => self.forwarding_page(cx),
            Page::Contacts => self.contacts_settings_page(cx),
            Page::Calendar => self.calendar_settings_page(cx),
            Page::Encryption => self.encryption_page(cx),
            Page::Privacy => self.privacy_page(cx),
            Page::Network => self.network_page(cx),
            Page::Translation => self.translation_page(cx),
            Page::Developer => self.developer_page(cx),
            Page::LocalAi => self.local_ai_page(cx),
            Page::Organizing => self.organizing_page(cx),
            Page::InboxControl => self.inbox_control_page(cx),
            Page::Workspaces => self.workspaces_page(cx),
            Page::Workspace(id) => self.workspace_page(id, cx),
            Page::Backup => self.migration_page(cx),
            Page::Storage => self.storage_page(cx),
            Page::ConnectedApps => self.dav_server_page(cx),
            Page::Shortcuts => self.shortcuts_page(cx),
            Page::About if self.mobile.on => self.mobile_about_page(cx),
            Page::About => self.general_page(cx),
        }
    }
}

/// A language's name as Settings offers it: with how much is translated
/// where it's a community translation under way ("Français (42%)").
fn language_choice(code: &str, name: &str) -> String {
    if crate::i18n::is_complete(code) {
        return name.to_owned();
    }
    t!(
        "settings-language-partly-translated",
        name = name,
        percent = crate::i18n::translated_percent(code)
    )
}
