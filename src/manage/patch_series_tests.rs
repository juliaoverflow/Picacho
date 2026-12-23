use super::*;
use std::prelude::v1::test;

/// A folder of its own, removed after.
struct Dir(std::path::PathBuf);
impl Dir {
    fn new() -> Self {
        let path = crate::sys::temp_dir().join(format!("picacho-series-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn path(&self) -> &std::path::Path {
        &self.0
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.0);
    }
}

const HASH: &str = "0123456789abcdef0123456789abcdef01234567";

/// One message as `git format-patch` writes it.
fn patch(n: usize, of: usize, from: &str, title: &str, extra: &str) -> String {
    format!(
        "From {HASH} Mon Sep 17 00:00:00 2001\n\
         From: {from}\n\
         Date: Tue, 3 Dec 2024 10:00:00 +0100\n\
         Subject: [PATCH {n}/{of}] {title}\n\
         {extra}\
         \n\
         {title}.\n\
         \n\
         Signed-off-by: {from}\n\
         ---\n \
         src/a.rs | 2 +-\n \
         1 file changed, 1 insertion(+), 1 deletion(-)\n\
         \n\
         diff --git a/src/a.rs b/src/a.rs\n\
         --- a/src/a.rs\n\
         +++ b/src/a.rs\n\
         @@ -1,3 +1,3 @@\n \
         fn a() {{\n\
         -    old();  \n\
         +    new();\n \
         }}\n\
         -- \n\
         2.47.1\n\
         \n"
    )
}

/// Git's cover letter, as `--cover-letter` writes it.
fn cover(of: usize) -> String {
    format!(
        "From {HASH} Mon Sep 17 00:00:00 2001\n\
         From: Ana Diaz <ana@example.com>\n\
         Subject: [PATCH 0/{of}] *** SUBJECT HERE ***\n\
         \n\
         *** BLURB HERE ***\n\
         \n\
         Ana Diaz (2):\n  \
         reader: fold\n  \
         thread: count\n\
         \n \
         src/a.rs | 4 ++--\n\
         -- \n\
         2.47.1\n\
         \n"
    )
}

#[test]
fn git_s_mbox_reads_as_its_patches_and_cover_letter() {
    let text = format!(
        "{}{}{}",
        cover(2),
        patch(1, 2, "Ana Diaz <ana@example.com>", "reader: fold", ""),
        patch(
            2,
            2,
            "=?UTF-8?q?Bj=C3=B6rn?= <bjorn@example.org>",
            "thread: count",
            "Cc: Lee <lee@example.net>\n"
        ),
    );
    let parsed = parse(&text).unwrap();
    assert_eq!(parsed.patches.len(), 2);
    let first = &parsed.patches[0];
    assert_eq!(first.title, "reader: fold");
    assert_eq!(first.author, "Ana Diaz <ana@example.com>");
    // The body exactly as Git wrote it: trailing spaces and context kept.
    assert!(first.body.starts_with("reader: fold.\n\nSigned-off-by:"));
    assert!(
        first
            .body
            .contains("\n-    old();  \n+    new();\n }\n-- \n2.47.1\n")
    );
    assert_eq!(parsed.patches[1].author, "Björn <bjorn@example.org>");
    assert_eq!(parsed.recipients().1, ["Lee <lee@example.net>"]);
    // Git's placeholders are left out of the cover letter offered.
    let (subject, text) = parsed.cover_text();
    assert_eq!(subject, "");
    assert!(!text.contains("***"));
    assert!(text.contains("Ana Diaz (2):\n  reader: fold\n"));
}

#[test]
fn without_git_s_cover_letter_the_short_log_is_offered() {
    let text = format!(
        "{}{}",
        patch(1, 2, "Ana Diaz <ana@example.com>", "reader: fold", ""),
        patch(2, 2, "Bo <bo@example.org>", "thread: count", ""),
    );
    let (subject, text) = parse(&text).unwrap().cover_text();
    assert_eq!(subject, "");
    assert_eq!(
        text,
        "\n\nAna Diaz (1):\n  reader: fold\n\nBo (1):\n  thread: count\n\n"
    );
}

#[test]
fn what_isnt_a_patch_is_refused() {
    assert!(parse("just some text\n").is_err());
    assert!(parse(&cover(1)).is_err());
    // Mail From lines that aren't Git's don't split messages.
    assert!(!starts_message(
        "From ana@example.com Mon Sep 17 00:00:00 2001\n"
    ));
    assert!(starts_message(&format!(
        "From {HASH} Mon Sep 17 00:00:00 2001\n"
    )));
}

#[test]
fn subjects_are_numbered_as_git_numbers_them() {
    let p = |t: &str| Patch {
        title: t.into(),
        ..Patch::default()
    };
    let mut series = Series {
        prefix: "PATCH".into(),
        version: 1,
        cover: None,
        patches: vec![p("one")],
    };
    assert_eq!(series.subjects(), ["[PATCH] one"]);
    series.version = 3;
    series.prefix = "RFC PATCH".into();
    assert_eq!(series.subjects(), ["[RFC PATCH v3] one"]);
    series.cover = Some(("Folding".into(), String::new()));
    series.patches = (1..=10).map(|n| p(&n.to_string())).collect();
    let subjects = series.subjects();
    assert_eq!(subjects[0], "[RFC PATCH v3 00/10] Folding");
    assert_eq!(subjects[1], "[RFC PATCH v3 01/10] 1");
    assert_eq!(subjects[10], "[RFC PATCH v3 10/10] 10");
    series.prefix = String::new();
    series.version = 1;
    assert_eq!(series.subjects()[2], "[02/10] 2");
}

#[test]
fn every_message_answers_the_first_which_answers_the_one_replied_to() {
    let mine = Patch {
        author: "Ana Diaz <ana@example.com>".into(),
        title: "mine".into(),
        body: "Mine.\n---\n".into(),
        ..Patch::default()
    };
    let theirs = Patch {
        author: "Bo <bo@example.org>".into(),
        title: "theirs".into(),
        body: "Theirs.\n---\n".into(),
        ..Patch::default()
    };
    let series = Series {
        prefix: "PATCH".into(),
        version: 2,
        cover: Some(("Two things".into(), "Why.\n".into())),
        patches: vec![mine, theirs],
    };
    let base = Draft {
        id: "s".into(),
        account: "acc".into(),
        to: "list@example.org".into(),
        ..Draft::default()
    };
    let mut n = 0;
    let drafts = series.drafts(
        &base,
        "Ana Diaz <ANA@example.com>",
        Some(("<v1@example.com>", "<old@example.com>")),
        || {
            n += 1;
            format!("<{n}@example.com>")
        },
    );
    assert_eq!(drafts.len(), 3);
    assert!(drafts.iter().all(|d| d.verbatim && !d.formatted));
    assert!(drafts.iter().all(|d| d.to == "list@example.org"));
    assert_eq!(drafts[0].subject, "[PATCH v2 0/2] Two things");
    assert_eq!(drafts[0].body, "Why.\n");
    assert_eq!(drafts[0].message_id, "<1@example.com>");
    assert_eq!(drafts[0].reply_id, "<v1@example.com>");
    assert_eq!(drafts[0].references, "<old@example.com> <v1@example.com>");
    for d in &drafts[1..] {
        assert_eq!(d.reply_id, "<1@example.com>");
        assert_eq!(
            d.references,
            "<old@example.com> <v1@example.com> <1@example.com>"
        );
    }
    // The sender's own patch goes as it is; another's names its author.
    assert_eq!(drafts[1].body, "Mine.\n---\n");
    assert_eq!(
        drafts[2].body,
        "From: Bo <bo@example.org>\n\nTheirs.\n---\n"
    );
    assert_eq!(drafts[2].message_id, "<3@example.com>");
    let ids: std::collections::HashSet<_> = drafts.iter().map(|d| d.id.clone()).collect();
    assert_eq!(ids.len(), 3);
}

#[test]
fn sending_stops_at_a_failure_and_answers_the_id_the_service_wrote() {
    let d = |n: usize| Draft {
        id: format!("d{n}"),
        message_id: format!("<{n}.series-test@example.com>"),
        reply_id: if n == 0 {
            "<v1@example.com>".into()
        } else {
            "<0.series-test@example.com>".into()
        },
        references: if n == 0 {
            "<v1@example.com>".into()
        } else {
            "<v1@example.com> <0.series-test@example.com>".into()
        },
        ..Draft::default()
    };
    let mut drafts: Vec<Draft> = (0..3).map(d).collect();
    let mut went = Vec::new();
    // The service sends the first with its own Message-ID; the last fails.
    let (sent, error) = send_from(&mut drafts, 0, |d| {
        if sent_id_wanted(&d.message_id) {
            note_sent_id(&d.message_id, "<real@service.example>");
        }
        if d.id == "d2" {
            anyhow::bail!("refused");
        }
        went.push(d.id.clone());
        Ok(())
    });
    assert_eq!(
        (sent, error.map(|e| e.to_string())),
        (2, Some("refused".into()))
    );
    assert_eq!(went, ["d0", "d1"]);
    for d in &drafts[1..] {
        assert_eq!(d.reply_id, "<real@service.example>");
        assert_eq!(d.references, "<v1@example.com> <real@service.example>");
    }
    // The first keeps what it answered.
    assert_eq!(drafts[0].reply_id, "<v1@example.com>");
    // Tried again, it goes on from where it stopped.
    let mut again = Vec::new();
    let (sent, error) = send_from(&mut drafts, 2, |d| {
        again.push(d.id.clone());
        Ok(())
    });
    assert!(error.is_none());
    assert_eq!((sent, again), (3, vec!["d2".to_owned()]));
    assert!(!sent_id_wanted("<0.series-test@example.com>"));
}

#[test]
fn only_revisions_and_counts_go_to_git() {
    for ok in ["origin/main..", "-3", "v1.0..topic", "HEAD~2 -1"] {
        assert!(valid_range(ok), "{ok}");
    }
    for bad in [
        "",
        "  ",
        "--output=/tmp/x",
        "-o",
        "-",
        "a\u{0}b",
        "-1234567",
    ] {
        assert!(!valid_range(bad), "{bad:?}");
    }
}

#[test]
fn files_are_read_in_the_order_of_their_names() {
    let dir = Dir::new();
    let write = |name: &str, text: &str| {
        let path = dir.path().join(name);
        crate::sys::fs::write(&path, text).unwrap();
        path
    };
    let second = write(
        "0002-thread-count.patch",
        &patch(2, 2, "Ana <ana@example.com>", "thread: count", ""),
    );
    let first = write(
        "0001-reader-fold.patch",
        &patch(1, 2, "Ana <ana@example.com>", "reader: fold", ""),
    );
    let cover = write("0000-cover-letter.patch", &cover(2));
    let parsed = from_files(&[second, cover, first]).unwrap();
    let titles: Vec<_> = parsed.patches.iter().map(|p| p.title.as_str()).collect();
    assert_eq!(titles, ["reader: fold", "thread: count"]);
    assert!(parsed.cover.is_some());
    let odd = write("notes.txt", "nothing here\n");
    let e = from_files(&[odd]).unwrap_err();
    assert!(format!("{e:#}").contains("notes.txt"), "{e:#}");
}

#[cfg(unix)]
#[test]
fn git_writes_the_series_of_a_range() {
    use std::process::Command;
    let dir = Dir::new();
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args([
                "-c",
                "user.name=Ana Diaz",
                "-c",
                "user.email=ana@example.com",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
    };
    if git(&["init", "-q"]).is_err() {
        // No Git here to try it with.
        return;
    }
    crate::sys::fs::write(dir.path().join("a.txt"), "one\n").unwrap();
    git(&["add", "a.txt"]).unwrap();
    git(&["commit", "-qm", "first"]).unwrap();
    crate::sys::fs::write(dir.path().join("a.txt"), "one\ntwo\n").unwrap();
    git(&["commit", "-qam", "a: add two"]).unwrap();
    crate::sys::fs::write(dir.path().join("a.txt"), "one\ntwo  \nthree\n").unwrap();
    git(&["commit", "-qam", "a: add three"]).unwrap();
    let text = from_git(dir.path(), "-2").unwrap();
    let parsed = parse(&text).unwrap();
    let titles: Vec<_> = parsed.patches.iter().map(|p| p.title.as_str()).collect();
    assert_eq!(titles, ["a: add two", "a: add three"]);
    assert!(parsed.patches[1].body.contains("\n+two  \n"));
    assert!(parsed.cover_text().1.contains("Ana Diaz (2):"));
    assert!(from_git(dir.path(), "--output=x").is_err());
    let e = from_git(dir.path(), "no-such-branch..").unwrap_err();
    assert!(!format!("{e:#}").is_empty());
}
