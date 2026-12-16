//! Changed keys in the composer, for a message going through Tuta: the
//! recipients whose trusted identity key no longer signs the keys Tuta
//! gives for them (`Backend::tuta_key_changes`), worked out off the
//! window's thread once the recipients settle. Tuta won't send to them
//! until their new key is accepted: the bar says who, and **Accept new
//! keys** takes them (Settings → the account → Tuta security compares and
//! verifies them).
use super::*;

/// How long after the last change to the recipients they're checked: a
/// lookup per recipient goes to Tuta, so not at every key typed.
const SETTLE: Duration = Duration::from_millis(800);
/// The most recipients checked.
const MOST: usize = 50;

/// What the check is for: the sending account and the recipient fields as
/// written.
#[derive(Clone)]
pub(super) struct KeysAsk {
    account: Account,
    lists: [SharedString; 3],
}

impl PartialEq for KeysAsk {
    fn eq(&self, other: &Self) -> bool {
        self.account.id == other.account.id && self.lists == other.lists
    }
}

/// The composer's changed-keys warning.
#[derive(Default)]
pub(super) struct TutaKeys {
    /// The draft as it is now; `None` when it doesn't go through Tuta.
    asked: Option<KeysAsk>,
    /// The latest answer and what it was for, shown until a newer one
    /// comes.
    answer: Option<(KeysAsk, Vec<String>)>,
    accepting: bool,
    /// Why accepting the new keys failed.
    error: Option<String>,
}

impl Composer {
    fn tuta_keys_ask(&self, cx: &App) -> Option<KeysAsk> {
        if self.sending {
            return None;
        }
        let account = self
            .accounts
            .iter()
            .find(|a| a.id == self.draft.account && a.tuta())?
            .clone();
        Some(KeysAsk {
            account,
            lists: [TO, CC, BCC].map(|i| self.recipients[i].read(cx).value()),
        })
    }

    /// Checks again when the account or recipients changed since last
    /// checked. Called as the composer is drawn; the lookups run on the
    /// background executor once the fields have settled for `SETTLE`.
    pub(super) fn refresh_tuta_keys(&mut self, cx: &mut Context<Self>) {
        let ask = self.tuta_keys_ask(cx);
        if ask == self.tuta_keys.asked {
            return;
        }
        self.tuta_keys.asked = ask.clone();
        let Some(ask) = ask else {
            self.tuta_keys.answer = None;
            return;
        };
        let emails = recipients_of(&ask.lists);
        if emails.is_empty() {
            self.tuta_keys.answer = Some((ask, Vec::new()));
            return;
        }
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            let current = this
                .update(cx, |this, _| this.tuta_keys.asked.as_ref() == Some(&ask))
                .unwrap_or(false);
            if !current {
                return;
            }
            let account = ask.account.clone();
            let changed = cx
                .background_executor()
                .spawn(async move {
                    // A panic or a failed lookup is no warning, not the end
                    // of the thread: Tuta still refuses the send itself.
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend
                            .tuta_key_changes(&account, &emails)
                            .unwrap_or_default()
                    }))
                    .unwrap_or_default()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.tuta_keys.asked.as_ref() != Some(&ask) {
                    return;
                }
                this.tuta_keys.answer = Some((ask, changed));
                cx.notify();
            });
        })
        .detach();
    }

    /// The recipients with changed keys, as last found.
    pub(in crate::display::ui) fn tuta_changed_keys(&self) -> &[String] {
        if self.tuta_keys.asked.is_none() {
            return &[];
        }
        self.tuta_keys
            .answer
            .as_ref()
            .map_or(&[], |(_, changed)| changed.as_slice())
    }

    /// Takes Tuta's new keys for the recipients warned of, then checks
    /// again.
    fn accept_tuta_keys(&mut self, cx: &mut Context<Self>) {
        let Some((ask, changed)) = self.tuta_keys.answer.clone() else {
            return;
        };
        if changed.is_empty() || self.tuta_keys.accepting {
            return;
        }
        self.tuta_keys.accepting = true;
        self.tuta_keys.error = None;
        cx.notify();
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let account = ask.account.clone();
            let accepted = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.tuta_accept_keys(&account, &changed)
                    }))
                    .unwrap_or_else(|_| Err(anyhow::anyhow!(t!("tuta-keys-accept-failed"))))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.tuta_keys.accepting = false;
                match accepted {
                    // Asked again, from the fields as they are now.
                    Ok(()) => this.tuta_keys.asked = None,
                    Err(e) => this.tuta_keys.error = Some(format!("{e:#}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The bar under the fields naming recipients whose keys changed, with
    /// a button that accepts their new keys.
    pub(super) fn tuta_keys_banner(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let changed = self.tuta_changed_keys();
        if changed.is_empty() {
            return None;
        }
        let c = self.colors;
        let text = match &self.tuta_keys.error {
            Some(e) => e.clone(),
            None => t!(
                "composer-tuta-keys-changed",
                count = changed.len(),
                addresses = changed.join(", ")
            ),
        };
        let label = if self.tuta_keys.accepting {
            t!("composer-tuta-keys-accepting")
        } else {
            t!("composer-tuta-keys-accept")
        };
        Some(
            div()
                .id("compose-tuta-keys")
                .debug_selector(|| "compose-tuta-keys".into())
                .role(Role::Alert)
                .aria_label(text.clone())
                .flex_shrink_0()
                .px_4()
                .py_2()
                .flex()
                .items_center()
                .gap_2()
                .border_b_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.soft))
                .text_size(px(12.))
                .child(icon_el("warning", 14., c.danger))
                .child(div().flex_1().min_w_0().child(text))
                .child(
                    div()
                        .id("compose-tuta-keys-accept")
                        .debug_selector(|| "compose-tuta-keys-accept".into())
                        .role(Role::Button)
                        .aria_label(label)
                        .px_2()
                        .py(px(3.))
                        .rounded(px(radius_xs()))
                        .flex_shrink_0()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.accent))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.border)))
                        .child(label)
                        .on_click(cx.listener(|this, _, _, cx| this.accept_tuta_keys(cx))),
                ),
        )
    }
}

/// The addresses in the recipient fields, at most `MOST`; a field still
/// being written (not read as addresses yet) adds none.
pub(super) fn recipients_of(lists: &[SharedString]) -> Vec<String> {
    let mut out: Vec<String> = lists
        .iter()
        .filter_map(|l| crate::sync::smtp::recipients(l).ok())
        .flatten()
        .map(|(_, email)| email)
        .collect();
    out.sort_by_key(|e| e.to_lowercase());
    out.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    out.truncate(MOST);
    out
}

#[cfg(test)]
#[path = "tuta_keys_tests.rs"]
mod tests;
