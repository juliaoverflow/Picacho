//! Patches drawn as diffs in plain mail, hunks quoted in replies, and
//! conversations shown as a tree of replies.
use super::tests::{act, frame, open, store};
use super::*;
use std::prelude::v1::test;

const PATCH: &str = "\
Long threads fold their middle.

Signed-off-by: Ana Diaz <ana@example.com>
---
 src/reader.rs | 3 ++-
 1 file changed, 2 insertions(+), 1 deletion(-)

diff --git a/src/reader.rs b/src/reader.rs
index 1a2b3c4..5d6e7f8 100644
--- a/src/reader.rs
+++ b/src/reader.rs
@@ -10,2 +10,3 @@ fn cards() {
     let rows = thread();
-    show(rows);
+    let folded = fold(rows);
+    show(folded);
-- 
2.43.0
";

fn mail(account: &str, id: &str, subject: &str, refs: &str, date: i64, body: &str) -> Mail {
    let mut m = Mail {
        id: format!("{account}:{id}"),
        account: account.into(),
        folder: Folder::Inbox,
        sender: format!("Sender {id}"),
        from: format!("{id}@example.com"),
        to: "me@example.com".into(),
        subject: subject.into(),
        message_id: format!("<{id}@example.com>"),
        date,
        snippet: body.chars().take(40).collect(),
        body: Some(body.into()),
        unread: false,
        ..Mail::default()
    };
    m.set_references(refs);
    m
}

/// An account whose inbox holds a patch and a conversation: a root, two
/// replies to it, and a reply to the first reply.
fn opened(cx: &mut TestAppContext) -> (Entity<MailApp>, &mut VisualTestContext, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "me@example.com".into();
    store.save_account(&a).unwrap();
    let id = a.id.clone();
    let mails = vec![
        mail(
            &id,
            "patch",
            "[PATCH] reader: fold long threads",
            "",
            900,
            PATCH,
        ),
        mail(&id, "root", "Plans", "", 100, "Shall we plan?"),
        mail(&id, "b", "Re: Plans", "<root@example.com>", 200, "Yes."),
        mail(&id, "c", "Re: Plans", "<root@example.com>", 300, "Maybe."),
        mail(
            &id,
            "d",
            "Re: Plans",
            "<root@example.com> <b@example.com>",
            400,
            "When?",
        ),
    ];
    store.save_messages(&mails).unwrap();
    let (view, cx) = open(store, cx);
    act(
        &view,
        Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
        cx,
    );
    cx.run_until_parked();
    (view, cx, id)
}

#[gpui::test]
fn a_patch_is_drawn_as_a_diff_and_its_hunks_quote_in_replies(cx: &mut TestAppContext) {
    let (view, cx, account) = opened(cx);
    let id = format!("{account}:patch");
    act(&view, Action::Select(id.clone()), cx);
    // Plain text, as patches are sent.
    view.update(cx, |this, _| {
        let m = this.selected_mail().unwrap();
        let mut options = this.reading_options(&m);
        options.html = false;
        *this.options_cache.borrow_mut() = Some((m.id.clone(), options));
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        let m = this.selected_mail().unwrap();
        let body = this.plain_patch(&m).expect("a patch");
        assert_eq!(body.patch.files.len(), 1);
        assert_eq!(body.patch.hunks.len(), 1);
        assert_eq!(body.bidi, 0);
    });
    assert!(cx.debug_bounds("patch-block").is_some(), "drawn as a diff");
    assert!(
        cx.debug_bounds("patch-file").is_some(),
        "with its file's title"
    );
    assert!(cx.debug_bounds("quote-hunk-0").is_some());
    assert!(cx.debug_bounds("patch-more").is_none(), "short: whole");
    // Copy: the hunk with its file's header.
    act(&view, Action::CopyHunk(0), cx);
    let copied = cx.read_from_clipboard().and_then(|c| c.text()).unwrap();
    assert!(copied.starts_with("diff --git a/src/reader.rs"), "{copied}");
    assert!(copied.ends_with("+    show(folded);"), "{copied}");
    // Quote in Reply: a reply quoting just the hunk, written under it.
    let plain = ComposeOptions {
        formatted: false,
        ..ComposeOptions::default()
    };
    act(&view, Action::SetComposeOptions(Box::new(plain)), cx);
    act(&view, Action::QuoteHunk(0), cx);
    let body = view.read_with(cx, |this, cx| {
        let reply = this.inline_composer(&id).expect("a reply");
        reply.read(cx).draft.body.clone()
    });
    assert!(
        body.contains("\n> @@ -10,2 +10,3 @@ fn cards() {\n"),
        "{body}"
    );
    assert!(body.contains("> +    show(folded);"), "{body}");
    assert!(
        !body.contains("Long threads fold"),
        "only the hunk is quoted: {body}"
    );
    let quote_end = body.find("> +    show(folded);").unwrap();
    assert!(
        crate::manage::composing::writing_offset(&body) > quote_end,
        "written under the quote"
    );
    // Quoting it again adds it to the open reply rather than another.
    act(&view, Action::QuoteHunk(0), cx);
    view.read_with(cx, |this, _| assert_eq!(this.composers.len(), 1));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let typed = composer.read_with(cx, |c, cx| c.body.read(cx).value().to_string());
    assert_eq!(typed.matches("> @@ -10,2 +10,3 @@").count(), 2, "{typed}");

    // A formatted reply quotes it as a code block, so Markdown keeps it.
    view.update(cx, |this, _| this.composers.clear());
    act(&view, Action::SetComposeOptions(Box::default()), cx);
    act(&view, Action::QuoteHunk(0), cx);
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let body = composer.read_with(cx, |c, _| c.draft.body.clone());
    assert!(body.contains("> ```diff\n> diff --git"), "{body}");
    let hunks = |cx: &mut VisualTestContext| {
        composer.read_with(cx, |c, cx| {
            c.rich
                .read(cx)
                .doc
                .blocks
                .iter()
                .filter(|b| b.text().contains("@@ -10,2 +10,3 @@"))
                .count()
        })
    };
    assert_eq!(hunks(cx), 1);
    act(&view, Action::QuoteHunk(0), cx);
    assert_eq!(hunks(cx), 2, "added to the open reply");
}

#[gpui::test]
fn a_long_patch_folds_and_trojan_source_is_shown(cx: &mut TestAppContext) {
    let mut long = String::from("diff --git a/x b/x\n--- a/x\n+++ b/x\n");
    let n = super::patch_view::FOLDED_LINES + 50;
    long.push_str(&format!("@@ -1,0 +1,{n} @@\n"));
    for i in 0..n {
        long.push_str(&format!("+line {i}\n"));
    }
    long.push_str(
        "@@ -1 +1 @@\n-if (admin) {\n+if (admin\u{202E} } \u{2066}// x\u{2069} \u{2066}) {\n",
    );
    let body = super::patch_view::prepare(&long).expect("a patch");
    assert_eq!(body.bidi, 4);
    assert!(body.diff_lines > super::patch_view::FOLDED_LINES);
    let (view, cx, account) = opened(cx);
    let id = format!("{account}:patch");
    view.update(cx, |this, _| {
        for m in this.messages.iter_mut().filter(|m| m.id == id) {
            m.body = Some(long.clone());
        }
        this.list_revision += 1;
    });
    view.update(cx, |this, cx| {
        this.selected = Some(id.clone());
        let m = this.selected_mail().unwrap();
        let mut options = this.reading_options(&m);
        options.html = false;
        *this.options_cache.borrow_mut() = Some((m.id.clone(), options));
        cx.notify();
    });
    frame(cx);
    assert!(
        cx.debug_bounds("patch-bidi").is_some(),
        "reordering is warned of"
    );
    assert!(
        cx.debug_bounds("patch-more").is_some(),
        "a long patch folds"
    );
    act(&view, Action::ExpandPatch, cx);
    frame(cx);
    assert!(cx.debug_bounds("patch-more").is_none());
}

#[gpui::test]
fn conversations_show_as_a_tree_of_replies(cx: &mut TestAppContext) {
    let (view, cx, account) = opened(cx);
    let d = format!("{account}:d");
    act(&view, Action::Select(d.clone()), cx);
    frame(cx);
    // Oldest first, by default: the open message's earlier ones above it.
    assert!(cx.debug_bounds("thread-tree-toggle").is_some());
    assert!(cx.debug_bounds("thread-current").is_none());
    act(&view, Action::SetThreadTree(true), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.thread_tree);
        let m = this.selected_ref().unwrap();
        let tree = this.thread_tree(m);
        let shown: Vec<(&str, usize)> = tree
            .iter()
            .map(|r| (this.messages[r.index].id.as_str(), r.depth))
            .map(|(id, depth)| (id.rsplit(':').next().unwrap(), depth))
            .collect();
        assert_eq!(shown, [("root", 0), ("b", 1), ("d", 2), ("c", 1)]);
        assert_eq!(
            this.backend.store.preference("thread_tree").as_deref(),
            Some("true"),
            "kept"
        );
    });
    // The whole tree above the message, the message marked in it.
    assert!(cx.debug_bounds("thread-current").is_some());
    let root = cx.debug_bounds("thread-card").expect("the others");
    let current = cx.debug_bounds("thread-current").unwrap();
    assert!(current.left() > root.left(), "replies are indented");
    // Back to oldest first.
    act(&view, Action::SetThreadTree(false), cx);
    frame(cx);
    assert!(cx.debug_bounds("thread-current").is_none());
}
