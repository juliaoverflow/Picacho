//! Recipient rules in the composer and in Settings → Composing: the
//! format and signature follow the recipients, encryption a rule requires
//! stays on and sending waits for every key.
use super::tests::{act, frame, two_accounts};
use super::*;
use crate::manage::compose_rules::{
    AppliesTo, ComposeRule, EncryptionChoice, FormatChoice, Method, SignatureChoice,
};
use std::prelude::v1::test;

fn type_to(composer: &Entity<Composer>, to: &str, cx: &mut VisualTestContext) {
    composer.update_in(cx, |c, w, cx| c.fill(to, "Plans", w, cx));
    cx.run_until_parked();
    // The rules apply once the recipients settle.
    cx.executor().advance_clock(Duration::from_millis(500));
    cx.run_until_parked();
}

fn body(composer: &Entity<Composer>, cx: &mut VisualTestContext) -> String {
    composer.update(cx, |c, cx| c.snapshot(cx).body)
}

fn options_with(view: &Entity<MailApp>, rules: Vec<ComposeRule>, cx: &mut VisualTestContext) {
    let mut options = view.read_with(cx, |this, _| this.compose_options.clone());
    options.formatted = true;
    options.signature = "Sam".into();
    options.recipient_rules = rules;
    act(view, Action::SetComposeOptions(Box::new(options)), cx);
}

#[gpui::test]
fn plain_text_and_signatures_follow_the_recipients(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    options_with(
        &view,
        vec![
            ComposeRule {
                name: "Kernel lists".into(),
                format: FormatChoice::Plain,
                patterns: vec!["lists.kernel.org".into()],
                ..ComposeRule::new()
            },
            ComposeRule {
                applies_to: AppliesTo::Internal,
                signature: SignatureChoice::None,
                ..ComposeRule::new()
            },
            ComposeRule {
                name: "Formal".into(),
                applies_to: AppliesTo::External,
                signature: SignatureChoice::Custom,
                signature_text: "Sam Lee\nAcme Inc.".into(),
                ..ComposeRule::new()
            },
        ],
        cx,
    );
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    assert!(composer.read_with(cx, |c, _| c.draft.formatted));
    assert!(body(&composer, cx).contains("Sam"), "the usual signature");

    // A kernel list (outside the organization): plain text, formal.
    type_to(&composer, "linux-kernel@lists.kernel.org", cx);
    assert!(!composer.read_with(cx, |c, _| c.draft.formatted));
    let text = body(&composer, cx);
    assert!(text.contains("Sam Lee\nAcme Inc."), "{text}");
    frame(cx);
    assert!(
        cx.debug_bounds("compose-rules").is_some(),
        "said under the fields"
    );

    // A colleague: formatted again, and no signature.
    type_to(&composer, "ana@example.com", cx);
    assert!(composer.read_with(cx, |c, _| c.draft.formatted));
    let text = body(&composer, cx);
    assert!(!text.contains("Sam"), "{text}");

    // Formatting chosen by hand stays, and sending asks about it.
    type_to(&composer, "dev@lists.kernel.org", cx);
    assert!(!composer.read_with(cx, |c, _| c.draft.formatted));
    composer.update_in(cx, |c, w, cx| c.toggle_formatted(w, cx));
    type_to(&composer, "dev@lists.kernel.org, ana@example.com", cx);
    assert!(composer.read_with(cx, |c, _| c.draft.formatted));
    let doubts = composer.update(cx, |c, cx| {
        let d = c.snapshot(cx);
        c.rules_doubts(&d, None)
    });
    assert_eq!(
        doubts,
        [
            "The rule “Kernel lists” asks for plain text for these recipients, but the message is formatted."
        ]
    );
}

#[gpui::test]
fn a_rule_for_one_sender_sets_its_defaults(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let home = view.read_with(cx, |this, _| this.accounts[1].id.clone());
    options_with(
        &view,
        vec![ComposeRule {
            applies_to: AppliesTo::Everyone,
            sender: home.clone(),
            format: FormatChoice::Plain,
            signature: SignatureChoice::Custom,
            signature_text: "From home".into(),
            ..ComposeRule::new()
        }],
        cx,
    );
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let work = composer.read_with(cx, |c, _| c.draft.account.clone());
    assert_ne!(work, home);
    assert!(composer.read_with(cx, |c, _| c.draft.formatted));
    // Sent from home instead: its plain text and its signature.
    composer.update_in(cx, |c, w, cx| {
        c.choose_sender(home.clone(), None, None, w, cx)
    });
    cx.run_until_parked();
    assert!(!composer.read_with(cx, |c, _| c.draft.formatted));
    assert!(body(&composer, cx).contains("From home"));
    // And back.
    composer.update_in(cx, |c, w, cx| {
        c.choose_sender(work.clone(), None, None, w, cx)
    });
    cx.run_until_parked();
    assert!(composer.read_with(cx, |c, _| c.draft.formatted));
    let text = body(&composer, cx);
    assert!(
        !text.contains("From home") && text.contains("Sam"),
        "{text}"
    );
}

#[gpui::test]
fn required_encryption_stays_on_and_waits_for_every_key(cx: &mut TestAppContext) {
    use crate::manage::openpgp::{Keyring, test_key};
    use pgp::composed::SignedPublicKey;
    let (view, cx, _) = two_accounts(cx);
    let backend = view.read_with(cx, |this, _| this.backend.clone());
    let mut ring = Keyring::default();
    ring.import(
        &test_key("Work <work@example.com>", "")
            .to_armored_string(Default::default())
            .unwrap(),
        "",
    )
    .unwrap();
    backend.set_keyring(ring.clone()).unwrap();
    options_with(
        &view,
        vec![ComposeRule {
            name: "Legal".into(),
            patterns: vec!["legal@partner.example".into()],
            encryption: EncryptionChoice::Require,
            method: Method::OpenPgp,
            ..ComposeRule::new()
        }],
        cx,
    );
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    type_to(&composer, "Legal <legal@partner.example>", cx);
    assert!(composer.read_with(cx, |c, _| c.draft.encrypt && !c.draft.smime));
    // It can't be turned off.
    composer.update(cx, |c, cx| c.toggle_encrypt(cx));
    composer.read_with(cx, |c, _| {
        assert!(c.draft.encrypt);
        assert!(
            c.error
                .as_deref()
                .unwrap_or("")
                .contains("Encryption stays on")
        );
    });
    frame(cx);
    // Without Legal's key: looked up, then not sent, saying why.
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert!(this.outbox.is_empty(), "not sent");
        let error = this.composers[0].read(cx).error.clone().unwrap_or_default();
        assert!(
            error.contains("legal@partner.example has no OpenPGP key"),
            "{error}"
        );
        assert!(error.contains("Nothing was sent unencrypted"), "{error}");
    });
    // With it, it goes, encrypted.
    ring.import(
        &SignedPublicKey::from(test_key("Legal <legal@partner.example>", ""))
            .to_armored_string(Default::default())
            .unwrap(),
        "",
    )
    .unwrap();
    backend.set_keyring(ring).unwrap();
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert_eq!(this.outbox.len(), 1, "sent");
        assert!(this.outbox[0].composer.read(cx).draft.encrypt);
    });
}

#[gpui::test]
fn a_rule_no_longer_applying_gives_encryption_back(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    options_with(
        &view,
        vec![ComposeRule {
            patterns: vec!["partner.example".into()],
            encryption: EncryptionChoice::Require,
            method: Method::Smime,
            ..ComposeRule::new()
        }],
        cx,
    );
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    type_to(&composer, "a@partner.example", cx);
    assert!(composer.read_with(cx, |c, _| c.draft.encrypt && c.draft.smime));
    // S/MIME is required: switching to OpenPGP isn't.
    composer.update(cx, |c, cx| c.toggle_protection_kind(cx));
    assert!(composer.read_with(cx, |c, _| c.draft.smime));
    type_to(&composer, "a@else.example", cx);
    assert!(composer.read_with(cx, |c, _| !c.draft.encrypt && !c.draft.smime));
}

#[gpui::test]
fn rules_are_written_ordered_and_removed_in_settings(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Composing), cx);
    frame(cx);
    assert!(cx.debug_bounds("recipient-rule-new").is_some());
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::New),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("recipient-rule-form").is_some());
    // Saved without choosing anything: said why.
    let set = |view: &Entity<MailApp>, name: &str, patterns: &str, cx: &mut VisualTestContext| {
        let (name, patterns) = (name.to_owned(), patterns.to_owned());
        view.update_in(cx, |this, w, cx| {
            let (n, p) = (
                this.recipient_rules.name.clone(),
                this.recipient_rules.patterns.clone(),
            );
            n.update(cx, |s, cx| s.set_text(name, w, cx));
            p.update(cx, |s, cx| s.set_text(patterns, w, cx));
        });
    };
    set(&view, "Kernel", "Lists.Kernel.org, not_a_domain", cx);
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Format(FormatChoice::Plain)),
        cx,
    );
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Save),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.compose_options.recipient_rules.is_empty());
        assert!(
            this.recipient_rules
                .problem
                .as_deref()
                .unwrap_or("")
                .contains("not_a_domain")
        );
    });
    set(&view, "Kernel", "Lists.Kernel.org", cx);
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Save),
        cx,
    );
    // A second rule, requiring encryption.
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::New),
        cx,
    );
    set(&view, "", "legal@partner.example", cx);
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Encryption(
            EncryptionChoice::Require,
        )),
        cx,
    );
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Method(Method::OpenPgp)),
        cx,
    );
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Save),
        cx,
    );
    let rules = view.read_with(cx, |this, _| this.compose_options.recipient_rules.clone());
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].name, "Kernel");
    assert_eq!(rules[0].patterns, ["lists.kernel.org"]);
    assert_eq!(rules[0].format, FormatChoice::Plain);
    assert_eq!(rules[1].label(), "legal@partner.example");
    assert_eq!(rules[1].encryption, EncryptionChoice::Require);
    frame(cx);
    assert!(cx.debug_bounds("recipient-rule-1").is_some());
    // Moved first, turned off, removed.
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Move(1, true)),
        cx,
    );
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Toggle(0)),
        cx,
    );
    let saved: ComposeOptions = serde_json::from_str(
        &store
            .preference(crate::manage::composing::PREFERENCE)
            .expect("saved"),
    )
    .unwrap();
    assert_eq!(saved.recipient_rules[0].patterns, ["legal@partner.example"]);
    assert!(!saved.recipient_rules[0].enabled);
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Remove(0)),
        cx,
    );
    let rules = view.read_with(cx, |this, _| this.compose_options.recipient_rules.clone());
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].name, "Kernel");
    // Editing fills the form with the rule.
    act(
        &view,
        Action::ComposeRules(recipient_rules::RuleAction::Edit(0)),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert_eq!(this.recipient_rules.editing, Some(0));
        assert_eq!(
            this.recipient_rules.patterns.read(cx).value().as_ref(),
            "lists.kernel.org"
        );
    });
}

#[gpui::test]
fn rules_changed_in_settings_apply_to_open_drafts(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    options_with(&view, vec![], cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    type_to(&composer, "dev@lists.kernel.org", cx);
    assert!(composer.read_with(cx, |c, _| c.draft.formatted));
    options_with(
        &view,
        vec![ComposeRule {
            format: FormatChoice::Plain,
            patterns: vec!["lists.kernel.org".into()],
            ..ComposeRule::new()
        }],
        cx,
    );
    frame(cx);
    cx.executor().advance_clock(Duration::from_millis(500));
    cx.run_until_parked();
    assert!(!composer.read_with(cx, |c, _| c.draft.formatted));
}

#[gpui::test]
fn reopened_drafts_follow_the_rules_but_keep_what_was_chosen_by_hand(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    options_with(
        &view,
        vec![ComposeRule {
            format: FormatChoice::Plain,
            signature: SignatureChoice::Custom,
            signature_text: "Kernel hacker".into(),
            patterns: vec!["lists.kernel.org".into()],
            ..ComposeRule::new()
        }],
        cx,
    );
    let account = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let reopen = |d: Draft, cx: &mut VisualTestContext| {
        store.save_draft(&d).unwrap();
        view.update_in(cx, |this, w, cx| this.open_draft(d.clone(), w, cx));
        cx.run_until_parked();
        view.read_with(cx, |this, cx| {
            this.composers
                .iter()
                .find(|c| c.read(cx).draft.id == d.id)
                .cloned()
                .expect("opened")
        })
    };
    let base = |id: &str| Draft {
        id: id.into(),
        account: account.clone(),
        to: "dev@lists.kernel.org".into(),
        subject: "Patch".into(),
        body: "Hi".into(),
        html: "<div>Hi</div>".into(),
        formatted: true,
        ..Draft::default()
    };
    // Written under rules before this one, its format not chosen by hand:
    // plain now, with the rule's signature.
    let c = reopen(
        Draft {
            rules: Some(Default::default()),
            ..base("under-rules")
        },
        cx,
    );
    assert!(!c.read_with(cx, |c, _| c.draft.formatted));
    let text = body(&c, cx);
    assert!(
        text.starts_with("Hi") && text.contains("Kernel hacker"),
        "{text}"
    );
    // The usual signature it was written with becomes the rule's.
    let c = reopen(
        Draft {
            body: "Hi\n\n-- \nSam".into(),
            html: String::new(),
            signature: "Sam".into(),
            formatted: false,
            rules: Some(Default::default()),
            ..base("usual-signature")
        },
        cx,
    );
    let text = body(&c, cx);
    assert!(
        text.ends_with("-- \nKernel hacker") && !text.contains("Sam"),
        "{text}"
    );
    // Formatting chosen by hand: kept.
    let c = reopen(
        Draft {
            rules: Some(crate::manage::compose_rules::DraftRules {
                format_by_hand: true,
                ..Default::default()
            }),
            ..base("by-hand")
        },
        cx,
    );
    assert!(c.read_with(cx, |c, _| c.draft.formatted));
    // Never under rules (another app's, or from before them): its format
    // stays, and from then on counts as chosen by hand.
    let c = reopen(base("before-rules"), cx);
    c.read_with(cx, |c, _| {
        assert!(c.draft.formatted);
        assert!(c.draft.rules.is_some_and(|r| r.format_by_hand));
    });
    // A signature changed by hand stays.
    let c = reopen(
        Draft {
            body: "Hi\n\n-- \nSam, on the road".into(),
            html: String::new(),
            signature: "Sam".into(),
            rules: Some(Default::default()),
            formatted: false,
            ..base("own-signature")
        },
        cx,
    );
    assert!(body(&c, cx).ends_with("Sam, on the road"));
}
