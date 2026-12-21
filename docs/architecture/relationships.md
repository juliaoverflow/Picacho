# Companies and Keep in Touch (Contacts' tabs)

Companies and Keep in Touch (Contacts' tabs): `manage/relationships.rs` (`backend::relationships`, tests in `relationships_tests.rs`).
A company is a mail domain (`company_domain`, never `receipts::FREE_MAIL`; `at_domain` takes domains under it): `companies` lists the address book's, `Backend::company` reads one from `Store::mail_at_domain` (the FTS5 `people` column's phrase, then checked address by address with `involves_domain`), the cards given and `agenda_in` (`company`: people, one message per conversation, attachments, meetings).
Keep in touch is the `keep_in_touch` preference (`Cadence`s, changed through `Store::update_preference`);
`Store::last_written_to` reads Sent for the latest mail to someone, `Cadence::due` and `Touch::nudge` say who's due and whether to nudge, and `claim_nudges` marks them nudged under the write lock so the window (`keep_in_touch_tick`) and the background monitor (`nudge_keep_in_touch`, `Announcement::KeepInTouch`) nudge once between them.
`display/relationships.rs` is the window's side (`Crm`, `CrmAction`, `ContactsTab`): the tabs and pages drawn by `contacts_page`, `cadence_chips` in the contact panel and editor (`contact_crm_rows`), and `open_keep_in_touch` for the notification's `keep-in-touch` target (`Target::keeps_in_touch`);
the window reads the list again on its timer (`reread_cadences`) for what other processes wrote.
Settings Sync shares it in `Group::Organizing`, taken through `take_shared_keep_in_touch` (the other computer's list, keeping the later `nudged`).
