//! The Profile Manager: the window Picacho shows before it starts when
//! asked to (`--profile-manager`, `-P`, or **Ask at startup**), to choose
//! which profile (`manage::profiles`) opens, and to make, rename and remove
//! profiles. Once one is chosen it starts as a launch of that profile's
//! folder does (`main`): handed to a Picacho already running it, or its
//! store opened here (the recovery window when it can't be).
use super::*;
use crate::manage::profiles::{DEFAULT_ID, Profile, Registry};
use std::path::PathBuf;

/// How a button looks.
#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Plain,
    Primary,
    Danger,
}

/// What Remove was pressed for: it asks to be sure first.
#[derive(Clone, Copy, PartialEq)]
enum Removing {
    No,
    /// Only from the list.
    Unlist,
    /// The folder too.
    Delete,
}

pub(super) struct Manager {
    registry: Registry,
    /// The profile chosen in the list.
    chosen: String,
    /// Launch requests (`mailto:` links, files) for the profile started.
    requests: Vec<String>,
    name: Entity<InputState>,
    removing: Removing,
    error: Option<String>,
    focus: FocusHandle,
}

/// Opens the Profile Manager on `registry`; `requests` go to the profile
/// started.
pub(super) fn open(
    registry: Registry,
    requests: Vec<String>,
    cx: &mut App,
) -> Task<anyhow::Result<()>> {
    let bounds = Bounds::centered(None, size(px(620.), px(560.)), cx);
    let options = window::detached_options(t!("profiles-window-title").into(), bounds);
    let opened = cx.open_window(options, move |window, cx| {
        let chosen = registry.start_with();
        let name = input(t!("profiles-new-name-placeholder"), false, window, cx);
        let view = cx.new(|cx| Manager {
            registry,
            chosen,
            requests,
            name,
            removing: Removing::No,
            error: None,
            focus: cx.focus_handle(),
        });
        view.read(cx).focus.clone().focus(window, cx);
        // Closed without starting: Picacho quits, as nothing else is open.
        window.on_window_should_close(cx, |_, cx| {
            cx.quit();
            true
        });
        cx.new(|cx| Root::new(view, window, cx))
    });
    cx.spawn(async move |cx| {
        opened.await?;
        cx.update(|cx| cx.activate(true));
        Ok(())
    })
}

/// What starting a profile came to.
enum Started {
    /// Picacho runs on it here now (or its recovery window shows).
    Here,
    /// Another Picacho had it open and was asked to show it.
    Elsewhere,
}

/// Starts Picacho on the profile in `path` within this app: as `main`
/// does, handing it to a Picacho already running it first.
fn start_profile(path: PathBuf, requests: &[String], cx: &mut App) -> anyhow::Result<Started> {
    let listener = match super::super::instance::claim(&path, requests) {
        Some(super::super::instance::Claim::Forwarded) => return Ok(Started::Elsewhere),
        Some(super::super::instance::Claim::Busy) => {
            anyhow::bail!(t!("main-picacho-is-already-running-but-isnt"))
        }
        Some(super::super::instance::Claim::Primary(listener)) => Some(listener),
        None => None,
    };
    for r in super::super::launch::load_pending(&path) {
        super::super::launch::push(r);
    }
    for r in requests {
        super::super::launch::push(r.clone());
    }
    match Store::open(&path) {
        Ok(store) => {
            let store = Arc::new(store);
            cx.defer(move |cx| shell::launch(store, listener, cx));
        }
        Err(e) => {
            eprintln!("Picacho: {e:#}");
            let dir = path.clone();
            let mut instance = Some(listener);
            let opener: recovery::Opener = Box::new(move || {
                let store = Arc::new(Store::open(&dir)?);
                let instance = instance.take().flatten();
                Ok(
                    Box::new(move |cx: &mut App| shell::launch(store, instance, cx))
                        as recovery::Start,
                )
            });
            // Nothing else is open once the Manager's window goes.
            let opened = recovery::open(path, e, opener, cx);
            cx.spawn(async move |cx| {
                if let Err(e) = opened.await {
                    eprintln!("Picacho: {e:#}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        }
    }
    Ok(Started::Here)
}

impl Manager {
    fn chosen_profile(&self) -> Option<Profile> {
        self.registry.get(&self.chosen)
    }

    fn typed_name(&self, cx: &App) -> String {
        self.name.read(cx).value().trim().to_owned()
    }

    fn clear_name(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.name.update(cx, |s, cx| s.set_text("", window, cx));
    }

    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(profile) = self.chosen_profile() else {
            return;
        };
        self.registry.touch(&profile.path);
        let requests = std::mem::take(&mut self.requests);
        match start_profile(profile.path.clone(), &requests, cx) {
            Ok(Started::Here) => window.remove_window(),
            Ok(Started::Elsewhere) => cx.quit(),
            Err(e) => {
                self.requests = requests;
                self.error = Some(format!("{e:#}"));
                cx.notify();
            }
        }
    }

    fn create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.typed_name(cx);
        match self.registry.create(&name) {
            Ok(profile) => {
                self.chosen = profile.id;
                self.error = None;
                self.clear_name(window, cx);
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
        self.removing = Removing::No;
        cx.notify();
    }

    fn rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.typed_name(cx);
        let id = self.chosen.clone();
        match self.registry.rename(&id, &name) {
            Ok(()) => {
                self.error = None;
                self.clear_name(window, cx);
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
        self.removing = Removing::No;
        cx.notify();
    }

    fn remove(&mut self, delete: bool, cx: &mut Context<Self>) {
        let asked = if delete {
            Removing::Delete
        } else {
            Removing::Unlist
        };
        if self.removing != asked {
            self.removing = asked;
            cx.notify();
            return;
        }
        let id = self.chosen.clone();
        match self
            .registry
            .remove(&id, delete, super::super::instance::running)
        {
            Ok(()) => {
                self.chosen = self.registry.start_with();
                self.error = None;
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
        self.removing = Removing::No;
        cx.notify();
    }

    fn button(
        &self,
        id: &'static str,
        label: &str,
        tone: Tone,
        c: Colors,
        cx: &Context<Self>,
        act: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let (bg, fg) = match tone {
            Tone::Danger => (c.danger, 0xffffff),
            Tone::Primary => (c.accent, c.on_accent),
            Tone::Plain => (c.surface, c.text),
        };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Button)
            .aria_label(label.to_owned())
            .focusable()
            .tab_stop(true)
            .h(px(32.))
            .px_3()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_md()))
            .cursor_pointer()
            .bg(rgb(bg))
            .text_color(rgb(fg))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .border_1()
            .border_color(rgb(if tone == Tone::Plain { c.border } else { bg }))
            .active(|s| s.opacity(0.75))
            .child(label.to_owned())
            .on_click(cx.listener(move |this, _, w, cx| act(this, w, cx)))
    }

    fn row(&self, profile: &Profile, c: Colors, cx: &Context<Self>) -> Stateful<Div> {
        let chosen = profile.id == self.chosen;
        let starts = profile.id == self.registry.start_with();
        let id = profile.id.clone();
        let last = if profile.last_used > 0 {
            chrono::DateTime::from_timestamp(profile.last_used, 0)
                .map(|d| {
                    t!(
                        "profiles-last-opened",
                        when = d
                            .with_timezone(&chrono::Local)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    )
                })
                .unwrap_or_default()
        } else {
            t!("profiles-never-opened").to_owned()
        };
        div()
            .id(SharedString::from(format!("profile-{}", profile.id)))
            .role(Role::RadioButton)
            .aria_label(profile.name.clone())
            .aria_toggled(if chosen {
                Toggled::True
            } else {
                Toggled::False
            })
            .focusable()
            .tab_stop(true)
            .px_3()
            .py_2()
            .flex()
            .items_center()
            .gap_3()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .when(chosen, |d| d.bg(rgb(c.soft)))
            .when(!chosen, |d| d.hover(move |s| s.bg(rgb(c.surface))))
            .child(icon_el(
                "people",
                18.,
                if chosen { c.accent } else { c.muted },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(profile.name.clone()),
                            )
                            .when(starts, |d| {
                                d.child(
                                    div()
                                        .text_size(px(11.))
                                        .px_1()
                                        .rounded(px(radius_sm()))
                                        .bg(rgb(c.surface))
                                        .text_color(rgb(c.muted))
                                        .child(t!("profiles-starts-by-default")),
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(c.muted))
                            .truncate()
                            .child(profile.path.display().to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(c.muted))
                            .child(last),
                    ),
            )
            .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                this.chosen = id.clone();
                this.removing = Removing::No;
                cx.notify();
                if e.click_count() >= 2 {
                    this.start(w, cx);
                }
            }))
    }
}

impl Render for Manager {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Colors::new(system_dark(window), Accent::from_key(""));
        let bar = window::detached_bar("profiles-titlebar", c).child(
            div()
                .text_size(px(13.))
                .text_color(rgb(c.muted))
                .child(t!("profiles-window-title")),
        );
        let bar = window::detached_titlebar(bar, c, |_, _, cx| cx.quit(), window, cx);
        let chosen = self.chosen_profile();
        let default_chosen = self.chosen == DEFAULT_ID;
        let mut list = div()
            .id("profiles-list")
            .debug_selector(|| "profiles-list".into())
            .role(Role::RadioGroup)
            .aria_label(t!("profiles-window-title"))
            .flex()
            .flex_col()
            .gap_1()
            .p_1()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border));
        for profile in self.registry.list() {
            list = list.child(self.row(&profile, c, cx));
        }
        let ask = self.registry.ask_at_start;
        let ask_toggle = div()
            .id("profiles-ask")
            .debug_selector(|| "profiles-ask".into())
            .role(Role::CheckBox)
            .aria_label(t!("profiles-ask-at-start"))
            .aria_toggled(if ask { Toggled::True } else { Toggled::False })
            .focusable()
            .tab_stop(true)
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .text_size(px(13.))
            .child(
                div()
                    .size(px(16.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(if ask { c.accent } else { c.border }))
                    .when(ask, |d| d.bg(rgb(c.accent)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(ask, |d| d.child(icon_el("check", 12., c.on_accent))),
            )
            .child(t!("profiles-ask-at-start"))
            .on_click(cx.listener(|this, _, _, cx| {
                let ask = !this.registry.ask_at_start;
                if let Err(e) = this.registry.set_ask_at_start(ask) {
                    this.error = Some(format!("{e:#}"));
                }
                cx.notify();
            }));
        let name_field = div()
            .id("profiles-name")
            .debug_selector(|| "profiles-name".into())
            .flex_1()
            .min_w(px(180.))
            .child(field(Input::new(&self.name), c, false));
        let editing = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(name_field)
            .child(self.button(
                "profiles-create",
                t!("profiles-create"),
                Tone::Plain,
                c,
                cx,
                Self::create,
            ))
            .child(self.button(
                "profiles-rename",
                t!("profiles-rename"),
                Tone::Plain,
                c,
                cx,
                Self::rename,
            ));
        let mut actions = div().flex().flex_wrap().items_center().gap_2();
        if !default_chosen {
            actions = actions
                .child(self.button(
                    "profiles-unlist",
                    if self.removing == Removing::Unlist {
                        t!("profiles-confirm-unlist")
                    } else {
                        t!("profiles-unlist")
                    },
                    if self.removing == Removing::Unlist {
                        Tone::Danger
                    } else {
                        Tone::Plain
                    },
                    c,
                    cx,
                    |this, _, cx| this.remove(false, cx),
                ))
                .child(self.button(
                    "profiles-delete",
                    if self.removing == Removing::Delete {
                        t!("profiles-confirm-delete")
                    } else {
                        t!("profiles-delete")
                    },
                    if self.removing == Removing::Delete {
                        Tone::Danger
                    } else {
                        Tone::Plain
                    },
                    c,
                    cx,
                    |this, _, cx| this.remove(true, cx),
                ));
        }
        if chosen.as_ref().map(|p| p.id.as_str()) != Some(self.registry.start_with().as_str()) {
            actions = actions.child(self.button(
                "profiles-make-default",
                t!("profiles-start-by-default"),
                Tone::Plain,
                c,
                cx,
                |this, _, cx| {
                    let id = this.chosen.clone();
                    if let Err(e) = this.registry.set_start_with(&id) {
                        this.error = Some(format!("{e:#}"));
                    }
                    cx.notify();
                },
            ));
        }
        let footer = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .child(ask_toggle)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(
                        "profiles-quit",
                        t!("profiles-quit"),
                        Tone::Plain,
                        c,
                        cx,
                        |_, _, cx| cx.quit(),
                    ))
                    .child(self.button(
                        "profiles-start",
                        &match &chosen {
                            Some(p) => t!("profiles-start-with", name = p.name.clone()),
                            None => t!("profiles-start").to_owned(),
                        },
                        Tone::Primary,
                        c,
                        cx,
                        Self::start,
                    )),
            );
        div()
            .id("profiles")
            .debug_selector(|| "profiles".into())
            .key_context("ProfileManager")
            .track_focus(&self.focus)
            .on_action(|_: &Quit, _, cx| cx.quit())
            .map(|d| window::window_frame(d, c, window))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c.bg))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(px(14.))
            .child(bar)
            .child(
                div()
                    .id("profiles-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(icon_el("people", 28., c.accent))
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(t!("profiles-choose")),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("profiles-explained")),
                    )
                    .child(list)
                    .child(editing)
                    .child(actions)
                    .when(self.removing == Removing::Delete, |d| {
                        d.child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(c.danger))
                                .child(t!("profiles-delete-warning")),
                        )
                    })
                    .children(self.error.clone().map(|e| {
                        div()
                            .id("profiles-error")
                            .debug_selector(|| "profiles-error".into())
                            .role(Role::Alert)
                            .text_size(px(12.))
                            .text_color(rgb(c.danger))
                            .child(e)
                    })),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .px_6()
                    .py_3()
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .child(footer),
            )
    }
}
