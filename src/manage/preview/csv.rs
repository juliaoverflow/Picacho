//! Comma- (or tab-, semicolon-, pipe-) separated values, read into a
//! table for the preview (RFC 4180: quoted fields, doubled quotes, line
//! breaks inside quotes).
//!
//! Cells are shown on one line each, made safe as text lines are
//! (`text::sanitize`): a line break inside a cell shows as `⏎`. A formula
//! (`=HYPERLINK(…)`) is shown as the text it is; nothing is evaluated.

use super::text::{MAX_LINE_CHARS, sanitize};
use std::sync::Arc;

/// The most rows and columns read, and cells in all. (Every column of a
/// row in view is laid out: a few hundred columns would make scrolling
/// slow, and are read in the text view.)
pub const MAX_ROWS: usize = 100_000;
pub const MAX_COLUMNS: usize = 128;
const MAX_CELLS: usize = 2_000_000;
/// The longest cell shown, in characters.
pub const MAX_CELL_CHARS: usize = 1_000;

/// A table read from delimited text.
///
/// Its cells' text is kept one after another in one string, each cell a
/// place in it (start and length): a string of its own a cell (two million
/// of them at most) took three or four times the text itself. A value in
/// many cells is there once, its cells all at the same place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    /// Every cell's text (as shown).
    text: String,
    /// Each cell: where its text starts in `text`, and its length.
    cells: Vec<(u32, u32)>,
    /// Where each row's cells end in `cells`.
    row_ends: Vec<u32>,
    /// The most cells in a row.
    pub columns: usize,
    /// Each column's widest cell, in characters (at most `MAX_CELL_CHARS`).
    pub widths: Vec<usize>,
    /// Whether the first row names the columns.
    pub header: bool,
    pub delimiter: char,
    /// Whether there was more than was read (rows, columns or cells), or
    /// cells were cut.
    pub truncated: bool,
}

/// The delimiter of `text`: tab for a `.tsv` (`tabs`), else whichever of
/// comma, semicolon, tab and pipe splits its first lines into the most
/// columns most consistently.
pub fn delimiter(text: &str, tabs: bool) -> char {
    if tabs {
        return '\t';
    }
    let sample: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(20)
        .collect();
    let mut best = (',', 0usize);
    for d in [',', ';', '\t', '|'] {
        let counts: Vec<usize> = sample.iter().map(|l| count_outside_quotes(l, d)).collect();
        let Some(&first) = counts.first() else {
            continue;
        };
        if first == 0 {
            continue;
        }
        // Lines with as many as the first, weighted by how many.
        let consistent = counts.iter().filter(|&&c| c == first).count();
        let score = consistent * 1000 + first;
        if score > best.1 {
            best = (d, score);
        }
    }
    best.0
}

fn count_outside_quotes(line: &str, d: char) -> usize {
    let mut quoted = false;
    let mut n = 0;
    for c in line.chars() {
        if c == '"' {
            quoted = !quoted;
        } else if c == d && !quoted {
            n += 1;
        }
    }
    n
}

/// `text` read as a table with `delimiter`.
pub fn parse(text: &str, delimiter: char) -> Table {
    let mut table = Table {
        delimiter,
        ..Table::default()
    };
    let mut row: Vec<(u32, u32)> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut cells = 0usize;
    let mut chars = text.chars().peekable();
    // A cell's raw text is kept to a little more than is shown.
    let keep = MAX_CELL_CHARS * 4 + 16;
    let finish_cell = |cell: &mut String, row: &mut Vec<(u32, u32)>, table: &mut Table| {
        if row.len() < MAX_COLUMNS {
            if cell.is_empty() {
                row.push((0, 0));
            } else {
                let (shown, cut) = cell_text(cell);
                table.truncated |= cut;
                let at = table.add_text(&shown);
                row.push(at);
            }
        } else {
            table.truncated = true;
        }
        cell.clear();
    };
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    push_kept(&mut cell, '"', keep);
                } else {
                    quoted = false;
                }
            } else {
                push_kept(&mut cell, c, keep);
            }
            continue;
        }
        match c {
            '"' if cell.is_empty() => quoted = true,
            c if c == delimiter => finish_cell(&mut cell, &mut row, &mut table),
            '\r' | '\n' => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                finish_cell(&mut cell, &mut row, &mut table);
                cells += row.len();
                push_row(&mut table, &mut row);
                if table.len() >= MAX_ROWS || cells >= MAX_CELLS {
                    table.truncated |= chars.peek().is_some();
                    break;
                }
            }
            c => push_kept(&mut cell, c, keep),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        finish_cell(&mut cell, &mut row, &mut table);
        push_row(&mut table, &mut row);
    }
    table.finish();
    table
}

/// One row of a `Table`: its cells' text.
#[derive(Clone, Copy, Debug)]
pub struct Row<'a> {
    text: &'a str,
    cells: &'a [(u32, u32)],
}

impl<'a> Row<'a> {
    pub fn len(&self) -> usize {
        self.cells.len()
    }
    #[allow(dead_code)] // beside `len`
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
    /// Cell `i`'s text.
    pub fn get(&self, i: usize) -> Option<&'a str> {
        let &(at, len) = self.cells.get(i)?;
        self.text.get(at as usize..(at + len) as usize)
    }
    /// The cells' text, in order.
    pub fn iter(&self) -> impl Iterator<Item = &'a str> + 'a {
        let text = self.text;
        self.cells
            .iter()
            .map(move |&(at, len)| text.get(at as usize..(at + len) as usize).unwrap_or(""))
    }
}

impl std::ops::Index<usize> for Row<'_> {
    type Output = str;
    fn index(&self, i: usize) -> &str {
        let (at, len) = self.cells[i];
        &self.text[at as usize..(at + len) as usize]
    }
}

impl Table {
    /// How many rows.
    pub fn len(&self) -> usize {
        self.row_ends.len()
    }
    #[allow(dead_code)] // beside `len`
    pub fn is_empty(&self) -> bool {
        self.row_ends.is_empty()
    }
    /// Row `r` (which must be one of them).
    pub fn row(&self, r: usize) -> Row<'_> {
        let start = match r {
            0 => 0,
            r => self.row_ends[r - 1] as usize,
        };
        Row {
            text: &self.text,
            cells: &self.cells[start..self.row_ends[r] as usize],
        }
    }
    /// The rows, in order.
    pub fn rows(&self) -> impl Iterator<Item = Row<'_>> + '_ {
        (0..self.len()).map(|r| self.row(r))
    }

    /// Puts `shown` after the text there is: its place. Past what the
    /// places can say (4 GB, beyond any preview), an empty cell, and the
    /// table is marked cut.
    fn add_text(&mut self, shown: &str) -> (u32, u32) {
        match (
            u32::try_from(self.text.len()),
            u32::try_from(self.text.len() + shown.len()),
        ) {
            (Ok(at), Ok(_)) => {
                self.text.push_str(shown);
                (at, shown.len() as u32)
            }
            _ => {
                self.truncated = true;
                (0, 0)
            }
        }
    }

    /// Adds a row of `cells` (places in `text`).
    fn add_row(&mut self, cells: &[(u32, u32)]) {
        self.cells.extend_from_slice(cells);
        self.row_ends
            .push(u32::try_from(self.cells.len()).unwrap_or(u32::MAX));
    }

    /// A table of `rows` (cells as read: each is made safe to show and
    /// cut here), at most `MAX_ROWS` rows of `MAX_COLUMNS`; `truncated`
    /// where there was more than given.
    ///
    /// A value in many cells (a spreadsheet's repeated rows and columns,
    /// a shared string) is one string shared by them, and stays so: made
    /// shown once, its cells share what's shown, so repeating a value
    /// costs a place a cell, never a copy.
    pub fn from_rows(rows: Vec<Vec<Arc<str>>>, truncated: bool) -> Self {
        let mut table = Self {
            truncated: truncated || rows.len() > MAX_ROWS,
            ..Self::default()
        };
        // By the address of the value's text: where it's shown, once.
        let mut shown_for: std::collections::HashMap<*const u8, ((u32, u32), bool)> =
            std::collections::HashMap::new();
        let mut cells = Vec::new();
        for row in rows.into_iter().take(MAX_ROWS) {
            table.truncated |= row.len() > MAX_COLUMNS;
            cells.clear();
            for cell in row.iter().take(MAX_COLUMNS) {
                if cell.is_empty() {
                    cells.push((0, 0));
                    continue;
                }
                let (at, cut) = match shown_for.get(&cell.as_ptr()) {
                    Some(&known) => known,
                    None => {
                        let (shown, cut) = cell_text(cell);
                        let at = table.add_text(&shown);
                        shown_for.insert(cell.as_ptr(), (at, cut));
                        (at, cut)
                    }
                };
                table.truncated |= cut;
                cells.push(at);
            }
            table.add_row(&cells);
        }
        table.finish();
        table
    }

    /// Columns, their widths and whether the first row is a header, from
    /// the rows.
    fn finish(&mut self) {
        self.text.shrink_to_fit();
        self.cells.shrink_to_fit();
        self.row_ends.shrink_to_fit();
        self.columns = self.rows().map(|r| r.len()).max().unwrap_or(0);
        // One pass over the cells there are (rows may be short).
        let mut widths = vec![0usize; self.columns];
        for row in self.rows() {
            for (width, cell) in widths.iter_mut().zip(row.iter()) {
                if !cell.is_empty() {
                    *width = (*width).max(cell.chars().count());
                }
            }
        }
        self.widths = widths;
        self.header = looks_like_header(self);
    }
}

/// Keeps `c` unless `cell` already holds `keep` bytes (the rest of a huge
/// cell is dropped as it's read).
/// The most bytes of a cell's raw text kept: a little more than is shown
/// (`MAX_CELL_CHARS`), cut where kept with a mark `cell_text` shows as "…".
pub const MAX_CELL_BYTES: usize = MAX_CELL_CHARS * 4 + 16;

/// `text` within `MAX_CELL_BYTES` (at a character's boundary), marked as
/// cut where it was.
pub fn kept_cell(mut text: String) -> String {
    if text.len() > MAX_CELL_BYTES {
        let mut at = MAX_CELL_BYTES;
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        text.truncate(at);
        text.push('\u{1}');
    }
    text
}

fn push_kept(cell: &mut String, c: char, keep: usize) {
    if cell.len() < keep {
        cell.push(c);
    } else if !cell.ends_with('\u{1}') {
        // Marks the cell as cut (shown as "…" by `cell_text`).
        cell.push('\u{1}');
    }
}

fn push_row(table: &mut Table, row: &mut Vec<(u32, u32)>) {
    // A blank line between records isn't a row of one empty cell.
    if !(row.len() == 1 && row[0].1 == 0) {
        table.add_row(row);
    }
    row.clear();
}

/// A cell as shown, and whether it was cut: on one line, made safe.
fn cell_text(raw: &str) -> (String, bool) {
    let dropped = raw.ends_with('\u{1}');
    let raw = raw.trim_end_matches('\u{1}');
    let one_line: String = raw
        .chars()
        .map(|c| if c == '\n' || c == '\r' { '⏎' } else { c })
        .collect();
    let (mut shown, mut cut, _) = sanitize(&one_line);
    if shown.chars().count() > MAX_CELL_CHARS.min(MAX_LINE_CHARS) {
        let at = shown
            .char_indices()
            .nth(MAX_CELL_CHARS)
            .map(|(i, _)| i)
            .unwrap_or(shown.len());
        shown.truncate(at);
        shown.push('…');
        cut = true;
    } else if dropped && !cut {
        shown.push('…');
        cut = true;
    }
    (shown, cut)
}

/// Whether the first row names the columns: none of its cells is a number
/// and some column below it holds numbers; or, with no numbers anywhere,
/// its cells are all different, none empty, and none repeated below.
fn looks_like_header(table: &Table) -> bool {
    if table.len() < 2 {
        return false;
    }
    let first = table.row(0);
    if first.iter().any(|c| c.trim().is_empty()) {
        return false;
    }
    let numeric = |c: &str| {
        let c = c.trim().trim_start_matches(['-', '+', '$', '€', '£']);
        !c.is_empty()
            && c.chars()
                .all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | ',' | '%' | ' '))
    };
    if first.iter().any(numeric) {
        return false;
    }
    let below = || (1..table.len().min(50)).map(|r| table.row(r));
    if below().any(|r| r.iter().any(numeric)) {
        return true;
    }
    let mut seen = std::collections::HashSet::new();
    first.iter().all(|c| seen.insert(c))
        && !below().any(|r| r.iter().zip(first.iter()).any(|(a, b)| a == b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(t: &Table) -> Vec<Vec<&str>> {
        t.rows().map(|r| r.iter().collect()).collect()
    }

    #[test]
    fn quoted_fields_doubled_quotes_and_line_breaks() {
        let t = parse(
            "name,note,amount\r\n\"Doe, Jane\",\"said \"\"hi\"\"\",12\n\"multi\nline\",,3.5\n",
            ',',
        );
        assert_eq!(
            cells(&t),
            [
                vec!["name", "note", "amount"],
                vec!["Doe, Jane", "said \"hi\"", "12"],
                vec!["multi⏎line", "", "3.5"],
            ]
        );
        assert!(t.header);
        assert_eq!(t.columns, 3);
        assert_eq!(t.widths, [10, 9, 6]);
        assert!(!t.truncated);
    }

    #[test]
    fn delimiters_are_sniffed() {
        assert_eq!(delimiter("a;b;c\n1;2;3\n", false), ';');
        assert_eq!(delimiter("a\tb\n1\t2\n", false), '\t');
        assert_eq!(delimiter("a|b|c\n1|2|3", false), '|');
        assert_eq!(delimiter("\"x,y\";z\n\"1,2\";3", false), ';');
        assert_eq!(delimiter("a,b\n", true), '\t');
        assert_eq!(delimiter("just text", false), ',');
    }

    #[test]
    fn rows_without_numbers_have_a_header_only_if_it_stands_apart() {
        assert!(parse("first,last\nAda,Lovelace\nAlan,Turing", ',').header);
        assert!(!parse("a,b\na,c", ',').header);
        assert!(!parse("1,2\n3,4", ',').header);
        assert!(!parse("only one row", ',').header);
    }

    #[test]
    fn what_is_shown_is_bounded_and_safe() {
        let wide = (0..MAX_COLUMNS + 3)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let t = parse(&wide, ',');
        assert_eq!(t.columns, MAX_COLUMNS);
        assert!(t.truncated);
        let long = format!("\"{}\"", "x".repeat(MAX_CELL_CHARS * 10));
        let t = parse(&long, ',');
        assert_eq!(t.row(0)[0].chars().count(), MAX_CELL_CHARS + 1);
        assert!(t.truncated);
        let t = parse("=HYPERLINK(\"http://x\")\u{202E},b", ',');
        assert_eq!(&t.row(0)[0], "=HYPERLINK(\"http://x\")⟨U+202E⟩");
        let many = "1\n".repeat(MAX_ROWS + 10);
        let t = parse(&many, ',');
        assert_eq!(t.len(), MAX_ROWS);
        assert!(t.truncated);
        // An unterminated quote takes the rest as one cell, not forever.
        let t = parse("\"open,a\nb", ',');
        assert_eq!(cells(&t), [vec!["open,a⏎b"]]);
    }
}
