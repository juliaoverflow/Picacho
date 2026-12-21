# Writing help in the composer

Writing help in the composer: `manage/compose_assist` (tests in `compose_assist_tests.rs`, `prompt_tests.rs`, `output_tests.rs`, `diff_tests.rs`) holds the preferences (`compose_assist`, under Local AI's switch;
`compose_assist_replies`, replies suggested as a reply opens), the `Task`s (`Replies`, `Expand`, `Tone(Professional | Friendly | Concise)`, `Proofread`) and who does them (`services(store)`: the system's model, then Qwen3, or Qwen3 first with `summarize::local_first`;
`handles`, `ready`, `plan`, `settings_plan`, reusing `summarize::Service` and `Plan`;
Gemini Nano by `nano_way(task, language, Size)`: its tuned feature in its languages and within its limits, else its Prompt API in the languages Qwen3 is offered for, within `NANO_PROMPT_TOKENS` and `system::NANO_PROMPT_ANSWER`;
`Size::of` a request gives its longest `nano_pieces` piece, what it reads whole and its answer).
`write(store, request, cancel)` runs a `Request` (the draft or selection, the message a reply answers, untrusted, and the attempt, Try Again's seed): `prepared` refuses an empty draft or one over `MAX_DRAFT_TOKENS` (1,024, never cut) and cuts the message to `MAX_MESSAGE_TOKENS` (replies) or `CONTEXT_MESSAGE_TOKENS` (Expand);
`answer_tokens` bounds the answer within `MAX_ANSWER_TOKENS` (const asserts keep every request in `summarize::CONTEXT_TOKENS`);
the language is the draft's (for replies the message's) by `translate::detect`, else the reader's.
Each service is tried in turn (`write_with`), `NeedsDownload` where Qwen3 would but isn't downloaded.
`prompt.rs` writes the English instructions per task and fences the draft (`<draft>`) and the message (`<message>`) apart, their own tags taken out (`unfence`), with a reminder after them;
`parts` gives the turn as trusted and untrusted pieces; `examples` gives worked turns per task (English;
for replies only with an English message), which Qwen3 sees before the person's turn.
The composer labels the answered message `From: <sender>`. Apple gets them through `summarize::system::write` (`{"op": "write"}`, `summarize.swift`'s `longestWriting`, 1,536 tokens);
Gemini Nano through ML Kit's GenAI rewriting (ELABORATE, PROFESSIONAL, FRIENDLY, SHORTEN) and proofreading in `Summarize.java`'s `play` build (`system::nano_write`, `{"op": "rewrite" | "proofread"}`, and `{"op": "status", "feature"}`, kept apart from the summarizer's status;
`system::NANO_WRITING_LANGUAGES`; at most `NANO_WRITING_TOKENS` a request, so proofreading and tones cut a longer draft with `nano_pieces`, at blank lines, then line breaks, then sentences, packing as many as fit, and join the answers with the white space between them as it was) and, for replies, its Prompt API (`genai-prompt`, `Writing::Prompt`, `system::nano_prompt`, `{"op": "prompt"}`: the instructions as a `SystemInstruction` where the phone's model takes one, else before the text;
no tools; an answer stopped at `MAX_TOKENS` is `too-long`, never passed on; `NANO_PROMPT_TOKENS` in, `NANO_PROMPT_ANSWER` out;
`written_in` fails an answer in another language so Qwen3 writes it). `genai-prompt` brings `genai-common` 1.0.0-beta5 to the beta1 features (a binary-compatible superset) and kotlinx-coroutines, so the Play build's Kotlin BOM is 2.4.0;
Qwen3 through `local_ai::summarize::generate_turns` (`Runner::prompt_turns`: the examples as user/assistant turns, then `Part::Trusted`/`Part::Untrusted`, untrusted special tokens read as text, refused rather than cut where it doesn't fit;
sampled from the attempt's seed at the task's `temperature` by `Runner::answer_seeded`;
`generate_turn`/`prompt_parts` are the same without examples). `output.rs` makes answers usable: `rewritten` drops thinking, echoed fences, preambles ("Here is the revised email:"), code fences, wrapping quotes, trailing notes and Markdown the draft doesn't have, and every link, address or domain the draft doesn't have, then `text::clean` and bounds (`OUTPUT_BYTES`);
`replies` makes each line display text (`summarize::output::display_text`), at most `MAX_REPLIES` of `REPLY_CHARS`, leaving out a reply with a link or address, or `echoes` of the message (`ECHO_SHARE` of its words in `ECHO_WORDS`-word runs found there);
`same` tells a proofreading that changed nothing (`Answer::Unchanged`); `keeps_links` checks a rewriting kept the draft's.
`answer(request, raw, language)` gives `Unusable::Empty`, `Strayed` (lost links, or a proofreading of `PROOFREAD_CHECKED_WORDS` or more keeping under `PROOFREAD_KEEPS` of the draft's words, by `diff::fine`) or `Language` (`written_in`), and `write_with` tries the next service.
`diff.rs` compares the draft and a proofreading word by word (common ends set aside, LCS bounded by `MAX_CELLS`, past it one change): `diff` joins nearby changes to be read, `fine` keeps each word's to edit in place.
Nothing is cached or written to disk. Qwen3 is `local_ai::SUMMARIES`, shared: `compose_assist::turn_off` deletes it only where summaries are off, and `summarize::turn_off` keeps it while `uses_model`.
The window's side: `display/compose_assist.rs` (`WritingHelp`, `WritingAction`, Settings → Local AI → Writing help in `writing_group`, `sync_composers_assist` pushing the switches into every composer;
tests in `compose_assist_tests.rs`, which hand the composer answers with `assist_answer` and hold its tasks with `Assist::hold`, so no model runs) and `display/composer/assist.rs` (`Assist`, `AssistJob` whose `Drop` raises its cancel flag;
`assist_target` takes the selection or the written range, `Doc::written_range` or `composing::written_range_signed`;
in rich text as `Doc::text_stretches` (split at pictures and table cells' edges, rules left out), read as `RichEditor::stretches_text` (`STRETCH_BREAK` between them), refusing only a range with no text;
`run_assist` reads the answered message off the window's thread with `sources::readable(Reading::Ahead { fetch: false })`, never downloading or decrypting, else the draft's quote, and works out the proofreading's `diff` there too;
`assist_done` takes only the shown task's answer (`Arc::ptr_eq`); `apply_assist` replaces only text still as it was taken, with `RichEditor::replace_stretches` (one undo step: `diff::fine`'s edits as deletions within each stretch they touch and an insertion, applied from the last place, each written in the style of what it replaces or follows, so the words kept keep their formatting and the pictures, rules and cells between stretches are never touched;
a line break written across a break between stretches is that break, `split_at_break`;
the selection's end found again from what follows it) or the plain body's `edit`;
`use_suggested_reply` goes through `insert_reply_text`; the footer's `assist_button`, `assist_menu`, `assist_panel`, `SlashCommand::Assist` in the slash menu, and `suggest_replies_on_open` from `open_composer_with` for fresh replies).
`ComposerEvent::AssistSettings` opens Settings → Local AI (`pending_assist_settings` for a composer restored after Undo).
