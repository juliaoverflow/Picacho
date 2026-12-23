# Reading, printing and attachments

Message reader, HTML, tracking protection, printing, attachments, accessibility, Read Aloud.

- **Reading** (the **Reading** switch at the top of Subscriptions): the newsletters waiting in the Inbox, from every sender you're still subscribed to, as one stream of articles, newest first (up to 500): each card shows the sender, the date, the subject as a headline and how it starts, with unread ones marked.
  Clicking one opens it in the stream's place; **Back to Reading** (or Escape) returns to where you were in the stream, and **Archive** moves it out of the Inbox and the stream.
  Turning the switch off goes back to the subscriptions. Senders you unsubscribed from are left out.
  Reading opens again at the next launch, and in its tab. **Hide newsletters from the Inbox** (off by default;
  the switch at the top of Reading, or Settings → Rules & Layout → Reading) leaves the newsletters Reading lists out of the Inbox and its unread counts in the list and the category tabs;
  a search still finds them, and mail from senders you unsubscribed from stays in the Inbox.
- **Look-alike sender warnings** (on by default; Settings → Reading → Warn about look-alike senders): a banner above a message whose sender uses the name of a VIP, a contact or someone you correspond with often from an address that isn't theirs, or writes from a domain that imitates one you correspond with (look-alike letters or digits, a letter or two apart, or the name with words added).
  Who you know is worked out on the device from your VIPs, contacts and your latest 5,000 messages a folder in and out (Spam and Trash aside), every account together, and read again every 10 minutes.
  A first and second message from a new address are questioned; from the third on, or once you write to them, add them to your contacts or press **Trust Sender**, they aren't.
  Trusted senders are listed under the switch, to remove. Names that several organisations use ("Support"), role words, and names relayed by a mailing list ("Ana via Team") aren't compared, and domains under five letters are flagged only for look-alike letters.
- **Sign-in code warnings**: a banner above a message that has both the address of a page for signing in on another device (`microsoft.com/devicelogin`, `google.com/device`, `github.com/login/device`, Okta's and others) and a code to enter there.
  Such a page is the real one, but a code someone else started signs them in to your account, so only enter codes you asked for yourself.
  It shows whoever sent the message, except in Sent and Drafts, with **Move to Spam**. Where sign-in codes are hidden, such a message's code stays hidden and isn't offered to copy.
  A QR code that leads to such a page gets the warning too, in a picture the message shows or has attached. Messages are checked on the device and nothing is downloaded for it, so QR codes in remote images, PDFs and SVG pictures aren't read, nor in files attached to encrypted mail or not downloaded yet.
- Tracking removed from links in mail (on by default; Settings → Reading → Remove tracking from links), using [url-sanitize](https://github.com/antonio-orionus/url-sanitize) with its merged ClearURLs, Brave and Firefox rules: campaign and click parameters such as `utm_*`, `fbclid` and `gclid` are dropped, and known redirect wrappers open their real address.
  Opaque click trackers whose destination isn't in the link are left as they are.
  The rule catalog and its licenses are in `assets/url-sanitize`.
- Open-tracking pixels blocked, even in mail whose remote images you load: known mail-marketing and sales trackers (HubSpot, Mailchimp, SendGrid, Salesforce, Mixmax and others;
  their image hosting still loads) and hidden 1×1 tracking images from anyone. Pictures whose address carries one of your own email addresses (as written, encoded, in base64 or as its MD5, SHA-1 or SHA-256 hash, as ad and tracking services write it) are blocked too, whatever their size or site, since loading one tells its server that you opened the message;
  one of a picture's size keeps a dashed outline. Sites you block yourself never load either: **Block content from…** on an image's menu in the reader, or **Settings → Reading → Blocked trackers**, where you can type a site (`track.example.com`, which covers the names under it, or `example.com/open` for addresses starting with that path) and remove one again;
  the list is synced with your other reading settings. A shield beside **Remote images** shows how many were blocked;
  its tooltip names the services and says when sites you blocked or your address were among them.
- **Expired mail** (RFC 10080): a message whose sender gave it an Expires date (an offer that ends, an event that is over) shows that date among its details (**expires:**).
  Once the date has passed, its row's sender and subject turn grey with a struck-through hourglass, screen readers say "Expired", and a banner above the message says since when.
  Nothing is hidden, moved or deleted for it: senders can put any date there. `is:expired` finds such mail, to archive or delete it together.
- **Security labels** (RFC 7444): where a sender's organization marks mail for its sensitivity, the marking (SECRET, say) stands across the top of the message in the sender's colors, and shorter in its row; it is printed with the message's header.
  It is the sender's claim, which nothing confirms, and Picacho treats the message like any other. The details name the label's type and classification, and what servers say they changed about it.
- **Who wrote it** (RFC 9057): a mailing list may send with its own address and name the writer apart. Under the sender the message then says who wrote it, and on a computer the list's row shows the writer's name beside the list's address.
  Anyone can write any name there: mail that didn't come through a list says **not verified**, a name you know gets the warning about look-alike senders, and replies, blocking and the sender checks go by the address it is from.
- **Voice mail, faxes, pages and multimedia messages** (RFC 3458) have an icon in their row and beside the sender, where the system that sent them says so. `has:voice-message`, `has:fax`, `has:pager` and `has:multimedia` find them.
- **Reactions** (RFC 9078, and Gmail's emoji reactions): under a message, the emoji people reacted to it with, each once with how many did; hovering shows who, and yours are outlined.
  Click one you haven't sent to send it too, or the smiling face for a row of emoji (👍 👎 😀 ☹️ 😢 ❤️ 🎉 🙏, and **More emoji** for the whole set).
  A reaction goes to everyone the message went to, from the address it came to, and reads as a reaction in Gmail and in apps that follow RFC 9078; other apps show a short reply with the emoji.
  As in Gmail, mailing lists, automatic mail, mail to more than 20 people, mail that doesn't name you in To or Cc, and mail you've reacted to 20 times offer none.
  Reactions are found once a message has downloaded (mail within the account's offline range does on its own); a message that is a reaction says what it reacted with.
- Native selectable message text, interactive HTML rendered with Blitz, MIME decoding, attachment listing and saving.
- Accessibility: Picacho's controls expose roles, labels, states and keyboard shortcuts to screen readers through GPUI's AccessKit support: buttons, links, switches (with the setting's name and description), segmented choices (as radio groups), Settings' pages (as tabs), sidebar folders (with their unread count), message rows (unread, starred, sender, subject, date, attachments and preview;
  their position in the list), the select and star checkboxes, and landmarks for the sidebar, the message list, the reader, its toolbar and details, and the composer.
  Tab and Shift-Tab move focus between them with a visible ring; Return and Space activate.
  Text fields are named by their placeholders. The formatted message editor reads its text to screen readers as it is laid out, line by line, each paragraph ending with a line break and pictures read by their descriptions, with the caret and selection;
  screen readers and voice control can move the caret, select, type over the selection and replace the text, each undone as a step (up to the first megabyte, or 20,000 lines, of a very long message).
  Popup menus are menus to assistive technology (checkable items say whether they're checked) and take the keyboard when they open.
  The contacts and events lists, invitation cards and certificate and key lists are named too.
  Screen readers are told, without focus moving, what Picacho shows on its own: notices (with errors said at once), why a message didn't send, a wrong app-lock passcode, a new problem with an account, Refresh starting and finishing (or which accounts couldn't be reached), and the progress of downloads, of listing a large mailbox and of sending a mail merge that take more than a few seconds (at most every half minute, then when they finish or pause).
  Only the window in front speaks, and nothing is said while Picacho is locked; on phones they are TalkBack's and VoiceOver's announcements.
  **Reduce motion** (Settings → General: Automatic, On, Off) turns GPUI's animations into their end state and stops spinners.
  Automatic reads macOS's Reduce motion, Windows' Show animations, GNOME's enable-animations, KDE's animation speed, Android's Remove animations or iOS's Reduce Motion, again each time Picacho's window comes to the front.
  **Contrast in emails** (Settings → Appearance: Automatic, More, Standard) is what an email's `prefers-contrast` styles see;
  Automatic reads macOS's Increase contrast, Windows' contrast themes, the desktop portal's contrast setting (GNOME's high contrast, also in the Flatpak), a high-contrast KDE Plasma color scheme (one named so, or with window and view text about as far from their backgrounds as black on white), Android's contrast level above standard (Android 14 and later) or High contrast text, and iOS's Increase Contrast, again each time the window comes to the front.
  Emails can be made larger or smaller, from 50% to 300%, with **Zoom In** (⌘+, Ctrl++), **Zoom Out** (⌘−, Ctrl+−) and **Actual Size** (⌘0, Ctrl+0).
  The email's own menu offers the same steps as **Larger Text**, **Smaller Text** and **Actual Size**.
  On a phone that menu opens with a long press, and with a secondary click elsewhere.
  The zoom is kept for every email.
- **Read Aloud**, for listening to mail without a screen reader: a message's menu (and the reader's toolbar or a phone's bar, once **Read Aloud** is added in Settings → Appearance → Toolbars), the Daily digest page's **Read Aloud**, the command palette and ⌘⌥U (Ctrl+Alt+U elsewhere) read the open message, or the digest shown, with your system's own voices on the device: AVSpeechSynthesizer on macOS and iOS, Windows' speech voices (Settings → Time & language → Speech), Android's text-to-speech engine (only voices that run on the phone;
  mail is never sent to a network voice) and Speech Dispatcher on Linux and the BSDs (install `speech-dispatcher` with a voice such as `espeak-ng`;
  Picacho starts it where it isn't running, and the Flatpak uses the host's). A message is read as who sent it, its subject and date, then what it says without the quoted message and signature (**Read quoted text and signatures** in Settings → Reading reads them too), and how many attachments it has;
  links are said as "link to example.com", rules of dashes and long codes are left out, and each part is read by a voice of the language it is in.
  A digest is read as its overview, Needs you, Primary, the other groups and the counts, as its page shows them.
  A player over the window's bottom (above a phone's bar) shows the sentence being read with its word marked and how far along it is: **Previous Sentence** (from well into one, back to its start), **Play**/**Pause**, **Next Sentence**, the speed (0.5× to 3×, kept in Settings → Reading → Read Aloud and shared by Settings Sync with Reading & Privacy;
  a change takes effect from the word being read) and **Stop Reading**. The shortcut pauses and goes on while something is read;
  **Stop Reading Aloud**, **Read Aloud Faster** and **Read Aloud Slower** can be given shortcuts in Settings → Keyboard Shortcuts.
  Another app taking the sound (a call, a screen reader speaking) pauses it where it got to.
  Reading goes on with Picacho in the background or the screen locked: on an iPhone or iPad the lock screen and Control Center show what is read, with play, pause and next and previous sentence (headphones' buttons too);
  on Android it plays on while the app is away. Reading stops when the app lock locks.
  Very long messages are read to about four hours' worth, then say the rest was left out.
  On Android each sentence is synthesized into memory (never to a file) and played from there, which is how it pauses mid-sentence and marks each word as it is heard.
- **Find in Message** (⌘F, Ctrl+F; Edit menu; the email's menu): a bar above the open message finds text in it, highlighting every match, with the current one in orange; Enter, the arrows go between them, and Escape closes it. Plain-text mail is shown as HTML while finding. With no message open, ⌘F searches the mailbox; ⌥⌘F (Ctrl+Alt+F) always does.
- **Print…** (⌘P, the reader's toolbar, File menu, a message's menu) and **Save as PDF…** (File menu, the email's menu) render the message (its headers, HTML or plain text, inline images, and remote images where allowed) with Blitz into a multi-page vector PDF with embedded, subsetted system fonts for every script.
  **Print…** shows that PDF in the operating system's print dialog (xdg-desktop-portal on Linux, PDFKit/AppKit on macOS), without opening a browser;
  on Linux without a print portal, it opens the PDF in the system's PDF viewer to print from there (never straight to a printer).
  PDFs written for printing are removed after an hour. On Windows, **Print…** shows Windows' own print dialog first (printer, Preferences, copies, collation and page ranges;
  the choices are kept for the next print), then lays the message out on the chosen printer's paper (landscape included) and prints it through Windows itself, with no other app: Windows' PDF engine draws each page with Direct2D into an XPS print job, as vectors with the fonts embedded, with the dialog's settings as the job's print ticket.
  If that fails, the job is cancelled and the pages go to the same printer as 300 dpi pictures through GDI.
  Nothing is written to disk. On Android and iOS, **Print** (a message's menu, the reader's **More** menu, the reader's bar where added in Settings → Appearance → Toolbars, the calendar's printer button) shows the system's own print dialog over Picacho, with its preview, printers (Mopria and other print services on Android, AirPrint on iOS), copies, page ranges and **Save as PDF**, starting on the PDF's paper and orientation;
  the print queue reports on the job from there. Android's dialog reads the PDF from a file only Picacho can open, whose name is removed as soon as the dialog has it;
  iOS hands it over from memory. A phone or tablet without printing (Android's print framework is optional) doesn't offer Print.
- **Print preview**: on the desktop, **Print…** first shows the message laid out on pages exactly as it prints.
  Beside the pages: **Paper** (Automatic — the printer's paper on Windows, else US Letter in North America and A4 elsewhere — A4, A5, Letter, Legal), **Orientation**, **Margins** (narrow ¼ in, normal ½ in, wide 1 in), **Scale** (50–200%), **Headers** (Full: the subject as a heading and a line per field;
  Compact: the fields on one line; None) with checkboxes for From, To, Cc, Date and Attachments, and the **Footer** (page numbers;
  the title and the date printed). The choices are kept (the `print_options` setting) and also apply to Save as PDF, HTML and Text.
  The first 12 pages are shown; the rest print. While several messages are laid out, the preview says how many are done.
  **Print…** sends the pages to the system's print dialog as above; **Save as PDF**, **HTML** or **Text** saves them.
  On a phone, Print goes straight to the system's print dialog, laid out with these choices.
- **Several messages at once**: with messages selected, ⌘P, the selection bar's printer button, or **Print…** in one of their menus previews them together, in the list's order (up to 2,000), one after another with a rule between them or, with **Start each message on a new page**, each on its own;
  **Save as PDF…** in their menus (or File → Save as PDF… while selecting) saves them as one PDF.
  A message not downloaded yet is downloaded as it is laid out; one that can't be (offline) is printed from its preview, and its headers say so.
- **Whole conversations**: **Print Conversation…** and **Save Conversation as PDF…** (the reader's ⋯ menu, a message's right-click menu, the File menu, the command palette;
  shortcuts can be given in Settings → Keyboard Shortcuts) print or save every message of the open conversation, oldest first, in one document, a copy of a message (by Message-ID) once.
  Where the server keeps conversations (JMAP, IMAP servers with OBJECTID, Gmail, Microsoft 365 and Exchange), it's asked first for the conversation's messages filed in other folders or not listed yet, as the reader does when it opens;
  if it can't be reached, what's on this device is printed, and the preview and the document's first page say so.
  It's titled by the conversation's subject. Several messages printed or saved together are numbered ("Message 3 of 12") and, with **Begin with a contents page** (on unless turned off), start with a contents page: the title, how many messages and the dates they span, the people they're from, when it was printed, and each message's date, sender, subject and the page it starts on, linked to it.
  The PDF has a bookmark for each message, and its document information names the title, the span, the senders and when it was made.
  Header fields can include the **Message-ID**, which identifies each message for records.
  **Archival PDF (PDF/A-2b) when saving** writes Save as PDF as PDF/A-2b: pictures aren't smoothed, a character no font has is drawn as the box it shows, and text in a font whose license forbids embedding is drawn as shapes (not searchable;
  the notice says so). Should a PDF still not be possible as PDF/A, an ordinary PDF is saved and the notice says so.
  All text in these PDFs, single messages' too, can be searched and copied, including punctuation and figures that fonts draw with alternate shapes.
  Messages are read and laid out one at a time, so long conversations take little memory;
  the notice (on Windows too, once the print dialog closes) and the preview show how many are done.
  At most 5,000 pages (500 for one message) are laid out: what doesn't fit is said so on the pages themselves.
  Save as HTML and Text include a contents list too, and a saved file appears only once it's whole.
- **Save as HTML…** and **Save as Text…** (a message's menu, or the print preview) save the message, or the messages previewed, as one file.
  The HTML page is self-contained: inline pictures are embedded, and remote pictures are kept only where the reader shows them.
  Scripts, frames, forms, event handlers, script addresses and SVG animation are removed, and the page carries a Content Security Policy that forbids running or loading anything else in the browser that opens it.
  The text file has each message's headers (as chosen in the preview) above its text, with a rule (or a form feed, each on a new page) between messages.
- **winmail.dat**: Outlook sends some attachments packed in a file of that name. Picacho shows the files inside it as the message's attachments, and its text where the message has no other.
  winmail.dat itself is listed only where it can't be read, or not all of it.
  A meeting request, answer or cancellation in it shows as an invitation does, and contacts, appointments and tasks attached as Outlook items are `.vcf` and `.ics` files. A file Outlook only linked to on the web is a link at the end of the message.
  A file in it is deleted or detached on its own; winmail.dat goes with the last one, unless it has a text or meeting of its own. winmail.dat itself can't be removed while files in it that you didn't choose are listed.
  In a message too large to download whole, one over 25 MB is listed as winmail.dat until you open it, which lists its files.
- **Files in old mail's text**: a file uuencoded in a plain-text message (`begin 644 photo.gif` … `end`, or `begin-base64`) shows as an attachment and is left out of the text, also in HTML mail without a plain text. Deleted or detached, it's cut from the text.
  Quoted or incomplete ones, and files split over several messages, stay in the text.
- Attachments: **Open** opens one with the system's app for its type, and the ⋯ menu offers **Quick Look** (macOS), **Open With…** (Windows, macOS and Linux), **Show in Finder/Folder** and **Save…**.
  Opening an attachment reuses the file it was saved as (while unchanged), or a single cached copy in Picacho's own `attachments` folder beside the cache (cleaned up after 30 days or when the message is permanently deleted), rather than copying to a temporary folder every time.
  Images (PNG, JPEG, GIF, WebP, SVG, BMP, ICO, TIFF, TGA, PNM, QOI and HDR, plus HEIC/HEIF/AVIF on macOS) have **Preview**, showing them under their row.
  PDFs, text and code, CSV and TSV, Word/Excel/PowerPoint (current and 97–2003), OpenDocument, Rich Text, HTML and archives have **Preview** too (and **View** in the attachment browser), which opens them in Picacho's own read-only preview without another app: a PDF's **Pages** (zoom with − and +, **Fit Width**) and its **Text**;
  text and code line by line, code coloured, with **Wrap Lines**; a CSV's **Table** and **Text**;
  a Word (`.docx`) or OpenDocument (`.odt`) document's **Document**, with its headings, bold, italic, underlined and struck-through text, numbered and bulleted lists and tables (no pictures, page layout or fonts), and its **Text**;
  an Excel (`.xlsx`) or OpenDocument (`.ods`) spreadsheet's **Table**, a sheet at a time (its sheets' names above it), showing the values the file stores (formulas' last results;
  dates and numbers as stored, unformatted), and its **Text**; other documents' text (PowerPoint's slides, 97–2003 files, Rich Text;
  an HTML file's **Source** too; nothing in it is loaded or run); an archive's file names and their text.
  **Copy Text**, **Open in Another App** and **Save…** are at its foot. Long files show their beginning (16 MB of text, 200,000 lines, 100,000 rows;
  files up to 64 MB). Control characters show as their symbols (␛) and characters that reorder text (as "Trojan Source" uses them) as their codes (⟨U+202E⟩), with a note above the text;
  a name with them shows so in the title. On computers, PDF pages are drawn and their text read in a separate Picacho process (`--preview-worker`) that may allocate at most 1 GB;
  on Linux, macOS and FreeBSD it opens no file or connection, writes no file and uses at most 10 minutes of processor time;
  on Windows it runs in a job that starts no programs and uses no clipboard, with Microsoft's mitigations against injected and generated code, at Low integrity (so it can write none of your files or registry).
  A page that takes over 30 seconds stops it (the next page starts another). Phones draw them on a thread of their own, with the same 30 seconds a page.
  A PDF that needs a password to open asks for it (**Open**), in the Pages and Text views alike;
  the password is sent only to that renderer and forgotten when the preview closes (those only restricted from printing or editing open as usual).
  A scanned PDF's recognised text (drawn invisibly) is part of its text. An attachment of an IMAP message that Picacho can't preview itself (a `.pages` file, say) has **Preview** too where its server converts attachments (CONVERT, RFC 5259): the server is asked which forms it can make, and the preview shows a PDF where it can make one, else its text;
  the message needn't be downloaded. **Preview** shows for such attachments once Picacho has connected to the server this session.
- Links to `imap://` addresses another person authorized (URLAUTH, RFC 4467: a `;URLAUTH=` part) are fetched from the mail server they name, decoded (URLFETCH with BINARY, RFC 5524), when it's the IMAP server of one of your accounts (the one signing in as the address's user, where several are), and Picacho asks where to save what came.
  A server without BINARY sends a part as it's encoded in the message: Picacho decodes it where it's plainly base64 (lines of one length, 60 to 76 characters), and saves it as it came otherwise.
  A link to any other server isn't followed, and nothing is sent anywhere else. An IMAP account's Settings has **Revoke Links** where its server makes such links (URLAUTH): every link it made stops working, also those used to send large mail through the outgoing server (RESETKEY).
- Files sent from old Macs (AppleDouble, AppleSingle, MacBinary, and BinHex's `.hqx`) show as the file itself, under its own name.
  Their resource fork, which only classic Mac apps used, isn't saved with them.
  A damaged one shows as it was sent.
- **Signed documents**: a file that seems to be signed electronically, as European companies and authorities do, says so under its row.
  **Check Signature** reads it and says whose signature it is, or that there is none; **Cancel**, or leaving the message, stops it.
  PDFs (PAdES), XML files (XAdES), signed containers (`.asice`, `.asics`, `.bdoc`, `.edoc`, `.adoc`) and `.p7m` files are read, and a signature on its own (`.p7s`, XAdES) where the file it is named after is attached to the same message, and no other has a name that looks like it.
  **Signature Details** lists what was checked, each on its own: whether what was signed is unchanged, whether the signature covers the whole file or which files, who issued the signer's certificate and whether anyone trusted vouches for it, whether it was revoked, when it was signed, and whether it is a qualified signature or seal under eIDAS.
  A PDF with something added after a signature says so, whatever it is: another signature, a filled-in form, or data for checking it. What's shown may then not be what was signed, and only a last signature with nothing after it covers the whole file.
  A certificate that has ended since is still good where the file has timestamps, and revocation data from after it was signed, that show it was good then.
  What Picacho didn't check or can't tell says so.
  Checking a signature asks nobody.
  **Check Online**, in the details, asks the certificate's issuer whether it was revoked (which tells it the document was opened) and downloads the EU's trusted lists it needs, which are kept in the cache for a day before they are downloaded again.
  **Open Signed File** opens the file a `.p7m` holds.
  "Signed in the name of" means that nobody trusted here confirms who that is.
  Files that don't seem to be signed show nothing. In encrypted mail, checking one may ask for your security key, as opening it does.
  Local Folders doesn't show them.
- **Voice notes**: an Ogg Opus attachment (`.opus`, or `.ogg`/`.oga` sent as `audio/ogg`) gets a player under its row on Windows, macOS and Linux: **Play** downloads it, draws its waveform and plays it, and a click on the waveform goes there.
  One plays at a time; it stops when another message opens or the app locks. Recordings past 15 minutes play their first 15.
  Phones open them with the system's player, as other attachments.
- **Delete and Detach Attachments**, to free room on the server and on this computer: an attachment's ⋯ menu offers **Detach…** and **Delete Attachment…**, and a message's menu (right-click, or the reader's ⋯) **Detach Attachments…** and **Delete Attachments…** for all of them.
  Picacho asks first, naming what goes and how large it is. Deleting takes the attachments out of the message for good;
  detaching saves each first (one as a file you name, several into a folder, numbered where names repeat), and takes nothing out unless every file was saved whole.
  A detached file never goes over another, but one you agreed to replace, and only while that is as it was. On Android the document is read back first.
  A file that wouldn't be saved with all it has stays in the message: an email, contact, appointment or task Outlook attached, or a Mac file with a resource fork. Save or delete it instead.
  Picacho takes out only what holds the bytes you chose, and checks that the rest of the message is unchanged before it replaces it. Where it can't be sure (the message changed meanwhile, a file would be altered), it says so and changes nothing.
  The message keeps its headers, text, other attachments and structure, with a short note in each removed attachment's place saying what it was, when it went and, when detached, where it was saved: the same `text/x-moz-deleted` part Thunderbird writes, so Thunderbird shows it as a removed attachment, other apps as a small text file, and Picacho not at all (Thunderbird's own notes aren't listed as attachments either).
  The rewritten message takes the original's place with its marks, labels and date before the original is removed, so a failure in between leaves both, never neither: on IMAP servers with REPLACE (RFC 8508) in one step, elsewhere appended and then the original expunged (UID EXPUNGE, or refused beforehand where other messages are already marked deleted and the server lacks UIDPLUS);
  on Gmail, Outlook, Exchange, JMAP, Proton, Tuta and Pinal's zero-access mail the copy is added in the same place with the same marks and labels, read back and compared, and only then does the original go to Trash. It takes up its room there until Trash is emptied.
  A copy that isn't whole is taken away again, and nothing is removed.
  Outlook and Tuta make each message anew from its pieces. Where they'd lose some of it, Picacho refuses beforehand: on Outlook, nearly all mail received from others (its delivery and conversation headers would go); on Tuta, mail with both plain text and formatting.
  Gmail may keep one message for each Message-ID, and answer with the original instead of adding the copy: refused too.
  A copy Tuta hasn't filed within 20 seconds leaves the original where it is, to delete once the copy shows up.
  POP3 mail is rewritten on this computer only. Encrypted mail is refused (its attachments are inside the encryption, and removing them would mean keeping it decrypted), as are drafts (changed in the composer) and messages over 200 MB.
  A signed message loses its signature with them, since it would no longer match;
  Picacho says so afterwards.
- **Read Aloud** speaks with the system's voices only: it doesn't bring voices of its own, so the languages it reads in are those the system has voices for (others are read by the default voice).
  Pausing stops at the next word and goes on from there everywhere; on Linux, a Speech Dispatcher module that sends no word marks can't pause there, so after a moment the sentence is stopped instead and spoken again from the word it had got to.
- HTML email uses Blitz for CSS layouts, links, text selection, and disclosures.
  **HTML on/off** and **Remote blocked/allowed** controls above each message are saved per email.
  HTML is on and remote content is blocked by default; Settings → Reading changes the defaults for all accounts.
  Remote images, CSS and fonts only load when allowed. Scripts, forms, embedded frames and filesystem resources are disabled.
  Images the HTML shows from the message's own parts (`cid:`) are displayed, also with remote content blocked.
- **Remote content per sender.** While remote content is blocked, it can load for chosen senders: the arrow beside a message's **Remote images** switch offers **Always load remote content from** its sender's address, or from everyone at its domain (and the domains under it), and **Stop loading** for one already allowed.
  Settings → Reading → **Load remote content from** lists them, adds an address or domain typed there, and removes them.
  A message's own switch still decides for that message once used. The sender is matched by the From address, which anyone can write, so a forged sender would learn that the message was opened;
  nothing else is trusted because of it.
- **Text encoding.** A message whose sender labelled its text with the wrong character set (or none), so that it shows as mojibake, can be read in another: **Text Encoding…** in the email's right-click menu and the toolbar's ⋯ menu lists Unicode, Western, Central European, Cyrillic, Greek, Turkish, Hebrew, Arabic, Baltic, Vietnamese, Thai, Japanese, Chinese and Korean encodings, and **As the message says** goes back.
  The choice is kept for that message and applies to its text, its HTML and an unlabelled 8-bit Subject;
  attachments are left alone. It needs the message's source on this computer (downloaded when chosen), so messages too large to keep can't be read again this way.
- **Mail in several languages.** A message that carries the same text in several languages (multipart/multilingual, RFC 8255) shows only the version in your language, with that version's subject.
  Your language is the one Settings → General → Language chose, else your system's preferred languages in order; they needn't be languages Picacho is translated into.
  An original or a person's translation is preferred to a machine translation in the same language.
  Where none matches, the message's language-independent part is shown if it has text, else the first language the sender gave.
  The explanation such messages start with for other mail apps isn't shown.
  The files listed are the shown version's and the message's own; another version's files show when you read it in that language.
  **Language…** in the email's right-click menu and the toolbar's ⋯ menu lists the languages it comes in, each by its own name and marked "original", "translated" or "machine-translated" where the sender says, and reads it in the one you pick (the versions needn't say the same, so this is also how to compare them);
  **Your language** goes back. The choice is kept for that message.
  When your language changes (in Settings or your system's), mail kept on this computer is read again, so the list shows each message's subject and preview in the language it now opens in.
  Mail read ahead of time without its attachments is downloaded whole instead when it comes in several languages (IMAP, JMAP, Gmail);
  through Microsoft Graph and Exchange it shows as Exchange gives it, since they don't show the message's parts.
  A file inside a language version can be opened and saved, but not deleted or detached: it's inside a message of its own there.
- **Reports from mail servers** show as tables above the message's text, read from the message itself: delivery reports, SMTP TLS reports, DMARC aggregate reports, and feedback reports (ARF), which mailbox providers send through feedback loops when one of their users marks mail as spam, fraud or not spam, or when it fails a sender check.
  A DMARC aggregate report's card says who sent it and for which days, the domain's policy (in test mode where it says `t=y`, and for subdomains that don't exist where that differs), the totals, and each sending server's messages; DMARCbis reports (RFC 9990) and older ones (RFC 7489) both read.
  A feedback report's card says which kind it is and lists the reported message's From, To, Subject, date and Message ID, the sending server's address (with its port, where the report gives one, as from servers behind a shared address), when it arrived, the domains and links reported, and who reported it;
  a DMARC failure report (RFC 9991) also says which checks weren't aligned, the failed DKIM signature, the SPF record and what the receiver did with the message.
  A report of a failed DKIM signature says what went wrong (the text changed, the key was revoked, the signature doesn't verify) and whether the signature itself asked for reports (`r=y`, RFC 6651). Domain health shows where your domain asks for them.
- **Report Abuse…** (a message's menu → Sender) sends a report about spam or fraud to someone who can act on it.
  Picacho first checks who sent the message, which looks the sender's records up in DNS as **Check sender** does, then offers `abuse@` your own mail provider's domain and the domains that provably sent the message (a DKIM signature that verified, or a server SPF allows).
  The From line counts for nothing, so a forged sender is never reported; where nobody can be confirmed, nothing can be sent.
  The report is mail to a third party, from your address. It holds the whole message or, with **Headers only**, its headers without the text, and the details the dialog lists. Nothing is sent until you choose **Send Report**.
  If the domain belongs to the sender, the report tells them your address works.
  Senders can also name an address of their own for complaints (CFBL-Address, RFC 9477). It's offered as **The sender takes complaints here**, only where the message's DKIM signatures prove the sender put it there; several addresses each get a report.
  That report goes to the sender or the service that mails for them, so they learn that you complained and that your address works. By default it holds only the message's ID and the sender's own reference; you can add the headers or the whole message.
  Senders ignore such reports unless your mail provider signs what you send (DKIM), as most do.
  With the big free providers (Gmail, Outlook, iCloud…), moving mail to Spam is what tells them.
- **What the server says of a message** (RFC 9979's keywords, where the server sets them) shows in a line under it: **Verified by your mail provider** (`$istrusted`, mail the provider vouches for itself, never only for passing SPF, DKIM or DMARC), **Sent automatically for you** (`$autosent`: a vacation reply or rule's answer in Sent), **Came through a masked address** (`$maskedemail`), **Imported from another mailbox** (`$imported`), and **You asked to unsubscribe** (`$unsubscribed`, which Picacho sets on the sender's newest messages after an unsubscribe that didn't fail, so other apps remind you too).
  Where the server checked a message's one-click unsubscribe (`$canunsubscribe`) and its List-Unsubscribe has a web address, unsubscribing takes one click, as RFC 8058 offers.
  `$hasattachment` and `$hasnoattachment` decide the paperclip where the server sets them.
- **Brand logos (BIMI)**: **Check sender** in a message's details also looks for the sender's verified logo;
  with Settings → Privacy → **Check senders when messages open**, every message is checked as it opens (off by default: the lookups reach the sender's DNS, which can tell when the mail was opened).
  A logo shows in place of the initials, on the message's row and header, only when that message passed DMARC for its From domain, the domain enforces DMARC (quarantine or reject), and its BIMI record (`default._bimi`, never a selector the message names) has a Verified Mark or Common Mark Certificate from DigiCert, GlobalSign or SSL.com (Sectigo's are SSL.com's) that is current, for the domain and not revoked.
  The certificate's own logo is shown, never the one at the record's address, and only if it loads nothing outside itself.
  The details say which: a registered trademark (VMC) or a mark in use (CMC), or why there is none.
  Logos are rechecked weekly.
- **Senders' pictures**: a message's row and header, a conversation's messages, the Summary's Waiting for Replies and top senders, receipts, the contact panel and Relationships show, in this order, the sender's verified brand logo (BIMI, with a check mark badge), their photo, their domain's website icon (filling a rounded square on white, never with the badge: website icons aren't verified), or their initials.
  New-mail notifications on Linux, Windows and macOS show the picture too (not while **Hide mail outside Picacho** is on).
  Mail the receiving server found forged (its `Authentication-Results`: DMARC failed for the From domain, or Microsoft's compauth failed), and mail in Spam or marked spam by the server, shows initials, whatever is known of the address it claims.
  Settings → Privacy → Senders chooses where pictures come from: your own account's picture always shows for your own addresses.
  **Show contacts' photos** (on) uses the address books' photos, also those Outlook and Exchange keep beside their contacts.
  **Show pictures from your organization** (on) asks the directory of the account the mail came to, only about senders at the account's own domain: Microsoft 365 (after **Allow**, which asks Microsoft for the `User.ReadBasic.All` permission), Exchange 2013 or later, Google Workspace and LDAP directories set up under Contacts;
  and, for a Google account (after **Allow**), the people it wrote to. **Look up pictures on Gravatar** and **Look up pictures on Libravatar** (off) send the SHA-256 hash of each sender's address (Libravatar to the sender's domain's own server where it names one).
  **Show website icons** (on) shows the icon of each sender's registrable domain (`news.shop.com` → `shop.com`), never a mailbox provider's such as Gmail or Outlook.com.
  **Fetch icons through** chooses how: **DuckDuckGo** (the default: its icon service, `icons.duckduckgo.com`, asks the website, so the website never sees your address, though DuckDuckGo sees the domains), **Your own service** (an https address with `{domain}` where the domain goes, which may be on your own network;
  **Use** checks and saves it), or **Each website** (asked directly, its page's icons and its web app manifest's, so it can tell when its mail reached you).
  Changing it fetches the icons again. **Sender pictures → Clear** forgets them all.
  A message's right-click menu has **Refresh Sender's Picture** and **Hide Sender's Picture** (or **Show Sender's Picture**).
  Senders are looked up as new mail arrives and as their rows first show, through the account's network route, each shown as it's found;
  what was found (or that nothing was) is kept a week, contacts' photos are read again when the address book changes, a source that fails is left alone for 15 minutes (also across restarts), and turning a source off forgets its pictures.
