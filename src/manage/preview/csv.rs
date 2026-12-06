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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub rows: Vec<Vec<Arc<str>>>,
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
    let mut row: Vec<Arc<str>> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut cells = 0usize;
    let mut chars = text.chars().peekable();
    // A cell's raw text is kept to a little more than is shown.
    let keep = MAX_CELL_CHARS * 4 + 16;
    // Empty cells (often most of a sparse sheet) share one string.
    let empty: Arc<str> = Arc::from("");
    let finish_cell = |cell: &mut String, row: &mut Vec<Arc<str>>, table: &mut Table| {
        if row.len() < MAX_COLUMNS {
            if cell.is_empty() {
                row.push(empty.clone());
            } else {
                let shown = cell_text(cell);
                table.truncated |= shown.1;
                row.push(Arc::from(shown.0));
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
                push_row(&mut table, std::mem::take(&mut row));
                if table.rows.len() >= MAX_ROWS || cells >= MAX_CELLS {
                    table.truncated |= chars.peek().is_some();
                    break;
                }
            }
            c => push_kept(&mut cell, c, keep),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        finish_cell(&mut cell, &mut row, &mut table);
        push_row(&mut table, row);
    }
    table.columns = table.rows.iter().map(Vec::len).max().unwrap_or(0);
    // One pass over the cells there are (rows may be short).
    let mut widths = vec![0usize; table.columns];
    for row in &table.rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            if !cell.is_empty() {
                *width = (*width).max(cell.chars().count());
            }
        }
    }
    table.widths = widths;
    table.header = looks_like_header(&table.rows);
    table
}

/// Keeps `c` unless `cell` already holds `keep` bytes (the rest of a huge
/// cell is dropped as it's read).
fn push_kept(cell: &mut String, c: char, keep: usize) {
    if cell.len() < keep {
        cell.push(c);
    } else if !cell.ends_with('\u{1}') {
        // Marks the cell as cut (shown as "…" by `cell_text`).
        cell.push('\u{1}');
    }
}

fn push_row(table: &mut Table, row: Vec<Arc<str>>) {
    // A blank line between records isn't a row of one empty cell.
    if row.len() == 1 && row[0].is_empty() {
        return;
    }
    table.rows.push(row);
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
fn looks_like_header(rows: &[Vec<Arc<str>>]) -> bool {
    let Some(first) = rows.first() else {
        return false;
    };
    if rows.len() < 2 || first.iter().any(|c| c.trim().is_empty()) {
        return false;
    }
    let numeric = |c: &str| {
        let c = c.trim().trim_start_matches(['-', '+', '$', '€', '£']);
        !c.is_empty()
            && c.chars()
                .all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | ',' | '%' | ' '))
    };
    if first.iter().any(|c| numeric(c)) {
        return false;
    }
    let below = &rows[1..rows.len().min(50)];
    if below.iter().any(|r| r.iter().any(|c| numeric(c))) {
        return true;
    }
    let mut seen = std::collections::HashSet::new();
    first.iter().all(|c| seen.insert(c.clone()))
        && !below
            .iter()
            .any(|r| r.iter().zip(first).any(|(a, b)| a == b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(t: &Table) -> Vec<Vec<&str>> {
        t.rows
            .iter()
            .map(|r| r.iter().map(|c| &**c).collect())
            .collect()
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
        assert_eq!(t.rows[0][0].chars().count(), MAX_CELL_CHARS + 1);
        assert!(t.truncated);
        let t = parse("=HYPERLINK(\"http://x\")\u{202E},b", ',');
        assert_eq!(t.rows[0][0].as_ref(), "=HYPERLINK(\"http://x\")⟨U+202E⟩");
        let many = "1\n".repeat(MAX_ROWS + 10);
        let t = parse(&many, ',');
        assert_eq!(t.rows.len(), MAX_ROWS);
        assert!(t.truncated);
        // An unterminated quote takes the rest as one cell, not forever.
        let t = parse("\"open,a\nb", ',');
        assert_eq!(cells(&t), [vec!["open,a⏎b"]]);
    }
}
