//! Recipient rules in the composer (`manage::compose_rules`): as the
//! sender and recipients settle, the rules' format, signature and
//! encryption are put in the draft, and a bar under the fields says what
//! they did and what stands in the way. Encryption a rule requires can't
//! be turned off, and sending waits until every recipient can be
//! encrypted to (OpenPGP keys not here are looked up first); sending
//! checks again in the background (`Backend::enforce_rules`). A format
//! chosen by hand stays, with a question before sending.
use super::*;
use crate::manage::compose_rules::{
    self, DraftRules, Level, Matcher, Method, Outcome, Readiness, Sender, SignatureOutcome,
};
use crate::manage::composing::Signature;
use crate::manage::openpgp::Keyring;
use crate::manage::smime::Certificates;

/// How long after the last change to the recipients the rules are applied:
/// not at every key typed (an address half typed matches other domains).
const SETTLE: Duration = Duration::from_millis(400);

/// What the rules were last applied for.
#[derive(Clone, Debug, PartialEq, Eq)]
struct RulesKey {
    account: String,
    from: String,
    recipients: Vec<String>,
    internal: Vec<String>,
}

/// What recipients' keys were last checked for, and with which keyring
/// and certificates (told apart by identity, held weakly as Autocrypt's
/// are: `autocrypt::AutocryptAsk`).
#[derive(Clone)]
struct ReadyAsk {
    recipients: Vec<String>,
    ring: std::sync::Weak<Keyring>,
    certs: std::sync::Weak<Certificates>,
}

impl PartialEq for ReadyAsk {
    fn eq(&self, other: &Self) -> bool {
        self.recipients == other.recipients
            && std::sync::Weak::ptr_eq(&self.ring, &other.ring)
            && std::sync::Weak::ptr_eq(&self.certs, &other.certs)
    }
}

/// The composer's state of the rules.
#[derive(Default)]
pub(in crate::display::ui) struct RulesState {
    /// The rules made ready to match, remade when Settings changes them.
    matcher: Option<Rc<Matcher>>,
    key: Option<RulesKey>,
    /// What the rules decide for the draft as it is now.
    pub(super) outcome: Outcome,
    /// Edits since the last change to the recipients, so only the latest
    /// waits out `SETTLE`.
    pending: u64,
    /// The keys last checked, and what was asked.
    readiness: Option<(ReadyAsk, Readiness)>,
    readiness_asked: Option<ReadyAsk>,
    /// Keys were looked up (WKD, keys.openpgp.org) for these recipients
    /// before sending: not again.
    looked_up: Option<Vec<String>>,
    /// They are being looked up now.
    looking_up: bool,
    /// Settings → Composing changed (the rules or the organization's
    /// domains, perhaps): applied again at the next frame.
    options_changed: bool,
}

impl RulesState {
    /// The state to carry to the same draft in another composer (moved to
    /// a window of its own, or back).
    pub(in crate::display::ui) fn carried(&mut self) -> Self {
        Self {
            matcher: self.matcher.take(),
            key: self.key.take(),
            outcome: std::mem::take(&mut self.outcome),
            ..Self::default()
        }
    }
}

/// What the rules say about sending now.
enum SendCheck {
    Go,
    /// Keys are being looked up; sending carries on once they are.
    Wait,
    Blocked(String),
}

impl Composer {
    /// Settings → Composing changed: the rules are applied again (the
    /// composer is told without its window, so at its next frame).
    pub(in crate::display::ui) fn compose_options_changed(&mut self) {
        self.rules.options_changed = true;
    }

    /// At each frame: the rules applied again soon after Settings changed.
    pub(in crate::display::ui) fn reapply_rules_if_changed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if std::mem::take(&mut self.rules.options_changed) {
            // The rules or domains may differ: worked out again, not taken
            // as unchanged for the same recipients.
            self.rules.key = None;
            self.schedule_rules(window, cx);
        }
    }

    /// The rules made ready to match, as Settings has them now.
    fn rules_matcher(&mut self) -> Rc<Matcher> {
        match &self.rules.matcher {
            Some(m) if m.rules() == self.options.recipient_rules.as_slice() => m.clone(),
            _ => {
                let m = Rc::new(Matcher::new(&self.options.recipient_rules));
                self.rules.matcher = Some(m.clone());
                m
            }
        }
    }

    /// The draft's recipients as written; `None` while a field is still
    /// being written (it doesn't read as addresses).
    fn rules_recipients(&self, cx: &App) -> Option<Vec<String>> {
        let mut out = Vec::new();
        for field in [TO, CC, BCC] {
            let list = self.recipients[field].read(cx).value();
            out.extend(
                crate::sync::smtp::recipients(&list)
                    .ok()?
                    .into_iter()
                    .map(|(_, email)| email),
            );
        }
        Some(out)
    }

    /// The signature the sender gets under the rules' `outcome`: a rule's
    /// own, none, or the usual one (none for answers when they get none).
    pub(in crate::display::ui) fn signature_under(&self, outcome: &Outcome) -> Signature {
        if self.answering() && !self.options.signature_on_replies {
            return Signature::default();
        }
        match &outcome.signature {
            SignatureOutcome::Usual => self
                .options
                .signature(&self.draft.account, &self.from_address()),
            SignatureOutcome::None { .. } => Signature::default(),
            SignatureOutcome::Custom { text, .. } => Signature::from_setting(text),
        }
    }

    /// Applies the rules once the recipients have settled for `SETTLE`.
    pub(in crate::display::ui) fn schedule_rules(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.rules.pending += 1;
        let pending = self.rules.pending;
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.rules.pending == pending {
                    this.apply_rules(None, window, cx);
                }
            });
        })
        .detach();
    }

    /// The rules applied as a composer opens. A draft keeps what was
    /// chosen by hand and what the rules changed (`Draft::rules`), so a
    /// saved one is reopened as it was left, the rules applied again to
    /// what wasn't chosen by hand; one never under rules (from before
    /// them, or another app) keeps its format, as if chosen by hand. The
    /// signature in its body is its own (`Draft::signature`), swapped for
    /// the rules' where it is there unchanged.
    pub(in crate::display::ui) fn start_rules(
        &mut self,
        fresh: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Moved from another composer, its state with it.
        if self.rules.key.is_some() {
            self.apply_rules(None, window, cx);
            return;
        }
        if fresh {
            self.draft.rules.get_or_insert_with(Default::default);
            self.apply_rules(None, window, cx);
            return;
        }
        self.draft.rules.get_or_insert(DraftRules {
            format_by_hand: true,
            ..Default::default()
        });
        let before = Signature {
            text: self.draft.signature.clone(),
            html: self.draft.signature_html.clone(),
        };
        self.apply_rules(Some(before), window, cx);
    }

    /// What the draft keeps of the rules, made where it had none.
    fn draft_rules(&mut self) -> &mut DraftRules {
        self.draft.rules.get_or_insert_with(Default::default)
    }

    /// `draft_rules`, read.
    fn kept_rules(&self) -> DraftRules {
        self.draft.rules.unwrap_or_default()
    }

    /// What the rules decide for the draft's sender and recipients now;
    /// `None` while a recipient field is still being written.
    fn resolve_rules(&mut self, cx: &App) -> Option<(RulesKey, Outcome)> {
        let recipients = self.rules_recipients(cx)?;
        let matcher = self.rules_matcher();
        let key = RulesKey {
            account: self.draft.account.clone(),
            from: self.from_address(),
            recipients,
            internal: self.options.internal_domains.clone(),
        };
        let outcome = matcher.resolve(
            &Sender {
                account: &key.account,
                from: &key.from,
                internal_domains: &key.internal,
            },
            &key.recipients,
        );
        Some((key, outcome))
    }

    /// Applies the rules to the draft as it is now, when its sender,
    /// recipients or the rules changed since last applied: the signature
    /// (`before` is the one in the body, when the sender just changed),
    /// the format unless chosen by hand, and encryption. Returns whether
    /// the draft changed.
    pub(in crate::display::ui) fn apply_rules(
        &mut self,
        before: Option<Signature>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((key, outcome)) = self.resolve_rules(cx) else {
            // Still being written: the old sender's signature, if it was
            // just changed, still becomes the new one's.
            if let Some(before) = before {
                self.swap_signature(before, window, cx);
            }
            return false;
        };
        if before.is_none() && self.rules.key.as_ref() == Some(&key) {
            return false;
        }
        self.rules.key = Some(key);
        let old = std::mem::replace(&mut self.rules.outcome, outcome);
        let before = before.unwrap_or_else(|| self.signature_under(&old));
        let mut changed = false;
        // The format first: the signature is then swapped in the format
        // it will be sent in, as the rule wrote it.
        if !self.kept_rules().format_by_hand {
            match self.rules.outcome.format.as_ref().map(|d| d.value) {
                Some(formatted) => {
                    let now = self.draft.formatted;
                    self.draft_rules().format_before.get_or_insert(now);
                    if self.draft.formatted != formatted && !self.editing_source() {
                        self.set_formatted(formatted, window, cx);
                        changed = true;
                    }
                }
                None => {
                    if let Some(was) = self.draft_rules().format_before.take()
                        && self.draft.formatted != was
                    {
                        self.set_formatted(was, window, cx);
                        changed = true;
                    }
                }
            }
        }
        if self.signature() != before {
            self.swap_signature(before, window, cx);
            changed = true;
        }
        changed |= self.apply_rules_encryption();
        if changed {
            self.changed(cx);
        }
        cx.notify();
        changed
    }

    /// Turns encryption on (with the kind required) where a rule requires
    /// it, or back as it was once none does. Returns whether it changed.
    fn apply_rules_encryption(&mut self) -> bool {
        let now = (self.draft.encrypt, self.draft.smime);
        let (required, level, method) = {
            let e = &self.rules.outcome.encryption;
            (e.required(), e.level, e.method)
        };
        if required {
            self.draft_rules().encryption_before.get_or_insert(now);
            self.draft.encrypt = true;
            match method {
                Method::OpenPgp => self.draft.smime = false,
                Method::Smime => self.draft.smime = true,
                _ => {}
            }
        } else if level != Level::Prefer
            && !self.kept_rules().encryption_by_hand
            && let Some((encrypt, smime)) = self.draft_rules().encryption_before.take()
        {
            self.draft.encrypt = encrypt;
            self.draft.smime = smime;
        }
        (self.draft.encrypt, self.draft.smime) != now
    }

    /// What the keys are to be checked for: the recipients, while a rule
    /// asks for encryption at all.
    fn rules_ready_ask(&self) -> Option<ReadyAsk> {
        if self.rules.outcome.encryption.level == Level::Usual || self.sending {
            return None;
        }
        let key = self.rules.key.as_ref()?;
        if key.recipients.is_empty() {
            return None;
        }
        Some(ReadyAsk {
            recipients: key.recipients.clone(),
            ring: Arc::downgrade(&self.backend.keyring()),
            certs: Arc::downgrade(&self.backend.certificates()),
        })
    }

    /// Checks the recipients' keys again when they, the keyring or the
    /// certificates changed (as the composer is drawn); the reading runs
    /// on the background executor.
    pub(in crate::display::ui) fn refresh_rules_readiness(&mut self, cx: &mut Context<Self>) {
        let ask = self.rules_ready_ask();
        if ask == self.rules.readiness_asked {
            return;
        }
        self.rules.readiness_asked = ask.clone();
        let Some(ask) = ask else {
            self.rules.readiness = None;
            return;
        };
        let backend = self.backend.clone();
        let recipients = ask.recipients.clone();
        cx.spawn(async move |this, cx| {
            let ready = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.rules_readiness(&recipients, false)
                    }))
                    .ok()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.rules.readiness_asked.as_ref() != Some(&ask) {
                    return;
                }
                let Some(ready) = ready else { return };
                this.rules.readiness = Some((ask, ready));
                if this.apply_readiness() {
                    this.changed(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The keys as last checked, while still for the draft as it is.
    fn rules_readiness(&self) -> Option<&Readiness> {
        let (asked, ready) = self.rules.readiness.as_ref()?;
        (self.rules.readiness_asked.as_ref() == Some(asked)).then_some(ready)
    }

    /// With the keys known: the kind of encryption that works where either
    /// is allowed, and encryption turned on where a rule prefers it and
    /// every recipient can be encrypted to. Not where chosen by hand.
    fn apply_readiness(&mut self) -> bool {
        if self.kept_rules().encryption_by_hand {
            return false;
        }
        let Some(ready) = self.rules_readiness().cloned() else {
            return false;
        };
        let e = self.rules.outcome.encryption.clone();
        let now = (self.draft.encrypt, self.draft.smime);
        let method = ready.choose(e.method, self.draft.smime);
        match e.level {
            Level::Require if e.conflict.is_none() => {
                self.draft.smime = method == Method::Smime;
            }
            Level::Prefer if !self.draft.encrypt && ready.ready(method) => {
                self.draft_rules().encryption_before.get_or_insert(now);
                self.draft.encrypt = true;
                self.draft.smime = method == Method::Smime;
            }
            _ => {}
        }
        (self.draft.encrypt, self.draft.smime) != now
    }

    /// Encrypt's button: on or off, except off while a rule requires it.
    pub(in crate::display::ui) fn toggle_encrypt(&mut self, cx: &mut Context<Self>) {
        let e = &self.rules.outcome.encryption;
        if self.draft.encrypt && e.required() {
            self.error = Some(t!(
                "composer-rules-encryption-required",
                rule = e.rule(),
                who = e.named()
            ));
            cx.notify();
            return;
        }
        self.draft.encrypt = !self.draft.encrypt;
        self.draft_rules().encryption_by_hand = true;
        self.changed(cx);
    }

    /// The OpenPGP/S/MIME switch, except to a kind a rule doesn't allow.
    pub(in crate::display::ui) fn toggle_protection_kind(&mut self, cx: &mut Context<Self>) {
        let e = &self.rules.outcome.encryption;
        let next = if self.draft.smime {
            Method::OpenPgp
        } else {
            Method::Smime
        };
        if e.required() && !matches!(e.method, Method::Any | Method::Unknown) && e.method != next {
            self.error = Some(t!(
                "composer-rules-kind-required",
                kind = e.method.label(),
                rule = e.rule()
            ));
            cx.notify();
            return;
        }
        self.draft.smime = !self.draft.smime;
        self.draft_rules().encryption_by_hand = true;
        self.changed(cx);
    }

    /// Formatting's button: chosen by hand, the rules leave it.
    pub(in crate::display::ui) fn toggle_formatted(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let kept = self.draft_rules();
        kept.format_by_hand = true;
        kept.format_before = None;
        let on = !self.draft.formatted;
        self.set_formatted(on, window, cx);
    }

    /// Before sending: the rules applied to the draft as it is now, and
    /// what they require checked. Keys not here for OpenPGP are looked up
    /// once (`Wait`, and sending is asked again once they are); anything
    /// that still stands in the way stops it (`Blocked`).
    fn rules_send_check(
        &mut self,
        at: Option<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> SendCheck {
        self.apply_rules(None, window, cx);
        let e = self.rules.outcome.encryption.clone();
        if !e.required() {
            return SendCheck::Go;
        }
        let Some(recipients) = self.rules.key.as_ref().map(|k| k.recipients.clone()) else {
            return SendCheck::Go;
        };
        self.draft.encrypt = true;
        // The keys as checked in the background, when that was for these
        // recipients and this keyring; else checked now.
        let ask = self.rules_ready_ask();
        let mut ready = match &self.rules.readiness {
            Some((asked, ready)) if ask.as_ref() == Some(asked) => ready.clone(),
            _ => self.backend.rules_readiness(&recipients, false),
        };
        // Revocation is checked as it is sent, with the lists fetched then
        // (`Backend::enforce_rules`): only lists on this device were read
        // here, so what they couldn't tell doesn't stop it yet.
        ready.smime_unchecked.clear();
        let method = ready.choose(e.method, self.draft.smime);
        let Some(why) = compose_rules::blocked(&e, &ready, method) else {
            self.draft.smime = method == Method::Smime;
            return SendCheck::Go;
        };
        let missing = ready.to_look_up();
        let lookup = e.conflict.is_none()
            && e.method != Method::Smime
            && ready.own_openpgp
            && !missing.is_empty()
            && self.rules.looked_up.as_ref() != Some(&recipients);
        if !lookup {
            return SendCheck::Blocked(why);
        }
        self.rules.looking_up = true;
        let backend = self.backend.clone();
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .spawn(async move {
                    // A lookup that fails finds nothing.
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.find_keys(&missing)
                    }))
                    .ok();
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.rules.looking_up = false;
                this.rules.looked_up = Some(recipients);
                this.request_send_at(at, window, cx);
            });
        })
        .detach();
        cx.notify();
        SendCheck::Wait
    }

    /// `rules_send_check`, as sending asks: false when it shouldn't go on
    /// now (the reason, if any, said in the composer).
    pub(in crate::display::ui) fn rules_allow_send(
        &mut self,
        at: Option<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.rules.looking_up {
            return false;
        }
        match self.rules_send_check(at, window, cx) {
            SendCheck::Go => true,
            SendCheck::Wait => false,
            SendCheck::Blocked(why) => {
                self.error = Some(why);
                cx.notify();
                false
            }
        }
    }

    /// The doubts the rules add before sending: formatting chosen by hand
    /// where a rule asks for plain text, and keys that end before a
    /// message scheduled for `at` is sent.
    pub(in crate::display::ui) fn rules_doubts(&self, d: &Draft, at: Option<i64>) -> Vec<String> {
        let mut doubts = Vec::new();
        if let Some(rule) = self
            .rules
            .outcome
            .format
            .as_ref()
            .filter(|f| !f.value && d.formatted)
        {
            doubts.push(t!("composer-rules-plain-doubt", rule = rule.rule));
        }
        if let (Some(at), true) = (at, d.encrypt) {
            let recipients = self
                .rules
                .key
                .as_ref()
                .map(|k| k.recipients.clone())
                .unwrap_or_default();
            if !recipients.is_empty() {
                let ready = compose_rules::readiness(
                    &self.backend.keyring(),
                    &self.backend.certificates(),
                    &recipients,
                );
                let method = if d.smime || !ready.own_openpgp {
                    Method::Smime
                } else {
                    Method::OpenPgp
                };
                if let Some((address, end)) = ready.expiring_before(method, at).first() {
                    doubts.push(compose_rules::expires_before_sending(address, *end, method));
                }
            }
        }
        doubts
    }

    /// The lines the rules' bar shows: (icon, color, text).
    fn rules_lines(&self) -> Vec<(&'static str, u32, String)> {
        let c = self.colors;
        let o = &self.rules.outcome;
        let e = &o.encryption;
        let mut lines = Vec::new();
        if e.required() {
            let ready = self.rules_readiness();
            let method = ready.map_or(e.method, |r| r.choose(e.method, self.draft.smime));
            if e.conflict.is_some() {
                let why = compose_rules::blocked(e, &Readiness::default(), Method::Any)
                    .unwrap_or_default();
                lines.push(("warning", c.danger, why));
            } else if self.rules.looking_up {
                lines.push((
                    "key-round",
                    c.muted,
                    t!("composer-rules-looking-up-keys").into(),
                ));
            } else if let Some(reasons) = ready.and_then(|r| compose_rules::reasons(r, method)) {
                lines.push((
                    "warning",
                    c.danger,
                    t!(
                        "composer-rules-cant-encrypt",
                        rule = e.rule(),
                        who = e.named(),
                        reasons = reasons
                    ),
                ));
            } else {
                lines.push((
                    "lock",
                    c.accent,
                    t!(
                        "composer-rules-encrypted",
                        rule = e.rule(),
                        who = e.named(),
                        kind = if ready.is_some() {
                            method.label()
                        } else {
                            e.method.label()
                        }
                    ),
                ));
            }
            if let Some(ready) = ready.filter(|_| method == Method::Smime)
                && let Some((address, why)) = ready.smime_unchecked.first()
            {
                lines.push((
                    "warning",
                    c.warning,
                    if e.check_revocation {
                        t!(
                            "composer-rules-revocation-checked-when-sent",
                            address = address
                        )
                    } else {
                        t!(
                            "composer-rules-revocation-unknown",
                            address = address,
                            why = why
                        )
                    },
                ));
            }
            if let (Some(at), Some(ready)) = (self.draft.send_at, ready)
                && let Some((address, end)) = ready.expiring_before(method, at).first()
            {
                lines.push((
                    "warning",
                    c.warning,
                    compose_rules::expires_before_sending(address, *end, method),
                ));
            }
        } else if e.level == Level::Prefer {
            let rule = e.rule();
            if self.draft.encrypt {
                lines.push((
                    "lock",
                    c.muted,
                    t!("composer-rules-encrypted-preferred", rule = rule),
                ));
            } else if self.rules_readiness().is_some() {
                lines.push((
                    "key-round",
                    c.muted,
                    t!("composer-rules-prefers-encryption", rule = rule),
                ));
            }
        }
        let mut chosen = Vec::new();
        if let Some(f) = o
            .format
            .as_ref()
            .filter(|f| f.value == self.draft.formatted)
        {
            chosen.push(if f.value {
                t!("composer-rules-formatted", rule = f.rule)
            } else {
                t!("composer-rules-plain", rule = f.rule)
            });
        }
        match &o.signature {
            SignatureOutcome::Custom { rule, .. } if !self.draft.signature.is_empty() => {
                chosen.push(t!("composer-rules-signature", rule = rule));
            }
            SignatureOutcome::None { rule } => {
                chosen.push(t!("composer-rules-no-signature", rule = rule));
            }
            _ => {}
        }
        if !chosen.is_empty() {
            lines.push(("info", c.muted, chosen.join(" · ")));
        }
        lines
    }

    /// The bar under the fields saying what the rules did, and what keeps
    /// a message they require encrypting from going.
    pub(in crate::display::ui) fn rules_banner(&self) -> Option<Stateful<Div>> {
        let lines = self.rules_lines();
        if lines.is_empty() {
            return None;
        }
        let c = self.colors;
        let label = lines
            .iter()
            .map(|(_, _, text)| text.as_str())
            .collect::<Vec<_>>()
            .join(". ");
        Some(
            div()
                .id("compose-rules")
                .debug_selector(|| "compose-rules".into())
                .role(Role::Status)
                .aria_label(label)
                .flex_shrink_0()
                .px_4()
                .py_2()
                .flex()
                .flex_col()
                .gap_1()
                .border_b_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.soft))
                .text_size(px(12.))
                .children(
                    lines
                        .into_iter()
                        .enumerate()
                        .map(|(i, (icon, color, text))| {
                            div()
                                .id(("compose-rules-line", i))
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(icon_el(icon, 14., color))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .when(color == c.danger, |d| d.text_color(rgb(c.danger)))
                                        .child(text),
                                )
                        }),
                ),
        )
    }
}
