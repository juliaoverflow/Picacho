//! Source code and markup, coloured for the preview: keywords, strings,
//! comments, numbers, and markup's tags and attributes.
//!
//! A small lexer per family of languages (comment and string syntax and
//! keywords), not a parser: it colours what it recognises and leaves the
//! rest plain, line by line, carrying only whether a block comment or a
//! multi-line string is still open into the next line. It reads the lines
//! as shown (`text::sanitize`), so its ranges are the shown text's.

use std::ops::Range;

/// A language family, by file name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    Rust,
    /// C, C++, C#, Java, Kotlin, Swift, Go, Dart, Scala, Objective-C.
    CLike,
    /// JavaScript and TypeScript.
    Script,
    Python,
    Ruby,
    Php,
    /// sh, bash, zsh, fish, Makefiles, Dockerfiles.
    Shell,
    PowerShell,
    Sql,
    Lua,
    /// HTML, XML, SVG, XHTML, plist…
    Markup,
    Css,
    Json,
    /// YAML, TOML, INI, .conf, .properties.
    Config,
    /// A unified diff or patch.
    Diff,
}

/// What a range of a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Token {
    Keyword,
    String,
    Comment,
    Number,
    /// Markup's tag names; a config file's keys and sections.
    Tag,
    /// Markup's attribute names.
    Attribute,
    /// A diff's added lines.
    Added,
    /// A diff's removed lines.
    Removed,
}

/// The coloured ranges of each line (byte ranges of the line as shown).
pub type Spans = Vec<(Range<usize>, Token)>;

/// The most lines coloured; the rest of a longer file is shown plain.
pub const MAX_HIGHLIGHTED_LINES: usize = 100_000;

impl Language {
    /// The language a file is written in, by its name (and type).
    pub fn of(mime: &str, name: &str) -> Option<Self> {
        let lower = name.to_ascii_lowercase();
        let base = lower.rsplit(['/', '\\']).next().unwrap_or(&lower);
        let ext = base.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
        let by_name = match base {
            "makefile" | "gnumakefile" | "dockerfile" | "containerfile" | ".bashrc" | ".zshrc"
            | ".profile" => Some(Self::Shell),
            "cmakelists.txt" => Some(Self::Config),
            _ => None,
        };
        if by_name.is_some() {
            return by_name;
        }
        let by_ext = match ext {
            "rs" => Self::Rust,
            "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" | "cs" | "java" | "kt"
            | "kts" | "swift" | "go" | "dart" | "scala" | "m" | "mm" | "groovy" | "gradle" => {
                Self::CLike
            }
            "js" | "mjs" | "cjs" | "jsx" | "ts" | "tsx" | "mts" | "cts" => Self::Script,
            "py" | "pyw" | "pyi" => Self::Python,
            "rb" | "rake" | "gemspec" => Self::Ruby,
            "php" | "phtml" => Self::Php,
            "sh" | "bash" | "zsh" | "fish" | "ksh" | "mk" | "mak" => Self::Shell,
            "ps1" | "psm1" | "psd1" => Self::PowerShell,
            "sql" => Self::Sql,
            "lua" => Self::Lua,
            "xml" | "svg" | "xsl" | "xslt" | "xsd" | "plist" | "xaml" | "csproj" | "vcxproj"
            | "html" | "htm" | "xhtml" | "vue" | "kml" | "gpx" | "rss" | "atom" => Self::Markup,
            "css" | "scss" | "less" => Self::Css,
            "json" | "jsonc" | "geojson" | "ipynb" | "har" | "webmanifest" => Self::Json,
            "yaml" | "yml" | "toml" | "ini" | "cfg" | "conf" | "properties" | "env" | "lock" => {
                Self::Config
            }
            "diff" | "patch" => Self::Diff,
            _ => {
                return match mime.to_ascii_lowercase().as_str() {
                    "application/json" => Some(Self::Json),
                    "application/xml" | "text/xml" | "image/svg+xml" => Some(Self::Markup),
                    "application/javascript" | "text/javascript" => Some(Self::Script),
                    "text/x-python" | "text/x-script.python" => Some(Self::Python),
                    "text/x-sh" | "application/x-sh" | "application/x-shellscript" => {
                        Some(Self::Shell)
                    }
                    "text/x-diff" | "text/x-patch" => Some(Self::Diff),
                    "text/css" => Some(Self::Css),
                    "application/sql" => Some(Self::Sql),
                    m if m.starts_with("text/x-c") || m == "text/x-java" => Some(Self::CLike),
                    _ => None,
                };
            }
        };
        Some(by_ext)
    }

    fn syntax(self) -> Syntax {
        match self {
            Self::Rust => Syntax {
                line: &["//"],
                block: Some(("/*", "*/")),
                quotes: &['"'],
                keywords: RUST,
                ..Syntax::NONE
            },
            Self::CLike => Syntax {
                line: &["//"],
                block: Some(("/*", "*/")),
                quotes: &['"', '\'', '`'],
                keywords: C_LIKE,
                hash_directives: true,
                ..Syntax::NONE
            },
            Self::Script => Syntax {
                line: &["//"],
                block: Some(("/*", "*/")),
                quotes: &['"', '\''],
                multiline_quote: Some("`"),
                keywords: SCRIPT,
                ..Syntax::NONE
            },
            Self::Python => Syntax {
                line: &["#"],
                quotes: &['"', '\''],
                multiline_quote: Some("\"\"\""),
                keywords: PYTHON,
                ..Syntax::NONE
            },
            Self::Ruby => Syntax {
                line: &["#"],
                quotes: &['"', '\''],
                keywords: RUBY,
                ..Syntax::NONE
            },
            Self::Php => Syntax {
                line: &["//", "#"],
                block: Some(("/*", "*/")),
                quotes: &['"', '\''],
                keywords: PHP,
                ..Syntax::NONE
            },
            Self::Shell => Syntax {
                line: &["#"],
                quotes: &['"', '\''],
                keywords: SHELL,
                ..Syntax::NONE
            },
            Self::PowerShell => Syntax {
                line: &["#"],
                block: Some(("<#", "#>")),
                quotes: &['"', '\''],
                keywords: POWERSHELL,
                case_insensitive: true,
                ..Syntax::NONE
            },
            Self::Sql => Syntax {
                line: &["--"],
                block: Some(("/*", "*/")),
                quotes: &['\'', '"'],
                keywords: SQL,
                case_insensitive: true,
                ..Syntax::NONE
            },
            Self::Lua => Syntax {
                line: &["--"],
                block: Some(("--[[", "]]")),
                quotes: &['"', '\''],
                keywords: LUA,
                ..Syntax::NONE
            },
            Self::Css => Syntax {
                block: Some(("/*", "*/")),
                quotes: &['"', '\''],
                ..Syntax::NONE
            },
            Self::Json => Syntax {
                quotes: &['"'],
                keywords: &["true", "false", "null"],
                json_keys: true,
                ..Syntax::NONE
            },
            Self::Config => Syntax {
                line: &["#", ";"],
                quotes: &['"', '\''],
                keywords: &["true", "false", "yes", "no", "on", "off", "null"],
                config_keys: true,
                ..Syntax::NONE
            },
            Self::Markup | Self::Diff => Syntax::NONE,
        }
    }
}

/// How a family of languages writes comments, strings and keywords.
#[derive(Clone, Copy)]
struct Syntax {
    line: &'static [&'static str],
    block: Option<(&'static str, &'static str)>,
    quotes: &'static [char],
    /// A string that may go on over several lines, opened and closed by
    /// this (JavaScript's template strings, Python's triple quotes).
    multiline_quote: Option<&'static str>,
    keywords: &'static [&'static str],
    case_insensitive: bool,
    /// `#include`, `#define`… as keywords (C's preprocessor).
    hash_directives: bool,
    /// A string followed by `:` is a key (JSON's).
    json_keys: bool,
    /// `key =`, `key:` and `[section]` at the start of a line are keys.
    config_keys: bool,
}

impl Syntax {
    const NONE: Self = Self {
        line: &[],
        block: None,
        quotes: &[],
        multiline_quote: None,
        keywords: &[],
        case_insensitive: false,
        hash_directives: false,
        json_keys: false,
        config_keys: false,
    };
}

/// What is still open at the end of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Open {
    #[default]
    Nothing,
    BlockComment,
    MultilineString,
    /// Markup: inside `<!-- … -->`, or inside a tag (its attributes).
    MarkupComment,
    MarkupTag,
}

/// The coloured ranges of each of `lines` (as shown), written in
/// `language`. Lines past `MAX_HIGHLIGHTED_LINES` get none.
pub fn highlight<S: AsRef<str>>(language: Language, lines: &[S]) -> Vec<Spans> {
    if language == Language::Diff {
        return diff_lines(&lines[..lines.len().min(MAX_HIGHLIGHTED_LINES)]);
    }
    let syntax = language.syntax();
    let mut open = Open::Nothing;
    let mut out = Vec::with_capacity(lines.len().min(MAX_HIGHLIGHTED_LINES));
    for line in lines.iter().take(MAX_HIGHLIGHTED_LINES) {
        let line = line.as_ref();
        let spans = match language {
            Language::Markup => markup_line(line, &mut open),
            _ => code_line(line, &syntax, &mut open),
        };
        out.push(spans);
    }
    out
}

/// A diff's lines, read as the reader reads a patch in mail
/// (`manage::patch`): a hunk holds the lines its header counts, so a
/// removed line that starts `--` isn't a file's header, and the prose of
/// a `git format-patch` file (its commit message, Git's version at the
/// end) isn't colored. Diffstats' bars are colored as added and removed.
/// A file with none of a unified diff's structure (no hunk or file
/// header) is colored a line at a time by its first character.
fn diff_lines<S: AsRef<str>>(lines: &[S]) -> Vec<Spans> {
    use crate::manage::patch::{Kind, classify, stat_bars};
    let read = classify(lines);
    if !read
        .iter()
        .any(|l| matches!(l.kind, Kind::Hunk | Kind::FileHeader))
    {
        return lines.iter().map(|l| diff_line(l.as_ref())).collect();
    }
    read.iter()
        .zip(lines)
        .map(|(l, text)| {
            let text = text.as_ref();
            let whole = |token| vec![(0..text.len(), token)];
            match l.kind {
                Kind::FileHeader => whole(Token::Keyword),
                Kind::Hunk => whole(Token::Tag),
                Kind::Added => whole(Token::Added),
                Kind::Removed => whole(Token::Removed),
                Kind::Meta | Kind::NoNewline | Kind::StatSummary => whole(Token::Comment),
                Kind::Stat => match stat_bars(&text[l.body..]) {
                    Some((plus, minus)) => [(plus, Token::Added), (minus, Token::Removed)]
                        .into_iter()
                        .filter(|(r, _)| !r.is_empty())
                        .map(|(r, t)| (r.start + l.body..r.end + l.body, t))
                        .collect(),
                    None => Vec::new(),
                },
                Kind::Prose | Kind::Context | Kind::Blank => Vec::new(),
            }
        })
        .collect()
}

/// One line of something diff-like, by its first character alone.
fn diff_line(line: &str) -> Spans {
    let token = if line.starts_with("+++") || line.starts_with("---") || line.starts_with("diff ") {
        Token::Keyword
    } else if line.starts_with("@@") {
        Token::Tag
    } else if line.starts_with('+') {
        Token::Added
    } else if line.starts_with('-') {
        Token::Removed
    } else {
        return Vec::new();
    };
    vec![(0..line.len(), token)]
}

/// The end of the string opened by `quote` at `from` (just past its
/// closing quote), or `None` if it goes on past the line. Backslashes
/// escape.
fn string_end(line: &str, from: usize, quote: char) -> Option<usize> {
    let mut escaped = false;
    for (i, c) in line[from..].char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == quote {
            return Some(from + i + c.len_utf8());
        }
    }
    None
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn code_line(line: &str, s: &Syntax, open: &mut Open) -> Spans {
    let mut spans = Vec::new();
    let mut i = 0;
    // What an earlier line left open.
    match *open {
        Open::BlockComment => {
            let close = s.block.map(|b| b.1).unwrap_or("*/");
            match line.find(close) {
                Some(at) => {
                    i = at + close.len();
                    spans.push((0..i, Token::Comment));
                    *open = Open::Nothing;
                }
                None => return vec![(0..line.len(), Token::Comment)],
            }
        }
        Open::MultilineString => {
            let close = s.multiline_quote.unwrap_or("`");
            match line.find(close) {
                Some(at) => {
                    i = at + close.len();
                    spans.push((0..i, Token::String));
                    *open = Open::Nothing;
                }
                None => return vec![(0..line.len(), Token::String)],
            }
        }
        _ => {}
    }
    if s.config_keys {
        config_key(line, i, &mut spans);
    }
    // Where the line's text starts (C's `#include` must be first).
    let first = line.len() - line.trim_start().len();
    while i < line.len() {
        let rest = &line[i..];
        let c = rest.chars().next().unwrap_or(' ');
        if s.line.iter().any(|p| rest.starts_with(p))
            && s.block.is_none_or(|(b, _)| !rest.starts_with(b))
        {
            spans.push((i..line.len(), Token::Comment));
            break;
        }
        if let Some((start, end)) = s.block
            && rest.starts_with(start)
        {
            match rest[start.len()..].find(end) {
                Some(at) => {
                    let to = i + start.len() + at + end.len();
                    spans.push((i..to, Token::Comment));
                    i = to;
                    continue;
                }
                None => {
                    spans.push((i..line.len(), Token::Comment));
                    *open = Open::BlockComment;
                    break;
                }
            }
        }
        if let Some(q) = s.multiline_quote
            && rest.starts_with(q)
        {
            match rest[q.len()..].find(q) {
                Some(at) => {
                    let to = i + q.len() + at + q.len();
                    spans.push((i..to, Token::String));
                    i = to;
                    continue;
                }
                None => {
                    spans.push((i..line.len(), Token::String));
                    *open = Open::MultilineString;
                    break;
                }
            }
        }
        if s.quotes.contains(&c) {
            let to = string_end(line, i + c.len_utf8(), c).unwrap_or(line.len());
            let key = s.json_keys && line[to..].trim_start().starts_with(':');
            spans.push((i..to, if key { Token::Tag } else { Token::String }));
            i = to;
            continue;
        }
        if s.hash_directives && c == '#' && i == first {
            let to = i
                + 1
                + rest[1..]
                    .find(|c: char| !is_word(c))
                    .unwrap_or(rest.len() - 1);
            spans.push((i..to, Token::Keyword));
            i = to;
            continue;
        }
        if c.is_ascii_digit() && (i == 0 || !is_word(prev_char(line, i))) {
            let to = i + rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_'))
                .unwrap_or(rest.len());
            spans.push((i..to, Token::Number));
            i = to;
            continue;
        }
        if is_word(c) {
            let len = rest.find(|c: char| !is_word(c)).unwrap_or(rest.len());
            let word = &rest[..len];
            let keyword = if s.case_insensitive {
                s.keywords.iter().any(|k| k.eq_ignore_ascii_case(word))
            } else {
                s.keywords.contains(&word)
            };
            if keyword {
                spans.push((i..i + len, Token::Keyword));
            }
            i += len;
            continue;
        }
        i += c.len_utf8();
    }
    spans
}

fn prev_char(line: &str, at: usize) -> char {
    line[..at].chars().next_back().unwrap_or(' ')
}

/// A config file's key at the start of a line (`key =`, `key:`) or its
/// `[section]`.
fn config_key(line: &str, from: usize, spans: &mut Spans) {
    let start = from + line[from..].len() - line[from..].trim_start().len();
    let rest = &line[start..];
    if rest.starts_with('#') || rest.starts_with(';') {
        return;
    }
    if rest.starts_with('[')
        && let Some(end) = rest.find(']')
    {
        spans.push((start..start + end + 1, Token::Tag));
        return;
    }
    // YAML's list items keep their keys after the dash.
    let (start, rest) = match rest.strip_prefix("- ") {
        Some(r) => (start + 2, r),
        None => (start, rest),
    };
    let end = rest
        .find(|c: char| !(is_word(c) || matches!(c, '-' | '.' | '"' | '\'')))
        .unwrap_or(0);
    if end > 0 && matches!(rest[end..].trim_start().chars().next(), Some('=' | ':')) {
        spans.push((start..start + end, Token::Tag));
    }
}

fn markup_line(line: &str, open: &mut Open) -> Spans {
    let mut spans = Vec::new();
    let mut i = 0;
    while i < line.len() {
        match *open {
            Open::MarkupComment => match line[i..].find("-->") {
                Some(at) => {
                    spans.push((i..i + at + 3, Token::Comment));
                    i += at + 3;
                    *open = Open::Nothing;
                }
                None => {
                    spans.push((i..line.len(), Token::Comment));
                    return spans;
                }
            },
            Open::MarkupTag => {
                // Attributes until the tag's end.
                let rest = &line[i..];
                let c = rest.chars().next().unwrap_or(' ');
                if c == '>' || rest.starts_with("/>") || rest.starts_with("?>") {
                    let len = if c == '>' { 1 } else { 2 };
                    spans.push((i..i + len, Token::Tag));
                    i += len;
                    *open = Open::Nothing;
                } else if c == '"' || c == '\'' {
                    let to = string_end(line, i + 1, c).unwrap_or(line.len());
                    spans.push((i..to, Token::String));
                    i = to;
                } else if is_word(c) {
                    let len = rest
                        .find(|c: char| !(is_word(c) || matches!(c, '-' | ':' | '.')))
                        .unwrap_or(rest.len());
                    spans.push((i..i + len, Token::Attribute));
                    i += len;
                } else {
                    i += c.len_utf8();
                }
            }
            _ => match line[i..].find('<') {
                None => return spans,
                Some(at) => {
                    i += at;
                    let rest = &line[i..];
                    if let Some(comment) = rest.strip_prefix("<!--") {
                        *open = Open::MarkupComment;
                        // The comment starts here; the loop finds its end.
                        match comment.find("-->") {
                            Some(e) => {
                                spans.push((i..i + 4 + e + 3, Token::Comment));
                                i += 4 + e + 3;
                                *open = Open::Nothing;
                            }
                            None => {
                                spans.push((i..line.len(), Token::Comment));
                                return spans;
                            }
                        }
                    } else {
                        let name_start = i
                            + 1
                            + rest[1..]
                                .find(|c: char| !matches!(c, '/' | '?' | '!'))
                                .unwrap_or(0);
                        let name_len = line[name_start..]
                            .find(|c: char| !(is_word(c) || matches!(c, '-' | ':' | '.')))
                            .unwrap_or(line.len() - name_start);
                        if name_len == 0 {
                            // A lone `<` in text.
                            i += 1;
                            continue;
                        }
                        spans.push((i..name_start + name_len, Token::Tag));
                        i = name_start + name_len;
                        *open = Open::MarkupTag;
                    }
                }
            },
        }
    }
    spans
}

const RUST: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "yield",
];
const C_LIKE: &[&str] = &[
    "abstract",
    "auto",
    "bool",
    "break",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "defer",
    "delete",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "extern",
    "false",
    "final",
    "float",
    "for",
    "fun",
    "func",
    "go",
    "goto",
    "if",
    "implements",
    "import",
    "inline",
    "int",
    "interface",
    "let",
    "long",
    "namespace",
    "new",
    "nil",
    "null",
    "nullptr",
    "override",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "struct",
    "super",
    "switch",
    "template",
    "this",
    "throw",
    "throws",
    "true",
    "try",
    "typedef",
    "typename",
    "union",
    "unsigned",
    "using",
    "val",
    "var",
    "virtual",
    "void",
    "volatile",
    "while",
];
const SCRIPT: &[&str] = &[
    "as",
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "from",
    "function",
    "if",
    "implements",
    "import",
    "in",
    "instanceof",
    "interface",
    "let",
    "new",
    "null",
    "of",
    "private",
    "protected",
    "public",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "type",
    "typeof",
    "undefined",
    "var",
    "void",
    "while",
    "with",
    "yield",
];
const PYTHON: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];
const RUBY: &[&str] = &[
    "begin", "break", "case", "class", "def", "defined?", "do", "else", "elsif", "end", "ensure",
    "false", "for", "if", "in", "module", "next", "nil", "not", "or", "redo", "require", "rescue",
    "retry", "return", "self", "super", "then", "true", "undef", "unless", "until", "when",
    "while", "yield",
];
const PHP: &[&str] = &[
    "abstract",
    "array",
    "as",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "echo",
    "else",
    "elseif",
    "extends",
    "false",
    "final",
    "finally",
    "fn",
    "for",
    "foreach",
    "function",
    "if",
    "implements",
    "include",
    "interface",
    "isset",
    "match",
    "namespace",
    "new",
    "null",
    "private",
    "protected",
    "public",
    "require",
    "return",
    "static",
    "switch",
    "throw",
    "trait",
    "true",
    "try",
    "use",
    "var",
    "while",
];
const SHELL: &[&str] = &[
    "case", "do", "done", "elif", "else", "esac", "exit", "export", "fi", "for", "function", "if",
    "in", "local", "readonly", "return", "set", "then", "until", "while",
];
const POWERSHELL: &[&str] = &[
    "begin", "break", "catch", "class", "continue", "do", "else", "elseif", "end", "exit",
    "filter", "finally", "for", "foreach", "function", "if", "in", "param", "process", "return",
    "switch", "throw", "trap", "try", "until", "while",
];
const SQL: &[&str] = &[
    "add", "all", "alter", "and", "as", "asc", "between", "by", "case", "create", "delete", "desc",
    "distinct", "drop", "else", "end", "exists", "from", "group", "having", "in", "index", "inner",
    "insert", "into", "is", "join", "left", "like", "limit", "not", "null", "on", "or", "order",
    "outer", "primary", "key", "right", "select", "set", "table", "then", "union", "update",
    "values", "view", "when", "where", "with",
];
const LUA: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in",
    "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(language: Language, lines: &[&str]) -> Vec<Vec<(String, Token)>> {
        highlight(language, lines)
            .into_iter()
            .zip(lines)
            .map(|(spans, line)| {
                spans
                    .into_iter()
                    .map(|(r, t)| (line[r].to_owned(), t))
                    .collect()
            })
            .collect()
    }

    #[test]
    fn languages_by_name_and_type() {
        assert_eq!(Language::of("", "main.rs"), Some(Language::Rust));
        assert_eq!(Language::of("", "App.TSX"), Some(Language::Script));
        assert_eq!(Language::of("", "Makefile"), Some(Language::Shell));
        assert_eq!(
            Language::of("application/json", "data"),
            Some(Language::Json)
        );
        assert_eq!(Language::of("", "fix.patch"), Some(Language::Diff));
        assert_eq!(Language::of("text/plain", "notes.txt"), None);
    }

    #[test]
    fn rust_keywords_strings_comments_and_numbers() {
        let t = tokens(
            Language::Rust,
            &[
                "fn main() { let s = \"a \\\" b\"; // done",
                "let n = 42; /* open",
                "still */ x",
            ],
        );
        assert_eq!(
            t[0],
            [
                ("fn".into(), Token::Keyword),
                ("let".into(), Token::Keyword),
                ("\"a \\\" b\"".into(), Token::String),
                ("// done".into(), Token::Comment),
            ]
        );
        assert_eq!(t[1][1], ("42".into(), Token::Number));
        assert_eq!(t[1][2], ("/* open".into(), Token::Comment));
        // The block comment goes on into the next line.
        assert_eq!(t[2], [("still */".into(), Token::Comment)]);
    }

    #[test]
    fn python_triple_quotes_span_lines() {
        let t = tokens(Language::Python, &["x = \"\"\"doc", "more\"\"\" if y"]);
        assert_eq!(t[0][0], ("\"\"\"doc".into(), Token::String));
        assert_eq!(t[1][0], ("more\"\"\"".into(), Token::String));
        assert_eq!(t[1][1], ("if".into(), Token::Keyword));
    }

    #[test]
    fn sql_keywords_ignore_case() {
        let t = tokens(Language::Sql, &["SELECT name FROM t -- all"]);
        assert_eq!(t[0][0], ("SELECT".into(), Token::Keyword));
        assert_eq!(t[0][1], ("FROM".into(), Token::Keyword));
        assert_eq!(t[0][2], ("-- all".into(), Token::Comment));
    }

    #[test]
    fn markup_tags_attributes_and_comments() {
        let t = tokens(
            Language::Markup,
            &["<a href=\"x\" id='y'>text</a> <!-- c", "d --> <br/> a < b"],
        );
        assert_eq!(
            t[0],
            [
                ("<a".into(), Token::Tag),
                ("href".into(), Token::Attribute),
                ("\"x\"".into(), Token::String),
                ("id".into(), Token::Attribute),
                ("'y'".into(), Token::String),
                (">".into(), Token::Tag),
                ("</a".into(), Token::Tag),
                (">".into(), Token::Tag),
                ("<!-- c".into(), Token::Comment),
            ]
        );
        assert_eq!(t[1][0], ("d -->".into(), Token::Comment));
        assert_eq!(t[1][1], ("<br".into(), Token::Tag));
        assert_eq!(t[1][2], ("/>".into(), Token::Tag));
        assert_eq!(t[1].len(), 3);
    }

    #[test]
    fn json_keys_and_config_keys() {
        let t = tokens(Language::Json, &["{\"k\": \"v\", \"n\": 1.5, \"b\": true}"]);
        assert_eq!(t[0][0], ("\"k\"".into(), Token::Tag));
        assert_eq!(t[0][1], ("\"v\"".into(), Token::String));
        assert_eq!(t[0][3], ("1.5".into(), Token::Number));
        assert_eq!(t[0][5], ("true".into(), Token::Keyword));
        let t = tokens(
            Language::Config,
            &["[server]", "port = 80 # web", "- name: x"],
        );
        assert_eq!(t[0], [("[server]".into(), Token::Tag)]);
        assert_eq!(t[1][0], ("port".into(), Token::Tag));
        assert_eq!(t[1][1], ("80".into(), Token::Number));
        assert_eq!(t[1][2], ("# web".into(), Token::Comment));
        assert_eq!(t[2][0], ("name".into(), Token::Tag));
    }

    #[test]
    fn c_directives_and_long_lines_stay_linear() {
        let t = tokens(Language::CLike, &["  #include <stdio.h>", "x # y"]);
        assert_eq!(t[0][0], ("#include".into(), Token::Keyword));
        assert!(t[1].is_empty());
        // Lines of nothing but `#`: each looked at once, not again for
        // every `#` before it.
        let lines = vec!["#".repeat(4_000); 2_000];
        let started = std::time::Instant::now();
        let spans = highlight(Language::CLike, &lines);
        assert_eq!(spans.len(), 2_000);
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
    }

    #[test]
    fn diffs() {
        let t = tokens(Language::Diff, &["--- a/x", "+added", "-removed", " same"]);
        assert_eq!(t[0][0].1, Token::Keyword);
        assert_eq!(t[1][0].1, Token::Added);
        assert_eq!(t[2][0].1, Token::Removed);
        assert!(t[3].is_empty());
        // A patch is read by its hunks' counts: a removed line starting
        // "--" is removed, Git's "-- " after the last hunk is prose, and a
        // diffstat's bars are colored.
        let t = tokens(
            Language::Diff,
            &[
                "Subject: [PATCH] x",
                " a | 2 +-",
                " 1 file changed, 1 insertion(+), 1 deletion(-)",
                "--- a/a",
                "+++ b/a",
                "@@ -1 +1 @@",
                "--- old",
                "+new",
                "-- ",
                "2.43.0",
            ],
        );
        assert!(t[0].is_empty());
        assert_eq!(
            t[1].iter().map(|s| s.1).collect::<Vec<_>>(),
            [Token::Added, Token::Removed]
        );
        assert_eq!(t[3][0].1, Token::Keyword);
        assert_eq!(t[5][0].1, Token::Tag);
        assert_eq!(t[6][0].1, Token::Removed);
        assert_eq!(t[7][0].1, Token::Added);
        assert!(t[8].is_empty() && t[9].is_empty());
    }

    #[test]
    fn spans_are_on_char_boundaries_of_any_text() {
        let lines = [
            "é\"ü\\",
            "«/*»",
            "<é a=\"ü",
            "'💥",
            "#ö",
            "1é",
            "<!--é",
            "😀 = 'x",
        ];
        for language in [
            Language::Rust,
            Language::CLike,
            Language::Markup,
            Language::Config,
            Language::Python,
            Language::Json,
        ] {
            for (spans, line) in highlight(language, &lines).iter().zip(lines) {
                for (r, _) in spans {
                    assert!(r.start <= r.end && r.end <= line.len());
                    assert!(line.is_char_boundary(r.start) && line.is_char_boundary(r.end));
                }
            }
        }
    }
}
