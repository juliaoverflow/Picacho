//! Settings → Backup & Sync → Move Calendars and Contacts
//! (`Backend::move_collection`): to leave a service such as EteSync, or to
//! keep a collection end-to-end encrypted in a Pinal or Proton account.
use super::*;
use crate::manage::backend::dav_server::{Holds, Moved, Offered, move_targets};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum MoveAction {
    /// `Offered::id`s.
    From(String),
    To(String),
    Remove(bool),
    Go,
}

#[derive(Default)]
pub(super) struct MoveUi {
    offered: Vec<Offered>,
    from: Option<String>,
    to: Option<String>,
    remove: bool,
    moving: bool,
}

fn label(o: &Offered) -> String {
    let kind = match o.holds {
        Holds::Calendar => t!("dav-server-holds-calendar"),
        Holds::Tasks => t!("dav-server-holds-tasks"),
        Holds::Notes => t!("dav-server-holds-notes"),
        Holds::Contacts => t!("dav-server-holds-contacts"),
    };
    if o.place.is_empty() || o.place == o.name {
        format!("{} · {kind}", o.name)
    } else {
        format!("{} · {} · {kind}", o.name, o.place)
    }
}

impl MailApp {
    pub(super) fn load_pim_move(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| Ok(b.dav_offered()),
            |this, result: anyhow::Result<Vec<Offered>>, cx| {
                if let Ok(offered) = result {
                    let ui = &mut this.pim_move;
                    // A move may have deleted what was chosen.
                    if ui
                        .from
                        .as_ref()
                        .is_some_and(|f| !offered.iter().any(|o| &o.id == f))
                    {
                        ui.from = None;
                    }
                    if ui
                        .to
                        .as_ref()
                        .is_some_and(|t| !offered.iter().any(|o| &o.id == t))
                    {
                        ui.to = None;
                    }
                    ui.offered = offered;
                }
                cx.notify();
            },
        );
    }

    fn move_targets_shown(&self) -> Vec<&Offered> {
        let ui = &self.pim_move;
        match &ui.from {
            Some(from) => move_targets(&ui.offered, from),
            None => Vec::new(),
        }
    }

    pub(super) fn pim_move_action(&mut self, action: MoveAction, cx: &mut Context<Self>) {
        match action {
            MoveAction::From(id) => {
                self.pim_move.from = Some(id);
                self.pim_move.to = None;
            }
            MoveAction::To(id) => self.pim_move.to = Some(id),
            MoveAction::Remove(on) => self.pim_move.remove = on,
            MoveAction::Go => {
                let ui = &self.pim_move;
                let (Some(from), Some(to)) = (ui.from.clone(), ui.to.clone()) else {
                    return;
                };
                if ui.moving {
                    return;
                }
                let remove = ui.remove;
                self.pim_move.moving = true;
                self.task(
                    cx,
                    move |b| b.move_collection(&from, &to, remove),
                    move |this, result: anyhow::Result<Moved>, cx| {
                        this.pim_move.moving = false;
                        match result {
                            Ok(m) if m.failed > 0 => this.notice(
                                t!(
                                    "pim-move-some-failed",
                                    error = m.first_error.unwrap_or_default()
                                ),
                                true,
                                cx,
                            ),
                            Ok(m) if remove && !m.removed => {
                                this.notice(t!("pim-move-moved-kept", n = m.copied), false, cx)
                            }
                            Ok(m) if remove => {
                                this.notice(t!("pim-move-moved", n = m.copied), false, cx)
                            }
                            Ok(m) => this.notice(t!("pim-move-copied", n = m.copied), false, cx),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        this.load_pim_move(cx);
                    },
                );
            }
        }
        cx.notify();
    }

    pub(super) fn pim_move_rows(&self, cx: &Context<Self>) -> Rows {
        let ui = &self.pim_move;
        let c = self.colors();
        let act = |a: MoveAction| Action::PimMove(a);
        let mut rows = Rows::new().row(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("pim-move-caption")),
        );
        if ui.offered.is_empty() {
            return rows;
        }
        let from_options = ui
            .offered
            .iter()
            .map(|o| {
                (
                    label(o),
                    act(MoveAction::From(o.id.clone())),
                    ui.from.as_deref() == Some(&o.id),
                )
            })
            .collect();
        rows = rows.row(self.setting_row(
            t!("pim-move-from"),
            "",
            self.dropdown("pim-move-from", from_options, cx),
        ));
        if ui.from.is_none() {
            return rows;
        }
        let targets = self.move_targets_shown();
        if targets.is_empty() {
            return rows.row(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("pim-move-nowhere")),
            );
        }
        let to_options = targets
            .iter()
            .map(|o| {
                (
                    label(o),
                    act(MoveAction::To(o.id.clone())),
                    ui.to.as_deref() == Some(&o.id),
                )
            })
            .collect();
        rows = rows.row(self.setting_row(
            t!("pim-move-to"),
            "",
            self.dropdown("pim-move-to", to_options, cx),
        ));
        rows = rows.row(self.switch_setting(
            t!("pim-move-remove"),
            t!("pim-move-remove-caption"),
            "pim-move-remove".into(),
            ui.remove,
            act(MoveAction::Remove(!ui.remove)),
            cx,
        ));
        let (Some(from), Some(to)) = (
            ui.from
                .as_ref()
                .and_then(|f| ui.offered.iter().find(|o| &o.id == f)),
            ui.to
                .as_ref()
                .and_then(|t| ui.offered.iter().find(|o| &o.id == t)),
        ) else {
            return rows;
        };
        let go = if ui.moving {
            self.button(
                "pim-move-go",
                t!("pim-move-moving"),
                "",
                act(MoveAction::Go),
                false,
                cx,
            )
        } else if ui.remove {
            self.button(
                "pim-move-go",
                t!("pim-move-move"),
                "",
                Self::ask(
                    t!("pim-move-confirm-title"),
                    t!("pim-move-confirm-body", from = label(from), to = label(to)),
                    t!("pim-move-move"),
                    act(MoveAction::Go),
                ),
                true,
                cx,
            )
        } else {
            self.button(
                "pim-move-go",
                t!("pim-move-copy"),
                "",
                act(MoveAction::Go),
                true,
                cx,
            )
        };
        rows.row(div().flex().justify_end().child(go))
    }
}
