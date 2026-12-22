# Ask Your Inbox

Ask Your Inbox: `manage/ask` (tests in `ask_tests.rs`, `retrieve_tests.rs`, `prompt_tests.rs`, `cite_tests.rs`) answers a question from what's on this computer.
`ask` (the `ask_inbox` preference, under Local AI's switch) picks who answers (`engines`: the model server where one is set up, then the system's model or Qwen3 in the order summaries try them, never downloading;
each with a `Budget` of tokens), `retrieve::gather` finds passages without a model (the question's time through `semantic::split_time`;
messages from `Store::search_any_texts` and, with Search by meaning on, `semantic::nearest`, fused, outside Spam, Trash and Drafts, once per Message-ID, read with `summarize::text::untrusted_body`;
the best `ATTACHMENT_MESSAGES`' attachments downloaded already, a PDF page by page through `preview::pdf::Renderer`;
events from `cached_events` at their time within the question's, notes from `user_notes`;
codes and secrets hidden by `Hider`; words matched by their stems, `keywords`), ranks them (`rank`: words, the search model's similarity for the best `EMBEDDED`, the message's place, recency), and `select` takes what fits, `PARTS` a source, leaving out what's kept only in memory (`Passage::sensitive`: zero-access mail, calendars and notebooks, end-to-end encrypted mail) for a server off this computer (`server::on_this_computer`).
`prompt::build` fences each source as `picacho message get` does (`marker`, `defanged`;
`uncited` takes citation marks out of mail), the question before and after; `cite::parse` makes the answer display text (`summarize::output::display_text_within`) and keeps only citations of sources given, numbered as first cited (`Answer`).
`ask/server.rs` keeps the model server (`ask_model_server` preference, its key in the keychain, `reach`: `policy::model_server_reach`, this computer alone under Tor) and `sync/model_server.rs` speaks to it: OpenAI's chat completions, streamed (`chat`, on a thread of its own so `Cancelled` is prompt), `models`;
`resolve` checks every address against `Reach` (`place`: loopback, private, or refused), the client goes direct, unredirected, pinned to those addresses (`resolve_to_addrs`).
What may be read is `retrieve::Within` (`everything` for the window). Programs ask through `manage/automation/asking.rs` (`ask_inbox`, `Request::Ask`, `Reply::Answer`, `operations::ASK`;
tests in `asking_tests.rs`): `Within` keeps to `readable_by_programs`, the calendars `calendars::listed` gives with their text, no notes and nothing kept only in memory;
`NoModel` becomes `AnswerStatus::NoModel`, and the session's `Cancel::flag` stops the model;
`picacho ask` (`cli.rs`'s `answer_block`, `ASK_WAIT`) and the MCP tool `ask` (`openWorldHint`, `tools::reads_servers`).
The server writes summaries and writing help too where its settings say (`Settings::summaries`, `writing`): `summarize::Service::Server` (first in `summarize::services` and `compose_assist::services`;
`model_version` its address and model hashed, `server::version`), never given what's kept only in memory unless on this computer (`summarize::keeps_private`, checked by `summarize`, the digest's `Steps::step` and `compose_assist::write` for `Request::private`, which the composer sets for a draft to be encrypted or answering mail kept in memory, `private_mail`).
Android declares `ModelServers` in `app_restrictions.xml` (`values/restrictions.xml`).
The window's side is `display/ask_inbox.rs` (`Modal::AskInbox`, `AskInboxAction`, the command palette's entry, Settings → Local AI's group;
a citation opens through `open_notified`, `open_attachment_preview` with `AttachmentPreview::start_at_page`, `open_reminded` or the Notes view).
