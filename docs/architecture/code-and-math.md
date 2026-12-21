# Code and math in formatted mail

Code and math in formatted mail: `manage/typeset/` changes a copy of the HTML as `sync/smtp.rs`'s `build_to` writes it, only for a message sent (never a draft's copy in Drafts or hand-written HTML), as `Draft::typeset` says (set by `outgoing::prepare` from `ComposeOptions::typeset`).
`code.rs` colors code blocks with syntect's built-in grammars and themes (language from the fence's word, a `language-…` class, or `detect_in`'s signs), as inline CSS;
the grammars are a `memory::Expiring`, let go two minutes after their last use, and a `Syntax` holds them while it's kept;
`math.rs` draws LaTeX with mathra (STIX Two Math built in, OFL) and rasterizes its SVG with resvg on a thread of its own with a large stack, each picture an inline part of multipart/related (`Typesetter::into_parts`).
`mod.rs` finds math (`find_math`, Pandoc's `$` rules), walks the formatted composer's `richtext::Doc` (`typeset_doc`: neighbouring `<pre>`s joined, runs restyled, equations made picture runs) and Markdown bodies (`mark_markdown_math` before compiling, so `_` isn't emphasis, `finish_markdown_html` after).
Every step is bounded (`code::MAX_LINE`, `MAX_BLOCK`, `Budget`; `math::MAX_TEX`, `MAX_FORMULAS`, picture size, `MESSAGE_TIME`;
`MAX_PICTURE_BYTES`), quoted text is left alone, and what can't be done stays as written.
The composer's Preview (`display/composer/preview.rs`) shows the same: `typeset::preview_html` (equations as `data:` pictures) made on the background executor once per version, and `preview_spans` as the preview text view's shared code-block highlighter.
