# Inbox control, categories and workspaces

VIPs, Screener, notifications, quiet hours, scheduled delivery, categories, workspaces.

- **Inbox categories** (on by default; Settings → Rules & Layout, or **Show Categories** in the inbox's filter menu): tabs above the inbox (and All Accounts' inbox) for **Primary**, **Transactions** (receipts, orders and package updates), **Travel** (flights, trains, hotels, bookings), **Finance** (banks, cards, bills, statements, payments), **Updates** (notifications, alerts, reminders), **Newsletters** (newsletters and digests), **Promotions** (offers and marketing) and **Social** (social networks, dating and sharing sites), each with its unread count, and last **All Mail**: the whole inbox, each message tagged with the category it's in.
  **Forums** (discussion lists and groups), **Security** (sign-ins, password resets, 2FA), **Events** (invitations, appointments, event tickets), **Developer** (pull requests, CI, cloud alerts), **Jobs** (job alerts, applications), **Health** (patient portals, lab results, pharmacies) and **Support** (helpdesk tickets, support cases) can be turned on, and any tab turned off, Primary's too: its mail then shows in the category it belongs to (Travel in Transactions;
  Finance, Security, Events, Developer, Jobs, Health, Support and Newsletters in Updates;
  the others in Primary), and Primary's mail, with Primary off, only in All Mail.
  The tabs go in the order you choose, All Mail's too: drag a tab onto another to put it there, right-click a tab for **Move Earlier**, **Move Later** and **Hide Tab** (All Mail's can't be hidden), or use the arrows beside each category and All Mail in Settings → Rules & Layout.
  The inbox opens on the first tab, so dragging All Mail first opens the inbox on it.
  Where the tabs don't fit the list, the row scrolls sideways (the mouse wheel scrolls it too), and an end with more tabs past it fades out under a round arrow that scrolls toward them;
  opening a tab brings it into view. On phones the tabs are chips above the filters, fading at an end with more past it.
  Mail is sorted on this computer, from what the list already has: a sender you sorted goes where you put it;
  your own mail, mail you replied to and sign-in codes are Primary; receipts and package updates (as `has:receipt` and `has:package-update` find them) are Transactions;
  on Gmail and Outlook accounts that use their APIs, Gmail's own categories and Outlook's Focused Inbox (Other is never Primary) come next;
  mail from people you've written to or have in your address book is Primary unless it came through a mailing list;
  then social networks' senders are Social, discussion lists (List-Post, Google Groups, groups.io…) Forums, and bulk or automated mail (List-Unsubscribe or List-Id, marketing services, `noreply@`-style senders) Promotions when it's about offers;
  otherwise Travel from airlines, railways, hotels and booking sites or about trips, Finance from banks, cards and payment services or about statements, balances, transfers and bills, Newsletters when it comes from a list and a newsletter's address or service (Substack, beehiiv…) or calls itself one, and Updates for the rest.
  Gmail's and Outlook's broader categories are refined this way: mail Gmail puts in Updates can be Travel, Finance, Newsletters or Transactions here.
  Anything else is Primary: words alone never move a person's mail. The rules and the model read the same 37 languages as the other local models (Arabic, Chinese, Hindi, Japanese, Korean, Russian, Thai, Turkish and the rest of the reply model's list).
  **Move to Category…** in a message's menu, or dragging messages onto a tab, sorts their senders there from now on;
  Settings lists sorted senders, with **Forget**. A search looks in every tab; `category:` (or `in:`) finds a category's mail (`category:promotions`, `in:social`), matched here also on what a server's search finds.
  Which tabs' new mail is announced is set in Settings → Inbox Control. Receipts, packages and codes are looked for in the background as mail is listed, so a long inbox shows at once and a few messages may change tab a moment later.
  With **Sort the inbox** (Settings → Local AI, off by default), the inbox category model (about 8.7 MB, `models/categories`) also reads each message's sender, subject, preview and list headers, after the steps above that are nearly certain and before the rules' look;
  it decides where it's sure enough to differ from the rules (70%, or 80% to put mail in Primary and 90% to take it out of Primary).
  Moving a sender then also teaches it, from that sender's newest messages, so mail like them from other senders follows;
  what it learned stays on this computer, survives turning the feature off and on, and **Forget** beside the setting clears it.
  See `models/categories/README.md`.
- **Inbox Control** (Settings → Inbox Control):
  - **VIPs**: **Add Sender to VIPs** in a message's menu, or an address or `@domain` typed in Settings. A crown marks their mail in the list, **VIPs** under the sidebar's mailboxes (and on the Mailboxes screen on phones) shows only their inbox mail, and their mail is announced whatever the settings below say.
  - **Screen first-time senders** (off by default): mail from someone new — not in your address book, never written to, not your own, not a VIP, not sorted into a tab by you and not approved before, and not a reply you answered — waits in the **Screener** instead of the inbox, without a notification.
    The inbox says how many messages wait, with **Review**; the Screener asks about one sender at a time: **Approve** (their mail joins the inbox, and later mail goes straight there), **Category** (approved and sorted into that tab from now on) or **Block** (their mail goes to Trash).
    The same choices are in a waiting message's menu. Nothing moves on the server: turning the Screener off brings everything back, and only mail that arrived after it was turned on is screened.
    Settings lists approved senders, with **Forget**.
  - **Notifications**: **Alert for** everything, **Primary & VIPs**, or **VIPs only**;
    with everything, each inbox tab can be kept silent (**Alert for Promotions**…).
    **Sound** (on computers) is what notifications sound like: **System default** (the system's notification sound), **None**, one of Picacho's own (Chime, Ping, Droplet, Bell, Arpeggio), or **Choose a sound file…** (WAV, Ogg, MP3, FLAC or M4A, up to 5 MB;
    copied into the `sounds` folder of Picacho's settings folder, and played for at most 8 seconds).
    With several accounts, each can have a sound of its own below it, or follow the default;
    the same choice is on each account's page. Choosing a sound plays it, as does the play button beside one of Picacho's own or a file.
    Phones leave notification sounds to the system's settings for the app.
  - **Quiet Hours**: scheduled Do Not Disturb times (from and until, past midnight too, on chosen days: every day, weekdays, weekends, or each day turned on and off), during which nothing is announced; **Let VIPs through** announces VIPs' mail anyway. **Pause notifications** for an hour or until tomorrow morning silences everything, VIPs too, until **Resume**.
  - **Delivery** → **Deliver mail on a schedule** (off by default): new mail surfaces in the inbox in batches at the times chosen (09:00, 13:00 and 17:00 to start with;
    up to 24 a day, typed as `9`, `0930` or `5:30pm` and taken away with their ×), on the days chosen (every day, weekdays, or each day turned on and off), rather than as it arrives.
    Quiet hours only keep Picacho from announcing mail; with delivery on, mail that arrived since the last delivery waits instead: it isn't listed in the inbox (nor its VIPs and Screener views), isn't counted in the unread counts, the widgets, the tray or the app icon's badge, and isn't announced.
    At each delivery time it all surfaces at once and is announced together, one notification an account, as notifications and quiet hours say then.
    On iOS, which wakes Picacho only when it chooses, that notification is scheduled with the system ahead of time (as Picacho leaves the screen, and whenever more mail waits or the schedule changes), so it shows at the delivery time whether Picacho runs or not;
    in front, the mail simply appears. Mail arriving on a day without deliveries waits for the next delivery day's first time.
    The inbox says how much waits and for when, with **Deliver now** to have it at once (also in Settings and the command palette as **Deliver Mail Now**);
    what arrives afterwards waits for the next time. **Deliver VIPs' mail at once** (on by default) lets VIPs' mail through as it comes, announced as usual.
    Waiting mail is left out of All Mail, Starred, saved searches and virtual folders (and their counts) as it is out of the inbox, with the same bar and **Deliver now** above them;
    a search you type still finds it. **Mark All as Read** on the inbox, All Mail or Starred leaves it unread: it hasn't been seen.
    Nothing changes on the server, and nothing is marked on the messages: whether mail waits is decided from when the server received it (for POP3, whose servers don't say, the date the provider's own server wrote in the message's topmost `Received` header, which senders can't forge;
    POP3 mail is now dated and sorted by that arrival time, as IMAP mail always was), so turning delivery off brings everything back, and only mail that arrived after it was turned on waits.
    Mail dated more than 15 minutes ahead of this computer's clock doesn't wait (a wrong date mustn't hold it for good).
    The settings travel with Settings Sync's Organizing group, Deliver now included.
  - All of it applies with the window open, in the background (the desktop's background process, Android's service) and to Proton's pushed mail.
- **Workspaces** (Settings → Workspaces): named sets of accounts, calendars and address books, such as Work and Personal.
  Once there is one, a switcher at the top of the sidebar (the rail's top button;
  the top of the Mailboxes screen on phones) shows the workspace on, how much unread inbox mail the other accounts hold, and a menu of **Everything** and each workspace with its unread count, **Edit…** for the one on, **All Workspaces…** and **New Workspace**.
  **Next workspace** and **Previous workspace** (⌘⌥] and ⌘⌥[, Ctrl+Alt elsewhere;
  changeable in Settings → Keyboard Shortcuts) cycle through them. The tray icon's menu (on every desktop) switches workspaces too, also while Picacho runs in the background, and its tooltip says how much unread mail the workspace has.
  - Settings → Workspaces lists **Everything** and each workspace (what it shows, its notifications and schedule in a line, **Switch**, and on desktops arrows to reorder), and starts new ones from **Work** (the account open, written from, on weekdays from 9 to 5), **Personal** (every other account), **Focus** (the account open, no notifications) or **Blank**.
    Each opens a page of its own (pushed like any page on phones, Back returning to the list): its name, saved as it's typed, and one of eight colors;
    **Switch to This Workspace**; then the settings below; **Delete Workspace** asks first.
  - **Accounts**: **Every account** (also those added later) or **Only These**, ticked in a list;
    at least one stays. The sidebar lists only those (and aliases shown as accounts, by the account they're delivered to), folders left without any are hidden, and All Accounts lists and counts only their mail;
    with one account left, All Accounts isn't shown. A mailbox the workspace hides is left for its first account.
    Every account keeps syncing.
  - **Calendars**: every calendar, or only those ticked (none at all, too): the calendar's grids, coming events, tasks and reminders show only theirs. **Address books**, where there are several: the Contacts page and the composer's suggestions use only those ticked.
  - **Notifications**: **This Workspace's** (its accounts' new mail and its calendars' reminders; the default), **Everything**, or **Nothing**. This holds in the background and for Proton's pushes too, before Inbox Control's own settings.
  - **New messages in All Accounts come from**: the open mailbox's account, or one of the workspace's.
  - **Schedule**: **Weekdays 9–5**, **Evenings** (18:00–22:00) and **Weekends** add a time with one tap;
    **Other Times** takes from and until (past midnight too) on chosen days. Days are turned on and off per time.
    Where schedules overlap, the workspace higher in the list wins; when none covers the time, everything shows.
    One chosen by hand stays on until a schedule next starts or ends. **Switch by schedule** turns schedules off without losing them.
  - Widgets follow the workspace: the desktop widget, Waybar's module, and the Android and iOS home-screen widgets show its name in place of All Inboxes and count and list only its accounts' mail and calendars' events; a widget set to one account keeps showing that account.
