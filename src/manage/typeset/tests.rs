use super::*;

fn spans(text: &str) -> Vec<(&str, bool)> {
    find_math(text, &[])
        .into_iter()
        .map(|s| (&text[s.tex], s.display))
        .collect()
}

fn on(math: bool, highlight: bool) -> Typesetter {
    Typesetter::new(
        Options {
            highlight,
            theme: CodeTheme::Github,
            math,
        },
        "example.com",
    )
}

/// `$` counts as Pandoc counts it: prices, shell variables and a dollar
/// escaped stay text.
#[test]
fn math_is_found_as_pandoc_finds_it() {
    assert_eq!(spans("Euler: $e^{i\\pi}+1=0$."), [("e^{i\\pi}+1=0", false)]);
    assert_eq!(spans("$$\\int_0^1 x\\,dx$$"), [("\\int_0^1 x\\,dx", true)]);
    assert_eq!(
        spans("a \\(x^2\\) b \\[y_1\\] c"),
        [("x^2", false), ("y_1", true)]
    );
    // Prices and amounts.
    assert!(spans("It costs $5 or $10.").is_empty());
    assert!(spans("Between $5/$10 a month").is_empty());
    assert!(spans("Paid $ 20 and $30").is_empty());
    assert!(spans("echo $HOME and $PATH").is_empty());
    // A closing `$` follows something other than a space: the first `$`
    // opens, and the last closes (as in Pandoc).
    assert_eq!(spans("$x $ and $y$"), [("x $ and $y", false)]);
    assert!(spans("$x $ and").is_empty());
    // Escaped.
    assert!(spans("\\$x\\$ is \\$5").is_empty());
    // Escaped brackets in prose aren't math.
    assert!(spans("He said \\[sic\\] and \\(well\\)").is_empty());
    assert_eq!(spans("\\(x\\)"), [("x", false)]);
    // Not across a paragraph.
    assert!(spans("$a\n\nb$").is_empty());
    assert_eq!(spans("$a\nb$"), [("a\nb", false)]);
    assert!(spans("$$a\n\nb$$").is_empty());
    // Empty and unclosed.
    assert!(spans("$$ $$").is_empty());
    assert!(spans("only $$ here").is_empty());
    assert!(spans("just one $ sign").is_empty());
    // Several, and multibyte text around.
    assert_eq!(spans("é $α$ ü $$β$$ ñ"), [("α", false), ("β", true)]);
}

#[test]
fn math_skips_what_its_told_to() {
    let text = "code `$x$` and $y$";
    let at = text.find('`').unwrap();
    let end = text[at + 1..].find('`').unwrap() + at + 2;
    let found = find_math(text, std::slice::from_ref(&(at..end)));
    assert_eq!(found.len(), 1);
    assert_eq!(&text[found[0].tex.clone()], "y");
    // An equation that would take in a skipped range isn't one.
    let text = "$a `b` c$";
    let at = text.find('`').unwrap();
    assert!(find_math(text, std::slice::from_ref(&(at..at + 3))).is_empty());
}

/// Many dollar signs, or a long run without a closing one, are read in
/// bounded time.
#[test]
fn math_search_is_bounded() {
    let many = "$1 ".repeat(MAX_DOLLARS + 1);
    assert!(find_math(&many, &[]).is_empty());
    let long = format!("${}", "a".repeat(200_000));
    let started = std::time::Instant::now();
    assert!(find_math(&long, &[]).is_empty());
    let unclosed = "$a ".repeat(2000);
    assert!(find_math(&unclosed, &[]).is_empty());
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
}

#[test]
fn languages_come_from_the_fence_or_the_text() {
    use code::language_name as name;
    assert_eq!(name(Some("rust"), ""), Some("Rust"));
    assert_eq!(name(Some("Rust,ignore"), ""), Some("Rust"));
    assert_eq!(name(Some("{.python}"), ""), Some("Python"));
    assert_eq!(name(Some("ts"), ""), Some("JavaScript"));
    assert_eq!(name(Some("c++"), ""), Some("C++"));
    assert_eq!(name(Some("C#"), ""), Some("C#"));
    assert_eq!(name(Some("sh"), ""), Some("Bourne Again Shell (bash)"));
    assert_eq!(name(Some("yml"), ""), Some("YAML"));
    // Asked for none, or one the grammars don't know: none.
    assert_eq!(name(Some("text"), "fn main() {}"), None);
    assert_eq!(name(Some("klingon"), "fn main() {}"), None);
    assert_eq!(name(Some("<script>"), "fn main() {}"), None);
    // Told from the text.
    assert_eq!(
        name(None, "def greet(name):\n    print(f\"hi {name}\")\n"),
        Some("Python")
    );
    assert_eq!(
        name(
            None,
            "fn main() {\n    let mut v = Vec::new();\n    println!(\"{v:?}\");\n}"
        ),
        Some("Rust")
    );
    assert_eq!(name(None, "{\"a\": [1, 2], \"b\": null}"), Some("JSON"));
    assert_eq!(
        name(
            None,
            "SELECT id, name FROM users WHERE id = 1 ORDER BY name;"
        ),
        Some("SQL")
    );
    assert_eq!(
        name(None, "#!/bin/bash\necho hi\n"),
        Some("Bourne Again Shell (bash)")
    );
    assert_eq!(
        name(
            None,
            "#include <stdio.h>\nint main(void) { printf(\"hi\"); }"
        ),
        Some("C")
    );
    assert_eq!(
        name(
            None,
            "package main\n\nfunc main() {\n\tfmt.Println(\"hi\")\n}"
        ),
        Some("Go")
    );
    assert_eq!(
        name(None, "diff --git a/x b/x\n@@ -1,2 +1,2 @@\n-a\n+b\n"),
        Some("Diff")
    );
    // Prose, a log line or nothing say nothing.
    assert_eq!(name(None, "Hello Ana, see you tomorrow."), None);
    assert_eq!(name(None, "2024-01-01 12:00 started"), None);
    assert_eq!(name(None, ""), None);
}

#[test]
fn code_blocks_are_colored_and_escaped() {
    let mut budget = code::Budget::default();
    let html = code::block_html(
        "fn main() { let s = \"<b>&\"; }\n",
        Some("rust"),
        CodeTheme::Github,
        &mut budget,
    );
    assert!(html.starts_with("<pre style=\""), "{html}");
    assert!(html.contains("class=\"language-rust\""), "{html}");
    assert!(html.contains("<span style=\"color:#"), "{html}");
    assert!(html.contains("&lt;b&gt;&amp;"), "{html}");
    assert!(!html.contains("<b>&"), "{html}");
    assert!(html.contains("background-color:#"), "{html}");
    // The text is the code, whatever the coloring.
    let text = html5ever_text(&html);
    assert_eq!(text, "fn main() { let s = \"<b>&\"; }\n");
    // Without a language: boxed, uncolored.
    let plain = code::block_html("just words\n", None, CodeTheme::Github, &mut budget);
    assert!(!plain.contains("<span"), "{plain}");
    assert!(plain.contains("background-color:"), "{plain}");
    // A dark theme's box.
    let (bg, _) = code::palette(CodeTheme::Mocha);
    assert!(bg.luminance() < 0.5);
}

/// The text of HTML, as a reader's app shows it.
fn html5ever_text(html: &str) -> String {
    use html5ever::tendril::TendrilSink as _;
    use markup5ever_rcdom::{NodeData, RcDom};
    let dom = html5ever::parse_document(RcDom::default(), Default::default()).one(html);
    let mut out = String::new();
    let mut stack = vec![dom.document.clone()];
    while let Some(n) = stack.pop() {
        if let NodeData::Text { contents } = &n.data {
            out.push_str(&contents.borrow());
        }
        for c in n.children.borrow().iter().rev() {
            stack.push(c.clone());
        }
    }
    out
}

/// A huge block, a long line or a spent budget leave code uncolored.
#[test]
fn coloring_is_bounded() {
    let syntax = code::language(Some("rust"), "").unwrap();
    let mut budget = code::Budget::default();
    let huge = "let x = 1;\n".repeat(code::MAX_BLOCK / 10);
    assert!(code::color(&huge, &syntax, CodeTheme::Github, &mut budget).is_none());
    // A line too long: what's before it is colored, not it or after.
    let long = format!(
        "fn a() {{}}\nlet s = \"{}\";\nfn b() {{}}\n",
        "x".repeat(code::MAX_LINE)
    );
    let c = code::color(&long, &syntax, CodeTheme::Github, &mut budget).unwrap();
    let first_line = long.find('\n').unwrap();
    assert!(!c.spans.is_empty());
    assert!(c.spans.iter().all(|(r, _)| r.end <= first_line + 1));
    // The message's budget, spent.
    let block = "let x = 1;\n".repeat(code::MAX_BLOCK / 12);
    let mut budget = code::Budget::default();
    let mut colored = 0;
    for _ in 0..10 {
        if code::color(&block, &syntax, CodeTheme::Github, &mut budget).is_some() {
            colored += 1;
        }
    }
    assert!(colored > 0 && colored < 10, "{colored}");
}

#[test]
fn equations_are_drawn_as_pictures() {
    let drawn = math::draw(&math::Formula {
        tex: "x = \\frac{-b \\pm \\sqrt{b^2-4ac}}{2a}".into(),
        display: false,
    })
    .expect("drawn");
    assert!(drawn.png.starts_with(b"\x89PNG"));
    assert!(drawn.width > 40 && drawn.height > 16, "{drawn:?}");
    assert!(drawn.depth > 0.);
    let image = image::load_from_memory(&drawn.png).unwrap();
    // Drawn at twice its size, on white, with ink.
    assert_eq!(image.width(), drawn.width * 2);
    let rgba = image.to_rgba8();
    assert!(rgba.pixels().all(|p| p[3] == 255));
    assert!(rgba.pixels().any(|p| p[0] < 100));
    // Display style is taller (the fraction's parts at full size).
    let display = math::draw(&math::Formula {
        tex: "\\sum_{n=1}^\\infty \\frac{1}{n^2}".into(),
        display: true,
    })
    .unwrap();
    assert!(display.height > 30);
}

/// What can't be drawn isn't: empty, too long, or nested too deep (which
/// mathra refuses, without the stack overflowing).
#[test]
fn equations_past_the_limits_stay_text() {
    let f = |tex: String| math::Formula { tex, display: true };
    assert!(math::draw(&f("  ".into())).is_none());
    assert!(math::draw(&f("x+".repeat(math::MAX_TEX))).is_none());
    let deep = format!("{}x{}", "{".repeat(1000), "}".repeat(1000));
    let fracs = format!("{}x{}", "\\frac{1}{".repeat(500), "}".repeat(500));
    let drawn = math::draw_all(&[f(deep), f(fracs), f("y".into())]);
    assert_eq!(drawn.len(), 3);
    assert!(drawn[2].is_some());
    // A picture past the size limits: a matrix of a great many columns.
    let wide = format!("\\begin{{matrix}}{}\\end{{matrix}}", "x&".repeat(1500));
    assert!(math::draw(&f(wide)).is_none());
}

#[test]
fn equations_are_drawn_once_each_and_counted() {
    let f = math::Formula {
        tex: "a^2".into(),
        display: false,
    };
    let mut many = vec![f.clone(); 3];
    many.extend((0..math::MAX_FORMULAS).map(|i| math::Formula {
        tex: format!("x_{i}"),
        display: false,
    }));
    let drawn = math::draw_all(&many);
    assert_eq!(drawn.len(), many.len());
    assert_eq!(drawn[0], drawn[1]);
    assert!(drawn[0].is_some());
    assert!(drawn[math::MAX_FORMULAS - 1].is_some());
    assert!(drawn[math::MAX_FORMULAS].is_none());
    // The same equation twice is one picture sent.
    let mut ts = on(true, false);
    let html = typeset_html("<div>$a^2$ and $a^2$ and $b$</div>", &mut ts, &|i| {
        Some(i.clone())
    });
    let parts = ts.into_parts();
    assert_eq!(parts.len(), 2, "{html}");
    assert_eq!(html.matches(&parts[0].content_id).count(), 2, "{html}");
    assert!(parts[0].content_id.ends_with("@example.com"));
    assert_eq!(parts[0].name, "equation-1.png");
}

/// The formatted composer's code: colored where its `<pre>` names a
/// language or its text reads as one, in its theme's box; neighbouring
/// `<pre>`s become one; code colored by hand keeps its colors.
#[test]
fn formatted_code_blocks_are_colored() {
    let mut ts = on(false, true);
    let html = typeset_html(
        "<p>Try:</p><pre class=\"language-python\">def f(x):\n    return x  # done</pre>",
        &mut ts,
        &|i| Some(i.clone()),
    );
    assert!(
        html.contains("<pre class=\"language-python\" style=\"background-color:"),
        "{html}"
    );
    assert!(html.contains("<span style=\"color:#"), "{html}");
    assert!(ts.into_parts().is_empty());
    let doc = rt::html::parse(&html, true);
    assert_eq!(doc.blocks[1].text(), "def f(x):\n    return x  # done");
    // Lines made code one by one: one box.
    let mut ts = on(false, true);
    let html = typeset_html("<pre>SELECT *</pre><pre>FROM users;</pre>", &mut ts, &|i| {
        Some(i.clone())
    });
    assert_eq!(html.matches("<pre").count(), 1, "{html}");
    assert!(html.contains("FROM"), "{html}");
    // Colored by hand: as it was.
    let mut ts = on(false, true);
    let by_hand = "<pre><span style=\"color:#ff0000\">fn main() {}</span></pre>";
    let html = typeset_html(by_hand, &mut ts, &|i| Some(i.clone()));
    assert!(!html.contains("background-color"), "{html}");
    // Off: nothing changes.
    let mut ts = on(false, false);
    let html = typeset_html(
        "<pre class=\"language-rust\">fn x() {}</pre>",
        &mut ts,
        &|i| Some(i.clone()),
    );
    assert_eq!(html, "<pre class=\"language-rust\">fn x() {}</pre>");
}

/// The formatted composer's math: in the text, on lines of its own and in
/// code blocks named `math`; not in code or links, nor prices.
#[test]
fn formatted_math_becomes_pictures() {
    let mut ts = on(true, false);
    let html = typeset_html(
        "<div>Euler: <b>$e^{i\\pi}+1=0$</b>, for $5.</div>\
         <div>$$</div><div>\\int_0^1 x\\,dx</div><div>$$</div>\
         <div>Code <code>$x$</code> and <a href=\"https://example.com/$y$\">$y$</a></div>\
         <pre class=\"language-math\">a^2+b^2=c^2</pre>\
         <div>$$E=mc^2$$</div>",
        &mut ts,
        &|i| Some(i.clone()),
    );
    let parts = ts.into_parts();
    assert_eq!(parts.len(), 4, "{html}");
    for p in &parts {
        assert!(p.png.starts_with(b"\x89PNG"));
        assert!(
            html.contains(&format!("src=\"cid:{}\"", p.content_id)),
            "{html}"
        );
    }
    // Inline: in its bold, the LaTeX its description, the price text.
    assert!(html.contains("<b><img src=\"cid:"), "{html}");
    assert!(html.contains("alt=\"$e^{i\\pi}+1=0$\""), "{html}");
    assert!(html.contains(", for $5."), "{html}");
    assert!(html.contains("vertical-align:-"), "{html}");
    // The three lines of `$$ … $$`, a code block named math and `$$…$$`
    // alone on its line: centered pictures.
    assert_eq!(html.matches("text-align:center").count(), 3, "{html}");
    assert!(!html.contains("\\int_0^1 x\\,dx</div>"), "{html}");
    assert!(!html.contains("<pre"), "{html}");
    // Code and links as they were.
    assert!(html.contains("<code>$x$</code>"), "{html}");
    assert!(html.contains(">$y$</a>"), "{html}");
}

/// An equation across differently styled runs is replaced whole.
#[test]
fn equations_across_runs_are_replaced_whole() {
    let mut ts = on(true, false);
    let html = typeset_html("<div>a $x<i>y</i>z$ b</div>", &mut ts, &|i| Some(i.clone()));
    assert!(html.starts_with("<div>a <img"), "{html}");
    assert!(html.ends_with("\"> b</div>"), "{html}");
    assert!(html.contains("alt=\"$xyz$\""), "{html}");
    assert!(!html.contains("<i>"), "{html}");
}

/// An equation mathra can't read stays as written.
#[test]
fn unreadable_math_stays_text() {
    let mut ts = on(true, false);
    let tex = format!("${}x{}$", "{".repeat(200), "}".repeat(200));
    let html = typeset_html(&format!("<div>{tex}</div>"), &mut ts, &|i| Some(i.clone()));
    assert!(ts.into_parts().is_empty());
    assert!(html.contains("{{{{x}}}}"), "{html}");
}

fn compile(markdown: &str) -> String {
    let options = markdown::Options {
        parse: markdown::ParseOptions::gfm(),
        compile: markdown::CompileOptions {
            allow_dangerous_html: false,
            allow_dangerous_protocol: false,
            gfm_tagfilter: true,
            ..markdown::CompileOptions::gfm()
        },
    };
    markdown::to_html_with_options(markdown, &options).unwrap()
}

/// Markdown: math marked before it's read (its `_` aren't emphasis),
/// drawn after; code blocks colored; nothing in code, links or pictures.
#[test]
fn markdown_math_and_code() {
    let mut ts = on(true, true);
    let md = "Sum $a_1 + b_1$ here.\n\n$$\n\\sum_{i=1}^n i\n$$\n\n\
              ```rust\nfn main() {}\n```\n\n```math\nx^2\n```\n\n\
              `$c$` and [$d$](https://x.test/$e$) and ![$f$](https://x.test/i.png) cost $5.";
    let marked = mark_markdown_math(md, &mut ts);
    assert!(!marked.contains("a_1"), "{marked}");
    assert!(marked.contains("`$c$`") && marked.contains("[$d$]") && marked.contains("![$f$]"));
    let html = finish_markdown_html(&compile(&marked), &mut ts);
    let parts = ts.into_parts();
    assert_eq!(parts.len(), 3, "{html}");
    assert!(!html.contains(TOKEN_OPEN), "{html}");
    assert!(!html.contains("<em>"), "{html}");
    assert!(html.contains("alt=\"$a_1 + b_1$\""), "{html}");
    // The display equation alone in its paragraph, and the math block:
    // centered, in place of the paragraph and the code block.
    assert_eq!(html.matches(CENTERED).count(), 2, "{html}");
    assert!(!html.contains("<p><div"), "{html}");
    assert!(html.contains("class=\"language-rust\""), "{html}");
    assert!(html.contains("<span style=\"color:#"), "{html}");
    assert!(html.contains("<code>$c$</code>"), "{html}");
    assert!(html.contains("alt=\"$f$\""), "{html}");
    assert!(html.contains(">$d$</a>"), "{html}");
    assert!(html.contains("cost $5."), "{html}");
}

/// Off, Markdown's HTML is exactly as compiled; math that can't be drawn
/// is its LaTeX, escaped.
#[test]
fn markdown_off_and_unreadable() {
    let md = "```rust\nfn main() {}\n```\n\n$x$";
    let mut ts = on(false, false);
    let compiled = compile(&mark_markdown_math(md, &mut ts));
    assert_eq!(finish_markdown_html(&compiled, &mut ts), compile(md));
    let mut ts = on(true, false);
    let tex = format!("${}x{}<b>$", "{".repeat(100), "}".repeat(100));
    let html = finish_markdown_html(&compile(&mark_markdown_math(&tex, &mut ts)), &mut ts);
    assert!(ts.into_parts().is_empty());
    assert!(
        html.contains("x}}}") && html.contains("}&lt;b&gt;$"),
        "{html}"
    );
    assert!(!html.contains("<b>"), "{html}");
}

/// A token-like text someone wrote isn't taken for one.
#[test]
fn stray_tokens_are_text() {
    let mut ts = on(true, false);
    let marked = mark_markdown_math("$a$", &mut ts);
    // Another message's token (another nonce), a bad number, a stray mark.
    let html = format!(
        "<p>{TOKEN_OPEN}picacho-math-0123456789ab-0{TOKEN_CLOSE} {}9{TOKEN_CLOSE} {TOKEN_OPEN}x</p>",
        token(&ts.nonce, 0).trim_end_matches(|c: char| c.is_ascii_digit() || c == TOKEN_CLOSE),
    );
    let out = finish_markdown_html(&html, &mut ts);
    assert_eq!(out, html);
    let out = finish_markdown_html(&compile(&marked), &mut ts);
    assert!(out.contains("<img class=\"picacho-math\""), "{out}");
}

#[test]
fn code_languages_in_html() {
    let attrs = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    };
    assert_eq!(
        element_language(&attrs(&[("class", "x language-Rust")])),
        Some("rust".into())
    );
    assert_eq!(
        element_language(&attrs(&[("class", "lang-go")])),
        Some("go".into())
    );
    assert_eq!(
        element_language(&attrs(&[("data-lang", "sql")])),
        Some("sql".into())
    );
    assert_eq!(
        element_language(&attrs(&[("lang", "python")])),
        Some("python".into())
    );
    // A human language.
    assert_eq!(element_language(&attrs(&[("lang", "en")])), None);
}

/// What's quoted goes as it came: no colors, no pictures.
#[test]
fn quotes_are_left_as_they_came() {
    let mut ts = on(true, true);
    let quoted =
        "<blockquote><pre class=\"language-rust\">fn x() {}</pre><div>Sum $x^2$</div></blockquote>";
    let html = typeset_html(&format!("<div>Mine: $y$</div>{quoted}"), &mut ts, &|i| {
        Some(i.clone())
    });
    assert_eq!(ts.into_parts().len(), 1, "{html}");
    assert!(html.ends_with(quoted), "{html}");
    let mut ts = on(true, true);
    let md = "Mine $y$\n\n> Theirs $x^2$\n>\n> ```rust\n> fn x() {}\n> ```\n\n```rust\nfn mine() {}\n```";
    let html = finish_markdown_html(&compile(&mark_markdown_math(md, &mut ts)), &mut ts);
    assert_eq!(ts.into_parts().len(), 1, "{html}");
    assert!(html.contains("Theirs $x^2$"), "{html}");
    assert!(
        html.contains("<pre><code class=\"language-rust\">fn x() {}"),
        "{html}"
    );
    assert_eq!(html.matches("<pre style=").count(), 1, "{html}");
}

/// The Preview shows equations from memory and colors code itself.
#[test]
fn preview_shows_equations_and_code() {
    let html = "<div>So $x^2$.</div><pre class=\"language-rust\">fn main() {}</pre>";
    let options = Options {
        highlight: true,
        theme: CodeTheme::Github,
        math: true,
    };
    let shown = preview_html(html, options);
    assert!(
        shown.contains("src=\"data:image/png;base64,iVBOR"),
        "{shown}"
    );
    assert!(
        shown.contains("<pre class=\"language-rust\">fn main() {}</pre>"),
        "{shown}"
    );
    assert_eq!(
        preview_html(
            html,
            Options {
                math: false,
                ..options
            }
        ),
        html
    );
    let spans = preview_spans(Some("rust"), "fn main() {}", CodeTheme::Github);
    assert!(spans.iter().any(|(_, s)| s.color.is_some()));
    assert!(preview_spans(None, "hello there", CodeTheme::Github).is_empty());
    assert_eq!(preview_theme(CodeTheme::Github, true), CodeTheme::OceanDark);
    assert_eq!(preview_theme(CodeTheme::Mocha, true), CodeTheme::Mocha);
    assert_eq!(preview_theme(CodeTheme::Mocha, false), CodeTheme::Github);
    assert_eq!(
        preview_theme(CodeTheme::SolarizedLight, false),
        CodeTheme::SolarizedLight
    );
}
