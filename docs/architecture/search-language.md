# The search field's language

The search field's language: `manage/search.rs`. `Search::parse` tokenizes (quotes, `OR`/`|`, `AND`, `NOT`, `(`, `-(`, `field:(`) and reads a tree of `Node`s (AND of ORs, as Gmail binds them), bounded by `MAX_TERMS` and `MAX_DEPTH` and never recursing per `NOT`.
`matches` tests a listed message; the list's full-text step uses only top-level words (`text_terms`, `matches_besides_text`).
Server searches render the tree per server (`imap_criteria_with`, `jmap_conditions`, `gmail_raw`, `kql`);
a term a server can't be asked drops out of an AND and makes an enclosing OR or NOT unaskable (the server finds more), and `keeps` (three-valued, `eval`) checks what each `Dialect` left out on the rows it found, `matches_kinds` what only this computer tells (kinds, categories, folders, accounts).
`with_accounts` lets `account:` name accounts by address or name, and `may_match_account` keeps ruled-out accounts' servers from being asked (`display/organize.rs`).
The full-text index is asked once for the top-level words and once per other word with them (`look_up_text`, at most `MAX_LOOKUPS`);
the `TextHits` it returns (plus what servers found for `text_query`, `add_found`) answer `Any` terms in `matches_with_text`, so words in `OR`s and groups count.
`required_folder` gives the list `searched_mailbox` (`display/later.rs`): the search link and Return open that mailbox rather than appending another folder's mail to the list.
`received_since` bounds Graph's and EWS's listing when nothing can be asked of their KQL.
`thread:` (a server conversation, as `Mail::thread_id` keeps it) is written by `thread_query` and read back by `thread_only`;
`manage/server_thread.rs` asks each kind of server for a conversation (`asks_server`, `Backend::server_conversation`: THREADID/X-GM-THRID through `search_imap` with `Reach::Quick`, `jmap_thread`, `gmail_conversation_newest`, `graph_conversation`, `ews_conversation`;
at most `MOST`, new rows kept), which the reader uses to complete an open conversation (`display/jmap_extras.rs`'s `complete_server_thread`) and `search_server` answers a `thread:` search of All Mail with where the server has no such search key.
Show Whole Conversation (`Action::SearchConversation`, `display/later.rs`) opens the account's All Mail with that search and asks the server.
