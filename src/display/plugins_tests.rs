//! Plugins in the window (`plugins.rs`): listed in Settings → Plugins with
//! what they ask for, allowed there, drawing the side panel's tab, its
//! button's press changing the message as allowed, and badges on rows.
use super::super::tests::{act, frame, open, store};
use super::*;
use std::prelude::v1::test;

const ONE: &[u8] = b"From: Ana <ana@example.org>\r\nTo: qa@example.com\r\nSubject: Order 42 is late\r\nDate: Mon, 1 Jan 2024 10:00:00 +0000\r\nMessage-ID: <1@x>\r\n\r\nWhere is it?\r\n";

/// `text` as a WebAssembly text string's contents.
fn wat_string(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'"' | b'\\' | 0..0x20 | 0x7f.. => format!("\\{b:02x}"),
            _ => (b as char).to_string(),
        })
        .collect()
}

/// How a request starts: the event's first letter comes next.
const REQUEST_START: &str = r#"{"manifest_version":1,"event":""#;

/// A plugin answering a press (`"action"`), badges (`"badges"`) and
/// anything else each with its JSON.
fn module(panel: &str, pressed: &str, badges: &str) -> String {
    let (p, a, b) = (panel.len(), pressed.len(), badges.len());
    let at = REQUEST_START.len();
    format!(
        r#"(module
  (import "picacho" "respond" (func $respond (param i32 i32)))
  (memory (export "memory") 2)
  (global $heap (mut i32) (i32.const 65536))
  (data (i32.const 0) "{panel}")
  (data (i32.const {a_at}) "{pressed}")
  (data (i32.const {b_at}) "{badges}")
  (func (export "picacho_alloc") (param $n i32) (result i32)
    (local $p i32)
    (local.set $p (global.get $heap))
    (global.set $heap (i32.add (global.get $heap) (local.get $n)))
    (local.get $p))
  (func (export "picacho_handle") (param $in i32) (param $n i32) (result i32)
    (if (i32.eq (i32.load8_u offset={at} (local.get $in)) (i32.const 0x61))
      (then (call $respond (i32.const {a_at}) (i32.const {a})) (return (i32.const 0))))
    (if (i32.eq (i32.load8_u offset={at} (local.get $in)) (i32.const 0x62))
      (then (call $respond (i32.const {b_at}) (i32.const {b})) (return (i32.const 0))))
    (call $respond (i32.const 0) (i32.const {p}))
    (i32.const 0)))"#,
        panel = wat_string(panel),
        pressed = wat_string(pressed),
        badges = wat_string(badges),
        a_at = p,
        b_at = p + a,
    )
}

fn install(data: &std::path::Path, id: &str) {
    install_with(
        data,
        id,
        r#""permissions": ["message.note"], "optional_permissions": ["message.star"]"#,
    );
}

/// Installs the plugin with `permissions` (its manifest's fields).
fn install_with(data: &std::path::Path, id: &str, permissions: &str) {
    let dir = crate::manage::plugins::dir_in(data).join("tracker");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(crate::manage::plugins::MANIFEST),
        r#"{"manifest_version": 1, "id": "tracker", "name": "Tracker", "version": "1.0",
            "slots": {"panel": {"title": "Issues"}, "badges": true,
                      "composer": [{"id": "link", "label": "Insert issue", "icon": "ticket"}],
                      "rules": [{"id": "file", "label": "File as an issue"}]},
            PERMISSIONS}"#
            .replace("PERMISSIONS", permissions),
    )
    .unwrap();
    // Drawing and composing are answered alike: each takes its own part.
    let panel = r#"{"panel": [{"type": "heading", "text": "No issue yet"},
        {"type": "input", "id": "title", "label": "Title", "value": "Order 42 is late"},
        {"type": "button", "text": "File", "action": "file", "primary": true}],
        "compose": [{"type": "insert", "text": "See ENG-7."}, {"type": "add_cc", "address": "pm@example.com"}],
        "notice": "Linked."}"#;
    let pressed = r#"{"panel": [{"type": "heading", "text": "Filed #7"}],
        "actions": [{"type": "note", "text": "Filed as #7"}, {"type": "star"}],
        "ask": {"permissions": ["message.star"]},
        "notice": "Filed as #7."}"#;
    let badges = format!(r##"{{"badges": {{"{id}": [{{"text": "#7", "tone": "info"}}]}}}}"##);
    std::fs::write(
        dir.join(crate::manage::plugins::MODULE),
        module(panel, pressed, &badges),
    )
    .unwrap();
}

#[gpui::test]
fn a_plugin_is_allowed_draws_its_tab_and_changes_only_what_it_may(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.email = "qa@example.com".into();
    store.save_account(&a).unwrap();
    let id = format!("{}:pop:0", a.id);
    install(&store.path, &id);
    let m = crate::sync::mime::parse_message(ONE, &a, &id, Folder::Inbox, "", 0).unwrap();
    store.save_messages(&[m]).unwrap();
    store.save_raw(&id, ONE).unwrap();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::SettingsPage(Page::Plugins), cx);
    view.read_with(cx, |this, cx| {
        let v = &this.plugins;
        assert!(v.loaded);
        assert_eq!(v.installed.len(), 1);
        assert!(v.grants.is_empty(), "not until allowed here");
        assert_eq!(
            v.installed[0].asks(),
            [
                (Ask::Permission(Permission::MessageNote), false),
                (Ask::Permission(Permission::MessageStar), true)
            ]
        );
        assert!(cx.global::<ComposerButtons>().0.is_empty());
    });
    act(
        &view,
        Action::Plugin(PluginAction::Allow("tracker".into(), true)),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert!(this.plugins.grants.contains_key("tracker"));
        let buttons = &cx.global::<ComposerButtons>().0;
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0].1.icon(), "ticket");
        // Rules can have it file mail.
        assert_eq!(
            this.plugin_rule_choices()
                .into_iter()
                .map(|(_, label)| label)
                .collect::<Vec<_>>(),
            ["Tracker: File as an issue"]
        );
    });
    act(&view, Action::Close, cx);

    // Its tab beside the message, drawn once the message stays open.
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(a.id.clone()), Folder::Inbox.into(), w, cx)
    });
    cx.run_until_parked();
    act(&view, Action::Select(id.clone()), cx);
    act(
        &view,
        Action::ContactPanel(contact_panel::PanelAction::Toggle),
        cx,
    );
    act(
        &view,
        Action::Plugin(PluginAction::Tab(Some("tracker".into()))),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("side-panel-tab-tracker").is_some());
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        let state = &this.plugins.panels["tracker"];
        assert_eq!(state.for_message, id);
        let panel = state.panel.as_ref().expect("drawn");
        assert_eq!(panel.nodes[0], pui::Node::Heading("No issue yet".into()));
        // Its badge, on the row.
        assert_eq!(this.plugins.badges[&id][0].text, "#7");
    });

    // Drawn again once the message's text is there, where it was drawn
    // without it.
    view.update(cx, |this, _| {
        this.plugins.panels.get_mut("tracker").unwrap().with_text = false;
    });
    let before = view.read_with(cx, |this, _| this.plugins.panels["tracker"].generation);
    frame(cx);
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let state = &this.plugins.panels["tracker"];
        assert!(state.generation > before, "drawn again");
        assert!(state.with_text && state.panel.is_some());
    });

    // Pressed: the note it may add, not the star it may not, which it
    // asks for.
    act(
        &view,
        Action::Plugin(PluginAction::Press("tracker".into(), "file".into())),
        cx,
    );
    let backend = view.read_with(cx, |this, _| {
        assert!(!this.error, "{}", this.status);
        assert_eq!(this.status, "Filed as #7.");
        let state = &this.plugins.panels["tracker"];
        assert_eq!(
            state.panel.as_ref().unwrap().nodes[0],
            pui::Node::Heading("Filed #7".into())
        );
        this.backend.clone()
    });
    let m = store.message(&id).unwrap().unwrap();
    assert!(!m.starred, "not allowed to star");
    assert_eq!(
        backend.message_note_here(&a.id, &m).as_deref(),
        Some("Filed as #7")
    );
    view.read_with(cx, |this, _| {
        assert!(matches!(this.modal, Some(Modal::Confirm(_))), "asked");
    });
    act(&view, Action::Confirmed, cx);
    view.read_with(cx, |this, _| {
        let p = this.plugins.plugin("tracker").unwrap();
        let grant = &this.plugins.grants["tracker"];
        assert!(grant.allows(p, &Ask::Permission(Permission::MessageStar)));
    });

    // Removed: gone with its tab and buttons.
    act(
        &view,
        Action::Plugin(PluginAction::Remove("tracker".into())),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert!(this.plugins.installed.is_empty());
        assert!(this.plugins.shown_tab().is_none());
        assert!(cx.global::<ComposerButtons>().0.is_empty());
    });
}

#[gpui::test]
fn a_composer_button_writes_into_the_draft_only_with_draft_write(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.email = "qa@example.com".into();
    store.save_account(&a).unwrap();
    install_with(
        &store.path,
        "none",
        r#""optional_permissions": ["draft.write"]"#,
    );
    let (view, cx) = open(store.clone(), cx);
    act(
        &view,
        Action::Plugin(PluginAction::Allow("tracker".into(), true)),
        cx,
    );
    act(&view, Action::Compose, cx);
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let press = |cx: &mut VisualTestContext| {
        composer.update_in(cx, |c, w, cx| {
            c.run_plugin_button("tracker".into(), "link".into(), w, cx)
        });
        cx.run_until_parked();
        composer.update(cx, |c, cx| c.snapshot(cx))
    };
    // Optional, and not turned on: nothing changes.
    let draft = press(cx);
    assert!(!draft.body.contains("ENG-7"), "{}", draft.body);
    assert!(draft.cc.is_empty());
    composer.read_with(cx, |c, _| {
        assert!(c.error.is_none(), "{:?}", c.error);
        assert_eq!(c.plugin_notice.as_deref(), Some("Linked."), "it was asked");
    });

    // Turned on in Settings, on its own.
    act(
        &view,
        Action::Plugin(PluginAction::Permit(
            "tracker".into(),
            Ask::Permission(Permission::DraftWrite),
            true,
        )),
        cx,
    );
    let draft = press(cx);
    assert!(draft.body.contains("See ENG-7."), "{}", draft.body);
    assert_eq!(draft.cc, "pm@example.com");
    composer.read_with(cx, |c, _| {
        assert_eq!(c.plugin_notice.as_deref(), Some("Linked."));
        assert!(c.error.is_none());
    });
}
