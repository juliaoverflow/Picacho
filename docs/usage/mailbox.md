# Folders, message list, search and organizing

Sidebar, folders, list, filters, search, Search Everything, conversations, junk, archiving, Local Folders, notes and their links, snooze.

- A sidebar listing every account as a collapsible group with its standard mailboxes and server folders (nested beneath the inbox). It collapses to an icon rail with ⌃⌘S.
- **All Mail** under each account lists every message in the account at once: the inbox, sent, archive, spam, trash and the account's own server folders (drafts aside), newest first, with each message listed once even when it is in several folders (Gmail's labels).
  Refreshing it checks each of those folders; on Gmail, its own All Mail plus Spam and Trash.
  Moving a message there keeps it in the list. With more than one account, **All Accounts** (formerly All Mail;
  Settings → General → Mailboxes) lists every account's mailboxes together at the top of the sidebar, its All Mail included.
- On IMAP accounts, server folders are made and renamed the way the sidebar's own folders are: right-click the inbox for **New Folder**, or one of your own server folders for **Rename…**, **New Folder Inside** and **Delete Folder…**.
  A new folder appears in place as "New Folder" with its name selected; names are edited in place (double-click a folder to rename it), Enter or clicking away saves, and Escape keeps the name (a new folder is still made).
  A new folder goes at the end of its folder (or of the list) and stays there, and a renamed one keeps its place, as with top folders;
  folders made in other apps follow, by name. Changes are made on the server, and the sidebar shows the new name meanwhile;
  renaming a folder downloads its mail again under the new name. Deleting a server folder asks first, since it deletes the folder's mail on the server.
- On JMAP and Tuta accounts, a server folder's menu also has **Move Folder To…**, which offers **Top Level** and the account's folders that can hold folders (not the folder itself or the folders inside it).
  A Tuta folder stays in its own mailbox: one in a mailbox shared with you moves among that mailbox's folders, and **Top Level** puts it at that mailbox's top.
  The moved folder takes its subfolders, mail, favorites, virtual folders and cleanup rules with it, and nothing is downloaded again.
- On IMAP and JMAP accounts, a server folder's menu has a **Subscribed** check, which subscribes or unsubscribes the folder on the server, for every app (IMAP's SUBSCRIBE and UNSUBSCRIBE).
  Folders you aren't subscribed to show fainter in the sidebar. Settings → account → **Folder subscriptions** → **Show** reads the subscriptions from the server and lists every folder with a switch.
  **Only subscribed folders** leaves unsubscribed folders out of the sidebar and the Move to Folder pickers (on IMAP, out of All Mail's checks and searches too).
  If no folder is subscribed, all of them are shown. A folder that isn't subscribed but holds one that is stays listed, to hold it, where the IMAP server says so (LIST-EXTENDED's RECURSIVEMATCH).
  A folder that's open stays listed. On an IMAP server that keeps some mailboxes on other servers (MAILBOX-REFERRALS), those are listed too;
  opening one names the server it's on. Offline, a change shows at once and reaches the server with the next connection.
  An IMAP server without LIST-EXTENDED doesn't say which folders are subscribed when it lists them, so there the check shows subscribed until Settings has read the subscriptions or a change was made.
- Right-click menus for accounts, mailboxes, and messages.
  A message's menu keeps opening, replying, marking, archiving, moving to Trash and Select at the top, and puts the rest in submenus marked with a chevron:
  **Forward & Redirect** (Forward as Attachment, Redirect…, Edit as New Message),
  **Move** (the other mailboxes, Spam, Tuta's reports, Move and Copy to Folder…, Move to Category…, local folders),
  **Conversation** (Show Whole Conversation, Mute, Watch, Split, Merge),
  **Sender** (searches by sender or Reply-To, Select All From Sender, VIPs, the Screener, Block, the sender's picture),
  **Add To** (Tasks, Extract Action Items, Block Out Time, Notes, extensions)
  and **More** (Summarize, Catch Me Up, Read Aloud, printing and PDFs, Detach and Delete Attachments).
  A submenu with one entry shows that entry instead; an empty one isn't shown.
  From Archive, Spam or Trash the top entry is **Move to Inbox** instead of **Archive**.
  A selection's menu has **Move** too, and **Merge Conversations** when the selected messages are in several conversations of one account.
- **Delete Permanently…** for messages in Trash or Spam (one or a selection), and **Empty Trash…**/**Empty Spam…** on those mailboxes; both ask first. Only the named messages are removed (`UID EXPUNGE`); on servers without UIDPLUS, nothing is changed while another app has left messages marked for deletion there.
- **Labels…** in a message's (or a selection's) menu: IMAP keywords, or Gmail's labels.
  Labels in use are listed, checked where set; **New Label…** adds one. Labels show under the reader's subject, where they can be removed or clicked to find mail with them (`label:`).
  Keyword servers only take one-word labels, and only where the folder keeps new keywords.
  **Label colors** (Settings → Rules & Layout → Labels, **Label Colors…** at the end of the label menu, or right-click a label under the reader's subject): any label can be given one of twelve colors or one typed as hex (`#3e63dd`, `#f80`).
  Labels are colored by name in every account, without regard to case (Gmail's as shown, decoded);
  Thunderbird's tags (`$label1` to `$label5`) come colored as in Thunderbird and are shown by their names (Important, Work, Personal, To Do, Later).
  Rows of messages with a colored label are tinted with its color and striped with it down their left edge (**Color rows by label**);
  a message with several colored labels takes the color of the first in Settings' list, whose order the arrows change.
  Rows show their labels as chips after the subject, colored ones first (**Show labels in the message list**;
  the table has a **Labels** column instead), the label menu shows each label's color, and screen readers hear a row's labels.
  Settings also offers the labels found in your mail to color. Colors are kept on this computer (up to 200 labels) and shared by Settings Sync with Rules & Layout.
- Multi-select with the list's Select button, ⌘-click, ⇧-click, ⌘A, the avatar checkboxes, or a message's right-click menu (Select, Select All From Sender), with a bulk toolbar for read/unread, star, archive, spam, and trash. While several messages are selected, the reader pane summarizes them and offers the same actions; ⌘⇧U and ⌘⇧S mark or star the whole selection.
- **Quick Filter bar** (the list header's filter-lines button, View → Quick Filter Bar, the filter menu's **Show Quick Filter Bar**, or ⌘⇧K/Ctrl+Shift+K): a bar above the message list with one-click toggles for **Unread**, **Starred**, **Contacts** (senders in your address book), **Attachments** and **Tags** (mail with any tag or label).
  Toggles combine: Unread and Starred lists the unread starred mail. With Tags on, a row offers the listed mail's tags (the 40 most used, with their colors);
  picking some keeps mail with any of them. Its field filters the list as you type: every word (or "quoted phrase") must be found in one of the scopes shown under it once something is typed, **Sender**, **Recipients** (To and Cc), **Subject** and **Body**, each turned on or off;
  Body looks at the text of downloaded mail through the local full-text index, and at the preview otherwise.
  Escape empties the field, and again leaves it. **Clear** turns everything off; so does hiding the bar.
  The pin keeps the filters when another mailbox opens; unpinned, each mailbox opens unfiltered.
  Whether the bar is shown, pinned, and its scopes are kept for the next start; each tab keeps its own filters.
  With the bar hidden, a chip in the header names what's filtered and clears it. On phones the toggles are the chips under the title.
  The View menu's **Unread**, **Starred** and **Has Attachments** show only that filter, and **All Messages** turns them all off.
- A filter menu with the Quick Filter's toggles (each on or off, **All Messages** turning them off), and the list's order: **Newest First** or **Oldest First**, or, from **Sort By…**, by **Sender**, **Recipient** (the first one's name), **Subject** (without its "Re:" and "Fwd:"), **Size**, **Unread**, **Starred**, **Attachments** or **Priority** (as the sender marked it: X-Priority, Importance or Priority headers, Exchange's and Microsoft's importance), each either way round (A to Z or Z to A, largest or smallest first, unread or read first…).
  Messages that tie stay newest first; those with nothing to sort by (no sender, no subject) and rows not listed yet go last.
  The open message keeps its place while sorted by unread. A chip in the list's header names any order but newest first, and clicking it puts newest first back;
  on phones the **Sort** chip opens the same choices. The order is kept (the `sort` setting, shared by Settings Sync) and applies to every mailbox and search.
  Sorted by **Sender** or **Recipient**, one folder of an IMAP account whose server sorts by the names shown (SORT=DISPLAY, RFC 5957), or of a JMAP account whose server sorts so (its `emailQuerySortOptions`: Email/query's `sort` by `from` or `to`), is listed in the server's order, as other mail apps on the account list it (the chip's tooltip says so);
  by **Subject** or **Size**, the server's order (SORT) is used while the folder has mail not listed yet.
  The server's order places every message of the folder, rows not listed yet too, which fill in as they're scrolled to;
  mail without a sender or subject still goes last, and mail that came since follows, ordered here, until the server is asked again (at most every 30 seconds).
  Where the server keeps sorts current (CONTEXT=SORT, RFC 5267), a connection of its own waits for its changes while the list shows its order, and mail that comes or goes takes its place at once.
  Elsewhere, and on other servers, Picacho orders the list itself.
- Star, read, and move changes apply instantly and roll back if the server rejects them.
- **Star Color** (a starred message's menu, on IMAP but Gmail, JMAP and Pinal Mail's zero-access accounts): **Standard**, **Orange**, **Yellow**, **Green**, **Blue**, **Purple** or **Gray**, kept as RFC 9979's `$MailFlagBit` keywords, so Apple Mail and other apps show the same flag colors (Standard is the one they show as red).
  The star takes the color, and a screen reader says it. Unstarring clears the color.
- Mail the server marks `$new` (woken from a server's snooze, RFC 9979) stands out in the list as unread mail does until opened, and mail it marks `$notify` is announced as a watched conversation's is;
  opening a message takes both marks off.
- Background download of full messages into the local cache, with progress at the bottom of the sidebar (a ring when collapsed).
- Search and unread filtering within the currently loaded mailbox. Every word must match unless `OR` joins them.
  With Local AI's **Search by meaning** on, mail close in meaning to the words is listed too (see [Local AI](ai.md)).
  Search terms: `from:` (sender name or address), `reply-to:`, `to:` (To or Cc), `cc:`, `bcc:` (blind-copied recipients, which only your own copies in Sent and Drafts name), `subject:`, `body:` (words in the message's text, not its subject or people: in the local full-text index's text, or the preview for mail not downloaded), `filename:` (an attachment's file name or type, `filename:pdf`, `filename:"report 2026.xlsx"`;
  `attachment:` too; known once a message is downloaded), `is:unread`, `is:read`, `is:starred`, `is:unstarred`, `has:attachment`, `is:expired` (past the date its sender gave in its Expires header), `has:voice-message`, `has:fax`, `has:pager` and `has:multimedia` (as their sender marked them);
  dates and sizes: `newer:7d` / `older:1y` (hours, days, weeks, months, years), `after:2026-03-01` (that day included;
  `since:` too) and `before:2026-04-01` (that day left out), also with `/`, a month (`2026-03`), a year, `today` or `yesterday`, and `on:2026-03-05` for one day (or month, or year), all by this computer's time zone;
  `saved-after:`, `saved-before:` and `saved:` the same by when the message was put in its folder, where the server says (IMAP's SAVEDATE, searched on the server with SAVEDSINCE and SAVEDBEFORE), else by when it arrived;
  `larger:5M`, `smaller:200K` (K, M, G; `size:5M` is `larger:` as in Gmail, `size:<1M` and `size:>=2M` compare either way);
  where it is: `folder:` / `in:` (a standard folder, `in:sent`, `in:spam`, `in:trash`, `in:anywhere`, or a server folder or label by its name or its last part, `folder:Projects/2024` or `folder:2024`) and `account:` (an account's address, name or nickname, any part of them).
  A leading `-` (or `NOT`) excludes (`-from:noreply`) and quotes keep spaces (`from:"Ana López"`).
  `OR` (in capitals) or `|` matches either side, binding tighter than the space between terms as in Gmail (`report from:ana OR from:bo` is `report (from:ana OR from:bo)`);
  parentheses group (`(from:ana OR from:bo) -is:read`, `-(category:social OR category:promotions)`), and a field before them applies to every word inside (`from:(ana OR bo)`, `subject:(weekly report)`).
  `AND` may be written and changes nothing; lowercase `or` and `and` are words. A search keeps its first 128 terms, nested at most 16 deep.
  In All Accounts' mailboxes, `account:` also leaves the other accounts' servers out of searching mail not downloaded.
  A search naming another folder than the one listed (`in:sent` typed in the Inbox, `folder:Receipts`) offers **Search in Sent** under the field, and Return goes there too, keeping the search, before asking the server.
  A message's right-click menu searches for its sender or its Reply-To address, and **Show Whole Conversation** finds its conversation as its server keeps it, wherever its messages are filed: the account's All Mail, searched here and on the server for `thread:…` (IMAP servers with OBJECTID by THREADID, Gmail by X-GM-THRID, JMAP servers' threads, Gmail's API, Microsoft 365, Exchange and Tuta conversations);
  messages not downloaded yet are listed. Opening a message completes its conversation in the reader the same way, from Inbox, Sent, Archive and the folders some of the conversation is already listed in (or every folder, where the server searches them all in one command;
  Gmail's All Mail). Reply-To and Cc come with the list headers of mail synced from now on;
  older cached mail has them once downloaded in full.
- **Conversations in the reader** list the open message's earlier messages above it and later ones below, oldest first;
  **Tree** beside the conversation's heading (or Settings → Reading → **Show conversations as a tree**, kept on this computer) lists the whole conversation above the message instead, each reply indented under the one it answers (by In-Reply-To and References;
  a reply whose parent isn't downloaded hangs from its nearest ancestor that is, and one that names none of the conversation's messages, joined by subject or the server's thread, starts a branch of its own), the open message marked.
  Beyond six levels replies line up at the deepest, their depth shown. A conversation of more than ten messages shows its first message, the way to the open one and the open one's replies, with **N more messages** for the rest.
  With **Group by Conversation** in the list, conversation rows show a chevron that opens them into their messages in reply order, indented, and closes them again;
  open conversations stay open after Picacho restarts (kept on this computer, up to 512, the one opened longest ago closing first).
- **Patches**: a plain-text message holding a unified diff (`git format-patch`, `git send-email`, `diff -u`) shows it colored: a title per file (its path, lines added and removed), added and removed lines on green and red with their old and new line numbers, hunk headers, diffstats, and the hunks a review quotes (`> +x`), trimmed and with comments between.
  A removed line followed by the added line replacing it has its changed words marked;
  merges' combined diffs (`diff --cc`) color each parent's column of signs, and mark a line one parent's side removed against the line added over that side.
  Diff lines select and copy as text does, without their line numbers. Each hunk's **Quote in Reply** (also in a message window) answers with just that hunk and its file's header quoted, the cursor under it;
  with a reply open it adds the hunk there, so a review answers hunk after hunk. **Copy** copies the hunk.
  Characters that reorder text are shown as their codes (⟨U+202E⟩) with a warning.
  Long patches show 800 lines until opened, and at most 5,000 colored. Find in Message keeps the diff's colors while it searches (without line numbers, so a number is found in the text alone).
- **Group by Conversation** (the filter menu, View menu, ⌘⇧T): each conversation shows as one row, its newest message, with how many messages it holds.
  A row's conversation is gathered as the reader gathers it when the row is opened (the server's thread id, References, or a reply's subject), and the count is what the reader shows.
  Where that grouping goes wrong, a message's menu fixes it by hand: **Split from Conversation** puts the message, and the replies to it, in a conversation of their own (two unrelated alerts that share a subject, or that a server such as Gmail threads together by subject), and with several messages selected **Merge Conversations** puts their conversations together (a reply whose mail app dropped In-Reply-To or changed the subject).
  Later replies to a message split or merged follow it. **Group Automatically Again** undoes either for that conversation.
  These are kept on this computer only (by each message's Message-ID, so every copy of it under other folders or labels goes too) and change how the list, the reader, muting and watching, and summaries group mail;
  servers and other mail apps group as they always did. **Comfortable Rows** and **Compact Rows** (sender and subject only) change the list's density;
  **Table with Columns** (desktop) shows a row per message across columns (Select, Star, Unread, Attachments, Priority, From, To, Subject, Labels, Date, Size, Account, Folder): click a header to sort by its column and again to reverse it, drag a header onto another to move it, drag its edge to resize it, and right-click the headers (or choose **Columns…** in the filter menu) to show, hide, move or reset columns.
  The subject takes the room left over; when the columns are wider than the list, the table scrolls sideways.
  And **Reader Below List** puts the reader under the list on wide windows (also in Settings → Rules & Layout).
- **Pin to Top**, **Mute Conversation** and **Watch Conversation** in a message's menu.
  Pin to Top (with a selection, the selected messages) keeps a message anchored above newer mail in its folder, apart from its star: a folder keeps up to five pinned (Settings → Rules & Layout → **Pinned messages per folder**, 2 to 5), and pinning one more says so instead, counting what the server has pinned in that folder (IMAP, JMAP, Microsoft 365 and Exchange), also mail too old to be on this computer;
  a folder pinned past that elsewhere shows only that many on top, the rest where their dates put them, marked.
  In a list grouped by conversation, a conversation holding a pinned message is anchored.
  A pin belongs to its folder: moving the message unpins it (Undo pins it again), and pinned mail stays on this computer past the account's sync window.
  Pins sync where the server can keep them, so other devices and mail apps see them: the `$Pinned` keyword over IMAP (per mailbox, where the mailbox takes new keywords) and on Pinal Mail's zero-access mail, `$pinned` over JMAP, and Outlook's own pin for Microsoft 365, Outlook.com (Microsoft's API) and Exchange accounts (pins made in Outlook show here too).
  Gmail through Gmail's API, Proton Mail, and IMAP mailboxes that refuse new keywords or are read-only have nowhere to keep a pin: Picacho keeps it, by the message's Message-ID and folder, and shares it with your other computers and phones through the account's own server, as notes on messages are (a private annotation on IMAP servers with METADATA, otherwise a note in the Picacho folder), so they show the same pins.
  POP3 has no server to share through, so its pins stay on this computer. New mail in a muted conversation is marked read and not announced, and what's there is marked read at once.
  A watched conversation is the inverse: its rows are highlighted (an accent stripe down the left edge and a ringing bell beside the subject) and its new mail is always announced, as a VIP's is, whatever the notification mode, silent categories, the Screener or silencing rules say (quiet hours hold it back unless VIPs break through;
  a pause, a quiet workspace, blocked senders and junk still win). A conversation is muted or watched, never both: choosing one undoes the other.
  On IMAP (not Gmail), JMAP and Pinal Mail's zero-access accounts, muting and watching are also kept on the server as the `$muted` and `$followed` keywords on the conversation's messages (RFC 9979), and new mail arriving in it gets them too, so other mail apps and your other devices see it.
  A conversation another app muted or followed that way is muted or watched here; followed wins where it has both, and unmuting here takes `$muted` off every message of it this computer knows.
  Once the server shows the keyword, unmuting or unwatching the conversation in another app undoes it here too.
  Where a folder can't keep new keywords, the mute or watch stays on this computer, and reading the folder again doesn't drop it.
- Drag messages (one, or a selection) from the list onto a sidebar mailbox or server folder to move them there — within the same account or into another account (keeping read, starred and answered marks); onto Starred to star them; onto All Mail to archive them; or onto Drafts to start new drafts from them.
- **Tabs** (desktop): keep several mailboxes and searches open at once. With one tab, the title bar shows only a **+** button (⌘T/Ctrl+T, **Mailbox → New Tab**), which opens the open mailbox afresh in a new tab;
  with several, the title bar shows a row of tabs, each named for its mailbox (and its account, when the tabs show more than one) or for its search, with the mailbox's unread count.
  Each tab keeps its mailbox (or Subscriptions, or Waiting For), its search, its Quick Filter, the inbox category and the open message, and shows them again when chosen.
  A search of the server stays with its tab: switching back lists what the server found again without asking it, and after a restart the server is asked again.
  **Search All Mail on This Computer**'s results stay results in their tab (closing the search still returns to the mailbox they were opened from).
  **Open in New Tab** in a sidebar mailbox's menu, ⌘/Ctrl-click or a middle-click on it opens that mailbox in a new tab.
  A message's **Open in New Tab** (its right-click menu, or a middle-click on its row) opens a new tab showing what the open one shows, with that message open.
  Close a tab with its ×, a middle-click, its menu (**Close Tab**, **Close Other Tabs**) or ⌘⇧W/Ctrl+Shift+W;
  Ctrl+Tab and Ctrl+Shift+Tab move between tabs; drag a tab onto another to move it there.
  Where the tabs don't fit, the row scrolls sideways (the mouse wheel scrolls it too), and an end with more tabs past it fades out under a round arrow that scrolls toward them, as the inbox's categories do;
  opening a tab brings it into view. Tabs open again at the next launch; a tab whose mailbox is gone opens its account's Inbox.
  Phones show one mailbox at a time.
- **Storage** (Settings → Storage): what your mail takes on its servers and on this device, and what to clean up first.
  Each account shows its server storage (its quota where the server has one, the deleted mail it still keeps where it reports DELETED-STORAGE, in its quota or by folder, or else how many messages are marked deleted, and its five largest folders where it has STATUS=SIZE) and what its mail takes as this device knows it (the servers' own sizes, whether or not each message was downloaded;
  a message the server keeps once, such as one Gmail message under several labels, counts once).
  **On This Device** is one bar of what Picacho's files take: the mail database (**Give Back Free Space** hands its unused pages back to the system;
  an older database gives them back as Picacho quits), Maildir storage (**Manage** opens Backup & Sync), Local Folders (**Open**), Local AI's and translation's models (**Manage**), opened attachments' copies (**Clear**;
  they're made again when next opened) and unfinished downloads (removed a week after they stop).
  Below, the top senders by size (**Show Mail** searches their mail), the largest messages (**Open**) and the largest attachments, of every account or one (**Show the lists for**), and the largest messages in Local Folders.
  **Strip** and **Detach…** beside a message or attachment take attachments out as Delete and Detach Attachments do above, asking first, and the page comes back measured again.
  Folders are measured a file at a time up to a million files, never following links ("at least" where there were more), and the lists keep the 25 largest each.
  An IMAP account whose server lets you set its storage limits (QUOTASET, usually for administrators) has **Storage limits** in its Settings: **Show** lists the inbox's quota roots with what each holds and allows, and **Set Limit** sets a root's limit to what's typed in MB (empty lifts it), keeping its limit on the number of messages.
- **Strip and Detach in Local Folders**: a message's menu offers **Detach Attachments…** and **Delete Attachments…** where it has attachments, and each attachment in the preview has its own Detach and Delete buttons.
  The message's file is rewritten in place with the same notes, keeping its name and marks (and sealed as it was, where Local Folders are encrypted);
  it's written beside the old one and renamed over it, so the file is always the old message or the new one whole.
  Nothing is taken out unless every detached file was saved whole, and if another app changed the file meanwhile nothing is replaced.
  Encrypted mail is refused, as above.
- Local full-text search: the subject, people, whole text and attachments' text of every downloaded message is kept in a full-text index (SQLite FTS5) as mail is cached;
  mail cached before is indexed in the background, and attachments as their messages download.
  Attachments read are text files (plain text, CSV, Markdown, calendars, contacts, JSON, XML), HTML, Rich Text (.rtf), attached emails, PDFs, Word, Excel, PowerPoint and OpenDocument files (.docx, .xlsx, .pptx, .odt, .ods, .odp, and Office 97–2003's .doc, .xls and .ppt), and archives (.zip, .tar, .tar.gz/.tgz, .gz, .rar, and e-books' .epub): the names of the files inside, and the text of those of the kinds above (a .rar's files are only named, and none of one with encrypted headers;
  archives inside archives are named, not opened; .7z isn't read); their names are found too.
  Encrypted documents and archive entries add only their names. Mail indexed by an earlier version is read again in the background where its attachments include kinds read now.
  With **Read text in pictures and scans** on (Settings → Local AI → Text in pictures, off by default), pictures (PNG, JPEG, GIF, WebP, BMP, TIFF;
  not small ones such as logos) and PDFs that are scans (little text for their page-sized images, in JPEG, CCITT fax or deflated encodings;
  JBIG2 and JPEG 2000 aren't read) are read by Tesseract on this computer, in the interface's and system's languages that it has installed (and English), up to 16 pictures and two minutes a message;
  downloaded mail is read again in the background. Picacho decodes each picture itself and hands Tesseract plain grayscale pixels, never the file from mail.
  Tesseract must be installed (a package manager's `tesseract-ocr`, Homebrew's `tesseract`, or its Windows installer;
  `PICACHO_TESSERACT` names the program by its full path and `PICACHO_TESSERACT_LANGS` its languages, as `eng+deu`);
  the Flatpak includes it with English and Spanish. Phones and tablets don't offer it.
  Typed words and quoted phrases find mail whose text matches, among the listed mail, also beside operators: `from:ana invoice` lists Ana's mail that says “invoice” anywhere, and `-word` leaves out mail that says it;
  words in an `OR` or a group are looked up too (`invoice (draft OR final)`, `-(spam OR ads)`), up to 32 of them.
  Where the listed mailbox has mail downloaded only in part (headers and preview), its server is asked for the words too once typing pauses, and what it finds is listed with the rest (the words with their `OR`s and groups, and `body:` and `filename:` terms, since such mail's text and attachments aren't here either).
  `body:` looks in the index's text alone (up to 32 lookups with the words'). **Search All Mail on This Computer**, under the search field, lists every account's matching mail (Spam and Trash included) as results of their own, titled Results on This Computer with how many, without changing the sidebar;
  Back (or closing the search) returns to the mailbox they were opened from. **Save Search** keeps it in the sidebar under **Saved Searches**, which open as those results (right-click to open, edit, move up or down, or remove).
- **Virtual folders** are saved searches that look only in chosen folders, of one account or several: **New Virtual Folder…** (the sidebar's **Add** menu, a folder's menu, which starts with that folder chosen, or Settings → Rules & Layout → Saved searches) asks for a name, a search written as in the search field (`is:unread`, `from:ana has:attachment`…, or nothing for everything in the folders) and the folders, each account's offered as chips (up to 64;
  Drafts aren't offered). They're listed under **Saved Searches** with a folder icon;
  one that finds its folders' unread mail (or everything in them) shows their unread count, each message once however many of the folders hold it.
  Opening one lists, titled by its name, only its folders' mail that matches, read from those folders alone (each message once, its newest copy among them) under All Accounts or, when all its folders are one account's, that account, whatever accounts the workspace shows;
  Refresh checks those folders (over IMAP, Starred and All Mail through the inbox).
  Searching in it further keeps to its folders, and **Save Search** there keeps them too.
  Results stay open in their tab across restarts, follow folders renamed on the server, and a virtual folder whose folders are all deleted goes.
  Copying saved searches to an IMAP server (`FILTERS`) leaves virtual folders out, since a server's search can't be limited to folders.
- **Favorite folders**: **Add to Favorites** in a folder's menu pins it (any account's folder, or a view's: All Accounts', an alias's) in a **Favorites** section atop the sidebar and the phone's Mailboxes, above the accounts (and as buttons atop the collapsed sidebar, a dot for unread mail), in the order chosen, with its unread count and, with several accounts, whose it is.
  A favorite opens its folder, takes messages dropped on it, opens in a new tab with ⌘/Ctrl-click or the middle button, and has the folder's own menu plus **Move Up** and **Move Down**;
  **Remove from Favorites** (or Settings → Rules & Layout → Favorite folders, which also moves them) takes it out.
  Up to 64 are kept; renamed server folders are followed and deleted ones forgotten.
  Both are kept with the other organizing preferences, so Backup and Settings Sync (Rules & Inbox Control) carry them;
  each folder is kept with its account's address, so on another computer (whose accounts have ids of their own) it shows that computer's account with the same address, where exactly one has it.
- **Block** a sender from a message's menu: their mail listed now and new mail from them go to Trash, without a notification;
  Settings → Rules & Layout lists blocked addresses and `@domains`. **Rules** there are applied by Picacho to new inbox mail as it arrives, for any service (including Gmail, Outlook, iCloud, Proton and POP3, which have no server filters here).
  A rule has one or more conditions, all of which must hold or (with **Any condition**) one: the sender, recipients, subject, anywhere, the text (its preview, and all of it once downloaded), a mailing list, a header (those the list keeps, as Reply-To and List-Id, always;
  others once the message is downloaded), the size (over or under so many KB), attachments, or the inbox category it's sorted into;
  text is compared as contains, is, starts with, ends with or a regular expression (without regard to case), and any condition can be turned around (**Doesn't match**).
  Its actions run in order: mark read, star, archive, move to Spam or Trash, move to a folder, **copy to a folder** (the message stays where it is;
  at Gmail the folder's label is added), add a label, **Don't notify** (announced no more, nothing else changed), **Delete permanently** (not to Trash;
  Gmail, which deletes only from Trash, moves it to Trash), **Forward** (from the account as a forward, "Fwd:", with the message's text and attachments;
  an encrypted message is forwarded encrypted or not at all), **Redirect** (the message itself sent on unchanged, as if delivered to them, with RFC 5322's Resent- fields, through the account's outgoing server;
  where the account sends through its provider's API, Gmail, Microsoft, Exchange, Proton or JMAP, it is forwarded as an attachment instead), **Reply with template** (one of Settings → Composing's templates, its placeholders filled in, as an automatic reply marked `Auto-Submitted: auto-replied`: to the Return-Path or else the sender, at most once a week per sender, and never to mailing lists, mail sent automatically, bulk mail, bounces, no-reply addresses or the account's own addresses, as RFC 3834 asks), **Play sound** (one of Picacho's sounds, once per check), or **Run command** (on desktops;
  see below). A rule moves (or deletes) mail at most once. Forwards and redirects go to up to 10 addresses.
  Each forward, redirect, reply, copy and command is done once per message, however often the rules see it (the window and the background process, Apply Rules Now);
  mail rules send is marked `Auto-Submitted`, so mail the account's own rules sent that comes back is never sent on or answered again, nor a message the account redirected before;
  and rules send at most 100 messages an hour from an account. A rule can apply **After sending** instead of **When mail arrives**: it looks at each message as Picacho sends it (its recipients, subject, text, headers, size and attachments) and can star it, label it, move or copy its copy in Sent, delete it, forward or redirect it (an encrypted message is redirected as it is, never forwarded readable), play a sound or run a command;
  what it does to the copy in Sent waits until that copy is listed here (at once for IMAP servers that say where they filed it, and POP3;
  after the next look at Sent otherwise, for up to three days). Mail rules send themselves isn't taken by these rules.
  **Run command** runs a program without a shell: the command is split into words as a shell would (quotes, backslashes;
  on Windows backslashes stay, for paths), but nothing in it is expanded and nothing from the message reaches its words.
  The message's source is on its input, and `PICACHO_DIRECTION` (`incoming` or `sent`), `PICACHO_ACCOUNT`, `PICACHO_ACCOUNT_ID`, `PICACHO_MESSAGE_ID`, `PICACHO_FROM`, `PICACHO_SENDER`, `PICACHO_TO`, `PICACHO_CC`, `PICACHO_SUBJECT`, `PICACHO_DATE`, `PICACHO_FOLDER` and `PICACHO_SIZE` in its environment (each one line, at most 2 KB);
  its output is discarded, it is stopped after a minute, and two run at a time. Rules are shared between computers by Settings Sync, so a command runs only on a computer where it was allowed: saving the rule there allows it, and a rule that came from elsewhere (or from a backup) says so, with **Allow Command**.
  Commands allowed are kept per computer, never synced or backed up, and forgotten with their rule.
  Apply Rules Now forwards, redirects, copies, deletes and runs commands as for new mail, but sends no automatic replies and plays no sound.
  **Stop after this rule** keeps later rules from applying to what it matched. Rules are edited in place (**Edit**), reordered (the arrow moves one up) and turned off and on;
  rules saved by earlier versions read as one condition and one action. Rules, blocking and muting apply while the window is open and while Picacho runs in the background (the desktop's background process, Android's service);
  what they file away or mark read isn't announced. **Apply Rules Now** applies the rules and blocked senders to the mail already in every inbox.
- **Extensions** (desktops): programs that rules and a message's menu hand a message to as typed JSON, so a note app (Obsidian, Logseq), an issue tracker or a CRM gets mail without a shell script in between.
  An extension is a folder in the data folder's `extensions/` (Settings → Rules & Layout → Extensions → **Show Folder**), its name the extension's id (lowercase letters, digits, `-` and `_`), holding `extension.json`: `{"protocol": 1, "name": "Send to Logseq", "description": "…", "command": ["python3", "./logseq.py"], "read": ["text"], "write": ["label", "note"], "timeout": 30}`.
  `command` is the program and its arguments, run without a shell (a path with a `/` is inside the extension's folder, and must stay there;
  a bare name is found on `PATH`). `read` is what it gets besides the message's envelope (sender, recipients, Reply-To, subject, date, folder, size, marks, labels, Message-ID, account): `text` (its readable text, at most 1 MB) and `source` (the whole message, base64, at most 16 MB).
  `write` is what its answer may do: `mark` (read or unread), `star`, `label` (add a label or keyword) and `note` (add to the message's note, after what it holds).
  Settings → Rules & Layout → **Extensions** lists each with what it gets and may do, and whether it's allowed on this computer (the switch);
  one whose `extension.json` can't be read is listed with why. Nothing runs until allowed here, and it asks again whenever `extension.json` changes its program, arguments, permissions or time;
  allowances are kept per computer, never synced or backed up. Rules get **Send to extension** (choose one installed;
  saving the rule allows it here; a rule from another computer says when its extension isn't installed or allowed here), arriving or after sending, done once per message;
  a message's menu gets **Send to *name*** for each allowed one. Picacho writes one JSON object to its input and closes it: `{"protocol": 1, "event": "message", "trigger": "rule"` (or `"menu"`)`, "direction": "incoming"` (or `"sent"`)`, "account": {"id", "email"}, "message": {"id", "message_id", "from", "sender", "to", "cc", "reply_to", "subject", "date", "folder", "size", "unread", "starred", "answered", "labels", "has_attachments", "thread_id"}, "may": [...], "text": …, "source": …}`.
  It answers with one JSON object on its output (or nothing): `{"actions": [{"type": "mark_read"}, {"type": "mark_unread"}, {"type": "star"}, {"type": "unstar"}, {"type": "label", "name": "Ticket 42"}, {"type": "note", "text": "Filed: https://…/42"}], "log": "Filed as #42"}`;
  actions it isn't allowed or that aren't understood are left out (at most 32), and the menu's notice shows its `log`.
  A status other than 0 is a failure, the first line of its error output the reason.
  It runs in its own `data/` folder (`PICACHO_EXTENSION_DATA`, also its temporary folder), with only `PATH`, `HOME`, the language and a few variables programs need to start (none of Picacho's), `PICACHO_EXTENSION_ID` and `PICACHO_EXTENSION_PROTOCOL`;
  it's stopped after its `timeout` (30 seconds unless it says, at most 2 minutes) or as soon as it writes more than 256 KB, with everything it started (its process group on Linux, macOS and FreeBSD, its job on Windows), and on Linux it can't gain privileges.
  Four run at a time for a check's mail. `"network": true` lets it use the network, and `"writes_to": ["~/Notes/Vault"]` names folders it may write to besides its own (each must be there;
  Picacho's data folder, a folder holding it, or a whole disk is refused); both are shown in Settings and are part of what's allowed.
  Where the system can, that's enforced: on Linux with Landlock (Linux 5.13 and later for files, 6.7 for the network;
  from 6.12 it also can't signal other processes or reach abstract sockets), set up before the program starts so it holds for whatever it runs, and on macOS with a `sandbox-exec` profile;
  writing elsewhere fails, and so do TCP connections without `network` (reading files isn't restricted, so interpreters work).
  Settings → Extensions says what holds on this computer; on Windows, and Linux without Landlock, an extension runs with your rights, as any program you install does.
- **Junk Mail** (Settings → Rules & Layout): **Filter junk on this computer** turns on a filter that learns from the mail you move into Spam (junk) and out of it, other than to Trash (not junk);
  **Undo** forgets what a move taught. It learns while off too, and judges nothing before it has been taught ten messages each way.
  New inbox mail it judges junk goes to Spam before any rule applies (blocked senders still go to Trash), and isn't announced;
  a message once taught is judged as taught, and starred mail is left alone. **Sensitivity** sets how sure it must be (Cautious, Balanced, Aggressive);
  **Never junk mail from people you know** spares the address book and people written to;
  **Mark junk as read**; with several accounts, each can be left out. **Learn from Mail Here** takes each account's Spam (the newest thousand) as junk and the read mail in its inbox as good;
  **Check Inboxes Now** moves the junk among the newest two thousand messages of every inbox;
  **Forget What It Learned…** asks, then starts over. What it learns is kept in the database (encrypted with it) as salted 64-bit fingerprints of the words, senders, linked sites and a few facts about each message, at most 250,000 of them and the last 5,000 messages taught.
  **Servers' Spam Headers** believes, per account, what its server's spam filter wrote into new mail: SpamAssassin (`X-Spam-Status`, `X-Spam-Flag`, `X-Spam-Score`, `X-Spam-Level`), Rspamd (`X-Spamd-Result`, `X-Rspamd-Score`, `X-Rspamd-Action`, `X-Spam`), Microsoft 365 and Exchange (`X-MS-Exchange-Organization-SCL`, `X-Forefront-Antispam-Report`'s SCL, spam from 5) and other bare flags, each filter on or off, junk on the server's own verdict or from a score of 3, 5 or 10 and up.
  Only the topmost of each header counts (the one the receiving server added), and only ever to junk mail: a "not spam" verdict, which a sender could have written, never keeps mail out of Spam.
  IMAP and JMAP listings read these headers before bodies download; POP3 reads them from each message.
  The reader shows a banner on mail a server's spam filter called spam, with its score and **Move to spam** (or **Not spam** in Spam).
- **Archiving** (Settings → Rules & Layout): **File archived mail** By year or By month files every archive (the toolbar, keys, swipes, notifications' Archive and rules' **Archive**) into a folder for the message's year (`2026`) or month (`2026/2026-11`), by its date in this computer's time zone.
  On IMAP the folders go inside the server's Archive folder, as Thunderbird lays them out (`Archives/2026/2026-11`), and are subscribed;
  on JMAP inside the archive mailbox; Gmail (whose archive is All Mail), Proton, Outlook and Exchange get them inside a folder or label of the account's own called `Archives`.
  Folders are made as needed, and those already there are used. With several accounts, each can be left out;
  POP3 accounts, with no folders on a server, archive as before. Where a folder can't be made (offline, or the server refuses), the mail goes to the Archive folder itself.
  **Undo** brings archived mail back from its dated folder.
- **Folder sharing** (IMAP accounts whose server has ACL, RFC 4314, and JMAP accounts whose server has a directory of people, RFC 9670;
  **Sharing…** in a folder's menu in the sidebar, for the inbox, Sent, Archive, Spam, Trash, Drafts and the account's own server folders): a dialog lists who may use the folder on the server and how — **Read** (see it, read its mail, mark it read), **Read & write** (also flag, file and delete mail in it) or **Full control** (also make subfolders, delete the folder and share it on), or each right on its own with **Rights…**, which offers what the server says can be given (LISTRIGHTS), the rights it groups together given or taken away together, and those it always gives shown but not offered.
  **Stop Sharing** takes someone off; **Share with** adds a user (or group) by the name the server knows them by, with the access chosen below the field;
  `anyone` (everyone who can reach the server) is warned about. Entries that take rights away (`-name`) are shown as denied, and changed right by right.
  A change that would take away your own right to manage the folder's sharing asks first.
  Without that right, the dialog says what you may do in the folder (MYRIGHTS) instead of listing others.
  Each change reads the list again from the server, which has the last word. Sharing is offered once Picacho has connected to the server and seen ACL among its capabilities.
  On a JMAP server a folder is shared through its `shareWith`: **Share with** takes a name or address in the server's directory (one person or group;
  where several match, their address), people are listed by name, the rights are the ones JMAP has (RFC 8621 §2: posting goes with filing mail in it, and deleting the folder with renaming it), and neither `anyone` nor entries taking rights away exist;
  a change is made only over the sharing as just read, so one made meanwhile elsewhere is kept.
  Gmail, Outlook and other API accounts, POP3 and Proton have no ACL.
- **Folder Cleanup** (Settings → Rules & Layout, or **Cleanup Rule…** in a folder's menu in the sidebar): a rule per folder removes mail **older than** 7 days to 2 years and/or all but the **newest** 50 to 5,000 messages, moved to Trash or deleted for good (in Trash and Spam always for good;
  on Gmail only from there, elsewhere to Trash), sparing starred mail unless told otherwise and unread mail if asked.
  Inbox, Sent, Archive, Spam, Trash and the account's own folders can have one; Drafts, Starred and All Mail can't.
  Rules run every six hours while Picacho is open or in the background, up to 500 messages at a time (sooner again while there's more), asking the server for the folder's mail rather than going by the mail listed here, which may be only recent;
  only mail both the server and the message's own date call old enough goes. **Clean Up Now** runs every rule at once;
  each rule shows when it last ran and what it removed, or why it couldn't. Renaming a folder keeps its rule;
  deleting it removes it. Rules stay on this computer (they aren't shared with other computers' settings).
- **When Picacho Closes** (Settings → Rules & Layout): **Empty Trash** and **Empty Spam**, per account, empty them for good as the window closes (quitting, or going on in the background), waiting at most 15 seconds; whatever isn't done by then is left for the next time.
- **Attachments** opens as a view of its own in the desktop sidebar (and from the Mailboxes screen on phones), with ⌥⌘A/Ctrl+Alt+A (again to go back to mail) or View → Browse Attachments, or with **Browse Attachments** in a mailbox's right-click menu for just that mailbox (All Accounts' mailboxes too): every attachment of an account's mail, or of All Accounts' (the workspace's), outside Drafts, Spam and Trash, in one list with its sender, subject, date and size;
  copies of one message in several folders are listed once. The menu at the top switches account;
  **Every mailbox** widens a mailbox's list to its whole account. Chips filter by kind (images, PDFs, documents, spreadsheets, presentations, archives, audio, video, invitations and cards, emails, other), with how many of each there are;
  the search finds words (and quoted phrases) in attachments' names and in their messages' subjects and senders at once, and, once typing pauses, in what the attachments say, from the local full-text index (only attachments whose text is read can match that way, so text found in a message's PDF lists its PDF, not its pictures).
  Sort newest or oldest first, largest first or by name. Clicking one previews it beside the list (in its place when the window is narrow;
  on a tablet beside the list down to an iPad mini held upright, narrower there, and Back closes a preview that took the list's place): pictures as in the reader, and the text of documents, PDFs, spreadsheets and attached emails as the index reads it, with **Open**, **Save…** and **Show Message**;
  right-click for the same and **Show in Folder**. Check rows (or **Select All**, which takes what the filters show) and **Save to Folder…** saves them together into a folder chosen, each under its own name, numbered (“report (2).pdf”) where names repeat or a file is there already;
  messages not yet downloaded are downloaded first, and any that can't be saved are named while the rest are saved.
  **Delete from Messages…** deletes the checked attachments from their messages after asking, each message rewritten once for all its checked attachments as Delete Attachment does (above), and says how much room that freed;
  a message whose attachments couldn't be deleted is named while the others are done.
  Up to 5,000 of the newest messages with attachments are listed; mail whose headers alone are here says it has attachments but not which, and is counted under the list until it downloads.
- **Local Folders** opens as a view of its own in the desktop sidebar (and from the Mailboxes screen on phones, or the command palette's **Open Local Folders**): a tree of mail folders on this computer that belongs to no account, for mail you want kept apart from any server — an IMAP account's old mail archived before it is removed from the server, what a closed account held, or mail from several accounts filed together.
  Each folder is a plain directory holding a Maildir (`cur`, `new`, `tmp`), its subfolders directories beside them, one file per message exactly as it was delivered, its read, starred, answered and draft marks in the file's name;
  so the tree reads as folders in a file manager and as Maildirs in mutt, notmuch or Thunderbird, and backs up as files.
  It's `Local Folders` in Picacho's data folder, or a location you choose (⋯ → **Change Location…**: an empty folder, or one holding only Maildir folders — never one with other files, since every folder in it is offered as mail;
  a chosen location on a disk that's gone is reported, never made again; **Keep in Picacho's Data Folder** goes back).
  The page lists the folders beside the open folder's messages (newest first, searchable by sender, recipients, subject and preview) and a preview of the one clicked (marked read;
  a tablet in landscape shows all three side by side, and upright keeps the folders beside the messages, or the message open from them, where a phone shows one at a time and Back steps back through them): its headers, its formatting drawn as the reader draws it, with remote content blocked as Settings → Reading says until **Load Remote Content** (**Plain Text** switches to its text), and its attachments, each saved with a click;
  on phones too. OpenPGP and S/MIME mail opens with your own keys. Double-click or **Open in New Window** shows it whole as an email file opens.
  **New Local Folder…**, and a folder's right-click or ⋯ menu: **New Folder Inside…**, **Rename**, **Move Folder To…**, **Import Messages…** (mbox, `.eml`, `.msg`, `.emlx`, Maildir and Apple Mail folders), **Export as Mbox…**, **Show in File Manager** and **Move Folder to Trash**.
  A message's right-click menu (for the checked ones, when it's one of them) marks it read or unread, starred or not, moves or copies it to another local folder, **Save as File…** (`.eml`), **Copy to Account…** or **Move to Account…** (into an account's Inbox, Archive, Sent or one of its folders, as imports are, with its marks;
  moved, it leaves the local folder once added), and **Move to Trash**. Deleted messages and folders go to Local Folders' **Trash** (the folder called Trash at the top, made when first needed and listed last), with their marks;
  move them out of it to restore them. Only there is mail deleted for good (**Delete Permanently…**, **Delete Folder Permanently…**, asked first), and **Empty Trash…** in its menu deletes everything in it;
  the Trash itself can't be renamed, moved or deleted. From the mail, a message's or a selection's menu offers **Copy to Local Folder…** and **Move to Local Folder…** (any folder, or a new one);
  moving asks first, then deletes each message from its server once its file is saved (on Gmail, moves it to Trash).
  A mailbox's right-click menu offers **Archive to Local Folders…**: into a new folder named after the account and mailbox (`qa@example.com › Inbox`) or one chosen, all of its mail or only mail older than a month, 3 months, a year or 2 years, and, with **Remove from the server**, each message deleted from the server once it's saved here (not offered for Starred, All Mail and Drafts, which hold mail kept in other mailboxes).
  The mailbox is first listed whole on its server (searched 2,000 messages at a time, newest first, each search before the oldest day found), so mail never downloaded here — older than an account's sync range, or not listed yet — is archived too;
  if two days of mail hold more than a search lists, those messages are left on the server and the notice counts them, and if the server can't be reached, mail already on this computer is archived (never removed) and the notice says so.
  Messages are copied oldest first and removed 50 at a time after they're saved (each file synced to the disk first), and a message whose Message-ID (its source's own) the folder already has counts as saved without being copied again, so archiving again after **Stop** or an interruption neither duplicates nor loses anything.
  Pinal Mail's own encryption is opened first, as exports do, and the message is then kept encrypted on disk: its plaintext is never left readable, as the cache never keeps it.
  With Settings → Privacy → **Encrypt the local database** on, every message file (and what the database keeps of it) is encrypted with AES-256-GCM under Local Folders' own key in the system keychain;
  turning the database's encryption on or off converts the files too (as Local Folders opens, and a batch at a time in the background), Pinal Mail's staying encrypted.
  Encrypted files keep their Maildir names but other apps can't read them, nor another computer or profile without that key;
  **Export as Mbox…** and **Save as File…** write readable copies. What was read from each file is kept in the database so large folders list quickly;
  files other apps add or change are read as the folder is listed again.
- **Local Folders kept in sync by mbsync, isync or offlineimap**: choose the Maildir tree such a tool syncs as Local Folders' location — folders as directories inside each other (mbsync's `SubFolders Verbatim`, offlineimap's `sep = /`), **Maildir++** (mbsync's `SubFolders Maildir++`, Dovecot's and Courier's: the location is the inbox, listed as INBOX, and every other folder a hidden `.Folder.Subfolder` directory beside it), or **flat** (offlineimap's default `sep = .`: `INBOX`, `Folder.Subfolder` at the top).
  The layout is found from what's there and can be chosen by hand in ⋯; in both dotted layouts names are IMAP's modified UTF-7 (`Caf&AOk-` is Café), a name can't hold a dot, a folder whose parent has no directory lists the parent empty (its directory is made with its first message), and the inbox can't be renamed, moved, deleted or hold folders.
  Picacho also sees the tree is kept by such a tool (mbsync's `.mbsyncstate` and `.uidvalidity` files, or UIDs in its files' names);
  ⋯ → **Kept in Sync by Another App (mbsync, offlineimap)** says so, and turns it off or on for any location you chose.
  Kept in sync, its files stay plain even while **Encrypt the local database** is on (the tool uploads them as they are;
  files encrypted before are made plain again), and mail that may only be kept encrypted (Pinal Mail's end-to-end encrypted mail) isn't copied there.
  Marks, moves, copies and deletions made in Picacho are file renames and writes the tool syncs back;
  a message moved to another folder loses the tool's UID from its file name (`,U=…`, offlineimap's `,FMD5=…`), as mbsync asks, so the tool uploads it to its new folder.
  Whatever the location and layout, the tree is watched once the page has read it: changes another app makes (a sync delivering, mutt marking, a file manager moving folders) are read again while the page is open, a moment after the tree goes quiet (at most 10 seconds into a long sync).
  The system tells Picacho of changes on desktops and Android; where it can't (too many folders for its limits, network disks) and on iOS, the folders' directories are compared every 5 seconds (every minute as well on desktops, for network disks;
  less often for very large trees).
- Notes on messages of POP3 accounts and in Local Folders stay on this computer: there's no server to keep them on.
  Notebooks are kept on this computer, on CalDAV servers that take journal entries, in a zero-access Pinal account's calendars, or in a Proton account's Proton Drive (a folder per notebook in Picacho/Notes, a file per note, which Proton's own apps don't show) once **Notes** is turned on for it in Settings → Calendar (off until then;
  end-to-end encrypted on this device; turned off, its notebooks leave this device and stay in the account);
  Google, iCloud, Microsoft, JMAP and Exchange calendars keep no journals, so they offer none.
  Notebooks on this computer reach your other computers through encrypted Settings Sync's **Notebooks** group, through any account but POP3.
- **Search Everything** (the sidebar, the command palette, or Mailboxes on phones;
  `picacho find` for programs, cli-mcp.md): one field searching mail, attachments, events, tasks, contacts and notes on this device, the workspace's accounts' mail.
  Each word typed must be found (at a word's start, case and accents ignored; a quoted phrase as written), and the results are ranked together: where the words were found (a subject, title or name counts most), how recent or close in time, and the full-text index's order for mail, Spam and Trash last.
  Each shows what it is, where it's from (the sender, calendar, list, address book or notebook) and when, with its text around the words, the words in bold: a message's text, an attachment's text, an event's notes, a contact's numbers or note, a note's text.
  Chips show one kind at a time with how many were found (up to 50 each). Choosing one opens it: the message in its folder, the attachment's preview, the event at that time, the task, the contact or the note.
  Typing in the command palette lists the best three emails, attachments, events, tasks and notes found after what matches by name, then **Search Everything for “…”**.
- Search filters the listed mail as you type; press Return (or **Search the Server** below the field) to search the whole mailbox on the server: Gmail in its own search syntax (X-GM-RAW;
  words Gmail knows and Picacho doesn't, such as `is:important`, go to Gmail as typed), other IMAP servers with SEARCH (SORT orders results where offered), JMAP servers with their filters (with **Group by Conversation** on, each conversation's newest match alone, `collapseThreads`, so the 200 found are 200 conversations), Microsoft and Exchange with KQL;
  `OR`, `NOT` and groups go to the server as written. What a server can't be asked — folders, accounts, inbox categories, codes and receipts, attachments' names (IMAP and JMAP are asked for mail that may have attachments;
  Gmail is asked `filename:`, Microsoft and Exchange `attachment:`), the text alone on Gmail (asked for the words anywhere), and (for Microsoft and Exchange) dates, sizes and flags — is checked here on what it finds, as far as what it found shows (a message listed by its headers alone keeps its attachments' names and text to itself until downloaded, and is kept), and an `OR` with such a side is searched for more widely and then narrowed down here.
  A search Microsoft or Exchange can be asked nothing of (`is:unread larger:5M`) lists the mailbox's newest mail (All Mail's: each standard folder's) from the earliest date the search allows, and narrows it down here.
  The newest 200 matches are listed. Where an IMAP server keeps searches current (CONTEXT=SEARCH, RFC 5267), a search of one folder is asked again whenever the server says mail started or stopped matching, while its results show.
  **Searches kept on the server** (FILTERS, RFC 5466) — saved there by Picacho (Settings → account → **Saved searches on the server** → **Copy to Server** copies your saved searches that look everywhere) or by other mail apps — are offered in the filter menu and the command palette (**On the Server: name**, and **Shared on the Server: name** for those the server keeps for everyone) of an IMAP account's folders, All Mail and Starred included;
  choosing one has the server run it on the folder (on All Mail and Starred, on the account's folders, as a server search does) and lists the newest 200 of what it finds, said in the search bar with **Show All Mail** to go back (choosing it again, or closing the search bar, does too).
  A tab keeps it and runs it again when reopened. The same Settings row lists them with what each looks for, **Read Again**, and **Remove** for each of your own (shared ones are the server's administrators' to remove).
  Starred refresh searches the standard inbox/sent/archive/spam/trash mailboxes; Gmail uses its All Mail mailbox.
  Other server folders are listed under each account's inbox; messages can be moved between the standard mailboxes and, on IMAP accounts, into the account's own folders with **Move to Folder…** (in a message's or a selection's menu, the selection summary, and a subscription's **Move All to Folder…**).
  **Copy to Folder…** (in the same menus and the selection summary, and the command palette's **Copy to…**) puts a copy there instead and leaves the messages where they are: IMAP servers copy them (UID COPY, after checking the folder is still there and may be written to), Gmail adds the folder's label, and other services that keep folders are given each message as imports are.
  Mail isn't offered the folder it's already in, and a selection must be from one account.
- **Notes on messages**: **Add Note** under a message in the reader keeps a note on it (several lines, at most 8 KB), shown there and marked in the list;
  never sent to anyone. It's kept by the message's Message-ID, so it follows the message to other folders, and is shared with Picacho on your other computers on every kind of account but POP3 (through a private METADATA annotation on the inbox where the IMAP server offers it, otherwise the read message "Picacho: notes on messages" in the Picacho folder, as for follow-up reminders), the newer change of each note winning.
  Where the IMAP server keeps notes on messages itself (ANNOTATE), the note is that annotation, which other mail apps show too;
  one written while the server can't be reached is kept here and written there the next time the message is opened.
  POP3 accounts and Local Folders keep their notes on this computer. **Share notes on messages**, at the bottom of the Notes view, turns sharing off (notes then stay on this computer).
  Memos other mail apps keep on a message (RFC 9979's `$memo` messages, such as Fastmail's notes) show as its note when it has none of Picacho's: the newest memo found in the folder the server marks `\Memos` (or beside the message) over IMAP, or in the message's thread over JMAP.
  Memos are never listed as mail, and the Memos folder isn't shown.
  Editing such a note replaces the memo (a new one, written as a reply to the message in the Memos folder, or over JMAP in the mailbox whose role is `memos`, and the old one removed), so the other app shows the change; removing the note removes the memo and the message's `$hasmemo`.
  Where the memo can't be kept as one (an IMAP folder that takes no new keywords, a JMAP account without a Memos mailbox), the edit is kept as a note of Picacho's own.
- **Team inboxes** (**Use as Team Inbox** in a folder's menu in the sidebar, for the inbox, Archive and server folders of any account but POP3): for a folder several people answer from (support@, billing@), shared by IMAP ACL, a shared JMAP account, an Exchange or Gmail delegated mailbox, or one sign-in the team shares.
  Each person turns it on in their own Picacho; everything else is kept on the server.
  Rows show where each conversation stands (**Unassigned**, **Assigned**, **Waiting**, **Resolved**) and who has it.
  The reader shows a **Team Inbox** panel above the message: the status, **Assign to Me**, **Assign To…** (teammates already seen in the folder, or an address typed) and **Unassign**.
  Status and assignee are labels on every message of the conversation in the folder (`$TeamWaiting`, `$TeamResolved`, `$TeamAssignee=<address>`: IMAP and JMAP keywords, Gmail labels, Outlook categories), hidden from Picacho's own labels;
  other mail apps show them as labels or categories. A message arriving in a waiting or resolved conversation reopens it (Assigned if someone has it, else Unassigned), and new messages in an assigned conversation get its assignee: written back to the server when the conversation is opened, and every two minutes for each team folder's newest 500 messages while Picacho runs.
  **Internal Notes** in the panel are notes for the team, never sent: on IMAP servers with METADATA a shared annotation on the folder, read by everyone with access to it;
  on other IMAP servers the read message "Picacho: team notes" in the team folder itself (marked `$TeamNotes`, left out of Picacho's list;
  other mail apps show it), replaced as notes change; elsewhere, and in folders that keep no keywords, the same message in the Picacho folder of the account, so teammates see them only where they sign in to the same mailbox (a shared JMAP account, a shared support@ sign-in).
  Notes are at most 4 KB each and 48 KB a conversation; you remove your own. While you write a reply to a team conversation, teammates opening it see **“Alex is replying to this conversation.”**, and opening a reply while someone else writes one shows the same as a warning.
  On IMAP servers with METADATA that's a shared annotation on the folder, renewed each minute and gone three minutes after the reply closes;
  elsewhere a `$TeamReplying=<address>` label on the message answered, taken off as the reply is sent or closed (or at the next start, should Picacho quit first).
  Such a label says nothing of when it was put there, so the warning offers **Clear** to take off one left behind.
  Settings → Composing → Team Inboxes → **Your name in team inboxes** (`Name <address>`) is who you are to teammates;
  empty, each account's own name and address.
- **Notes** (sidebar, Mailboxes on phones, or the command palette): notes of their own, with a title, text and tags, in notebooks.
  "Notes" on this computer is always there; more can be made on this computer, or on a CalDAV server set up in Settings → Calendar (a calendar for journal entries, VJOURNAL), whose existing journals are listed as notebooks too, or in a Pinal or Proton account with Notes turned on.
  Notes are found by their words, opened to edit, moved to another notebook and deleted;
  ★ marks where new notes go. A change is kept at once and written to its server soon after (the list says which aren't yet);
  the notebooks on servers are read again when the view opens and every ten minutes, asking only for what changed where the server can say.
  A note changed on the server meanwhile isn't written over: the server's stays, and the change made here becomes a note of its own, "(changed on two devices)".
  What other apps put in an entry (their own properties, alarms) is kept as it was.
  **Add to Notes** in a message's menu (or for the text chosen in it) makes a note named after its subject, with who it's from and a link that opens the email again.
  Notes are written formatted: headings, bulleted and numbered lists, bold, italic, struck-through text, code and quotes, from the toolbar above the text, the composer's shortcuts, the `/` menu or Markdown as it's typed (`## `, `- `, `**bold**`).
  Each is kept as Markdown, which other apps that keep journals show as plain text;
  a note opened and saved without changing its text keeps it as it was. **Link To…** (the toolbar, the `/` menu, ⌘K/Ctrl+K, or typing `[[`) searches mail, attachments, events, tasks, contacts and notes, and links what's chosen at the cursor, named after it.
  A note can also be named by its title in double brackets, `[[Budget]]` (or `[[Budget|shown text]]`), as other note apps write: it links to the note with that title (case aside), and one no note has yet is offered as **New note “…”** under the text.
  With the cursor on a link, **Open Link** under the toolbar opens it, and so does ⌘-clicking it (Ctrl-click elsewhere).
  Following a link from a note, or opening another note, keeps what was written in it.
  Below the text, **Links** lists what the note links to (each opens where it lives) and **Linked from** the notes linking to it.
  What notes link to lists them in turn: the event editor lists the notes about the event, whichever time it repeats (**New Note** starts one titled with the event and the day, linking to the event and to the emails with its invitation, one each conversation, up to five), the task and contact editors theirs (a contact's also the notes linking to its email addresses), and the reader shows, above a message's text, the notes linking to it or to an earlier message of its conversation, or to the event it invites you to.
  A note another journal app made to repeat (a journal entry with a rule, on a CalDAV notebook) says how it repeats under its title and lists its entries, the last few and the next;
  an entry with text of its own says so. Opening an entry gives it its own title and text;
  **Whole note** goes back to the note.
- **Snooze** (message menu, reader, selection) moves mail to a Snoozed folder inside a Picacho folder (made if missing;
  on Proton Mail Bridge, under Folders/) until a chosen date and time, then back to the inbox, unread.
  An IMAP server that marks a folder `\Snoozed` (RFC 9979) has snoozed mail wait there instead; JMAP uses the mailbox whose role is `snoozed`.
  Where the server snoozes mail itself (IMAP's SNOOZE, JMAP's snooze extension, Proton for mail in the inbox), it brings the mail back at its time even with Picacho closed.
  Snoozed mail is shared with Picacho on your other computers on every kind of account (through IMAP METADATA where offered, otherwise the message "Picacho: snoozed messages" in the Picacho folder, as for follow-up reminders): it shows as snoozed there and comes back there at its time, and a message woken or unsnoozed on one is no longer snoozed on the others;
  snoozed again, the newer time wins. Earlier versions of Picacho on another computer still read the times kept through METADATA.
  Snooze and Send Later share a calendar and time picker.
