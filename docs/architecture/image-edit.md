# Picture mark-up and metadata

Picture mark-up and metadata: `manage/image_edit.rs` (tests in `image_edit_tests.rs`).
`Mark`s (`Redact`, `Highlight`, `Arrow`, `Crop`) are in fractions of the picture with its EXIF orientation applied;
`apply` decodes (bounded: `MOST_SIDE`, `MOST_ALLOC`), draws them in order (redactions opaque black over every pixel touched, highlights multiplied, arrows with tiny-skia on a layer the size of their bounds), crops last and encodes a new file (JPEG at `JPEG_QUALITY`, lossless WebP, else PNG;
`edited_name`), so no metadata, EXIF thumbnail or other frame survives. `strip_details` removes metadata losslessly: a JPEG's APP1, APP3–13, APP15, COM and non-ICC APP2 segments (and what follows EOI), a PNG's `eXIf`/`tEXt`/`zTXt`/`iTXt`/`tIME`, a WebP's `EXIF`/`XMP ` (flags cleared);
a JPEG its EXIF turns is turned and encoded again. `outgoing::prepare` calls it (`without_details`) for each picture not made smaller while `ComposeOptions::strip_picture_details` (Settings → Composing → Sending) is on.
The composer's side is `display/composer/markup.rs`: `markup_button` on a picture's chip and `markup_picture_button` on the formatted toolbar (`RichEditor::selected_file_picture`) open `Markup` over the composer (a preview from `image_edit::preview`, marks painted on a canvas as they'll be written);
Done runs `apply` and `Backend::replace_draft_file` off the window's thread (over the draft's own file, else a new one in `draft-files`, never touching a file elsewhere) and tells the editor (`RichEditor::picture_replaced`: its cached picture let go, `file:` references renamed).
