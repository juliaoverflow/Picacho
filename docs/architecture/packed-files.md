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
- Nothing inside an opened part is opened in turn: a winmail.dat in a winmail.dat stays a file.
  At most `MAX_FILES` (256) are listed from one part.
- Such files can't be removed from the message (`is_nested`, checked in `manage/detach.rs`), as the format would have to be written again.
- `attachment_text::message` opens parts the same way, so the files are in the full-text index.

Signatures and encryption aren't affected: they are checked on the message as it came, and this only reads what that gives.
A message whose attachments weren't downloaded (`Mail::partial`) lists the part itself until it is downloaded whole.

To add a format, write a module that gives `Option<Packed>` for a part and call it from `inside::open`.
It must give the same files in the same order every time.

## Files in the text (uuencode)

`sync/mime/uuencode.rs` finds `begin <mode> <name>` … `end` blocks and `begin-base64` ones (POSIX.1-2024, uuencode) in `text/plain` parts that aren't files themselves.
The rest of the text goes into the entity under the part's own Content-Type, so its charset (or the one chosen for it) and `format=flowed` still count.

Only a whole block that starts its line is taken: an octal mode of three or four digits, a name, lines of one length (at most 45 bytes) save the last, a line of none, and `end`.
Spaces lost at the ends of lines are put back, unless the block is a single line that lost several.
Quoted, indented and cut blocks, and files split over several messages, stay text, as do blocks in HTML.

## winmail.dat (TNEF)

`sync/mime/tnef.rs` reads MS-OXTNEF streams: parts of type `application/ms-tnef` or `application/vnd.ms-tnef`, and any named `winmail.dat`, that start with the format's signature.

- Files come from the attributes (attAttachData, attAttachTitle) and from the MAPI properties in attAttachment, which win where both say something: the long file name, MIME type, Content-ID, and data.
- An attached message is a whole TNEF stream of its own (§2.1.3.4). It's written as `.eml` by `msg::eml_from_mapi`, as messages from `.msg` and PST files are, five deep at most.
- 8-bit strings are in the code page of the part's `charset`, else attOemCodepage, else PidTagInternetCodepage, else Windows-1252 (§2.3.3.2).
- The body (`msg::mapi_texts`: plain, HTML, or compressed RTF, MS-OXRTFCP) is shown only where the message has no text of its own.
  HTML kept in RTF (MS-OXRTFEX) is read by `attachment_text/rtf.rs`.
- Checksums aren't compared, since some writers get them wrong (§2.3.3.4).
- A stream cut short lists what came whole, and winmail.dat with it. One with nothing to show stays an attachment.
- Meeting details, tasks and contacts in the properties, recipients, and MacBinary attachments aren't read.
