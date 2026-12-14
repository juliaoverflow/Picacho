//! Security keys (`manage/hardware.rs`): Settings → Encryption's list of
//! OpenPGP cards and PKCS#11 tokens, adding them, unlocking them with their
//! PIN, and the reader's offer to unlock one for a message encrypted to it.
//! On phones and tablets each of these runs inside a `phone_cards::Tap`, so
//! a key may be held to the device or plugged in meanwhile; the prompt
//! asking for it is `key_prompt`.
use super::*;
use crate::manage::hardware::{Kind, SecurityKey};
use crate::manage::openpgp::card::CardInfo;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SecurityKeyAction {
    /// Looks for OpenPGP cards connected now.
    FindCards,
    /// Adds a connected card (its ident) as your OpenPGP key.
    AddCard(String),
    /// Adds the S/MIME identities on the tokens the module field names,
    /// or wherever they are found when it is empty.
    AddToken,
    /// Unlocks a key (its PIN's id) with the PIN field.
    Unlock(String),
    /// Reads the open message again with the keys unlocked (a phone's key
    /// held to it or plugged in).
    Read,
    /// Stops waiting for a key to be held to the phone or plugged in.
    CancelWait,
    Lock(String),
    Remove(String),
}

/// What Settings and the reader show of security keys.
#[derive(Default)]
pub(super) struct SecurityKeys {
    /// Cards found connected, or why none could be looked for.
    pub cards: Option<Result<Vec<CardInfo>, String>>,
    pub busy: bool,
    pub error: Option<String>,
    /// The open message, when it is encrypted to a locked security key
    /// (on a phone, to any: an unlocked one may not be held to it).
    pub needed: Option<String>,
    /// What a phone asks for while it waits for a key
    /// (`phone_cards::waiting`), and whether that's being followed.
    pub waiting: Option<crate::sync::phone_cards::Waiting>,
    pub watching: bool,
}

impl MailApp {
    /// Whether security keys can be used here: computers through the
    /// smart card service (PC/SC) and PKCS#11 modules, phones and tablets
    /// over USB and NFC (`phone_cards`). The desktop's preview of a phone
    /// reaches none.
    pub(super) fn security_keys_available(&self) -> bool {
        #[cfg(test)]
        if let Some(on) = self.mobile.fake_phone_keys {
            return on;
        }
        !self.mobile.on || crate::sync::phone_cards::supported()
    }

    /// `task`, with a key that may be held to the phone or plugged in
    /// meanwhile (`phone_cards::Tap`): someone is waiting on this.
    pub(super) fn key_task<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        self.watch_key_prompt(cx);
        self.task(
            cx,
            move |b| {
                let _tap = crate::sync::phone_cards::Tap::new();
                job(b)
            },
            done,
        );
    }

    /// Follows what a phone asks for while it waits for a key, for
    /// `key_prompt`: once, for as long as Picacho runs.
    fn watch_key_prompt(&mut self, cx: &mut Context<Self>) {
        if !self.mobile.on || self.hw.watching || cfg!(test) {
            return;
        }
        self.hw.watching = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                let now = crate::sync::phone_cards::waiting();
                let alive = this.update(cx, |this, cx| {
                    if this.hw.waiting != now {
                        this.hw.waiting = now;
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    /// On a phone, while a key is waited for: what to do, with Cancel. Not
    /// where the system shows its own sheet (iOS's NFC sheet).
    pub(super) fn key_prompt(&self, cx: &Context<Self>) -> Option<AnyElement> {
        use crate::sync::phone_cards::Waiting;
        let waiting = self.hw.waiting?;
        if waiting == Waiting::Hold && crate::sync::phone_cards::system_sheet() {
            return None;
        }
        let c = self.colors();
        let text = match waiting {
            Waiting::Hold => t!("security-keys-waiting-hold"),
            Waiting::PlugIn => t!("security-keys-waiting-plug-in"),
        };
        Some(
            div()
                .id("security-key-prompt")
                .debug_selector(|| "security-key-prompt".into())
                .absolute()
                .inset_0()
                .occlude()
                .bg(rgba(0x0a121c66))
                .flex()
                .items_end()
                .justify_center()
                .child(
                    div()
                        .id("security-key-prompt-card")
                        .role(Role::Alert)
                        .aria_label(text)
                        .m_4()
                        .mb_8()
                        .p_5()
                        .w_full()
                        .max_w(px(420.))
                        .rounded(px(radius_lg()))
                        .bg(rgb(c.raised))
                        .border_1()
                        .border_color(rgb(c.border))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_4()
                        .child(icon_el("lock", 32., c.accent))
                        .child(div().text_size(c.ts(16.)).text_center().child(text))
                        .child(self.button(
                            "security-key-prompt-cancel",
                            t!("security-keys-cancel"),
                            "x",
                            Action::SecurityKey(SecurityKeyAction::CancelWait),
                            false,
                            cx,
                        )),
                )
                .into_any_element(),
        )
    }

    /// Settings → Encryption's Security keys section.
    pub(super) fn security_keys_section(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let keys = self.backend.security_keys();
        let busy = self.hw.busy;
        let list = if keys.is_empty() {
            div()
                .px_4()
                .py_3()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("security-keys-none-yet"))
                .into_any_element()
        } else {
            div()
                .id("security-keys")
                .flex()
                .flex_col()
                .role(Role::List)
                .aria_label(t!("security-keys-title"))
                .children(keys.iter().map(|k| self.security_key_row(k, cx)))
                .into_any_element()
        };
        let pin = div()
            .id("security-key-pin")
            .debug_selector(|| "security-key-pin".into())
            .w(px(220.))
            .max_w_full()
            .child(field(Input::new(self.hw_pin.shown(cx)), c, busy));
        let cards = match &self.hw.cards {
            None => None,
            Some(Err(e)) => Some(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(e.clone())
                    .into_any_element(),
            ),
            Some(Ok(found)) if found.is_empty() => Some(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("security-keys-no-new-cards"))
                    .into_any_element(),
            ),
            Some(Ok(found)) => Some(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(found.iter().map(|card| {
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(icon_el("lock", 14., c.muted))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(c.ts(12.))
                                    .child(card.name.clone())
                                    .child(
                                        div().text_size(c.ts(11.)).text_color(rgb(c.muted)).child(
                                            match card.tries {
                                                Some(tries) => t!(
                                                    "security-keys-card-facts",
                                                    ident = card.ident.clone(),
                                                    tries = tries
                                                ),
                                                None => card.ident.clone(),
                                            },
                                        ),
                                    ),
                            )
                            .child(self.button(
                                format!("security-key-add-{}", card.ident),
                                t!("security-keys-add"),
                                "plus",
                                Action::SecurityKey(SecurityKeyAction::AddCard(card.ident.clone())),
                                true,
                                cx,
                            ))
                    }))
                    .into_any_element(),
            ),
        };
        // A phone loads no PKCS#11 module: PIV cards are read themselves.
        let phone = self.mobile.on;
        let openpgp = self.setting(
            t!("security-keys-openpgp-cards"),
            if phone {
                t!("security-keys-openpgp-cards-caption-phone")
            } else {
                t!("security-keys-openpgp-cards-caption")
            },
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    self.button(
                        "security-keys-find",
                        if busy {
                            t!("security-keys-looking")
                        } else {
                            t!("security-keys-find-cards")
                        },
                        "search",
                        Action::SecurityKey(SecurityKeyAction::FindCards),
                        false,
                        cx,
                    )
                    .when(busy, |d| d.opacity(0.6)),
                )
                .children(cards),
        );
        let suggested = crate::manage::smime::token::suggested_modules();
        let pkcs11 = self.setting(
            if phone {
                t!("security-keys-piv")
            } else {
                t!("security-keys-pkcs11")
            },
            &if phone {
                t!("security-keys-piv-caption-phone").to_owned()
            } else if suggested.is_empty() {
                t!("security-keys-pkcs11-caption").to_owned()
            } else {
                t!("security-keys-pkcs11-found", modules = suggested.join(", "))
            },
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .when(!phone, |d| {
                    d.child(
                        div()
                            .id("security-key-module")
                            .w(px(320.))
                            .max_w_full()
                            .child(field(Input::new(self.hw_module.shown(cx)), c, busy)),
                    )
                })
                .child(self.button(
                    "security-keys-add-token",
                    t!("security-keys-add-from-token"),
                    "plus",
                    Action::SecurityKey(SecurityKeyAction::AddToken),
                    false,
                    cx,
                )),
        );
        let rows = Rows::new()
            .row(self.setting(
                t!("security-keys-pin"),
                t!("security-keys-pin-caption"),
                pin,
            ))
            .row(openpgp)
            .row(pkcs11);
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.section(t!("security-keys-title")))
            .child(
                div()
                    .rounded(px(radius_lg()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.raised))
                    .overflow_hidden()
                    .child(list),
            )
            .child(self.settings_group("", rows))
            .when_some(self.hw.error.clone(), |d, e| {
                d.child(
                    div()
                        .id("security-key-error")
                        .role(Role::Alert)
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(e),
                )
            })
            .into_any_element()
    }

    fn security_key_row(&self, k: &SecurityKey, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let kind = match k.kind {
            Kind::OpenPgpCard => t!("security-keys-kind-openpgp"),
            Kind::Pkcs11 => t!("security-keys-kind-smime"),
        };
        let state = if k.unlocked {
            t!("security-keys-unlocked")
        } else {
            t!("security-keys-locked")
        };
        let id = k.id.clone();
        div()
            .id(SharedString::from(format!("security-key-{id}")))
            .role(Role::ListItem)
            .aria_label(format!("{}, {kind}, {state}", k.name))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_3()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(icon_el(
                "lock",
                16.,
                if k.unlocked { c.accent } else { c.muted },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(k.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .truncate()
                            .child(
                                [kind.to_owned(), state.to_owned(), k.addresses.join(", ")]
                                    .iter()
                                    .filter(|s| !s.is_empty())
                                    .cloned()
                                    .collect::<Vec<_>>()
                                    .join(" · "),
                            ),
                    ),
            )
            .child(if k.unlocked {
                self.button(
                    format!("security-key-lock-{id}"),
                    t!("security-keys-lock"),
                    "lock",
                    Action::SecurityKey(SecurityKeyAction::Lock(id.clone())),
                    false,
                    cx,
                )
            } else {
                self.button(
                    format!("security-key-unlock-{id}"),
                    t!("security-keys-unlock"),
                    "lock",
                    Action::SecurityKey(SecurityKeyAction::Unlock(id.clone())),
                    true,
                    cx,
                )
            })
            .child(self.button(
                format!("security-key-remove-{id}"),
                t!("security-keys-remove"),
                "trash",
                Action::SecurityKey(SecurityKeyAction::Remove(id)),
                false,
                cx,
            ))
    }

    /// The reader's offer, above a message encrypted to a locked security
    /// key: its PIN, and Unlock for each locked key.
    pub(super) fn security_key_card(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.security_keys_available() || self.hw.needed.as_deref() != Some(m.id.as_str()) {
            return None;
        }
        let c = self.colors();
        let locked: Vec<SecurityKey> = self.backend.locked_security_keys();
        // A phone's unlocked key may just not be held to it: it's asked for.
        let tap = locked.is_empty() && self.mobile.on;
        if locked.is_empty() && !tap {
            return None;
        }
        Some(
            div()
                .id("security-key-needed")
                .debug_selector(|| "security-key-needed".into())
                .mb_4()
                .p_3()
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(icon_el("lock", 14., c.accent))
                        .child(if tap {
                            t!("security-keys-message-needs-tap")
                        } else {
                            t!("security-keys-message-needs-key")
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .when(!tap, |d| {
                            d.child(div().w(px(200.)).max_w_full().child(field(
                                Input::new(self.hw_pin.shown(cx)),
                                c,
                                self.hw.busy,
                            )))
                        })
                        .when(tap, |d| {
                            d.child(self.button(
                                "security-key-reader-read",
                                t!("security-keys-read-with-key"),
                                "lock",
                                Action::SecurityKey(SecurityKeyAction::Read),
                                true,
                                cx,
                            ))
                        })
                        .children(locked.into_iter().map(|k| {
                            self.button(
                                format!("security-key-reader-unlock-{}", k.id),
                                &t!("security-keys-unlock-named", name = k.name.clone()),
                                "lock",
                                Action::SecurityKey(SecurityKeyAction::Unlock(k.id.clone())),
                                true,
                                cx,
                            )
                        })),
                )
                .when_some(self.hw.error.clone(), |d, e| {
                    d.child(
                        div()
                            .id("security-key-reader-error")
                            .role(Role::Alert)
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.danger))
                            .child(e),
                    )
                })
                .into_any_element(),
        )
    }

    /// After a message is read: whether it stays encrypted for want of a
    /// locked security key, for the reader's offer.
    pub(super) fn check_security_key_needed(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if self.hw.needed.as_ref().is_some_and(|id| *id != m.id) {
            self.hw.needed = None;
        }
        // Nothing to offer where none can be unlocked.
        if !self.security_keys_available() {
            return;
        }
        let id = m.id.clone();
        let mail = m.clone();
        let unlocked_too = self.mobile.on;
        self.task(
            cx,
            move |b| Ok(b.needs_security_key(&mail, unlocked_too)),
            move |this, result, cx| {
                if result.unwrap_or(false) && this.selected.as_ref() == Some(&id) {
                    this.hw.needed = Some(id);
                    cx.notify();
                }
            },
        );
    }

    pub(super) fn security_key_action(
        &mut self,
        action: SecurityKeyAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if action == SecurityKeyAction::CancelWait {
            crate::sync::phone_cards::cancel();
            return;
        }
        self.hw.error = None;
        if !self.security_keys_available() {
            return;
        }
        match action {
            SecurityKeyAction::CancelWait => {}
            SecurityKeyAction::FindCards => {
                if self.hw.busy {
                    return;
                }
                self.hw.busy = true;
                self.key_task(
                    cx,
                    |b| b.connected_cards(),
                    |this, result, cx| {
                        this.hw.busy = false;
                        this.hw.cards = Some(result.map_err(|e| format!("{e:#}")));
                        cx.notify();
                    },
                );
            }
            SecurityKeyAction::AddCard(ident) => {
                let Some(card) = self
                    .hw
                    .cards
                    .as_ref()
                    .and_then(|c| c.as_ref().ok())
                    .and_then(|c| c.iter().find(|c| c.ident == ident))
                    .cloned()
                else {
                    return;
                };
                let pin = Self::value(&self.hw_pin, cx);
                Self::set(&self.hw_pin, "", w, cx);
                self.hw.busy = true;
                self.key_task(
                    cx,
                    move |b| b.add_card(&card, "", &pin),
                    move |this, result, cx| {
                        this.hw.busy = false;
                        match result {
                            Ok(key) => {
                                if let Some(Ok(cards)) = this.hw.cards.as_mut() {
                                    cards.retain(|c| c.ident != key.ident);
                                }
                                this.notice(t!("security-keys-added", name = key.name), false, cx);
                            }
                            Err(e) => this.hw.error = Some(format!("{e:#}")),
                        }
                        cx.notify();
                    },
                );
            }
            SecurityKeyAction::AddToken => {
                let module = Self::value(&self.hw_module, cx);
                let pin = Self::value(&self.hw_pin, cx);
                Self::set(&self.hw_pin, "", w, cx);
                self.hw.busy = true;
                self.key_task(
                    cx,
                    move |b| b.add_token_identities(&module, &pin),
                    move |this, result, cx| {
                        this.hw.busy = false;
                        match result {
                            Ok(added) => this.notice(
                                t!("security-keys-certificates-added", count = added.len()),
                                false,
                                cx,
                            ),
                            Err(e) => this.hw.error = Some(format!("{e:#}")),
                        }
                        cx.notify();
                    },
                );
            }
            SecurityKeyAction::Unlock(id) => {
                let pin = Self::value(&self.hw_pin, cx);
                Self::set(&self.hw_pin, "", w, cx);
                if pin.trim().is_empty() {
                    self.hw.error = Some(t!("security-keys-enter-the-pin").into());
                    return;
                }
                self.hw.busy = true;
                // A phone's key may be held to it only now: the open message
                // is read while it's there. A computer's stays plugged in.
                let open = self.mobile.on.then(|| self.key_reread()).flatten();
                self.key_task(
                    cx,
                    move |b| {
                        b.unlock_security_key(&id, &pin)?;
                        if let Some((a, m)) = open {
                            let _ = b.read(&a, &m);
                        }
                        Ok(())
                    },
                    Self::key_reread_done,
                );
            }
            SecurityKeyAction::Read => {
                if self.hw.busy {
                    return;
                }
                let Some((a, m)) = self.key_reread() else {
                    return;
                };
                self.hw.busy = true;
                self.key_task(
                    cx,
                    move |b| {
                        b.forget_verdicts();
                        let read = b.read(&a, &m)?;
                        anyhow::ensure!(
                            !b.needs_security_key(&read, true),
                            t!("security-keys-none-found")
                        );
                        Ok(())
                    },
                    Self::key_reread_done,
                );
            }
            SecurityKeyAction::Lock(id) => self.backend.lock_security_key(&id),
            SecurityKeyAction::Remove(id) => {
                if let Err(e) = self.backend.remove_security_key(&id) {
                    self.hw.error = Some(format!("{e:#}"));
                }
            }
        }
        cx.notify();
    }

    /// The open message and its account, to read again once a key is
    /// unlocked or held to the phone.
    fn key_reread(&self) -> Option<(Account, Mail)> {
        let m = self.selected_mail()?;
        Some((self.account_of(&m)?, m))
    }

    /// After a key was unlocked (or held to the phone) for the open
    /// message: it is read again with the key.
    fn key_reread_done(&mut self, result: anyhow::Result<()>, cx: &mut Context<Self>) {
        self.hw.busy = false;
        match result {
            Ok(()) => {
                self.hw.needed = None;
                if let Some(id) = self.selected.take() {
                    self.select(id, cx);
                }
            }
            Err(e) => self.hw.error = Some(format!("{e:#}")),
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, two_accounts};
    use super::*;
    use std::prelude::v1::test;

    #[gpui::test]
    fn security_keys_show_in_encryption_settings(cx: &mut gpui::TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Encryption), cx);
        frame(cx);
        assert!(
            cx.debug_bounds("security-key-pin").is_some(),
            "the PIN field is shown"
        );
        // Unlocking without a PIN says so, and asks nothing of a key.
        act(
            &view,
            Action::SecurityKey(SecurityKeyAction::Unlock(
                "openpgp-card:0006:00000001".into(),
            )),
            cx,
        );
        view.read_with(cx, |app, _| {
            assert_eq!(
                app.hw.error.as_deref(),
                Some(t!("security-keys-enter-the-pin"))
            );
        });
    }
}
