//! Settings → Developer. Its General subtab, above Config: a diagnostics
//! summary to copy into a bug report, where Picacho keeps its files, and on
//! a desktop the phone layout preview (`manage::developer`). Its Logs
//! subtab: the logs' last lines.
use super::*;
use crate::manage::developer::{self as dev, Preview};
use crate::manage::paths;
use crate::sync::app_config::{self, DefaultSource, Source};
use std::path::{Path, PathBuf};

/// How many of a log's last lines are shown.
const LOG_LINES: usize = 40;
/// How much of a log's end is read for them.
const LOG_TAIL_BYTES: u64 = 32 * 1024;
/// The logs shown: the window's process and the background one.
const LOGS: [&str; 2] = ["picacho", "background"];
/// Whether files can be opened in the system's file manager (not phones).
const CAN_OPEN: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// Developer's subtabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum DevTab {
    /// Diagnostics, data locations and the phone preview.
    #[default]
    General,
    /// Config: the values builds take from .env, set in the app.
    Config,
    /// The logs' last lines.
    Logs,
    /// Sync Diagnostics (`account_diagnostics`): off until turned on;
    /// then each account's servers, connections, syncs and checks.
    Sync,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum DevAction {
    /// Shows a subtab (the logs are read on showing theirs).
    Tab(DevTab),
    /// Copies the diagnostics summary.
    CopyDiagnostics,
    /// Reads the logs' last lines again.
    RefreshLogs,
    /// Opens a folder in the file manager.
    OpenFolder(PathBuf),
    /// Turns the phone layout preview on or off (from the next window).
    PreviewOn(bool),
    /// Saves the preview's room above and below.
    SavePreview,
    /// Forgets the preview's choices: back to the environment's.
    PreviewDefault,
}

pub(super) struct DevUi {
    /// The subtab shown.
    tab: DevTab,
    top: Entity<InputState>,
    bottom: Entity<InputState>,
    /// Each log's last lines (`None`: there's no log yet).
    logs: Vec<(&'static str, Option<String>)>,
    loading_logs: bool,
    /// What the preview's last change found.
    preview_status: Option<(bool, String)>,
}

/// An inset as the field shows it: empty when not chosen here.
fn inset_text(value: Option<f32>) -> String {
    value.map(|v| format!("{v}")).unwrap_or_default()
}

impl DevUi {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let saved = dev::saved();
        let (top, bottom) = dev::env_insets();
        let field = |placeholder: String, value: String, window: &mut Window, cx: &mut App| {
            let state = input(&placeholder, false, window, cx);
            state.update(cx, |s, cx| s.set_text(value, window, cx));
            state
        };
        Self {
            tab: DevTab::default(),
            top: field(format!("{top}"), inset_text(saved.top), window, cx),
            bottom: field(format!("{bottom}"), inset_text(saved.bottom), window, cx),
            logs: Vec::new(),
            loading_logs: false,
            preview_status: None,
        }
    }

    /// Enter in an inset's field saves.
    pub(super) fn subscribe(
        &self,
        window: &mut Window,
        cx: &mut Context<MailApp>,
    ) -> Vec<Subscription> {
        [&self.top, &self.bottom]
            .into_iter()
            .map(|state| {
                cx.subscribe_in(state, window, |this, _, event, w, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.dev_action(DevAction::SavePreview, w, cx);
                    }
                })
            })
            .collect()
    }

    /// The inset fields, for the phone's keyboard.
    pub(super) fn fields(&self) -> [&Entity<InputState>; 2] {
        [&self.top, &self.bottom]
    }
}

/// A log's last `LOG_LINES` lines, if there's a log.
fn tail(path: &Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = crate::sys::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let start = len.saturating_sub(LOG_TAIL_BYTES);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<&str> = text.lines().collect();
    // The first line read may have begun before what was read.
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    let from = lines.len().saturating_sub(LOG_LINES);
    Some(lines[from..].join("\n"))
}

/// What the diagnostics summary says: the build, the platform, the preview
/// and where each Config value comes from. No values, paths or addresses.
pub(super) fn diagnostics() -> String {
    let channel = match option_env!("PICACHO_CHANNEL") {
        Some(channel) if !channel.is_empty() => channel,
        _ => "stable",
    };
    let mut features = Vec::new();
    if cfg!(feature = "stalls") {
        features.push("stalls");
    }
    let mut out = vec![
        format!("Picacho {} ({channel})", env!("CARGO_PKG_VERSION")),
        format!(
            "Build: {}, {}/{}, features: {}",
            if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            },
            std::env::consts::OS,
            std::env::consts::ARCH,
            if features.is_empty() {
                "none".to_owned()
            } else {
                features.join(", ")
            }
        ),
        format!(
            "Phone layout preview: {}",
            if dev::preview_on() { "on" } else { "off" }
        ),
        format!(
            "Config changed outside Picacho: {}",
            if app_config::outside_change().is_some() {
                "yes"
            } else {
                "no"
            }
        ),
        "Config:".to_owned(),
    ];
    for key in app_config::KEYS {
        let from = match app_config::resolve(key.name) {
            (Some(_), Source::Settings) => "Developer Settings",
            (None, Source::Settings) => "turned off in Developer Settings",
            (_, Source::Default) => match app_config::default_source(key) {
                DefaultSource::Environment => "environment",
                DefaultSource::Build => "build",
                DefaultSource::None => "not set",
            },
        };
        out.push(format!("  {}: {from}", key.name));
    }
    out.join("\n")
}

/// Reads an inset as typed: empty is `None` (the environment's); anything
/// but a number of points from 0 to `MAX_INSET` is refused.
fn typed_inset(text: &str) -> Result<Option<f32>, ()> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    text.parse::<f32>()
        .ok()
        .filter(|v| v.is_finite() && (0. ..=dev::MAX_INSET).contains(v))
        .map(Some)
        .ok_or(())
}

impl MailApp {
    pub(super) fn dev_action(&mut self, action: DevAction, w: &mut Window, cx: &mut Context<Self>) {
        match action {
            DevAction::Tab(tab) => {
                self.developer.tab = tab;
                self.settings_scroll.set_offset(point(px(0.), px(0.)));
                if tab == DevTab::Logs {
                    self.dev_action(DevAction::RefreshLogs, w, cx);
                }
                if tab == DevTab::Sync {
                    self.load_diagnostics(cx);
                }
            }
            DevAction::CopyDiagnostics => {
                cx.write_to_clipboard(ClipboardItem::new_string(diagnostics()));
                self.notice(t!("developer-diagnostics-copied"), false, cx);
            }
            DevAction::RefreshLogs => {
                if self.developer.loading_logs {
                    return;
                }
                self.developer.loading_logs = true;
                self.task(
                    cx,
                    |_| {
                        let dir = paths::logs_dir();
                        Ok(LOGS
                            .into_iter()
                            .map(|name| {
                                let log = dir
                                    .as_ref()
                                    .and_then(|d| tail(&d.join(format!("{name}.log"))));
                                (name, log)
                            })
                            .collect::<Vec<_>>())
                    },
                    |this, result, _| {
                        this.developer.loading_logs = false;
                        this.developer.logs = result.unwrap_or_default();
                    },
                );
            }
            DevAction::OpenFolder(dir) => {
                let opened = crate::sys::fs::create_dir_all(&dir)
                    .map_err(anyhow::Error::from)
                    .and_then(|()| open::that_detached(&dir).map_err(anyhow::Error::from));
                if let Err(e) = opened {
                    self.notice(
                        t!("developer-couldnt-open-folder", error = e.to_string()),
                        true,
                        cx,
                    );
                }
            }
            DevAction::PreviewOn(on) => {
                let preview = Preview {
                    on: Some(on),
                    ..dev::saved()
                };
                self.save_preview(preview, cx);
            }
            DevAction::SavePreview => {
                let top = typed_inset(&Self::value(&self.developer.top, cx));
                let bottom = typed_inset(&Self::value(&self.developer.bottom, cx));
                let (Ok(top), Ok(bottom)) = (top, bottom) else {
                    self.developer.preview_status =
                        Some((false, t!("developer-preview-bad-inset").into()));
                    cx.notify();
                    return;
                };
                let preview = Preview {
                    top,
                    bottom,
                    ..dev::saved()
                };
                self.save_preview(preview, cx);
            }
            DevAction::PreviewDefault => {
                Self::set(&self.developer.top, "", w, cx);
                Self::set(&self.developer.bottom, "", w, cx);
                self.save_preview(Preview::default(), cx);
            }
        }
        cx.notify();
    }

    fn save_preview(&mut self, preview: Preview, cx: &mut Context<Self>) {
        let store = self.backend.store.clone();
        self.developer.preview_status = Some(match dev::save(&store, preview) {
            Ok(()) => (true, t!("developer-preview-saved").into()),
            Err(e) => (false, format!("{e:#}")),
        });
        cx.notify();
    }

    /// Developer's subtabs, as a segmented control.
    pub(super) fn developer_tabs(&self, cx: &Context<Self>) -> Div {
        let tab = self.developer.tab;
        self.segmented(
            "developer-tabs",
            [
                (t!("developer-tab-general"), DevTab::General),
                (t!("app-config-title"), DevTab::Config),
                (t!("developer-tab-logs"), DevTab::Logs),
                (t!("diagnostics-tab"), DevTab::Sync),
            ]
            .into_iter()
            .map(|(label, t)| {
                (
                    label.to_owned(),
                    Action::Developer(DevAction::Tab(t)),
                    tab == t,
                )
            })
            .collect(),
            cx,
        )
        .max_w(px(480.))
    }

    /// The subtab shown.
    pub(super) fn developer_tab(&self) -> DevTab {
        self.developer.tab
    }

    /// Developer's General sections.
    pub(super) fn developer_tools(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut out = vec![
            self.diagnostics_group(cx).into_any_element(),
            self.locations_group(cx).into_any_element(),
        ];
        if CAN_OPEN {
            out.push(self.preview_group(cx).into_any_element());
        }
        out
    }

    fn caption_text(&self, text: impl Into<SharedString>) -> Div {
        let c = self.colors();
        div()
            .text_size(c.ts(12.))
            .text_color(rgb(c.muted))
            .child(text.into())
    }

    fn mono(&self, text: impl Into<SharedString>) -> Div {
        let c = self.colors();
        div()
            .min_w_0()
            .overflow_hidden()
            .text_size(c.ts(11.))
            .font_family(theme::mono_font().unwrap_or_else(|| "monospace".into()))
            .child(text.into())
    }

    fn diagnostics_group(&self, cx: &Context<Self>) -> Div {
        let rows = Rows::new().row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    self.setting_label(
                        t!("developer-diagnostics"),
                        t!("developer-diagnostics-caption"),
                    )
                    .flex_1()
                    .min_w(px(180.)),
                )
                .child(self.button(
                    "developer-copy-diagnostics",
                    t!("developer-copy-diagnostics"),
                    "copy",
                    Action::Developer(DevAction::CopyDiagnostics),
                    false,
                    cx,
                )),
        );
        self.settings_group(t!("developer-diagnostics-title"), rows)
    }

    /// The Logs subtab: each log's last lines.
    pub(super) fn logs_group(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let ui = &self.developer;
        let mut rows = Rows::new();
        let logs_dir = paths::logs_dir();
        let mut header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                self.setting_label(t!("developer-logs"), t!("developer-logs-caption"))
                    .flex_1()
                    .min_w(px(180.)),
            )
            .child(
                self.button(
                    "developer-refresh-logs",
                    t!("developer-refresh-logs"),
                    "refresh",
                    Action::Developer(DevAction::RefreshLogs),
                    false,
                    cx,
                )
                .when(ui.loading_logs, |d| d.opacity(0.6)),
            );
        if CAN_OPEN && let Some(dir) = logs_dir.clone() {
            header = header.child(self.button(
                "developer-open-logs",
                t!("developer-open-folder"),
                "folder-open",
                Action::Developer(DevAction::OpenFolder(dir)),
                false,
                cx,
            ));
        }
        rows = rows.row(header);
        for (name, log) in &ui.logs {
            let id = SharedString::from(format!("developer-log-{name}"));
            let selector = id.to_string();
            rows = rows.row(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("{name}.log")),
                    )
                    .child(
                        self.scroll_boxes
                            .column(id)
                            .debug_selector(move || selector)
                            .max_h(px(220.))
                            .p_2()
                            .rounded(px(radius_sm()))
                            .bg(rgb(c.bg))
                            .border_1()
                            .border_color(rgb(c.border))
                            .child(match log {
                                Some(text) if !text.trim().is_empty() => {
                                    self.mono(text.clone()).flex().flex_col().children(
                                        text.lines()
                                            .map(|l| div().child(l.to_owned()))
                                            .collect::<Vec<_>>(),
                                    )
                                }
                                Some(_) => self.caption_text(t!("developer-log-empty")),
                                None => self.caption_text(t!("developer-log-none")),
                            }),
                    ),
            );
        }
        self.settings_group(t!("developer-logs-title"), rows)
    }

    fn locations_group(&self, cx: &Context<Self>) -> Div {
        let data = self.backend.store.path.clone();
        let mut places: Vec<(&'static str, &'static str, Option<PathBuf>)> = vec![
            ("data", t!("developer-location-data"), Some(data.clone())),
            (
                "settings",
                t!("developer-location-settings"),
                Some(paths::config_dir_for(&data)),
            ),
            (
                "state",
                t!("developer-location-state"),
                Some(paths::state_dir_for(&data)),
            ),
            (
                "cache",
                t!("developer-location-cache"),
                Some(paths::cache_dir_for(&data)),
            ),
            (
                "models",
                t!("developer-location-models"),
                Some(paths::models_dir_for(&data)),
            ),
            (
                "log-folder",
                t!("developer-location-logs"),
                paths::logs_dir(),
            ),
        ];
        if CAN_OPEN {
            places.push((
                "profiles",
                t!("developer-location-profiles"),
                paths::profiles_dir(),
            ));
        }
        let mut rows = Rows::new();
        for (id, title, dir) in places {
            let Some(dir) = dir else { continue };
            let control = div()
                .flex()
                .items_center()
                .gap_2()
                .min_w_0()
                .child(self.mono(dir.display().to_string()).flex_1())
                .when(CAN_OPEN, |d| {
                    d.child(self.button(
                        SharedString::from(format!("developer-open-{id}")),
                        t!("developer-open-folder"),
                        "folder-open",
                        Action::Developer(DevAction::OpenFolder(dir.clone())),
                        false,
                        cx,
                    ))
                });
            rows = rows.row(self.setting(title, "", control));
        }
        rows = rows.row(self.setting(
            t!("developer-location-keychain"),
            t!("developer-location-keychain-caption"),
            self.mono(crate::manage::store::SECRET_SERVICE),
        ));
        self.settings_group(t!("developer-locations-title"), rows)
    }

    fn preview_group(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let ui = &self.developer;
        let saved = dev::saved();
        let on = dev::preview_on();
        let text_field = |id: &'static str, state: &Entity<InputState>| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .w(px(120.))
                .child(field(Input::new(state), c, false))
        };
        let (env_top, env_bottom) = dev::env_insets();
        let mut rows = Rows::new()
            .row(
                self.toggle_row(
                    t!("developer-preview"),
                    &if saved.on.is_some() {
                        t!("developer-preview-caption-set").to_owned()
                    } else if dev::env_on() {
                        t!("developer-preview-caption-env-on").to_owned()
                    } else {
                        t!("developer-preview-caption-env-off").to_owned()
                    },
                    self.switch(
                        "developer-preview".into(),
                        on,
                        Action::Developer(DevAction::PreviewOn(!on)),
                        cx,
                    )
                    .debug_selector(|| "developer-preview".into()),
                ),
            )
            .row(self.setting_row(
                t!("developer-preview-top"),
                &t!("developer-preview-inset-caption", points = env_top),
                text_field("developer-preview-top", &ui.top),
            ))
            .row(self.setting_row(
                t!("developer-preview-bottom"),
                &t!("developer-preview-inset-caption", points = env_bottom),
                text_field("developer-preview-bottom", &ui.bottom),
            ));
        let status = ui.preview_status.as_ref().map(|(ok, said)| {
            div()
                .text_color(rgb(if *ok { c.accent } else { c.danger }))
                .child(said.clone())
        });
        rows = rows.row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("developer-preview-status")
                        .debug_selector(|| "developer-preview-status".into())
                        .flex_1()
                        .min_w(px(160.))
                        .text_size(c.ts(12.))
                        .children(status),
                )
                .when(saved != Preview::default(), |d| {
                    d.child(self.button(
                        "developer-preview-default",
                        t!("app-config-use-default"),
                        "",
                        Action::Developer(DevAction::PreviewDefault),
                        false,
                        cx,
                    ))
                })
                .child(self.button(
                    "developer-preview-save",
                    t!("app-config-save"),
                    "save",
                    Action::Developer(DevAction::SavePreview),
                    true,
                    cx,
                )),
        );
        self.settings_group(t!("developer-preview-title"), rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn a_logs_tail_is_its_last_lines() {
        let dir = crate::sys::temp_dir().join(format!("picacho-tail-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("picacho.log");
        let text: String = (0..100).map(|i| format!("line {i}\n")).collect();
        crate::sys::fs::write(&path, text).unwrap();
        let tail = tail(&path).unwrap();
        assert_eq!(tail.lines().count(), LOG_LINES);
        assert!(tail.starts_with("line 60"));
        assert!(tail.ends_with("line 99"));
        assert_eq!(super::tail(&dir.join("missing.log")), None);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn insets_are_read_as_typed() {
        assert_eq!(typed_inset(""), Ok(None));
        assert_eq!(typed_inset(" 20 "), Ok(Some(20.)));
        assert!(typed_inset("-1").is_err());
        assert!(typed_inset("lots").is_err());
        assert!(typed_inset("1000").is_err());
    }

    /// The summary names every Config value's source, and none of their
    /// values.
    #[test]
    fn diagnostics_name_sources_not_values() {
        let text = diagnostics();
        assert!(text.contains(env!("CARGO_PKG_VERSION")));
        for key in app_config::KEYS {
            assert!(text.contains(key.name), "{}", key.name);
            // Long enough not to be a word the summary uses anyway.
            if let Some(value) = app_config::get(key.name).filter(|v| v.len() > 8) {
                assert!(!text.contains(&value), "{}", key.name);
            }
        }
    }
}
