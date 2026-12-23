# Attachments across mail and the reader's contact panel

Attachments across mail and the reader's contact panel: `manage/attachments.rs` holds what both work from (attachment kinds, filtering and sorting, numbered file names for saving several, the other person of a message, their card and events, and the Backend's downloading, previewing and saving of an attachment that may not be downloaded yet);
its queries are `Store::attachment_mail` (by the `with_attachments` index), `attachment_text_matches` (the FTS5 index's `attachments` column) and `mail_with` (its `people` column, then checked address by address);
`attachment_text::part_text` reads one attachment's text for previews as the index reads it.
Delete and Detach Attachment are `manage/detach.rs` (the Backend's `delete_attachments`, `detach_attachments` and `attachments_removable`): the files chosen are found in the source as it is now by `manage/removal.rs`, and `sync/mime/removal.rs` checks each by its hash and the whole rewritten message (see [Files packed inside a part](packed-files.md));
the source is rewritten by `sync/mime/strip.rs` (each removed leaf replaced by Thunderbird's `text/x-moz-deleted` note, everything else copied byte for byte, a `multipart/signed` around a removed part unwrapped to what it signed;
`strip::is_removed` keeps such notes out of `parse_message`'s attachments and text) and put in the original's place per provider before the original goes (IMAP REPLACE, or APPEND then UID EXPUNGE once the copy's UID is known or `find_copy` has read it back; POP3 in place; the others by `manage/detach_copy.rs`), the copy's row and source saved under its new id.
`detach_copy.rs` adds the copy, reads it back and compares it (`sync/mime/stored.rs`: files, texts, invitation, notes, people, date and threading), gives it the original's marks and labels, then moves the original to Trash; a copy that isn't the same is deleted again.
`kept_whole` refuses beforehand what Graph's and Tuta's importers leave out, as those are written: a change to `sync/graph.rs`'s `import` or the bridge's belongs there too.
Files are saved by `manage/saving.rs`: always made new (`O_EXCL`), but for one the person agreed to replace in the save dialog (`ChosenFile`), which is swapped in by a rename while it's still as it was.
`display/attachments.rs` is the browser (`AppView::Attachments`, opened through `LibAction::Open`);
`display/contact_panel.rs` the drawer, read off the window's thread for the workspace's accounts, address books and calendars whenever the open message changes.
Contacts found in signatures are `manage/signature_contact.rs` (tests in `signature_contact_tests.rs`): `signature_of` takes the signature a client marks in HTML (`summarize::text::html_with_signature`, the difference between the text with and without `quote_markup`'s signatures), else the lines after "-- ", a sign-off near the end, or the short lines the message ends with (`Certainty::Guessed`, kept only with the sender's name or a number with a title or organization), never the quote (`summarize::text::before_quote`);
`parse` splits lines at "|", "•" and spaced dashes and tells pieces apart by shape (labelled or shaped phone numbers, fax left out;
street words, postal codes and countries joined into one address; title words; legal forms, organization words or the sender's domain;
the name by the header's or the address's words), every field bounded and cleaned (`summarize::text::clean`), links and addresses never taken, with linear `regex` matching.
`Suggestion::new` keeps what the card lacks (phones compared as `contact_merge::phone_key` does), `apply` adds it to the card as it is now, and `Backend::apply_signature` saves it (by UID, else by address, so a second click updates rather than duplicates).
Words, labels, sign-offs, disclaimers, countries and address shapes cover the complete languages' (Han and kana, Cyrillic, Arabic and Hebrew included: `narrow` reads full-width forms as ASCII, `uncased` scripts' names are matched without spaces (`Hint::compact`), their titles, organizations and legal forms within the text, and `org_and_title` splits the two written side by side).
`suggestion_for` reads their newest messages with text (the open one only when they sent it, as the reader holds it where given (`shown`, copied after `SETTLE`, so text decrypted or downloaded but not saved counts, and stays in memory), at most `SCANNED`, decrypted text through `with_readable`, ciphertext passed over) in the panel's background read, which runs again once when a message's text arrives after it was read (`ContactPanel::text_for`);
the panel's `signature_suggestion` offers Add/Update Contact (`PanelAction::ApplySignature`), Review (`edit_contact` with the merged card) and Dismiss (in memory, `DISMISSED` addresses).
Where the panel can't show (`signature_in_banner`: phones, which render `reader_body`, and a desktop reader alone in the window with the panel open), `signature_banner` in the reader's banners reads the person itself (`request_contact_panel`, shared with the panel) and offers the same actions.

## Mac files

Files a Mac wrapped are read as the file they hold: `sync/mime/mac.rs` (which of a message's leaves are such, and what stands in for each), `sync/mime/applefile.rs` (AppleSingle and AppleDouble, RFC 1740), `sync/mime/macbinary.rs` (MacBinary) and `sync/mime/binhex.rs` (BinHex 4.0, RFC 1741, its header's and data fork's CRCs checked).
The resource fork's CRC isn't: that fork isn't kept, so a warning about it would be about nothing the reader has.
BinHex writes repeated bytes in next to nothing, so a message's files are decoded up to `mac::MAX_DECODED` in all, by the sizes their headers give; the index counts them towards what a message may inflate to.
Leaves keep their numbers.
`Forks::of` looks at a message's tree, `hides` says a leaf is an AppleDouble's header (not listed), and `stand_in` gives the source of a MIME part made in a leaf's place, holding the data fork under its own name.
`mime::with_part` reads parts through it, so everything that reads an attachment by its number gets the file; the listing (`read_content`), `strip` and `attachment_text` ask `Forks` themselves.
An AppleDouble whose data fork's part has a name is left as it is but for its header; a nameless one takes its name from the multipart, the header's Real Name, or the header's own part.
What can't be decoded, has no data fork, or is past `mac::MAX_DATA` is listed as it came.
Mail carrying such files (`mac::wrapped`) is downloaded whole rather than its text apart (`text_only_row`), as their names are inside.
In a message too large to keep, they are opened as winmail.dat is ([Files packed inside a part](packed-files.md)).
