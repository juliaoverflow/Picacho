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
        sender: format!("Sender {id}").into(),
        from: format!("{id}@example.com").into(),
        to: "me@example.com".into(),
        subject: subject.into(),
        message_id: format!("<{id}@example.com>"),
        date,
        snippet: body.chars().take(40).collect(),
        body: body.into(),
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
        if let Some(mut m) = this.messages.find_mut(&id) {
            m.body = Some(long.clone()).into();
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

/// Opens the patch message as plain text.
fn open_patch(view: &Entity<MailApp>, account: &str, cx: &mut VisualTestContext) -> String {
    let id = format!("{account}:patch");
    act(view, Action::Select(id.clone()), cx);
    view.update(cx, |this, _| {
        let m = this.selected_mail().unwrap();
        let mut options = this.reading_options(&m);
        options.html = false;
        *this.options_cache.borrow_mut() = Some((m.id.clone(), options));
        // A fade ending between a press and a release, as on a busy computer,
        // rebuilds the reader, and a selection being made is lost.
        this.open_at = None;
    });
    frame(cx);
    id
}

#[gpui::test]
fn a_patchs_lines_select_and_copy_without_their_numbers(cx: &mut TestAppContext) {
    let (view, cx, account) = opened(cx);
    open_patch(&view, &account, cx);
    let block = cx.debug_bounds("patch-block").expect("drawn as a diff");
    // Across the block, from its first line's text to its last's: past
    // the two columns of line numbers.
    let start = point(block.left() + px(90.), block.top() + px(8.));
    let end = point(block.right() - px(40.), block.bottom() - px(8.));
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    let selected = cx.update(gpui_base::TextSelection::selected_text);
    assert!(selected.contains("-    show(rows);"), "{selected:?}");
    assert!(
        selected.contains("+    let folded = fold(rows);"),
        "{selected:?}"
    );
    // Each line as written: no line numbers before it.
    assert!(
        selected.lines().any(|l| l == "     let rows = thread();"),
        "{selected:?}"
    );
}

#[gpui::test]
fn find_keeps_a_patchs_colors_and_replaced_lines_mark_their_words(cx: &mut TestAppContext) {
    let body = super::patch_view::prepare(PATCH).unwrap();
    let html = super::patch_view::to_html(&body);
    assert!(
        html.contains("background:#ffebe9\">-    show(rows);"),
        "{html}"
    );
    assert!(html.contains("background:#e6ffec\">+    show(folded);"));
    assert!(!html.contains(">10<"), "no line numbers");
    // Nothing in the message becomes markup.
    let hostile = "<b>x</b>\n@@ -1 +1 @@\n-<script>a</script>\n+<img src=x>\n";
    let html = super::patch_view::to_html(&super::patch_view::prepare(hostile).unwrap());
    assert!(!html.contains("<script>") && !html.contains("<img") && !html.contains("<b>"));
    // "show(rows)" became "show(folded)": the word, not the line.
    let removed = (0..body.patch.lines.len())
        .find(|&i| body.patch.raw(PATCH, i) == "-    show(rows);")
        .unwrap();
    let added = (0..body.patch.lines.len())
        .find(|&i| body.patch.raw(PATCH, i) == "+    let folded = fold(rows);")
        .unwrap();
    assert_eq!(
        crate::manage::patch::replaced_pairs(&body.patch.lines)[0],
        (removed, added)
    );

    let (view, cx, account) = opened(cx);
    open_patch(&view, &account, cx);
    act(&view, Action::Tools(tools::ToolAction::FindOpen), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.find.input, "folded", w, cx)
    });
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.find.count.get(), 2);
        let (_, shown, ..) = this.prepared_html.borrow().clone().expect("shown as HTML");
        assert!(shown.contains("background:#e6ffec"), "the diff's colors");
    });
}

#[gpui::test]
fn a_grouped_list_opens_conversations_as_trees(cx: &mut TestAppContext) {
    let (view, cx, account) = opened(cx);
    view.update(cx, |this, cx| {
        this.org.threaded = true;
        this.filter(cx);
    });
    act(&view, Action::SetThreadTree(true), cx);
    let short =
        |this: &MailApp, i: usize| this.messages[i].id.rsplit(':').next().unwrap().to_owned();
    // Closed: the conversation's newest message as its row, with a chevron.
    let (head, listed) = view.read_with(cx, |this, _| {
        let listed: Vec<String> = this.visible.iter().map(|&i| short(this, i)).collect();
        let head = *this
            .visible
            .iter()
            .find(|&&i| this.messages[i].id.ends_with(":d"))
            .expect("the newest Plans message");
        assert_eq!(this.list_tree.get(&head).map(|t| t.head), Some(Some(false)));
        (head, listed)
    });
    assert_eq!(listed, ["patch", "d"], "one row a conversation");
    frame(cx);
    let selector = |id: &str| -> &'static str {
        Box::leak(format!("thread-toggle-{account}:{id}").into_boxed_str())
    };
    assert!(cx.debug_bounds(selector("d")).is_some());
    // Open: its messages in reply order, each indented under its parent.
    act(&view, Action::ToggleListThread(head), cx);
    view.read_with(cx, |this, _| {
        let shown: Vec<(String, usize)> = this
            .visible
            .iter()
            .map(|&i| {
                (
                    short(this, i),
                    this.list_tree.get(&i).map_or(9, |t| t.depth),
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("patch".into(), 9),
                ("root".into(), 0),
                ("b".into(), 1),
                ("d".into(), 2),
                ("c".into(), 1)
            ]
        );
        let root = this.visible[1];
        assert_eq!(
            this.thread_counts.get(&root),
            Some(&4),
            "counted on its head"
        );
    });
    frame(cx);
    assert!(
        cx.debug_bounds(selector("root")).is_some(),
        "the head closes it"
    );
    // Kept on this computer, so it's open next time.
    let kept = view.read_with(cx, |this, _| {
        this.backend
            .store
            .preference(thread::OPEN_THREADS_PREFERENCE)
            .unwrap_or_default()
    });
    assert_eq!(kept, format!(r#"["{account}:d"]"#));
    // Picacho started again on the same data: still open.
    let store = view.read_with(cx, |this, _| this.backend.store.clone());
    let again = cx.update(|w, cx| cx.new(|cx| MailApp::new(store, w, cx)));
    cx.run_until_parked();
    again.read_with(cx, |this, _| {
        assert!(this.open_threads.contains(&format!("{account}:d")));
        assert!(this.thread_tree, "the tree setting too");
    });
    // Closed again from its head (its first message now).
    let root = view.read_with(cx, |this, _| this.visible[1]);
    act(&view, Action::ToggleListThread(root), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.visible.len(), 2);
        assert_eq!(
            this.backend
                .store
                .preference(thread::OPEN_THREADS_PREFERENCE)
                .as_deref(),
            Some("[]")
        );
    });
    // Without trees, a grouped list is as before.
    act(&view, Action::ToggleListThread(head), cx);
    act(&view, Action::SetThreadTree(false), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.visible.len(), 2);
        assert!(this.list_tree.is_empty());
    });
}
