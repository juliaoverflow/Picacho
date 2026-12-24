# Emoji fonts

`manage/emoji_fonts.rs`, `display/emoji/`, `display/html/fonts.rs`, `display/theme_emoji.rs`

- `manage/emoji_fonts.rs` reads what a theme's `font.emoji` names (`Choice::named`: `Sillymoji`, also when it names none, `Sillymoji Extended`, `system` or an installed family) and the two fonts Picacho downloads (`EmojiFont`), checked against their size and SHA-256 and kept in `fonts/` beside Local AI's `models/`.
  One marked `local` isn't released yet: it's read from `PICACHO_LOCAL_FONTS`, or `../Sillymoji/dist/fonts`, on every start, whatever its digest.
- `display/theme_emoji.rs` fetches the font off the main thread when `apply_theme` finds the theme in use (the editor's draft included) asks for another.
  Until it's there, or when it can't be, emoji are the system's. Tests never fetch Sillymoji.
- The interface: `display/emoji/platform.rs` wraps the system's GPUI platform only to wrap its text system (`text_system.rs`), as GPUI has no other way in.
  A new method of GPUI's `Platform` trait has a default that does nothing: pass it on there when updating GPUI.
  - The system lays out each line; the emoji's glyphs are then replaced and what follows moves by the difference in width, so wrapping and bidirectional order stay the system's.
  - `face.rs` shapes a sequence with harfrust and paints it with Vello, as emails are, since swash (Linux), and older Windows and macOS don't draw COLRv1.
  - `reactions::presentation` says what is an emoji: ❤, ™ or ↗ alone are text until U+FE0F follows.
    Other characters (Sillymoji Extended's chess pieces) are replaced only where the text's own font lacks them and the emoji font has them in color.
  - Font ids from `FIRST_ID` up are emoji fonts'. A font stays loaded once chosen, as lines laid out with it may still be painted.
- Emails: `html::set_emoji_font` adds the font to a copy of the shared collection three times, each for other characters (`put_emoji`), and under the names mail gives systems' emoji fonts.
  Parley doesn't tell ↗ from ↗️ when it goes through a family's fonts, so a sign with U+FE0F is still drawn as text where an installed text font has it.
  An open email is opened again when the font changes (`emoji_set`). Printing and Save as PDF use the same fonts.
- The browser build keeps the browser's emoji.
