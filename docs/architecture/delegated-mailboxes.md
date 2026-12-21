# Shared and delegated mailboxes

Shared and delegated mailboxes: `Identity::delegation` (`manage/model.rs`: `Own`, `SendAs`, `OnBehalf`) is chosen in the address's form (`display/settings.rs`, `Action::SetIdentityDelegation`).
`sync/smtp.rs`'s `build_to` gives Send on Behalf a `Sender` naming the account and the account's address on the envelope (so bounces and the signing key are yours);
Send As is From alone. Graph, EWS and the Gmail API send that MIME as it is, and the server checks the permission.
`manage/delegation.rs` (tests in `delegation_tests.rs`) words the composer's From row and menu (`caption`, `from_line`) and turns a server's refusal into which permission to ask for (`explain`, applied in `Backend::send_held`, keeping the server's answer in the chain).
`Identity::copy_to_mailbox` (`delegation::copy_to`, Graph and EWS only) keeps the sent copy in the shared mailbox: EWS's `Session::send_saving` names its Sent Items in `SavedItemFolderId` and sends again from the account's own on `SHARED_SENT_REFUSED`;
Graph's `send_from`/`send_later_from` go under `/users/{mailbox}` once `Backend::allow_shared_sent_copies` got `oauth::GRAPH_SEND_SHARED` and `GRAPH_MAIL_SHARED` (extra scopes, kept across sign-ins), falling back on `delegation::shared_unreachable` (Graph's `error.code`, kept on `rest::Refused`).
`send_graph`/`send_ews` return the note saying where the copy went instead. EWS accounts list candidate mailboxes from Autodiscover's AlternateMailboxes (`ews::Session::shared_mailboxes`, `Backend::ews_shared_mailboxes`, offered in `display/settings.rs`'s `shared_mailboxes_offer`).
