use super::*;

#[test]
fn links_keep_their_addresses() {
    assert_eq!(
        plain_markdown("Read it at:\nhttps://addons.mozilla.org/addon/roseal/reviews/2797911/\n"),
        "Read it at\\:\\\n<https://addons.mozilla.org/addon/roseal/reviews/2797911/>"
    );
    assert_eq!(
        plain_markdown("See (https://x.org/a_(b)), then www.y.com."),
        "See \\(<https://x.org/a_(b)>\\), then [www\\.y\\.com](<http://www.y.com>)\\."
    );
    assert_eq!(plain_markdown("a.b_c"), "a\\.b\\_c");
    assert_eq!(
        shown(&plain_markdown("not https:// alone")),
        "not https:// alone"
    );
}

/// `markdown` as the view shows it: one paragraph, its hard breaks as
/// lines. The view joins the lines of a text and folds its spaces and tabs
/// (`join_soft_breaks` in gpui-base, since 0.13), and drops those at the
/// ends of lines: none may be left to it.
fn shown(markdown: &str) -> String {
    use markdown::mdast::Node;
    fn text(node: &Node, out: &mut String) {
        match node {
            Node::Text(t) => {
                let value = &t.value;
                assert!(
                    !value.contains(['\n', '\t']) && !value.contains("  "),
                    "{t:?}"
                );
                out.push_str(value);
            }
            Node::Break(_) => out.push('\n'),
            Node::Link(link) => {
                let mut name = String::new();
                for child in node.children().into_iter().flatten() {
                    text(child, &mut name);
                }
                // A link shows the address it opens.
                let address = link.url.to_lowercase().replace("%5c", "\\");
                assert!(address.ends_with(&name.to_lowercase()), "{link:?}");
                out.push_str(&name);
            }
            Node::Paragraph(_) | Node::Root(_) => {
                for child in node.children().into_iter().flatten() {
                    text(child, out);
                }
            }
            other => panic!("{other:?}"),
        }
    }
    let options = markdown::ParseOptions::gfm();
    let root = markdown::to_mdast(markdown, &options).unwrap();
    assert_eq!(root.children().map(Vec::len), Some(1), "{root:?}");
    let mut out = String::new();
    text(&root, &mut out);
    assert!(!out.contains("\n ") && !out.contains(" \n"), "{out:?}");
    out
}

const TEXTS: [&str; 17] = [
    "WWW.x[bank.com](https://evil.example/)",
    "WWW.x![Paid](https://evil.example/a.png) Http://x.org[a](https://b.org)",
    "www.a.com\\ and https://a.com\\ and Www.B.com/c\\d",
    "https://a.org/*b*_c_[d](e) mailto:a@b.c[d](https://e.f)",
    "Hello\nBo,\n\n\nthe plan:\n  - one\n    two",
    "Title\n=====\nText\n-----\nMore",
    "~~~\nnot code\n~~~\n~~kept~~ &amp; &nbsp; $x$ and $y$ ^1^",
    "    first, indented\n\tand a tab\nab\tc\t\td",
    "Item      Price\nTea       2.50",
    "1. one\n2) two\n+ three\n# no heading\n\n***\n\n___",
    "> quoted\n>> twice\n> \n>   indented",
    "| a | b |\n|---|---|\n| 1 | 2 |",
    "[1]: https://example.org/ \"x\"\n[^2]: note\n<b>bold</b>\\\n\\",
    "fn main() {\n    let a = `b`;\n\n    if a == \"*\" {\n        go(&a[..]);\n    }\n}",
    "\u{a0}\u{a0}kept\u{a0}as they are \u{a0} \u{a0}",
    "\u{4f60}\u{597d}\n\u{4e16}\u{754c}\nwww.example.org/a_b  and <https://example.org/?a=1&b=2>",
    "https://example.org\n    mailto:ana@example.org\tx",
];

#[test]
fn text_shows_and_copies_as_it_was_written() {
    for text in TEXTS {
        let markdown = plain_markdown(text);
        let shown = shown(&markdown);
        let (ours, _) = written(&markdown);
        assert_eq!(ours, shown, "{markdown}");
        assert_eq!(shown.lines().count(), text.lines().count());
        for (line, original) in shown.lines().zip(text.lines()) {
            // Tabs aside, the same length and characters.
            if !original.contains('\t') && !original.is_empty() {
                assert_eq!(line.replace('\u{a0}', " "), original.replace('\u{a0}', " "));
            }
        }
        assert_eq!(copied(&markdown, &shown), text);
    }
    // Lines end where they did, whatever ends them.
    assert_eq!(shown(&plain_markdown("a\rb \r\nc\t\n\n")), "a\nb\u{a0}\nc");
}

#[test]
fn a_part_of_the_text_copies_as_that_part() {
    let markdown = plain_markdown("ab\tc  d\n\n    e & f\u{a0}g");
    for (selected, text) in [
        ("b\u{a0}\u{a0}\u{a0}\u{a0}\u{a0}\u{a0}c", "b\tc"),
        ("c\u{a0} d\n\u{a0}\n\u{a0}\u{a0}", "c  d\n\n  "),
        ("e & f\u{a0}g", "e & f\u{a0}g"),
        ("\u{a0}\u{a0}\u{a0}\u{a0}e", "    e"),
        ("a line of a patch\n\u{a0} e", "a line of a patch\n  e"),
    ] {
        assert_eq!(copied(&markdown, selected), text);
    }
}

/// A long message costs what its length does.
#[test]
fn long_text_is_written_and_read_in_time() {
    let line = "2026-12-22  10:00:00\tINFO  a line of a log, https://example.org/a\n";
    let text = line.repeat(40_000);
    let started = web_time::Instant::now();
    let markdown = plain_markdown(&text);
    assert_eq!(copied(&markdown, &written(&markdown).0), text.trim_end());
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
}

/// Opened in the reader: each line on its own, and all of it copied as it
/// was sent.
#[gpui::test]
fn the_reader_draws_and_copies_every_line(cx: &mut gpui::TestAppContext) {
    use crate::display::ui::tests::{act, frame, open, store};
    use crate::display::ui::{Action, Mail};
    use crate::manage::model::{Account, Folder, Provider};
    use gpui::{Modifiers, MouseButton, point, px};
    let store = store();
    let a = Account::new(Provider::Imap);
    store.save_account(&a).unwrap();
    let text = |lines: usize| {
        let indented = "    a line\n    indented\n\n\tand  a_tab\n".repeat(lines / 4);
        format!("{indented}the end")
    };
    let mails: Vec<Mail> = [8, 16]
        .map(|lines| Mail {
            id: format!("{}:{lines}", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            subject: "Lines".into(),
            body: text(lines).as_str().into(),
            ..Mail::default()
        })
        .into();
    store.save_messages(&mails).unwrap();
    let (view, cx) = open(store, cx);
    let mut heights = Vec::new();
    for m in &mails {
        act(&view, Action::Select(m.id.clone()), cx);
        // What else opening a message does, off the window's thread, may
        // still draw it again under the mouse: tried until it's quiet.
        let mut copied = None;
        for _ in 0..200 {
            frame(cx);
            cx.run_until_parked();
            let body = cx.debug_bounds("plain-body").unwrap();
            let start = body.origin + point(px(1.), px(4.));
            let end = body.bottom_right() - point(px(1.), px(4.));
            cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::none());
            cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
            cx.run_until_parked();
            cx.dispatch_action(Copy);
            copied = cx.read_from_clipboard().and_then(|c| c.text());
            if copied.as_ref() == m.body.as_ref() {
                heights.push(body.size.height);
                break;
            }
            crate::sys::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(copied.as_ref(), m.body.as_ref());
    }
    // Eight lines more, each 14 px at 1.8.
    let more = heights[1] - heights[0];
    assert!((more - px(8. * 14. * 1.8)).abs() < px(2.), "{heights:?}");
}
