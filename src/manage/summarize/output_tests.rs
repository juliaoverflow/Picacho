use super::*;

#[test]
fn links_and_addresses_are_taken_out() {
    let raw = "- The sender asks you to open https://it-helpdesk-portal.example/verify \
               and enter your password.\n\
               - Write to it-support@helpdesk.example or visit www.example.org today.\n\
               - See portal.example/login, mailto:ana@example.org and example.com.";
    let text = display_text(raw);
    assert_eq!(
        text,
        "- The sender asks you to open and enter your password.\n\
         - Write to or visit today.\n\
         - See and"
    );
}

#[test]
fn ordinary_words_with_dots_are_kept() {
    for kept in [
        "e.g.",
        "U.S.",
        "a.m.",
        "3.5",
        "v1.2",
        "Node.js",
        "report.pdf",
        "and/or",
        "10:30",
        "1/2",
        "Mr.Smith",
        "Dr.",
    ] {
        assert!(!link(kept), "{kept}");
        assert_eq!(display_text(kept), kept, "{kept}");
    }
    for gone in [
        "https://x.y",
        "HTTP://EXAMPLE.COM",
        "(www.example.org)",
        "ana@example.org,",
        "tel:+15551234",
        "javascript:alert(1)",
        "example.com.",
        "sub.domain.example",
        "xn--bcher-kva.example/path",
        "\"bit.ly/abc\"",
    ] {
        assert!(link(gone), "{gone}");
    }
}

#[test]
fn markup_and_markdown_become_plain_text() {
    let raw = "<p><b>Summary</b></p>\n## Heading\n**Bold** and __strong__ and `code`\n\
               ---\n* first\n• second\n- - third\n> quoted\n[the invoice](https://x.example/i) \
               ![logo](https://x.example/l.png)\n<script>alert(1)</script>";
    let text = display_text(raw);
    assert_eq!(
        text,
        "Summary\n\nHeading\nBold and strong and code\n\n- first\n- second\n- third\nquoted\n\
         the invoice logo\nalert(1)"
    );
    // Angle brackets that start no tag stay.
    assert_eq!(display_text("a < b and c > d"), "a < b and c > d");
    assert_eq!(display_text("snake_case and 2*3"), "snake_case and 2*3");
}

#[test]
fn the_fence_echoed_back_goes() {
    assert_eq!(
        display_text("<mail>\n- Ana moved the meeting to Friday.\n</mail>"),
        "- Ana moved the meeting to Friday."
    );
}

#[test]
fn thinking_goes() {
    assert_eq!(
        display_text("<think>\nThe user wants...\n</think>\n\n- Paid."),
        "- Paid."
    );
    assert_eq!(
        display_text("<THINK>x</THINK>One<think>y</think> two"),
        "One two"
    );
    // Unclosed: all of it was thinking.
    assert_eq!(display_text("Done.<think>and then"), "Done.");
    // A stray closing tag: what came before it was thinking.
    assert_eq!(
        display_text("hmm, the user\n</think>\nInvoice paid."),
        "Invoice paid."
    );
}

#[test]
fn hidden_characters_and_empty_bullets_go() {
    let raw = "- Pay\u{200b} now\u{202e}\n-\n- \u{2066}\n\n\n\n- Later";
    assert_eq!(display_text(raw), "- Pay now\n\n- Later");
    assert_eq!(display_text(""), "");
    assert_eq!(display_text("<b></b>"), "");
}

#[test]
fn a_summary_is_bounded() {
    let long = "word ".repeat(100_000);
    let text = display_text(&long);
    assert!(text.len() <= SUMMARY_BYTES);
    assert!(super::super::text::estimate_tokens(&text) <= SUMMARY_TOKENS);
    // Many brackets with no link don't take long.
    let brackets = "[".repeat(60_000);
    let started = std::time::Instant::now();
    display_text(&brackets);
    display_text(&"<think>".repeat(8_000));
    display_text(&"<a".repeat(30_000));
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
}
