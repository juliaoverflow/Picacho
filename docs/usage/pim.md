# Calendar, contacts and tasks

Calendar, contacts, tasks, sharing, time-blocking, meetings.

- **Contacts** (Settings → Contacts): a CardDAV server's address books, found from the server's address (its `/.well-known/carddav`, the user's principal and its address book home;
  HTTPS only, same-host redirects only), read at startup and with **Read Now**. **New Contact** and clicking a contact edit its name, email addresses, phone numbers, organization and note.
  With a server, changes go there (new contacts to the first address book you may write to) with `If-Match`/`If-None-Match`, so a contact changed elsewhere meanwhile isn't overwritten;
  everything else on the card (photos, addresses, birthdays) is kept as it was. An address book that takes vCard 4.0 is read as 4.0.
  A CardDAV server's directory of people (an organization's, as Apple's Calendar Server and DAViCal offer) isn't downloaded: **Search the server** asks it for names and addresses containing what you typed, and with **Look up as you type** (on unless turned off) the composer asks it for recipients starting with it.
  Its people are kept until the next read; editing one keeps a copy on this device.
  Without one, contacts stay on this computer. vCard files (2.1, 3.0 and 4.0; a 2.1 card's values read in the character set each line names, its bare `HOME`, `WORK` and `PREF` labels kept, the preferred address and number first, an assistant's card (AGENT) kept with the contact, and saved to a server as 3.0), CSV files (Google Contacts', Outlook's and Thunderbird's columns, comma, semicolon or tab separated;
  UTF-8, UTF-16 or Windows-1252) and LDIF files (Thunderbird's and LDAP directories', mailing lists included) can be imported;
  **Export…**, **Export CSV…**, **Export LDIF…** and **Export vCard 2.1…** write every contact as vCard, as CSV in Google Contacts' columns, as LDIF the way Thunderbird writes it, or as vCard 2.1 for older phones and car kits.
  A contact's photo given as a web address (`https` only) is fetched to be shown in the list, beside the person's messages and in the composer's recipient suggestions, from servers on the internet only, and kept in memory while Picacho runs.
  **Find Duplicates** (Settings → Contacts → Duplicates) lists people kept more than once across every address book, by a shared email address, phone number (the last nine digits) or full name of two words or more;
  **Merge** makes each set one card (the one on a server, else the fullest, keeps its place, gaining the others' addresses, numbers, notes and empty fields), deletes the others and moves group memberships to it, and **Merge All** does every set.
  **Sign In with Browser** signs in to a CardDAV server on its own sign-in page instead (OAuth), as for calendars.
  An address book's description, where the server keeps one, shows under its name in the list of address books.
  The CardDAV password is kept in the system keychain. **Disconnect** forgets the server's contacts and password.
  An LDAP directory works here too (Active Directory, OpenLDAP, 389 Directory Server, FreeIPA): give an `ldaps://host/base-dn` address (or `ldap://`, which must offer StartTLS;
  plain LDAP only to this computer, such as an SSH tunnel), optionally followed by RFC 4516's `?attributes?scope?filter`, with a bind DN or `user@domain` and password, **Sign in with Kerberos** (desktop only: this computer's ticket from `kinit` or a Windows domain sign-in, SASL GSSAPI, bound to the TLS connection;
  no password is kept), or neither to read it without signing in. An address without a host, `ldap:///dc=example,dc=com` (or `ldaps:///` with a `user@domain` sign-in), is found in DNS: the domain's `_ldap._tcp` SRV records, only servers inside that domain, each tried in turn, else the domain's own name (which reaches Active Directory's domain controllers).
  With no base DN, the server's default naming context is used. Its people with an address are kept for suggestions as you type, read a page at a time (**People kept on this device**: Search only, 1000, 5000 or 10,000).
  With **Look up as you type** (on unless turned off), the composer also asks the workspace's directories after a short pause in typing a recipient, beside the address book.
  **Search the server** in Contacts finds anyone else by the start of a name, user name or address.
  Where more people match than are kept or shown, a server that can sort gives the first by name.
  A server that keeps track of changes (OpenLDAP with its `syncprov` overlay, for one) sends only what changed since the last read, as long as it has no more people than are kept.
  On a computer, Picacho stays connected to such a server and shows changes as they're made. On a phone it reads them when contacts are read, to save battery.
  Settings shows who the directory says you're signed in as, if it says.
  **Change Password** changes the password you sign in to the directory with, where the server offers it (not with Kerberos or a client certificate). It asks for the current password, and saves the new one in the system keychain.
  Your other address books that sign in to the same server as the same user get the new password too. If one can't be saved, Settings says which.
  Referrals aren't followed. Otherwise a directory is read-only: editing one of its people keeps a copy on this device, and new contacts go to another address book.
  Address-book people are suggested before people from mail.
- **More on a contact**: the contact editor also shows and changes a card's labels on addresses, numbers and postal addresses (written before the value: `work: ana@example.com`, `cell, pref: +46 70 123 45 67`, `pref` marking the one to use first), its name in other languages (`sv: Ana Ek`, vCard's ALTID), role, gender (`F`, or `O; non-binary`), tags, the languages to speak with them, time zone, position (`59.33, 18.07`), keys and certificates (an OpenPGP key or S/MIME certificate the card holds is shown by its fingerprint;
  one elsewhere by its address), calendars, free/busy and where invitations go, expertise, hobbies and interests (each with a level: `expert: chemistry`, `high: sailing`), directories, logo and sound.
  What the card held and is left as shown stays exactly as it was written; a line changed in place keeps its PID, so apps that sync by it see the same property changed.
  The contact panel shows their role, their phones' labels, their time now where the card has their time zone, and whether the card has a key for encrypting.
  Lines added to a card that numbers its lines (PID) get Picacho's numbers, under its own CLIENTPIDMAP entry.
  The same properties are kept with JMAP contacts (as JSContact has them), and with Google, Microsoft 365 and Exchange contacts: in the service's own fields where it has them (Google's labels, gender, calendars, occupation, skills, interests and languages;
  Exchange's work, home and mobile numbers, work, home and other addresses, categories and profession), the rest with the contact where the service keeps data for apps (at most 16 KB: pictures and sounds kept in the card go first, then keys).
  Tuta contacts keep labels and role; Tuta has nowhere for the rest.

- **Companies and Keep in Touch** (Contacts' **Companies** and **Keep in Touch** tabs): **Companies** lists the domains your contacts' addresses are at (free mailboxes such as Gmail or Outlook.com aside), with the organization most of their cards name.
  A company's page has everyone there (the address book's people first, then those found in mail), the latest conversation of each thread with anyone there, the attachments of that mail, and meetings they organize or are invited to, 180 days back and ahead;
  addresses at domains under it (`eu.acme.com`) count. Typing a domain opens its page even without contacts there, and **Everyone at …** opens it from the contact panel and a contact's editor.
  Pages read the workspace's accounts, address books and calendars. **Keep in Touch** sets how often you want to write to someone (weekly, every 2 weeks, monthly, every 3 or 6 months, yearly) in the contact panel or the contact's editor, saved at once.
  They're due once that long has passed since the latest mail you sent them (to or copied, in any account's Sent), since the cadence was set if you never have, or since **Mark as In Touch** (for a call or a meeting);
  **Snooze a Week** puts it off. The tab lists everyone kept in touch with, those due first.
  When someone falls due, Picacho tells you once (a notice in the window, or a notification while it's out of sight or closed), and again after another period if they stay due;
  tapping the notification opens the list. Changes made by the background check or another computer show in an open window within a minute.
  Settings Sync's **Rules & Inbox Control** shares the list with your other computers (the newer change of the whole list wins;
  a reminder already given on this computer isn't given again).
- **Calendar** (Settings → Calendar): invitations in mail (`text/calendar` parts and `.ics` attachments, and vCalendar 1.0 ones from older phones and Lotus Notes: `text/x-vcalendar` and `.vcs`;
  iCalendar's REQUEST, CANCEL, REPLY and PUBLISH) show a card above the message with what, when (in your time zone;
  Olson and Windows zone names are understood), where, the organizer and guests. Where one of your addresses was invited, **Accept**, **Maybe** and **Decline** send the organizer an iMIP REPLY (RFC 6047) from that address, through the account's own way of sending, and the card remembers your answer.
  A CalDAV server's calendars (RFC 4791) are read a month back and a year ahead at startup and with **Read Now**;
  accepted invitations are saved to the calendar new events go to (chosen in Settings when there are several), declined ones removed, and cancelled ones removed with **Remove from Calendar**.
  Settings → Calendar lists what's coming up, a repeating event once for each time it happens: all of RFC 5545's RRULE (BYSETPOS such as "the last weekday", BYWEEKNO, BYYEARDAY, BYHOUR and the rest, by the `rrule` crate), RDATE extra times (an RDATE given as a period lasts its own time), EXDATE and changed or cancelled occurrences;
  repeats keep their local time across daylight saving changes. Repeats in another calendar system (RFC 7529 RSCALE) are expanded in it at every frequency, hourly, by the minute and by the second included, with week numbers, week starts, days of the year and times of day counted in that calendar.
  Times are shown in your time zone, and in the event's own when it keeps another time ("10:00 – 11:00 (18:00 – 19:00 in Asia/Tokyo)").
  **New Event** and clicking an event add, edit and delete events: title, start and end (`2026-11-24 10:00`, a date for all day, or with Settings → Local AI → Understand dates, words like "tomorrow at 10" or "every monday at 9", which also make it repeat), an empty end for an hour, the time zone they're in (prefilled with the event's or yours;
  IANA names or a city, such as "Tokyo"; the editor says what time that is here), place, notes, how it repeats, and guests.
  **Custom repeat…** sets a monthly or yearly repeat in another calendar (Chinese, Korean, Hebrew, Islamic, Persian, Ethiopian, Coptic, Indian, Julian): its months by number, with `5L` for a leap month such as Adar I (empty: the start's month in that calendar), and what happens in a year without the date (29 February, 30 Heshvan): skipped, the day before, or the day after.
  Rules made elsewhere in those calendars open in it as they are. A repeat opened from the list is changed or deleted on its own (**Only this one**: a RECURRENCE-ID, or an EXDATE) or with every repeat.
  Guests are sent an iMIP invitation (METHOD:REQUEST) from the account the event is organized from when it's saved, and a cancellation when it's deleted.
  Their answers come back as REPLY messages: **Note Their Answer** puts it on the calendar's copy, and only from the guest's own address.
  A guest proposing another time (COUNTER) shows the time proposed and the current one, with **Move the Event** (it moves, the guest is marked as accepting, and every guest is sent the new time) and **Keep the Time** (DECLINECOUNTER).
  As a guest, **Propose a New Time…** under an invitation sends the organizer a COUNTER with an optional note.
  An updated invitation for an event already in your calendar says what changed and offers **Update My Calendar**, keeping your answer.
  New events are kept in this computer's time zone, as the system names it (`TZ` first).
  **While an event is open in the editor** on a CalDAV server that locks (WebDAV LOCK), it's locked there, so no one else changes it meanwhile;
  the editor says so, or that someone else is editing it. The lock is kept on while the editor stays open, and released when you save, delete or close it, or quit Picacho;
  one left behind (Picacho ended unexpectedly) is released at the next launch, or ends by itself five minutes after Picacho last kept it on.
  **Also In**: on a server that binds (RFC 5842), the editor offers the server's other calendars, and an event shown in more than one is the same event in each: a change in one is in all of them, it shows once in the views, **Delete** takes it out of all of them, and turning a calendar off in Also In takes it out of that one alone.
  Separate copies of an event (another app put the same invitation in two calendars) stay separate: deleting one leaves the others.
  **Copy To** (any CalDAV server) copies the event to another of the server's calendars: a copy of its own there, changed apart from then on.
  Tasks, notes in a server's notebooks and contacts on a CardDAV server get the same in their editors: locked while open where the server locks, **Also In** where it binds (a task shown in several lists is listed once in Tasks), and **Copy To**;
  a note waiting to be written to its server gets none of them until it is. **Attach File** attaches a file to an event where the calendar server keeps files itself (RFC 8607 managed attachments);
  each such file has **Replace** (another file in its place) and **Remove**. With a repeat opened and **Only this one** chosen, both change that repeat alone, and the editor lists that repeat's files.
  **Sign In with Browser** (beside Connect) signs in to a CalDAV server that takes no password, on the server's own sign-in page (OAuth;
  the server must name its sign-in service, RFC 9728, or offer one itself); Picacho registers itself there (where the sign-in service doesn't let apps register, enter the **Client ID** its administrator gave for Picacho), keeps the sign-in in the system keychain and renews it, and asks you to sign in again when the server no longer takes it.
  A calendar's description, where the server keeps one, shows under its name in Settings → Calendar.
  CalDAV calendars are listed in the order other apps keep on the server (Apple's calendar order);
  those without one come last. **Move Up** and **Move Down** beside a calendar change it there, for your other apps too.
  Where no calendar has such an order but the server keeps your calendars in one of its own (WebDAV ordered collections), they're listed in that, and moving one changes it there. Address books are listed in the server's order too.
  If a server that keeps an order won't take yours, Picacho keeps it on this device until the order changes on the server.
  A repeating event whose rule Picacho can't read (a calendar system it doesn't know) shows at the times the CalDAV server works out, for the month back and year ahead it reads (outside that, at its first time);
  calendars you can only read bring a series' changed occurrences from a month back on, so further back such a series shows at its usual times.
- **Tasks, notes and free/busy by mail** (iMIP's VTODO, VJOURNAL and VFREEBUSY, RFC 5546): a task someone assigns you shows a card with its title, due date, priority, who it's from and who it's for, with **Accept**, **Decline** and **Couldn't Do It**, which send the sender an answer from the address it was assigned to;
  accepted, it goes to where new tasks go with your answer in it, and declining takes it out where it was there.
  Marking a task assigned to you Failed in Tasks (its status, or the Board's Failed column) tells its sender too (RFC 10051's PARTSTAT=FAILED).
  An answer to a task you organize has **Note Their Answer**, which notes it on your task; where the task asks for it (TASK-MODE), it's then done once everyone says they're done, or failed once one couldn't.
  Such a task past its due date undone fails too when Tasks reads your lists.
  A task sent without asking (published) has **Add to Tasks**; a note (journal entry) has **Add to Notes**, which keeps it in the notebook new notes go to as it was written;
  a cancelled one has **Remove from Tasks** or **Remove from Notes** where you have it.
  A task or note you already have is only replaced or taken out by mail from its own organizer whose domain vouches for it (DMARC), never one of your own.
  Free/busy sent to you lists when that person is busy (maybe, and away, said so).
  A request for yours has **Send When I'm Busy**: only from the person it names as asking, vouched for, it sends when your calendars make you busy over the days asked (from today, at most 92 days;
  two weeks where it says none), and nothing about the events.
- **Travel time**: an event with Apple Calendar's travel time shows it on its card, and the event editor's **Travel time** sets it (none, 15 or 30 minutes, an hour, or the event's own).
  Changed, it's saved with the event where Apple's apps read it; taken off, where the trip starts goes with it.
  The Day and Week grids show it as a band above the event. The time to get there counts as busy in Find a Time, meeting polls and the times you send.
- **Reminders you dismiss or snooze**: a reminder's notification has **Dismiss** and **Snooze 10 Minutes** (desktops, Android, iPhone;
  not while the app lock is on). Dismissing it, or tapping it, tells the calendar it was seen, so your other devices stop reminding too: on CalDAV, Pinal, JMAP and Microsoft 365 calendars.
  Exchange (2013 and later) is told too. On Google, Proton, Tuta, Microsoft 365 and Exchange calendars, dismissals and snoozes are also kept in a message in your account's Picacho folder ("Picacho: dismissed reminders"), which Picacho on your other devices reads.
  A snooze goes off here again, and on all these calendars also on your other devices;
  a subscribed calendar's waits on this computer. A reminder dismissed on another device doesn't go off here, and one already showing is taken away (on desktops, Android and iPhone).
  Reminders on arriving at or leaving a place, made in other apps, show in the event's details and in its editor's **More Details** (**Reminders at a place**, `arrive: Office <geo:52.52,13.40>`, `depart: Home`), where they can be added for your phone's calendar app: Picacho itself doesn't follow where you are.
- **More Details** (the event editor, on CalDAV and Pinal calendars): who takes part and how (`speaker: Name <name@example.com>`), places (`parking: Garage <https://…>`), equipment and rooms (`projector: Beamer`), formatted notes (HTML, or the address of a page), links (`describedby: Agenda <https://…>`), topics, groups, related events with a gap (`finishtostart PT15M: event UID`), data for apps (`application/ld+json https://schema.org: {…}`) and reminders at a place.
  A line left as it was is kept exactly as written. Formatted notes given only by address are read when you choose **Load Formatted Notes**, never on their own.
- **Default reminders on CalDAV** (Settings → Calendar → **Default reminders**, for servers that keep them, such as iCloud and Apple's Calendar Server): the reminders new events in each calendar get, on every device, and under **All-day events:** those new all-day events get (at 9:00 on the day, the day before, or a week before), and under **Tasks due at a time:** and **Tasks due on a day:** those new tasks get, before they're due.
  Events given the old defaults remind with the new ones; choosing **Never** for one keeps the defaults off it.
- **Invitations to shared calendars and address books on CalDAV and CardDAV** (Settings → Calendar → **Invitations to calendars**, and Settings → Contacts → **Address books**): servers that share by invitation (Apple's Calendar Server, SabreDAV, Baïkal) leave one in your notifications;
  Picacho looks for them every 15 minutes while it runs, and **Check now** looks at once.
  Each shows its name, who shared it and the access it gives; **Accept** adds it to your calendars or address books, **Decline** turns it down.
  A new calendar invitation is also noted under **Shared calendars**. A calendar shared with you has **Leave** in place of Delete, and isn't shared on.
- **Invitations to shared calendars, task lists and address books on JMAP** (the same places, for servers that ask first, as Picacho Server can):
  each shows what its owner wrote, and **Add a comment** opens a field for a few words they see with your answer.
  They come at once where the server pushes changes, else within 15 minutes.
  Invitations to calendars show where the account's calendars are connected, and those to address books where its contacts are.
  One the same server also gives over CalDAV or CardDAV, for the same sign-in, is listed once.
  **Answers to your invitations** lists who accepted or declined what you shared, with their comment, until you **Dismiss** each.
- **Delegates on CalDAV** (Settings → Calendar → **Delegates**, **Manage delegates**, for servers with calendar delegation: Apple's Calendar Server, SabreDAV, Nextcloud, Baïkal, DAViCal): lists who may **Read** or **Read & write** your calendars, to change their access or **Remove** them;
  **Find** looks for someone new among the server's people, added with the access chosen under **New delegates may**.
  **Calendars you manage for others** lists people who made you their delegate; turning one on shows their calendars beside yours, named "Calendar (Owner)", which you may change only as a Read & write delegate.
  An event you make there with guests is organized by its owner and sent by you (their apps show "on behalf of");
  guests' answers go to the owner. Their calendars can't be renamed, deleted or shared from Picacho.
  Each CalDAV calendar account has its own delegates, under it in Settings → Calendar.
- **Instant calendar and contact updates** (WebDAV Push): where the CalDAV or CardDAV server offers it and instant notifications reach Picacho (Settings → General), each calendar and address book is subscribed to pushes through the same push service as JMAP accounts, and a change made elsewhere is read within half a minute while Picacho runs.
  Settings → Calendar → **Instant updates** says, for each CalDAV account, whether its server pushes.
  On iPhone and iPad a calendar or address book of up to 2,000 items is read as the push arrives;
  a larger one when iOS next gives Picacho time in the background, or when you open it.
  Subscriptions last a week and are renewed; turning instant notifications off removes them from the server.
- **Calendar, task list and address book sharing** (Settings → Calendar and Settings → Contacts, **Share** beside a calendar or an address book you may change;
  in Tasks, **Share** under a JMAP task list shown): lists who it's shared with on its server and how — **Free/busy** (calendars only: when you're busy, nothing more), **Read** or **Read & write** — to change their access or **Stop Sharing**, and **Find** looks for someone new among the server's people by name or address.
  CalDAV and CardDAV servers that share by invitation (draft-pot's resource sharing on SabreDAV and Baïkal, Nextcloud's own, and Apple's Calendar Server for calendars) are asked to share there, so the person gets the server's invitation and the share shows as "(invited)" until they accept it, "(declined)" if they don't;
  **Free/busy** alone, which those don't have, is still granted through the server's access control where it has one.
  Other CalDAV and CardDAV servers share by WebDAV access control (RFC 3744); people are found among the server's principals;
  JMAP servers (Stalwart, Cyrus, Fastmail) by the calendar's or address book's `shareWith` (RFC 9670), with people found in the server's directory: individuals and groups, never rooms, resources or yourself.
  A JMAP server's task lists are shared the same way (their `shareWith`), to **Read** or **Read & write**.
  Calendars, task lists, address books and folders others share with you are named with their owner's name from the directory where the server says who owns them (RFC 9670 `principals:owner`), and the owner isn't listed among those it's shared with.
  On a JMAP server, changing one person's access changes only theirs, and rights Picacho doesn't show (such as letting them share it on) are kept while they may read and write and taken away when given less.
  A JMAP server without a directory of people offers no sharing. **Google** calendars you own are shared by their access list: someone by address (Google emails them), and the list also shows a group, everyone at your domain or the public with the access Google gives them;
  calendars of others' you only use aren't offered. **Microsoft 365** calendars are shared by their permissions (people by address, and your organization, which can't be removed: **Stop Sharing** sets it to see nothing);
  a delegate stays one while Read & write is chosen. **Exchange Server** calendars and its Contacts folder are shared by their folder permissions (people by address, everyone in your organization and people outside it, which likewise can't be removed);
  levels that already give the access chosen, and custom ones, are kept as Exchange has them until changed, and Exchange refuses someone it doesn't know.
  **Google Workspace** contacts are delegated whole, so they're only shared to Read & write;
  the first time, Google asks in the browser for permission to manage delegation, which only accounts its administrators allow have (personal Google accounts can't, and when Google refuses Share isn't offered again until the contacts are connected again).
  For Google, Microsoft 365 and Exchange, **Find** offers the address typed, your contacts in Picacho, and those the service finds: your Google contacts, people you work with and your organization's directory (Microsoft 365), or the organization's address list (Exchange).
  Microsoft 365 address books can't be shared from Picacho: Microsoft Graph has no permissions for contact folders.
  **Proton** calendars you own (not those shared with you, subscribed or holidays) are shared with other Proton users by address, to **Read** (see every event) or **Read & write** (change them too);
  they get an invitation to accept in a Proton app, listed as "(invited)" until they do and "(declined)" if they don't, and choosing an access again asks someone who declined once more.
  Proton checks they're a Proton user as they're invited. **Stop Sharing** takes someone off (Proton may ask for your password first) or takes the invitation back;
  what they already saw stays readable to them. **Search the server** in Contacts also searches a JMAP server's directory: people and groups with an address are added for suggestions until contacts are read again, editing one keeps a copy on this device, and removing one never touches the server.
  **Zero-access Pinal Mail** calendars and address books are shared with other zero-access accounts on the same server, by address, to **Read** or **Read & write**; Pinal's servers can't read what's shared.
  The other person's key is shown before you share: compare it with **Your key** in their Settings → Accounts, as it comes from the server.
  If it changes later, the panel says so, and nothing more is shared with the new key until you choose their access again.
  **Stop Sharing** gives the calendar a new key and seals everything in it again.
  One shared with you says who shares it and has **Leave** in place of Delete; only its owner renames it or shares it on.
- **Show when I'm busy** (Settings → Calendar, on zero-access Pinal calendars; off by default): publishes the times your own calendars make you busy, for the next 180 days, so people finding a time to meet see them, never with what.
  Pinal's servers can read these times. Turning it off, or disconnecting the calendars, takes them back.
- **JMAP calendar servers** (Settings → Calendar, for the calendar server and each source under More Calendars that is a JMAP account): **Addresses for invitations** lists the addresses the server knows as yours in events, the default first.
  Type an address in the field below and **Add Address in Field**; **Use Name Below**, **Make Default** and **Remove** change one on the server.
  New events go to the calendar the server keeps as your default until you choose one in **New events go to**, which is then saved on the server too.
  Events repeating in another calendar system (Hebrew, Chinese, Islamic…), with what a date that calendar lacks becomes, or with weeks starting on another day, repeat as the server says.
  The server's notices about shared calendars come newest first, 100 at a time.
- **Calendar** and **Contacts** open as views of their own in the desktop sidebar and from the Mailboxes screen on phones.
  The calendar has **Agenda**, hour-by-hour **Day** and **Week** time grids (with overlapping events placed side by side and an all-day strip), a **4 Weeks** grid (from this week, a week a step;
  not on phones, where a tablet has it), a **Month** grid and a **Year** of twelve small months with the days that have events marked, with Previous, Today and Next;
  a month's or year's day opens it, a year's month name opens the month, an event opens it in the editor.
  A tablet lays the calendar out as a computer does (a week's seven columns side by side rather than scrolling sideways, events in the month's cells), and as a phone only where its window is narrower than a small tablet.
  On a tablet at least as wide as an iPad held sideways (or a large iPad upright), the event, task and contact editors open beside Calendar, Tasks, Contacts and Notes, which keep the rest of the screen;
  narrower, and on phones, they cover the screen. With a mouse, an event of a calendar you can change is dragged to another time on the Day and Week grids (snapping to quarter hours), its bottom edge dragged to change when it ends, and it is dropped on another day in the 4 Weeks and Month grids or the all-day strip to move it there, keeping its time;
  for a repeating event only that repeat moves, and the guests of an event you organize are sent the new time.
  **Print** (the printer button) prints the period shown: a month or four weeks as a grid of days with every event, a year as its months, a day, a week or the agenda as a list of each day's events with times and places (a day's with notes).
  The event editor's **Custom repeat…** builds daily, weekly (chosen weekdays), monthly (specific day(s) of the month or Nth weekday/day/weekday/weekend day), and yearly (chosen months plus day of month or Nth weekday) rules, ending never, after N times, or on a date.
- **Time-blocking from the inbox**: drag an email from the message list or a task from Tasks over the sidebar's **Calendar** and it opens (on the Week grid, from the Agenda or the Year) to drop it on: on the Day or Week grid it blocks out focus time where it's dropped (the grid shows where, and when, as it's dragged;
  half an hour for an email, an hour for a task (or as long as the task says it should take, to 8 hours), one after another for several messages, up to ten), on a day of the Month or 4 Weeks grid or the all-day strip at the first free time that day, and on the sidebar's Calendar itself at the next free time.
  **Plan** in the calendar's toolbar shows a planner beside the grids (under them on a narrow window, a phone or a tablet held upright) listing your open tasks and your flagged mail and unread Inbox mail (the workspace's), each dragged onto the calendar or blocked out at the next free time with its calendar button, which is also on each task in Tasks and **Block Out Time for This** in a message's menu (for keyboards, screen readers and phones).
  The planner says which already have focus time coming up. A block is an ordinary event, "Focus: <subject>", busy, in the calendar new events go to: an email's links back to it (a `mid:` URL, as tasks made from mail do) with who sent it in its notes, a task's names the task (`RELATED-TO;RELTYPE=SIBLING`), and its notes end with the same link (the `mid:` address, or `picacho-task:` and the task's id), which Google, Microsoft 365 and every other service keep, so the event editor's **Open Email** or **Open Task** opens it again wherever the calendar is.
  The notice's **Undo** takes the blocks away; if any of several can't be saved, none is kept.
  Free time is your working hours (Settings → Calendar; Monday to Friday 9:00–17:00 where none are kept) less what your calendars (every one, not only the workspace's) make you busy with: cancelled events, events marked free, events you declined and all-day events not marked busy don't count.
  Calendars not read in the last ten minutes are read again first; one out of reach is used as last read.
- **Second time zone**: the globe in the Day and Week toolbar chooses a second zone (a city like "Tokyo" or a zone like "Asia/Tokyo", suggested as it's typed), whose hours the time grid shows beside yours, each at the hour here it falls in, with **+1** or **−1** where it's already another day there, and both zones' short names above them (their city and offset from UTC on hover);
  where daylight saving starts or ends in either zone during the days shown, the second zone's name is marked with `*` and says on which day the difference changes.
  **Remove** takes it away; it's kept for next time.
- **Meeting polls** (Settings → Calendar → **New poll**): find a time with people whose calendars you can't see.
  Give a title, who to ask (addresses, separated by commas), where, the length (15 minutes to an hour and a half), and choose two to ten of the free times offered (your working hours over the next two weeks, at most two a day, as your calendars make you busy;
  **Look again** reads them again). The poll goes by mail from the account chosen, its subject "Pick a time: <title> (#k2m3n4)", listing each time in your time zone.
  People answer by replying: **Answer for each time** opens a reply listing every time with `yes` beside it to change to `maybe` or `no`, and **Only this one works** beside a time answers yes to it alone;
  a reply with lines like `2. no` or `yes: 1, 3` works from any mail app, in any language Picacho has.
  Picacho reads replies as they're downloaded (every minute while the window is open, and in the background);
  a newer reply from someone replaces their answers, and quoted text doesn't count.
  A poll settles when everyone has answered, or when it closes (after 2, 3 or 7 days, and before its first time) with at least one answer.
  The time chosen is one still ahead and still free in your calendars, with the fewest no's, then the most yes's, then the most maybe's, then the earliest.
  With **Send the invitation by itself** on (the default), that time goes out at once as an invitation to everyone asked, saved in the calendar new events go to (with no calendar set up, by mail alone);
  otherwise a notice says the answers are in. Each poll lists its times with how many said yes, maybe and no;
  pressing one sends its invitation, after asking. **Stop** ends a poll without telling anyone;
  **Remove** forgets a finished one. The poll also goes as a calendar poll (`poll.ics`, iCalendar VPOLL), so people whose calendar app takes polls can vote there;
  those votes count as replies do. Those people's calendar apps are sent the time chosen once it's decided, and an app asking for the poll again (REFRESH) is sent it, once a request.
- **Polls from others** (a calendar poll, VPOLL, in a message): the card above the message shows its times, who runs it, when voting ends and how the votes stand.
  Where it asks one of your addresses and is still open, choose **Yes**, **Maybe** or **No** for each time and **Send Votes**: your votes go to its organizer by mail, from that address.
  Sending again replaces them. Where the poll asks for busy times too, **Send my busy times** adds yours over its times (from your calendars, nothing more).
  A poll that asks for another kind of vote than one time winning is shown but can't be voted in.
  A decided poll shows the time chosen.
- **Proton calendar links** (Settings → Calendar, **Links** beside a Proton calendar you own): addresses anyone can add to their calendar app to follow the calendar, showing **Busy times only** or **All details**, each with a label of your own.
  **Make link** makes one with the label typed (five a calendar at most), **Use label** gives a link the label typed, **Copy link** copies it, and **Delete** stops it working.
  A link is a secret: anyone who has it sees what it shows.
- **Proton contacts** (Contacts, with a Proton account's contacts): its contact groups are groups here, with the contacts in them as members;
  adding or taking members, renaming and deleting a group changes it at Proton (a group can only have your Proton contacts in it, and deleting it leaves them).
  A Proton contact's editor has **Encryption through Proton**: **Encrypt mail to them**, **Sign mail to them** and **Format** (PGP/MIME or Inline), each **Always**, **Never** or **Proton's default**, and **Send as** (plain text or HTML, for mail that isn't signed or encrypted).
  With several addresses, **Settings for** chooses one address, or all at once. Mail sent through Proton follows them, from Picacho and Proton's apps.
  Turning encryption on pins the public key Picacho has for each of their addresses that has none pinned.
- **Proton calendars and contacts as they change**: while Picacho follows a Proton account's changes (Settings → the account → **Check Proton for changes**), a change made in Proton's own apps to its contacts, its calendars, or any calendar's events or reminders is read here at once, rather than at the next check.
- **Tuta birthdays and contact lists**: calendars kept on a Tuta account include **Birthdays**, made from the birthdays of the account's Tuta contacts (as Contacts has them, where Contacts reads the same account, and again each time it does;
  otherwise read from Tuta each time the calendars are): an all-day event every year (a birthday on 29 February without a year falls on leap years), named for the contact (else their nickname, company or address), read-only, left out of free/busy, and never written to Tuta;
  it can't be renamed or deleted, only hidden, and a birthday changes on its contact.
  Contacts kept on a Tuta account include its contact lists (its own and those shared with it, at most 200, 5,000 addresses each) as groups whose members are addresses.
  Saving a group there makes or changes a Tuta contact list: its name, and each member's address (a member who is a contact by their first address;
  addresses typed as they are, checked, each once). A list shared with you to read only can't be changed;
  **Delete** on a list shared with you leaves it, and on your own deletes it.
- **What Tuta doesn't do, done here** (a Tuta account's calendars and contacts): Tuta has no free/busy, so **Find a Time** shows your busy time from your Tuta calendars and working hours, and someone who shared a Tuta calendar with you as busy as that calendar says (others show as not known).
  Tuta's servers don't apply answers to invitations: a guest's answer to your event, an organizer's change or a cancellation reaching the Tuta inbox updates the event in your Tuta calendar (from the guest or organizer the event has, checked by their domain or by Tuta's verified key), and Calendar notes it;
  new invitations wait for your answer in the message. Tuta has no tasks: Settings → Calendar → **Tasks** (off until turned on) keeps the account's task lists in its Tuta Drive, end-to-end encrypted, a file per task in Picacho/Tasks (Tuta's apps don't show them;
  turned off, they stay in Drive and leave this device). Tuta doesn't share the address book itself: Settings → Contacts → **Address books** (**Show**) lists the account's contact lists beside its contacts, and **Share** gives other Tuta users one to read, to change, or to share on (**Rename** and **Delete** too;
  deleting one shared with you leaves it); contact lists other people shared with you are accepted or declined there.
- **Tuta calendars** (Settings → Calendar, with a Tuta account's calendars): **Subscribe in Tuta** makes a calendar in your Tuta account from an iCalendar address (`https://` or `webcal://`), named as you type or after its server;
  its events are copied into it every half hour while Picacho or its background process runs (only what changed, as Tuta's own apps copy subscribed calendars), and **Read now** copies them again.
  A subscribed calendar is read-only here. **New events remind** sets each calendar's default reminders (at the start, 10 minutes, an hour, a day or a week before;
  kept by Tuta, which its apps use too), which a new event in that calendar starts with.
  A calendar someone shared with you can be given a name only you see: type it in the name field and choose **Rename** beside it.
  **Share** lists people invited who haven't answered yet as invited; removing them takes the invitation back, and changing their access sends it again.
  Access is **Read**, **Read & write**, or **Read, write & share**, which also lets them invite others and take people off (never the owner);
  a calendar shared with you that way has **Share** too. **Invitations to calendars** lists calendars other Tuta users shared with you and haven't been answered (with who sent each and the access it gives): **Accept** adds the calendar to yours, **Decline** turns it down.
  The list is read with the calendars, and at once when an invitation arrives while Picacho follows the account's changes.
  Beside a calendar shared with you, **Leave** (in place of Delete) takes it out of your calendars and leaves it with its owner, who can invite you again.
- **Free/busy with Proton**: with a Proton account's calendars, the event editor's guests and Find a Time show when Proton users are busy, as Proton Calendar tells it; someone who keeps their busy time private, or who isn't a Proton user, shows as unknown.
- **Proton calendars shared with you** (Settings → Calendar → **Calendars shared with you**): calendars other Proton users share with you, with who shares them and whether you may change them, to **Accept** (it joins your calendars) or **Decline**.
  Accepting checks the invitation is signed by the key you pinned for the sharer in your Proton contacts;
  when it isn't, it isn't accepted, and when you pinned none, Picacho says it couldn't check.
- **Proton Meet links for events**: an event in one of your Proton calendars has **Add a Proton Meet link**; turned on, saving makes a Proton Meet meeting for it and puts its link in the event, for guests to join. Renaming the event renames the meeting; turning it off takes the link off the event and leaves the meeting.
- **One repeat of a Proton invitation**: answering just one repeat of a series (from its invitation) makes it an event of its own in your Proton calendar with your answer; the rest of the series keeps its answer, and the organizer gets your answer by mail.
- **Show me as** (the event editor): **Busy** or **Free**. A free event doesn't count in Find a Time, meeting polls, the command line's free/busy or Tuta's busy time. All-day events start as free unless marked busy. It's kept on CalDAV, Google, Microsoft 365 (whose tentative, away and working elsewhere stay as they were unless changed here) and JMAP calendars.
- **Repeating events with exceptions**: events from older apps that leave out times by a rule (EXRULE) don't show those times, and keep the rule when edited here. Apple's apps on iPhone and iPad, which have no such rule, get those times as removed ones (two years ahead).
- **Event series** (iCalendar series, from calendar apps that make them): events, tasks and notes made ahead from a first one each show as themselves.
  On a CalDAV calendar you can change (jCal and xCal ones too) or a Pinal calendar, Picacho makes the next ones as the series asks (how far ahead, how many), unless the series has guests: their invitations are the organizer's to send.
  Moving the first event of a series ends the series there.
- **Booking links** (Settings → Calendar → **Booking links**): pages where people book a time with you themselves.
  **Cal.com** (an API key from Cal.com's Settings → Developer → API keys; a self-hosted server's API address if you run one) lists your event types with their links, makes new ones (title and length), hides and shows them, and deletes them.
  **Nextcloud** (the server, your user name and an app password) lists the Calendar app's appointments, makes new ones open during your working hours and booked into your personal calendar, and deletes them.
  **Proton** (a Proton account signed in without Bridge) lists your Proton Calendar booking pages with their links, makes new ones (a week of your working hours, repeating weekly, in your first calendar) and deletes them;
  a page whose link can't be verified as yours is listed without it. A Proton page also has **Book at least** (any time, 2 hours ahead, from the next day, or 2 days ahead;
  2 hours unless chosen), **Busy time from** (which of the account's calendars keep people from booking;
  the page's own always does) and **Add a Proton Meet link** (Proton makes a video meeting for each booking);
  A page also has **Notes** and **Place** (Cal.com's and Nextcloud's too) and, where you have several Proton calendars of your own, **Bookings go in**.
  **Edit** changes these (not the calendar), its title and its length (a new length makes its times again from your working hours).
  **Your own link** keeps pages made elsewhere (CalDAV servers and Pinal accounts have no booking pages of their own) by title and address.
  Each link has **Copy link** and **Open**, and the composer's **Insert Available Times** offers the links not hidden, to insert one where the cursor is.
  Keys and passwords are kept in the system keychain; removing a service leaves its pages as they are.
- **Join Meeting**: an event with a video meeting shows a one-click **Join** — **Join Zoom**, **Join Google Meet**, **Join Microsoft Teams**, **Join Jitsi Meet**, **Join Webex**, **Join BigBlueButton**, or **Join Meeting** for another service — in the event editor (beside where it is, following the place and notes as they're typed), on an invitation's card, in the Calendar's Agenda and Summary's Coming Up (where it joins without opening the event), in the desktop widget window, in the Calendar widgets (KDE Plasma, Windows, Android and iOS, but the smallest), and as a button on its reminder's notification (Linux, Windows, macOS, Android, iOS).
  The meeting is found, in order, in the event's CONFERENCE (RFC 7986; video ones first, on any service), the meeting properties Google, Microsoft and Proton add, then the first link to a known service in its place, its URL, its notes and their HTML;
  links in Outlook's Safe Links are looked through. Only `https` links are ever opened, in the browser or the service's own app.
  With **Hide mail outside Picacho** on, notifications and widgets carry no meeting link.
- **Contact panel** (desktop; the panel button at the right of the reader's toolbar, ⌥⌘I/Ctrl+Alt+I, or View → Toggle Contact Panel;
  remembered): a drawer beside the open message about its other person (who sent it, or the first person you sent it to).
  Their contact card (name, organization and title, phones, other addresses, birthday) with **Email** and **Edit Contact**, or **Add to Contacts** with their name and address filled in;
  what their signature says (job title, organization, phone numbers, postal address;
  from the newest of their messages with a signature: the one the client marks, or below "-- ", or after a sign-off such as "Best regards," at the end;
  never the quoted message), under **Found in their signature** with **Add Contact** (saved at once to where new contacts go), or for someone already in your contacts only what their card lacks or says otherwise, under **Newer in their signature** with **Update Contact** (a new title or organization replaces the card's, phone numbers and addresses are added, a name only where the card has none);
  **Review** opens it in the contact editor first, and the close button hides it until Picacho quits (signatures in English, Spanish, German, French, Portuguese, Japanese, Chinese, Russian, Arabic and Hebrew;
  the message open is read as shown, so a decrypted message, or one not kept for offline reading, counts too;
  on phones and tablets, and where the panel is open but the reader is alone in a narrow window, the same suggestion is a banner above the message, with the same buttons);
  their latest mail with you (from or to them, in the workspace's accounts, Spam and Trash aside, the open message left out), each opening in its mailbox;
  the attachments of that mail, each opening with its app, and **Browse all their attachments** (the Attachments view for them);
  and events ahead (four months) that they organize or are invited to, each opening the calendar on its day.
  Where the reader is narrower than about 840 points, the panel covers the email's right edge instead of narrowing it;
  with the reader alone in a narrow window it isn't shown.
- Calendar: tasks from CalDAV servers (VTODO) and JMAP servers (JMAP for Task Lists;
  lists that are hidden or not subscribed to aren't shown) are listed in Settings → Calendar, and can be added (with a due date or none), edited, marked done and deleted.
  A repeating JMAP or CalDAV task shows the occurrence to do; marking it done completes that occurrence and shows the next (undo opens it again).
  A new name, notes, priority or tags apply to every occurrence, a new due date to that occurrence alone.
  Exchange, CalDAV, Pinal and Proton or Tuta Drive task lists take a repeat from the task editor (a due date first: the task repeats from it);
  clearing it leaves the task due when the occurrence shown was. Tasks' reminders (CalDAV VALARMs, JMAP alerts) are shown with the calendar's.
  Rules made elsewhere with complex RRULE clauses are expanded and kept as they were;
  the editor's repeat choices cover daily, weekly, monthly, yearly, and custom rules across all four frequencies (intervals, weekdays, months, days of month, Nth weekday/weekday/weekend day, and ends).
  Moving an event to a guest's proposed time sends every guest the new time, and they answer again.
- Tasks: the sidebar's Tasks entry (Mailboxes → Tasks on phones; on a tablet, the lists and tags beside the tasks as on a wide window, a fingertip tall) shows every source's tasks: Today (with what's overdue above it), Upcoming, Overdue, All, and Completed, the tasks done lately (up to 300 per source, for 90 days): those done here, and those done on the servers, read when Completed is opened;
  each can be made to do again. Marking a task done, or adding one from an email, can be undone from the notice.
  Chips show one list's tasks or one tag's; on a list that takes tasks, "New tasks go to this list" makes it where new tasks go.
  The field at the top adds a task (in the list or with the tag shown) with a due date typed as 2026-11-24, 2026-11-24 17:00 or in words;
  New task and Edit open the editor: name, due date, notes, priority (none, low, medium, high: PRIORITY 9, 5 and 1), tags (comma-separated) and list.
  Moving a task to another list keeps everything it has (reminders, other apps' properties, its link) and takes its subtasks along;
  within a JMAP account it just changes lists, and within an Exchange mailbox it moves to the other folder.
  Subtask adds a task under another (RELATED-TO; Google Tasks' `parent`), listed under it.
  **Add to Tasks** (the reader's toolbar, a message's menu) makes a task about the message at once, named after its subject, where new tasks go;
  **Add selection to Tasks** (the reader's menu over chosen text) puts the text in its notes.
  **Extract Action Items** (a message's menu) reads its conversation (the first message and the newest 23, each without its quote and signature) for deadlines and action items and adds a task for each at once, where new tasks go: requests ("Could you send the signed contract by Friday?" becomes "Send the signed contract by Friday", due that Friday), items under a heading such as "Action items:" or "Next steps:", unticked checkboxes ("[ ] book the room"), lines marked "TODO:" or "Action:", deadlines ("The report is due next Friday"), and in your own messages what you said you'd do ("I'll send the slides by Monday");
  courtesies ("Please let me know if you have any questions", "Please find attached") aren't tasks.
  Due dates are read against the day each message was sent (today, end of day, tomorrow, a weekday, next Friday, end of the week or month, next week, March 3, 2026-03-15, 3/15, with a time such as 5pm), "ASAP" and "urgent" make a task high priority, and each task's notes hold the sentence it came from and who wrote it, with a link back to its message.
  The rules read English. On a computer where the summary model (Qwen3 1.7B, downloaded for Summaries or Writing help) is installed, it reads the conversation too, in any language and however a request is worded ("It would really help if the final numbers reached me before Thursday", "¿Podrías enviarme el contrato firmado antes del viernes?"), while the notice says "Reading this conversation for action items…" (a few seconds);
  its tasks come first, then the rules' it didn't find. A task it suggests is kept only when the sentence it gives is in the mail word for word, and the date is read from the mail's own words (by the rules, then the date model where **Understand typed dates** is on) against the day the message was sent, never worked out by the model;
  "urgent", "ASAP" and the same in the translated languages make a task high priority.
  Where it can't read, the rules' tasks are added as before; phones use the rules (their smaller model doesn't keep to the answer's form).
  All of it runs on the device; the notice's **Undo** takes the tasks back, and extracting again adds none twice.
  Encrypted mail (OpenPGP, S/MIME, or kept encrypted by its mailbox, as Proton's is) is left out, so its words never reach a task server.
  Such a task links back to the message (an RFC 2392 `mid:` link, in its URL), and Open email opens it again.
  Under Task services, an Outlook account on Microsoft Graph adds Microsoft To Do, and a Google account Google Tasks: the provider asks once, in the browser, for access to tasks;
  the service's lists then appear with the others. A To Do task's steps are its subtasks (a subtask added there is a step).
  What a service doesn't keep is kept by Picacho on this computer: a Google task's priority and tags, the time of day a task is due (both keep only the day;
  the time stays as long as the service has it due that day), and a To Do step's notes and due date.
  In Settings → Workspaces, a workspace that shows chosen calendars lists task lists among them, marked (tasks).
  **Exchange tasks** (EWS): with an Exchange Server account's calendars in Settings → Calendar, or added under Task services on their own, the mailbox's Tasks folder and the task folders inside it are task lists, and their tasks are read, added, edited, moved, done, made to do again and deleted at Exchange (into Deleted Items, as Outlook does).
  Exchange keeps a task's name, notes, categories (its tags), a three-step importance and a due day;
  the rest of what Picacho's tasks have — the exact priority, the time of day it's due, its parent (subtasks) and its link — is kept on the task itself, in properties of Picacho's own, so Picacho on your other computers reads it back and Outlook leaves it alone.
  Its reminder and start date stay as Exchange has them; its status is Exchange's own (Not Started, In Progress, Waiting on Others, Completed), and a deferred one shows as not started and stays deferred until another status is chosen.
  A task added there (or in an Exchange account used both ways) isn't listed twice: an account added under Task services keeps the tasks, and its calendars' source leaves them to it.
  **Repeating tasks**: an Exchange list's editor offers **Repeat** (never, daily, weekly, monthly or yearly, from the day the task is due: its weekday, its day of the month, its date);
  a rule made in Outlook is shown as it says it ("every 2 weeks on Monday", "the last weekday of the month", until a date or so many times) and kept unless another is chosen, as are Outlook's "a week after it's done" tasks.
  A repeating task without a due date is due from today. A repeating task is listed with how it repeats;
  marking it done finishes that occurrence and brings the task back, due next (Exchange leaves a done copy, listed in Completed;
  where Exchange doesn't move it on, Picacho does the same). Rules Exchange can't keep (several days of the month, week numbers, other calendar systems) are refused, saying so;
  lists elsewhere don't take a repeat rule from the editor. **Lists**: **New list** (the Lists heading, or the chips on narrow windows) makes a list where the service keeps lists of its own — Exchange (a task folder inside Tasks), a JMAP server that keeps tasks, Microsoft To Do and Google Tasks — choosing the account where there are several.
  With a list shown, **Rename list** and **Delete list** (which asks first) change it on its service;
  deleting takes its tasks along (Exchange keeps them in Deleted Items) and out of the Completed history, and new tasks go elsewhere if they went there.
  A service's own list (Exchange's Tasks, To Do's and Google's first list, a JMAP server's default) stays as it is.
  A list's name is one line of up to 255 characters.
- **Tasks in Proton Drive** (Settings → Calendar, **Tasks** under a Proton account's calendars;
  off until you turn it on): Proton Calendar keeps no tasks, so Picacho keeps them in the account's Proton Drive, end-to-end encrypted: each task list a folder in Picacho/Tasks (a first one, Tasks, is made where there's none), each task a file of its own.
  They work as any other account's tasks: lists made, renamed and deleted, tasks added, edited, moved between lists, done and deleted;
  a task changed on another device meanwhile isn't written over. Proton's own apps don't show them.
  Turning it off removes the lists and tasks from this device; they stay in Drive.
- **Board** (Tasks, the list and board buttons beside Read now; remembered): the same tasks in columns, by **Status** — Not started, In progress, Waiting, Failed and Completed (the Completed history, newest first) — or by **Priority** — High, Medium, Low and No priority (open tasks only).
  The filter, list and tag chosen still pick which tasks show; Completed in the filters shows the history as a list.
  Each card shows when its task is due (overdue in red), its priority or status (whichever the columns don't), its list, tags, whose subtask it is and how many subtasks it has;
  a task that says how long it should take (RFC 10051's estimate) shows that too, and a failed or waiting one why, where it says.
  The task editor's **Estimate** sets how long it should take, from 15 minutes to 8 hours, on lists that keep it (CalDAV, Pinal Mail, Proton and Tuta Drive, JMAP).
  clicking it opens the editor, and its ring marks it done. Dragging a card onto another column moves its task there: done (into Completed, as its ring does), opened again from Completed straight into the status it's dropped on, under way, waiting, failed, not started, or given that band's priority (high 1, medium 5, low 9;
  a task keeps its own priority if it's already in the band, a 2 staying a 2). The card shows in its new column while it's saved;
  cards moved meanwhile wait their turn, and the notice's **Undo** puts a task back where it was, its exact priority included.
  Each card's **Move** button (…) lists the columns for the keyboard, screen readers and phones, where cards aren't dragged.
  A column shows its first 100 cards, with **Show all** for the rest. The task editor's **Status** sets it too (done is the ring's).
  Where a status is kept: CalDAV and Pinal Mail as the VTODO's STATUS (IN-PROCESS for in progress, kept when the task is edited with its PERCENT-COMPLETE; FAILED for failed, and another app's PENDING kept while the task stays not started;
  waiting is NEEDS-ACTION with `X-PICACHO-TASK-STATUS:WAITING`, which other apps read as still to do, and another app starting or finishing the task wins);
  JMAP as `progress` (`in-process`, `failed`; waiting as `needs-action` with the vendor property `pinal.tech:waiting`);
  Exchange and Microsoft To Do as their own status (In Progress, Waiting on Others, To Do's `inProgress` and `waitingOnOthers`; neither has failed, which goes as not started);
  Google Tasks and To Do's steps, which keep only whether a task is done, on this computer (until it's done at the service).
- Several calendar and contacts sources at once: Settings → Calendar → **More Calendars** and Settings → Contacts → **More Address Books** add another account's calendars or contacts beside the first (a mail account's provider — JMAP, Microsoft Graph, Exchange, Google through its Calendar and People APIs, Proton without Bridge — or another CalDAV/CardDAV server), each with **Read Now** and **Remove**.
  Everything shows together; **New events go to** picks any source's calendar, and moving an event to another account's calendar moves it there.
  **Subscribe** adds a read-only calendar feed (`webcal://` or an `.ics` address) read again hourly, every 6 hours, daily or weekly.
  Settings → Calendar → **Calendar files** imports iCalendar (`.ics`) and vCalendar 1.0 (`.vcs`) files once (**Import…**, into where new events go, or a calendar's own **Import…** in the list): each event is saved to the calendar's server, a repeating event with its changed repeats, and an event already there by its UID is replaced where it is;
  events the server refuses are counted and the rest still imported. **Export All…** and a calendar's **Export…** write its events and tasks (with their time zones) to one `.ics` file.
  Proton calendars are made, renamed and deleted from Settings → Calendar too, and take events with guests: Proton users among them get the event in their Proton Calendar at once, and everyone gets the invitation by mail from the calendar's address.
- **Connected Apps** (Settings → Connected Apps; computers and Android): lets apps on the same device use your calendars, task lists, notebooks and address books over CalDAV and CardDAV, from every account at once, as etesync-dav or Proton Bridge do: Thunderbird, Evolution and GNOME, KDE, macOS Calendar and Contacts, DAVx⁵, jtx Board.
  Everything is off until you turn it on, one thing at a time: **Let apps on this device connect** (the address apps use, `http://127.0.0.1:<port>/dav/`, is shown with **Copy**;
  the port is chosen the first time and can be changed); then each calendar, task list, notebook and address book to serve (none until chosen;
  one added later waits to be chosen; those of Pinal and Proton accounts say apps read them decrypted);
  then each app, under **Add an app**: its own user name and password, shown once, read-only if chosen, revoked with **Revoke**.
  Only apps on the device can connect (the server listens on loopback alone), and only with a password Picacho gave;
  web pages can't. A change an app makes goes to its account as one made in Picacho does, before the app is told it's saved;
  where the account can't be reached the app tries again. **Refuse while Picacho is locked** has apps get nothing while the app lock is on.
  It keeps serving while Picacho runs in the background (Settings → General), and on Android while its service runs.
  Turning it off revokes every app's password. Not offered on iPhone and iPad, which have This iPhone's Apps instead.
  **Collections** beside an app chooses which collections it sees (every one served, or those chosen).
  Apps that make a calendar, task list, notebook or address book (most offer **New Calendar**) have it made where new ones of its kind go in Picacho, and served;
  collections are deleted in Picacho, not by apps. Apps may also rename a collection and change its color (a task list or notebook whose account keeps no color keeps it on this device) and keep properties of their own on collections and items (PROPPATCH);
  copy, move and rename items within a collection or to another of its kind (a copy within one account gets a UID of its own;
  a move within a CalDAV or CardDAV account, or of a Proton event, is made on the server, keeping the item whole);
  put one item in several collections at once (bindings: the item goes with its last place);
  lock an item or a collection while they edit it, so other apps wait, even across a restart of Picacho;
  add items where Picacho names them; keep files on events, tasks and notes (managed attachments, for every repeat or one;
  at most 20 an item, 4 MB a file, 1,000 files and 256 MB for every app together);
  and ask when you're busy, from the calendars that app sees, and when others are, as your calendar account knows (apps seeing no calendar are told nothing), or when one calendar is busy.
  An event or task with guests that an app saves where you're the organizer invites them by mail from the account with that address, as Picacho's own invitations go: a new one invites everyone, a change tells those whose part of it changed (and those the app asks to tell again), a guest taken off, or a deleted event, tells them it's cancelled (taken off one repeat, they're told of that repeat alone), and the app sees who couldn't be reached;
  at most 100 guests an event. Accepting, declining or deleting an invitation in an app answers its organizer (unless the app says not to);
  an app can't change the rest of an invitation you got (its time, title or guests), only your answer, reminders and repeats you leave out.
  Events from the phone's own apps (This Phone's Apps, This iPhone's Apps) invite and answer the same way.
  When others ask an app when you're free, the time outside your working hours (Settings → Calendar) shows as away.
  Read-only apps send nothing. Invitations you get still arrive in your mail, not in the apps' scheduling inbox.
  Apps may read and write items as JSON or XML (jCal, xCal, jCard, xCard) instead of iCalendar and vCard text, ask for contacts as vCard 3.0 or 4.0, and see each calendar's description and time zone, your working hours, and how much room each collection takes.
  **Let apps share with each other** (off by default) lets an app that may change a collection give the other apps access to it, to read or to read and change, or take it away (WebDAV ACL and sharing as draft-pot, Apple's Calendar Server and Nextcloud do it), never more than an app Picacho made read-only may have;
  choosing an app's collections in Settings afterwards sets them anew. Picacho's own views show a bound item in the collection its account keeps it in.
  A done task changed in an app is changed in the Completed history too (opened again if the app says so), and one removed there leaves the history.
  What an app writes that its account can't keep (Google's, Microsoft's, JMAP's and Proton Calendar's formats drop an app's own properties, extra alarms, categories and the like) is kept on this device and comes back with the item, while what the account keeps is the account's: changed there, it isn't undone.
  When an app is added, its password panel offers **Set Up macOS Calendar and Contacts** on a Mac (a configuration profile, which System Settings offers to install under General → Device Management;
  it holds the password and is removed with **Done**) and **Set Up in DAVx⁵** on Android where DAVx⁵ is installed (its login, filled in).
  Neither is offered while Picacho's database opens only with a security key (Settings → Privacy → Local Database): apps could reach it only while a key had unlocked it.
  Organizations can turn it off with `DisableDavServer`.
- **Move Calendars and Contacts** (Settings → Backup & Sync): copies a calendar, task list, notebook or address book to another account's of the same kind, or moves it there with **Remove from where it was** (asked first): to leave a service set up as a CalDAV or CardDAV account (EteSync's bridge, say), or to keep it end-to-end encrypted in a Pinal or Proton account.
  Each item is written as an app writing it would be (what the account can't keep kept aside, as above);
  within one account the copies get UIDs of their own, between accounts they keep theirs, so replies to invitations still find them.
  Moving removes nothing unless every item was copied, then deletes the collection where its account allows (an account's first calendar, say, stays, empty).
- **This Phone's Apps** (Settings → Connected Apps; Android): puts the calendars, task lists, notebooks and address books you choose in the phone's own apps, both ways, without a second app: calendars in the system's Calendar (and the apps that read it), address books in Contacts, task lists in OpenTasks, Tasks.org or jtx Board (whichever is installed, chosen per list), notebooks in jtx Board.
  Off until you turn on **Show in this phone's apps**, then each collection is off until chosen.
  Each account appears in the phone's account list under its own name, what's kept in Picacho alone as **On this phone**.
  Picacho asks for the permissions an app needs the first time it's chosen. Changes made in those apps reach your accounts as Picacho's own do;
  an item changed in both places since they last agreed keeps Picacho's version, and the phone's change becomes an item of its own beside it.
  What the phone keeps there isn't end-to-end encrypted, even for Pinal and Proton accounts.
  Turning it off, or a collection, removes it from the phone's apps; your accounts keep everything.
  Tasks.org shows only lists from the sync apps it knows (DAVx⁵, EteSync and a few others), so Picacho's lists don't appear there yet.
  Not offered while Picacho's database opens only with a security key; organizations can turn it off with `DisableSystemBridges` (Android's managed configuration, docs/usage/managed.md), which removes Picacho's accounts from the phone's apps when it next starts.
- **This iPhone's Apps** (Settings → Connected Apps; iPhone and iPad): puts the address books, calendars and task lists you choose in Apple's apps.
  Off until you turn on **Show in this iPhone's apps**, then each collection is off until chosen.
  An address book goes to **Contacts** (iOS 18 and later): Contacts, Phone and Messages show it in a list of its own, read-only there, which can also be turned off in iOS's Settings;
  or to **Copy to edit**: a group of the contacts kept on the iPhone, both ways, refused when all of them are in iCloud (copying there would put them in iCloud).
  One address book goes one way, never both. Contacts reads the list from Picacho's database, so it isn't offered while the database is encrypted.
  A calendar goes to Calendar and a task list to Reminders, both ways, under "On My iPhone";
  iOS hides that while iCloud keeps the calendars or reminders, and then Settings says to turn it off rather than copy into iCloud.
  Notebooks stay in Picacho: iOS has no place for notes. Picacho asks for access to Calendar, Reminders or Contacts the first time one is chosen;
  refused, Settings offers **Open Settings**. Changes made in Apple's apps reach your accounts as Picacho's own do, while Picacho is open or when iOS next lets it run in the background (iOS decides when);
  an item changed in both places since they last agreed keeps Picacho's version, and the iPhone's change becomes an item of its own beside it.
  What iOS doesn't hold (other apps' properties, attendees, repeat rules EventKit can't express, a task's under-way or cancelled state) stays as Picacho has it.
  A contact's note is copied both ways in builds Apple granted its contact notes entitlement, and stays in Picacho otherwise.
  An occurrence of a repeating event deleted in Calendar is removed in Picacho too, when it falls from a year back to about three years ahead and at most five go at once (more at once is taken for iOS repeating the event differently, and nothing is removed).
  A repeating event changed in Picacho keeps its place in Calendar unless its times or repeat rule changed, or an occurrence changed in Calendar has to be undone;
  then it's made again there. Deleting Picacho's calendar, list or group in Apple's apps stops copying that collection and removes nothing from your account;
  so does every one of many items vanishing at once, which is copied back instead.
  A contact taken out of the group, rather than deleted, is put back in it. Events are read from five years back to ten years ahead, and those copied before, whenever they are.
  What iOS keeps isn't end-to-end encrypted, even for Pinal and Proton accounts. Turning it off, or a collection, removes the copy (or the Contacts list);
  your accounts keep everything. Not offered while the database opens only with a security key;
  organizations can turn it off with `DisableSystemBridges` (iOS's managed app configuration, docs/usage/managed.md).
