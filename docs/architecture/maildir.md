# Maildir storage

Maildir storage: `manage/maildir.rs` (the tree's layout, delivery, references) and `manage/store_maildir.rs` (the store's side).
With it on, `Store::source_blob` writes a downloaded source as a file and `message_sources.source` holds `maildir::REF` and its path, which `read_source` follows (refusing paths outside an open store's tree);
triggers note files to remove (`maildir_gone`) and messages moved or re-marked (`maildir_dirty`), and `Store::maildir_step` acts on them and moves sources between the database and the tree when it's switched;
`maildir_upkeep` (window and background) runs it with a daily `maildir_sweep`. `Store::set_encrypted` brings sources back first (`maildir_bring_back`).
New code saving a source must go through `source_blob`, never `pack` directly.
