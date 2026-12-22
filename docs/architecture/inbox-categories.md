# Inbox categories (Primary, Promotions, Social…)

Inbox categories (Primary, Promotions, Social…): `manage/categories.rs` sorts mail from what its row holds.
The costly part (receipts, packages, codes: `Content`) is kept per message by `Sorter` and done off the UI thread (`look_closely`);
the rest (`decide`: sorted senders, known people, the server's own category in `Mail::server_category`, hidden tabs) runs as the list is filtered.
`display/categories.rs` draws the tabs and Settings' card and hooks into `apply_filter`;
Gmail's `CATEGORY_*` labels and Graph's `inferenceClassification` are read in `manage/gmail.rs` and `manage/graph.rs`.
The optional model is `manage/local_ai/categories.rs` (features matching `models/categories/features.py`, checked by `parity.json`;
`Ai` with its on-device `Learned` layer), held in `Sorter::ai` and asked inside `Content::of_with`, so a new model generation (after learning) has messages looked at again.
