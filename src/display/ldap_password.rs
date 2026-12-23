//! Settings → Contacts: who a directory (LDAP) takes the sign-in for, and
//! changing the password it's signed in to with.
use super::*;
use crate::manage::backend::contacts::ldap_password::changes_password;
use zeroize::Zeroizing;

#[derive(Clone, Debug)]
pub(in crate::display) enum LdapPasswordAction {
    /// Shows the form for the directory of this contacts source.
    Open(String),
    Cancel,
    Save,
    /// Copies the password the directory chose.
    CopyChosen,
    /// Stops showing it.
    DismissChosen,
}

/// The form, and what a directory answered it with.
pub(in crate::display) struct LdapPasswordUi {
    /// The contacts source it's open for.
    open: Option<String>,
    current: LazyInput,
    new: LazyInput,
    again: LazyInput,
    /// A password the directory chose itself (contacts source, password):
    /// shown until dismissed, as no one else knows it.
    chosen: Option<(String, Zeroizing<String>)>,
}

impl Default for LdapPasswordUi {
    fn default() -> Self {
        Self {
            open: None,
            current: LazyInput::new(String::new, true),
            new: LazyInput::new(String::new, true),
            again: LazyInput::new(String::new, true),
            chosen: None,
        }
    }
}

impl LdapPasswordUi {
    pub(in crate::display) fn inputs(&self) -> [&LazyInput; 3] {
        [&self.current, &self.new, &self.again]
    }
    fn clear(&mut self, w: &mut Window, cx: &mut App) {
        self.open = None;
        for input in self.inputs() {
            input.field_set("".into(), w, cx);
        }
    }
}

impl MailApp {
    /// Who the server of directory `server` says is signed in, where it
    /// said.
    pub(super) fn ldap_identity(&self, server: &crate::sync::carddav::Server) -> Option<Div> {
        let c = self.colors();
        let who = server.ldap.as_ref()?.identity.as_deref()?;
        Some(
            div()
                .min_w_0()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(if who.is_empty() {
                    t!("contacts-ldap-signed-in-as-no-one").to_owned()
                } else {
                    t!("contacts-ldap-signed-in-as", who = who)
                }),
        )
    }

    /// Changing the password of contacts source `id`'s directory; `None`
    /// where it can't be from here.
    pub(super) fn ldap_password_row(
        &self,
        id: &str,
        server: &crate::sync::carddav::Server,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let ui = &self.ldap_password;
        let chosen = ui.chosen.as_ref().filter(|(source, _)| source == id);
        if !changes_password(server) && chosen.is_none() {
            return None;
        }
        let act = Action::LdapPassword;
        let open = ui.open.as_deref() == Some(id);
        let column = || div().flex().flex_col().gap_3();
        Some(
            column()
                .child(self.setting_row(
                    t!("contacts-ldap-password"),
                    t!("contacts-ldap-password-hint"),
                    div().when(!open, |d| {
                        d.child(self.button(
                            format!("contacts-ldap-password-{id}"),
                            t!("contacts-ldap-change-password"),
                            "",
                            act(LdapPasswordAction::Open(id.to_owned())),
                            false,
                            cx,
                        ))
                    }),
                ))
                .when(open, |d| d.child(self.ldap_password_form(cx)))
                .when_some(chosen, |d, (_, password)| {
                    d.child(
                        column()
                            .id("contacts-ldap-password-chosen")
                            .child(self.setting_label(
                                t!("contacts-ldap-password-chosen"),
                                t!("contacts-ldap-password-chosen-hint"),
                            ))
                            .child(div().min_w_0().child(password.to_string()))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(self.button(
                                        "contacts-ldap-password-copy",
                                        t!("contacts-ldap-password-copy"),
                                        "copy",
                                        act(LdapPasswordAction::CopyChosen),
                                        false,
                                        cx,
                                    ))
                                    .child(self.button(
                                        "contacts-ldap-password-done",
                                        t!("contacts-ldap-password-done"),
                                        "",
                                        act(LdapPasswordAction::DismissChosen),
                                        false,
                                        cx,
                                    )),
                            ),
                    )
                }),
        )
    }

    fn ldap_password_form(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let ui = &self.ldap_password;
        let busy = self.contacts_busy;
        let fields = [
            (
                "contacts-ldap-current-password",
                t!("contacts-ldap-current-password"),
                &ui.current,
            ),
            (
                "contacts-ldap-new-password",
                t!("contacts-ldap-new-password"),
                &ui.new,
            ),
            (
                "contacts-ldap-new-password-again",
                t!("contacts-ldap-new-password-again"),
                &ui.again,
            ),
        ];
        div()
            .flex()
            .flex_col()
            .gap_3()
            .max_w(px(420.))
            .children(fields.map(|(id, label, input)| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(label),
                    )
                    .child(
                        div()
                            .id(id)
                            .child(field(Input::new(input.shown(cx)), c, busy)),
                    )
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        self.button(
                            "contacts-ldap-password-save",
                            t!("contacts-ldap-change-password"),
                            "",
                            Action::LdapPassword(LdapPasswordAction::Save),
                            true,
                            cx,
                        )
                        .when(busy, |d| d.opacity(0.6)),
                    )
                    .child(self.button(
                        "contacts-ldap-password-cancel",
                        t!("contacts-cancel"),
                        "",
                        Action::LdapPassword(LdapPasswordAction::Cancel),
                        false,
                        cx,
                    )),
            )
    }

    pub(in crate::display) fn ldap_password_action(
        &mut self,
        action: LdapPasswordAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            LdapPasswordAction::Open(id) => {
                self.ldap_password.clear(w, cx);
                self.ldap_password.open = Some(id);
                self.contacts_error = None;
            }
            LdapPasswordAction::Cancel => {
                self.ldap_password.clear(w, cx);
                self.contacts_error = None;
            }
            LdapPasswordAction::Save => self.save_ldap_password(w, cx),
            LdapPasswordAction::CopyChosen => {
                if let Some((_, password)) = &self.ldap_password.chosen {
                    cx.write_to_clipboard(ClipboardItem::new_string(password.to_string()));
                }
            }
            LdapPasswordAction::DismissChosen => self.ldap_password.chosen = None,
        }
        cx.notify();
    }

    /// Changes the password as the form says. The form keeps what was
    /// typed until the directory has the new one.
    fn save_ldap_password(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self
            .ldap_password
            .open
            .clone()
            .filter(|_| !self.contacts_busy)
        else {
            return;
        };
        let [current, new, again] = self
            .ldap_password
            .inputs()
            .map(|i| Zeroizing::new(i.text(cx)));
        if new != again {
            self.contacts_error = Some(t!("contacts-ldap-passwords-differ").into());
            return;
        }
        self.contacts_busy = true;
        self.contacts_error = None;
        let source = id.clone();
        let window = w.window_handle();
        self.task(
            cx,
            move |b| b.in_contacts_source(&source, || b.change_directory_password(&current, &new)),
            move |this, result, cx| {
                this.contacts_busy = false;
                match result {
                    Ok(changed) => {
                        this.ldap_password.open = None;
                        this.notice(t!("contacts-ldap-password-changed"), false, cx);
                        let own = changed
                            .unsaved
                            .map(|e| t!("contacts-ldap-password-not-saved", error = e));
                        let others = changed.unsaved_for.into_iter().map(|(directory, e)| {
                            t!(
                                "contacts-ldap-password-not-saved-for",
                                directory = directory,
                                error = e
                            )
                        });
                        let unsaved: Vec<String> = own.into_iter().chain(others).collect();
                        this.contacts_error = (!unsaved.is_empty()).then(|| unsaved.join("\n"));
                        this.watch_directories();
                        this.ldap_password.chosen = changed.chosen.map(|p| (id, p));
                        // Emptied once this update is over: the window is
                        // needed to.
                        cx.spawn(async move |this, cx| {
                            let _ = window.update(cx, |_, w, cx| {
                                this.update(cx, |this, cx| {
                                    if this.ldap_password.open.is_none() {
                                        this.ldap_password.clear(w, cx);
                                    }
                                })
                            });
                        })
                        .detach();
                    }
                    Err(e) => this.contacts_error = Some(format!("{e:#}")),
                }
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::ui::tests::{act, frame, open, store};
    use crate::sync::ldap::Directory;
    use crate::sync::ldap::tests::fake::{self, BASE, PasswordChange, Protection, READER};
    use std::prelude::v1::test;

    fn fill(view: &Entity<MailApp>, values: [&str; 3], cx: &mut VisualTestContext) {
        view.update_in(cx, |this, w, cx| {
            for (input, value) in this.ldap_password.inputs().into_iter().zip(values) {
                input.field_set(value.to_owned().into(), w, cx);
            }
        });
    }

    /// Saves the form and waits for the directory's answer.
    fn save(view: &Entity<MailApp>, cx: &mut VisualTestContext) {
        act(view, Action::LdapPassword(LdapPasswordAction::Save), cx);
        let waiting = web_time::Instant::now();
        while view.read_with(cx, |this, _| this.contacts_busy) {
            assert!(waiting.elapsed() < std::time::Duration::from_secs(20));
            crate::sys::thread::sleep(std::time::Duration::from_millis(5));
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn a_directorys_password_is_changed_from_settings(cx: &mut TestAppContext) {
        let f = fake::start(Protection::None, vec![], "old", false);
        f.be(|t| t.passwords = PasswordChange::Works);
        let store = store();
        let server = crate::sync::carddav::Server {
            url: f.url(),
            user: READER.into(),
            ldap: Some(Directory {
                base: BASE.into(),
                identity: Some("cn=reader".into()),
                changes_passwords: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        store
            .set_preference("contacts_server", &serde_json::to_string(&server).unwrap())
            .unwrap();
        let (view, cx) = open(store, cx);
        use super::super::super::calendar_views::{AppView, CalAction};
        act(
            &view,
            Action::Calendar(CalAction::Open(AppView::Contacts)),
            cx,
        );
        act(&view, Action::Calendar(CalAction::Manage(true)), cx);
        frame(cx);
        let open_form = Action::LdapPassword(LdapPasswordAction::Open(String::new()));
        act(&view, open_form.clone(), cx);
        frame(cx);
        let error =
            |cx: &mut VisualTestContext| view.read_with(cx, |this, _| this.contacts_error.clone());
        // The new password written two ways: not sent.
        fill(&view, ["old", "new", "knew"], cx);
        save(&view, cx);
        assert_eq!(
            error(cx).as_deref(),
            Some(t!("contacts-ldap-passwords-differ"))
        );
        assert!(f.seen().binds.is_empty());
        // The current one wrong: said, and what was typed stays.
        fill(&view, ["odd", "new", "new"], cx);
        save(&view, cx);
        assert_eq!(
            error(cx).as_deref(),
            Some(t!("sync-ldap-the-current-password-is-wrong"))
        );
        view.read_with(cx, |this, cx| {
            assert_eq!(this.ldap_password.new.text(cx), "new");
        });
        fill(&view, ["old", "new", "new"], cx);
        save(&view, cx);
        cx.run_until_parked();
        assert_eq!((error(cx), f.password().as_str()), (None, "new"));
        // Closed, and nothing typed left in it.
        view.read_with(cx, |this, cx| {
            assert!(this.ldap_password.open.is_none());
            assert!(
                this.ldap_password
                    .inputs()
                    .iter()
                    .all(|i| i.text(cx).is_empty())
            );
        });
        // One the directory chose is shown until dismissed.
        f.be(|t| t.passwords = PasswordChange::Generates("m4de-up"));
        act(&view, open_form, cx);
        fill(&view, ["new", "newer", "newer"], cx);
        save(&view, cx);
        frame(cx);
        let chosen = |cx: &mut VisualTestContext| {
            view.read_with(cx, |this, _| {
                let chosen = this.ldap_password.chosen.as_ref();
                chosen.map(|(_, password)| password.to_string())
            })
        };
        assert_eq!(chosen(cx).as_deref(), Some("m4de-up"));
        act(
            &view,
            Action::LdapPassword(LdapPasswordAction::DismissChosen),
            cx,
        );
        assert_eq!(chosen(cx), None);
    }

    /// What the listening thread says reaches the address book shown and the
    /// composer's suggestions.
    #[gpui::test]
    fn a_directorys_changes_are_shown_as_they_come(cx: &mut TestAppContext) {
        let (view, cx) = open(store(), cx);
        let suggested =
            |cx: &mut VisualTestContext| view.read_with(cx, |this, _| this.contacts().len());
        let before = suggested(cx);
        view.read_with(cx, |this, _| {
            let card = crate::sync::carddav::Card {
                uid: "ldap-1".into(),
                name: "Ana Silva".into(),
                emails: vec!["ana.new@example.org".into()],
                href: "ldap:uid=ana".into(),
                ..Default::default()
            };
            let mut all = this.backend.contacts();
            all.push(card);
            this.backend.store.set_records("contacts", &all).unwrap();
        });
        assert_eq!(suggested(cx), before);
        view.read_with(cx, |this, _| {
            this.directories_changed.unbounded_send(()).unwrap();
        });
        cx.run_until_parked();
        assert_eq!(suggested(cx), before + 1);
    }
}
