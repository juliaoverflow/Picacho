use super::*;
use std::prelude::v1::test;

/// A message as `git send-email` sends it: the commit message, `---`, a
/// diffstat, the diff of two files, and Git's version under "-- ".
const SEND_EMAIL: &str = "\
Subject: [PATCH] reader: fold long threads

Long threads fold their middle.

Signed-off-by: Ana Diaz <ana@example.com>
---
 src/reader.rs | 3 ++-
 src/thread.rs | 1 +
 2 files changed, 3 insertions(+), 1 deletion(-)

diff --git a/src/reader.rs b/src/reader.rs
index 1a2b3c4..5d6e7f8 100644
--- a/src/reader.rs
+++ b/src/reader.rs
@@ -10,4 +10,5 @@ fn cards() {
     let rows = thread();
-    show(rows);
+    let folded = fold(rows);
+    show(folded);
 
 }
diff --git a/src/thread.rs b/src/thread.rs
--- a/src/thread.rs
+++ b/src/thread.rs
@@ -1 +1,2 @@
 use std::rc::Rc;
+use std::cell::Cell;
-- 
2.43.0
";

fn kinds(p: &Patch) -> Vec<Kind> {
    p.lines.iter().map(|l| l.kind).collect()
}

fn kind_of(p: &Patch, text: &str, line: &str) -> Kind {
    let i = (0..p.lines.len())
        .find(|&i| p.raw(text, i) == line)
        .unwrap_or_else(|| panic!("no line {line:?}"));
    p.lines[i].kind
}

#[test]
fn a_sent_patch_is_read_whole() {
    let p = parse(SEND_EMAIL).expect("a patch");
    let k = |l| kind_of(&p, SEND_EMAIL, l);
    assert_eq!(k("Long threads fold their middle."), Kind::Prose);
    assert_eq!(k("---"), Kind::Prose);
    assert_eq!(k(" src/reader.rs | 3 ++-"), Kind::Stat);
    assert_eq!(
        k(" 2 files changed, 3 insertions(+), 1 deletion(-)"),
        Kind::StatSummary
    );
    assert_eq!(
        k("diff --git a/src/reader.rs b/src/reader.rs"),
        Kind::FileHeader
    );
    assert_eq!(k("index 1a2b3c4..5d6e7f8 100644"), Kind::Meta);
    assert_eq!(k("--- a/src/reader.rs"), Kind::FileHeader);
    assert_eq!(k("@@ -10,4 +10,5 @@ fn cards() {"), Kind::Hunk);
    assert_eq!(k("-    show(rows);"), Kind::Removed);
    assert_eq!(k("+    show(folded);"), Kind::Added);
    assert_eq!(k("     let rows = thread();"), Kind::Context);
    // An empty context line (a mailer took its space) is still the hunk's.
    assert_eq!(k(""), Kind::Prose, "the blank line after the subject");
    // The hunk counted its lines: Git's "-- " after it isn't removed.
    assert_eq!(k("-- "), Kind::Prose);
    assert_eq!(k("2.43.0"), Kind::Prose);
    // The diffstat, the blank line and both files are one block.
    let diff: Vec<&Block> = p.blocks.iter().filter(|b| b.diff).collect();
    assert_eq!(diff.len(), 1, "{:?}", p.blocks);
    assert_eq!(p.files.len(), 2);
    assert_eq!(p.files[0].path, "src/reader.rs");
    assert_eq!((p.files[0].added, p.files[0].removed), (2, 1));
    assert_eq!(p.files[1].path, "src/thread.rs");
    assert_eq!(p.files[1].header.len(), 3, "diff, ---, +++");
    assert_eq!(p.hunks.len(), 2);
    assert_eq!(p.hunks[1].file, Some(1));
}

#[test]
fn hunks_number_their_lines() {
    let p = parse(SEND_EMAIL).unwrap();
    let at = |line: &str| {
        let i = (0..p.lines.len())
            .find(|&i| p.raw(SEND_EMAIL, i) == line)
            .unwrap();
        (p.lines[i].old, p.lines[i].new)
    };
    assert_eq!(at("     let rows = thread();"), (Some(10), Some(10)));
    assert_eq!(at("-    show(rows);"), (Some(11), None));
    assert_eq!(at("+    let folded = fold(rows);"), (None, Some(11)));
    assert_eq!(at("+    show(folded);"), (None, Some(12)));
    assert_eq!(at("+use std::cell::Cell;"), (None, Some(2)));
}

#[test]
fn prose_that_looks_like_a_diff_isnt_one() {
    // No hunk header nor Git header at all: not looked at.
    assert!(parse("- milk\n- eggs\n+ bread\n--- \nAna").is_none());
    // "--- " without "+++ " and a hunk after it is a separator.
    let text = "Notes\n--- \n@@ not a hunk @@\n- one\n";
    assert!(parse(text).is_none());
    // A table with bars, without a diffstat's summary, stays prose.
    let text = "@@ -1 +1 @@\n-a\n+b\n\n name | 3 +++\n";
    let p = parse(text).unwrap();
    assert_eq!(kind_of(&p, text, " name | 3 +++"), Kind::Prose);
    // A malformed header isn't a hunk.
    assert!(hunk_header("@@ -1,x +1 @@").is_none());
    assert!(hunk_header("@@ -1 +1 @@x").is_none());
    assert!(hunk_header("@@ -99999999999 +1 @@").is_none());
    let h = hunk_header("@@ -0,0 +1,3 @@").unwrap();
    assert_eq!((h.parents, h.old_line, h.new_line), (1, 1, 1));
    assert_eq!((h.old_left[0], h.new_left), (0, 3));
    // A merge's combined diff: one old range per parent.
    let h = hunk_header("@@@ -1,2 -1,3 +1,4 @@@ fn x()").unwrap();
    assert_eq!(h.parents, 2);
    assert_eq!(&h.old_left[..2], &[2, 3]);
    assert!(hunk_header("@@@ -1,2 +1,4 @@@").is_none(), "a range short");
    assert!(hunk_header("@@ -1 +1 @@@").is_none(), "marks don't match");
    assert!(hunk_header(&format!("{0} -1 +1 {0}", "@".repeat(12))).is_none());
}

#[test]
fn a_list_after_a_hunk_is_prose() {
    let text = "@@ -1,2 +1,2 @@\n-a\n+b\n c\nThanks,\n- Ana\n";
    let p = parse(text).unwrap();
    assert_eq!(
        kinds(&p),
        [
            Kind::Hunk,
            Kind::Removed,
            Kind::Added,
            Kind::Context,
            Kind::Prose,
            Kind::Prose
        ]
    );
    assert_eq!(p.blocks.len(), 2);
}

/// A review: the patch quoted, trimmed, with comments between its lines.
#[test]
fn a_reviews_quoted_hunks_are_colored() {
    let text = "\
On Mon, Ana wrote:
> diff --git a/src/reader.rs b/src/reader.rs
> --- a/src/reader.rs
> +++ b/src/reader.rs
> @@ -10,4 +10,5 @@ fn cards() {
>      let rows = thread();
> -    show(rows);
> +    let folded = fold(rows);

Why fold here rather than in thread()?

> +    show(folded);
>
> Signed-off-by: Ana

Bo
";
    let p = parse(text).unwrap();
    let k = |l| kind_of(&p, text, l);
    assert_eq!(k("On Mon, Ana wrote:"), Kind::Prose);
    assert_eq!(
        k("> diff --git a/src/reader.rs b/src/reader.rs"),
        Kind::FileHeader
    );
    assert_eq!(k("> @@ -10,4 +10,5 @@ fn cards() {"), Kind::Hunk);
    assert_eq!(k(">      let rows = thread();"), Kind::Context);
    assert_eq!(k("> -    show(rows);"), Kind::Removed);
    assert_eq!(k("Why fold here rather than in thread()?"), Kind::Prose);
    // After the comment, the trimmed hunk goes on without its count.
    assert_eq!(k("> +    show(folded);"), Kind::Added);
    assert_eq!(k("> Signed-off-by: Ana"), Kind::Prose);
    assert_eq!(p.lines[1].quote, 1);
    assert_eq!(p.content(text, 6), "-    show(rows);");
    // Quoting the second part again names the file it changes.
    let last = p.hunks.last().unwrap();
    assert_eq!(last.file, Some(0));
    assert_eq!(p.files[0].path, "src/reader.rs");
}

#[test]
fn quotes_are_told_from_context_lines() {
    assert_eq!(quote_prefix("> +a"), (1, 2));
    assert_eq!(quote_prefix(">  a"), (1, 2));
    assert_eq!(quote_prefix(">> -a"), (2, 3));
    assert_eq!(quote_prefix("> > -a"), (2, 4));
    assert_eq!(quote_prefix(">"), (1, 1));
    assert_eq!(quote_prefix(" > a"), (0, 0), "a context line");
    // In a hunk, a context line with ">" in it is the hunk's.
    let text = "@@ -1,2 +1,2 @@\n > redirect\n-a\n+b\n";
    let p = parse(text).unwrap();
    assert_eq!(kind_of(&p, text, " > redirect"), Kind::Context);
}

#[test]
fn hunks_quote_for_plain_and_formatted_replies() {
    let p = parse(SEND_EMAIL).unwrap();
    let plain = p.quote_plain(SEND_EMAIL, 1);
    assert_eq!(
        plain,
        "> diff --git a/src/thread.rs b/src/thread.rs\n\
         > --- a/src/thread.rs\n\
         > +++ b/src/thread.rs\n\
         > @@ -1 +1,2 @@\n\
         >  use std::rc::Rc;\n\
         > +use std::cell::Cell;\n"
    );
    let md = p.quote_markdown(SEND_EMAIL, 1);
    assert!(md.starts_with("> ```diff\n> diff --git"), "{md}");
    assert!(md.ends_with("> ```\n"));
    // A fence longer than the backticks in the lines.
    let text = "@@ -1 +1 @@\n-```\n+````\n";
    let p = parse(text).unwrap();
    assert!(p.quote_markdown(text, 0).starts_with("> `````diff\n"));
    // A hunk already quoted is quoted deeper, compactly.
    let text = "> @@ -1 +1 @@\n> -a\n> +b\n";
    let p = parse(text).unwrap();
    assert_eq!(p.quote_plain(text, 0), ">> @@ -1 +1 @@\n>> -a\n>> +b\n");
    assert!(p.excerpt(9).is_empty());
}

#[test]
fn paths_come_from_the_headers() {
    let mut f = File {
        path: String::new(),
        header: 0..0,
        added: 0,
        removed: 0,
    };
    name_file(&mut f, "diff --git a/my file.txt b/my file.txt");
    assert_eq!(f.path, "my file.txt");
    // Halves that don't meet at a space, in any script, never split a
    // character.
    for header in [
        "diff --git a/é b/éé",
        "diff --git a/日本 b/日",
        "diff --git ab",
    ] {
        let mut g = File {
            path: String::new(),
            ..f.clone()
        };
        name_file(&mut g, header);
    }
    name_file(&mut f, "+++ b/new name.txt\t2024-01-01 10:00:00");
    assert_eq!(f.path, "new name.txt");
    let mut deleted = File {
        path: String::new(),
        ..f.clone()
    };
    name_file(&mut deleted, "--- a/gone.rs");
    name_file(&mut deleted, "+++ /dev/null");
    assert_eq!(deleted.path, "gone.rs");
}

#[test]
fn diffstat_bars_are_found() {
    let line = " src/a.rs | 12 +++++-----";
    let (plus, minus) = stat_bars(line).unwrap();
    assert_eq!(&line[plus], "+++++");
    assert_eq!(&line[minus], "-----");
    assert!(stat_bars(" a | b").is_none());
    assert!(is_stat_line(" logo.png | Bin 0 -> 1234 bytes"));
    assert!(!is_stat_line("a | 3 ++"), "starts with a space");
    assert!(is_stat_summary(" 1 file changed, 1 insertion(+)"));
}

#[test]
fn line_endings_and_limits() {
    let text = "@@ -1 +1 @@\r\n-a\r\n+b\r\n";
    let p = parse(text).unwrap();
    assert_eq!(p.raw(text, 1), "-a");
    assert_eq!(kinds(&p), [Kind::Hunk, Kind::Removed, Kind::Added]);
    // Too long to look through: plain text.
    let long = format!("@@ -1 +1 @@\n{}", "x\n".repeat(MAX_LINES));
    assert!(parse(&long).is_none());
    // A huge count is only counted down, never allocated.
    let text = "@@ -1,999999999 +1,999999999 @@\n a\n b\nThe end\n";
    let p = parse(text).unwrap();
    assert_eq!(kind_of(&p, text, "The end"), Kind::Prose);
    // Deep quotes, in one pass.
    let deep = format!("{}@@ -1 +1 @@\n", ">".repeat(10_000));
    let started = std::time::Instant::now();
    assert!(parse(&deep).is_some());
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
}

#[test]
fn many_lines_are_read_in_one_pass() {
    let mut text =
        String::from("diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1,100000 +1,100000 @@\n");
    for i in 0..100_000 {
        text.push_str(&format!(" line {i}\n"));
    }
    let started = std::time::Instant::now();
    let p = parse(&text).unwrap();
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert_eq!(p.hunks.len(), 1);
    assert_eq!(p.lines.len(), 100_004);
    assert_eq!(p.lines.last().unwrap().new, Some(100_000));
}

/// A merge's combined diff (`git show` of a merge, `diff --cc`): a column
/// of signs per parent, each side counted.
#[test]
fn a_merges_combined_diff_is_read_by_its_columns() {
    let text = "\
diff --cc src/a.rs
index 1a2b,3c4d..5e6f
--- a/src/a.rs
+++ b/src/a.rs
@@@ -1,3 -1,3 +1,4 @@@
  same
- ours
 -theirs
++both
+ from theirs
 +from ours
Merged by hand.
";
    let p = parse(text).unwrap();
    let k = |l| kind_of(&p, text, l);
    assert_eq!(k("diff --cc src/a.rs"), Kind::FileHeader);
    assert_eq!(k("index 1a2b,3c4d..5e6f"), Kind::Meta);
    assert_eq!(k("@@@ -1,3 -1,3 +1,4 @@@"), Kind::Hunk);
    assert_eq!(k("  same"), Kind::Context);
    assert_eq!(k("- ours"), Kind::Removed);
    assert_eq!(k(" -theirs"), Kind::Removed);
    assert_eq!(k("++both"), Kind::Added);
    assert_eq!(k("+ from theirs"), Kind::Added);
    assert_eq!(k(" +from ours"), Kind::Added);
    assert_eq!(k("Merged by hand."), Kind::Prose, "counted out");
    let at = |line: &str| {
        let i = (0..p.lines.len())
            .find(|&i| p.raw(text, i) == line)
            .unwrap();
        (p.lines[i].old, p.lines[i].new, p.lines[i].signs)
    };
    assert_eq!(at("  same"), (Some(1), Some(1), 2));
    assert_eq!(at("- ours"), (Some(2), None, 2));
    assert_eq!(at(" -theirs"), (None, None, 2), "not the first parent's");
    assert_eq!(at("++both"), (None, Some(2), 2));
    assert_eq!(at("+ from theirs"), (None, Some(3), 2));
    assert_eq!(at(" +from ours"), (Some(3), Some(4), 2));
    assert_eq!(p.files[0].path, "src/a.rs");
    assert_eq!((p.files[0].added, p.files[0].removed), (3, 2));
}

#[test]
fn replaced_lines_mark_their_changed_words() {
    let text = "@@ -1,3 +1,3 @@\n-let total = price * count;\n-keep();\n+let total = price * quantity;\n+keep(1);\n ok\n";
    let p = parse(text).unwrap();
    assert_eq!(replaced_pairs(&p.lines), [(1, 3), (2, 4)]);
    let mut budget = WORD_DIFF_BUDGET;
    let old = "let total = price * count;";
    let new = "let total = price * quantity;";
    let (a, b) = changed_words(old, new, &mut budget).unwrap();
    assert_eq!(
        a.iter().map(|r| &old[r.clone()]).collect::<Vec<_>>(),
        ["count"]
    );
    assert_eq!(
        b.iter().map(|r| &new[r.clone()]).collect::<Vec<_>>(),
        ["quantity"]
    );
    assert!(budget < WORD_DIFF_BUDGET);
    // Changes with only white space between them are one range.
    let (_, b) = changed_words("a b c d", "a x y d", &mut budget).unwrap();
    assert_eq!(
        b.iter().map(|r| &"a x y d"[r.clone()]).collect::<Vec<_>>(),
        ["x y"]
    );
    // Nothing alike: no words marked; nothing changed: none either.
    assert!(changed_words("alpha beta", "gamma delta", &mut budget).is_none());
    assert!(changed_words("same", "same", &mut budget).is_none());
    // Without budget, lines are compared by their ends.
    let mut none = 0;
    let (a, _) = changed_words(old, new, &mut none).unwrap();
    assert_eq!(
        a.iter().map(|r| &old[r.clone()]).collect::<Vec<_>>(),
        ["count"]
    );
    // Characters of any length stay whole.
    let (a, b) = changed_words("名前 = 値", "名前 = 新しい値", &mut budget).unwrap();
    assert!(a.is_empty() || a.iter().all(|r| "名前 = 値".is_char_boundary(r.start)));
    assert!(!b.is_empty());
}

#[test]
fn long_lines_are_compared_within_the_budget() {
    let old: String = (0..2_000).map(|i| format!("w{i} ")).collect();
    let new = old.replace("w1000 ", "changed ");
    let mut budget = WORD_DIFF_BUDGET;
    let started = std::time::Instant::now();
    let (a, b) = changed_words(&old, &new, &mut budget).unwrap();
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    // Alike ends are set aside first: only the middle is compared.
    assert!(WORD_DIFF_BUDGET - budget < 16, "{budget}");
    // A middle past MAX_LINE_TOKENS is compared by its ends alone.
    let shuffled: String = (0..2_000).rev().map(|i| format!("w{i} ")).collect();
    let mut budget = WORD_DIFF_BUDGET;
    let _ = changed_words(&old, &shuffled, &mut budget);
    assert_eq!(budget, WORD_DIFF_BUDGET);
    assert_eq!(&old[a[0].clone()], "w1000");
    assert_eq!(&new[b[0].clone()], "changed");
}

/// In a merge's combined diff, a line one side removed is compared with
/// what was added over that side.
#[test]
fn a_merges_replaced_lines_pair_by_their_columns() {
    let text = "\
@@@ -1,2 -1,2 +1,2 @@@
- let a = old_ours;
 -let a = old_theirs;
 +let a = new_over_theirs;
+ let a = new_over_ours;
";
    let p = parse(text).unwrap();
    // Removed from parent 1 (line 1) pairs with the line added over parent
    // 1 (line 4), though another added line comes first.
    assert_eq!(replaced_pairs(&p.lines), [(1, 4), (2, 3)]);
    assert_eq!((p.lines[1].minus, p.lines[1].plus), (0b01, 0));
    assert_eq!((p.lines[3].minus, p.lines[3].plus), (0, 0b10));
    // Quoted in a review, its columns are still read.
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    let p = parse(&quoted).unwrap();
    assert_eq!(replaced_pairs(&p.lines), [(1, 4), (2, 3)]);
}
