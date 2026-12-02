//! Autocrypt's encryption recommendation in the composer (Autocrypt 1.1
//! §2.3): worked out off the window's thread for the draft's sender and
//! recipients as they're written, and shown as a suggestion only. It never
//! turns Encrypt on by itself: "encrypt" offers a button that does,
//! "discourage" warns (and asks before sending), "disable" says Picacho
//! has no key yet for some recipient.
use super::*;
use crate::manage::openpgp::{Keyring, Recommendation};

/// How long after the last change to the sender or recipients the
/// recommendation is worked out: not at every key typed.
const SETTLE: Duration = Duration::from_millis(250);

/// What a recommendation is worked out for: the sender, the recipient
/// fields as written, the message the draft answers and the keyring then.
/// The keyring is told apart by identity, held weakly: its allocation
/// can't be reused for a newer one while held, and an old keyring's keys
/// aren't kept alive by an open composer.
#[derive(Clone)]
pub(super) struct AutocryptAsk {
    from: String,
    lists: [SharedString; 3],
    original: String,
    ring: std::sync::Weak<Keyring>,
}

impl PartialEq for AutocryptAsk {
    fn eq(&self, other: &Self) -> bool {
        self.from == other.from
            && self.lists == other.lists
            && self.original == other.original
            && std::sync::Weak::ptr_eq(&self.ring, &other.ring)
    }
}

/// The composer's Autocrypt recommendation.
#[derive(Default)]
pub(super) struct AutocryptHint {
    /// What was last asked: the draft as it is now, or `None` when there
    /// is nothing to recommend (S/MIME, or no OpenPGP key of yours).
    asked: Option<AutocryptAsk>,
    /// The latest answer and what it was for, shown until a newer one
    /// comes (so it doesn't flicker as an address is typed); `None` in it
    /// when there is none (no recipients, too many, or one not readable).
    answer: Option<(AutocryptAsk, Option<Recommendation>)>,
    /// Whether the message the draft answers came encrypted, by its id:
    /// found once (reading it may mean decrypting it).
    answers_encrypted: Option<(String, bool)>,
    /// The suggestion to encrypt was put away, until the recommendation
    /// changes.
    dismissed: bool,
}

impl Composer {
    /// What the recommendation is to be worked out for, the draft as it
    /// is now: `None` where Autocrypt has nothing to say, as only OpenPGP
    /// (not S/MIME) mail carries it and you need a key of your own.
    fn autocrypt_ask(&self, cx: &App) -> Option<AutocryptAsk> {
        if self.draft.smime || self.sending {
            return None;
        }
        let ring = self.backend.keyring();
        if !ring.has_own() {
            return None;
        }
        Some(AutocryptAsk {
            from: self.from_address(),
            lists: [TO, CC, BCC].map(|i| self.recipients[i].read(cx).value()),
            original: self.draft.original.clone(),
            ring: Arc::downgrade(&ring),
        })
    }

    /// Asks again when the sender, recipients, the message answered or the
    /// keyring changed since last asked. Called as the composer is drawn;
    /// what it costs (reading addresses, keys and peer state, and perhaps
    /// decrypting the message answered) runs on the background executor,
    /// once the fields have settled for `SETTLE`.
    pub(super) fn refresh_autocrypt(&mut self, cx: &mut Context<Self>) {
        let ask = self.autocrypt_ask(cx);
        if ask == self.autocrypt.asked {
            return;
        }
        self.autocrypt.asked = ask.clone();
        let Some(ask) = ask else {
            self.autocrypt.answer = None;
            return;
        };
        // No recipients yet: nothing to recommend, nothing to work out.
        if ask.lists.iter().all(|l| l.trim().is_empty()) {
            self.autocrypt.answer = Some((ask, None));
            return;
        }
        let backend = self.backend.clone();
        let known = self
            .autocrypt
            .answers_encrypted
            .as_ref()
            .filter(|(id, _)| *id == ask.original)
            .map(|(_, encrypted)| *encrypted);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            // Changed again meanwhile: the newer ask works it out.
            let current = this
                .update(cx, |this, _| this.autocrypt.asked.as_ref() == Some(&ask))
                .unwrap_or(false);
            if !current {
                return;
            }
            let work = ask.clone();
            let (encrypted, answer) = cx
                .background_executor()
                // A panic is no recommendation, not the end of the thread.
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        recommend(&backend, &work, known)
                    }))
                    .unwrap_or((false, None))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.autocrypt.asked.as_ref() != Some(&ask) {
                    return;
                }
                this.autocrypt.answers_encrypted = Some((ask.original.clone(), encrypted));
                let before = this.autocrypt.answer.as_ref().and_then(|(_, a)| *a);
                if before != answer {
                    this.autocrypt.dismissed = false;
                }
                this.autocrypt.answer = Some((ask, answer));
                cx.notify();
            });
        })
        .detach();
    }

    /// The recommendation for the draft as it is now, once worked out;
    /// `None` until then, or when there is none.
    pub(in crate::display::ui) fn autocrypt_recommendation(&self) -> Option<Recommendation> {
        let (asked_for, answer) = self.autocrypt.answer.as_ref()?;
        (self.autocrypt.asked.as_ref() == Some(asked_for))
            .then_some(*answer)
            .flatten()
    }

    /// The recommendation shown: the latest, even while a newer one is
    /// worked out; none once there's nothing to recommend.
    fn autocrypt_shown(&self) -> Option<Recommendation> {
        self.autocrypt.asked.as_ref()?;
        self.autocrypt.answer.as_ref().and_then(|(_, a)| *a)
    }

    /// Whether the latest answer came for a reply to encrypted mail.
    fn autocrypt_for_encrypted_reply(&self) -> bool {
        self.autocrypt
            .answers_encrypted
            .as_ref()
            .is_some_and(|(id, encrypted)| *encrypted && *id == self.draft.original)
    }

    /// What the Encrypt button's tip adds about the recommendation, if
    /// anything: only what is worth knowing before choosing.
    pub(super) fn autocrypt_tip(&self) -> Option<&'static str> {
        match (self.autocrypt_shown()?, self.draft.encrypt) {
            (Recommendation::Encrypt, false) => Some(t!("composer-autocrypt-tip-encrypt")),
            (Recommendation::Discourage, _) => Some(t!("composer-autocrypt-tip-discourage")),
            (Recommendation::Disable, _) => Some(t!("composer-autocrypt-tip-disable")),
            _ => None,
        }
    }

    /// The doubt sending asks about (`send_doubts`): encrypting where
    /// Autocrypt discourages it (§2.3: "the MUA should display a warning
    /// or ask for confirmation").
    pub(super) fn autocrypt_doubt(&self, d: &Draft) -> Option<String> {
        (d.encrypt && self.autocrypt_recommendation() == Some(Recommendation::Discourage))
            .then(|| t!("composer-autocrypt-discouraged-doubt").to_owned())
    }

    /// Turns Encrypt on, as the suggestion's button does.
    fn take_autocrypt_suggestion(&mut self, cx: &mut Context<Self>) {
        self.draft.encrypt = true;
        self.changed(cx);
    }

    /// The bar under the fields saying what Autocrypt recommends, where it
    /// is worth saying: a suggestion to encrypt (with a button that does,
    /// and one that puts it away), or, while encrypting, that some
    /// recipient may not read it or has no key here yet.
    pub(super) fn autocrypt_banner(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let c = self.colors;
        let (icon, color, text, offer) = match (self.autocrypt_shown()?, self.draft.encrypt) {
            (Recommendation::Encrypt, false) if !self.autocrypt.dismissed => (
                "lock",
                c.accent,
                if self.autocrypt_for_encrypted_reply() {
                    t!("composer-autocrypt-suggests-encrypting-reply")
                } else {
                    t!("composer-autocrypt-suggests-encrypting")
                },
                true,
            ),
            (Recommendation::Discourage, true) => (
                "warning",
                c.warning,
                t!("composer-autocrypt-discourages-encrypting"),
                false,
            ),
            (Recommendation::Disable, true) => (
                "key-round",
                c.muted,
                t!("composer-autocrypt-no-key-yet"),
                false,
            ),
            _ => return None,
        };
        let button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.into())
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
        };
        Some(
            div()
                .id("compose-autocrypt")
                .debug_selector(|| "compose-autocrypt".into())
                .role(Role::Status)
                .aria_label(text)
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
                .child(icon_el(icon, 14., color))
                .child(div().flex_1().min_w_0().child(text))
                .when(offer, |d| {
                    d.child(
                        button(
                            "compose-autocrypt-encrypt",
                            t!("composer-autocrypt-encrypt"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.take_autocrypt_suggestion(cx))),
                    )
                    .child(
                        button(
                            "compose-autocrypt-dismiss",
                            t!("composer-autocrypt-not-now"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.autocrypt.dismissed = true;
                            cx.notify();
                        })),
                    )
                }),
        )
    }
}

/// Works out the recommendation for `ask` (on the background executor):
/// whether the message it answers came encrypted (`known` when already
/// found), and the recommendation, `None` without recipients or with one
/// that can't be read as an address.
fn recommend(
    backend: &Backend,
    ask: &AutocryptAsk,
    known: Option<bool>,
) -> (bool, Option<Recommendation>) {
    let encrypted = known.unwrap_or_else(|| {
        !ask.original.is_empty()
            && backend
                .store
                .message(&ask.original)
                .ok()
                .flatten()
                .is_some_and(|m| backend.answering(&m).encrypted)
    });
    let mut emails = Vec::new();
    for list in &ask.lists {
        match crate::sync::smtp::recipients(list) {
            Ok(people) => emails.extend(people.into_iter().map(|(_, email)| email)),
            // Still being written: nothing to say yet.
            Err(_) => return (encrypted, None),
        }
    }
    if emails.is_empty() {
        return (encrypted, None);
    }
    let answer = backend.autocrypt_recommendation(&ask.from, &emails, encrypted);
    (encrypted, answer)
}
