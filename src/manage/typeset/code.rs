//! Code blocks colored by language: the language a block names (its
//! fence's word, ```` ```rust ````) or, naming none, the one its text reads
//! as; its text split into tokens with Sublime Text's grammars (syntect)
//! and colored by a theme.
//!
//! What a message holds is the sender's, but a reply quotes what others
//! wrote, so the work is bounded: lines longer than `MAX_LINE`, blocks
//! larger than `MAX_BLOCK` and anything past a message's `Budget` stay as
//! they are, uncolored. syntect's regular expressions (fancy-regex) give up
//! on a pathological backtrack and count it as no match.

use super::CodeTheme;
use crate::manage::richtext::Color;
use std::ops::Range;
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use syntect::highlighting::{FontStyle, HighlightIterator, HighlightState, Highlighter, Theme};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet};
use web_time::Instant;

/// The longest line colored, in bytes; from a longer one on, the block is
/// left as it is (minified code, a base64 dump).
pub const MAX_LINE: usize = 4 * 1024;
/// The largest block colored, in bytes.
pub const MAX_BLOCK: usize = 128 * 1024;
/// How much code one message has colored, in bytes, and for how long.
pub const MESSAGE_BYTES: usize = 512 * 1024;
pub const MESSAGE_TIME: Duration = Duration::from_secs(3);
/// How much of a block its language is told from.
const DETECT_BYTES: usize = 4 * 1024;

/// The grammars, read on first use (some milliseconds) and let go a while
/// after the last code was colored: their regular expressions, compiled as
/// they're used, grow to megabytes, and most sessions color no code at all
/// after the message that had some.
static SYNTAXES: crate::manage::memory::Expiring<SyntaxSet> =
    crate::manage::memory::Expiring::new(SyntaxSet::load_defaults_newlines, SYNTAXES_IDLE);
const SYNTAXES_IDLE: Duration = Duration::from_secs(120);

/// A language's grammar, holding the grammars it's one of (`SYNTAXES`)
/// while it is kept.
pub struct Syntax {
    set: Arc<SyntaxSet>,
    index: usize,
}

impl Syntax {
    fn of(set: &Arc<SyntaxSet>, syntax: &SyntaxReference) -> Option<Self> {
        let index = set
            .syntaxes()
            .iter()
            .position(|s| std::ptr::eq(s, syntax))?;
        Some(Syntax {
            set: set.clone(),
            index,
        })
    }
}

impl std::ops::Deref for Syntax {
    type Target = SyntaxReference;
    fn deref(&self) -> &SyntaxReference {
        &self.set.syntaxes()[self.index]
    }
}
static THEMES: LazyLock<syntect::highlighting::ThemeSet> =
    LazyLock::new(syntect::highlighting::ThemeSet::load_defaults);

/// What's left of a message's allowance for coloring code.
#[derive(Debug)]
pub struct Budget {
    bytes: usize,
    until: Option<Instant>,
}

impl Default for Budget {
    fn default() -> Self {
        Budget {
            bytes: MESSAGE_BYTES,
            until: None,
        }
    }
}

impl Budget {
    /// Takes `len` bytes, if that many are left and there's time.
    fn take(&mut self, len: usize) -> bool {
        let until = *self
            .until
            .get_or_insert_with(|| Instant::now() + MESSAGE_TIME);
        if len > self.bytes || Instant::now() >= until {
            return false;
        }
        self.bytes -= len;
        true
    }
    fn in_time(&self) -> bool {
        self.until.is_none_or(|u| Instant::now() < u)
    }
}

/// How a token looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenStyle {
    /// `None`: the block's own color.
    pub color: Option<Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

/// A code block's tokens' looks, as byte ranges of its text (those in
/// the box's own color, `palette`, left out), in order.
#[derive(Clone, Debug)]
pub struct Colored {
    pub spans: Vec<(Range<usize>, TokenStyle)>,
}

/// The box a theme draws code in, without tokens.
pub fn palette(theme: CodeTheme) -> (Color, Color) {
    let t = syntect_theme(theme);
    let background = t
        .settings
        .background
        .map_or(Color::rgb(255, 255, 255), opaque_on_white);
    let foreground = t
        .settings
        .foreground
        .map_or(Color::rgb(0x1f, 0x23, 0x28), |c| blend(c, background));
    (background, foreground)
}

fn syntect_theme(theme: CodeTheme) -> &'static Theme {
    let themes = &THEMES.themes;
    themes
        .get(theme.syntect_name())
        .or_else(|| themes.get(CodeTheme::default().syntect_name()))
        .or_else(|| themes.values().next())
        .expect("syntect builds its themes in")
}

/// `c` drawn over `under`, as one opaque color: mail apps' support for
/// translucent colors varies.
fn blend(c: syntect::highlighting::Color, under: Color) -> Color {
    let a = c.a as u32;
    let mix =
        |top: u8, bottom: u8| ((top as u32 * a + bottom as u32 * (255 - a) + 127) / 255) as u8;
    Color::rgb(mix(c.r, under.r), mix(c.g, under.g), mix(c.b, under.b))
}

fn opaque_on_white(c: syntect::highlighting::Color) -> Color {
    blend(c, Color::rgb(255, 255, 255))
}

/// Words a fence takes to mean "don't color this".
const PLAIN_WORDS: &[&str] = &[
    "text",
    "txt",
    "plain",
    "plaintext",
    "none",
    "nohighlight",
    "no-highlight",
    "output",
];

/// Names people give languages that the grammars know by another.
const ALIASES: &[(&str, &str)] = &[
    ("js", "JavaScript"),
    ("jsx", "JavaScript"),
    ("mjs", "JavaScript"),
    ("cjs", "JavaScript"),
    ("node", "JavaScript"),
    ("javascript", "JavaScript"),
    // No TypeScript grammar is built in; JavaScript's colors most of it.
    ("ts", "JavaScript"),
    ("tsx", "JavaScript"),
    ("typescript", "JavaScript"),
    ("py", "Python"),
    ("py3", "Python"),
    ("python3", "Python"),
    ("sh", "Bourne Again Shell (bash)"),
    ("shell", "Bourne Again Shell (bash)"),
    ("bash", "Bourne Again Shell (bash)"),
    ("zsh", "Bourne Again Shell (bash)"),
    ("console", "Bourne Again Shell (bash)"),
    ("shellsession", "Bourne Again Shell (bash)"),
    ("cpp", "C++"),
    ("c++", "C++"),
    ("cxx", "C++"),
    ("hpp", "C++"),
    ("cs", "C#"),
    ("csharp", "C#"),
    ("c#", "C#"),
    ("objc", "Objective-C"),
    ("objective-c", "Objective-C"),
    ("rs", "Rust"),
    ("rust", "Rust"),
    ("golang", "Go"),
    ("go", "Go"),
    ("rb", "Ruby"),
    ("ruby", "Ruby"),
    ("yml", "YAML"),
    ("yaml", "YAML"),
    ("json", "JSON"),
    ("jsonc", "JSON"),
    ("json5", "JSON"),
    ("html", "HTML"),
    ("xhtml", "HTML"),
    ("xml", "XML"),
    ("svg", "XML"),
    ("plist", "XML"),
    ("md", "Markdown"),
    ("markdown", "Markdown"),
    ("tex", "LaTeX"),
    ("latex", "LaTeX"),
    ("diff", "Diff"),
    ("patch", "Diff"),
    ("make", "Makefile"),
    ("makefile", "Makefile"),
    ("bat", "Batch File"),
    ("cmd", "Batch File"),
    ("batch", "Batch File"),
    ("pl", "Perl"),
    ("perl", "Perl"),
    ("hs", "Haskell"),
    ("haskell", "Haskell"),
    ("ml", "OCaml"),
    ("ocaml", "OCaml"),
    ("clj", "Clojure"),
    ("clojure", "Clojure"),
    ("erl", "Erlang"),
    ("erlang", "Erlang"),
    ("r", "R"),
    ("matlab", "MATLAB"),
    ("dot", "Graphviz (DOT)"),
    ("graphviz", "Graphviz (DOT)"),
    ("properties", "Java Properties"),
    ("sql", "SQL"),
    ("mysql", "SQL"),
    ("postgresql", "SQL"),
    ("postgres", "SQL"),
    ("sqlite", "SQL"),
    ("plsql", "SQL"),
    ("css", "CSS"),
    ("lua", "Lua"),
    ("php", "PHP"),
    ("java", "Java"),
    ("scala", "Scala"),
    ("groovy", "Groovy"),
    ("gradle", "Groovy"),
    ("lisp", "Lisp"),
    ("elisp", "Lisp"),
    ("scheme", "Lisp"),
    ("pascal", "Pascal"),
    ("delphi", "Pascal"),
    ("d", "D"),
    ("tcl", "Tcl"),
    ("rst", "reStructuredText"),
    ("applescript", "AppleScript"),
    ("actionscript", "ActionScript"),
    ("c", "C"),
    ("h", "C"),
];

/// A code block's language as written after its fence (or in its HTML's
/// `language-…` class): its first word, without Pandoc's braces and dot
/// (`{.python}`) or attributes after a comma (`rust,ignore`); lowercase.
/// `None` for none.
pub fn info_word(info: &str) -> Option<String> {
    let word = info
        .trim()
        .trim_start_matches('{')
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '{' | '}'))
        .find(|w| !w.is_empty())?
        .trim_start_matches('.');
    let word: String = word.chars().take(40).collect::<String>().to_lowercase();
    (!word.is_empty()
        && word
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '+' | '#' | '_' | '.')))
    .then_some(word)
}

/// The language code is colored in: the one `info` names (`None`, if it
/// names one the grammars don't know or asks for none) or, without
/// `info`, the one `code` reads as, if any.
pub fn language(info: Option<&str>, code: &str) -> Option<Syntax> {
    let set = SYNTAXES.get();
    let syntaxes = &*set;
    let found = match info.and_then(info_word) {
        Some(word) if PLAIN_WORDS.contains(&word.as_str()) => None,
        Some(word) => ALIASES
            .iter()
            .find(|(alias, _)| *alias == word)
            .and_then(|(_, name)| syntaxes.find_syntax_by_name(name))
            .or_else(|| syntaxes.find_syntax_by_token(&word)),
        None => detect_in(syntaxes, code),
    };
    found
        .filter(|s| s.name != "Plain Text")
        .and_then(|s| Syntax::of(&set, s))
}

/// The name of the language `code` is colored in.
#[cfg(test)]
pub fn language_name(info: Option<&str>, code: &str) -> Option<&'static str> {
    language(info, code).map(|s| &*Box::leak(s.name.clone().into_boxed_str()))
}

/// Signs of each language a block without a name might be in: patterns
/// over its first lines, each counted once, with how much it says.
struct Signs {
    syntax: &'static str,
    patterns: Vec<(regex::Regex, i32)>,
}

static SIGNS: LazyLock<Vec<Signs>> = LazyLock::new(|| {
    let table: &[(&str, &[(&str, i32)])] = &[
        (
            "Rust",
            &[
                (r"\bfn\s+\w+\s*(<[^>\n]*>)?\s*\(", 3),
                (r"\blet\s+(mut\s+)?\w+", 1),
                (
                    r"\bimpl\b|\btrait\s+\w+|\bpub\s+(fn|struct|enum|mod|use)\b",
                    3,
                ),
                (r"\w+!\(|#\[\w+", 2),
                (r"&mut\s|\bSome\(|\bOk\(|\bunwrap\(\)|::new\(", 2),
                (r"\buse\s+\w+(::\w+)+", 2),
            ],
        ),
        (
            "Python",
            &[
                (r"(?m)^\s*def\s+\w+\s*\(.*\)\s*(->\s*[^:]+)?:\s*$", 4),
                (r"(?m)^\s*(from\s+[\w.]+\s+)?import\s+\w+", 2),
                (r"(?m)^\s*(elif|except|with)\b.*:\s*$|\bself\.", 2),
                (r"(?m)^\s*class\s+\w+(\(.*\))?:\s*$", 3),
                (r"\bprint\(|\bNone\b|\bTrue\b|\bFalse\b|__\w+__", 1),
                (r"(?m)^\s*(if|for|while)\s.*:\s*$", 1),
            ],
        ),
        (
            "JavaScript",
            &[
                (r"\b(const|let|var)\s+\w+\s*=", 2),
                (r"=>", 1),
                (r"\bfunction\s*\w*\s*\(", 2),
                (r"\bconsole\.\w+\(|\bdocument\.\w+|\bwindow\.\w+", 3),
                (
                    r"\brequire\(|\bexport\s+(default\s+)?|\bimport\s+.*\bfrom\s+['\x22]",
                    3,
                ),
                (r"===|!==|\bundefined\b|\basync\s+function|\bawait\s", 1),
            ],
        ),
        (
            "Java",
            &[
                (
                    r"\bpublic\s+(static\s+)?(final\s+)?(class|void|interface)\b",
                    3,
                ),
                (r"\bSystem\.(out|err)\.print", 4),
                (r"(?m)^\s*import\s+java(x)?\.", 4),
                (
                    r"@Override|\bprivate\s+\w+\s+\w+\s*[;=]|\bnew\s+\w+(<.*>)?\(",
                    2,
                ),
                (r"(?m)^\s*package\s+[\w.]+;", 3),
            ],
        ),
        (
            "C",
            &[
                (r#"(?m)^\s*#\s*include\s*[<"]"#, 3),
                (r"\bint\s+main\s*\(", 2),
                (r"\b(printf|malloc|free|sizeof|memcpy|strlen)\s*\(", 2),
                (r"(?m)^\s*#\s*(define|ifdef|ifndef|endif)\b", 2),
                (r"\b(unsigned|struct|typedef)\s", 1),
            ],
        ),
        (
            "C++",
            &[
                (r"\bstd::", 3),
                (r"#\s*include\s*<(iostream|vector|string|memory|map)>", 3),
                (r"\b(cout|cin|cerr)\s*(<<|>>)", 3),
                (
                    r"\btemplate\s*<|\bnamespace\s+\w+|\bclass\s+\w+\s*(:\s*public)?",
                    2,
                ),
                (r"::\w+\(|\bnullptr\b|\bauto\s+\w+\s*=", 1),
            ],
        ),
        (
            "C#",
            &[
                (r"(?m)^\s*using\s+System(\.\w+)*;", 4),
                (r"\bConsole\.Write(Line)?\(", 4),
                (r"\bnamespace\s+[\w.]+", 2),
                (r"\bpublic\s+(partial\s+)?(class|interface|record)\b", 1),
                (r"\b(var|string|async\s+Task)\s+\w+", 1),
                (r"\{\s*get;\s*(set;)?\s*\}", 3),
            ],
        ),
        (
            "Go",
            &[
                (r"(?m)^package\s+\w+\s*$", 3),
                (r"\bfunc\s+(\(\w+\s+\*?\w+\)\s*)?\w+\s*\(", 3),
                (r":=", 1),
                (r"\bfmt\.\w+\(|\berr\s*!=\s*nil\b", 3),
                (r"(?m)^import\s+\(", 2),
            ],
        ),
        (
            "SQL",
            &[
                (r"(?i)\bselect\b[\s\S]{0,200}?\bfrom\b", 3),
                (
                    r"(?i)\b(insert\s+into|create\s+(table|index|view)|alter\s+table|drop\s+table|delete\s+from)\b",
                    4,
                ),
                (r"(?i)\bupdate\s+\w+\s+set\b", 3),
                (
                    r"(?i)\b(inner|left|right|outer)\s+join\b|\bgroup\s+by\b|\border\s+by\b",
                    2,
                ),
                (r"(?i)\bwhere\b", 1),
            ],
        ),
        (
            "Bourne Again Shell (bash)",
            &[
                (r"(?m)^\s*\$\s+\w", 3),
                (
                    r"(?m)^\s*(sudo|apt(-get)?|brew|dnf|yum|pacman|npm|pip3?|cargo|git|docker|kubectl|curl|wget|make)\s",
                    3,
                ),
                (
                    r"(?m)^\s*(echo|export|cd|ls|grep|chmod|chown|mkdir|rm|cp|mv|cat|source)\s",
                    2,
                ),
                (r"\$\{\w+|\$\(\w|\bfi\b|\bdone\b|\besac\b", 2),
                (r"\s\|\s*\w+|\s&&\s|\s--?\w[\w-]*", 1),
            ],
        ),
        (
            "HTML",
            &[
                (r"(?i)<!doctype\s+html|<html[\s>]", 5),
                (
                    r"(?i)<(div|span|p|a|body|head|table|ul|li|script|style|br|img)[\s>/]",
                    3,
                ),
                (r"(?i)</(div|span|p|a|body|head|table|ul|li)>", 2),
            ],
        ),
        (
            "XML",
            &[
                (r"^\s*<\?xml\s", 6),
                (r"<\w+:\w+[\s>]|xmlns(:\w+)?=", 3),
                (r"</\w+>", 1),
            ],
        ),
        (
            "CSS",
            &[
                (
                    r"(?m)^\s*([.#]?[\w-]+(\s*[>+~,]?\s*[.#]?[\w-]+)*|@media[^{]*)\s*\{\s*$",
                    2,
                ),
                (
                    r"(?m)^\s*(color|margin|padding|display|font-size|font-family|background(-color)?|border|width|height)\s*:\s*[^;]+;",
                    4,
                ),
            ],
        ),
        (
            "YAML",
            &[
                (r"(?m)^---\s*$", 2),
                (r"(?m)^[\w-]+:\s*$", 1),
                (r"(?m)^\s*[\w-]+:\s+\S", 2),
                (r"(?m)^\s*-\s+[\w-]+:\s", 2),
            ],
        ),
        (
            "Ruby",
            &[
                (r"(?m)^\s*def\s+\w+[?!]?(\(.*\))?\s*$", 3),
                (r"(?m)^\s*end\s*$", 2),
                (
                    r"\bputs\s|\.each\s+do\b|\bdo\s*\|\w+\||\battr_(reader|accessor)\b",
                    3,
                ),
                (r"(?m)^\s*require\s+['\x22]", 2),
            ],
        ),
        (
            "PHP",
            &[
                (r"<\?php", 8),
                (r"\$\w+\s*=", 1),
                (r"\becho\s|\bfunction\s+\w+\s*\(\s*\$", 2),
            ],
        ),
        (
            "Diff",
            &[
                (r"(?m)^@@ -\d+(,\d+)? \+\d+(,\d+)? @@", 6),
                (r"(?m)^(\+\+\+|---) \S", 2),
                (r"(?m)^diff --git ", 4),
            ],
        ),
        (
            "Haskell",
            &[
                (r"(?m)^\w+\s*::\s*\w", 3),
                (r"(?m)^import\s+(qualified\s+)?[A-Z][\w.]*", 2),
                (r"(?m)^module\s+[A-Z][\w.]*\s+where", 4),
                (r"\bwhere\s*$|<-|\$\s", 1),
            ],
        ),
        (
            "Lua",
            &[
                (r"\blocal\s+\w+\s*=", 2),
                (r"\bfunction\s+[\w.:]+\s*\(", 1),
                (r"\bthen\s*$|(?m)^\s*end\s*$|\bnil\b|~=|\.\.", 1),
            ],
        ),
        (
            "Perl",
            &[
                (r"\bmy\s+[$@%]\w+", 3),
                (r"(?m)^\s*use\s+(strict|warnings);", 4),
            ],
        ),
    ];
    table
        .iter()
        .map(|(syntax, patterns)| Signs {
            syntax,
            patterns: patterns
                .iter()
                .map(|(p, w)| (regex::Regex::new(p).expect("a valid sign pattern"), *w))
                .collect(),
        })
        .collect()
});

/// The language `code` most reads as, from its first line (`#!/bin/sh`,
/// `<?xml`), from whether it is JSON, or from the signs of the languages
/// most often mailed; `None` when nothing says enough.
fn detect_in<'a>(syntaxes: &'a SyntaxSet, code: &str) -> Option<&'a SyntaxReference> {
    let mut end = code.len().min(DETECT_BYTES);
    while !code.is_char_boundary(end) {
        end -= 1;
    }
    let head = &code[..end];
    let trimmed = head.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    let first_line = trimmed.lines().next().unwrap_or("");
    if (first_line.starts_with("#!") || first_line.starts_with("<?"))
        && let Some(s) = syntaxes.find_syntax_by_first_line(first_line)
    {
        return Some(s);
    }
    // JSON: the whole block parses as an object or array.
    if (trimmed.starts_with('{') || trimmed.starts_with('['))
        && code.len() <= MAX_BLOCK
        && serde_json::from_str::<serde::de::IgnoredAny>(code).is_ok()
    {
        return syntaxes.find_syntax_by_name("JSON");
    }
    let mut best: Option<(&str, i32)> = None;
    for signs in SIGNS.iter() {
        let score: i32 = signs
            .patterns
            .iter()
            .filter(|(p, _)| p.is_match(head))
            .map(|(_, w)| w)
            .sum();
        if score >= 4 && best.is_none_or(|(_, b)| score > b) {
            best = Some((signs.syntax, score));
        }
    }
    best.and_then(|(name, _)| syntaxes.find_syntax_by_name(name))
}

/// `code` colored as `syntax` with `theme`: `None` when it can't be (too
/// large, past the message's budget).
pub fn color(
    code: &str,
    syntax: &Syntax,
    theme: CodeTheme,
    budget: &mut Budget,
) -> Option<Colored> {
    if code.len() > MAX_BLOCK || !budget.take(code.len()) {
        return None;
    }
    let t = syntect_theme(theme);
    let (background, foreground) = palette(theme);
    let highlighter = Highlighter::new(t);
    let mut parse = ParseState::new(syntax);
    let mut state = HighlightState::new(&highlighter, ScopeStack::new());
    let mut spans: Vec<(Range<usize>, TokenStyle)> = Vec::new();
    let mut at = 0;
    for line in syntect::util::LinesWithEndings::from(code) {
        if line.len() > MAX_LINE || !budget.in_time() {
            break;
        }
        let Ok(ops) = parse.parse_line(line, &syntax.set) else {
            break;
        };
        let mut offset = at;
        for (style, text) in HighlightIterator::new(&mut state, &ops, line, &highlighter) {
            let mut range = offset..offset + text.len();
            offset = range.end;
            if text.trim().is_empty() {
                continue;
            }
            // A token ends at its line's end, not after it (a comment).
            range.end -= text.len() - text.trim_end_matches(['\n', '\r']).len();
            let fg = blend(style.foreground, background);
            let token = TokenStyle {
                color: (fg != foreground).then_some(fg),
                bold: style.font_style.contains(FontStyle::BOLD),
                italic: style.font_style.contains(FontStyle::ITALIC),
                underline: style.font_style.contains(FontStyle::UNDERLINE),
            };
            if token.color.is_none() && !token.bold && !token.italic && !token.underline {
                continue;
            }
            // Joined with the one before when only spaces are between.
            if let Some((last, style)) = spans.last_mut()
                && *style == token
                && code[last.end..range.start].trim().is_empty()
                && !code[last.end..range.start].contains('\n')
            {
                last.end = range.end;
                continue;
            }
            spans.push((range, token));
        }
        at += line.len();
    }
    Some(Colored { spans })
}

/// The CSS of a code block's box in `theme`, for its `<pre>`: its colors
/// and a monospaced font, its lines wrapped where they don't fit (mail
/// apps seldom scroll a box sideways, and a long line would widen the
/// whole message).
pub fn box_style(theme: CodeTheme) -> Vec<(String, String)> {
    let (background, foreground) = palette(theme);
    // A border a shade off the background, darker on light themes.
    let border = if background.luminance() > 0.5 {
        mix(background, Color::rgb(0, 0, 0), 0.16)
    } else {
        mix(background, Color::rgb(255, 255, 255), 0.18)
    };
    [
        ("background-color", background.to_css()),
        ("color", foreground.to_css()),
        ("border", format!("1px solid {}", border.to_css())),
        ("border-radius", "6px".into()),
        ("padding", "10px 12px".into()),
        ("margin", "8px 0".into()),
        (
            "font-family",
            "ui-monospace,SFMono-Regular,Menlo,Consolas,'Liberation Mono',monospace".into(),
        ),
        ("font-size", "13px".into()),
        ("line-height", "1.45".into()),
        ("white-space", "pre-wrap".into()),
        ("overflow-wrap", "anywhere".into()),
        ("tab-size", "4".into()),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_owned(), v))
    .collect()
}

fn mix(a: Color, b: Color, amount: f32) -> Color {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * amount).round() as u8;
    Color::rgb(m(a.r, b.r), m(a.g, b.g), m(a.b, b.b))
}

/// A token's inline CSS.
pub fn token_css(style: &TokenStyle) -> String {
    let mut css = String::new();
    if let Some(c) = style.color {
        css.push_str("color:");
        css.push_str(&c.to_css());
        css.push(';');
    }
    if style.bold {
        css.push_str("font-weight:bold;");
    }
    if style.italic {
        css.push_str("font-style:italic;");
    }
    if style.underline {
        css.push_str("text-decoration:underline;");
    }
    css
}

fn escape_into(text: &str, out: &mut String) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

/// A code block as the HTML sent: a `<pre>` in `theme`'s colors holding
/// `code`, colored as the language `info` names or `code` reads as.
pub fn block_html(code: &str, info: Option<&str>, theme: CodeTheme, budget: &mut Budget) -> String {
    let colored = language(info, code).and_then(|syntax| color(code, &syntax, theme, budget));
    let mut out = String::with_capacity(code.len() * 2 + 512);
    out.push_str("<pre style=\"");
    escape_into(
        &crate::manage::richtext::css::style_attr(&box_style(theme)),
        &mut out,
    );
    out.push_str("\"><code");
    if let Some(word) = info.and_then(info_word) {
        out.push_str(" class=\"language-");
        escape_into(&word, &mut out);
        out.push('"');
    }
    out.push_str(" style=\"font-family:inherit;font-size:inherit;background:none\">");
    let mut at = 0;
    for (range, style) in colored.iter().flat_map(|c| c.spans.iter()) {
        escape_into(&code[at..range.start], &mut out);
        out.push_str("<span style=\"");
        out.push_str(&token_css(style));
        out.push_str("\">");
        escape_into(&code[range.clone()], &mut out);
        out.push_str("</span>");
        at = range.end;
    }
    escape_into(&code[at..], &mut out);
    out.push_str("</code></pre>");
    out
}
