//! Styles as a mail client applies them: what they hide is never read.
use super::*;
use crate::manage::model::Mail;
use crate::manage::summarize::text::{Shape, sanitize_html, untrusted_body};

/// The text a reader sees of `html`.
fn seen(html: &str) -> String {
    let m = Mail {
        html: html.into(),
        ..Mail::default()
    };
    untrusted_body(&m, Shape::Text, true).text
}

/// Asserts `html`, with a style sheet `css`, shows `shown` and not
/// `hidden`.
#[track_caller]
fn check(css: &str, body: &str, shown: &[&str], hidden: &[&str]) {
    let text = seen(&format!(
        "<html><head><style>{css}</style></head><body>{body}</body></html>"
    ));
    for s in shown {
        assert!(text.contains(s), "{s} should show in {text:?}\ncss: {css}");
    }
    for h in hidden {
        assert!(
            !text.contains(h),
            "{h} should be hidden in {text:?}\ncss: {css}"
        );
    }
}

#[test]
fn the_cascade_decides_by_layer_specificity_order_and_importance() {
    // Specificity over order.
    check(
        "div.a { display: block } .a { display: none }",
        "<div class=a>SPEC</div>",
        &["SPEC"],
        &[],
    );
    // Order among equals.
    check(
        ".a { display: block } .a { display: none }",
        "<div class=a>LATER</div><p>keep</p>",
        &["keep"],
        &["LATER"],
    );
    // Inline over rules; !important over inline.
    check(
        ".a { display: none }",
        "<div class=a style='display:block'>INLINE</div>",
        &["INLINE"],
        &[],
    );
    check(
        ".a { display: none !important }",
        "<div class=a style='display:block'>IMPORTANT</div><p>keep</p>",
        &["keep"],
        &["IMPORTANT"],
    );
    // Unlayered over layered; for !important, layered over unlayered.
    check(
        "@layer base { .x { display: none } } .x { display: block }",
        "<p class=x>LAYER</p>",
        &["LAYER"],
        &[],
    );
    check(
        "@layer base { .x { display: none !important } } .x { display: block !important }",
        "<p class=x>STRONG</p><p>keep</p>",
        &["keep"],
        &["STRONG"],
    );
    check(
        "@layer a, b; @layer b { .x { display: block } } @layer a { .x { display: none } }",
        "<p class=x>ORDERED</p>",
        &["ORDERED"],
        &[],
    );
    // A later opacity undoes an earlier one.
    check(
        ".x { opacity: 0 } .x { opacity: 1 }",
        "<p class=x>OPAQUE</p>",
        &["OPAQUE"],
        &[],
    );
    // `hidden` is the browser's display: none, which a style may undo.
    check(
        "[hidden] { display: block }",
        "<p hidden>UNHIDDEN</p><p hidden class=n>STILL</p>",
        &["UNHIDDEN", "STILL"],
        &[],
    );
    assert!(!seen("<p hidden>GONE</p><p>keep</p>").contains("GONE"));
}

#[test]
fn selectors_match_as_browsers_match_them() {
    check(
        ".footer .x { display: none }",
        "<div class=footer><span class=x>IN</span></div><span class=x>OUT</span>",
        &["OUT"],
        &["IN"],
    );
    check(
        "ul > li { display: none }",
        "<ul><li>CHILD</li></ul><ol><li>OTHER</li></ol>",
        &["OTHER"],
        &["CHILD"],
    );
    check(
        "h1 + p { display: none }",
        "<h1>T</h1><p>NEXT</p><p>LATER</p>",
        &["LATER"],
        &["NEXT"],
    );
    check(
        "h1 ~ p { display: none }",
        "<p>BEFORE</p><h1>T</h1><div>d</div><p>AFTER</p>",
        &["BEFORE"],
        &["AFTER"],
    );
    check(
        "[data-h] { display: none } [class^=hid] { display: none } a[href$='.zip'] { display: none }",
        "<p data-h>ATTR</p><p class='hidden-x'>PREFIX</p><a href='https://x/f.zip'>ZIP</a><p class=shown>SHOWN</p>",
        &["SHOWN"],
        &["ATTR", "PREFIX", "ZIP"],
    );
    check(
        "li:nth-child(2) { display: none } p:first-of-type { display: none }",
        "<ul><li>ONE</li><li>TWO</li><li>THREE</li></ul><div><p>FIRSTP</p><p>SECONDP</p></div>",
        &["ONE", "THREE", "SECONDP"],
        &["TWO", "FIRSTP"],
    );
    check(
        "li:nth-child(odd of .k) { display: none }",
        "<ul><li class=k>K1</li><li>X</li><li class=k>K2</li><li class=k>K3</li></ul>",
        &["X", "K2"],
        &["K1", "K3"],
    );
    check(
        "p:not(.keep) { display: none } :is(.a, .b) span { display: none }",
        "<p class=keep>KEEP</p><p>DROP</p><div class=b><span>ISB</span></div>",
        &["KEEP"],
        &["DROP", "ISB"],
    );
    check(
        "div:has(> .marker) { display: none } section:has(+ .after) { display: none }",
        "<div><i class=marker></i>HAS</div><div>HASNT</div><section>SEC</section><p class=after>after</p>",
        &["HASNT", "after"],
        &["HAS ", "SEC"],
    );
    // Escapes, the universal selector, and namespaces.
    check(
        r".\68 ide { display: none } .box * { display: none } *|p.ns { display: none }",
        "<p class=hide>ESCAPED</p><div class=box><b>STAR</b></div><p class=ns>NS</p><p>keep</p>",
        &["keep"],
        &["ESCAPED", "STAR", "NS"],
    );
    // States a message at rest isn't in.
    check(
        "p:hover { display: none } b:not(:focus) { display: none }",
        "<p>HOVER</p><b>NOTFOCUS</b>",
        &["HOVER"],
        &["NOTFOCUS"],
    );
    // What a browser refuses is ignored; pseudo-elements style no element.
    check(
        "p:frobnicate { display: none } p::after { display: none } p:before { display: none }",
        "<p>REFUSED</p>",
        &["REFUSED"],
        &[],
    );
    check(
        ":lang(fr) { display: none } [dir=rtl] b:dir(rtl) { display: none }",
        "<div lang=fr-CA><p>FRENCH</p></div><p lang=en>ENGLISH</p><div dir=rtl><b>RTL</b></div>",
        &["ENGLISH"],
        &["FRENCH", "RTL"],
    );
    check(
        "p:empty + p { display: none } :root p.r { display: none }",
        "<p></p><p>AFTEREMPTY</p><p class=r>ROOTED</p><p>keep</p>",
        &["keep"],
        &["AFTEREMPTY", "ROOTED"],
    );
}

#[test]
fn media_queries_are_read_for_a_phone_and_a_computer() {
    check(
        "@media screen { .a { display: none } } @media all and (min-width: 0) { .b { display: none } }",
        "<p class=a>SCREEN</p><p class=b>ALL</p><p>keep</p>",
        &["keep"],
        &["SCREEN", "ALL"],
    );
    check(
        "@media print { .a { display: none } } @media (prefers-color-scheme: dark) { .b { display: none } }",
        "<p class=a>PRINT</p><p class=b>DARK</p>",
        &["PRINT", "DARK"],
        &[],
    );
    // Hidden on one screen and shown on the other: seen.
    check(
        "@media (max-width: 600px) { .m { display: none } } .d { display: none } @media (max-width: 600px) { .d { display: block } }",
        "<p class=m>DESKTOPONLY</p><p class=d>PHONEONLY</p>",
        &["DESKTOPONLY", "PHONEONLY"],
        &[],
    );
    // Shown only on a screen no one has: hidden.
    check(
        ".x { display: none } @media (min-width: 100000px) { .x { display: block } } @media (400px <= width <= 300px) { .x { display: block } }",
        "<p class=x>NEVER</p><p>keep</p>",
        &["keep"],
        &["NEVER"],
    );
    check(
        "@media not print { .a { display: none } } @media (width >= 300px) and (hover: hover), (hover: none) { .b { display: none } }",
        "<p class=a>NOTPRINT</p><p class=b>BOTH</p><p>keep</p>",
        &["keep"],
        &["NOTPRINT", "BOTH"],
    );
    check(
        "@supports (display: grid) { .a { display: none } } @supports not (display: grid) { .b { display: none } }",
        "<p class=a>YESGRID</p><p class=b>NOGRID</p>",
        &["NOGRID"],
        &["YESGRID"],
    );
    let text = seen(
        "<style media=print>.p{display:none}</style><style media='screen'>.s{display:none}</style><p class=p>PRINTSHEET</p><p class=s>SCREENSHEET</p>",
    );
    assert!(
        text.contains("PRINTSHEET") && !text.contains("SCREENSHEET"),
        "{text}"
    );
    assert_eq!(media_mask(""), EVERYWHERE);
    assert_eq!(media_mask("(max-width: 600px)"), 0b01);
    assert_eq!(media_mask("(min-width: 1000px)"), 0b10);
    assert_eq!(media_mask("(orientation: landscape)"), 0b10);
    assert_eq!(media_mask("(-webkit-min-device-pixel-ratio: 2.5)"), 0b01);
    assert_eq!(media_mask("(frobnicate: 1)"), 0);
    assert_eq!(media_mask("not (frobnicate: 1)"), 0);
    assert_eq!(media_mask("speech, (pointer: coarse)"), 0b01);
}

#[test]
fn nested_rules_and_scopes_apply_where_they_say() {
    check(
        ".card { .x { display: none } &.y { display: none } > .z { display: none } @media screen { .w { display: none } } }",
        "<div class=card><p class=x>NX</p><p class=z>NZ</p><p class=w>NW</p></div><div class='card y'>NY</div><p class=x>OUTSIDE</p>",
        &["OUTSIDE"],
        &["NX", "NY", "NZ", "NW"],
    );
    check(
        "@scope (.mail) { p { display: none } }",
        "<div class=mail><p>INSIDE</p></div><p>OUTSIDE</p>",
        &["OUTSIDE"],
        &["INSIDE"],
    );
}

#[test]
fn custom_properties_are_inherited_and_substituted() {
    check(
        ":root { --ink: #fff } p.v { color: var(--ink) } p.f { color: var(--missing, #fefefe) }",
        "<p class=v>VAR</p><p class=f>FALLBACK</p><p>keep</p>",
        &["keep"],
        &["VAR", "FALLBACK"],
    );
    check(
        ".box { --gone: none } .box p { display: var(--gone) } p.u { display: var(--undefined) }",
        "<div class=box><p>INHERITED</p></div><p class=u>UNSET</p>",
        &["UNSET"],
        &["INHERITED"],
    );
    check(
        "@property --c { syntax: '<color>'; inherits: true; initial-value: white } p { color: var(--c) }",
        "<p>INITIAL</p><div>keep</div>",
        &["keep"],
        &["INITIAL"],
    );
    let vars = vec![
        ("--a".into(), "var(--b)".into()),
        ("--b".into(), "var(--a)".into()),
    ];
    assert_eq!(substitute("var(--a)", &vars, 0), None);
    assert_eq!(
        substitute("var(--z, 1px)", &vars, 0).as_deref(),
        Some("1px")
    );
}

#[test]
fn data_style_sheets_are_read_and_remote_ones_counted() {
    check(
        "@import url(\"data:text/css,.x%7Bdisplay:none%7D\");",
        "<p class=x>IMPORTED</p><p>keep</p>",
        &["keep"],
        &["IMPORTED"],
    );
    let html = "<link rel=stylesheet href='data:text/css;base64,LnkgeyBkaXNwbGF5OiBub25lIH0='>\
        <link rel='alternate stylesheet' href='https://evil.example/a.css'>\
        <style>@import url(https://evil.example/b.css); @import 'https://evil.example/c.css' screen;</style>\
        <p class=y>LINKED</p><p>keep</p>";
    let sanitized = sanitize_html(html, true);
    assert!(!sanitized.html.contains("LINKED"), "{}", sanitized.html);
    assert_eq!(sanitized.remote_styles, 3);
    let m = Mail {
        html: html.into(),
        ..Mail::default()
    };
    assert_eq!(untrusted_body(&m, Shape::Text, true).remote_styles, 3);
    assert_eq!(data_sheet("https://x/s.css", 100), None);
    assert_eq!(
        data_sheet("data:text/css,a%20b", 100).as_deref(),
        Some("a b")
    );
    assert_eq!(data_sheet("data:image/png;base64,AAAA", 100), None);
}

#[test]
fn animations_that_end_hidden_hide() {
    check(
        "@keyframes fade { to { opacity: 0 } } .x { animation: fade 1s forwards } .y { animation: fade 1s }",
        "<p class=x>FADED</p><p class=y>RUNNING</p>",
        &["RUNNING"],
        &["FADED"],
    );
    check(
        "@keyframes appear { from { visibility: hidden } to { visibility: visible } } .x { animation: appear 1s 99999s backwards } .y { animation: appear 1s 1s backwards }",
        "<p class=x>DELAYED</p><p class=y>SOON</p>",
        &["SOON"],
        &["DELAYED"],
    );
    // Important declarations beat animations.
    check(
        "@keyframes fade { to { opacity: 0 } } .x { animation: fade 1s forwards; opacity: 1 !important }",
        "<p class=x>KEPT</p>",
        &["KEPT"],
        &[],
    );
}

#[test]
fn colours_are_judged_by_contrast_alpha_and_opacity() {
    check(
        "",
        "<p style='color:hsl(0,0%,100%)'>HSL</p><p style='color:snow'>SNOW</p>\
         <p style='color:rgba(0,0,0,.01)'>ALPHA</p><p style='color:yellow'>YELLOW</p>\
         <div style='opacity:.1'><p style='opacity:.1'>MULTIPLIED</p></div>\
         <p style='-webkit-text-fill-color:transparent'>FILL</p>\
         <p style='color:#777'>GREY</p><div style='opacity:.5'>HALF</div>",
        &["GREY", "HALF"],
        &["HSL", "SNOW", "ALPHA", "YELLOW", "MULTIPLIED", "FILL"],
    );
    // Gradient text, links in a white paragraph, light text on dark.
    check(
        "",
        "<p style='background:linear-gradient(red,blue);-webkit-background-clip:text;-webkit-text-fill-color:transparent'>GRADIENT</p>\
         <p style='color:#fff'><a href='https://x.example'>LINK</a></p>\
         <table bgcolor='000'><tr><td style='color:white'>WHITEONBLACK</td></tr></table>\
         <div style='background:rgba(0,0,0,.5)'><p style='color:rgba(0,0,0,.5)'>TRANSLUCENT</p></div>",
        &["GRADIENT", "LINK", "WHITEONBLACK", "TRANSLUCENT"],
        &[],
    );
    let text = seen("<body text='#ffffff'><p>BODYTEXT</p></body>");
    assert!(!text.contains("BODYTEXT"), "{text}");
    let text = seen("<body text='#ffffff' bgcolor='#000000'><p>NIGHT</p></body>");
    assert!(text.contains("NIGHT"), "{text}");
    assert_eq!(paint("#FFF"), Some(Paint::Rgba([255, 255, 255, 255])));
    assert_eq!(paint("#0000"), Some(Paint::Rgba([0, 0, 0, 0])));
    assert_eq!(
        paint("rgb(100% 0% 0% / 50%)"),
        Some(Paint::Rgba([255, 0, 0, 128]))
    );
    assert_eq!(
        paint("hsl(120deg 100% 50%)"),
        Some(Paint::Rgba([0, 255, 0, 255]))
    );
    assert_eq!(
        paint("hsla(0.5turn, 100%, 50%, 0)"),
        Some(Paint::Rgba([0, 255, 255, 0]))
    );
    assert_eq!(
        paint("RebeccaPurple"),
        Some(Paint::Rgba([0x66, 0x33, 0x99, 255]))
    );
    assert_eq!(paint("color-mix(in srgb, red, blue)"), Some(Paint::Unknown));
    assert_eq!(paint("currentColor"), None);
    assert!((contrast([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 0.01);
    assert!(contrast([255, 255, 0], [255, 255, 255]) < MIN_CONTRAST);
}

#[test]
fn sizes_positions_and_boxes_are_measured() {
    check(
        "",
        "<div style='font-size:10%'><span style='font-size:.5em'>RELATIVE</span></div>\
         <p style='font: 0/0 a'>SHORTHAND</p>\
         <p style='position:absolute;left:calc(-100vw - 50px)'>CALC</p>\
         <p style='margin-left:-500px'>MARGIN</p>\
         <p style='width:1px;height:1px;overflow:hidden'>ONEPIXEL</p>\
         <p style='position:relative;top:-2000px'>RELATIVETOP</p>\
         <p style='transform:translateX(-9999px)'>TRANSLATED</p>\
         <p style='transform:matrix(0,0,0,0,0,0)'>MATRIX</p>\
         <p style='clip-path:polygon(0 0,0 0,0 0)'>POLYGON</p>\
         <p style='position:absolute;clip:rect(1px,1px,1px,1px)'>CLIPPED</p>\
         <div style='content-visibility:hidden'><p>CONTENT</p></div>\
         <div style='filter:opacity(0%)'>FILTERED</div>\
         <p style='inset:-9999px auto auto -9999px;position:fixed'>INSET</p>",
        &[],
        &[
            "RELATIVE",
            "SHORTHAND",
            "CALC",
            "MARGIN",
            "ONEPIXEL",
            "RELATIVETOP",
            "TRANSLATED",
            "MATRIX",
            "POLYGON",
            "CLIPPED",
            "CONTENT",
            "FILTERED",
            "INSET",
        ],
    );
    check(
        "",
        "<p>a <span style='width:0;overflow:hidden'>INLINEBOX</span> b</p>\
         <p style='font: bold 700 14px/1.4 arial'>WEIGHT</p>\
         <p style='left:-9999px'>STATIC</p>\
         <p style='position:relative;top:5000px'>BELOW</p>\
         <p style='height:0'>OVERFLOWS</p>\
         <p style='margin-left:-20px'>NUDGED</p>\
         <p style='height:12'>UNITLESS</p>",
        &[
            "INLINEBOX",
            "WEIGHT",
            "STATIC",
            "BELOW",
            "OVERFLOWS",
            "NUDGED",
            "UNITLESS",
        ],
        &[],
    );
    let m = Measure::on(1, 20.0, Some(200.0));
    assert_eq!(length("2em", &m), Some(40.0));
    assert_eq!(length("50%", &m), Some(100.0));
    assert_eq!(length("calc(10px + 2 * 5px)", &m), Some(20.0));
    assert_eq!(length("clamp(1px, 50vw, 100px)", &m), Some(100.0));
    assert_eq!(length("max(-1px, -2px)", &m), Some(-1.0));
    assert_eq!(length("-1e3px", &m), Some(-1000.0));
    assert_eq!(length("auto", &m), None);
    assert_eq!(length("12", &m), None);
    assert_eq!(length("0", &m), Some(0.0));
    assert_eq!(an_plus_b("-n+3"), Some((-1, 3)));
    assert_eq!(an_plus_b("2n + 1"), Some((2, 1)));
    assert_eq!(an_plus_b("even"), Some((2, 0)));
}

#[test]
fn matching_stays_within_its_budget() {
    // A rule every element must look all the way up for, on deep trees
    // side by side (the parser caps their depth): past the budget, what
    // can't be told any more hides.
    let depth = 500;
    let mut html = String::from("<style>.nowhere div { display: none }</style>");
    for i in 0..60 {
        html.push_str(&"<div>".repeat(depth));
        html.push_str(&format!("deep{i}."));
        html.push_str(&"</div>".repeat(depth));
    }
    html.push_str("<p>shallow</p>");
    let start = std::time::Instant::now();
    let text = seen(&html);
    assert!(start.elapsed() < std::time::Duration::from_secs(60));
    assert!(text.contains("deep0."), "{text}");
    assert!(!text.contains("deep59."), "{text}");
    assert!(text.contains("shallow"), "{text}");
    // Selectors nest only so deep, and long lists stay bounded.
    let nested = format!("{}a{}", ":not(".repeat(100), ")".repeat(100));
    assert!(parse_selector_list(&nested, None).is_none());
    // `:is()` forgives what it can't read: too deep, it matches nothing.
    let forgiven = format!("{}a{}", ":is(".repeat(100), ")".repeat(100));
    let style = format!("<style>p{forgiven} {{ display: none }}</style><p>FORGIVEN</p>");
    assert!(seen(&style).contains("FORGIVEN"));
    assert!(parse_selector_list("a, b > c, d ~ e + f", None).is_some_and(|l| l.len() == 3));
    assert!(parse_selector_list("> a", None).is_none());
    assert!(parse_selector_list("a ||| b", None).is_none());
}
