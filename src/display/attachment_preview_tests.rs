//! The attachment preview: opened from the reader and the attachment
//! browser, each kind shown its way (a PDF's pages, a table, code, a
//! document's text), its text copied, and closed letting go of it.
use super::attachment_preview::View;
use super::attachments::LibAction;
use super::tests::{act, frame, two_accounts};
use super::*;
use base64::Engine as _;
use std::prelude::v1::test;

/// A message whose attachments are `files` (name, type, bytes).
fn raw_with(files: &[(&str, &str, Vec<u8>)]) -> Vec<u8> {
    let mut raw = b"From: Ana <ana@example.org>\r\nTo: work@example.com\r\nSubject: Files\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <files@example.org>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nFiles attached.\r\n".to_vec();
    for (name, mime, bytes) in files {
        raw.extend_from_slice(
            format!(
                "--b\r\nContent-Type: {mime}; name=\"{name}\"\r\nContent-Disposition: attachment; filename=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n"
            )
            .as_bytes(),
        );
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        for line in encoded.as_bytes().chunks(76) {
            raw.extend_from_slice(line);
            raw.extend_from_slice(b"\r\n");
        }
    }
    raw.extend_from_slice(b"--b--\r\n");
    raw
}

/// The work account's message with a PDF, a CSV, Rust code, an HTML page,
/// a picture and a program attached, its source stored; shown in the list.
fn seeded(cx: &mut TestAppContext) -> (Entity<MailApp>, &mut VisualTestContext, Mail) {
    let (view, cx, store) = two_accounts(cx);
    let account = view.read_with(cx, |this, _| this.accounts[0].clone());
    let raw = raw_with(&[
        (
            "report.pdf",
            "application/pdf",
            crate::manage::preview::pdf::tests::sample_pdf(3, 300, 400),
        ),
        (
            "figures.csv",
            "text/csv",
            b"region,revenue\r\nPatagonia,1200\r\n\"Tierra, del Fuego\",900\r\n".to_vec(),
        ),
        (
            "main.rs",
            "text/x-rust",
            b"fn main() {\n    // greet\n    println!(\"hi\");\n}\n".to_vec(),
        ),
        (
            "page.html",
            "text/html",
            b"<html><body><h1>Quarterly</h1><img src=\"https://tracker.example/p.gif\"><script>alert(1)</script></body></html>".to_vec(),
        ),
        // Named to show as "reporttxt.pdf".
        ("report\u{202E}fdp.txt", "text/plain", b"plain words".to_vec()),
        ("photo.png", "image/png", vec![0x89, b'P', b'N', b'G']),
        ("setup.exe", "application/octet-stream", b"MZ".to_vec()),
    ]);
    let id = format!("{}:INBOX:1:9", account.id);
    let m =
        crate::sync::mime::parse_message(&raw, &account, &id, Folder::Inbox, "INBOX", 0).unwrap();
    assert_eq!(m.attachments().len(), 7);
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    store.save_raw(&id, &raw).unwrap();
    view.update(cx, |this, cx| {
        this.load_generation += 1;
        this.messages = vec![m.clone()].into();
        this.filter(cx);
        this.selected = Some(id.clone());
        cx.notify();
    });
    (view, cx, m)
}

/// The work account's message with only `files` attached, shown.
pub(super) fn seeded_with<'a>(
    cx: &'a mut TestAppContext,
    files: &[(&str, &str, Vec<u8>)],
) -> (Entity<MailApp>, &'a mut VisualTestContext, Mail) {
    let (view, cx, store) = two_accounts(cx);
    let account = view.read_with(cx, |this, _| this.accounts[0].clone());
    let raw = raw_with(files);
    let id = format!("{}:INBOX:1:10", account.id);
    let m =
        crate::sync::mime::parse_message(&raw, &account, &id, Folder::Inbox, "INBOX", 0).unwrap();
    assert_eq!(m.attachments().len(), files.len());
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    store.save_raw(&id, &raw).unwrap();
    view.update(cx, |this, cx| {
        this.load_generation += 1;
        this.messages = vec![m.clone()].into();
        this.filter(cx);
        this.selected = Some(id.clone());
        cx.notify();
    });
    (view, cx, m)
}

fn index_of(m: &Mail, name: &str) -> usize {
    m.attachments().iter().position(|a| a.name == name).unwrap()
}

fn item(m: &Mail, name: &str) -> crate::manage::attachments::Item {
    crate::manage::attachments::Item {
        mail: Arc::new(m.clone()),
        index: index_of(m, name),
    }
}

fn preview(
    view: &Entity<MailApp>,
    cx: &mut VisualTestContext,
) -> Entity<attachment_preview::AttachmentPreview> {
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::AttachmentPreview));
        this.attachment_preview
            .clone()
            .expect("an attachment preview")
    })
}

/// Waits (for real: the renderer is a process of its own) until `done`.
fn wait_for(
    cx: &mut VisualTestContext,
    shown: &Entity<attachment_preview::AttachmentPreview>,
    done: impl Fn(&attachment_preview::AttachmentPreview) -> bool,
) {
    cx.executor().allow_parking();
    for _ in 0..600 {
        cx.run_until_parked();
        frame(cx);
        if shown.read_with(cx, |p, _| done(p)) {
            return;
        }
        crate::sys::thread::sleep(Duration::from_millis(20));
    }
    panic!("the preview didn't get there");
}

#[gpui::test]
fn the_reader_offers_the_preview_for_documents_but_not_pictures_or_programs(
    cx: &mut TestAppContext,
) {
    let (_view, cx, m) = seeded(cx);
    frame(cx);
    for name in ["report.pdf", "figures.csv", "main.rs", "page.html"] {
        let i = index_of(&m, name);
        let id: &'static str = Box::leak(format!("attachment-view-{i}").into_boxed_str());
        assert!(cx.debug_bounds(id).is_some(), "{name}");
    }
    for name in ["photo.png", "setup.exe"] {
        let i = index_of(&m, name);
        let id: &'static str = Box::leak(format!("attachment-view-{i}").into_boxed_str());
        assert!(cx.debug_bounds(id).is_none(), "{name}");
    }
}

#[gpui::test]
fn a_csv_is_a_table_and_its_text_copies(cx: &mut TestAppContext) {
    let (view, cx, m) = seeded(cx);
    act(
        &view,
        Action::Tools(tools::ToolAction::PreviewDocument(index_of(
            &m,
            "figures.csv",
        ))),
        cx,
    );
    let shown = preview(&view, cx);
    cx.run_until_parked();
    assert_eq!(shown.read_with(cx, |p, _| p.state()), (View::Table, false));
    frame(cx);
    assert!(cx.debug_bounds("attachment-preview").is_some());
    assert!(cx.debug_bounds("preview-table").is_some());
    assert!(cx.debug_bounds("preview-view-text").is_some());
    assert!(cx.debug_bounds("preview-read-only").is_some());
    // Its text, and copied.
    shown.update(cx, |p, cx| p.set_view(View::Text, cx));
    frame(cx);
    assert!(cx.debug_bounds("preview-text").is_some());
    shown.update(cx, |p, cx| p.copy(cx));
    cx.run_until_parked();
    let copied = cx
        .read_from_clipboard()
        .and_then(|c| c.text())
        .unwrap_or_default();
    assert!(copied.contains("\"Tierra, del Fuego\",900"), "{copied}");
    // Closed: let go of.
    act(&view, Action::Close, cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_none());
        assert!(this.attachment_preview.is_none());
        assert!(this.attachment_preview_item.is_none());
    });
}

#[gpui::test]
fn code_and_html_are_shown_as_text_and_source(cx: &mut TestAppContext) {
    let (view, cx, m) = seeded(cx);
    act(
        &view,
        Action::Attachments(LibAction::View(item(&m, "main.rs"))),
        cx,
    );
    let shown = preview(&view, cx);
    cx.run_until_parked();
    assert_eq!(shown.read_with(cx, |p, _| p.state()), (View::Text, false));
    assert!(
        shown
            .read_with(cx, |p, _| p.shown())
            .unwrap()
            .contains("println!(\"hi\");")
    );
    frame(cx);
    assert!(cx.debug_bounds("preview-text").is_some());
    assert!(cx.debug_bounds("preview-wrap").is_some());
    act(&view, Action::Close, cx);

    // HTML: its text (nothing in it loaded or run), and its source.
    act(
        &view,
        Action::Tools(tools::ToolAction::PreviewDocument(index_of(
            &m,
            "page.html",
        ))),
        cx,
    );
    let shown = preview(&view, cx);
    cx.run_until_parked();
    let text = shown.read_with(cx, |p, _| p.shown()).unwrap();
    assert!(text.contains("Quarterly"), "{text}");
    assert!(!text.contains("alert"), "{text}");
    frame(cx);
    assert!(cx.debug_bounds("preview-view-source").is_some());
    shown.update(cx, |p, cx| p.set_view(View::Source, cx));
    assert!(
        shown
            .read_with(cx, |p, _| p.shown())
            .unwrap()
            .contains("<script>")
    );
}

#[gpui::test]
fn a_pdf_shows_its_pages_drawn_apart_and_its_text(cx: &mut TestAppContext) {
    let (view, cx, m) = seeded(cx);
    act(
        &view,
        Action::Tools(tools::ToolAction::PreviewDocument(index_of(
            &m,
            "report.pdf",
        ))),
        cx,
    );
    let shown = preview(&view, cx);
    wait_for(cx, &shown, |p| p.state() == (View::Pages, false));
    assert!(cx.debug_bounds("preview-pages").is_some());
    assert!(cx.debug_bounds("preview-page-0").is_some());
    assert!(cx.debug_bounds("preview-zoom-in").is_some());
    // The pages in view, drawn.
    wait_for(cx, &shown, |p| p.drawn().0 >= 1);
    assert_eq!(shown.read_with(cx, |p, _| p.drawn().1), 0);
    // Zoomed in: drawn again, wider.
    shown.update(cx, |p, cx| p.zoom_by(2, cx));
    frame(cx);
    assert!(cx.debug_bounds("preview-fit").is_some());
    // Its text view reads the text there is (none in these pages).
    shown.update(cx, |p, cx| p.set_view(View::Text, cx));
    wait_for(cx, &shown, |p| {
        p.shown().is_some() || {
            // A PDF without text says so.
            p.state().0 == View::Text
        }
    });
    act(&view, Action::Close, cx);
    view.read_with(cx, |this, _| assert!(this.attachment_preview.is_none()));
}

/// A name that would show reversed ("reporttxt.pdf") is shown with the
/// reversing character as its code, in the preview's title.
#[gpui::test]
fn a_name_that_disguises_itself_is_shown_as_it_is(cx: &mut TestAppContext) {
    let (view, cx, m) = seeded(cx);
    act(
        &view,
        Action::Attachments(LibAction::View(item(&m, "report\u{202E}fdp.txt"))),
        cx,
    );
    let shown = preview(&view, cx);
    cx.run_until_parked();
    let title = shown.read_with(cx, |p, _| p.shown_name().to_owned());
    assert_eq!(title, "report⟨U+202E⟩fdp.txt");
    assert_eq!(
        shown.read_with(cx, |p, _| p.shown()).as_deref(),
        Some("plain words")
    );
}

#[gpui::test]
fn an_attachment_too_large_isnt_downloaded(cx: &mut TestAppContext) {
    let (view, cx, mut m) = seeded(cx);
    let mut files = m.attachments().to_vec();
    let i = index_of(&m, "report.pdf");
    files[i].size = crate::manage::preview::MAX_FILE + 1;
    m.set_attachments(files);
    act(
        &view,
        Action::Attachments(LibAction::View(item(&m, "report.pdf"))),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_none());
        assert!(this.attachment_preview.is_none());
        assert!(this.error);
    });
}

/// A PDF that needs a password asks for it in the preview; a wrong one
/// says so, the right one shows its pages and its text (read in the
/// renderer's sandbox).
#[gpui::test]
fn a_password_protected_pdf_opens_with_its_password(cx: &mut TestAppContext) {
    let pdf = crate::manage::preview::pdf::tests::text_pdf(&["Confidential"], Some("secret"));
    let (view, cx, m) = seeded_with(cx, &[("locked.pdf", "application/pdf", pdf)]);
    act(
        &view,
        Action::Tools(tools::ToolAction::PreviewDocument(index_of(
            &m,
            "locked.pdf",
        ))),
        cx,
    );
    let shown = preview(&view, cx);
    wait_for(cx, &shown, |p| !p.state().1);
    assert_eq!(
        shown.read_with(cx, |p, _| p.password_state()),
        (true, false)
    );
    assert!(cx.debug_bounds("preview-password").is_some());
    assert!(cx.debug_bounds("preview-wrong-password").is_none());
    // The text view asks too: nothing can be read without it.
    shown.update(cx, |p, cx| p.set_view(View::Text, cx));
    frame(cx);
    assert!(cx.debug_bounds("preview-password").is_some());

    shown.update_in(cx, |p, w, cx| p.try_password("wrong", w, cx));
    wait_for(cx, &shown, |p| !p.password_state().1);
    assert!(cx.debug_bounds("preview-wrong-password").is_some());

    shown.update_in(cx, |p, w, cx| p.try_password("secret", w, cx));
    wait_for(cx, &shown, |p| p.password_state() == (false, false));
    // Its text, read page by page by the renderer.
    wait_for(cx, &shown, |p| p.shown().is_some());
    assert_eq!(
        shown.read_with(cx, |p, _| p.shown()).as_deref(),
        Some("Confidential")
    );
    shown.update(cx, |p, cx| p.set_view(View::Pages, cx));
    wait_for(cx, &shown, |p| p.drawn().0 >= 1);
    assert!(cx.debug_bounds("preview-password").is_none());
}

/// Word documents show their headings, lists and tables; workbooks their
/// sheets as tables, one at a time.
#[gpui::test]
fn word_documents_and_workbooks_keep_their_structure(cx: &mut TestAppContext) {
    let (view, cx, m) = seeded_with(
        cx,
        &[
            (
                "report.docx",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                crate::manage::preview::office::tests::sample_docx(),
            ),
            (
                "q3.xlsx",
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                crate::manage::preview::office::tests::sample_xlsx(),
            ),
        ],
    );
    act(
        &view,
        Action::Attachments(LibAction::View(item(&m, "report.docx"))),
        cx,
    );
    let shown = preview(&view, cx);
    cx.run_until_parked();
    assert_eq!(
        shown.read_with(cx, |p, _| p.state()),
        (View::Formatted, false)
    );
    assert!(shown.read_with(cx, |p, _| p.block_count()) > 5);
    frame(cx);
    assert!(cx.debug_bounds("preview-document").is_some());
    assert!(cx.debug_bounds("preview-view-document").is_some());
    shown.update(cx, |p, cx| p.set_view(View::Text, cx));
    assert!(
        shown
            .read_with(cx, |p, _| p.shown())
            .unwrap()
            .starts_with("Quarterly report")
    );
    act(&view, Action::Close, cx);

    act(
        &view,
        Action::Tools(tools::ToolAction::PreviewDocument(index_of(&m, "q3.xlsx"))),
        cx,
    );
    let shown = preview(&view, cx);
    cx.run_until_parked();
    assert_eq!(shown.read_with(cx, |p, _| p.state()), (View::Table, false));
    assert_eq!(
        shown.read_with(cx, |p, _| p.cell(1, 0)).as_deref(),
        Some("Patagonia")
    );
    frame(cx);
    assert!(cx.debug_bounds("preview-table").is_some());
    assert!(cx.debug_bounds("preview-sheet-1").is_some());
    shown.update(cx, |p, cx| p.set_sheet(1, cx));
    assert_eq!(
        shown.read_with(cx, |p, _| p.cell(0, 0)).as_deref(),
        Some("ok")
    );
}
