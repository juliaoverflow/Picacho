# Files packed inside a part

Some attachments come inside a part in a format that isn't MIME.
`sync/mime/inside.rs` is the one place that opens such parts, and each format has its own module.

- `inside::open` takes a leaf and gives an `Opened`: a small MIME entity (`multipart/mixed`) holding the files found, then any text the format carries.
  Files are written in it as they are (`Content-Transfer-Encoding: binary`), with a random boundary.
- `mime::read_content` reads that entity with the same code as the message, so names, types, sizes, `cid:` pictures and warnings about programs work as for any attachment.
  The part itself is listed only where something in it couldn't be read (`Opened::keep_part`).
- The files are numbered past the message's leaves (`nested_part(outer, inner)`), as the files of a multilingual message's language are.
  `mime::with_part` and `part_bytes` open the part again to find one by its number, which is how opening, saving, previews, forwarding and drafts get their bytes.
- Files come first in the entity, so their numbers don't depend on whether a text was asked for.
- Nothing inside an opened part is opened in turn: a winmail.dat in a winmail.dat stays a file, as does a BinHex file.
- At most `MAX_FILES` (256) are listed from one part, and `MAX_UNPACKED` (500) from all of a message's: a part whose files come past that stays as it came, which changes no other file's number.
- `attachment_text::message` opens parts the same way, so the files are in the full-text index.
- Your own drafts keep uuencoded text as you typed it (`ReadAs::typed`).

Signatures and encryption aren't affected: they are checked on the message as it came, and this only reads what that gives.

To add a format, write a module that gives `Option<Packed>` for a part and call it from `inside::unpack`.
It must give the same files in the same order every time.

## Messages read in parts

A message too large to download whole lists its attachments without their contents (`manage/large.rs`, `manage/api_parts.rs`).
`manage/packed_parts.rs` downloads those that may hold files (winmail.dat, Mac files) when the message is opened, up to `MOST_UNASKED` (25 MB) for a message, and lists what's in them.
A larger part is listed as it came until the person opens it (`open_packed`, up to 100 MB): its files are listed instead.
The account's lock isn't held meanwhile, so what the message's marks and folder became is kept (`Store::refresh_message`).

- `inside::read_alone` reads such a part as a message of its own, told by its bytes, and `bytes_alone` gives one of its files.
- A file found keeps the `section` of the part it's in. Its number is `nested_part(outer, inner)`, with an outer number of its own (from `OUTER`).
  Opening it downloads the part again, unless it's the one last used (`KEPT`: 32 MB at most, let go when the app locks or after two minutes).
- Files uuencoded in the text have the section `:text` (`TEXT`): they come from the text, read again.
- A part tried is numbered from `OUTER` on itself where it stays listed. That is saved, so one that can't be read isn't downloaded again, and no two parts' files are numbered alike.
  One that couldn't be downloaded keeps its number and is tried again the next time.
- An AppleDouble header is left out where the file beside it has its name: the services don't all say which parts belong together.

Mail small enough to download whole, of which only the text was read ahead, still lists winmail.dat itself until it's opened.

## Taking a file out

Delete and Detach Attachment (`mime/strip.rs`) take a packed file out of its part (`mime/repack.rs`) and put the note after what's left, in a `multipart/mixed` in the part's place.

- A uuencoded block is cut from the text. The rest stays byte for byte, except that text in base64 or quoted-printable is written again in base64.
- winmail.dat loses the attributes of that attachment (`tnef::without`). All its other bytes stay: text, formatting, meeting details, other files.
- The part goes with its last file, unless it holds a text the message doesn't have elsewhere, an Outlook item, or something that couldn't be read.
- winmail.dat isn't removed itself while files in it are listed and not chosen with it. What only it says (text, a meeting, links) stays, as parts of the message's own.
- A block that is in the HTML version beside a text too is cut from both where they hold the same bytes, else nothing is.
- A text signed in the clear becomes what was signed, as its signature can't match any more.
- An attached message or Outlook item isn't taken out for being saved, nor is a Mac file with a resource fork (`removal::whole`): the file saved isn't all of it. Deleting takes them out.

A signed entity is unwrapped to what it signed, and encrypted mail refused, as for any attachment.

`sync/mime/removal.rs` is the only way any attachment is taken out, packed or not.
Each is given by its number and the SHA-256 of what it holds, which must be what the source has there.
The rewritten message is then read back without asking `strip`: every other part as it was written, every other packed file by its hash, every text, meeting and header field.
Anything missing refuses the removal.
`manage/removal.rs` finds the files chosen in the source as it is now.
A listing from before the message was rewritten is told by what each file held (`REWRITTEN`), never by a name or number alone.
All of a listing made from a message's parts is only what that named: with a file in the source it didn't name, it's refused and listed again.
Files inside one language of a multilingual message still can't be removed.

## Files in the text (uuencode)

`sync/mime/uuencode.rs` finds `begin <mode> <name>` … `end` blocks and `begin-base64` ones (POSIX.1-2024, uuencode) in `text/plain` parts that aren't files themselves.
The rest of the text goes into the entity under the part's own Content-Type, so its charset (or the one chosen for it) and `format=flowed` still count.

Only a whole block that starts its line is taken: an octal mode of three or four digits, a name, lines of one length (at most 45 bytes) save the last, a line of none, and `end`.
Spaces lost at the ends of lines are put back, unless the block is a single line that lost several.
Quoted, indented and cut blocks, and files split over several messages, stay text.

In mail that is only HTML, a block counts where it reads as one: in a `<pre>`, or in lines each ended by `<br>`, with nothing in it but text, `<br>` and character references.

A part whose Content-Transfer-Encoding is `uuencode`, `x-uuencode` or `x-uue` (not MIME's, but old mail apps sent it) is decoded where it holds one block and nothing else (`decoded_part`).
A part made here stands in for it, as for a Mac file (`mac::Forks::stand_in`).

## winmail.dat (TNEF)

`sync/mime/tnef.rs` reads MS-OXTNEF streams: parts of type `application/ms-tnef` or `application/vnd.ms-tnef`, and any named `winmail.dat`, that start with the format's signature.

- Files come from the attributes (attAttachData, attAttachTitle) and from the MAPI properties in attAttachment, which win where both say something: the long file name, MIME type, Content-ID, and data.
- An attached message is a whole TNEF stream of its own (§2.1.3.4). It's written as `.eml` by `msg::eml_from_mapi`, as messages from `.msg` and PST files are, five deep at most.
- 8-bit strings are in the code page of the part's `charset`, else attOemCodepage, else PidTagInternetCodepage, else Windows-1252 (§2.3.3.2).
- The body (`msg::mapi_texts`: plain, HTML, or compressed RTF, MS-OXRTFCP) is shown only where the message has no text of its own.
  If text comes after winmail.dat and says something else (a mailing list's footer), that text is shown and winmail.dat listed.
  HTML kept in RTF (MS-OXRTFEX) is read by `attachment_text/rtf.rs`.
- A file in MacBinary (attAttachRendData's flag, or PidTagAttachEncoding) is given as its data fork (`mime/macbinary.rs`).
- A file attached by reference (MS-OXCMSG §2.2.2.9) is a link at the end of the message if its address is `http` or `https`, without a user name. Any other path (a server's share, a disk) isn't shown, and winmail.dat is listed. Nothing is fetched.
- A stream cut short or damaged lists what came whole, and winmail.dat with it. One with nothing to show stays an attachment.

Checksums decide only whether winmail.dat is listed as well:

- An attribute's sum that's wrong counts as damage, unless it's a message class's, which §2.3.3.4 says to ignore, or no sum in the stream is right (the writer doesn't fill them in).
  In 27 sample streams, most of them real mail, every attribute's sum was right but in one made to break readers.
- MS-OXRTFCP §2.2.3.2 calls RTF with a wrong CRC corrupt: it's shown only where there's no other text.

Recipients and the sender aren't read for the message itself, whose header says them (§2.1.3.5.2), only for attached messages.

## Outlook's items

`mime/tnef_items.rs` finds Outlook's own items in a stream by their message class, and `manage/importers/outlook_mailed.rs` writes them, with the code that reads PST files (`outlook_items.rs`).

- `ical::from_message` gives a meeting's request, answer, proposal or cancellation as the iTIP message it would have been (MS-OXCICAL §2.1.3.1.1.1), where the message has no calendar part of its own. The invitation card and answers then work as for any other.
  Who it's from and to comes from the mail's header, the rest from the properties.
- The UID is PidLidGlobalObjectId's (§2.1.3.1.1.20.26). A request without one can only be looked at, an answer or cancellation isn't read.
- One occurrence of a series needs PidLidExceptionReplaceTime. Without it nothing is offered, as an answer would be for the whole series. The same goes for series only Outlook 97's properties describe (PidLidTimeZone, MS-OXOCAL §2.2.5.6).
- An attached appointment or task is an `.ics` file, a contact or distribution list a `.vcf` one. One with files of its own stays an `.eml`, with that file in it, as does an attached meeting request.
