# Composing and sending

Composer, formatting, attachments, send options, signatures, replies, forwards, reminders.

- Compose, reply, reply all, forward, and file attachments. On a phone the message being written covers the screen; where the list sits beside the reader (a tablet, a large phone turned sideways) it takes the reader's place beside the list, and the button at the right of its bar covers the screen with it, and back (remembered until Picacho quits).
- **Dictate** (the composer's microphone button, ⌘⌥D / Ctrl+Alt+D, changeable in Settings → Keyboard Shortcuts): speak the message instead of typing it, with your system's speech recognition.
  On a Mac it starts macOS's own Dictation into the message (turn it on in System Settings → Keyboard → Dictation), which types as you speak.
  On iPhone and iPad, Android and Windows the footer says "Listening…" with the words being recognized, and each phrase is typed where the cursor is once you pause, spaced from what you wrote (no spaces in languages written without them), in plain and formatted messages alike, each an edit Undo takes back;
  the button or shortcut stops it, as do closing the message and ten minutes. iOS recognizes speech on the device only (a language it can't recognize itself says so rather than sending your voice to Apple);
  Android uses its on-device recognizer (Android 12 and later) or the system's, asked to stay on the device;
  Windows uses its own dictation, which needs **Online speech recognition** on in Settings → Privacy & security → Speech, as Win+H's voice typing does.
  The microphone and speech recognition are asked for the first time. The language is the message's spelling language where one is chosen, else the system's.
  Linux has no system speech recognition, so it has no Dictate button.
- **Voice notes** (the composer's waveform button, on Windows, macOS, Linux, Android and iOS;
  a phone asks for the microphone the first time): records from the default microphone while the footer shows the time and how loud it hears;
  **Stop and Attach** attaches it as an Ogg Opus file ("Voice note 2026-12-13 14.05.07.opus", about 240 KB a minute), and the trash button throws it away.
  A voice note sent with no text and no other file is marked as a voice message (RFC 3458), which some mail and phone systems show as one.
  A recording stops and attaches by itself at 5 minutes. Sending waits until it's attached.
  Recipients play it in any mail app that plays Opus; in Picacho it plays in the reader.
- Formatted messages are written as they will look: bold, italic, underline, strikethrough, code, headings, bulleted and numbered lists (Tab and Shift-Tab nest an item), quotes, links (⌘K/Ctrl+K asks for the address;
  a selected address links to itself), alignment and Clear formatting, from the toolbar or their shortcuts.
  Pictures pasted, dropped on the text or carried by pasted HTML show in the text where they go, in the line beside the words around them when they fit, and are sent inline with the message;
  ones shown in the text aren't listed with the attachments. Click a picture to select it, then drag the grip at its corner to resize it.
  Tables show as tables, their cells side by side. Words spelled wrong get a wavy underline: right-click one for spellings, **Learn spelling** or **Ignore spelling** (Settings → Composing → Check spelling turns this off).
  macOS and Windows use their own spellchecker in the languages set in the system;
  Linux uses the Hunspell dictionaries installed for LibreOffice or Firefox (none installed, nothing is underlined), and words learned are kept with Picacho's data.
  Plain text messages are checked too, once typing pauses (quoted lines aren't), with the same right-click menu.
  The footer's spelling button (✓ABC) picks the language a message is checked in: **Automatic** (the app's and the system's languages) or any language there is a dictionary for;
  the draft keeps the choice, on this computer and through the server's Drafts folder.
  On phones and tablets the keyboard checks spelling; a long press selects a word, its handles adjust the selection, and the menu offers Cut, Copy, Paste and Select all.
  Copying gives other apps the formatting, pictures included. ⌘⇧P/Ctrl+Shift+P previews the HTML that is sent.
  Rich Text off turns the message into plain text; on again with the text unchanged, its formatting comes back.
- Writing aids in the formatted composer: **tables** (the toolbar's table button: pick a size on its grid;
  inside a table it inserts and deletes rows and columns, widens, narrows or evens out columns, or deletes the table;
  drag the edge between two columns to resize them; Tab and Shift-Tab move between cells, Tab in the last cell adds a row, Enter starts a new line in the cell).
  **Text color, highlight, font and size** (the palette button). **Markdown shortcuts** as you type (Settings → Composing → Markdown shortcuts, on by default): "- ", "* " or "1.
  " start a list, "> " a quote, "#" to "######" and a space a heading, `**bold**`, `*italic*`, `` `code` `` and `~~struck~~` format when their closing marker is typed, and "---" or "```" then Enter make a rule or a code block; ⌘Z/Ctrl+Z right after puts the Markdown back as typed. **Slash commands**: "/" at a line's start or after a space opens a menu of headings, lists, a quote, a code block, a table, a divider, an emoji, today's date, the time, your snippets and your templates (inserted where the caret is), narrowed as you type; ↑/↓ and Enter or Tab choose, Escape closes. **Emoji** (the smiley in the footer, either kind of message): search by name, browse by category, recently used first. **Find and Replace** (⌘F/Ctrl+F, ⌘⇧F/Ctrl+H, or the toolbar's magnifier and the footer's **More** menu): matches are highlighted, Enter and Shift-Enter step through them, with Match case, Replace and Replace all (one undo step); plain messages highlight their matches too.
- **Code and math** (Settings → Composing → Code and math): code blocks in formatted messages are sent **colored by language** (on by default), in a box of the chosen **Code colors** (GitHub, Solarized, Ocean, Eighties or Mocha), as inline CSS every mail app keeps.
  The language is the one named after the ``` that starts a block (```` ```python ````, kept on the block when Enter turns the line into one) or in its HTML's `language-…` class;
  a block naming none is recognized from its text (Python, JavaScript, Rust, C, C++, C#, Java, Go, SQL, shell, HTML, XML, CSS, JSON, YAML, Ruby, PHP, diffs and more), and ```` ```text ```` asks for none. **Render LaTeX math** (off by default) sends equations as pictures: `$…$` and `\(…\)` in the text, `$$…$$` and `\[…\]` on lines of their own (or around lines of their own) and code blocks named `math`. A `$` counts as in Pandoc, so prices such as "$5 or $10" stay text, and `\$` is a dollar sign. Each picture is set in STIX Two Math on the device (nothing is sent anywhere to draw it), on white so it reads in dark modes too, with its LaTeX as its description, which mail apps show where pictures are blocked; the plain-text version keeps the LaTeX as written. Both happen only as a message is sent: the draft (and its copy in Drafts) keeps what was written, hand-written HTML (Edit HTML) goes as written, and quoted text goes as it came. The composer's **Preview** shows both as they'll be sent: equations drawn, and code colored (in the chosen colors, or a matching light or dark set where they wouldn't read on Picacho's own theme).
- **Send-time checks** (Settings → Composing → Sending): before a message goes, Picacho asks when it has no subject, mentions an attachment that isn't there, goes to anyone outside your organization (**Warn about recipients outside your organization**, off by default: addresses not at the **Organization domains** listed, or their subdomains;
  with none listed, not at the domain you send from, which is never a public service like Gmail), or is a reply (such as Reply All) going to many people (**Confirm replies to many people**: 5, 10 (the default), 20 or 50 or more, or Off;
  your own addresses don't count). Every reason is listed in one question, with Send (or Schedule) and Keep Editing.
- **Snippets** (Settings → Composing → Snippets): named bits of text, in Markdown, with the templates' placeholders, put where the cursor is from the "/" menu or the templates menu (either kind of message). **More** → **Save selection as snippet** keeps the selected text as one.
- **Pictures are made smaller as they're sent**: photos (JPEG, WebP, and PNGs over 1 MB) larger than the picture size are scaled down, their orientation applied and their metadata (such as where they were taken) left out.
  Settings → Composing → **Send pictures at** chooses Large (2048 px, the default), Medium (1280 px), Small (640 px) or Actual size;
  the **Pictures** chip under a message's attachments changes it for that message.
  The draft keeps the originals.
- **Mark Up** a picture before sending: the pencil on a picture attachment, or on the formatting toolbar with a picture in the text selected (PNG, JPEG, WebP, GIF, BMP, TIFF).
  Drag over it to **Redact** (black it out), **Highlight**, draw an **Arrow** or **Crop**;
  **Undo** takes the last mark back. **Done** writes the picture again with its marks in place of the draft's copy (a file of yours elsewhere stays as it was): redacted areas are black in the pixels themselves, and nothing of the original file is kept, so its metadata, the thumbnail cameras put in it and the other frames of an animation go too.
  JPEGs stay JPEGs and WebPs WebPs; other kinds become PNGs.
- **Remove picture details** (Settings → Composing → Sending, on by default): every JPEG, PNG and WebP goes without its metadata (where a photo was taken, the camera, comments, edit history) even when it isn't made smaller, its pixels untouched; a photo turned by its metadata is turned for good first. The draft keeps the originals.
- **Large attachments as links**: with cloud storage set up in Settings → Composing → **Large attachments** (Nextcloud: the server's address, your user name and an app password, kept in the system keychain, and how long links last;
  any WebDAV folder, with the address its files are seen at publicly; or the Google Drive of a Gmail account, or the OneDrive of an Outlook account using Microsoft Graph: **Connect** asks once, in the browser, for access on top of mail, only to the files Picacho puts there on Drive;
  links anyone with them can open, or, where an organization allows only that, its people;
  signing the account in again keeps that access; the Proton Drive of a Proton account, over its own sign-in, its files encrypted on this device and shared with public view-only links that end after 7 to 90 days or never;
  the Tuta Drive of a Tuta account, over its own sign-in, its files encrypted on this device and shared with public links whose key travels after the `#`, that end after 7 to 90 days or never and, with **Links need a password** on, open only with the **Link password** (kept in the system keychain;
  tell recipients it another way, as the message's sent notice reminds you); links open in Tuta's web app, and **Links sent** lists the files you shared (newest 50 shown) to **Copy link** again, change when it **Stops working after**, **Add password** or **Remove password** (either makes a new link, copied for you to send, and the old one stops working) or **Stop sharing**;
  Dropbox, connected once in the browser, with public view-only links that end after the days chosen where the Dropbox plan allows;
  an S3-compatible bucket (Amazon S3, Cloudflare R2, Backblaze B2, Wasabi, MinIO…: the endpoint, the bucket, the region where the endpoint doesn't say it, and an access key whose secret is kept in the keychain), with signed links that work for 1 to 7 days, or links under the bucket's public address that don't end;
  or, on a Mac, iPhone or iPad, iCloud Drive, where iCloud makes the links once it has uploaded the files to Picacho's folder there), a message too large for its outgoing server (refused by its `SIZE` before anything is sent, or larger than 25 MB through Proton, JMAP, Exchange or the Gmail and Microsoft APIs) goes again with its largest files uploaded to a folder of its own and listed with their links above the signature.
  **Check** tries the storage. Encrypted messages are never shared this way. The attachments bar says when a message is that large, and where its files will go.
- **Insert Available Times** (the footer's **More** → **Insert available times…**, or `/available` in the formatted editor's slash menu): writes your free times from the calendar where the cursor is, for someone to pick one: a line for each day ("Thu, Dec 10: 09:00 – 10:30, 14:00 – 17:00") under "Here are some times that work for me (Berlin, CET):", as a bulleted list in a formatted message.
  Choose the meeting's length (15 minutes to an hour and a half) and how far ahead (3, 7 or 14 days);
  times start at least an hour from now, within your working hours, and at most ten days are listed.
  **Also show times in** writes each time in their zone too ("09:00 – 10:00 (17:00 – 18:00 JST)", with the day where it's another there), prefilled with the calendar's second time zone.
  The list is written in the language chosen for outgoing mail. It's worked out on this device from your calendars, each read again first where it wasn't in the last ten minutes (one out of reach is used as last read);
  nothing about it is sent anywhere. Your booking links (Settings → Calendar → Booking links;
  hidden ones aside) are offered under the list: one pressed is inserted instead, its title linked to it (the title and address in a plain message).
- **Mail merge** (the footer's **More** → **Mail merge…**): choose a spreadsheet saved as CSV (comma, semicolon or tab separated, UTF-8 or Windows-1252);
  its columns become placeholders (`{first_name}` for "First Name"), shown as chips that put them where the caret is, beside the templates' own (`{name}`, `{email}`, `{my_name}`, `{date}`…).
  The addresses come from an "Email" column, else the column that holds addresses (click to use another).
  A preview steps through each row's message; **Send N messages** sends one to each row with an address, a moment apart, Cc and Bcc unused, the composer counting them;
  closing the composer doesn't stop them, and what's left is kept: quit Picacho and the rest go when it starts again (a message being sent as it stopped is named as possibly not sent, never sent twice).
  One merge goes at a time. All sent, the draft goes; otherwise it stays, saying which couldn't be sent and why.
- **Writing help** (the footer's ✨ button, or the slash menu, once Settings → Local AI → Writing help is on): proofread the selection or what you wrote, write notes out as a whole message, make it professional, friendly or concise, and in a reply suggest short replies, all on this device. See [Local AI](ai.md).
- Pasting copied rich text (from a browser or word processor) pastes plain text by default;
  a “Paste with formatting” button just after keeps its formatting (into a plain message, it becomes formatted).
  Pictures that live on the web are left out of what's pasted, as they could tell the sender who read the message.
  Settings → Composing → Paste with formatting swaps the default, offering “Paste without formatting” instead.
  The button goes once you keep typing. On iOS, formatting copied as RTF (Notes, Pages) or a web archive (Safari) works too.
- **Send Later**: the clock beside Send offers later today, tomorrow morning or afternoon, and Monday morning, or a typed time ("14:30", "tomorrow 9:00", "2026-11-20 9:00").
  The message waits in Drafts, which shows when it goes. Opening it shows the time with **Don't Send Later**, and it isn't sent while it is open.
  Scheduled messages go while Picacho is open: one whose time passed while it was closed goes within a minute of opening.
  If the server can't be reached, Picacho tries again every five minutes. If the server refuses the message, it stays in Drafts with the reason.
- **Other addresses** (Settings → account → Sending): addresses a mailbox also sends as, each with its own name and Reply-To, chosen in From under their mailbox.
  Each goes through the mailbox's outgoing server, if that server allows sending as the address, or through an outgoing server of its own.
  Picacho signs in there once to check before saving, and keeps its password in the system keychain.
  Replies to mail sent to one of these addresses are written from it. Copies of what they send go to the mailbox's Sent folder, including on Gmail and Outlook when the address uses its own server.
- **Shared and delegated mailboxes** (an other address's **Whose mailbox**: **Mine**, **Send As** or **Send on Behalf**): a shared mailbox, or someone else's, that Exchange, Microsoft 365 (also through Microsoft Graph or Exchange Web Services) or another server lets your mailbox send from.
  **Send As** puts the mailbox alone in From, as if it sent the message, and its own S/MIME certificate or OpenPGP key signs.
  **Send on Behalf** puts it in From and you in Sender, so recipients' apps show "you on behalf of" it;
  replies go to it, bounces come back to you, and your own certificate or key signs.
  In the composer's From menu they're listed under your mailbox after its own addresses, with a people icon and whose mailbox each is ("Shared mailbox · sent as it through you@…", "Delegated · you on behalf of it"), and From reads as recipients will see it.
  Replies to mail that came to such a mailbox are written from it. When the server refuses (Exchange's `SendAsDenied`, Graph's and EWS's `ErrorSendAsDenied`, Gmail's `Delegation denied`), sending says which permission to ask the mailbox's administrator for, with the server's own answer after it.
  **Keep sent copies in its Sent Items** (Microsoft 365 through Microsoft Graph, and Exchange Web Services accounts, for a shared mailbox sent through the account) keeps what you send as it in that mailbox's own Sent Items, where everyone sharing it sees it, rather than yours: Exchange Web Services saves it there directly;
  Microsoft 365 asks once in the browser for permission to send from shared mailboxes (Mail.Send.Shared and Mail.ReadWrite.Shared) when the switch is saved, and then sends from the mailbox itself, scheduled and large messages too.
  Where your account can't open that mailbox (only Send As was given, not access to the mailbox), the message goes from your own as before and sending says its copy is in your Sent Items.
  Exchange accounts also list the shared mailboxes Exchange lets you open (Settings → account → Sending → **Shared mailboxes**, **Find**;
  from Autodiscover, as Outlook adds them), each with **Add**, which opens the address form as Send As;
  whether you may send as one, Exchange says when you first do. Elsewhere (Microsoft 365 through Graph or IMAP, other servers) each is added by its address: neither Microsoft Graph nor IMAP tells a delegate which mailboxes it may send as.
- **Plus addresses** (`you+tag@example.com`): mail that came to a plus address of the account's address or one of its other addresses (in To or Cc, or by Bcc or through a list, as the message's Delivered-To says) is answered from that plus address, and so is your own mail sent from one;
  Edit as New keeps it too. Your plus addresses are never among a reply's recipients.
  In the composer, **+tag** beside From makes one in a click, named for whom the message is to (`shop` for `orders@mail.shop.co.uk`;
  at Gmail, Outlook.com and other mailbox providers, or at your own domain, their name), or a random one when there's nobody to name or when asked again (the refresh button);
  the tag can be changed in its field, and the × sends from the address itself again.
  A tag is letters, digits, `-`, `_` and `.`, up to 40; one that can't go is said before sending.
  From names the plus address, while the envelope keeps the mailbox's own address, so the outgoing server's checks of who may send as whom, your OpenPGP and S/MIME keys and bounces see that one.
  Aliases at forwarding services take no tag, and an address with a `+` of its own can't take one.
  Drafts keep their tag, also on the server's Drafts folder. Whether a mailbox may send from its plus addresses is its provider's choice.
  Where the outgoing server refuses one, nothing is sent: the composer comes back with the server's answer and From set to the address itself, so sending again sends from it.
  Replies from that address then go from the address itself, and **+tag** shows a warning, until a message from one of its plus addresses goes through again.
  Over JMAP, a sending identity for the plus address itself (or its whole domain) is used where the server has one.
  A shared or another's mailbox sent as (Send As, Send on Behalf) takes no tag.
- **Require encryption in transit** (Settings → account → Sending, off by default): messages are sent with `REQUIRETLS` (RFC 8689), so every server on the way must use verified TLS or bounce the message rather than pass it on in the clear.
  The outgoing server has to offer `REQUIRETLS`; if it doesn't, nothing is sent and Picacho says why.
  Before sending, Picacho checks each recipient's domain for an MTA-STS policy (RFC 8461) or DANE records (TLSA for its mail servers).
  The "Message sent" notice names any domain that publishes neither, because mail there will bounce.
- Automatic local draft saving and reopening; save on window close and quit. On IMAP accounts drafts sync with the server's Drafts folder: drafts written here are uploaded when a composer closes and with inbox checks (a new version replaces the old), drafts written in other apps appear here with their attachments, and a draft sent or deleted on one side goes from the other.
  A draft changed here since its last upload is never discarded.
- **Automatic Cc** and **Automatic Bcc** per sending address (Settings → account → Sending for the mailbox's own address, and in each other address's form): up to 20 comma-separated addresses each, put in the Cc or Bcc field of every new message, reply and forward written from that address, where they can be seen and taken out before sending.
  Addresses already among the recipients aren't added twice. Choosing another address in From takes out the previous address's automatic copies that are still there (not ones typed by hand or there before) and puts in the new one's;
  the draft remembers which they were, also after it is saved and reopened. Messages sent as a forwarding service's alias get none, so the mailbox behind the alias isn't named.
- A Reply-To per message (Reply-To in the composer, beside Cc and Bcc) and per mailbox (Settings → account → Sending), and optional read receipts (Disposition-Notification-To) and delivery receipts (SMTP DSN, where the server offers it) per mailbox;
  each message can ask otherwise from the composer's **More** menu (**Ask for a read receipt**, **Ask for delivery reports**), and a message set back to its mailbox's choice follows the mailbox again.
- **Expiry date** (composer → **More** → **Set expiry date…**): when the message stops being valid, chosen with Send Later's picker (end of today, of tomorrow, of the week, in a week, in a month, or any day and time).
  It goes out as the Expires header (RFC 10080), so recipients' apps may show the message as expired after that;
  nothing is deleted. A bar above the message says when, with **Change** and **Remove**. Proton's own expiration, which deletes the message, is apart (**Proton options**).
- **Security label**: where your organization offers labels ([managed deployment](managed.md)), a row above the recipients chooses one for the message; without any, there is no such row.
  A reply or forward starts with the original's label where it is offered. Otherwise, or when you choose another, the row says what the original's was.
  Mail a rule forwards, or that you redirect where it has to go as an attachment, keeps the original's label even where it isn't offered.
  Encrypted with its subject hidden, a message hides its label too. Proton and Tuta can't send labels: remove it, or send from another account.
- **Custom headers** (composer → **More** → **Add custom headers…**): headers of your own sent with the message, written one a line as `X-Name: value`.
  Only `X-` names are taken (not Picacho's own `X-Picacho-…`, `X-Priority` or `X-Auto-Response-Suppress`), at most 16, each name once, values without line breaks or tabs and up to 900 characters;
  non-ASCII values are encoded (RFC 2047). What can't be sent is explained under the editor and stops Send until fixed.
  The draft's copy on the server keeps them (and which headers are yours, in `X-Picacho-Options`), so another device opens them as left.
- **Edit HTML** (composer → **More**, for formatted messages): the message's HTML as text, sent as written — style sheets, tables and all — with pictures of the draft's own (`<img src="file:name">`, as dropped pictures are written) sent inline by Content-ID;
  scripts, frames, plugins, event handlers, `javascript:` addresses and refreshes are left out, and a `file:` picture the draft doesn't have goes as its alt text, so no file name leaves the computer.
  The preview shows no pictures from elsewhere. **Back to the formatted editor** reads the HTML as well as the editor can, which may simplify what it can't show.
  Drafts written this way open the same way on other devices (`X-Picacho-Format: html-source`).
- Signatures per mailbox and per sending address: Settings → Composing → Signature edits everyone's, one mailbox's, or one sending address's (a ✓ marks those with their own).
  Signatures can be written in Markdown or pasted as raw HTML (formatted messages send sanitized HTML, plain-text ones its text).
  Changing the **From** address in an open draft automatically swaps an unedited signature for the new sender's.
  **Signature in replies and forwards** puts it below what was written, above the quoted or forwarded message (the default), or at the very end, below it.
  **Signature separator** (on by default) starts it with the standard `-- ` line (RFC 3676), which lets mail apps tell it from the message and leave it out when quoting;
  off, the signature follows a blank line.
- **Write replies** (Settings → Composing): **Above the quote** (the default) or **Below the quote**, as many mailing lists ask.
  Below, a reply opens with the quoted message first and the cursor on a blank line after it;
  suggested replies and templates go there too, the signature goes at the end, and links to large attachments go after what was written.
  Forwards are always written above the forwarded message. Sending a reply to encrypted mail without encryption leaves out every quoted line and its introduction wherever they are, keeping what was written above, below and between them.
- **Recipient rules** (Settings → Composing → Recipient rules): a format, signature or encryption for particular people and domains, for everyone inside or outside the organization, or for everyone, each rule optionally only for one mailbox or sending address.
  Examples: plain text for `lists.kernel.org` (its subdomains too); a formal signature outside the organization and none inside (inside means the organization's domains in Sending, or your address's domain when none are set and it isn't a public mail service);
  **Always** encrypted, with OpenPGP, S/MIME or either, for `legal@example.com` or a whole domain.
  A rule for everyone from one sender gives that mailbox its own default format, signature or encryption.
  For each recipient the first rule (in the list's order; move rules up and down) that says something decides;
  a message to several follows them all: plain text if any rule asks for it, the first rule's own signature (else the usual one for anyone no rule leaves unsigned), encrypted if any rule requires it.
  The composer applies them as recipients and the sender change, shows what they did under the fields, and keeps a format you chose by hand (asking before sending if a rule wanted plain text).
  **When possible** encrypts once every recipient's key or certificate is here. **Always** is enforced: encryption can't be turned off, and the message isn't sent while a recipient's key is missing (OpenPGP keys are looked up first), expired or revoked, or while two rules require different kinds;
  sending says why, and nothing goes unencrypted. As it goes, the OpenPGP keys of those recipients are asked for again where their owners publish them (at most every six hours each), so a revocation or a renewal published since counts, and their S/MIME certificates are checked against their issuers' revocation lists (those added in Settings → Encryption, those fetched before, and the list each certificate names, fetched then;
  never OCSP, which would tell the issuer whom you're writing to). An issuer is found among the authorities trusted for S/MIME and the issuing certificates that signed mail from that person carried (kept for this).
  A certificate whose revocation can't be checked still goes, unless the rule's **Only when revocation can be checked** is on.
  This holds for scheduled messages (a key that expires before the time stops it, and the composer warns when scheduling), the Outbox, automatic replies and forwards.
  Invitations and their answers, and read receipts, go encrypted to those people (a guest who can't be encrypted to stops the invitation before it goes to anyone);
  a redirect goes attached to an encrypted message instead (a message that is itself encrypted is redirected as it is);
  and drafts to them reach the server's Drafts folder only sealed to your own key.
  A draft keeps what you chose by hand (its format, encryption) and what the rules changed, also on other devices running Picacho, so reopening it applies the rules again to the rest, and its signature, where unchanged, follows them;
  a draft from before rules or from another app keeps its format. Up to 500 rules, 500 addresses and domains each.
- **Templates**: the composer's Templates button inserts one (filling in placeholders such as `{name}`, `{first_name}`, `{last_name}`, `{email}`, `{my_name}`, `{date}`, `{time}`, `{weekday}` and `{subject}`, setting the subject where empty and inserting text where the reply is written: at the top, or below the quote), or saves the message being written as one;
  Settings → Composing lists, adds and removes them.
- **Tuta templates and knowledge base** (Settings → the account → Tuta templates, for a Tuta account;
  **Show** reads them): your Tuta template groups (yours, and those shared with you, marked so) with their templates (a title, a shortcut and a text in each of its languages) and knowledge base entries (a title, keywords and a description).
  **New template**, **New knowledge base entry**, **Edit** and **Remove** change them at Tuta (not in groups shared with you to read only);
  a template is edited a language at a time (**Show this language** opens another;
  saving it with empty text takes that language out). **Add group** makes a template group (a Tuta plan with templates is needed), **Rename** renames yours, and **Remove** deletes yours or leaves one shared with you.
  **Share** beside a group that's yours (or shared with you with **Read, write & share**) lists who has it and who was invited and hasn't answered, each with **Read**, **Read & write** or **Read, write & share** to change their access and **Remove**;
  type a Tuta address and choose an access to invite someone. **Invitations to template groups** lists groups other Tuta users shared with you: **Accept** adds one, **Decline** turns it down.
  In the composer, mail from that account lists them in the Templates menu (**Tuta templates**, then **Knowledge base**) and the "/" menu (found by title, shortcut or keywords): a template in the language Picacho shows, else English, else its first, an entry's description;
  formatted mail gets their formatting, plain mail their text. They're read again once a day with the inbox's check, after a change in Tuta's apps when Picacho follows the account's changes, and after each change made here.
- **Reply to List** (⌘⌥P / Ctrl+Alt+P, the Message menu, a message's menu, the reader's toolbar and the buttons under the message, the message window, and the Reply menu on phones and tablets) answers the mailing list a message came through, at the address its List-Post header gives (RFC 2369 §3.4): only the list (its members get the reply from there), in the thread, with the subject, quote and signature a reply has and from the address of yours the message came to.
  It shows only for mail from a list that takes posts by email; a list whose List-Post is `NO` or a web page has none, and asking for it there says so.
  The list's address is checked before it is used: up to four addresses, no line breaks, and the link's own subject or body ignored.
  A message's details (the recipients line under its header) show the list too: its List-Id, **Reply to list**, and its **Help**, **Subscribe**, **Post**, **Owner** and **Archive** addresses (RFC 2369), marked "(email)" or "(web)" where a list gives both.
  An email address writes a new message in Picacho; a web address opens as the email's own links do (cleaned of tracking where set, and on phones after the link warning);
  right-click copies one. Only `mailto:`, `https:`, `http:`, `ftp:`, `news:` and `nntp:` addresses are kept, at most 16 per message, each up to 2 KB.
  A message an archive keeps (its Archived-At header, RFC 5064, or the older X-Archived-At) gets **View in archive** there too, list or not, which opens that message's copy in the archive.
  Only `https:` and `http:` addresses are kept; the first one is used, since a list that passes mail on to a smaller list puts its own on top.
  Picacho never opens it by itself.
- **Forward** carries the original's attachments; **Forward as Attachment** attaches the message itself (message/rfc822).
  **Redirect…** (⌘⌥E / Ctrl+Alt+E, the message's menu, the Message menu, or a toolbar button) sends the message on as it is: it stays from its original sender, with its subject, text, attachments and headers unchanged, and Resent- fields (RFC 5322 §3.6.6) say you sent it on, to whom and when;
  replies go to the original sender. It goes from the address of yours it was sent to, after the composer's Undo delay, through SMTP (the account's server, or that address's own) or JMAP (with an envelope naming only the new recipients);
  the Return-Path its delivery added and any Bcc are left out, and no copy is kept in Sent.
  Up to 50 addresses. Accounts that send through Gmail's or Microsoft's API, Exchange Web Services or Proton's API can't redirect (those services take recipients from the message's own headers), so there the message is sent as an attachment of a new message instead.
  An encrypted message stays encrypted to you, so its new recipients can't read it;
  the dialog warns of both. **Edit as New Message** (⌘⇧E / Ctrl+Shift+E, the message's menu, or a toolbar button added in Settings → Appearance → Toolbars) opens a received or sent message as a new draft: its To, Cc and subject, its text (formatted as it was, with its inline pictures) and its attachments, answering nothing and in no thread.
  Your own mail goes again from the address it came from (and keeps its Bcc and Reply-To);
  someone else's goes from the address of yours it was sent to, without the sender's Reply-To or Bcc.
  Encrypted mail opens as a draft that is encrypted too. Messages up to 200 MB download on opening, in 8 MB pieces that resume after an interruption (background downloads stay at 25 MB);
  larger ones show their text, read part by part (BODYSTRUCTURE, BINARY where offered), and each attachment downloads when saved.
  Outgoing messages are limited to the SMTP server's advertised `SIZE` (25 MB where it doesn't say), checked before anything is sent (with cloud storage set up, files too large go as links instead);
  attachments go with their type (image/png, application/pdf…).
- **Send Patches…** (the command palette) sends a Git patch series as `git send-email` does.
  **Choose Patch Files…** reads the files `git format-patch` wrote (in the order of their names;
  its `0000-cover-letter.patch` becomes the cover letter); on a computer, **Choose Repository…** and a range in **Commits** (`origin/main..`, `-3`, anything `git format-patch` takes) run Git there instead, which has to be installed.
  The addresses Git put in the patches (`format.to`, `--cc`) fill To and Cc where nothing is typed.
  **Prefix** and **Version** number the subjects as Git does (`[PATCH v2 01/12]`);
  **Cover Letter** (on for more than one patch) sends a `0/N` message first, its text started with the short log and diffstat.
  Each patch goes as a message of its own, exactly as written (plain text, not wrapped or reflowed, so `git am` applies it), every one threaded under the first;
  with a message open when the dialog opens, **In reply to** threads the whole series under it (a previous version's cover letter, say), its people in To and Cc.
  A patch by someone else starts with their `From:` line, so `git am` keeps them as its author.
  Send closes the dialog and waits out the Undo delay (Settings → Composing), as a message does;
  a series still waiting when Picacho quits goes then. Messages go one after another from the account in use, and sending stops at the first that fails, saying how many went;
  **Send the Other N** in the dialog then sends the rest as they were made, threaded with those that went (choosing other patches starts over).
  Proton and Tuta may send a message with a Message-ID of their own: Picacho asks them which one the first message went with, and the rest answer that.
  With a key or certificate of yours (Settings → Encryption), **Sign Each Patch** signs every message with OpenPGP (PGP/MIME) or, without an OpenPGP key, S/MIME: the signature is a detached attachment `git am` reads past, though it doesn't check it.
  Patches are never sent as inline PGP, whose clearsigning escapes lines starting with `-` and breaks the diff (a signed series too large for Microsoft 365 to take whole fails rather than going inline).
  Recipient rules and policies that require encryption still apply; recipients then decrypt before `git am`.
- Send Later sends while Picacho is open or running in the background (Settings → General → keep running once the windows close: on by default;
  on Android, the mail service). With Settings → account → Sending → **Let the server send scheduled messages**, servers that can hold a message (SMTP FUTURERELEASE, JMAP HOLDUNTIL, Exchange, Microsoft 365, Proton, and Tuta on plans with scheduled mail) send it at its time even with the computer off.
- **Remind me if no reply** (the composer's hourglass, before sending; or **Remind Me If No Reply…** in a sent message's menu and the reader's hourglass in Sent) waits on a reply to the message: in a day, 2 or 3 days, a week or two weeks after it goes (a scheduled message counts from when it goes), or at a chosen time.
  If nobody replies by then, Picacho reminds you once (a notice, or a notification while the window isn't in front or Picacho runs in the background), and the message's banner offers **Follow Up** (Reply All to your own message, which answers its recipients), **Remind Me Again** and **Stop Waiting**.
  A reply ends the wait by itself, before or after the reminder: a message of the account naming yours in References or In-Reply-To, or in the same server conversation (Gmail, Microsoft, JMAP, OBJECTID's thread ids), not sent from one of the account's addresses, and not an automatic reply or delivery report (told by its Auto-Submitted, X-Autoreply, X-Autorespond or Precedence header where read, else by its sender or a subject such as "Automatic reply", "Abwesenheitsnotiz" or "Réponse automatique").
  Replies are found among downloaded mail as it comes in; before reminding, the server is asked too (an IMAP server searches its inbox and archive;
  Gmail, Microsoft and Exchange list the conversation; a JMAP server finds the mail naming yours;
  Proton's conversation is read from All Mail), so a reply not downloaded yet, or filed elsewhere by a rule, still counts.
  When the server can't be asked (the account busy, or offline), the reminder waits for it, up to half an hour.
  Exchange's out-of-office replies and reports are told by their message class, Proton's by its automatic flag.
  A message sent through Gmail's, Microsoft's or Exchange's API that the service files under another Message-ID is matched to its copy in Sent (same subject, sent at the same moment).
  **Waiting For** shows under an account (and All Accounts) while it waits on something, with how many are overdue;
  it lists that sent mail, newest first, an hourglass marking each (red once overdue).
  What's waited on is shared with Picacho on your other computers: waits set or stopped on one are set or stopped on the others, and a reminder given on one isn't given again on another.
  Where the IMAP server offers METADATA it is a private annotation on the inbox; everywhere else (Gmail and Microsoft APIs, Exchange, JMAP, Proton, IMAP without METADATA) it is a read message titled "Picacho: follow-up reminders" in a Picacho folder, made the first time there is something to keep and replaced as the list changes.
  Deleting that message makes your other computers forget the reminders not yet shared again.
  An account waiting on nothing is looked at once a day, only to notice another computer starting to.
