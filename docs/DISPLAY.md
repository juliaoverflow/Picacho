# Display development

Display contains GPUI events and views. Shared state and actions live in `ui/state.rs` and `ui/action.rs`, `MailApp`'s methods in `ui/<area>.rs` (map in `src/display/AGENTS.md`); settings and reader rendering live in `settings.rs` and `reader.rs`. Keep protocol behavior in Sync and persisted application state in Manage.

## Supported window sizes

The native window minimum is 360 × 320 logical pixels. Layout adapts to the window's actual viewport, without writing automatic layout decisions into the user's sidebar preference:

- At 1180 pixels and wider, show the normal sidebar, message list and reader.
- Below 1180, use the sidebar rail and a narrower message list; reader actions use icons with tooltips.
- Below 900, show the list or the selected reader. The reader has Back navigation; Escape also returns to the list. Below 480, hide the rail while reading to give the message full width.
- Below 700, settings uses a horizontal, scrollable account-navigation row. Wider settings keeps a vertical sidebar. The settings page scrolls independently.

Dialogs stay inside the viewport, with a fixed close/header region and scrollable content. Sync choices wrap into rows, while bulk controls and compose actions wrap when needed. Onboarding uses a full-width card with a maximum width and scrolls on short windows.

## Panes

From 900 pixels up, the sidebar and reader edges can be dragged. The message
list keeps at least 300 pixels; widths are saved. Dragging a pane past half
of its smallest useful width (190 for the sidebar, 528 for the reader: enough for the email's controls row on one line) snaps
it into a 60-pixel rail, and dragging back out reopens it. The sidebar toggle
sits beside Compose (above it in the rail); the reader's toggle is at the
left of its toolbar. Collapsing crossfades the full pane and its rail while
the width animates. The open message's entrance fade runs only when a
message opens, never when the reader is rebuilt at the end of that animation.
The reader's ribbon offers message actions above a preview of the open
message: an HTML email is rendered in miniature, its content column scaled
to the ribbon's width (a long one fades out at the bottom); a plain text one
is a minimap of its subject and lines. Clicking a place in the preview opens
the reader scrolled there. The preview loads the email, so the reader opens
with it already rendered.

Debug macOS and Linux builds include a driver for visual checks: run with
`PICACHO_DEV_DIR=<dir>` and append commands to `<dir>/cmd` (see
`devdriver.rs`). On macOS it captures only the app's own window. On Linux,
`scripts/dev-desktop.sh` runs Picacho on a headless KWin desktop of its own,
sends it commands and takes screenshots (see `docs/DEVELOPING.md`).

## Sidebar arrangement

The sidebar is a tree of accounts, folders and separators (`tree.rs`), saved
as the `sidebar_tree` preference and reconciled with the saved accounts on
start and whenever one is added or removed. Each account and folder keeps its
own open/closed state (`collapsed_accounts`); the rail uses the same state,
so collapsing the sidebar never opens or closes an account. Clicking an
account or folder toggles it; its chevron turns and its contents slide in.

Add… (the + row, or + in the rail) and a right-click on empty sidebar space
offer Add Account, New Folder and New Separator. A new folder starts with
its name selected; double-click or Rename… edits it, Enter or clicking away
saves and Escape cancels. Deleting a folder keeps its contents in its place.

Every entry can be dragged. The upper or lower half of a row places it
before or after (a line with a dot marks the spot); the middle of a folder
drops into it (the folder is outlined), and holding there opens a closed
folder. To the left of a folder's last entry, a drop leaves the folder. The
dragged entry dims, a pill follows the pointer, the list scrolls near its
edges and the moved entry flashes where it landed. A folder never goes
inside itself.

## Locked messages

Locked and readable messages share the same reader shell: toolbar, flex sizing, scroll handle and background.
Add content inside that shell rather than returning early from a locked-message branch.
The password panel has an explicit width bounded by the reader, an input label, inline errors and a per-account unlock-in-progress state.
Enter submits; blank input gives feedback and focuses the field. Duplicate submissions are ignored while an unlock runs.
Clear the input on submission, mailbox navigation and Back navigation, and zeroize the worker's password string when it is finished.

Background mailbox failures appear as a red sidebar warning; the account settings
page contains operation-specific details and recovery actions. General settings
and global notices do not repeat those failures. Explicit sign-in/send validation
stays in its form, and closing a form clears its feedback. The mailbox details
view exposes the underlying error chain for diagnosis; ordinary controls keep
their short actionable messages.

## Verification

`responsive_tests.rs` runs GPUI's layout engine at 1440×1000, 1180×700, 960×600, 899×600, 700×480, 640×480, 480×420 and 360×320. It checks viewport bounds, wrapping choices, scroll reachability, locked-reader controls, focus feedback and narrow-window navigation. Separate checks cover bulk selection, compose, onboarding and Add Account.

These are layout/interaction checks rather than pixel snapshots. Native Linux settings were also inspected under Xvfb with Mesa software rendering at 1440×1000, 640×480 and 360×320, using synthetic accounts in an isolated profile.
The encrypted-reader layout is covered by GPUI tests; live Pinal sign-in and native password unlocking require a real account/keychain and were not performed.
macOS/Windows rendering needs platform-specific follow-up when changing GPUI or fonts.

### HTML email component

The reader calls `html::HtmlView` with decoded HTML and a remote-content policy.
Blitz owns CSS layout and DOM interaction; GPUI owns the surrounding reader,
scrolling, controls and settings. The renderer has no mailbox or Store dependency.
Each document lives on its own thread (`html/worker.rs`): parsing, styling,
layout, input and rasterization never run on the UI thread. The view caches
512-pixel strips per document revision, so scrolling only draws cached images;
an older strip stays up until its replacement arrives, and strips far from the
viewport are released. A spinner shows until the first layout and paint.
Leaving a message, turning HTML off or blocking remote content ends the thread
and cancels queued resource work. Clicks, hover (including author `:hover`
styles and CSS cursors), drag selection/copy, double-click (word) and
triple-click (block) selection, shift-click to extend, Ctrl/⌘A, Tab and
Enter/Space are bridged to the document, with modifier keys; a secondary click
offers Copy, link and image actions, Copy Message Text and Show Raw. On a
touch screen a long press selects the word under the finger
(`select_word_at`; words of Chinese, Japanese, Thai and similar scripts come
from ICU's dictionaries), moving the finger before lifting it extends the
selection, and lifting it opens that menu. A `#` link, and Tab reaching an
element out of view, scroll the reader to it (`HtmlReveal`); a wheel over one
of the email's own scrollable boxes scrolls that box while it can. Scripts,
form controls and embedded frames are disabled (a form's other content shows).
Interactive email keeps working without its controls showing: a click on a
`<label>` checks its hidden checkbox or radio button, and `:checked` rules
then show the chosen tab, carousel slide or opened section.

The document is laid out in CSS pixels at the reader's width, with the
window's height and scale for `vh` units and media queries (resolution
queries see the real scale). Content wider than the reader (a fixed 700-pixel
table on a phone) is laid out at its width, up to three times the reader's,
and shown scaled down to fit. The height counts absolutely positioned
content. Fixed and sticky boxes are placed as absolute and relative ones, as
the email is one long page. Animations and transitions are settled at their
end rather than played. An email without a standards DOCTYPE gets browsers'
quirk for lines holding only images (no gaps under sliced images in table
cells), and legacy attributes (`align`, `background`, `bgcolor` names,
`<font>`) apply through blitz-dom's patches. The email's `body` background
fills the page and frames it. Remote resources are fetched six at a time, at
most 400 and 64 MB per email, never from this computer or its local network
(addresses and names that lead there are refused as the connection is made).
A proxy looks names up itself, so Picacho can't tell where a request through
one goes: with a proxy set for the system (`HTTPS_PROXY` and the like, or the
macOS and Windows settings), remote resources aren't fetched, unless
Settings → Reading → Proxy blocks local network (offered when a proxy is
set), or `PICACHO_PROXY_BLOCKS_LOCAL_NETWORK=1` for a whole computer, says
the proxy itself refuses requests to its computer and network. Then the proxy is used, even one on the local
network, and a name that leads inside the network here is still refused
before the proxy is asked. Remote resources go by the message's account's
network (Settings → Network: its own settings where it has them, else the
profile's), each account's fetches on a client of their own. The same holds
for other requests to addresses
strangers chose (one-click unsubscribing, MTA-STS policies, key lookups,
revocation checks). Images, inline ones too,
are decoded only up to 40 million pixels each and 160 million per email, so a
small, very compressible file can't stand for gigabytes of memory. While no
resource is on its way, the document's thread sleeps until the view asks it
for something.
Development builds optimize the rendering crates (see `Cargo.toml`), since
unoptimized they are roughly 50 times slower.

One row above each body, never wrapping, holds a light/dark switch on the
left and the Formatted / Plain text and Remote images switches on the right;
they save choices for that account/message. A narrow window's full-width
reader shows them as icons, as does any reader narrower than the row with
its labels (measured from the labels' widths and the controls' sizes, which
are larger on a phone: a tablet's or folding phone's reader beside its list). Global Reading settings supply HTML-on,
remote-blocked and email-color (Light, Dark or Match app) defaults to emails
without an override; choices saved before email colors existed follow the
default color. Messages without an HTML part retain the selectable plain
reader, on a page of the email's color when it differs from the app's.

Blocked remote images keep their size as a dashed outline, so the sender's
layout holds; one with alt text shows the text in that box, images without a
size get a small one, and tracking pixels (sized by attributes or CSS) stay
invisible. Dark email colors use the email's own `prefers-color-scheme: dark`
styles when they set backgrounds, unless the email's first screens still come
out mostly light (only a logo swapped): such an email, like one without dark
styles, has its painted scene recolored before rasterizing (OKLab lightness,
hue and chroma kept): grey and pale surfaces darken, dark text lightens,
borders and rules lighten, saturated brand surfaces and the light text on
them are kept slightly dimmed, text on a surface that stays light keeps its
dark color, and images, SVG images included, are untouched.

Open-tracking pixels are never loaded, remote content allowed or not
(`html/resources.rs`, `manage/spy_pixels.rs`'s `TrackerPolicy`, which the
app makes once from its settings and hands every `HtmlView` with
`set_tracker_policy`, and print items with theirs): the person's blocked
sites (`TrackerList`, the `blocked_trackers` preference), anything whose
address carries one of the accounts' addresses (as written, percent-encoded
once or twice, in base64 at any alignment and either alphabet, or as an
MD5, SHA-1 or SHA-256 hex digest, found with one Aho-Corasick pass),
and known services' open-tracking
endpoints (`assets/spy-pixels/rules.json`, each rule with an example the
tests check: HubSpot, Mailchimp and Mandrill, SendGrid, Salesforce Marketing
Cloud, Pardot and Sales Cloud, Mixmax, Amazon SES, Mailjet, Brevo, Eloqua,
Marketo, Klaviyo, Mailtrack, Yesware, Streak, Superhuman, Google Analytics
and others, never their image hosting), whether named by an `<img>`, a CSS
background or a redirect (followed by hand, each hop checked against the
email's policy and `Proxies::admits`, since the HTTP client is shared by
every email), and images made to go unseen: no
size given larger than a pixel (`width="1" height="1"`, `width: 0`), or no
larger size and hidden by an inline `display: none`, `visibility: hidden` or
`hidden` on the image or a container with no `class` or `id` a media query
could show it by. A withheld image that isn't one keeps a dashed outline
(`data-picacho-withheld`). Blitz asks for each `<img>` as it parses it, so the
document's remote requests are held until its markup has been looked over.
Each tracker address is counted once, and the reader's control row (and a
message window's toolbar) shows a muted shield with the count, the services
by name in its tooltip and accessible label.

Screen readers see the email as a Document named "Message" (`html/view.rs`),
holding the email's structure (`html/accessible.rs`), built on the email's
thread only while a screen reader listens (`Command::Accessible`):
- Headings (`h1`–`h6`, or `role="heading"` with its `aria-level`), named by
  their text and holding it. Paragraphs, list items, description terms and
  definitions, captions and cells hold their text directly; other blocks
  (`div`s, layout cells) hold it in paragraphs of their own. A block's text
  is split into runs around its links and images, and at its line breaks;
  whitespace collapses, and a word split by markup (`foo<b>bar</b>`) stays
  one. `<pre>` keeps its lines.
- Links where they are in the text, named by their text with the alt text
  of images in them (or their `aria-label`, title, or address), described by
  their address (cut at 2 KB). Activating one (AccessKit's Click) opens it
  the same way a click on the painted link does, link warnings included; a
  `#` link scrolls to its target. A link laid out as a block (an email's
  button) is a paragraph of its own.
- Images named by their alt text (or `aria-label`), blocked remote images
  shown as their alt text included; SVGs by their label or title. Images
  without one (decorative, tracking pixels) are left out.
- Lists (`ul`, `ol`, `menu`, `role="list"`) of items, each with its position
  and the list's size; description lists; block quotes; rules (`hr`) as
  separators.
- Tables that hold data, as browsers decide (an ARIA role, a caption, row
  or column groups, header cells, `headers`/`scope`, or a bordered table of
  2×2 or more without a table inside), as rows and cells with their row,
  column and spans, header cells heading their column or row (`scope`, else
  by where they are). Tables for layout, which nearly every template is made
  of, are only their content.
- Hidden content is left out: scripts and styles, `display: none`,
  `visibility: hidden`, `aria-hidden="true"`, and boxes clipped to nothing
  (preheaders' `max-height: 0; overflow: hidden`).

Each node has the box where it is painted: an element's border box, an
inline link's lines together, a text run its block of lines (row boxes are
their cells'). The boxes are from the email's top left, and the Document is
moved to where the email is in the window (an AccessKit transform), so a
scroll changes only that and the nodes, built once, are reused. A reader
moving to a node outside the window (AccessKit's ScrollIntoView) scrolls the
email to it. The structure is built again when a layout changes (a
narrower window, the text zoom, images arriving), and its boxes measured
again on a restyle; only what changed is sent. An email is cut at 3,000
nodes or 512 KB of text, and then ends with a note saying so; labels are cut
at 1,000 bytes.

The nested nodes need gpui's patch 0003 (`push_child_of`), whose test
windows can also act as a screen reader: `html/tests.rs`'
`screen_readers_read_the_emails_structure_and_follow_its_links` reads the
tree and activates its nodes.

Testing with a screen reader needs a real one. For every reader below, open
an HTML newsletter with headings, paragraphs, a list and links (and an
order confirmation with a table of items), then move focus into the reader.
Tab until the email itself has focus.
- VoiceOver (macOS, ⌘F5): press VO-Shift-↓ on "Message, document" to enter
  it. VO-→ should read the email in order, a run of text, link or image at
  a time, its headings as headings and its list items as "1 of 3". The
  VoiceOver cursor should outline each where it is shown, and the reader
  should scroll to one below the window. VO-Space on a link should open it
  in the browser, or show the link warning. The Rotor (VO-U) → Headings and
  Links should list them; VO-Cmd-H should jump between headings.
- NVDA (Windows): in browse mode, ↓ should read the email in order, H jump
  between headings, L between lists, K between links and T to the table of
  items, where Ctrl-Alt-arrows move between its cells, reading their
  headers. Enter on a link should open it. NVDA+F7 should list the links
  and headings.
- Orca (GNOME, Super-Alt-S): Flat Review (KP-7/8/9) or Tab into the email
  should read it. H and K (structural navigation) should move between
  headings and links. In Orca's Find or Where Am I, each link should be
  announced as a link with its address. Enter or KP-/ (activate) should
  open it.

Accessibility Inspector (macOS), Accessibility Insights (Windows) or Accerciser
(Linux) should show the Document holding headings, paragraphs of texts and
links, lists of items and tables of rows and cells, each framing its part of
the email.

The "to …" line under the sender opens the message's details: addresses,
mailed-by (the SPF envelope domain), signed-by (DKIM domains), transport
security (TLS on the last hop, or end-to-end encryption) and SPF/DKIM/DMARC
verdicts from the receiving server's Authentication-Results. Show Raw
opens the raw source with those facts, Copy and Download (.eml).

## Frame budget

GPUI redraws the whole window whenever the app view is notified, and every
`with_animation` frame notifies it. Keep the app quiet when nothing changes:

- Never use repeating animations. `spinner()` turns in steps on a slow
  clock (`SPIN_STEP`) and schedules its own next tick only while one is drawn.
- Rendering must not touch SQLite or copy message bodies: use
  `selected_ref()`, the cached `reading_options`, and `loaded_unread`.
- Background loops coalesce their UI updates (`refresh_counts` runs at most
  one follow-up per interval and notifies only when counts change).
- Placeholder rows the server did not list are remembered in `unfillable`
  so the list does not request them again on every frame.
- GPUI's `debug_bounds` keeps a selector's last bounds after its element is
  gone; tests that assert absence should check state instead.

## Writing mail

`Composer` (`composer.rs`) is one editor entity shown four ways: a floating
panel at the lower right (drag its header to move it; minimize it to a bar;
full size fills the main window), an inline reply below the message it
answers, or a window of its own. Header buttons, top right: Save draft,
Minimize, Full size, Open in new window, Close (saves). Moving to or from a
window reopens the editor there with the same draft; within the main window
it only changes placement. `compose.rs` holds the app's side: what a new
message, reply, reply all or forward starts with, placement from the
Composing settings, and sending.

Recipients have To, Cc and Bcc (Cc and Bcc appear on demand) and suggest
people from loaded mail. With several accounts, From picks the sender.
Formatted messages are edited as they look, in `RichEditor`
(`rich_editor.rs`); plain ones in a text field. The editor's document is
`manage::richtext`: blocks (paragraphs, headings, items, quoted lines,
cells), each holding styled runs of text and pictures and the path of HTML
elements it sits in, blocks of one element sharing its `Rc`. Elements and
inline styles the editor doesn't know stay on the path and on the runs'
`wrappers`, so another app's tables, classes and styles are written back
as they came (`richtext::html::to_html`); reading (`html::parse`) drops
scripts, frames, forms, handlers and script addresses. A formatted draft
keeps that HTML in `Draft::html` (pictures as `file:<attachment name>`) and
its text in `Draft::body`; Markdown drafts kept before open through
`smtp::markdown_fragment`. The toolbar and shortcuts (⌘B, ⌘I, ⌘U, ⌘⇧X, ⌘E,
⌘K, ⌘⇧8, ⌘⇧7, ⌘⇧9, ⌘⌥1) format the selection, ⌘⇧P previews the HTML, and
sending sends it with the text beside it and its pictures by Content-ID
(`smtp::rich_html_body`). The editor lays each block out itself: GPUI shapes
and wraps a block's text; a block with pictures is flowed by the editor
(words wrap at spaces, pictures sit on the baseline at their size, a
selected one's grip resizes it); a table's blocks are grouped into rows
and cells by their elements and laid out side by side, in equal columns.
Keys are the text fields' ("Input" key context), and typing comes through
GPUI's input handler, so input methods and phones' keyboards work; touch
uses GPUI's long press and touch drags (claimed for the selection's
handles), taps place the caret and pans scroll. Spelling
(`manage/spelling.rs`) is the system's checker on macOS and Windows and
Hunspell dictionaries (`spellbook`) on Linux; misspelled words are cut into
runs of their own with a wavy underline, and right click opens the edit
menu with spellings. The plain text editor is checked off the main
thread once typing pauses (`composer/spelling.rs`), its misspelled words
underlined as the text field's decorations, which follow edits until the
next check; its right-click menu adds the spellings. A message can be
checked in one chosen language (`Draft::spell_language`), whose checker is
made on first use off the main thread; until then nothing is underlined.
Copying puts HTML on the system clipboard, with its text (arboard on
computers; `android::copy_html_to_system`, `ClipData.newHtmlText`, on
Android, where GPUI's own clipboard gets the text too; on iOS
`rich_clipboard_ios.rs`: `public.html`, `com.apple.webarchive` and
plain text in one pasteboard item, type-checked alone by
`scripts/check-ios-rich-clipboard.sh`), the draft's pictures in it as
`data:` while they fit each platform's budget (`SHARED_PICTURES_MAX`,
`SHARED_HTML_MAX`: Android's clipboard hands about a megabyte between
apps). What doesn't fit goes without its pictures, else as plain text
(`RichEditor::share`). Files can be dropped on the editor;
pictures dropped on formatted text go in it. Drafts save on their own
after a pause, off the main thread, and at once on ⌘S, close and quit.

Screen readers see the formatted editor as a multiline text field named by
its placeholder, holding the draft's text (`rich_editor/a11y.rs`): each row
as laid out is an AccessKit text run, with its box and each character's
place and width, so a reader's line commands, its highlight and magnifiers
follow what is painted; a block's last run ends with a line break, so
blocks read as paragraphs (a line break inside a block ends its run too).
Characters are grapheme clusters, as the caret moves; a picture is one
character, its alt text (U+FFFC without one); word starts are where the
editor's word moves stop. The caret and selection are the field's text
selection; at the end of a paragraph the caret is on its line break, as
AccessKit asks. Readers and voice control can move the caret or select
(SetTextSelection), type over the selection (ReplaceSelectedText) and
replace the whole text (SetValue), each undone as one step, with control
characters and U+FFFC taken out and at most 256 KB at once; an editor that
can't be edited is read-only and takes neither edit. ScrollIntoView on a
run scrolls its row into view. A row longer than 255 characters is several
runs on one line (AccessKit's word starts are bytes), a cluster longer than
255 bytes several characters. At most 1 MB of text and 20,000 rows are
read, so a huge paste can't swell every frame's tree; the caret past that
reads at the end. Runs are made again only when the editor is laid out
again (a block's characters only when it changed), the nodes only when the
runs or where they're painted change, and nothing at all while no
assistive technology is listening; what was made is let go when it stops.
To check it: with VoiceOver, VO-Shift-↓ into the field, then ↑/↓ read rows
and VO-← / VO-→ characters, Shift-arrows select and are announced; NVDA and
Orca read the line, word and character under the caret as it moves, and
Accerciser or Accessibility Insights show the runs under the text field.

Sending checks recipients, then optionally asks about a missing subject,
an attachment the text mentions, recipients outside the organization, or a
reply going to many people (`manage::send_checks`, gathered by
`Composer::send_doubts` into one dialog). The message then waits out the Undo delay
(Composing settings) in the outbox with a "Sending… Undo" toast; Undo or a
failure brings the editor back with its draft.

Settings → Composing: reply below the message or in a compose window, where
new messages open, formatted or plain, reply all by default, quoting, undo
delay, sending checks and a signature.

## Attachment preview

`attachment_preview.rs` is a dialog (a sheet on phones) of its own,
`Modal::AttachmentPreview`, 1100 by 780 points at most, carrying its own
toolbar (what the file is, its views' tabs, PDF zoom, Wrap Lines), notes
(cut short, characters made visible, pages left out) and footer. Nothing
it shows is laid out whole: text that doesn't wrap and tables are
`uniform_list`s (rows of one height, scrolling sideways), wrapped text and
PDF pages `list`s (rows measured as they come into view). A page's picture
is asked for when its row is laid out, at the shown width times the
window's scale in steps of 64 pixels, so scrolling and slight resizes
don't draw pages again; until it arrives the page is a white sheet of its
size with a spinner. The preview's tests are `attachment_preview_tests.rs`
(debug selectors `attachment-preview`, `preview-table`, `preview-text`,
`preview-pages`, `preview-page-N`, `preview-view-*`, `preview-zoom-*`).

## Conversations

The reader shows the open message's conversation from the loaded list
(`thread.rs`): messages join by References, or by subject (prefixes like
Re:/Fwd:/AW: removed) when at least one of them is a reply, so newsletters
that reuse a subject stay apart. Earlier messages are cards above the
message, later ones below; a long history folds its middle into "N more".
The sender line reads "to Ana, Bo, me · cc Cy +2". A reply's quoted history
(plain text after "On … wrote:" and similar, or Gmail/Apple/Outlook/
Thunderbird quote markup in HTML) is folded behind a "•••" toggle. All of
this is cached per message and list revision, never recomputed per frame.

With `thread_tree` on (Settings → Reading, or the heading's **Tree**
toggle, `Action::SetThreadTree`) the conversation is arranged by
`conversation::reply_tree` (a message's parent is the newest of its
References in the conversation; loops are broken; the walk keeps its own
stack) and listed whole above the message, indented by depth (six levels
at most), the open message marked (`thread-current`); `thread::fold_tree`
folds a conversation of more than ten messages around it. The tree is
cached beside the thread (`tree_cache`). In a grouped list,
`organize_rows` lists each conversation opened (`open_threads`, a
`thread::OpenThreads` kept in the `open_threads` preference, not synced,
`Action::ToggleListThread`) whole in reply order (`thread::tree_rows`,
from `thread::group`'s members), and `list_tree_lead` draws each row's
indent and its head's chevron (`thread-toggle-<id>`).

## Patches

A plain body holding a unified diff is drawn by `patch_view.rs` from
`manage::patch`'s reading of the shown text (made with the plain body's
Markdown, `patch_cache`, keyed as `plain_cache`): prose blocks as the
reader's Markdown text, diff blocks as rows (`patch-block`, `patch-file`)
of sanitized lines (`preview::text::sanitize`) drawn as
`gpui_base::SelectableText` (selectable with the window's selection, line
numbers left out), replaced lines' changed words marked
(`patch::replaced_pairs`, `patch::changed_words`, within
`WORD_DIFF_BUDGET`), with line numbers, each
hunk's first row carrying Quote in Reply and Copy (`quote-hunk-N`,
`copy-hunk-N`; `Action::QuoteHunk`, `Action::CopyHunk`). Quoting opens
`compose::reply_quoting`, a reply whose quote is only the excerpt
(`compose::Excerpt`, plain and Markdown), or adds it to the open reply
(`Composer::insert_excerpt`). At most `FOLDED_LINES` rows are drawn until
`patch-more` (`Action::ExpandPatch`), never more than `MAX_DRAWN`. Find
in Message shows `patch_view::to_html` (escaped text, fixed styles) for
the email view to mark. The
message window draws patches the same way. The tests are
`patch_view_tests.rs` and `manage/patch_tests.rs`.

## Windows

A message opens in a window of its own from its context menu, the reader's
toolbar or ⌘O (`message_window.rs`); it reads like the reader, and its
Reply, Reply all and Forward open compose windows. Composers move to a
window with "Open in new window". Detached windows use the "Detached" key
context: ⌘W closes them (a composer saves first) and Escape closes a
message window.

## Account pictures

Clicking an account's picture (or Change Picture in its settings, or
Change Picture… in its sidebar menu) opens a menu: Load from Google (Gmail
browser sign-ins) or Gravatar (only the SHA-256 of the address is sent),
Choose from Presets…, Upload Your Own…, and Remove Picture. Presets are
CC0 photographs bundled in `assets/avatars` (sources in its README) and
listed in `assets.rs`; the picker returns to Settings when opened from it.

Message and compose windows draw their own title bar on every platform
(`window::detached_options`, `detached_bar`, `detached_titlebar`): the title
and the window's actions sit beside macOS's window buttons, in Linux
client-side decorations (move, window menu, minimize, maximize, close), or
with Windows' hit-tested caption controls.

The notice toast is drawn after the composers, in the lower right corner
beside the ones in their usual places where there is room, else above them
(`notice_toast`, `composer_corner`).

GPUI measures text's narrowest width as its whole line, so text in a flex
row can't wrap or shrink unless its element has `min_w_0()` (or
`truncate()`, which implies it): give names, addresses and other text of
unknown length one, and `flex_1()` children holding text `min_w_0()` too.

Layers drawn over the app (dialogs, floating composers) end a left press
with `swallow_press` after their own controls handle it: gpui-component's
selectable text checks only its bounds, so a press on a layer over an
email would otherwise start selecting the email's text. Popup menus key
their animation on `menu_anim`, never `anim`, which an open dialog uses for
its entrance.
