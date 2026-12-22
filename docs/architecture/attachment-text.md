# Attachments' text for the full-text index

Attachments' text for the full-text index: `manage/attachment_text.rs` (`extract` for a message, `part_text` for a preview), with its readers in `attachment_text/`: `rtf.rs`, `legacy.rs` (Office 97–2003, over `sync::msg::root_streams`' compound-file reader), `archive.rs` (ZIP, also for office documents;
tar; gzip) and `pictures.rs` (pictures and scanned PDFs' images decoded to grayscale for OCR).
Files packed inside a part (winmail.dat, uuencode) are read as the message's own (`sync/mime/inside.rs`).
Every reader is bounded (inflated bytes per document and per message, entries, depth, text kept).
OCR is `manage/ocr.rs`: Tesseract found once a process, run without a shell on PGM it is fed, with a time limit.
`Store::index_attachments` keeps which reader read each message (`attachment_text::READER`) and whether it had pictures not read with OCR, and reads again only what would change.
