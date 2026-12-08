//! Settings → Composing → Recipient rules (`manage::compose_rules`): the
//! rules in order, each turned on and off, moved, edited and removed, and
//! the form that writes one: whom it is for (addresses and domains, the
//! organization, everyone outside it, or everyone), from which sender,
//! and the format, signature and encryption it gives their messages.
use super::*;
use crate::manage::compose_rules::{
    AppliesTo, ComposeRule, EncryptionChoice, FormatChoice, MAX_RULES, Method, SignatureChoice,
    parse_patterns,
};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum RuleAction {
    /// Opens the form for a new rule.
    New,
    /// Opens the form on the rule at this position.
    Edit(usize),
    /// Closes the form, keeping nothing.
    Cancel,
    /// Keeps the form's rule (new, or in place of the one edited).
    Save,
    Remove(usize),
    /// Moves a rule up (true) or down in the order, which decides.
    Move(usize, bool),
    /// Turns a rule on or off.
    Toggle(usize),
    AppliesTo(AppliesTo),
    /// The sender it is for: an account's id, a sending address, or
    /// every sender (empty).
    Sender(String),
    Format(FormatChoice),
    Signature(SignatureChoice),
    Encryption(EncryptionChoice),
    Method(Method),
    /// Turns over whether S/MIME waits for certificates' revocation to be
    /// checked (`ComposeRule::check_revocation`).
    CheckRevocation,
}

pub(super) struct RulesUi {
    /// The form is open.
    pub(super) open: bool,
    /// The rule it edits, by position; a new one when None.
    pub(super) editing: Option<usize>,
    /// The form's choices (its text fields are below).
    pub(super) rule: ComposeRule,
    pub(super) name: Entity<InputState>,
    pub(super) patterns: Entity<InputState>,
    pub(super) signature: Entity<TextareaState>,
    /// What the form can't keep, said under it.
    pub(super) problem: Option<String>,
}

impl RulesUi {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            open: false,
            editing: None,
            rule: ComposeRule::new(),
            name: input(t!("recipient-rules-name-placeholder"), false, window, cx),
            patterns: input(
                t!("recipient-rules-patterns-placeholder"),
                false,
                window,
                cx,
            ),
            signature: textarea(t!("recipient-rules-signature-placeholder"), window, cx),
            problem: None,
        }
    }
}

impl MailApp {
    pub(super) fn rule_action(
        &mut self,
        action: RuleAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ui = &mut self.recipient_rules;
        match action {
            RuleAction::New => {
                if self.compose_options.recipient_rules.len() >= MAX_RULES {
                    self.notice(t!("recipient-rules-too-many", most = MAX_RULES), true, cx);
                    return;
                }
                self.fill_rule_form(None, ComposeRule::new(), w, cx);
            }
            RuleAction::Edit(i) => {
                let Some(rule) = self.compose_options.recipient_rules.get(i).cloned() else {
                    return;
                };
                self.fill_rule_form(Some(i), rule, w, cx);
            }
            RuleAction::Cancel => {
                ui.open = false;
                ui.problem = None;
            }
            RuleAction::Save => self.save_rule_form(w, cx),
            RuleAction::Remove(i) => {
                let mut options = self.compose_options.clone();
                if i < options.recipient_rules.len() {
                    options.recipient_rules.remove(i);
                    // The form on a rule after it now edits the one before.
                    let ui = &mut self.recipient_rules;
                    match ui.editing {
                        Some(e) if e == i => ui.open = false,
                        Some(e) if e > i => ui.editing = Some(e - 1),
                        _ => {}
                    }
                    self.save_compose_options(options, cx);
                }
            }
            RuleAction::Move(i, up) => {
                let mut options = self.compose_options.clone();
                let len = options.recipient_rules.len();
                let j = if up { i.checked_sub(1) } else { Some(i + 1) };
                if let Some(j) = j.filter(|j| *j < len && i < len) {
                    options.recipient_rules.swap(i, j);
                    let ui = &mut self.recipient_rules;
                    ui.editing = ui.editing.map(|e| {
                        if e == i {
                            j
                        } else if e == j {
                            i
                        } else {
                            e
                        }
                    });
                    self.save_compose_options(options, cx);
                }
            }
            RuleAction::Toggle(i) => {
                let mut options = self.compose_options.clone();
                if let Some(rule) = options.recipient_rules.get_mut(i) {
                    rule.enabled = !rule.enabled;
                    self.save_compose_options(options, cx);
                }
            }
            RuleAction::AppliesTo(to) => ui.rule.applies_to = to,
            RuleAction::Sender(sender) => ui.rule.sender = sender,
            RuleAction::Format(f) => ui.rule.format = f,
            RuleAction::Signature(s) => ui.rule.signature = s,
            RuleAction::Encryption(e) => ui.rule.encryption = e,
            RuleAction::Method(m) => ui.rule.method = m,
            RuleAction::CheckRevocation => ui.rule.check_revocation = !ui.rule.check_revocation,
        }
        cx.notify();
    }

    /// Opens the form on `rule` (the one at `editing`, or a new one).
    fn fill_rule_form(
        &mut self,
        editing: Option<usize>,
        rule: ComposeRule,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ui = &mut self.recipient_rules;
        ui.open = true;
        ui.editing = editing;
        ui.problem = None;
        let (name, patterns, signature) = (
            rule.name.clone(),
            rule.patterns.join(", "),
            rule.signature_text.clone(),
        );
        ui.rule = rule;
        let (name_input, patterns_input, signature_input) =
            (ui.name.clone(), ui.patterns.clone(), ui.signature.clone());
        Self::set(&name_input, &name, w, cx);
        Self::set(&patterns_input, &patterns, w, cx);
        signature_input.update(cx, |s, cx| s.set_value(signature, w, cx));
    }

    /// Keeps the form's rule, once it says whom it is for and does
    /// something; what was typed that isn't an address or domain is said.
    fn save_rule_form(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let mut rule = self.recipient_rules.rule.clone();
        rule.name = Self::value(&self.recipient_rules.name, cx);
        let typed = Self::value(&self.recipient_rules.patterns, cx);
        let (patterns, rejected) = parse_patterns(&typed);
        rule.patterns = if rule.applies_to == AppliesTo::Listed {
            patterns
        } else {
            Vec::new()
        };
        rule.check_revocation &= matches!(
            rule.encryption,
            EncryptionChoice::Require | EncryptionChoice::Unknown
        ) && rule.method != Method::OpenPgp;
        rule.signature_text = if rule.signature == SignatureChoice::Custom {
            self.recipient_rules.signature.read(cx).value().to_string()
        } else {
            String::new()
        };
        let problem = if rule.applies_to == AppliesTo::Listed && !rejected.is_empty() {
            Some(t!(
                "recipient-rules-not-addresses",
                words = rejected.join(", ")
            ))
        } else if rule.applies_to == AppliesTo::Listed && rule.patterns.is_empty() {
            Some(t!("recipient-rules-needs-recipients").to_owned())
        } else if rule.signature == SignatureChoice::Custom && rule.signature_text.trim().is_empty()
        {
            Some(t!("recipient-rules-needs-signature").to_owned())
        } else if !rule.does_something() {
            Some(t!("recipient-rules-does-nothing").to_owned())
        } else {
            None
        };
        if let Some(problem) = problem {
            self.recipient_rules.problem = Some(problem);
            cx.notify();
            return;
        }
        let rule = rule.bounded();
        let mut options = self.compose_options.clone();
        let label = rule.label();
        match self.recipient_rules.editing {
            Some(i) if i < options.recipient_rules.len() => options.recipient_rules[i] = rule,
            _ => {
                if options.recipient_rules.len() >= MAX_RULES {
                    self.recipient_rules.problem =
                        Some(t!("recipient-rules-too-many", most = MAX_RULES));
                    cx.notify();
                    return;
                }
                options.recipient_rules.push(rule);
            }
        }
        self.save_compose_options(options, cx);
        let ui = &mut self.recipient_rules;
        ui.open = false;
        ui.problem = None;
        let (name, patterns) = (ui.name.clone(), ui.patterns.clone());
        Self::set(&name, "", w, cx);
        Self::set(&patterns, "", w, cx);
        self.notice(t!("recipient-rules-saved", name = label), false, cx);
    }

    /// The sender a rule is for, as the form and the list name it.
    fn rule_sender_label(&self, sender: &str) -> String {
        if sender.is_empty() {
            return t!("recipient-rules-every-sender").to_owned();
        }
        if let Some(a) = self.accounts.iter().find(|a| a.id == sender) {
            return a.label().to_owned();
        }
        if sender.contains('@') {
            return sender.to_owned();
        }
        t!("recipient-rules-removed-account").to_owned()
    }

    /// What a rule does, in a few words: "Plain text · No signature ·
    /// Requires OpenPGP".
    fn rule_effects(&self, rule: &ComposeRule) -> String {
        let mut out: Vec<String> = Vec::new();
        match rule.format {
            FormatChoice::Plain => out.push(t!("recipient-rules-format-plain").into()),
            FormatChoice::Formatted => out.push(t!("recipient-rules-format-formatted").into()),
            _ => {}
        }
        match rule.signature {
            SignatureChoice::None => out.push(t!("recipient-rules-signature-none").into()),
            SignatureChoice::Custom => out.push(t!("recipient-rules-signature-own").into()),
            _ => {}
        }
        match rule.encryption {
            EncryptionChoice::Prefer => out.push(t!(
                "recipient-rules-effect-prefers",
                kind = rule.method.label()
            )),
            EncryptionChoice::Require | EncryptionChoice::Unknown => out.push(t!(
                "recipient-rules-effect-requires",
                kind = rule.method.label()
            )),
            EncryptionChoice::Usual => {}
        }
        if rule.check_revocation && rule.encryption != EncryptionChoice::Usual {
            out.push(t!("recipient-rules-effect-revocation").into());
        }
        if !rule.sender.is_empty() {
            out.push(t!(
                "recipient-rules-effect-from",
                sender = self.rule_sender_label(&rule.sender)
            ));
        }
        out.join(" · ")
    }

    /// The recipient rules group of Settings → Composing.
    pub(super) fn recipient_rules_settings(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let rules = &self.compose_options.recipient_rules;
        let count = rules.len();
        let act = |a: RuleAction| Action::ComposeRules(a);
        let mut rows = Rows::new().row(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("recipient-rules-explained")),
        );
        rows = rows.rows(rules.iter().enumerate().map(|(i, rule)| {
            let editing = self.recipient_rules.open && self.recipient_rules.editing == Some(i);
            div()
                .id(SharedString::from(format!("recipient-rule-{i}")))
                .debug_selector(move || format!("recipient-rule-{i}"))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(180.))
                        .flex()
                        .flex_col()
                        .when(!rule.enabled, |d| d.opacity(0.6))
                        .child(
                            div()
                                .text_size(c.ts(13.))
                                .font_weight(if editing {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .truncate()
                                .child(rule.label()),
                        )
                        .child(
                            div()
                                .text_size(c.ts(11.))
                                .text_color(rgb(c.muted))
                                .truncate()
                                .child(self.rule_effects(rule)),
                        ),
                )
                .child({
                    let id = format!("recipient-rule-on-{i}");
                    let selector = id.clone();
                    self.switch(id, rule.enabled, act(RuleAction::Toggle(i)), cx)
                        .aria_label(t!("recipient-rules-turned-on"))
                        .debug_selector(move || selector)
                })
                .when(i > 0, |d| {
                    d.child(self.button(
                        format!("recipient-rule-up-{i}"),
                        t!("recipient-rules-move-up"),
                        "arrow-up",
                        act(RuleAction::Move(i, true)),
                        false,
                        cx,
                    ))
                })
                .when(i + 1 < count, |d| {
                    d.child(self.button(
                        format!("recipient-rule-down-{i}"),
                        t!("recipient-rules-move-down"),
                        "arrow-down",
                        act(RuleAction::Move(i, false)),
                        false,
                        cx,
                    ))
                })
                .child(self.button(
                    format!("recipient-rule-edit-{i}"),
                    t!("recipient-rules-edit"),
                    "pencil",
                    act(RuleAction::Edit(i)),
                    false,
                    cx,
                ))
                .child(self.button(
                    format!("recipient-rule-remove-{i}"),
                    t!("recipient-rules-remove"),
                    "trash",
                    act(RuleAction::Remove(i)),
                    false,
                    cx,
                ))
        }));
        if !self.recipient_rules.open {
            return rows.row(div().flex().justify_end().child(self.button(
                "recipient-rule-new",
                t!("recipient-rules-add"),
                "plus",
                act(RuleAction::New),
                true,
                cx,
            )));
        }
        rows.row(self.recipient_rule_form(cx))
    }

    /// The form that writes a rule.
    fn recipient_rule_form(&self, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let ui = &self.recipient_rules;
        let r = &ui.rule;
        let act = |a: RuleAction| Action::ComposeRules(a);
        let applies = self
            .segmented(
                "recipient-rule-applies",
                [
                    (t!("recipient-rules-applies-listed"), AppliesTo::Listed),
                    (t!("compose-rules-applies-internal"), AppliesTo::Internal),
                    (t!("compose-rules-applies-external"), AppliesTo::External),
                    (t!("compose-rules-applies-everyone"), AppliesTo::Everyone),
                ]
                .into_iter()
                .map(|(label, to)| {
                    (
                        label.to_owned(),
                        act(RuleAction::AppliesTo(to)),
                        r.applies_to == to,
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(560.));
        let mut senders = vec![(
            t!("recipient-rules-every-sender").to_owned(),
            act(RuleAction::Sender(String::new())),
            r.sender.is_empty(),
        )];
        for a in &self.accounts {
            senders.push((
                a.label().to_owned(),
                act(RuleAction::Sender(a.id.clone())),
                r.sender == a.id,
            ));
            for ident in &a.identities {
                let key = ident.email.trim().to_lowercase();
                if key.is_empty() || key == a.email.trim().to_lowercase() {
                    continue;
                }
                senders.push((
                    ident.email.clone(),
                    act(RuleAction::Sender(key.clone())),
                    r.sender == key,
                ));
            }
        }
        // A sender no longer here stays chosen, by name.
        if !senders.iter().any(|(_, _, on)| *on) {
            senders.push((
                self.rule_sender_label(&r.sender),
                act(RuleAction::Sender(r.sender.clone())),
                true,
            ));
        }
        let sender = self.dropdown("recipient-rule-sender", senders, cx);
        let format = self
            .segmented(
                "recipient-rule-format",
                [
                    (t!("recipient-rules-as-usual"), FormatChoice::Usual),
                    (t!("recipient-rules-format-plain"), FormatChoice::Plain),
                    (
                        t!("recipient-rules-format-formatted"),
                        FormatChoice::Formatted,
                    ),
                ]
                .into_iter()
                .map(|(label, f)| {
                    (
                        label.to_owned(),
                        act(RuleAction::Format(f)),
                        r.format == f
                            || (f == FormatChoice::Usual && r.format == FormatChoice::Unknown),
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(420.));
        let signature = self
            .segmented(
                "recipient-rule-signature",
                [
                    (t!("recipient-rules-as-usual"), SignatureChoice::Usual),
                    (t!("recipient-rules-signature-none"), SignatureChoice::None),
                    (t!("recipient-rules-signature-own"), SignatureChoice::Custom),
                ]
                .into_iter()
                .map(|(label, s)| {
                    (
                        label.to_owned(),
                        act(RuleAction::Signature(s)),
                        r.signature == s
                            || (s == SignatureChoice::Usual
                                && r.signature == SignatureChoice::Unknown),
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(420.));
        let encryption = self
            .segmented(
                "recipient-rule-encryption",
                [
                    (t!("recipient-rules-as-usual"), EncryptionChoice::Usual),
                    (
                        t!("recipient-rules-encryption-prefer"),
                        EncryptionChoice::Prefer,
                    ),
                    (
                        t!("recipient-rules-encryption-require"),
                        EncryptionChoice::Require,
                    ),
                ]
                .into_iter()
                .map(|(label, e)| {
                    (
                        label.to_owned(),
                        act(RuleAction::Encryption(e)),
                        r.encryption == e
                            || (e == EncryptionChoice::Require
                                && r.encryption == EncryptionChoice::Unknown),
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(480.));
        let method = self
            .segmented(
                "recipient-rule-method",
                [Method::Any, Method::OpenPgp, Method::Smime]
                    .into_iter()
                    .map(|m| {
                        (
                            m.label().to_owned(),
                            act(RuleAction::Method(m)),
                            r.method == m || (m == Method::Any && r.method == Method::Unknown),
                        )
                    })
                    .collect(),
                cx,
            )
            .max_w(px(420.));
        let inside_or_out = matches!(r.applies_to, AppliesTo::Internal | AppliesTo::External);
        div()
            .id("recipient-rule-form")
            .debug_selector(|| "recipient-rule-form".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(self.setting_label(
                if ui.editing.is_some() {
                    t!("recipient-rules-edit-rule")
                } else {
                    t!("recipient-rules-new-rule")
                },
                "",
            ))
            .child(
                div()
                    .id("recipient-rule-name")
                    .debug_selector(|| "recipient-rule-name".into())
                    .child(field(Input::new(&ui.name), c, false)),
            )
            .child(self.setting(t!("recipient-rules-applies-to"), "", applies))
            .when(r.applies_to == AppliesTo::Listed, |d| {
                d.child(
                    div()
                        .id("recipient-rule-patterns")
                        .debug_selector(|| "recipient-rule-patterns".into())
                        .child(field(Input::new(&ui.patterns), c, false)),
                )
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("recipient-rules-patterns-caption")),
                )
            })
            .when(inside_or_out, |d| {
                d.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("recipient-rules-organization-caption")),
                )
            })
            .when(r.applies_to == AppliesTo::Everyone, |d| {
                d.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("recipient-rules-everyone-caption")),
                )
            })
            .child(self.setting_row(t!("recipient-rules-from"), "", sender))
            .child(self.setting_row(t!("settings-message-format"), "", format))
            .child(self.setting_row(t!("settings-signature"), "", signature))
            .when(r.signature == SignatureChoice::Custom, |d| {
                d.child(
                    div()
                        .id("recipient-rule-signature-text")
                        .debug_selector(|| "recipient-rule-signature-text".into())
                        .h(px(90.))
                        .child(textarea_field(Textarea::new(&ui.signature), c, false).h_full()),
                )
            })
            .child(self.setting(
                t!("recipient-rules-encryption"),
                match r.encryption {
                    EncryptionChoice::Require | EncryptionChoice::Unknown => {
                        t!("recipient-rules-encryption-require-caption")
                    }
                    EncryptionChoice::Prefer => t!("recipient-rules-encryption-prefer-caption"),
                    EncryptionChoice::Usual => "",
                },
                encryption,
            ))
            .when(r.encryption != EncryptionChoice::Usual, |d| {
                d.child(self.setting_row(t!("recipient-rules-method"), "", method))
            })
            .when(
                matches!(
                    r.encryption,
                    EncryptionChoice::Require | EncryptionChoice::Unknown
                ) && r.method != Method::OpenPgp,
                |d| {
                    d.child(self.switch_setting(
                        t!("recipient-rules-check-revocation"),
                        t!("recipient-rules-check-revocation-caption"),
                        "recipient-rule-check-revocation".into(),
                        r.check_revocation,
                        act(RuleAction::CheckRevocation),
                        cx,
                    ))
                },
            )
            .when_some(ui.problem.clone(), |d, problem| {
                d.child(
                    div()
                        .id("recipient-rule-problem")
                        .debug_selector(|| "recipient-rule-problem".into())
                        .role(Role::Alert)
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(problem),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(self.button(
                        "recipient-rule-cancel",
                        t!("recipient-rules-cancel"),
                        "",
                        act(RuleAction::Cancel),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        "recipient-rule-save",
                        t!("recipient-rules-save"),
                        "check",
                        act(RuleAction::Save),
                        true,
                        cx,
                    )),
            )
    }
}
