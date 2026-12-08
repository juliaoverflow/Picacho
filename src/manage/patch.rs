//! Patches in mail: the unified diffs `git format-patch` and `git
//! send-email` put in a message's text (and `.patch`/`.diff` attachments),
//! found line by line so the reader can color them, and the hunks a review
//! quotes back (`> +added`, `> -removed`) recognized in a reply.
//!
//! A line belongs to a diff only where the diff's own structure says so:
//! a hunk is opened by a well-formed `@@ -a,b +c,d @@` header and holds
//! exactly the lines it counts, so prose after a patch (the "-- " and Git
//! version that send-email appends, a bulleted list) is never colored as
//! removed lines, and `--- ` starts a file only when `+++ ` and a hunk
//! header follow. Quoted text (`>`, any depth) is read the same way at its
//! own depth; once a quoted hunk header has been seen at a depth, the
//! trimmed hunks a reviewer quotes there (with comments between) are
//! colored without their counts adding up.
//!
//! Nothing here allocates per character, the work is one pass over the
//! lines with a bounded lookahead, and text past `MAX_TEXT` bytes or
//! `MAX_LINES` lines isn't looked at (it shows as plain text).

use std::ops::Range;

/// The longest text searched for a patch, in bytes.
pub const MAX_TEXT: usize = 8 << 20;
/// The most lines searched for a patch.
pub const MAX_LINES: usize = 200_000;
/// Quote depths told apart; deeper quotes count as this deep.
const MAX_DEPTH: usize = 16;

/// What a line of a message is, as a patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Not part of a diff: the message's own words.
    Prose,
    /// A file's header: `diff --git a/x b/x`, `--- a/x`, `+++ b/x`.
    FileHeader,
    /// Extended header lines: `index 1a2b..3c4d 100644`, `new file mode`,
    /// `rename from`, `similarity index`, `Binary files … differ`.
    Meta,
    /// A hunk's header: `@@ -12,7 +12,8 @@ fn context()`.
    Hunk,
    /// An added line (`+`).
    Added,
    /// A removed line (`-`).
    Removed,
    /// An unchanged line given for context (` `).
    Context,
    /// `\ No newline at end of file`.
    NoNewline,
    /// A diffstat's line: ` src/main.rs | 12 +++++++-----`.
    Stat,
    /// A diffstat's summary: ` 2 files changed, 9 insertions(+), 5 deletions(-)`.
    StatSummary,
    /// An empty line between two parts of one diff (files, or a diffstat
    /// and the diff after it).
    Blank,
}

impl Kind {
    fn header(self) -> bool {
        matches!(self, Self::FileHeader | Self::Meta)
    }
}

/// One line of the text, as a patch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub kind: Kind,
    /// How deeply the line is quoted (`>`, `>>`, `> >`…); 0 for none.
    pub quote: u8,
    /// Where its text starts after the quote's markers (and the one space
    /// after them), in bytes from the line's start.
    pub body: usize,
    /// Its line numbers in the old and new file, for a hunk's lines whose
    /// header counts them.
    pub old: Option<u32>,
    pub new: Option<u32>,
    /// How many columns of `+`, `-` and ` ` start a hunk's line after its
    /// quote: 1 in an ordinary diff, one per parent in a merge's combined
    /// diff (`diff --cc`, `@@@ … @@@`); 0 for other lines.
    pub signs: u8,
    /// Which parents' columns hold a `-` (bit per parent: the line was
    /// theirs, not the result's), and which a `+` (the result's, not
    /// theirs); 0 for lines that aren't a hunk's.
    pub minus: u8,
    pub plus: u8,
}

/// The most parents a combined diff's hunk is read with (an octopus merge
/// of more is shown as prose).
pub const MAX_PARENTS: usize = 8;

/// A run of lines that are a diff, or that aren't.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub diff: bool,
    /// Indexes into `Patch::lines`.
    pub lines: Range<usize>,
}

/// A file a diff changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Its path, as the diff names it (without `a/` and `b/`); empty where
    /// it names none (a hunk quoted without its file's header).
    pub path: String,
    /// Its header's lines (indexes into `Patch::lines`), empty where it has none.
    pub header: Range<usize>,
    pub added: usize,
    pub removed: usize,
}

/// A hunk: its header and the lines it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hunk {
    /// The file it changes (an index into `Patch::files`).
    pub file: Option<usize>,
    /// Its header and lines (indexes into `Patch::lines`).
    pub lines: Range<usize>,
}

/// A message's text, read as a patch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Patch {
    pub lines: Vec<Line>,
    /// Each line's bytes in the text, without its line ending.
    pub ranges: Vec<Range<usize>>,
    pub blocks: Vec<Block>,
    pub files: Vec<File>,
    pub hunks: Vec<Hunk>,
}

/// `text` read as a patch, or `None` when it holds no diff (or is past
/// `MAX_TEXT` or `MAX_LINES`, too long to look through).
pub fn parse(text: &str) -> Option<Patch> {
    if text.len() > MAX_TEXT || !may_hold_diff(text) {
        return None;
    }
    let mut ranges = Vec::new();
    let mut start = 0;
    for piece in text.split_inclusive('\n') {
        if ranges.len() >= MAX_LINES {
            return None;
        }
        let end = start + piece.len();
        let line = piece.strip_suffix('\n').unwrap_or(piece);
        let line = line.strip_suffix('\r').unwrap_or(line);
        ranges.push(start..start + line.len());
        start = end;
    }
    let lines: Vec<&str> = ranges.iter().map(|r| &text[r.clone()]).collect();
    let classified = classify(&lines);
    if !classified
        .iter()
        .any(|l| matches!(l.kind, Kind::Hunk | Kind::FileHeader))
    {
        return None;
    }
    let mut classified = classified;
    let blocks = blocks(&mut classified, &lines);
    let (files, hunks) = files_and_hunks(&classified, &lines, &blocks);
    Some(Patch {
        lines: classified,
        ranges,
        blocks,
        files,
        hunks,
    })
}

/// Whether `text` could hold a diff at all: a hunk header or a Git diff
/// header somewhere. Checked before anything is allocated.
pub fn may_hold_diff(text: &str) -> bool {
    let bytes = text.as_bytes();
    memchr::memmem::find(bytes, b"@@ -").is_some()
        || memchr::memmem::find(bytes, b"diff --git ").is_some()
        || memchr::memmem::find(bytes, b"diff --cc ").is_some()
        || memchr::memmem::find(bytes, b"diff --combined ").is_some()
}

/// Each of `lines` (without their line endings), read as a patch: the
/// whole text's lines in order, as `parse` reads them. The attachment
/// preview colors `.patch` and `.diff` files with it.
pub fn classify<S: AsRef<str>>(lines: &[S]) -> Vec<Line> {
    let quotes: Vec<(usize, usize)> = lines.iter().map(|l| quote_prefix(l.as_ref())).collect();
    let content = |i: usize| &lines[i].as_ref()[quotes[i].1..];
    // The next line at depth `depth` after `i`, if it directly follows.
    let next_at = |i: usize, depth: usize| -> Option<&str> {
        (i + 1 < lines.len() && quotes[i + 1].0 == depth).then(|| content(i + 1))
    };
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    let mut state = State::Outside;
    let mut depth_now = 0usize;
    // At each depth, how many sign columns the last quoted hunk header
    // gave its lines (0 for none seen): trimmed hunks quoted there are
    // colored without counting.
    let mut lenient = [0u8; MAX_DEPTH + 1];
    for i in 0..lines.len() {
        let (depth, body) = quotes[i];
        let text = content(i);
        if depth != depth_now {
            state = State::Outside;
            depth_now = depth;
        }
        let mut line = Line {
            kind: Kind::Prose,
            quote: depth.min(u8::MAX as usize) as u8,
            body,
            old: None,
            new: None,
            signs: 0,
            minus: 0,
            plus: 0,
        };
        // A line the current state doesn't take is read again from outside.
        loop {
            match &mut state {
                State::Header => {
                    if is_meta(text) {
                        line.kind = Kind::Meta;
                    } else if text.starts_with("--- ")
                        || text.starts_with("+++ ")
                        || text.starts_with("diff --git ")
                    {
                        line.kind = Kind::FileHeader;
                    } else if let Some(h) = hunk_header(text) {
                        line.kind = Kind::Hunk;
                        if depth > 0 {
                            lenient[depth.min(MAX_DEPTH)] = h.parents;
                        }
                        state = State::Hunk(h);
                    } else {
                        state = State::Outside;
                        continue;
                    }
                }
                State::Hunk(h) => {
                    if h.done() {
                        if text.starts_with('\\') {
                            line.kind = Kind::NoNewline;
                        } else {
                            state = State::Outside;
                            continue;
                        }
                    } else if text.starts_with('\\') {
                        line.kind = Kind::NoNewline;
                    } else if let Some(read) = h.take(text) {
                        line.kind = read.kind;
                        line.old = read.old;
                        line.new = read.new;
                        line.signs = h.parents;
                        line.minus = read.minus;
                        line.plus = read.plus;
                    } else {
                        state = State::Outside;
                        continue;
                    }
                }
                State::Outside => {
                    // `diff …` with a header after it, or `--- ` with
                    // `+++ ` and a hunk header after it, starts a file.
                    let git = text.starts_with("diff --git ")
                        || text.starts_with("diff --cc ")
                        || text.starts_with("diff --combined ");
                    let diff = text.starts_with("diff ")
                        && next_at(i, depth).is_some_and(|n| {
                            is_meta(n) || n.starts_with("--- ") || n.starts_with("Only in ")
                        });
                    let unified = text.starts_with("--- ")
                        && next_at(i, depth).is_some_and(|n| n.starts_with("+++ "))
                        && i + 2 < lines.len()
                        && quotes[i + 2].0 == depth
                        && hunk_header(content(i + 2)).is_some();
                    if git || diff || unified {
                        line.kind = Kind::FileHeader;
                        state = State::Header;
                    } else if let Some(h) = hunk_header(text) {
                        line.kind = Kind::Hunk;
                        if depth > 0 {
                            lenient[depth.min(MAX_DEPTH)] = h.parents;
                        }
                        state = State::Hunk(h);
                    } else if depth > 0 && lenient[depth.min(MAX_DEPTH)] > 0 {
                        // A reviewer's trimmed quote of a hunk.
                        let parents = lenient[depth.min(MAX_DEPTH)];
                        line.kind = if text.starts_with("+++ ") || text.starts_with("--- ") {
                            Kind::FileHeader
                        } else if text.starts_with("\\ ") {
                            Kind::NoNewline
                        } else if is_meta(text) {
                            Kind::Meta
                        } else {
                            match signs_of(text, parents as usize) {
                                Some(signs) if !text.is_empty() => {
                                    line.signs = parents;
                                    line.minus = signs.minus;
                                    line.plus = signs.plus;
                                    signs.kind
                                }
                                _ => Kind::Prose,
                            }
                        };
                    }
                }
            }
            break;
        }
        out.push(line);
    }
    mark_diffstats(&mut out, lines, &quotes);
    out
}

/// Where the parser is.
#[derive(Clone, Copy, Debug)]
enum State {
    Outside,
    /// In a file's header, before its first hunk.
    Header,
    Hunk(HunkHeader),
}

/// A hunk header's line numbers and how many of its lines are still to
/// come: one old side per parent (a combined diff has several).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HunkHeader {
    parents: u8,
    /// The first parent's next line number; the line numbers shown.
    old_line: u32,
    new_line: u32,
    old_left: [u32; MAX_PARENTS],
    new_left: u32,
}

/// What a hunk's line is, read from its sign columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Signs {
    kind: Kind,
    /// Which parents have the line (bit per parent).
    in_parents: u8,
    /// Whether the result has it.
    in_result: bool,
    /// The columns holding a `-`, and those holding a `+`.
    minus: u8,
    plus: u8,
}

/// A hunk line's sign columns (`parents` of them) read: a `-` in a column
/// means the line is that parent's and not the result's; a `+`, the
/// result's and not that parent's; a space, both's (for a line no parent
/// removed). A column missing at the end (a mailer took the trailing
/// space of an empty context line) is a space. `None` where a column is
/// anything else.
fn signs_of(text: &str, parents: usize) -> Option<Signs> {
    let b = text.as_bytes();
    let mut removed = 0u8;
    let mut added = 0u8;
    for p in 0..parents {
        match b.get(p).copied().unwrap_or(b' ') {
            b' ' => {}
            b'+' => added |= 1 << p,
            b'-' => removed |= 1 << p,
            _ => return None,
        }
    }
    let all = if parents >= 8 {
        u8::MAX
    } else {
        (1u8 << parents) - 1
    };
    Some(if removed != 0 {
        Signs {
            kind: Kind::Removed,
            in_parents: removed,
            in_result: false,
            minus: removed,
            plus: added,
        }
    } else {
        Signs {
            kind: if added != 0 {
                Kind::Added
            } else {
                Kind::Context
            },
            in_parents: all & !added,
            in_result: true,
            minus: 0,
            plus: added,
        }
    })
}

/// A hunk line read by `HunkHeader::take`.
struct Taken {
    kind: Kind,
    old: Option<u32>,
    new: Option<u32>,
    minus: u8,
    plus: u8,
}

impl HunkHeader {
    /// Whether every line the header counts has come.
    fn done(&self) -> bool {
        self.new_left == 0
            && self.old_left[..self.parents as usize]
                .iter()
                .all(|&n| n == 0)
    }

    /// Reads `text` as the hunk's next line, counting it down; `None` when
    /// it can't be one (a column isn't a sign, or a side it is on has no
    /// lines left).
    fn take(&mut self, text: &str) -> Option<Taken> {
        let parents = self.parents as usize;
        let signs = signs_of(text, parents)?;
        if signs.in_result && self.new_left == 0 {
            return None;
        }
        let has = |p: usize| signs.in_parents & (1 << p) != 0;
        let sides = &mut self.old_left[..parents];
        if sides
            .iter()
            .enumerate()
            .any(|(p, &left)| has(p) && left == 0)
        {
            return None;
        }
        for (p, left) in sides.iter_mut().enumerate() {
            if has(p) {
                *left -= 1;
            }
        }
        let old = (signs.in_parents & 1 != 0).then(|| {
            let n = self.old_line;
            self.old_line = n.saturating_add(1);
            n
        });
        let new = signs.in_result.then(|| {
            self.new_left -= 1;
            let n = self.new_line;
            self.new_line = n.saturating_add(1);
            n
        });
        Some(Taken {
            kind: signs.kind,
            old,
            new,
            minus: signs.minus,
            plus: signs.plus,
        })
    }
}

/// `@@ -a[,b] +c[,d] @@[ section]`, strictly: numbers, counts (1 where
/// left out), and the closing `@@`. A merge's combined diff writes one
/// more `@` per parent past the first, and an old range for each:
/// `@@@ -a,b -c,d +e,f @@@`.
fn hunk_header(line: &str) -> Option<HunkHeader> {
    let ats = line.bytes().take_while(|&b| b == b'@').count();
    if !(2..=MAX_PARENTS + 1).contains(&ats) {
        return None;
    }
    let parents = ats - 1;
    let marks = &line[..ats];
    let mut rest = line[ats..].strip_prefix(' ')?;
    let range = |s: &str| -> Option<(u32, u32)> {
        let (start, count) = match s.split_once(',') {
            Some((a, b)) => (a, b),
            None => (s, "1"),
        };
        let digits =
            |t: &str| !t.is_empty() && t.len() <= 9 && t.bytes().all(|b| b.is_ascii_digit());
        if !digits(start) || !digits(count) {
            return None;
        }
        Some((start.parse().ok()?, count.parse().ok()?))
    };
    let mut old_left = [0u32; MAX_PARENTS];
    let mut first_old = 0;
    for (p, left) in old_left.iter_mut().enumerate().take(parents) {
        let r = rest.strip_prefix('-')?;
        let (old, after) = r.split_once(' ')?;
        let (start, count) = range(old)?;
        if p == 0 {
            first_old = start;
        }
        *left = count;
        rest = after;
    }
    let r = rest.strip_prefix('+')?;
    let (new, after) = r.split_once(' ')?;
    let (new_line, new_left) = range(new)?;
    let after = after.strip_prefix(marks)?;
    if !(after.is_empty() || after.starts_with(' ')) {
        return None;
    }
    Some(HunkHeader {
        parents: parents as u8,
        // An empty side ("-0,0") starts nowhere; its lines, if any, at 1.
        old_line: first_old.max(1),
        new_line: new_line.max(1),
        old_left,
        new_left,
    })
}

/// Git's extended header lines (and `diff`'s own notes about a file).
fn is_meta(line: &str) -> bool {
    const META: [&str; 16] = [
        "index ",
        "new file mode ",
        "deleted file mode ",
        "old mode ",
        "new mode ",
        "similarity index ",
        "dissimilarity index ",
        "rename from ",
        "rename to ",
        "copy from ",
        "copy to ",
        "Binary files ",
        "GIT binary patch",
        "Only in ",
        "literal ",
        "delta ",
    ];
    META.iter().any(|m| line.starts_with(m))
}

/// How deeply `line` is quoted, and where its text begins: `>`, `>>` and
/// `> >` each count, and one space after the last marker is the quote's.
/// A marker must start the line: ` > x` is a diff's context line.
fn quote_prefix(line: &str) -> (usize, usize) {
    let b = line.as_bytes();
    let (mut i, mut depth, mut body) = (0, 0, 0);
    while b.get(i) == Some(&b'>') {
        depth += 1;
        i += 1;
        body = i;
        if b.get(i) == Some(&b' ') {
            body = i + 1;
            if b.get(i + 1) == Some(&b'>') {
                i += 1;
            } else {
                break;
            }
        }
    }
    (depth, body)
}

/// A diffstat line's bars: where its `+` and its `-` signs are, as byte
/// ranges of the line's text (after any quote), either possibly empty.
pub fn stat_bars(text: &str) -> Option<(Range<usize>, Range<usize>)> {
    let bar = text.rfind(" | ")?;
    let right_trimmed = text[bar + 3..].trim_start();
    let digits = right_trimmed.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let signs = right_trimmed[digits..].trim_start();
    let at = text.len() - signs.len();
    let plus = signs.bytes().take_while(|&b| b == b'+').count();
    let minus = signs[plus..].bytes().take_while(|&b| b == b'-').count();
    if plus + minus != signs.trim_end().len() {
        return None;
    }
    Some((at..at + plus, at + plus..at + plus + minus))
}

/// Whether `text` is a diffstat's line for a file: ` path | 12 ++--` or
/// ` image.png | Bin 0 -> 1234 bytes`.
fn is_stat_line(text: &str) -> bool {
    if !text.starts_with(' ') || text.trim().is_empty() {
        return false;
    }
    match text.rfind(" | ") {
        Some(bar) if !text[..bar].trim().is_empty() => {
            let right = text[bar + 3..].trim_start();
            right.starts_with("Bin ") || stat_bars(text).is_some()
        }
        _ => false,
    }
}

/// Whether `text` is a diffstat's summary:
/// ` 3 files changed, 10 insertions(+), 2 deletions(-)`.
fn is_stat_summary(text: &str) -> bool {
    let t = text.trim_start();
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0
        && (t[digits..].starts_with(" file changed") || t[digits..].starts_with(" files changed"))
}

/// Marks the diffstats among the prose: runs of stat lines (at one quote
/// depth) that end in a summary. A line that merely has a `|` in it,
/// without a summary under it, stays prose.
fn mark_diffstats<S: AsRef<str>>(out: &mut [Line], lines: &[S], quotes: &[(usize, usize)]) {
    let mut i = 0;
    while i < out.len() {
        let text = |j: usize| &lines[j].as_ref()[quotes[j].1..];
        if out[i].kind != Kind::Prose || !is_stat_line(text(i)) {
            i += 1;
            continue;
        }
        let depth = quotes[i].0;
        let mut j = i;
        while j < out.len()
            && out[j].kind == Kind::Prose
            && quotes[j].0 == depth
            && is_stat_line(text(j))
        {
            j += 1;
        }
        if j < out.len()
            && out[j].kind == Kind::Prose
            && quotes[j].0 == depth
            && is_stat_summary(text(j))
        {
            for line in &mut out[i..j] {
                line.kind = Kind::Stat;
            }
            out[j].kind = Kind::StatSummary;
            i = j + 1;
        } else {
            i = j.max(i + 1);
        }
    }
}

/// The text's runs of diff and of prose. Empty lines between two parts
/// of one diff (at one quote depth: files, a diffstat and its diff) join
/// it, marked `Kind::Blank`, so a patch of several files is one block.
fn blocks<S: AsRef<str>>(lines: &mut [Line], text: &[S]) -> Vec<Block> {
    let mut i = 0;
    while i < lines.len() {
        if lines[i].kind != Kind::Prose {
            i += 1;
            continue;
        }
        let start = i;
        while i < lines.len() && lines[i].kind == Kind::Prose {
            i += 1;
        }
        if start == 0 || i == lines.len() {
            continue;
        }
        let depth = lines[i].quote;
        let (before, after) = (lines[start - 1].kind, lines[i].kind);
        let joins = lines[start - 1].quote == depth
            && (after.header()
                || matches!(after, Kind::Hunk | Kind::Stat)
                || before == Kind::StatSummary);
        let blank = (start..i).all(|j| {
            lines[j].quote == depth
                && text[j]
                    .as_ref()
                    .get(lines[j].body..)
                    .unwrap_or("")
                    .trim()
                    .is_empty()
        });
        if joins && blank {
            for line in &mut lines[start..i] {
                line.kind = Kind::Blank;
            }
        }
    }
    let mut out: Vec<Block> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let diff = line.kind != Kind::Prose;
        match out.last_mut() {
            Some(b) if b.diff == diff => b.lines.end = i + 1,
            _ => out.push(Block {
                diff,
                lines: i..i + 1,
            }),
        }
    }
    out
}

/// The files and hunks of the diff blocks.
fn files_and_hunks(lines: &[Line], text: &[&str], blocks: &[Block]) -> (Vec<File>, Vec<Hunk>) {
    let mut files: Vec<File> = Vec::new();
    let mut hunks: Vec<Hunk> = Vec::new();
    // The file each quote depth's hunks change: none until a header names
    // one. A review's comments split its quote into blocks; the hunks
    // quoted after a comment still change the file named before it.
    let mut current: [Option<usize>; MAX_DEPTH + 1] = [None; MAX_DEPTH + 1];
    for block in blocks.iter().filter(|b| b.diff) {
        let mut i = block.lines.start;
        while i < block.lines.end {
            let line = &lines[i];
            let content = &text[i][line.body..];
            let file = &mut current[(line.quote as usize).min(MAX_DEPTH)];
            match line.kind {
                Kind::FileHeader | Kind::Meta => {
                    // `diff …` always starts a file; any other header line
                    // does unless it continues the current file's header.
                    let continues = file.is_some_and(|f| {
                        let h = &files[f].header;
                        !h.is_empty() && h.end == i
                    });
                    let starts = content.starts_with("diff ") || !continues;
                    if starts {
                        files.push(File {
                            path: String::new(),
                            header: i..i + 1,
                            added: 0,
                            removed: 0,
                        });
                        *file = Some(files.len() - 1);
                    } else if let Some(f) = *file {
                        files[f].header.end = i + 1;
                    }
                    if let Some(f) = *file {
                        name_file(&mut files[f], content);
                    }
                    i += 1;
                }
                Kind::Hunk => {
                    let start = i;
                    i += 1;
                    while i < block.lines.end
                        && matches!(
                            lines[i].kind,
                            Kind::Added | Kind::Removed | Kind::Context | Kind::NoNewline
                        )
                    {
                        i += 1;
                    }
                    let f = *file.get_or_insert_with(|| {
                        files.push(File {
                            path: String::new(),
                            header: start..start,
                            added: 0,
                            removed: 0,
                        });
                        files.len() - 1
                    });
                    for l in &lines[start..i] {
                        match l.kind {
                            Kind::Added => files[f].added += 1,
                            Kind::Removed => files[f].removed += 1,
                            _ => {}
                        }
                    }
                    hunks.push(Hunk {
                        file: Some(f),
                        lines: start..i,
                    });
                }
                Kind::Added | Kind::Removed | Kind::Context | Kind::NoNewline => {
                    // A reviewer's quote without its hunk's header: a hunk
                    // of its own, so it can be quoted again.
                    let start = i;
                    while i < block.lines.end
                        && matches!(
                            lines[i].kind,
                            Kind::Added | Kind::Removed | Kind::Context | Kind::NoNewline
                        )
                    {
                        i += 1;
                    }
                    hunks.push(Hunk {
                        file: *file,
                        lines: start..i,
                    });
                }
                _ => i += 1,
            }
        }
    }
    (files, hunks)
}

/// Takes the file's path from a header line that names it: `+++ b/x`
/// first (the file as it is now), else `--- a/x` (a deleted file), else
/// `diff --git a/x b/x` or `rename to x`.
fn name_file(file: &mut File, header: &str) {
    let path = |p: &str| -> Option<String> {
        // `+++ b/x\t2024-01-01 …` (diff -u's timestamps) ends at the tab.
        let p = p.split('\t').next().unwrap_or(p).trim();
        if p.is_empty() || p == "/dev/null" {
            return None;
        }
        let p = p
            .strip_prefix("a/")
            .or_else(|| p.strip_prefix("b/"))
            .unwrap_or(p);
        Some(p.chars().take(512).collect())
    };
    if let Some(p) = header.strip_prefix("+++ ").and_then(path) {
        file.path = p;
    } else if let Some(p) = header.strip_prefix("--- ").and_then(path) {
        if file.path.is_empty() {
            file.path = p;
        }
    } else if let Some(p) = header.strip_prefix("rename to ").and_then(path) {
        file.path = p;
    } else if let Some(rest) = header.strip_prefix("diff --git ")
        && file.path.is_empty()
    {
        // `a/x b/x`: the second half, when both halves are the same length
        // (paths may have spaces); else the last word.
        let half = rest.len().saturating_sub(1) / 2;
        // The space between the halves is a byte of its own, so both
        // halves end on character boundaries.
        let second = if rest.len() % 2 == 1 && rest.as_bytes().get(half) == Some(&b' ') {
            let (a, b) = (&rest[..half], &rest[half + 1..]);
            (a.get(2..) == b.get(2..)).then_some(b)
        } else {
            None
        };
        if let Some(p) = second.or_else(|| rest.rsplit(' ').next()).and_then(path) {
            file.path = p;
        }
    }
}

/// The most tokens of a line compared word by word; longer lines are
/// compared by what they start and end with alike.
const MAX_LINE_TOKENS: usize = 400;
/// The most cells (tokens × tokens) compared word by word in one text,
/// all lines together: past it, lines are compared by their ends.
pub const WORD_DIFF_BUDGET: usize = 16_000_000;

/// What a replaced line changed (`changed_words`): byte ranges of the
/// removed line, and of the added line.
pub type ChangedWords = (Vec<Range<usize>>, Vec<Range<usize>>);

/// The removed and added lines that replace one another, as pairs of
/// indexes into `lines`: in each run of removed lines followed at once by
/// a run of added lines (at one quote depth, with as many sign columns),
/// each removed line with the first added line not paired yet that
/// replaces it for one of the same parents: a `-` in a column (the line
/// was that parent's) pairs with a `+` in that column (the result's line
/// in its place). In an ordinary diff, with its one column, that is the
/// first removed line with the first added, and so on; in a merge's
/// combined diff, a line one side removed pairs with what was added over
/// that side, never with a line added over the other.
pub fn replaced_pairs(lines: &[Line]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let first = &lines[i];
        if first.kind != Kind::Removed || first.signs == 0 {
            i += 1;
            continue;
        }
        let (quote, signs) = (first.quote, first.signs);
        let same = |l: &Line, kind: Kind| l.kind == kind && l.quote == quote && l.signs == signs;
        let start = i;
        while i < lines.len() && same(&lines[i], Kind::Removed) {
            i += 1;
        }
        let added = i;
        while i < lines.len() && same(&lines[i], Kind::Added) {
            i += 1;
        }
        let mut taken = vec![false; i - added];
        for r in start..added {
            let found =
                (added..i).find(|&a| !taken[a - added] && lines[a].plus & lines[r].minus != 0);
            if let Some(a) = found {
                taken[a - added] = true;
                out.push((r, a));
            }
        }
    }
    out
}

/// A line cut into tokens for comparing word by word: runs of letters,
/// digits and `_`, runs of white space, and each other character alone.
fn tokens(text: &str) -> Vec<Range<usize>> {
    #[derive(PartialEq)]
    enum Class {
        Word,
        Space,
        Other,
    }
    let class = |c: char| {
        if c.is_alphanumeric() || c == '_' {
            Class::Word
        } else if c.is_whitespace() {
            Class::Space
        } else {
            Class::Other
        }
    };
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut last: Option<Class> = None;
    for (i, c) in text.char_indices() {
        let k = class(c);
        match out.last_mut() {
            Some(r) if last.as_ref() == Some(&k) && k != Class::Other => r.end = i + c.len_utf8(),
            _ => out.push(i..i + c.len_utf8()),
        }
        last = Some(k);
    }
    out
}

/// What changed between a removed line and the added line replacing it
/// (each without its sign): the byte ranges of each that the other
/// doesn't have, word by word. `None` where nothing changed, or where so
/// little is alike that marking words would only mark the whole line.
/// `budget` is what's left of `WORD_DIFF_BUDGET`, spent as lines are
/// compared word by word; with too little left, lines are compared by
/// what they start and end with.
pub fn changed_words(old: &str, new: &str, budget: &mut usize) -> Option<ChangedWords> {
    if old == new {
        return None;
    }
    let (a, b) = (tokens(old), tokens(new));
    let text_a = |i: usize| &old[a[i].clone()];
    let text_b = |j: usize| &new[b[j].clone()];
    // Alike at the start and end, compared token by token.
    let mut head = 0;
    while head < a.len() && head < b.len() && text_a(head) == text_b(head) {
        head += 1;
    }
    let mut tail = 0;
    while tail < a.len() - head && tail < b.len() - head && {
        text_a(a.len() - 1 - tail) == text_b(b.len() - 1 - tail)
    } {
        tail += 1;
    }
    let (ma, mb) = (a.len() - head - tail, b.len() - head - tail);
    let mut keep_a = vec![false; a.len()];
    let mut keep_b = vec![false; b.len()];
    for k in 0..head {
        keep_a[k] = true;
        keep_b[k] = true;
    }
    for k in 0..tail {
        keep_a[a.len() - 1 - k] = true;
        keep_b[b.len() - 1 - k] = true;
    }
    let cells = (ma + 1) * (mb + 1);
    if ma > 0 && mb > 0 && ma <= MAX_LINE_TOKENS && mb <= MAX_LINE_TOKENS && cells <= *budget {
        *budget -= cells;
        // The longest common run of tokens in the middle (LCS), kept.
        let w = mb + 1;
        let mut table = vec![0u16; cells];
        for x in (0..ma).rev() {
            for y in (0..mb).rev() {
                table[x * w + y] = if text_a(head + x) == text_b(head + y) {
                    table[(x + 1) * w + y + 1] + 1
                } else {
                    table[(x + 1) * w + y].max(table[x * w + y + 1])
                };
            }
        }
        let (mut x, mut y) = (0, 0);
        while x < ma && y < mb {
            if text_a(head + x) == text_b(head + y) {
                keep_a[head + x] = true;
                keep_b[head + y] = true;
                x += 1;
                y += 1;
            } else if table[(x + 1) * w + y] >= table[x * w + y + 1] {
                x += 1;
            } else {
                y += 1;
            }
        }
    }
    // Too little alike (less than half of the shorter line's visible
    // characters): the whole line changed, as its color says already.
    let visible = |text: &str| text.chars().filter(|c| !c.is_whitespace()).count();
    let kept: usize = (0..a.len())
        .filter(|&i| keep_a[i])
        .map(|i| visible(text_a(i)))
        .sum();
    if kept * 2 < visible(old).min(visible(new)) {
        return None;
    }
    let ranges = |toks: &[Range<usize>], keep: &[bool], text: &str| {
        let mut out: Vec<Range<usize>> = Vec::new();
        for (i, r) in toks.iter().enumerate() {
            if keep[i] {
                continue;
            }
            match out.last_mut() {
                // Joined across white space alone between two changes.
                Some(last) if text[last.end..r.start].chars().all(char::is_whitespace) => {
                    last.end = r.end
                }
                _ => out.push(r.clone()),
            }
        }
        out
    };
    let (ra, rb) = (ranges(&a, &keep_a, old), ranges(&b, &keep_b, new));
    (!ra.is_empty() || !rb.is_empty()).then_some((ra, rb))
}

impl Patch {
    /// A line's text as written, quote markers and all.
    pub fn raw<'a>(&self, text: &'a str, line: usize) -> &'a str {
        &text[self.ranges[line].clone()]
    }

    /// A line's text after its quote markers.
    pub fn content<'a>(&self, text: &'a str, line: usize) -> &'a str {
        let raw = self.raw(text, line);
        raw.get(self.lines[line].body..).unwrap_or("")
    }

    /// The lines quoting `hunk` in a reply takes (indexes into `lines`):
    /// its file's header, then the hunk.
    pub fn excerpt(&self, hunk: usize) -> Vec<usize> {
        let Some(h) = self.hunks.get(hunk) else {
            return Vec::new();
        };
        let mut out: Vec<usize> = h
            .file
            .and_then(|f| self.files.get(f))
            .map(|f| f.header.clone().collect())
            .unwrap_or_default();
        out.extend(h.lines.clone());
        out
    }

    /// `hunk` quoted for a plain-text reply: its file's header and lines,
    /// each behind `>` (`>>` for what was quoted already), as reviews of
    /// patches on mailing lists quote them.
    pub fn quote_plain(&self, text: &str, hunk: usize) -> String {
        let mut out = String::new();
        for i in self.excerpt(hunk) {
            let raw = self.raw(text, i);
            if raw.is_empty() || raw.starts_with('>') {
                out.push('>');
            } else {
                out.push_str("> ");
            }
            out.push_str(raw);
            out.push('\n');
        }
        out
    }

    /// `hunk` quoted for a formatted (Markdown) reply: a quoted `diff` code
    /// block of its lines without their own quote markers, so Markdown
    /// doesn't read `- x` as a list, nor `+++` as anything.
    pub fn quote_markdown(&self, text: &str, hunk: usize) -> String {
        let lines: Vec<&str> = self
            .excerpt(hunk)
            .into_iter()
            .map(|i| self.content(text, i))
            .collect();
        // A fence longer than any run of backticks in the lines.
        let longest = lines
            .iter()
            .map(|l| l.split(|c| c != '`').map(str::len).max().unwrap_or(0))
            .max()
            .unwrap_or(0);
        let fence = "`".repeat(longest.max(2) + 1);
        let mut out = format!("> {fence}diff\n");
        for l in lines {
            out.push_str("> ");
            out.push_str(l);
            out.push('\n');
        }
        out.push_str("> ");
        out.push_str(&fence);
        out.push('\n');
        out
    }
}

#[cfg(test)]
#[path = "patch_tests.rs"]
mod tests;
