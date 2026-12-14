//! A Proton account's Proton Drive in its Settings (Settings → the account
//! → Proton Drive): My files, or what others shared with the account, a
//! folder at a time, its path above to go back up; files downloaded (saved
//! where the person chooses, decrypted here, their signatures checked) and
//! uploaded (encrypted here); folders made; files and folders renamed,
//! moved to another folder (picked with Move…, then Move here in the
//! folder), and moved to Drive's trash.
use super::*;
use crate::manage::backend::proton_apps::{DriveFolder, Place, Signed, movable};

/// The most entries shown of a folder.
const SHOWN: usize = 500;

#[derive(Default)]
pub(super) struct Browser {
    /// Browsing what others shared with the account, rather than My files.
    pub shared: bool,
    /// The folders opened below the root: (place, name).
    pub path: Vec<(Place, String)>,
    pub folder: Option<Result<DriveFolder, String>>,
    pub loading: bool,
    pub busy: bool,
    /// The entry being renamed.
    pub renaming: Option<Place>,
    /// Entries picked to move, waiting for a folder.
    pub moving: Vec<Place>,
}

pub(super) struct DriveUi {
    pub browsers: HashMap<String, Browser>,
    pub name: LazyInput,
    pub rename: LazyInput,
}

impl Default for DriveUi {
    fn default() -> Self {
        Self {
            browsers: HashMap::new(),
            name: LazyInput::new(|| t!("proton-drive-folder-name").to_string(), false),
            rename: LazyInput::new(|| t!("proton-drive-new-name").to_string(), false),
        }
    }
}

impl DriveUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 2] {
        [&self.name, &self.rename]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum DriveAction {
    /// Shows (again) the folder open, or the root.
    Load(String),
    /// My files (false) or what's shared with the account (true).
    Root(String, bool),
    /// Opens a folder below the one shown: (account, place, name).
    Open(String, Place, String),
    /// Goes back to the path's `n`th folder (0: the root).
    Back(String, usize),
    MakeFolder(String),
    Upload(String),
    /// (account, file, its name)
    Download(String, Place, String),
    /// Opens an entry for renaming, or closes it: (account, it, its name).
    Rename(String, Option<(Place, String)>),
    SaveName(String),
    Trash(String, Place),
    /// Picks an entry to move, or puts it back.
    PickToMove(String, Place),
    /// Moves what was picked into the folder shown.
    MoveHere(String),
    CancelMove(String),
}

impl MailApp {
    /// The folder shown, where new things go.
    fn drive_here(&self, id: &str) -> Option<Place> {
        let b = self.drive_ui.browsers.get(id)?;
        match b.path.last() {
            Some((folder, _)) => Some(folder.clone()),
            None => b
                .folder
                .as_ref()
                .and_then(|f| f.as_ref().ok())
                .and_then(|f| f.place.clone()),
        }
    }

    fn load_drive(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let browser = self.drive_ui.browsers.entry(a.id.clone()).or_default();
        if browser.loading {
            return;
        }
        browser.loading = true;
        let folder = browser.path.last().map(|(f, _)| f.clone());
        let shared = browser.shared;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| match (&folder, shared) {
                (Some(f), _) => b.proton_drive_folder(&a, Some(f)),
                (None, true) => b.proton_drive_shared(&a),
                (None, false) => b.proton_drive_folder(&a, None),
            },
            move |this, result, cx| {
                let browser = this.drive_ui.browsers.entry(key).or_default();
                browser.loading = false;
                browser.folder = Some(result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }

    fn drive_job(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<String> + Send + 'static,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let browser = self.drive_ui.browsers.entry(a.id.clone()).or_default();
        if browser.busy {
            return;
        }
        browser.busy = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                this.drive_ui.browsers.entry(key.clone()).or_default().busy = false;
                match result {
                    Ok(done) => {
                        if !done.is_empty() {
                            this.notice(done, false, cx);
                        }
                        this.load_drive(&key, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    pub(super) fn drive_action(
        &mut self,
        action: DriveAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use DriveAction as D;
        match action {
            D::Load(id) => self.load_drive(&id, cx),
            D::Root(id, shared) => {
                let browser = self.drive_ui.browsers.entry(id.clone()).or_default();
                browser.shared = shared;
                browser.path.clear();
                browser.renaming = None;
                browser.folder = None;
                self.load_drive(&id, cx);
            }
            D::Open(id, folder, name) => {
                let browser = self.drive_ui.browsers.entry(id.clone()).or_default();
                browser.path.push((folder, name));
                browser.renaming = None;
                self.load_drive(&id, cx);
            }
            D::Back(id, n) => {
                let browser = self.drive_ui.browsers.entry(id.clone()).or_default();
                browser.path.truncate(n);
                browser.renaming = None;
                self.load_drive(&id, cx);
            }
            D::MakeFolder(id) => {
                let name = Self::value(&self.drive_ui.name, cx).trim().to_owned();
                if name.is_empty() {
                    self.notice(t!("proton-drive-type-a-name"), true, cx);
                    return;
                }
                let Some(parent) = self.drive_here(&id) else {
                    return;
                };
                Self::set(&self.drive_ui.name, "", w, cx);
                self.drive_job(&id, cx, move |b, a| {
                    b.proton_drive_make_folder(&a, &parent, &name)?;
                    Ok(t!("proton-drive-folder-made").to_owned())
                });
            }
            D::Upload(id) => {
                let Some(parent) = self.drive_here(&id) else {
                    return;
                };
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: true,
                    prompt: Some(t!("proton-drive-upload").into()),
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = picker.await {
                        let _ = this.update(cx, |this, cx| {
                            this.drive_job(&id, cx, move |b, a| {
                                for path in &paths {
                                    b.proton_drive_upload(&a, &parent, path)?;
                                }
                                Ok(t!("proton-drive-uploaded", count = paths.len()))
                            });
                        });
                    }
                })
                .detach();
            }
            D::Download(id, file, name) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let start = self.save_start();
                self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
                    this.task(
                        cx,
                        move |b| {
                            let signed = b.proton_drive_download(&a, &file, target.path())?;
                            target.commit()?;
                            Ok((signed, target.shown()))
                        },
                        |this, result, cx| match result {
                            Ok((signed, place)) => {
                                let said = match signed {
                                    Signed::Verified => {
                                        t!("proton-drive-downloaded", place = place)
                                    }
                                    Signed::Unverified => {
                                        t!("proton-drive-downloaded-unverified", place = place)
                                    }
                                    Signed::Invalid => {
                                        t!("proton-drive-downloaded-bad-signature", place = place)
                                    }
                                };
                                this.notice(said, signed == Signed::Invalid, cx);
                            }
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        },
                    );
                });
            }
            D::Rename(id, entry) => {
                let browser = self.drive_ui.browsers.entry(id).or_default();
                match entry {
                    Some((entry, name)) => {
                        browser.renaming = Some(entry);
                        Self::set(&self.drive_ui.rename, name, w, cx);
                    }
                    None => browser.renaming = None,
                }
                cx.notify();
            }
            D::SaveName(id) => {
                let Some(entry) = self
                    .drive_ui
                    .browsers
                    .get_mut(&id)
                    .and_then(|b| b.renaming.take())
                else {
                    return;
                };
                let name = Self::value(&self.drive_ui.rename, cx).trim().to_owned();
                self.drive_job(&id, cx, move |b, a| {
                    b.proton_drive_rename(&a, &entry, &name)?;
                    Ok(t!("proton-drive-renamed").to_owned())
                });
            }
            D::Trash(id, entry) => self.drive_job(&id, cx, move |b, a| {
                b.proton_drive_trash(&a, std::slice::from_ref(&entry))?;
                Ok(t!("proton-drive-trashed").to_owned())
            }),
            D::PickToMove(id, entry) => {
                let browser = self.drive_ui.browsers.entry(id).or_default();
                match browser.moving.iter().position(|p| *p == entry) {
                    Some(at) => {
                        browser.moving.remove(at);
                    }
                    None => browser.moving.push(entry),
                }
                cx.notify();
            }
            D::MoveHere(id) => {
                let Some(target) = self.drive_here(&id) else {
                    return;
                };
                let items = self
                    .drive_ui
                    .browsers
                    .get(&id)
                    .map(|b| b.moving.clone())
                    .unwrap_or_default();
                if !movable(&items, &target) {
                    self.notice(t!("sync-proton-drive-cant-move-there"), true, cx);
                    return;
                }
                if let Some(b) = self.drive_ui.browsers.get_mut(&id) {
                    b.moving.clear();
                }
                self.drive_job(&id, cx, move |b, a| {
                    b.proton_drive_move(&a, &items, &target)?;
                    Ok(t!("proton-drive-moved", count = items.len()))
                });
            }
            D::CancelMove(id) => {
                if let Some(b) = self.drive_ui.browsers.get_mut(&id) {
                    b.moving.clear();
                }
                cx.notify();
            }
        }
    }

    /// Settings → the account → Proton Drive.
    pub(super) fn proton_drive_rows(&self, a: &Account, cx: &Context<Self>) -> Rows {
        if a.provider != Provider::Proton {
            return Rows::new();
        }
        let c = self.colors();
        let id = a.id.clone();
        let act = |d: DriveAction| Action::ProtonDrive(d);
        let browser = self.drive_ui.browsers.get(&a.id);
        let busy = browser.is_some_and(|b| b.busy || b.loading);
        let reload = self
            .button(
                format!("proton-drive-load-{id}"),
                if browser.is_some_and(|b| b.loading) {
                    t!("settings-looking")
                } else if browser.and_then(|b| b.folder.as_ref()).is_some() {
                    t!("proton-extras-refresh")
                } else {
                    t!("proton-extras-show")
                },
                "refresh",
                act(DriveAction::Load(id.clone())),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        let (browser, folder) = match browser.and_then(|b| b.folder.as_ref().map(|f| (b, f))) {
            None => {
                return Rows::new().row(self.setting_row(
                    t!("proton-drive-title"),
                    t!("proton-drive-caption"),
                    reload,
                ));
            }
            Some((_, Err(e))) => {
                return Rows::new().row(self.setting_row(t!("proton-drive-title"), e, reload));
            }
            Some((b, Ok(f))) => (b, f),
        };
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let rows = Rows::new().row(self.setting_row(
            t!("proton-drive-title"),
            t!("proton-drive-caption"),
            reload,
        ));
        let roots = self.segmented(
            &format!("proton-drive-root-{id}"),
            vec![
                (
                    t!("proton-drive-my-files").to_owned(),
                    act(DriveAction::Root(id.clone(), false)),
                    !browser.shared,
                ),
                (
                    t!("proton-drive-shared-with-me").to_owned(),
                    act(DriveAction::Root(id.clone(), true)),
                    browser.shared,
                ),
            ],
            cx,
        );
        // Where this is: the root, then each folder opened.
        let mut path = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1()
            .child(self.link(
                "proton-drive-root",
                if browser.shared {
                    t!("proton-drive-shared-with-me")
                } else {
                    t!("proton-drive-my-files")
                },
                act(DriveAction::Back(id.clone(), 0)),
                cx,
            ));
        for (i, (_, name)) in browser.path.iter().enumerate() {
            path = path.child(muted("›".into())).child(self.link(
                &format!("proton-drive-path-{i}"),
                name,
                act(DriveAction::Back(id.clone(), i + 1)),
                cx,
            ));
        }
        // In a folder: new things go here. Shared with me's list isn't one.
        let in_folder = folder.place.is_some();
        let mut tools = div().flex().flex_wrap().items_center().gap_2();
        if in_folder {
            tools = tools
                .child(self.button(
                    format!("proton-drive-upload-{id}"),
                    t!("proton-drive-upload"),
                    "upload",
                    act(DriveAction::Upload(id.clone())),
                    false,
                    cx,
                ))
                .child(div().w(px(180.)).child(field(
                    Input::new(self.drive_ui.name.shown(cx)),
                    c,
                    busy,
                )))
                .child(self.button(
                    format!("proton-drive-new-folder-{id}"),
                    t!("proton-drive-new-folder"),
                    "plus",
                    act(DriveAction::MakeFolder(id.clone())),
                    false,
                    cx,
                ));
        }
        if !browser.moving.is_empty() {
            tools = tools.child(muted(t!(
                "proton-drive-picked",
                count = browser.moving.len()
            )));
            if in_folder {
                tools = tools.child(self.button(
                    format!("proton-drive-move-here-{id}"),
                    t!("proton-drive-move-here"),
                    "check",
                    act(DriveAction::MoveHere(id.clone())),
                    true,
                    cx,
                ));
            }
            tools = tools.child(self.button(
                format!("proton-drive-cancel-move-{id}"),
                t!("proton-extras-cancel"),
                "",
                act(DriveAction::CancelMove(id.clone())),
                false,
                cx,
            ));
        }
        let mut list = div().flex().flex_col().gap_1();
        if folder.entries.is_empty() {
            list = list.child(muted(t!("proton-drive-empty").to_owned()));
        }
        for (i, e) in folder.entries.iter().take(SHOWN).enumerate() {
            let picked = browser.moving.contains(&e.place);
            let mut line = div()
                .id(SharedString::from(format!("proton-drive-entry-{i}")))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .text_size(c.ts(12.));
            line = if e.folder {
                line.child(self.link(
                    &format!("proton-drive-open-{i}"),
                    &format!("{}/", e.name),
                    act(DriveAction::Open(
                        id.clone(),
                        e.place.clone(),
                        e.name.clone(),
                    )),
                    cx,
                ))
            } else {
                line.child(div().font_weight(FontWeight::MEDIUM).child(e.name.clone()))
            };
            if let Some(size) = e.size {
                line = line.child(muted(human_size(size)));
            }
            if e.modified > 0 {
                line = line.child(muted(date_full(e.modified)));
            }
            if !e.folder {
                line = line.child(self.button(
                    format!("proton-drive-download-{i}"),
                    t!("proton-drive-download"),
                    "download",
                    act(DriveAction::Download(
                        id.clone(),
                        e.place.clone(),
                        e.name.clone(),
                    )),
                    false,
                    cx,
                ));
            }
            line = line
                .child(self.button(
                    format!("proton-drive-rename-{i}"),
                    t!("proton-extras-rename"),
                    "",
                    act(DriveAction::Rename(
                        id.clone(),
                        Some((e.place.clone(), e.name.clone())),
                    )),
                    false,
                    cx,
                ))
                .when(in_folder, |l| {
                    l.child(self.button(
                        format!("proton-drive-move-{i}"),
                        if picked {
                            t!("proton-drive-unpick")
                        } else {
                            t!("proton-drive-move")
                        },
                        if picked { "check" } else { "" },
                        act(DriveAction::PickToMove(id.clone(), e.place.clone())),
                        false,
                        cx,
                    ))
                })
                .child(self.button(
                    format!("proton-drive-trash-{i}"),
                    t!("proton-drive-trash"),
                    "trash",
                    Self::ask(
                        t!("proton-drive-trash-title"),
                        t!("proton-drive-trash-body", name = e.name.clone()),
                        t!("proton-drive-trash"),
                        act(DriveAction::Trash(id.clone(), e.place.clone())),
                    ),
                    false,
                    cx,
                ));
            list = list.child(line);
            if browser.renaming.as_ref() == Some(&e.place) {
                list = list.child(
                    div()
                        .pl_4()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(220.)).child(field(
                            Input::new(self.drive_ui.rename.shown(cx)),
                            c,
                            busy,
                        )))
                        .child(self.button(
                            format!("proton-drive-save-name-{i}"),
                            t!("server-extras-save"),
                            "check",
                            act(DriveAction::SaveName(id.clone())),
                            true,
                            cx,
                        ))
                        .child(self.button(
                            format!("proton-drive-cancel-name-{i}"),
                            t!("proton-extras-cancel"),
                            "",
                            act(DriveAction::Rename(id.clone(), None)),
                            false,
                            cx,
                        )),
                );
            }
        }
        if folder.truncated || folder.entries.len() > SHOWN {
            list = list.child(muted(t!("proton-drive-more").to_owned()));
        }
        if folder.unreadable > 0 {
            list = list.child(muted(t!(
                "proton-drive-unreadable",
                count = folder.unreadable
            )));
        }
        rows.row(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(roots)
                .child(path)
                .child(tools)
                .child(list),
        )
    }
}
