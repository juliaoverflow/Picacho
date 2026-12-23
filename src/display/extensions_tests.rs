//! Extensions in the window (`extensions.rs`): listed in Settings → Rules &
//! Layout, allowed there, chosen in the rule form, and sent mail from a
//! message's menu, their answers done to the message.
use super::super::tests::{act, open, store};
use super::*;
use crate::manage::organize::RuleAction;
use std::prelude::v1::test;

const ONE: &[u8] = b"From: Ana <ana@example.org>\r\nTo: qa@example.com\r\nSubject: Invoice 42\r\nDate: Mon, 1 Jan 2024 10:00:00 +0000\r\nMessage-ID: <1@x>\r\n\r\nPlease pay.\r\n";

/// Answers by marking the message read and noting what it was given.
const SCRIPT: &str = r#"#!/bin/sh
request=$(cat)
case "$request" in
  *'"text":"Please pay.'*) got=text ;;
  *) got=envelope ;;
esac
printf '{"log":"Filed as #42","actions":[{"type":"mark_read"},{"type":"note","text":"Filed with %s"},{"type":"star"}]}' "$got"
"#;

fn install(data: &std::path::Path) {
    let dir = extensions::dir_in(data).join("tracker");
    crate::sys::fs::create_dir_all(&dir).unwrap();
    crate::sys::fs::write(
        dir.join(extensions::MANIFEST),
        r#"{"protocol":1,"name":"Tracker","description":"Files mail as issues.",
            "command":["./run.sh"],"read":["text"],"write":["mark","note"]}"#,
    )
    .unwrap();
    let script = dir.join("run.sh");
    crate::sys::fs::write(&script, SCRIPT).unwrap();
    use std::os::unix::fs::PermissionsExt as _;
    crate::sys::fs::set_permissions(&script, crate::sys::fs::Permissions::from_mode(0o755))
        .unwrap();
}

#[gpui::test]
fn extensions_are_allowed_chosen_and_sent_mail(cx: &mut TestAppContext) {
    let store = store();
    install(&store.path);
    let mut a = Account::new(Provider::Pop3);
    a.email = "qa@example.com".into();
    store.save_account(&a).unwrap();
    let id = format!("{}:pop:0", a.id);
    let m = crate::sync::mime::parse_message(ONE, &a, &id, Folder::Inbox, "", 0).unwrap();
    store.save_messages(&[m]).unwrap();
    store.save_raw(&id, ONE).unwrap();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::SettingsPage(Page::Organizing), cx);
    view.read_with(cx, |this, _| {
        let v = &this.ext_view;
        assert!(v.loaded);
        assert_eq!(v.installed.len(), 1);
        assert_eq!(v.installed[0].name, "Tracker");
        assert!(!v.allowed("tracker"), "not until allowed here");
        assert_eq!(
            permissions(&v.installed[0]),
            t!(
                "organize-extensions-permissions",
                reads = format!(
                    "{}, {}",
                    t!("organize-extensions-reads-envelope"),
                    t!("organize-extensions-reads-text")
                ),
                writes = format!(
                    "{}, {}",
                    t!("organize-extensions-writes-mark"),
                    t!("organize-extensions-writes-note")
                )
            )
        );
        // Not offered in menus until allowed.
        assert!(this.extension_entries(std::slice::from_ref(&id)).is_empty());
    });

    // A rule sending mail to it, saved here, allows it here.
    act(
        &view,
        Action::Organize(organize::OrgAction::RuleKind(
            organize::RuleKind::RunExtension,
        )),
        cx,
    );
    view.read_with(cx, |this, _| assert_eq!(this.org_ui.extension, "tracker"));
    act(&view, Action::Organize(organize::OrgAction::AddAction), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.org_ui.draft.actions,
            vec![RuleAction::RunExtension("tracker".into())]
        );
    });
    // Stopped being allowed, then allowed from the list.
    act(
        &view,
        Action::Extension(ExtAction::Allow("tracker".into(), false)),
        cx,
    );
    view.read_with(cx, |this, _| assert!(!this.ext_view.allowed("tracker")));
    act(
        &view,
        Action::Extension(ExtAction::Allow("tracker".into(), true)),
        cx,
    );
    let entries = view.read_with(cx, |this, _| {
        assert!(this.ext_view.allowed("tracker"));
        this.extension_entries(std::slice::from_ref(&id))
    });
    assert_eq!(entries.len(), 1);

    // Sent from the menu: its answer marks it read and adds a note; the
    // star it wasn't allowed is left out, and said.
    act(
        &view,
        Action::Extension(ExtAction::Send(vec![id.clone()], "tracker".into())),
        cx,
    );
    let backend = view.read_with(cx, |this, _| {
        assert!(!this.error, "{}", this.status);
        assert!(this.status.contains("Filed as #42"), "{}", this.status);
        this.backend.clone()
    });
    let m = store.message(&id).unwrap().unwrap();
    assert!(!m.unread, "marked read");
    assert!(!m.starred, "not allowed to star");
    assert_eq!(
        backend.message_note_here(&a.id, &m).as_deref(),
        Some("Filed with text")
    );
}
