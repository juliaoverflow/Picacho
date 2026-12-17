//! A Tuta account's addresses, signatures and domains in its Settings.
use super::super::tests::{act, frame, open, store};
use super::*;
use crate::sync::tuta::addresses::{Address, Domain, Properties, Signature};
use crate::sync::tuta::labels::Label;
use crate::sync::tuta::reports::{MAX_REPORTED, ReportMoved};
use safe_email_bridge::manage::{AliasCounts, DnsRecord};
use std::prelude::v1::test;

fn sel(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn address(email: &str, primary: bool, enabled: bool) -> Address {
    Address {
        address: email.into(),
        primary,
        enabled,
        sender_name: String::new(),
    }
}

fn settings(domains: Option<Vec<Domain>>) -> AccountSettings {
    AccountSettings {
        addresses: vec![
            address("ana@tuta.com", true, true),
            address("ana.work@tuta.io", false, true),
            address("old@tuta.io", false, false),
        ],
        aliases: Some(AliasCounts {
            free: 3,
            total: 5,
            used: 2,
            enabled: 1,
        }),
        properties: Properties::default(),
        for_new: SignatureChoice::Custom(IdTuple::new("sigs", "work")),
        for_replies: None,
        signatures: vec![Signature {
            id: IdTuple::new("sigs", "work"),
            name: "Work".into(),
            html: "<b>Ana</b>".into(),
        }],
        company: None,
        domains,
        mailboxes: vec![("mail-group".into(), "Ana".into())],
        labels: vec![
            Label {
                id: IdTuple::new("sets", "l1"),
                path: "Receipts".into(),
                color: Some(0x2196f3),
            },
            Label {
                id: IdTuple::new("sets", "l2"),
                path: "Later".into(),
                color: None,
            },
        ],
        report_moved: ReportMoved::Automatically,
    }
}

/// Scrolls Settings so `selector` is at the top: rows far below what's
/// shown aren't drawn.
fn scroll_to(view: &Entity<MailApp>, selector: &'static str, cx: &mut VisualTestContext) {
    frame(cx);
    let b = cx.debug_bounds(selector).expect(selector);
    view.update(cx, |this, _| {
        let page = this.settings_scroll.bounds();
        let offset = this.settings_scroll.offset();
        let by = b.top() - page.top() - px(40.);
        this.settings_scroll
            .set_offset(point(offset.x, offset.y - by));
    });
    frame(cx);
}

fn tuta_account(store: &Store) -> Account {
    let mut a = Account::new(Provider::Tuta);
    a.email = "ana@tuta.com".into();
    store.save_account(&a).unwrap();
    a
}

/// What was read shows: each address with what can be done to it, the
/// domains a new alias may be at, the signatures to choose from, and
/// custom domains only for administrators.
#[gpui::test]
fn addresses_signatures_and_domains_show(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-reload-{}", a.id)))
            .is_some()
    );
    assert!(cx.debug_bounds("tuta-name-0").is_none(), "not read yet");

    view.update(cx, |this, _| {
        this.tuta_ui
            .panels
            .entry(a.id.clone())
            .or_default()
            .settings = Some(Ok(settings(None)));
    });
    frame(cx);
    assert!(cx.debug_bounds("tuta-name-0").is_some());
    assert!(
        cx.debug_bounds("tuta-primary-0").is_none(),
        "primary already"
    );
    assert!(
        cx.debug_bounds("tuta-alias-enabled-0").is_none(),
        "the primary address stays on"
    );
    assert!(cx.debug_bounds("tuta-primary-1").is_some());
    assert!(cx.debug_bounds("tuta-alias-enabled-1").is_some());
    assert!(cx.debug_bounds("tuta-primary-2").is_none(), "turned off");
    assert!(cx.debug_bounds("tuta-alias-enabled-2").is_some());
    assert!(cx.debug_bounds("tuta-default-0").is_none(), "the default");
    assert!(cx.debug_bounds("tuta-default-1").is_some());
    assert!(cx.debug_bounds("tuta-alias-at-0").is_some());
    // The app's own, none, then Work (no company signature).
    assert!(cx.debug_bounds("tuta-signature-new-2").is_some());
    assert!(cx.debug_bounds("tuta-signature-new-3").is_none());
    assert!(cx.debug_bounds("tuta-signature-reply-3").is_some());
    assert!(cx.debug_bounds("tuta-edit-sig-0").is_some());
    assert!(
        cx.debug_bounds(sel(format!("tuta-add-domain-{}", a.id)))
            .is_none()
    );

    view.update(cx, |this, _| {
        this.tuta_ui.panels.get_mut(&a.id).unwrap().settings =
            Some(Ok(settings(Some(vec![Domain {
                name: "ana.example".into(),
                catch_all: Some("mail-group".into()),
                verification: "t-verify=00".into(),
            }]))));
    });
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-add-domain-{}", a.id)))
            .is_some()
    );
    assert!(cx.debug_bounds("tuta-check-domain-0").is_some());
    assert!(cx.debug_bounds("tuta-catch-0-0").is_some());
}

/// Opening an address's sender name shows its field; a signature opened
/// for editing fills the fields, and Cancel empties them.
#[gpui::test]
fn names_and_signatures_open_for_editing(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    view.update(cx, |this, _| {
        this.tuta_ui
            .panels
            .entry(a.id.clone())
            .or_default()
            .settings = Some(Ok(settings(None)));
    });
    act(
        &view,
        Action::Tuta(TutaAction::NameAddress(
            a.id.clone(),
            Some("ana.work@tuta.io".into()),
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("tuta-save-name-1").is_some());
    act(
        &view,
        Action::Tuta(TutaAction::EditSignature(
            a.id.clone(),
            Some(IdTuple::new("sigs", "work")),
        )),
        cx,
    );
    frame(cx);
    view.update(cx, |this, cx| {
        assert_eq!(
            this.tuta_ui.editing,
            Some((a.id.clone(), IdTuple::new("sigs", "work")))
        );
        assert_eq!(MailApp::value(&this.tuta_ui.signature_name, cx), "Work");
        assert_eq!(
            MailApp::value(&this.tuta_ui.signature_html, cx),
            "<b>Ana</b>"
        );
    });
    assert!(
        cx.debug_bounds(sel(format!("tuta-cancel-sig-{}", a.id)))
            .is_some()
    );
    act(
        &view,
        Action::Tuta(TutaAction::EditSignature(a.id.clone(), None)),
        cx,
    );
    view.update(cx, |this, cx| {
        assert_eq!(this.tuta_ui.editing, None);
        assert_eq!(MailApp::value(&this.tuta_ui.signature_name, cx), "");
    });
}

/// "Use" makes the signature Tuta chose this account's signature here.
#[gpui::test]
fn tutas_signature_becomes_the_accounts(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    view.update(cx, |this, _| {
        this.tuta_ui
            .panels
            .entry(a.id.clone())
            .or_default()
            .settings = Some(Ok(settings(None)));
    });
    act(
        &view,
        Action::Tuta(TutaAction::UseSignature(a.id.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.compose_options
                .account_signatures
                .get(&a.id)
                .map(String::as_str),
            Some("<b>Ana</b>")
        );
    });
    // The app's own: the account goes back to Picacho's signature.
    view.update(cx, |this, _| {
        let s = this.tuta_ui.panels.get_mut(&a.id).unwrap();
        if let Some(Ok(s)) = &mut s.settings {
            s.for_new = SignatureChoice::Default;
        }
    });
    act(
        &view,
        Action::Tuta(TutaAction::UseSignature(a.id.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(!this.compose_options.account_signatures.contains_key(&a.id));
    });
}

#[test]
fn domain_checks_read_as_lines() {
    let check = DomainCheck {
        result: 0,
        missing: vec![DnsRecord {
            subdomain: Some("_dmarc".into()),
            record_type: 3,
            value: "v=DMARC1; p=quarantine".into(),
        }],
        invalid: vec![DnsRecord {
            subdomain: None,
            record_type: 0,
            value: "mail.tutanota.de".into(),
        }],
        required: Vec::new(),
    };
    let lines = check_lines("ana.example", &check);
    assert_eq!(lines.len(), 3);
    assert!(lines[1].contains("DMARC (TXT) _dmarc.ana.example → v=DMARC1; p=quarantine"));
    assert!(lines[2].contains("MX ana.example → mail.tutanota.de"));
    let ok = DomainCheck {
        result: 0,
        missing: Vec::new(),
        invalid: Vec::new(),
        required: Vec::new(),
    };
    assert_eq!(
        check_lines("ana.example", &ok),
        vec![t!("tuta-settings-dns-ok").to_owned()]
    );
    let failed = DomainCheck { result: 2, ..ok };
    assert!(check_lines("ana.example", &failed)[0].contains("ana.example"));
}

/// Labels show with their colours, a colour chosen shows in Picacho's own
/// label colours at once, and Rename opens the label's name.
#[gpui::test]
fn labels_are_coloured_renamed_and_removed(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    view.update(cx, |this, _| {
        this.tuta_ui
            .panels
            .entry(a.id.clone())
            .or_default()
            .settings = Some(Ok(settings(None)));
    });
    scroll_to(&view, "tuta-report-moved-0", cx);
    assert!(cx.debug_bounds("tuta-rename-label-0").is_some());
    assert!(cx.debug_bounds("tuta-uncolor-0").is_some(), "coloured");
    assert!(cx.debug_bounds("tuta-uncolor-1").is_none(), "no colour");
    assert!(cx.debug_bounds("tuta-delete-label-1").is_some());
    // The setting for mail moved to Spam: three choices.
    assert!(cx.debug_bounds("tuta-report-moved-0").is_some());
    assert!(cx.debug_bounds("tuta-report-moved-2").is_some());

    let blue = crate::manage::label_colors::PALETTE[3].color;
    act(
        &view,
        Action::Tuta(TutaAction::LabelColor(
            a.id.clone(),
            "Later".into(),
            Some(blue),
        )),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.labels.color_of("Later"), Some(blue));
    });
    act(
        &view,
        Action::Tuta(TutaAction::LabelColor(a.id.clone(), "Later".into(), None)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.labels.color_of("Later"), None)
    });

    act(
        &view,
        Action::Tuta(TutaAction::RenameLabel(
            a.id.clone(),
            Some("Receipts".into()),
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("tuta-save-label-0").is_some());
    view.update(cx, |this, cx| {
        assert_eq!(MailApp::value(&this.tuta_ui.label_name, cx), "Receipts");
    });
    act(
        &view,
        Action::Tuta(TutaAction::RenameLabel(a.id.clone(), None)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("tuta-save-label-0").is_none());
}

/// A Tuta message's menu reports it as spam or phishing; other accounts'
/// mail, and mail sent or drafted, has no such entries.
#[gpui::test]
fn tuta_mail_is_reported_from_its_menu(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let mut mails = crate::manage::model::demo_mail();
    for (i, m) in mails.iter_mut().enumerate() {
        m.account = a.id.as_str().into();
        m.id = format!("{}:tuta:L/{i}", a.id);
        m.folder = Folder::Inbox;
    }
    store.save_messages(&mails).unwrap();
    let (view, cx) = open(store, cx);
    let labels = |entries: Vec<Entry>| -> Vec<String> {
        entries
            .into_iter()
            .filter_map(|e| match e {
                Entry::Item { label, .. } => Some(label.to_string()),
                _ => None,
            })
            .collect()
    };
    let (inbox, sent) = view.read_with(cx, |this, _| {
        assert!(!this.messages.is_empty(), "listed");
        let m = &this.messages[0];
        let inbox = this.tuta_report_entries(m);
        let mut row = m.clone();
        row.folder = Folder::Sent;
        (inbox, this.tuta_report_entries(&row))
    });
    assert_eq!(labels(inbox), ["Report spam", "Report phishing"]);
    assert!(sent.is_empty());
}

/// A move to Spam asks about Tuta mail alone, each account's apart, mail
/// in Spam already left out, and at most `MAX_REPORTED` of an account.
#[test]
fn moves_to_spam_ask_about_tuta_mail() {
    let mut tuta = Account::new(Provider::Tuta);
    tuta.id = "t".into();
    let mut other = Account::new(Provider::Imap);
    other.id = "i".into();
    let mail = |account: &str, id: String, folder: Folder| Mail {
        id,
        account: account.into(),
        folder,
        ..Default::default()
    };
    let mut before: Vec<Mail> = (0..MAX_REPORTED + 3)
        .map(|i| mail("t", format!("t:tuta:L/{i}"), Folder::Inbox))
        .collect();
    before.push(mail("t", "t:tuta:L/spam".into(), Folder::Junk));
    before.push(mail("i", "i:1".into(), Folder::Inbox));
    let asked = moved_to_spam(&[tuta, other], &before);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0.id, "t");
    assert_eq!(asked[0].1.len(), MAX_REPORTED);
    assert!(asked[0].1.iter().all(|m| m.folder != Folder::Junk));
}

/// Report Asked reports only what was asked about for its account, once.
#[gpui::test]
fn reports_asked_are_taken_once(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    view.update(cx, |this, _| {
        this.tuta_ui.asked = Some((a.id.clone(), Vec::new()));
    });
    act(
        &view,
        Action::Tuta(TutaAction::ReportAsked("other".into())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.tuta_ui.asked.is_none(), "dropped")
    });
    view.update(cx, |this, _| {
        this.tuta_ui.asked = Some((a.id.clone(), Vec::new()));
    });
    act(
        &view,
        Action::Tuta(TutaAction::ReportAsked(a.id.clone())),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.tuta_ui.asked.is_none()));
}
