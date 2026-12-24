# Changelog

All notable changes to Picacho are recorded here. Each release's section is
its release notes: on GitHub, in the F-Droid repository and in the Flatpak's
metainfo. Versions follow [Semantic Versioning](https://semver.org). The
rolling beta has no version or section of its own.

Add changes under **Unreleased**; in the pull request that releases `X.Y.Z`
into the stable branch, rename it to `## [X.Y.Z] - YYYY-MM-DD` and set the
same version in `Cargo.toml`.

## [Unreleased]

### Added

- **Invitations to shared calendars and address books on JMAP servers.**
  Where your server asks people before something is shared with them, as
  Picacho Server can, the invitations are in Settings → Calendar and
  Settings → Contacts: accept or decline, with a comment if you like. When
  you share something, you see there who said yes or no, and what they wrote.
- **Zero-access calendars and address books can be shared.** Share one with
  someone else on Pinal Mail whose account is zero-access too, to read or to
  change. Pinal's servers still can't read it. Their key is shown so you can
  check it with them, and you're told if it changes. When you stop sharing,
  the calendar gets a new key. Calendars shared with you show whose they are,
  and can be left.
- **Show when you're busy from a zero-access calendar.** Turn it on in
  Settings → Calendar, and people finding a time to meet see when you're
  busy, never with what. Pinal's servers can read those times, so it's off
  until you turn it on.
- **Hidden calendar and address book names.** A zero-access account can keep
  their names and colors from Pinal's servers too (Settings, the account).
- **Zero-access Pinal Mail arrives at once.** New mail, and calendars and
  contacts changed on another device, show as they happen instead of at the
  next half-minute check. Instant notifications work for these accounts too.
- **JMAP servers can sign you in with an identity provider of their own.**
  **Sign in with the browser instead** now works where the server leaves
  signing in to another service, as Picacho Server with single sign-on does.
  If your administrator gave you a client ID for Picacho, enter it there.
- **Emoji in Sillymoji, or a font of your choice.** Emoji in Picacho and in
  the mail you read are drawn in Sillymoji, Pinal's own set, the same on every
  device (a 5 MB download the first time). Themes can choose another, beside
  their text fonts: Sillymoji Extended, with chess pieces, playing cards,
  runes and other symbols, the system's own emoji, or any emoji font you have
  installed.
- **Snoozed mail comes back with Picacho closed, over IMAP too.** Where the
  mail server snoozes mail itself (IMAP's SNOOZE), Picacho hands it over and
  the server brings it back at its time. Snooze until another time works the
  same way. On other servers nothing changes.
- **Filters can snooze mail.** Where the server allows it (Sieve's `snooze`),
  a filter can keep mail out of the way until a time of day, on the days you
  choose. With a folder too, the mail comes back there. Scripts written by
  hand can use it as well.
- **Signatures that other apps don't show as an attachment.** Picacho reads
  OpenPGP and S/MIME mail signed the new "unobtrusive" way. A signature that
  doesn't check out counts as none, so such mail shows as unsigned.
- **More domains set themselves up.** Picacho reads the configuration a
  domain publishes for mail apps (PACC), checked against its DNS. Adding an
  account now also names the servers it signs in to, above the password.
- **Domain health shows who may issue S/MIME certificates** for your
  domain's addresses (CAA `issuemail`, RFC 9495).
- **Permanent IDs from newer IMAP servers.** Folders renamed elsewhere and
  copies of a message are recognized on servers that only have the new
  OBJECTID+, with shared folders kept apart from yours.
- **Finds your organization's sign-in service.** When you add an IMAP or POP3
  account, Picacho asks your address's domain which service signs its people
  in (WebFinger, RFC 7033) and offers it in the form. It stays off until you
  turn it on. For Exchange it asks once you turn on **Sign in with your
  organization**, and fills the service in.
- **Complain to senders that ask for it.** Some senders name an address for
  complaints (CFBL-Address, RFC 9477). Where the message's signatures prove
  it's theirs, Report Abuse offers it. By default the sender gets only the
  message's ID and their own reference, enough to find it and stop writing to
  you, and you're told that they learn you complained.
- **S/MIME certificates that can't be revoked say so.** Some short-lived
  certificates state that their issuer publishes no revocation (RFC 9608).
  Picacho no longer looks for any: Check sender tells you, and a rule that
  wants revocation checked lets them through. One that contradicts itself
  isn't accepted.
- **Files inside winmail.dat.** Some Outlook senders' attachments arrive
  locked in a file called winmail.dat. Picacho now shows the files in it as
  the message's own attachments, so they open, preview, save, forward and are
  found by a search. Where the message's text is only in there, that shows
  too. Mail you already have shows them once you open it. Deleting or
  detaching one takes it out of winmail.dat and leaves the rest.
- **Outlook's meetings are invitations.** Meeting requests, answers and
  cancellations that Outlook packed in winmail.dat show as an invitation you
  can answer. Contacts, appointments and tasks attached as Outlook items are
  `.vcf` and `.ics` files other apps open too.
- **Files written into old mail's text.** Before mail had attachments, apps
  wrote files into the message (uuencode), which showed as pages of gibberish.
  They're attachments now, and gone from the text, in HTML mail too.
- **Signed files say who signed them.** An attachment that seems to be signed
  electronically (a PDF, an XML file, a signed container such as `.asice`, or a
  `.p7m`) says so under its row. **Check Signature** shows whose signature it
  is, and **Signature Details** what was checked: whether it was changed since,
  which of it is signed, who vouches for the certificate and when it was signed.
  A signature on its own (`.p7s`) finds the attachment it is of, and **Open
  Signed File** opens what a `.p7m` holds. A PDF says when something was added
  after a signature, as what's shown may then not be what was signed. Old
  signatures stay good after their certificate ends, where the file has what
  shows it. **Check Online** also asks whether the certificate was revoked, and
  the EU's trusted lists whether it is a qualified signature or seal under
  eIDAS. Nothing is asked until you do, and what can't be told is said to be
  unknown.
- **Security labels.** Mail an organization marks for its sensitivity (RFC
  7444), such as SECRET, shows the marking in its own colors across the top
  of the message, in the list and on paper. It's the sender's claim, and
  Picacho says so. An organization's policy can offer labels in the
  composer; replies and forwards start with the original's, or say where
  they differ. Proton and Tuta can't carry labels, so a labelled message
  isn't sent through them.
- **Who wrote a mailing list message.** Lists that send with their own
  address can name the writer apart (RFC 9057), and Picacho shows both. On
  mail that didn't come through a list, the name is marked as not verified.
  Your own mail to a list you get mail from names you the same way.
- **Voice mail, faxes and pages get an icon** where their sender says what
  they are (RFC 3458), and `has:voice-message` and `has:fax` find them. A
  voice note sent on its own is marked as a voice message.
- **Calendars in the order your server keeps.** Where a CalDAV server keeps
  your calendars in an order of its own (WebDAV ordered collections, RFC
  3648), Picacho lists them in it, and **Move Up** and **Move Down** change it
  there. Apple's calendar order still comes first where your calendars have
  one. Address books are listed in the server's order too.
- **Change your directory password.** For an LDAP directory you sign in to
  with a password, Settings → Contacts has **Change Password** where the
  server offers it. The new one is saved in the keychain, also for other
  address books that use the same sign-in.
- **See who a directory takes you for.** An LDAP directory's settings show
  who the server says you're signed in as, which helps with Kerberos and
  client certificates.
- **Directories send only what changed.** An LDAP server that keeps track of
  changes, such as OpenLDAP, no longer sends everyone each time. People stay
  the same contact when they're renamed there. On a computer, changes show
  as they're made.
- **Directory results in order.** Where a directory has more people than are
  kept or shown, you get the first by name, if the server can sort.
- **Your network's own DNS, encrypted when it offers that.** Settings →
  Network → Encrypted DNS has **My network's resolver** (RFC 9462): lookups
  are encrypted where the resolver proves it's the same one, and a line
  says whether they are now. Otherwise they go to the system's DNS as
  before.
- **DNS over QUIC.** Encrypted DNS can use it (RFC 9250) with Quad9 or a
  service you name, on UDP port 853 or the port you give.
- **Sign in to your organization with a certificate.** Where your
  administrator registered Picacho with a certificate (mutual TLS, RFC 8705),
  choose a key file that holds both. Tokens tied to the certificate work with
  Exchange and JMAP, and with calendar and contacts servers that share the
  sign-in.
- **Ed25519 and Ed448 key files.** An organization's sign-in takes them
  where its service lists them (RFC 9864).
- **Why a DNS lookup failed.** Sync Diagnostics' security checks and Domain
  health show what your DNS server says: blocked, filtered, an expired
  signature (RFC 8914).
- **Server filters can send mail on without failure notices.** Where the
  mail server has it (RFC 6009), **Send on** has **No failure notices**: if
  mail can't be delivered to the address, nobody is told.
- **Filter scripts can ask what the server has.** A script written by hand
  can use an extension after an `ihave` test (RFC 5463) without requiring
  it. Picacho also checks `environment`, `convert`, delivery reports and
  time limits, and names the line that uses an extension the script
  doesn't require.
- **Server filters can look in your address book.** Where the mail server
  has it, as Proton does, a filter can test whether a sender or recipient is
  in the address book the server keeps, so mail from strangers can go to a
  folder of its own.
- **Server filters can notify another address.** Where the server can, a
  filter sends a short email to an address you choose, such as your phone's,
  for each message it matches, with a subject you write or the message's own.
- **Clearer reports of failed DKIM signatures.** The card says what went
  wrong in words, and whether the signature asked for the report (RFC 6651).
  Domain health shows where your domain asks for such reports.
- **Warning about sign-in codes sent by someone else.** A message that wants
  you to enter a code at a sign-in page such as microsoft.com/devicelogin
  has a warning above it: a code you didn't ask for yourself can let someone
  else into your account. The page is the real one, so the link alone doesn't
  give such mail away. QR codes for such a page, in pictures shown or
  attached, get it too.
- **Servers can ask for a newer or stronger sign-in.** When a mail,
  calendar, contacts or storage server refuses a sign-in because it's too
  old or wasn't strong enough (RFC 9470), Picacho says so, and signing in again
  asks your organization's sign-in service for what the server wants. If
  the server still refuses, Picacho tells you instead of asking again.
- **Report Abuse.** A message's menu, under Sender, can report it to someone
  who can act on it: your own mail provider, or a domain that provably sent
  the message (its signature or server checks out, whatever the From line
  says). You see who gets the report and what is in it before anything is
  sent, and can send the headers without the text.
- **Web servers' names are hidden from the network.** Where a server
  publishes how (Encrypted Client Hello), Picacho's web connections, such as
  JMAP, calendars, contacts and pictures in mail, no longer show its name to
  whoever watches the connection. Works on Linux and Android with OpenSSL 4
  or later; choose Encrypted DNS as well, since lookups show the name
  otherwise.
- **Sign-ins tied to the connection over TLS 1.3.** Where a mail server takes
  SCRAM with channel binding, Picacho binds the sign-in to that very
  connection (tls-exporter, RFC 9266), and to the server's certificate where
  a server only knows that. A server that refuses both never gets an unbound
  sign-in instead.
- **S/MIME with Ed25519, X25519 and post-quantum certificates.** Certificates
  with Ed25519 and ML-DSA keys sign mail, and those with X25519 and ML-KEM
  keys encrypt it. Import one of each for your address: each does its part,
  and your signed mail tells others which to encrypt to. Mail goes to
  someone's ML-KEM certificate when you have one, and as before otherwise.
  Settings → Encryption names each certificate's key.
- **S/MIME certificates that say what their holder's app reads.** Where
  someone's certificate lists it (RFC 4262), your first encrypted message to
  them already uses AES-256 GCM if they prefer it, before they have sent you
  signed mail. What their signed mail says since then counts over the
  certificate. Encryption is never weaker than AES-256.
- **Blocklist warnings in Sync Diagnostics.** Run Checks and Domain health
  now have a DNSBL row: it turns red when Spamhaus, SpamCop or PSBL lists
  your domain, its mail servers or your outgoing server, and shows the
  list's reason. Lists your DNS server can't ask are named as not checked.
- **Source ports in feedback reports.** A spam or abuse report that gives
  the sending server's port (RFC 6692) shows it beside the address, so you
  can find the sender behind a shared address.
- **Emoji reactions.** Under a message you can now see the emoji people
  reacted to it with and who did, and add your own from a row of emoji.
  Reactions from Gmail and from apps that follow RFC 9078 show this way,
  and yours read as reactions in both; other apps see a short reply. As in
  Gmail, mailing lists, automatic mail and mail to more than 20 people
  offer none.
- **Mail in several languages shows in yours.** A message that carries the
  same text in several languages (RFC 8255) shows only the version in your
  language, with its subject and files, instead of an explanation and every
  version as an attachment. **Language…** in the message's menus reads it
  in another of its languages, to compare them. Mail kept on this computer
  follows when your language changes.
- **View in archive.** Mailing-list mail with an Archived-At header (RFC
  5064) has a **View in archive** link in its details that opens the
  message's copy in the list's web archive.
- **S/MIME certificate handling as RFC 8550 and RFC 9598 say.**
  Certificates for addresses with non-ASCII names (SmtpUTF8Mailbox) sign
  and are written to; internationalized domains match whether written in
  Unicode or `xn--` form. A certificate naming no address is accepted and
  shown by its name. Signatures whose chain has an RSA or DSA key under
  2048 bits are marked too weak to trust. Certificates only for signing
  aren't encrypted to, and your own separate signing and encryption
  certificates are each used for their job. Revocation lists carried in
  signed mail are checked on reading and kept for **Check sender**. A
  signingCertificate attribute decides which certificate made a signature.
  A signature by the Sender's certificate is shown as sent for the From.
  An authority's domain limits apply to non-ASCII addresses as RFC 9598
  says, where OpenSSL alone refused valid ones. Signed mail names your
  encryption certificate when it isn't the signing one, and the one others
  name (or carry) is kept for writing to them.
- **Expired mail (RFC 10080).** A message whose sender gave it an Expires
  date shows the date in its details. Once it has passed, its row turns
  grey with an expired mark and a banner above it says since when; nothing
  is hidden or deleted. `is:expired` finds such mail. Composer → More →
  **Set expiry date…** sends your own message with one.
- **Filters that add invitations to the calendar (RFC 9671).** Where the
  Sieve server offers it, Settings → Filters & vacation has **Add to
  calendar**, so the server puts invitations, updates and cancellations
  from chosen senders on your calendar, with switches for updates only,
  events without invitations and removing cancelled events.
- **Filters follow renamed folders (RFC 9042).** Where the Sieve server
  has `mailboxid`, filters name their folders by the server's id too, so
  mail still reaches a folder renamed in another app, and the filter shows
  its new name.
- **Post-quantum OpenPGP keys for every account.** Settings → Encryption →
  Create a Key offers **Post-quantum**: ML-DSA-65 with Ed25519 for
  signatures and ML-KEM-768 with X25519 for encryption (RFC 9980). Mail to
  anyone with a post-quantum key, made here or by another app, is encrypted
  with ML-KEM and AES-256, and their signatures are checked; such keys are
  marked Post-quantum in the list. Until now only Proton accounts had this.
- **Star colors, and mutes other mail apps see (RFC 9979).** A starred
  message's menu has **Star Color**, kept as the flag color keywords Apple
  Mail and others read, and unstarring clears it. Muting or watching a
  conversation on IMAP, JMAP and Pinal Mail accounts sets `$muted` or
  `$followed` on its messages, and a conversation muted or followed in
  another app is muted or watched here (and unmuted, once unmuted there).
  Memos other apps keep on a message show as its note, are edited and
  removed as memos, and are no longer listed as mail. The reader says when
  the server vouches for a sender, a message was sent automatically, came
  through a masked address, was imported, or you unsubscribed (which
  Picacho now marks for other apps). `$new` mail stands out until opened,
  `$notify` mail is announced, and a server's `\Snoozed` folder holds
  snoozed mail.
- **Tasks can fail, and say how long they take.** A task can be marked
  Failed: the Board has a Failed column, and the editor's Status offers it.
  Tasks from other apps that are failed, or pending, stay so when edited
  here. A task that says how long it should take shows the estimate, and
  focus time blocked out for it lasts that long (up to 8 hours). Where a
  task says why it failed or is waiting, that shows beside its status, and
  the editor's Estimate sets it. A task assigned to you has Couldn't Do It,
  and marking it failed in Tasks tells its sender too. On a task you
  organize, an assignee's answer can be noted from the mail, and the task
  completes or fails by itself where it asks to (RFC 10051).
- **Exchange servers without EWS connect through ActiveSync.** Where an
  organization's Exchange has EWS turned off but ActiveSync on, adding the
  account now works: Picacho finds ActiveSync on the same server, or takes
  its `/Microsoft-Server-ActiveSync` address typed as the server. Mail,
  folders, flags, categories, moves and sending work, and new mail arrives
  at once. Picacho appears as a mobile device in the account's device list
  and never erases anything when asked to wipe. Calendars, contacts, server
  search, filters and scheduled sending by the server aren't available
  this way.
- **Open a message in a new tab.** A message's right-click menu has Open
  in New Tab, and a middle-click on its row does the same: the new tab
  shows the same mailbox with that message open.
- **Double-click a message to open it in its own window.** On Linux,
  macOS and Windows, double-clicking a row in the list opens the message
  in a window of its own, as Open in New Window and ⌘O/Ctrl+O do.
- **Sign in on another device.** Microsoft accounts, JMAP servers and
  organizations' sign-ins that offer it show an address and a code to
  enter on a phone or another computer, for computers without a browser.
  **Sign in on another device** is under the sign-in button and on **Sign
  in again**; where no browser opens, the code shows by itself.
- **Encrypted DNS, over HTTPS or TLS.** Settings → Network → Encrypted
  DNS sends Picacho's name lookups to Cloudflare, Google, Quad9 or a
  service you name, so the network can't see which servers Picacho
  connects to. **Protocol** picks DNS over HTTPS or DNS over TLS (port 853,
  or the port you give with a custom service's name). It covers mail,
  calendar and web servers, images in mail, and the DKIM, SPF, DMARC and
  DANE checks.
- **Web servers' HTTPS DNS records are followed.** Where a server's name
  publishes an HTTPS record (RFC 9460), as many behind a CDN do, Picacho
  connects to the addresses it names first, and to the name's own after.
- **Feedback reports show as tables.** Spam, fraud, virus, not-spam and
  failed sender check reports that mailbox providers send through
  feedback loops (ARF) show above the message: the kind of report, the
  reported message's sender, recipients, subject and date, the sending
  server, the domains and links reported, and who reported it.
- **Calendars and contacts use your organization's sign-in.** Signing in
  to a CalDAV or CardDAV server with the browser, where its sign-in is the
  identity provider an organization account already uses and it allows
  token exchange (RFC 8693), takes that account's sign-in instead: no
  browser opens, and the server's tokens renew from the account's.
- **Signed sign-in requests.** Where an organization's sign-in uses a
  private key in place of a client secret and the identity provider takes
  them, the sign-in request is signed with that key (RFC 9101), so it
  can't be changed on the way. A provider that only takes signed requests
  now says so when there's no key.
- **Google Workspace service accounts.** An administrator can sign a
  Workspace mailbox in with a service account's key file instead of the
  browser: **Choose key file…** on Gmail's sign-in, then the address it
  acts for.
- **Client keys for organizations' sign-in.** Where an administrator
  registered Picacho with a key or certificate instead of a client secret,
  **Choose key file…** under the client id takes it.
- **Tokens bound to this device.** JMAP, CalDAV and CardDAV servers that
  support DPoP get tokens tied to a key that stays on this device, and
  sign-in requests go to identity providers that take them before the
  browser opens, so they can't be read or changed on the way.
- **Arrange the inbox's tabs.** Drag a tab onto another to move it
  there, All Mail's too, or right-click it for Move Earlier, Move Later
  and Hide Tab; Settings → Rules & Layout has arrows beside each one. Any
  category's tab can be turned off, Primary's too: its mail is then in All
  Mail. The inbox opens on the first tab, which replaces the Open the
  inbox on All Mail setting (where it was on, All Mail stays first).
- **More inbox categories.** Security, Events, Developer, Jobs, Health and
  Support can each get a tab of their own (Settings → Rules & Layout),
  each in a color of its own. Until then their mail shows in Updates.
  What Sort the inbox learned from mail you moved is kept.
- **Fewer wrong guesses from Sort the inbox.** The inbox category model
  learned from far more mail and in all 15 categories. It moves less mail
  into Travel or Finance because of a stray word, and still leaves
  people's mail in Primary.
- **Post-quantum encryption for Proton accounts.** Settings → the account
  → Proton security → Post-quantum encryption → Turn on adds ML-KEM and
  ML-DSA keys to the account and each address, beside the current ones.
  It warns first about encrypted forwardings that stop working, and
  retries addresses that didn't get a key.
- **Pictures for senders.** Message rows, headers, conversations, the
  Summary, receipts and new-mail notifications show who wrote: a contact's
  photo (Outlook's and Exchange's too), your own account's picture, a
  colleague's picture from Microsoft 365, Exchange, Google Workspace or an
  LDAP directory, the people your Google account wrote to, and the
  sender's website icon, fetched through DuckDuckGo so websites don't see
  your address. Settings → Privacy → Senders can use your own icon
  service, ask websites directly, turn on Gravatar or Libravatar, or clear
  the pictures kept. Mail your server found forged, or took for spam,
  shows initials. Right-click a message to refresh or hide its sender's
  picture. Verified brand logos (BIMI) now carry a check mark badge.
- **Apps connected to Picacho do more with your calendars and contacts.**
  Apps using Settings → Connected Apps can rename calendars and address
  books, change a calendar's color, keep their own properties, copy and
  move items, show one item in several collections, lock what they edit,
  keep files on events, tasks and notes, and ask when you're free. With
  **Let apps share with each other** on, an app can let other apps see a
  collection or take it away, whether it shares the way Apple Calendar,
  Nextcloud or other DAV servers do. Locks hold while Picacho restarts,
  task lists and notebooks take colors too, and items moved between
  collections of one CalDAV or CardDAV account move whole on its server.
- **Connected apps send invitations through Picacho.** An event or task
  with guests that an app on your device saves in a calendar you organize
  invites them by mail from your account, and changing or deleting it
  tells them (someone taken off one repeat is told of that repeat alone).
  Accepting or declining an invitation in the app answers the organizer;
  the rest of an invitation you got can't be changed there. Events from
  the phone's own apps invite and answer the same way, and your working
  hours show as away when others ask when you're free. Apps also see when
  one calendar is busy, read items as JSON or XML and contacts as vCard
  3.0 or 4.0 where they ask for that, and see each calendar's
  description, time zone and how much room it takes.
- **Sign in to CalDAV and CardDAV servers in the browser.** Settings →
  Calendar and Settings → Contacts have **Sign In with Browser** beside
  Connect, for servers that sign you in on their own page (OAuth) instead
  of taking a password. The sign-in is kept in the keychain and renewed.
  Where the server's sign-in doesn't let apps register, enter the client
  ID its administrator gave for Picacho.
- **Replace event files, or change one repeat's.** A file the calendar
  server keeps on an event has **Replace** beside Remove, and with one
  repeat of a repeating event opened, attaching, replacing and removing
  change that repeat alone.
- **Lock, show in several places and copy tasks, notes and contacts.**
  As events already were, tasks, notes on a server and CardDAV contacts are
  locked on the server while you edit them, can be shown in more of the
  server's lists, notebooks or address books (**Also In**), and every
  editor has **Copy To** to copy the item to another of them. A task in
  several lists is listed once.
- **Calendar and address book descriptions.** A description the server
  keeps shows under the calendar's or address book's name in Settings.
- **Calendars in your order.** CalDAV calendars are listed in the order
  you set in Apple Calendar and other apps that keep it on the server.
  **Move Up** and **Move Down** in Settings → Calendar change it there.
  Apps on this device reading Picacho's calendars get Picacho's order.
- **Repeats the server works out.** A repeating event whose rule Picacho
  can't read (an unknown calendar system, for one) shows every time the
  CalDAV server says it happens, instead of its first time alone.
  Calendars you can only read download a long-running meeting's changed
  occurrences from a month back only, not all of them; earlier, it shows
  at its usual times.
- **Company directories on CardDAV.** A CardDAV server's directory of
  people is searched with **Search the server** and asked as you type a
  recipient (Settings → Contacts → **Look up as you type**). It is never
  downloaded whole, and editing someone from it keeps a copy here.
- **Custom repeats in other calendars.** Custom repeat… sets a monthly or
  yearly repeat in the Hebrew, Chinese, Islamic, Persian or another
  calendar, with leap months such as Adar I, and says whether a date a
  year lacks (29 February) is skipped or moved to the day before or after.
  Such repeats made in other apps open in the editor as they are.
- **More repeats in other calendars.** Events repeating hourly, by the
  minute or second, by week number, at several times a day, or with weeks
  starting on another day are shown as often as they happen when they
  repeat in another calendar system.
- **Extra dates with their own length.** An extra date of a repeating
  event given with its own end or duration lasts that long in the
  calendar, and keeps it when the event is saved, also in Google Calendar,
  your phone's calendar and for all-day events.
- **Dismiss and snooze reminders.** A calendar reminder's notification has
  Dismiss and Snooze 10 Minutes. Dismissing it, or tapping it, tells
  CalDAV, Pinal, JMAP, Microsoft 365 and Exchange calendars it was seen,
  so your other devices stop reminding; a snooze reminds again there too.
  On Google, Proton, Tuta, Microsoft 365 and Exchange calendars, Picacho
  on your other devices hears of it through your account. A reminder
  dismissed on another device no longer goes off here, and one already
  showing goes away.
- **More event details, editable.** The event editor's More Details shows
  and changes who takes part, places, equipment and rooms, formatted notes,
  links, topics, groups, related events and data for apps, on CalDAV and
  Pinal calendars. Formatted notes kept at an address load when you ask.
- **Reminders at a place.** Reminders on arriving at or leaving a place
  show in the event's details and can be added in More Details for your
  phone's calendar app.
- **Default reminders on CalDAV.** Settings → Calendar sets the reminders
  a CalDAV server gives new events, all-day events and tasks. Events made
  with the old defaults remind with the new ones.
- **Share CalDAV calendars and address books by invitation.** On
  Nextcloud, SabreDAV, Baïkal and Apple's Calendar Server, **Share** sends
  the server's own invitation, and the person shows as invited until they
  accept.
- **Accept shared calendars and address books.** Invitations to calendars
  and address books on your CalDAV or CardDAV server show in Settings →
  Calendar and Settings → Contacts, with **Accept** and **Decline**.
- **Calendar delegates.** Settings → Calendar → **Delegates** lets people
  on your CalDAV server read or change your calendars, and shows the
  calendars of people who made you their delegate. Meetings you set up
  in theirs go out on their behalf.
- **Instant calendar and contact updates.** CalDAV and CardDAV servers
  with WebDAV Push tell Picacho when something changes, through the same
  push service as instant mail notifications. On iPhone and iPad the
  calendar is brought up to date as the push arrives.

- **Tasks, notes and free/busy that come by mail.** A task someone assigns
  you shows its card with **Accept** and **Decline**; accepted, it goes to
  your tasks. Published tasks and notes have **Add to Tasks** and **Add to
  Notes**, cancelled ones **Remove**. Free/busy sent to you lists when that
  person is busy, and a request for yours has **Send When I'm Busy**, which
  tells only when you're busy, and only to the person who asked.
- **Travel time.** Events with Apple Calendar's travel time show it, the
  event editor sets it, the Day and Week grids show it above the event,
  and the time to get there counts as busy.
- **More of a contact, shown and editable.** Labels on addresses and
  numbers (`work: …`, `cell, pref: …`), names in other languages, role,
  gender, tags, languages, time zone, position, keys and certificates,
  calendars and free/busy addresses, expertise, hobbies, interests,
  directories, logo and sound. Unchanged lines stay exactly as written,
  a line changed in place keeps its PID, and a line added gets one where
  the card uses them. They're kept with JMAP, Google, Microsoft 365 and
  Exchange contacts too. The contact panel shows their role, phone labels
  and their time now.
- **Vote in meeting polls from your inbox.** A meeting poll sent from a
  calendar app that uses iCalendar polls (VPOLL) shows its times above the
  message, with how the votes stand. Pick **Yes**, **Maybe** or **No** for
  each time and **Send Votes**; send again to change them. Polls you start
  in Settings → Calendar → **New poll** carry the poll too, so people can
  vote from such apps, and their votes count with the ones made by reply.
  Once the poll is decided, those people's calendar apps hear which time
  won, and an app asking for the poll again gets it. Where a poll asks for
  busy times too, **Send my busy times** sends yours with your votes.
- **Show me as Busy or Free.** The event editor has **Show me as**: a free
  event doesn't make you busy in Find a Time, meeting polls or your
  free/busy. It's saved on CalDAV, Google, Microsoft 365 and JMAP calendars,
  and Microsoft 365's tentative and away stay as they were.
- **Repeating CalDAV tasks.** A task that repeats on a CalDAV server shows
  the occurrence to do. Marking it done finishes that occurrence alone and
  shows the next; undo opens it again. A new name or notes apply to every
  occurrence, a new due date to that one. Tasks in CalDAV lists, and in
  Pinal and Proton or Tuta Drive lists, can now be made to repeat in the
  task editor (they need a due date).
- **Repeating notes.** A note another journal app made to repeat lists its
  entries (the last few and the next) under its title. Open an entry to
  give it its own title and text.
- **Event series.** Series of events, tasks and notes made ahead of time
  (iCalendar series) get their next members on CalDAV calendars you can
  write to (including Pinal's and calendars that take only jCal or xCal),
  as far ahead as the series asks. Moving the first event of a series ends
  it there.

- **vCard 2.1 contacts.** Contact files from older phones, Outlook and car
  kits import with their accented names, home and work numbers, preferred
  address and photos read correctly, whatever character set each line is
  in, and are saved to your server as vCard 3.0. An assistant's card
  inside a contact (AGENT) is kept with it rather than dropped, and
  written back when exported. Settings → Contacts →
  **Export vCard 2.1…** writes your contacts for devices that read nothing
  newer.
- **Contact photos by address.** A contact whose photo is a web address
  (Google contacts, many CardDAV servers) now shows it in Contacts, beside
  the sender's messages, and in the composer's recipient suggestions,
  which also show the pictures of contacts with an embedded photo. It is
  fetched over HTTPS from servers on the internet only, at most 5 MB, and
  kept in memory, never added to the card.
- **vCalendar 1.0 invitations and files.** Events and tasks in `.vcs` files and
  `text/x-vcalendar` mail parts, as older phones, Palm and Lotus Notes send
  them, show an invitation card and can be imported like `.ics` files, with
  accented text, time zones, reminders and repeats read correctly.
- **Proton account security.** Settings → the account → Proton security
  turns Proton Sentinel on and off, lists the apps signed in to the
  account (sign one out, or all but Picacho), shows the sign-in log and
  how much it keeps, and manages each address's keys: make a new one, make
  one primary, mark one compromised or obsolete, delete or import one, and
  copy a public key. Changes Proton protects ask for your password there,
  used once and not kept.
- **Key Transparency for Proton.** With **Verify keys with Key
  Transparency** on, mail through Proton isn't sent to someone whose keys
  Proton's public log contradicts, and your own addresses' keys are checked
  against the log every day, with a notification if something is wrong.
  Proton calendar guests and people you share a calendar with are checked
  the same way.
- **Proton Drive in Picacho.** Settings → the account → Proton Drive
  browses My files and what others shared with you: open folders,
  download and upload files (encrypted on this device), make folders,
  rename, move things between folders, and move them to the trash.
- **Proton Pass items.** Settings → the account → Proton Pass lists your
  logins, notes, cards, identities and other items, shows their fields
  with secrets hidden until shown, copies them so they leave the
  clipboard after two minutes, shows logins' one-time codes, downloads
  their attached files, makes logins and notes, and edits any item's
  fields.
- **Encryption switch for Proton addresses.** Forwarding's **Encrypt with
  PGP** now turns end-to-end encryption on or off for your own Proton
  addresses where Proton allows it (an address elsewhere, or at your
  domain when its mail doesn't reach Proton).
- **Proton calendars and contacts update as they change.** While Picacho
  follows a Proton account's changes, edits made in Proton's apps to its
  calendars, events and contacts show here without waiting for the next
  check.
- **Proton notices open their page.** A Proton push notice with a link
  opens it in the browser when tapped.
- **Reach Proton when it's blocked.** Where Proton can't be reached
  directly, Picacho finds Proton's relays as Proton's apps do (Settings →
  the account → **Reach Proton through its relays when blocked**, on by
  default; never used with a proxy or Tor).
- **Security keys for Tuta sign-in.** A Tuta account with a security key
  (FIDO2 or U2F) signs in with it: Picacho asks the key itself, as Tuta's
  web app would at app.tuta.com, over USB, NFC, a phone's passkey by QR
  code, or Windows Hello; keys added at tutanota.com, and older U2F keys,
  are tried too. Any Tuta account can instead **Approve on another
  device**, in Tuta's app where you're signed in.
- **Tuta stars on every device.** A star on Tuta mail is a **Starred**
  label in its mailbox (made with the first star, or the one you have),
  your own or one shared with you, so stars show in Tuta's apps, on your
  other devices and to the shared mailbox's other members. Stars kept on
  this device before are added to it.
- **Search what Tuta mail says.** Searching a Tuta mailbox on the server
  looks in the text of mail already downloaded and decrypts the 300 newest
  others to look in theirs; they're kept, so the next search finds them
  here and searching again reaches further back.
- **Find a Time with Tuta calendars.** Your busy time comes from your Tuta
  calendars and working hours, and someone who shared a Tuta calendar
  with you is shown busy as it says. Tuta has no free/busy of its own.
- **Tuta invitation answers applied for you.** A guest's answer to your
  event, an organizer's change, or a cancellation that reaches a Tuta
  inbox updates the event in your Tuta calendar, with a note in Calendar,
  as a calendar server with scheduling would. Mail from another Tuta user
  whose key Tuta verified counts as from them.
- **Tasks in Tuta Drive.** Settings → Calendar → **Tasks** for a Tuta
  account keeps task lists in its Tuta Drive, end-to-end encrypted, a file
  per task in Picacho/Tasks. Tuta has no tasks of its own.
- **Share Tuta contact lists.** Settings → Contacts → Address books for a
  Tuta account lists its contact lists beside its contacts: **Share**
  gives other Tuta users one to read, to change, or to share on, and
  invitations to other people's lists are accepted or declined there. Tuta
  doesn't share the address book itself.
- **Tuta sends scheduled mail itself.** With Settings → the account →
  **Let the server send scheduled messages** on, Send Later hands a Tuta
  message to Tuta, which keeps it in its Scheduled folder and sends it on
  time with Picacho closed (on plans with scheduled mail; otherwise
  Picacho sends it). **Take back** on a message in Scheduled returns it
  to Drafts.
- **Undo Send through Tuta.** A Tuta message goes to Tuta before the end
  of the undo delay and Tuta holds the last seconds of it, so it still
  goes if Picacho quits; Undo takes it back from Tuta.
- **Password-protected Tuta mail to anyone.** The composer's **More →
  Password for recipients outside Tuta** sends end-to-end encrypted mail
  to people without Tuta: they read it at Tuta with the password you give
  them another way. Settings → the account → **Use contacts' passwords
  for recipients outside Tuta** does the same with the passwords saved
  with their Tuta contacts.
- **Open password-protected Tuta mail.** Mail with a link to a
  password-protected Tuta message shows a password field: **Open** reads
  the message in a window of its own, keeping nothing.
- **Reply to password-protected Tuta mail.** The same banner takes a
  reply: **Send Reply** answers the sender from your mailbox at Tuta,
  encrypted end to end, in the message's conversation, with the message
  quoted below it.
- **Files and longer replies to password-protected mail.** Replies to
  password-protected Proton and Tuta messages take several lines, and
  **Attach Files…** adds up to 10 files (25 MB together).
- **Tuta aliases, sender names, signatures and custom domains.** Signing
  in to Tuta adds the account's aliases as its sending addresses, with the
  sender names Tuta's apps use. Settings → the account → Tuta adds aliases,
  turns them off and on, changes the primary address and each address's
  sender name, chooses and edits the signatures Tuta's apps write with
  (**Use** makes one this account's signature here), and, for
  administrators, adds, checks and removes custom domains and sets their
  catch-all mailbox. Aliases made or turned off in Tuta's apps show up
  here by the next inbox check, an alias already taken is refused before
  it's added, and new messages start from Tuta's default sender and, with
  **Write plain text only**, as plain text.
- **Tuta labels and folders.** Settings → the account → Tuta → Labels
  gives each Tuta label a colour (shown in Tuta's apps and in Picacho),
  renames it and removes it. A Tuta folder's menu has **Move Folder
  To…**, which moves it under another folder of its mailbox or to the top,
  with its subfolders and mail.
- **Report Tuta mail as spam or phishing.** A Tuta message's menu has
  **Report spam** and **Report phishing**, which tell Tuta and move it to
  Spam. With Tuta's **Mail moved to Spam** set to **Always report**
  (Settings → the account → Tuta), moving mail to Spam reports it too;
  with **Ask each time**, Picacho asks after each move.
- **Unsubscribe through Tuta.** One-click unsubscribing from a Tuta
  account's mail is done by Tuta's servers, so the sender doesn't see your
  device.
- **Tuta account security.** Settings → the account → Tuta security lists
  the apps signed in (sign one out, or all but Picacho), adds and removes
  authenticator apps and security keys (or a phone's passkey, or Windows
  Hello) for two-step sign-in, a new key kept only once it has signed in, shows or replaces the recovery
  code after checking your password, and replaces the keys Tuta asked to
  be replaced, which Picacho also does once each time it opens the account.
- **Verify Tuta contacts' keys.** Settings → the account → Tuta security
  shows your identity key's fingerprint and its QR code for Tuta's apps
  to scan (a shared mailbox's too), lists the contacts' keys trusted on
  this device, looks one up to compare fingerprints, and verifies one from
  a picture of their code, chosen or pasted, or the text a QR reader read
  from it. A contact whose key changed is marked, and
  **Accept new key** takes it. An account without an identity key can
  make one.
- **Changed keys before sending through Tuta.** The composer warns when a
  recipient's Tuta key changed since you last wrote to them, which Tuta
  refuses to send to, with **Accept new keys**.
- **Tuta sender checks.** A Tuta message whose sender TutaCrypt couldn't
  verify, or that came with older encryption than your keys ask for,
  shows a warning with **Check key**; the message details say when Tuta
  verified the sender, and when it's a key you verified. Mail Tuta's apps
  haven't sorted yet is checked when it's downloaded, and again with
  each check for mail where it couldn't be checked then (offline).
- **Whole Tuta conversations.** Opening a Tuta message brings in the
  rest of its conversation, and Show Whole Conversation finds it, from
  Tuta's own conversation.
- **Remove attachments from Tuta mail.** Delete and Detach Attachments
  work on Tuta mail: the copy without them is imported where the
  original was, read or unread, answered or forwarded and labelled as it
  was, before the original goes to Trash.
- **Large attachments from Tuta Drive.** Settings → Composing → Large
  attachments → Tuta Drive shares large files from a Tuta account's
  Tuta Drive, encrypted on this device as they upload, with links that
  open in Tuta's web app and end after 7 to 90 days or never. Turn on
  **Links need a password** and links open only with the password you
  set; give it to recipients another way. **Links sent** lists what you
  shared: copy a link again, change when it ends, add or remove its
  password, or stop sharing it.
- **Tuta birthday calendar.** Calendars kept on a Tuta account show a
  read-only Birthdays calendar made from your Tuta contacts' birthdays,
  each an all-day event every year, left out of free/busy. Change a
  birthday on the contact; with Contacts on the same account, the
  calendar follows as soon as Contacts reads it.
- **Tuta contact lists.** A Tuta account's contact lists, yours and those
  shared with you, show in Contacts as groups of their addresses. A group
  made, changed or deleted in a Tuta address book is a Tuta contact list,
  so an address that isn't anyone's contact can be a member too; deleting
  a list someone shared with you leaves it.
- **Tuta templates and knowledge base.** Settings → the account → Tuta
  templates lists your Tuta template groups with their templates and
  knowledge base entries, and adds, changes and removes them (a template
  one language at a time). New mail from the account offers them in the
  Templates menu and the "/" menu, in the language Picacho shows where the
  template has it. **Share** invites other Tuta users to a template group
  and changes or removes their access, and invitations to other people's
  template groups are accepted or declined there.
- **Subscribe to calendars in Tuta.** Settings → Calendar → Subscribe in
  Tuta makes a calendar in your Tuta account whose events are copied from
  an iCalendar address, as Tuta's apps do, also while only Picacho's
  background process runs, with **Read now** to copy them again.
- **Default reminders for Tuta calendars.** Settings → Calendar sets the
  reminders new events in each Tuta calendar start with, and new events
  start with them.
- **Your own name for shared Tuta calendars.** Rename on a Tuta calendar
  someone shared with you gives it a name only you see.
- **Pending Tuta calendar invitations.** Share lists the people invited to
  a Tuta calendar who haven't answered yet; their invitation can be taken
  back or sent again with other access.
- **Accept Tuta calendar invitations.** Settings → Calendar → Invitations
  to calendars lists calendars other Tuta users shared with you, with who
  sent each and the access it gives; **Accept** adds one, **Decline** turns
  it down.
- **Let others share your Tuta calendars.** Share offers **Read, write &
  share**, which lets someone invite others too; a calendar shared with you
  that way can be shared from Picacho.
- **Leave shared Tuta calendars.** A Tuta calendar someone shared with you
  has **Leave** in place of Delete: it goes from your calendars and stays
  with its owner.

- **Share Proton calendars.** Settings → Calendar → Share on a Proton
  calendar you own invites other Proton users to see it or change it,
  lists who has it and who hasn't answered yet, and changes or stops it.
- **Proton calendar links.** Settings → Calendar → Links makes, labels,
  copies and deletes a Proton calendar's public links, with busy times
  only or every event's details.
- **When Proton users are busy.** With Proton calendars, the event editor
  and Find a Time show when guests who use Proton are busy.
- **Proton Meet links for events.** An event in a Proton calendar can
  get a Proton Meet link when it's saved, for its guests to join.
  Renaming the event renames the meeting.
- **Accept Proton calendars shared with you.** Settings → Calendar lists
  calendars other Proton users share with you, to accept or decline;
  accepting checks the invitation against the key pinned for the sharer.
- **Answer one repeat of a Proton invitation.** Answering one repeat of a
  series makes it an event of its own in your Proton calendar with your
  answer, instead of keeping the series' answer.
- **More from Proton booking pages.** A Proton booking page can add a
  Proton Meet link to each booking, says how soon people may book, and
  takes busy time from the calendars you choose. Pages have notes and a
  place, and a Proton page the calendar its bookings go in. Edit changes
  these on a page already made.
- **Proton contact groups.** A Proton account's contact groups show as
  groups in Contacts; members added or taken out, renames and deletions
  change them at Proton.
- **Encryption settings for Proton contacts.** A Proton contact's editor
  sets whether mail to them is encrypted and signed through Proton, as
  PGP/MIME or inline, and as plain text or HTML, for each address or all
  at once; turning encryption on pins the key Picacho has for them.
- **Proton filters and automatic reply.** For Proton accounts signed in
  without Bridge, Settings → Filters & vacation edits Proton's server
  filters, as rules or a Sieve script Proton checks, and Proton's
  automatic reply.
- **Proton message options.** The composer's More → Password and
  expiration protects a message with a password for recipients outside
  Proton and can make it delete itself for everyone. Undo takes a message
  back from Proton, scheduled mail can be handed to Proton, and a
  scheduled message can be taken back to Drafts.
- **Proton snooze.** Mail snoozed from a Proton inbox comes back at its
  time even with Picacho closed.
- **Proton settings.** Settings → the account → Proton manages addresses
  (default, order, names, signatures, new ones and pm.me), custom domains
  and catch-all, mail settings, folder and label colors, labels,
  newsletters, Easy Switch imports and Proton Scribe for writing help.
- **Password-protected Proton messages.** A message linking to one shows
  a password field that opens it in a window of its own, and a reply
  field that answers it through Proton.
- **Filters on Cc or Bcc alone.** Filter rules can test the Cc or Bcc
  address, for Sieve servers, Gmail, Tuta and (Cc only) Microsoft 365.
- **Tuta shared mailboxes.** Mailboxes shared with you at Tuta show with
  the account's folders, and you can send from their addresses.
- **Tuta inbox rules and out-of-office reply.** Settings → Filters &
  vacation edits them for Tuta accounts. Picacho sorts new Tuta mail by
  the rules and its spam filter when Tuta asks it to.

- **JMAP over a WebSocket.** Where a JMAP server offers it, requests go
  over a WebSocket kept open rather than one HTTPS request each, several
  at a time. Changes the server pushes come over that same connection.
  If the WebSocket fails, Picacho uses HTTPS for a while.
- **HTTP/2 for mail, calendar and contacts servers.** JMAP, Exchange,
  CalDAV and CardDAV connections use HTTP/2 where the server offers it, so
  many requests share one connection. On HTTP/2, a JMAP server's
  WebSocket, downloads and pushed changes share it too.
- **JMAP servers without mail.** A JMAP account with calendars, contacts
  or tasks and no mail can be added. It shows no folders and serves as
  the source for Settings → Calendar and Settings → Contacts.
- **More JMAP access when signing in with the browser.** Picacho asks for
  calendars, contacts, tasks, sharing, quotas, away replies, read
  receipts, blobs, S/MIME checks, the WebSocket and Masked Email, where
  the server lists them.
- **Share JMAP folders and task lists.** A JMAP folder's **Sharing…** and
  a JMAP task list's **Share** give people in the server's directory
  access, as IMAP folders and calendars are shared.
- **JMAP server order.** Sorted by sender, recipient, subject or size, a
  JMAP folder is listed in the server's order where the server sorts so.
  With **Group by Conversation** on, a server search finds conversations.
- **Owners of shared JMAP accounts.** Shared folders, calendars, task
  lists and address books are named with their owner's name where the
  server says who that is.
- **JMAP calendar defaults and invitation addresses.** Settings → Calendar
  lists, for each JMAP calendar server, the addresses it knows as yours in events:
  add one, rename it, remove it or make it the default. New events go to
  the server's default calendar until you choose one, and a calendar you
  choose is saved on the server too.
- **Calendars that repeat in other calendar systems over JMAP.** JMAP
  events repeating in the Hebrew, Chinese or another calendar, with what
  happens to a date that calendar lacks, and a week starting on another
  day, show and save as the server has them.
- **Server search shows what matched.** A JMAP server search marks the
  words found in each result's subject and preview.
- **Edit a JMAP sending address.** Settings → account → Addresses on the
  server has **Edit** for each address: its name, Reply-To, Bcc and
  signatures, saved on the server for every app.
- **Read receipts in JMAP delivery.** Delivery for a message sent over
  JMAP says which recipients read it.
- **More of a JMAP message's envelope.** Mail sent over JMAP carries its
  priority, the original recipient for delivery reports, who sent it,
  delivery tracking, a check that a recipient's address hasn't changed
  owner, and conversion limits, where the server takes them. A message
  due in a few minutes is held for that long rather than until a clock
  time.
- **JMAP away reply beside filters.** Where a JMAP server has Sieve
  filters and keeps an away reply of its own (set by another app), Filters
  & vacation shows that reply with **Edit Here** and **Turn Off**. A reply
  limited to dates stays the server's where its filters can't tell dates.
- **Formatted JMAP away replies.** The formatted version of a JMAP away
  reply shows beside its text, to edit or empty.
- **S/MIME checks over time.** Where a JMAP server checks S/MIME
  signatures, the message details say what it found when the message
  arrived, if that differs, and when it last checked.
- **Snoozing done by the JMAP server.** Where the server snoozes mail
  itself, a snoozed message comes back at its time even while Picacho
  isn't running.
- **Switch an IMAP account to JMAP.** Where the IMAP server names a JMAP
  server for the same mailbox in its own domain, Settings → account has
  **Switch to JMAP**: the account keeps its settings and signs in the
  same way, and its mail is read again over JMAP. Favorites, virtual
  folders, cleanup rules and snoozed mail follow its folders.
- **Keep attachments in JMAP files.** Where a JMAP server keeps files, an
  attachment has **Keep on Server**, which puts it in a Mail Attachments
  folder there and copies its link, where the server has one. The
  composer's **Attach from Server Files** attaches one of the server's
  files.
- **Simpler JMAP servers.** Servers that take one method a request, have
  no download or upload address, refuse paging, or take requests as REST
  calls (the JMAP Essential and REST drafts) can be used. Sync Diagnostics names
  the software such a server says it runs and its log lines.

- **Act as a shared mailbox.** Settings → account → **Act as** names a
  mailbox your IMAP or POP3 sign-in may use. Picacho signs in to the incoming,
  outgoing and filter servers as you, acting as it, and only with sign-in
  methods that can say so.
- **IMAP folder subscriptions.** A server folder's menu has a
  **Subscribed** check on IMAP accounts too, and Settings → account →
  **Folder subscriptions** lists every folder with a switch. The change is
  made on the server, for every mail app; offline, it waits for the next
  connection.
- **Lists your IMAP server keeps current.** Sorted by sender, recipient,
  subject or size in the server's order, new and removed mail takes its
  place as it happens, where the server can (CONTEXT=SORT). A server
  search of one folder is run again when the server says what matches
  changed (CONTEXT=SEARCH).
- **Previews your mail server converts.** An IMAP attachment Picacho can't
  preview itself has **Preview** where its server converts files
  (CONVERT): shown as a PDF, or as text.
- **Links to parts on your IMAP server.** An `imap://` link that someone
  authorized (URLAUTH) is fetched from your account's server, decoded, and
  saved where you choose.
- **Better server conversations.** IMAP servers that thread by references
  alone (THREAD=REFS) or by subject (THREAD=ORDEREDSUBJECT) give
  conversations too.
- **Servers that sign you in themselves.** An IMAP server that greets with
  PREAUTH (for example, after checking your client certificate) is used
  without sending your password. Over STARTTLS, Picacho closes such a
  connection instead, since it would stay unencrypted.
- **Changes made offline don't undo other apps'.** A mark changed while
  offline reaches an IMAP server with CONDSTORE only on messages nobody
  changed since; a message read or flagged elsewhere meanwhile keeps that.
- **Search by when mail was filed.** `saved-after:`, `saved-before:` and
  `saved:` find mail by when it was put in its folder, asked of IMAP
  servers that keep it (SAVEDATE).
- **Storage limits and deleted mail on IMAP servers.** Settings → Storage
  shows how much mail marked deleted the server keeps, folder by folder
  where its quota doesn't say. Where your server lets you (QUOTASET), the
  account's Settings has **Storage limits** to read and set them.
- **Revoke links to your mail.** An IMAP account's Settings has **Revoke
  Links** where its server makes links to messages (URLAUTH), and such
  links open from servers without URLAUTH=BINARY too.
- **More IMAP sign-ins and folders.** Public servers take the user name
  `anonymous` (SASL ANONYMOUS); servers that only take NTLM are signed in
  to with NTLMv2. Mailboxes kept on other servers are listed
  (MAILBOX-REFERRALS), and under **Only subscribed folders** a folder
  holding subscribed ones stays to hold them.

- **Reading: newsletters as one stream.** The **Reading** switch at the
  top of Subscriptions gathers the newsletters in your Inbox into a column
  of articles, newest first, with the sender, date, headline and opening
  lines. Open one to read it on its own; **Archive** takes it out of the
  Inbox and the stream.
  **Hide newsletters from the Inbox** (off by default, in Reading and in
  Settings → Rules & Layout) keeps them in Reading only.
- **Company pages and Keep in Touch.** Contacts has **Companies**: every
  company your contacts work at, by their address's domain. A company's
  page lists the people there (from Contacts and from mail), the latest
  conversations, shared attachments and meetings with them. Type a
  domain to open any company, or use **Everyone at …** in the contact
  panel or a contact's editor. **Keep in Touch** reminds you to write to
  someone every week, month, quarter or year: choose how often in the
  contact panel or the contact's editor. Contacts' **Keep in Touch** tab
  lists who's due, with **Snooze a Week** and **Mark as In Touch** for a
  call or a meeting, and a notification tells you when someone falls due. Settings Sync's
  Rules & Inbox Control shares the list with your other computers.
- **Send patch series.** **Send Patches…** in the command palette sends
  Git patches as `git send-email` does: choose the files `git
  format-patch` wrote, or on a computer a repository and a range of
  commits. Subjects are numbered (`[PATCH v2 1/3]`), a cover letter
  starts with the short log, and each patch goes as a message of its own,
  unwrapped so `git am` applies it, threaded under the first. With a
  message open, the series can answer it, such as the last version's
  cover letter. Undo works as for a message, a series that stops
  partway can be sent on from where it stopped, and with a key or
  certificate of yours each patch can be signed.
- **Security keys on phones and tablets.** Your OpenPGP key on a
  YubiKey, Nitrokey or other OpenPGP card, and S/MIME certificates on a
  PIV key, now sign and decrypt mail on Android, iPhone and iPad: plug the
  key into the USB-C port or hold it to the phone when Picacho asks.
  A message encrypted to your key shows **Read with Security Key**.
- **Tablets use their room for Calendar, Tasks and writing.** The
  calendar is laid out as on a computer, with 4 Weeks and the planner
  beside the grid; Tasks keep their lists beside the tasks; event, task
  and contact editors open beside the view instead of covering it; and a
  new message takes the reader's place beside the list, with a button to
  write full screen.
- **Mark up pictures before sending.** The pencil on a picture
  attachment (or on the formatting toolbar, with a picture in the text
  selected) opens it to redact, highlight, draw arrows and crop. Redacted
  parts are blacked out in the file itself, and the picture goes without
  its metadata.
- **Pictures go without their details.** Photos and screenshots are sent
  without where they were taken, the camera or comments, even when not
  made smaller. Settings → Composing → Sending → **Remove picture
  details** turns it off.
- **Voice notes.** The composer's waveform button records a short voice
  note from the microphone and attaches it as an Opus file, on computers,
  Android and iPhone; phones ask for the microphone the first time. Voice
  notes you receive play in the reader with their waveform on Windows,
  macOS and Linux; phones open them in the system's player.
- **Meeting polls.** Settings → Calendar → **New poll** proposes a few
  of your free times by mail to people outside your calendar. They answer
  by replying, from any mail app, and once everyone has (or the poll
  closes) the best time goes out as an invitation by itself, or waits for
  you to pick.
- **Booking links.** Settings → Calendar → **Booking links** lists, makes
  and deletes booking pages at Cal.com, Nextcloud Appointments and Proton
  Calendar, and keeps links you made elsewhere. Insert Available Times in
  the composer offers them to insert.
- **Team inboxes.** Turn on **Use as Team Inbox** in a shared folder's
  menu (support@, billing@, ops@) and each conversation gets a status
  (Unassigned, Assigned, Waiting, Resolved) and an assignee, kept on the
  server as labels so the whole team sees them. A reply from the customer
  reopens a waiting or resolved conversation. **Internal Notes** in the
  reader are for the team only and never sent. While a teammate writes a
  reply, the conversation says "Alex is replying", and opening a second
  reply warns you first. On IMAP servers the notes are kept in the shared
  folder itself, so teammates see them however the folder is shared.
- **Ask Your Inbox.** Ask a question about your mail ("When does my car
  insurance renew?", "Compare the three contractor quotes from last
  month") from the command palette, and get an answer from your mail,
  attachments, calendar and notes on this device, each fact linked to
  the message, PDF page, event or note it comes from, shown as pills
  under the answer. Turn it on in Settings → Local AI. Mail is handed to the model as untrusted content,
  the way `picacho message get` hands it to AI agents.
- **Your own model server for Ask Your Inbox.** Ollama, llama.cpp, LM
  Studio or another OpenAI-compatible server on this computer or your own
  network (a LAN or a Tailscale tailnet) can answer instead of the small
  on-device models. Servers on the internet are refused, encrypted mail
  goes only to a server on this computer, and an organization's policy can
  keep it to this computer or turn it off (`ModelServers`), on Android's
  managed configuration too. It can also write summaries and help you
  write, each turned on apart; encrypted mail and drafts stay with the
  models on this device unless the server is on this computer.
- **`picacho ask` and the MCP tool `ask`.** Programs and AI agents can ask
  a question too, answered from the mail and events they may read, with
  the sources it cites. Notes, encrypted mail and accounts kept from
  programs are left out.
- **Search Everything.** One search finds your mail, attachments,
  events, tasks, contacts and notes on this device, ranked together, each
  with the text around the words you typed. Open it from the command
  palette, where typing also lists the best emails, attachments, events,
  tasks and notes found, from the sidebar, or from Mailboxes on phones.
  Programs and AI agents search the same way with `picacho find` and the
  MCP tool `find`, notes and encrypted mail left out.
- **Formatted notes that link to your mail, events, tasks and contacts.**
  Notes are written with headings, lists, bold, quotes and code, and kept
  as Markdown that other apps read as plain text. Type `[[` or use **Link
  To…** to link an email, event, task, contact or another note, or name a
  note by its title as `[[Title]]`. ⌘-click (Ctrl-click) a link, or put
  the cursor on it and choose **Open Link**, to open it. Whatever a
  note links to lists it: an event's notes show in the event editor for
  every time it repeats (**New Note** starts one for that day, with links
  to the event's invitation emails), and the reader shows the notes on
  a conversation or the event it invites you to. Tasks, contacts and
  other notes list theirs too.

- **Tuta Mail.** Add a Tuta account from the account list: Picacho signs
  in to Tuta's API with your password and, if you use one, an
  authenticator code. Mail is decrypted on your device, and mail you send
  to other Tuta users is end-to-end encrypted. Folders, labels, read
  state, moves, deleting, search, drafts, snoozing and sending work as in
  Tuta's own apps, and new mail arrives as Tuta pushes it. Tuta's
  calendars and contacts can be used too, with Tuta's colours, and your
  calendars can be shared with other Tuta users. Storage used shows in the
  account's settings. Stars stay on your device.
- **Tuta Mail's new mail announced while Picacho isn't running.** With a
  push relay that takes Tuta's pushes (`RELAY_TUTA=1`), iPhones and iPads
  announce Tuta mail as it arrives, and so do Android phones and Linux
  desktops with a UnifiedPush distributor. Picacho registers a push
  identifier with your Tuta account, listed in Tuta's settings as
  Picacho, and the relay follows Tuta's notification stream for it. The
  relay learns when mail arrives, not what it is, and never signs in to
  Tuta. Removing the account or turning off instant notifications removes
  the identifier.
- **Connected Apps: your calendars, tasks, notes and contacts in other
  apps on the same device.** Settings → Connected Apps lets Thunderbird,
  Evolution, KDE, macOS Calendar and Contacts, DAVx⁵, jtx Board and other
  CalDAV and CardDAV apps on this computer or Android phone use what
  Picacho has, from every account, end-to-end encrypted ones included.
  Everything is off until you turn it on: the server, each calendar, task
  list, notebook and address book, and each app, which gets its own
  password (shown once, read-only if you like, revocable). Only apps on
  the device can connect, never web pages. Changes they make reach your
  accounts the way Picacho's own do, and what an app writes that your
  account can't keep (its own fields, extra alarms, categories) stays with
  the item on this device. On a Mac, **Set Up macOS Calendar and Contacts**
  does it in one go; on Android, **Set Up in DAVx⁵**. Organizations can
  turn it off with the `DisableDavServer` policy.
- **Your calendars, tasks, notes and contacts in the phone's own apps
  (Android).** Settings → Connected Apps → This Phone's Apps puts the
  collections you choose in the system's Calendar and Contacts, and task
  lists and notebooks in OpenTasks or jtx Board, both ways: what you change
  there reaches your accounts. It's off until you turn it on, and so is
  each collection. An item changed in both places keeps both versions.
  Tasks.org doesn't show Picacho's lists yet. Organizations can turn it off
  with `DisableSystemBridges`, set from Android's managed configuration,
  which Picacho now reads as its policy.
- **Your calendars, tasks and contacts in the iPhone's own apps.**
  Settings → Connected Apps → This iPhone's Apps puts the address books you
  choose in Contacts, Phone and Messages (iOS 18 and later; read-only
  there, in a list of their own), or a copy you can edit among the
  contacts on the iPhone; calendars in Calendar and task lists in
  Reminders, both ways, under "On My iPhone". It's off until you turn it
  on, and so is each collection. An item changed in both places keeps
  both versions. Calendar and Reminders copies need iCloud turned off for
  them, as iOS hides "On My iPhone" otherwise; Settings says so. Changes
  made in Apple's apps reach Picacho while it's open or when iOS next lets
  it run in the background. iOS's managed app configuration is now read as
  Picacho's policy, `DisableSystemBridges` included.
- **Move Mail to another account.** Settings → Backup & Sync → Move Mail
  copies or moves every folder of an account to another, server to
  server: IMAP, Gmail, Microsoft 365, Exchange, JMAP, Proton, Tuta and
  zero-access Pinal Mail. Read, starred and
  replied marks and arrival dates are kept, mail already there isn't
  copied again, and Gmail's archived mail lands in Archive once. A move
  that stops, or meets a server limiting requests, waits and picks up
  where it left off. **Copy server filters** adds the old account's
  filters to the new one's (Gmail filters, Microsoft 365 and Exchange
  inbox rules, Sieve), filing into the folders the mail went to; rules
  the new server can't follow are left out and counted.
- **Move Calendars and Contacts.** Settings → Backup & Sync copies a
  calendar, task list, notebook or address book to another account, or
  moves it there: to leave a service such as EteSync, or to keep it
  end-to-end encrypted in a Pinal or Proton account. Nothing is removed
  unless everything was copied.
- **Tasks and notes in Proton accounts, end-to-end encrypted.** Proton
  Calendar keeps no tasks or notes, so Picacho can keep them in the
  account's Proton Drive: turn on **Tasks** and **Notes** for its calendars
  in Settings → Calendar (each is off until you do). Task lists and
  notebooks are folders in Picacho/Tasks and Picacho/Notes, each task or
  note a file of its own, and they work like any other account's. Proton's
  own apps don't show them. Turning one off removes it from this device;
  it stays in Drive.
- **Notes in Pinal accounts, end-to-end encrypted.** A zero-access Pinal
  account's calendars can keep notebooks too: turn on **Notes** for it in
  Settings → Calendar (it's off until you do). Its notebooks then appear
  in the Notes view beside the others, each note sealed on your device
  before it leaves, and you can make, rename and delete notebooks there.
  A note changed on two devices at once keeps both versions. Turning Notes
  off removes those notebooks from this device; they stay in the account.

- **Search Settings.** A field above Settings' pages finds any setting by
  its name or description, and any button, choice or note on a page, on
  every page and every mailbox's page. Settings that appear only once
  another is turned on are found too, with the one to turn on marked.
  Choose a result, or press Return for the first, to open its page with
  it highlighted and scrolled into view.

- **Calendars, task lists and address books shared with you, over JMAP.**
  What others share with you on a JMAP server (such as Picacho Server) now
  shows up next to your own, named with the owner's name: their events,
  tasks and contacts, which you can change where they let you. Ones you
  unsubscribed from stay hidden. Changing a shared calendar's colour
  changes it for you alone. Moving an event or task into a shared calendar
  or list keeps everything it had.

- **Calendars, tasks and contacts on JMAP servers update by themselves.**
  Changes made elsewhere, including in calendars shared with you, show up
  within about 20 seconds of the server announcing them, without
  refreshing.

- **A key per folder for zero-access Pinal Mail.** Each mailbox, calendar
  and address book of a zero-access Pinal account gets a key of its own,
  made on this device and kept sealed to your mail key, as Pinal Mail
  servers that support it ask; new mail, Sent copies, drafts, events and
  cards are sealed to it, and a message moved to another folder is sealed
  to that folder's key. A key rotation reseals what older keys hold before
  they're retired. Devices still on an older Picacho can't open mail sealed
  to these keys: update them too.

- **Picacho as an MCP server, for AI agents.** `picacho mcp` speaks the
  Model Context Protocol over standard input and output, so an agent that
  takes MCP servers (add one whose command is `picacho mcp`, with
  `--profile NAME` for another profile) can use Picacho's commands as its
  tools: searching and reading mail, drafts, triage, calendars, contacts,
  tasks and the rest, each giving the same JSON as `--json` does, and
  each saying whether it changes anything, may change or remove what's
  there, is safe to ask again and reaches a server, so the agent can ask
  you before it does. Long ones, such as checking for mail, say how far
  they've got as they go. Nothing but the protocol is written to standard
  output. `--read-only` offers only the tools that change nothing. The
  tier for programs in Settings → Privacy, the app lock, Pause Agent
  Access and the organization's DisableMcp hold as for any program, and
  Agent Activity shows each call as asked by an MCP server. A call the
  agent cancels stops holding up the calls after it, and the tools listed
  are those the Picacho answering can do: one still running from before
  an update offers only what it knows, and the agent is told to list them
  again once the newer one answers.
- **The `picacho` command on every system.** On Windows the installer
  puts `picacho` on your PATH: a small console program that starts
  Picacho and waits, so commands typed in Command Prompt or PowerShell
  print before the next prompt, return their exit status, stop with
  Ctrl+C, and AI agents can run `picacho mcp` with pipes; opening the
  window still shows no console. On macOS,
  `Picacho.app/Contents/Resources/install-cli.sh` links the app's
  `picacho` command into your PATH, and the link follows the app through
  updates. The Flatpak carries a `picacho` wrapper for the host that runs
  the command inside the sandbox (also published, signed, at
  linux.repo.pinal.tech and with each release), and the AppImage's
  `--install-cli` writes `~/.local/bin/picacho`, which runs that AppImage.
  On Windows, when Picacho can't open (no such profile, a Picacho running
  but not answering), the command says why and exits with status 1.

- **AI agents get context, ready-made requests, and ask you before risky
  changes.** `picacho mcp` now offers resources an agent can attach without
  calling a tool: your accounts, a message, its conversation, upcoming
  events and today's digest (`picacho://accounts`,
  `picacho://mail/{account}/{id}`, `picacho://thread/{account}/{id}`,
  `picacho://calendar/upcoming`, `picacho://digest/today`). It also offers
  four prompts, which agents show as ready-made requests: Triage inbox,
  Summarize thread, Draft reply (saved as a draft, never sent) and Meeting
  prep. Before deleting or rewriting a draft, moving mail to Trash or Junk,
  changing an event, saving over a file, or changing 25 messages or more at
  once, Picacho asks you through the agent what it's about to do, where the
  agent supports it, and does it only if you allow it; Agent Activity
  lists the ones you didn't allow. `--require-confirmation` refuses those
  changes when the agent can't ask you. An agent can also subscribe to a
  resource and is told when it changes, without filling Agent Activity
  with every look.

- **Setting up Picacho in Claude Desktop, Cursor, VS Code and
  Antigravity.** A new page,
  [The command line and the MCP server](docs/usage/cli-mcp.md), gathers
  every `picacho` command, the JSON other programs read, and how to add
  `picacho mcp` to Claude Desktop, Claude Code, Cursor, VS Code (Copilot
  agent mode) and Antigravity, with a configuration to copy for each, the
  full path to use on each system, a second server for another profile,
  what an agent never gets, and what to do when it doesn't connect.

- **One connection for many requests, for programs that ask a lot.**
  `picacho session` reads requests from standard input, a line of JSON
  each, and answers them over one connection to the running Picacho,
  several at once and each as soon as it's done, as JSON lines tagged
  with the request's id. A long request says how far it has got first:
  that it started, that it's still being worked on every few seconds,
  and for `picacho sync` each account as it's checked. Where Picacho
  isn't running, the session opens its store once and keeps it open
  while it lasts, rather than every command opening it again; opening
  Picacho meanwhile hands over to its window. `--ensure-background`, on
  any command that asks Picacho, starts Picacho's background process
  where none runs and asks it, so the commands after it find it running.
  The same limits hold as for single commands: requests as long, the
  same few answered at once, and a few sessions together, each closed
  after ten idle minutes. A request can be cancelled with a
  `{"cancel": ID}` line: one not started isn't done, a check stops after
  the account it's on, and a change already under way finishes, its
  answer saying so; nothing is ever undone. What a program asked is
  cancelled too when it goes away, and an agent cancelling a call in
  `picacho mcp` stops it in Picacho, not only waiting for it.

- **Tasks from the command line, and action items made tasks, for scripts
  and AI agents.** `picacho tasks list` lists the tasks still to do,
  soonest due first with each subtask after its parent (`--list L`, `--due
  overdue|today|upcoming|someday`, or `--completed` for those done
  lately), `picacho tasks add --title T` adds one (`--due`, `--priority`,
  `--notes`, `--tag`, `--parent`, `--list`), and `picacho tasks complete
  UID` marks one done as the Tasks view does; a repeating task comes back
  for its next time. `picacho action-items extract ID --add-tasks` turns
  the conversation's deadlines and action items into tasks, linking back
  to the message, and never adds the same one twice: an item already a
  task, still to do or done lately, is left alone. `--dry-run` shows the
  tasks as they would be saved, and with `--idempotency-key` a retried
  `tasks add` makes one task, not two, even after Picacho restarts and
  in To Do, Google Tasks and Exchange, which name tasks themselves. Listing needs **Read mail**;
  adding and completing, `--add-tasks` included, need **Read, draft and
  calendars**. None of them is answered while Picacho is locked, lists of
  accounts kept from programs are left out, and what Proton's and
  zero-access Pinal Mail's tasks say is never given. Nothing deletes a
  task.
- **Calendars and contacts from the command line, for scripts and AI
  agents.** `picacho calendar list` lists your calendars and which may be
  written, `picacho calendar events --from WHEN --to WHEN` the events
  between two times (each time a repeating event happens on its own), and
  `picacho calendar freebusy` when you're busy and your free times in
  your working hours, and, with `--attendee`, when others are, as Find a
  Time asks your calendar server. `picacho calendar event create --title
  T --start WHEN` adds an event and `picacho calendar event update UID`
  changes one; `--dry-run` shows the event as it would be saved, and with
  `--idempotency-key` a retried request makes one event, not two, even
  after Picacho restarts. Events written by programs never have guests and
  meetings are left to you, so nothing is ever sent to anyone.
  `picacho contacts search WORDS` and `picacho contacts get ID` read your
  address book (never a photo). Reading events and contacts needs **Read
  mail**, writing events **Read, draft and calendars**; none of them is
  answered while Picacho is locked, and calendars and contacts of accounts
  kept from programs, and what Proton's and zero-access Pinal Mail's say,
  are left out.
- **Triage mail from the command line, for scripts and AI agents, and
  undo it.** `picacho message mark --read|--unread|--star|--unstar`,
  `picacho message move --to FOLDER`, `picacho message archive`,
  `picacho message trash` and `picacho message snooze --until WHEN` (or
  `--for 2h`) take up to 500 messages at once, as a search lists them,
  and do what the window's commands do, without opening it. Each prints
  the messages it changed (with their new ids where a move gave them
  others) and an undo token: `picacho message undo TOKEN` puts them back
  as they were, for a day; snoozed mail goes back where it was, read or
  unread as it was. Nothing is ever deleted for
  good. `--dry-run` shows what would change first. They need **Read and
  draft** in Settings → Privacy → Programs on This Computer, aren't
  answered while Picacho is locked, do nothing unless every message is
  one programs may read, never move mail into a folder kept from
  programs, and with `--idempotency-key` a retried request is done once.
- **Drafts from the command line, for scripts and AI agents, without
  opening Picacho.** `picacho draft create` saves a new draft in Drafts,
  or, with `--reply-to ID` (and `--reply-all`), a reply started as Reply
  and Reply All start one: from the address of yours it came to, to the
  right people, "Re: …", in its conversation, signed and quoted as
  Settings → Composing says. `picacho draft list` shows your drafts and
  which you have open, `picacho draft update ID` changes one's recipients,
  subject, text or files, and `picacho draft delete ID` deletes one; a
  draft you have open in Picacho, scheduled to send or being sent is left
  alone. Drafts reach the server's Drafts folder right away, even when
  Picacho isn't running, and attached files are copied with the draft, so
  a script may delete its own. Nothing is ever sent from the command line: `picacho open LINK`
  opens a draft in Picacho's window for you to review and send. They need
  **Read and draft** in Settings → Privacy → Programs on This Computer,
  aren't answered while Picacho is locked, never give what an encrypted or
  zero-access draft says, and with `--idempotency-key` a retried request
  saves one draft, not two.
- **Summaries, digests, action items, parcels, receipts and trips from
  the command line, for scripts and AI agents.** `picacho summary get ID`
  prints the summary Picacho already wrote of a conversation (in the
  reader, or as mail arrived), `picacho digest show` the newest daily
  digest kept (`--account`, `--day`, `--period` choose another), and
  `picacho action-items extract ID` the deadlines and action items in a
  conversation, as Extract Action Items finds them, without making tasks.
  `picacho parcels list`, `picacho receipts list` (with what was spent)
  and `picacho trips list` (`--upcoming` for those not over) list what
  your Summary shows, a page at a time, with each item's messages. They
  only read: nothing is summarized, built, downloaded or looked up for a
  program, a summary is given only while it's of the mail as it is now,
  passwords and keys stay hidden as Settings asks, and what you hid from
  the Summary stays hidden. They need
  **Read mail**, aren't answered while Picacho is locked, and leave out
  accounts and folders kept from programs and anything from end-to-end
  encrypted or zero-access mail. Summaries and digests print between the
  same untrusted-content markers as messages, and every answer is marked
  `"untrusted_content": true`.
- **List and save attachments from the command line, safely for AI
  agents.** `picacho attachment list ID` lists a message's attachments:
  each one's number, its name as the message gives it, the name it's saved
  under, its type and size, and whether it can be saved now.
  `picacho attachment save ID PART --out PATH` saves one from the message
  as it is on this computer (nothing is downloaded), as a new file or into
  a folder under a safe name, readable only by you and marked as
  downloaded where the system marks downloads. It never writes through a
  link, into a hidden folder (such as `~/.config` or `.git`), into the
  system's folders, apps' own data or Picacho's own, never over a file
  unless you add `--overwrite`, and `--max-bytes N` refuses anything
  larger. It needs **Read mail**, isn't answered while Picacho is locked,
  and never gives what end-to-end encrypted or zero-access mail holds.
- **Read a message or a conversation from the command line, safely for AI
  agents.** `picacho message get ID` prints a message and `picacho thread
  get ID` the conversation it's in (IDs as `picacho search` gives them):
  who sent it, to whom, when, the subject, attachments' names and the text
  as a reader sees it — no scripts, styles, pictures or tracking pixels,
  nothing the message's markup or styles hide on a phone or a computer
  (its style sheets are applied as a mail client applies them), no
  low-contrast or tiny text, no zero-width or other invisible characters,
  and without the
  quoted message and signature unless you add `--quotes`. `--markdown`
  keeps headings, lists, tables and links; `--html` and `--raw` give the
  message as received. Every message is marked `"untrusted_content": true`
  with its `provenance` (which fields the sender wrote, what was taken out,
  how many hidden elements there were, and how many style sheets on the
  web it names weren't loaded), and plain text and Markdown print
  the text between markers the message can't forge. Nothing is downloaded
  or loaded to read it. It needs **Read mail** in Settings → Privacy →
  Programs on This Computer, isn't answered while Picacho is locked, and
  leaves out accounts and folders kept from programs and what end-to-end
  encrypted and zero-access mail says.
- **Choose what programs on your computer can ask Picacho.** Settings →
  Privacy → **Programs on This Computer** chooses, as tiers, what scripts
  and AI agents using the `picacho` command line or `picacho mcp` get: **Nothing**, **Counts and senders** (counts,
  checks, and searches by sender, subject, date and folder, without
  previews), **Read mail** (searching what messages say, with previews),
  **Read and draft** (new messages for you to finish) and **Read, draft and
  calendars**. Turn accounts off so programs never see them, and keep
  folders from them with **Choose Folders**. **Hide sign-in codes from
  programs** and **Hide passwords and keys from programs** are on unless
  you turn them off. Programs see no mail while Picacho is locked, and
  never what end-to-end encrypted mail or Proton and zero-access Pinal Mail
  mailboxes say. Programs get nothing about mail until you choose a tier.
  A request beyond the tier is refused with the code `scope`, and
  `picacho capabilities` lists the tier each command needs.
- **Pause Agent Access, and see what programs asked.** Settings → Privacy →
  Programs on This Computer has **Pause Agent Access** at the top: one
  click and scripts and AI agents get nothing about your mail, whatever
  you allowed, until you turn it off (refusals have the code `paused`;
  they can still lock Picacho). **Agent Activity** below it lists the
  newest requests programs made — when, from which profile, the command,
  whether the command line or an AI agent's MCP server asked, the account
  and how it ended — with **Refresh**, **Show More** and **Clear Log**. It
  never records what was searched for or what a message says, and keeps
  the newest 1,000 requests in Picacho's database, encrypted with it.
  Requests Picacho turned away before answering — unreadable, too many at
  once, cancelled before they started — are listed too, and a profile you
  renamed is shown by its new name.
- **Organizations can limit what programs ask Picacho.** The policy's
  **DisableCliAutomation** keeps the command line from answering about mail,
  **DisableMcp** does the same for AI agents' Model Context Protocol
  servers, and **AllowedAutomationScopes** lists the only tiers Settings
  offers; refusals have the code `policy`. `picacho mcp` doesn't offer AI
  agents the tools, resources and prompts the policy keeps from them, and
  no program can get around a switch by saying it's Picacho's command line
  or its MCP server: only Picacho's own program is taken as either, and
  any other is held to both switches and shown in Agent Activity as
  **Another program**.
- **Nothing about mail reaches a program while Picacho is locked.** Every
  command, tool and resource that reads or changes mail, drafts, events,
  contacts or tasks answers `locked` until you unlock Picacho; counts,
  checking for mail and the lists of accounts, folders and calendars still
  answer, as the tray and widgets do.
- **Local Folders work with mbsync, isync and offlineimap.** Choose the
  Maildir tree such a tool syncs as Local Folders' location and it's seen
  as one (⋯ → **Kept in Sync by Another App** says so, and turns it off or
  on): mail the tool delivers, marks or removes shows on the page as it
  happens, and what you do in Picacho — marking, moving, copying in mail,
  deleting — is what the tool syncs back. A message moved between folders
  loses the tool's UID from its file name, as mbsync asks, so it's uploaded
  to its new folder. Its files stay plain even while Picacho's data is
  encrypted, since the tool uploads them; Pinal Mail's end-to-end encrypted
  mail isn't copied there. Maildir++ trees (mbsync's `SubFolders
  Maildir++`, Dovecot's: the inbox at the top, `.Folder.Subfolder` beside
  it) and offlineimap's flat ones (`Folder.Subfolder`) are recognized and
  written as such, international names included; ⋯ chooses the layout by
  hand. Any Local Folders tree is now watched for other apps' changes while
  the page is open, on Android too.
- **Extensions: send mail to note apps, issue trackers and CRMs without
  shell glue.** An extension is a folder in Picacho's data folder's
  `extensions/` with an `extension.json` naming its program and what it may
  read (the message's text, or the whole message) and do (mark, star, add
  labels, add to the note). Settings → Rules & Layout → Extensions lists
  them and allows each on this computer; rules get **Send to extension**,
  and a message's menu **Send to** each allowed one. Picacho hands it the
  message as JSON on its input and does only what it's allowed of what it
  answers (`{"actions": [{"type": "label", "name": "Ticket 42"}]}`). It
  runs without a shell, with an emptied environment, in its own folder, for
  30 seconds unless it asks for up to 2 minutes, and asks to be allowed
  again whenever its `extension.json` changes what it runs or may do. On
  Linux (Landlock) and macOS it can write only in its own folder and the
  folders its `extension.json` names (never Picacho's data), and uses the
  network only if it says `"network": true`; Settings says what holds on
  each computer. Everything it started is stopped with it when it runs too
  long, on Windows too.
- **S/MIME security keys work with no setup.** Settings → Encryption →
  Add Certificates now finds a YubiKey's PIV or a PIV smart card by itself:
  leave the module empty and Picacho tries the standard OpenSC and Yubico
  modules wherever they're installed (Linux distributions, p11-kit's
  configuration, Flatpak, NixOS, Homebrew, MacPorts, Program Files), then
  the card itself over the smart card service, with no module installed at
  all. A wrong PIN stops there, so it costs one try, and the card says how
  many are left. With two keys connected, only one is ever sent the PIN:
  keys already added are skipped, so each new key is added in turn with
  its own PIN.
- **Send As and Send on Behalf for shared mailboxes.** An other address in
  Settings → account → Sending can be marked as a shared or someone else's
  mailbox you have Send As or Send on Behalf permission for (Exchange,
  Microsoft 365 over IMAP, Graph or EWS). The composer's From menu lists
  them under your mailbox with whose mailbox each is, and From reads as
  recipients will see it ("Ana on behalf of Sales"). Send on Behalf names
  you as Sender, so bounces come back to you and your own certificate signs.
  When the server refuses, sending says which permission to ask the
  mailbox's administrator for. On Microsoft 365 (through Graph) and
  Exchange Web Services, a shared mailbox can keep what you send as it in
  its own Sent Items, where everyone sharing it sees it, and Exchange
  accounts list the shared mailboxes you can open, to add in a click.
- **Search mail by meaning, on the device.** Turn on Settings → Local AI →
  Search by meaning, and the search field also finds mail about what you
  type when you've forgotten its words: "flight confirmation from last
  autumn" finds the airline's booking from October. A small model
  (multilingual-e5-small, about 132 MB) reads each message once in the
  background and works beside the full-text index; your operators still
  narrow what it finds, times like "last autumn", "in March" or "two weeks
  ago" narrow it to then (in other languages too with Understand typed
  dates on, seasons as your hemisphere has them), and "Includes mail
  similar in meaning" says when it added some. The newest mail is read
  first. `picacho search` finds the same. Nothing leaves the device, and
  turning it off deletes the model and what it kept.
- **Extract Action Items.** A message's menu now turns its conversation's
  requests, deadlines, checklists and "Next steps" into tasks in one click,
  each due when the mail says ("by Friday", "end of the month", "March 3,
  5pm"), named by what to do, and linking back to its message. On a
  computer with the summary model downloaded, it also reads requests in
  any language and however they're worded; only sentences really in the
  mail become tasks. Undo takes them back, and extracting again adds
  nothing twice. Encrypted mail is left out of it.
- **Writing help in the composer, on the device.** Turn on Settings →
  Local AI → Writing help, and the composer's ✨ button (or the formatted
  editor's slash menu) can proofread what you wrote for spelling, grammar
  and clarity, showing each correction struck through and written in;
  write notes out as a whole message; make a draft professional, friendly
  or concise; and, in a reply, suggest three short replies to the message.
  It works on your selection, or on everything you wrote (never the quote
  or signature). Nothing changes until you click **Replace** or a reply;
  only the words that changed are rewritten, so your formatting,
  pictures and tables stay, and one undo puts your text back. It runs on Apple's Foundation Models,
  Gemini Nano (Android's Play build, long drafts a few paragraphs at a
  time) or Qwen3, the model summaries use: nothing you write leaves the
  device or is kept. Replies can also be suggested as you start a reply
  (off by default).
- **Organization policies for managed computers.** Administrators can set
  Picacho's policy for everyone on a computer: `/etc/picacho/policy.json`
  on Linux, a configuration profile's managed preferences on macOS, and
  Group Policy on Windows (ADMX template in `packaging/windows/policy`). A
  policy can require the encrypted database (Picacho encrypts it as it
  opens, and it can't be decrypted), require the app lock (a new window
  asks for a passcode before anything else) and cap its time away, keep
  mail away from translation services outside the device, turn off or
  limit cloud storage for large attachments, set the proxy (as a default,
  or locked), trust the organization's certificate authorities, and set
  the single sign-on for its domains when accounts are added. Settings →
  Privacy shows what the policy sets and anything in it that couldn't be
  used; settings it sets can't be changed. See `docs/usage/managed.md`.
- **Contacts from signatures.** When a sender's signature has their job
  title, organization, phone numbers or postal address, the reader's
  contact panel shows what it found under their name. **Add Contact**
  saves them to your address book in one click; for someone already in
  it, the panel lists only what is new or changed (a new title, another
  number) and **Update Contact** adds it to their card. **Review** opens
  the details in the contact editor first, and the close button hides
  the suggestion. On phones and tablets, and in a desktop window too
  narrow for the panel, the same suggestion appears as a banner above the
  message. Signatures are read in English, Spanish, German, French,
  Portuguese, Japanese, Chinese, Russian, Arabic and Hebrew, including
  full-width numbers. It reads their newest signature, including the
  message you have open when it was decrypted or downloaded but not
  saved, never the quoted message, and nothing is saved until you click.
- **Warnings about senders passing for someone you know.** A banner above
  the message points out mail that uses the name of a VIP, a contact or
  someone you correspond with often from an address that isn't theirs
  ("Ana Lima" from a new Gmail address, or a name that is a familiar
  address), and mail from a domain that imitates one you correspond with:
  look-alike letters from other alphabets or digits (`paypa1.com`,
  `аpple.com` in Cyrillic), a letter or two apart (`linkedln.com`), or the
  familiar name with words added (`acme-billing.com`). **Trust Sender**
  stops the warning for that address, and **Move to Spam** is beside it.
  It works out who you know on the device from your VIPs, contacts and
  recent mail, and stores nothing new. Settings → Reading turns the
  warnings off and lists the senders you trusted. Message windows show
  the same warning under the sender.
- **DMARC and TLS reports as tables, and your domain's health.** DMARC
  aggregate reports (`.xml.gz`, `.zip` or plain XML) and SMTP TLS reports
  (`.json.gz` or JSON) show above the message as pass and fail tables
  instead of raw attachments: for DMARC, each sending server's messages
  with DMARC, DKIM and SPF results and what the receiver did, with totals
  and the policy applied; for TLS, each policy's successful and failed
  sessions, then why sessions failed, by receiving and sending server.
  An account at a domain of its own has **Domain health** in its
  Settings (replacing the TLS reports check), also part of Diagnostics'
  security checks: SPF (one record, its DNS lookups across includes, how
  it ends), DKIM keys (under the selectors your Sent mail and its DMARC
  reports name, and common ones; type, size, revoked or testing), DMARC
  (policy, percentage, report addresses and whether outside ones agreed
  to take reports), MX (and null MX), MTA-STS, DANE for the MX hosts,
  TLS-RPT, BIMI (record, logo address, mark certificate verified) and the
  Web Key Directory's key for your address, each graded in one table.
- **Whole conversations and selections as one PDF.** **Print
  Conversation…** and **Save Conversation as PDF…** (the reader's and the
  message list's menus, the File menu, the command palette) print or save
  every message of a conversation, oldest first, in one paginated,
  searchable document for legal, accounting, compliance and support
  records; a selection saves as one PDF the same way. Several messages
  begin with a contents page (dates, people, and each message with the
  page it starts on, linked), are numbered, and are bookmarked in the PDF,
  whose document information names the conversation, its dates and its
  senders. Headers can show each message's Message-ID, a message that
  couldn't be downloaded whole says so, and anything left out past the
  most pages is said on the pages themselves. A conversation is completed
  from its server first (messages filed elsewhere or not listed yet), and
  says so if the server can't be reached. **Archival PDF (PDF/A-2b)** is a
  choice for saving, also for mail with photos or characters no font has.
  Up to 2,000 messages and 5,000 pages, read and laid out one message at a
  time with progress shown, and written to the file only once whole.

- **Scheduled inbox delivery.** Settings → Inbox Control → **Deliver
  mail on a schedule** surfaces new mail in batches at the times chosen
  (09:00, 13:00 and 17:00 to start with, on chosen days) rather than as it
  arrives. Quiet hours only silence notifications; with delivery on, mail
  that came since the last delivery waits outside the inbox, its unread
  counts, the widgets and the app icon, unannounced, then arrives together
  and is announced once at its time. **Deliver now** (above the inbox, in
  Settings and the command palette) brings it at once, VIPs' mail comes
  straight through unless that's turned off, and search still finds
  waiting mail (All Mail, Starred and saved searches leave it out until
  it's delivered). On iOS the delivery's notification is scheduled with
  the system, so it shows on time even while Picacho isn't running.
  Nothing changes on the server.

- **POP3 mail is dated when it arrived.** Messages downloaded over POP3
  take the time the provider's server received them (its own `Received`
  header) rather than the date the sender wrote, as IMAP mail does, so a
  backdated message no longer sorts below older mail.

- **Replies from plus addresses, and +tags in a click.** Mail sent to
  `you+tag@example.com` (in To or Cc, or by Bcc or a list, as Delivered-To
  says) is answered from that plus address, on the account's address or
  any of its other addresses, and your plus addresses are never copied on
  a reply. The composer's **+tag** beside From makes a tag for whom the
  message is to (`shop` for `orders@mail.shop.co.uk`) or a random one,
  changed or taken off in place. From names the plus address while the
  envelope keeps the mailbox's own, so servers' sender checks, signing
  keys and bounces work as before. If a server refuses the plus address,
  the message comes back with From set to the address itself, ready to
  send again, and replies from that address stop using plus addresses
  until one goes through.

- **Recipient rules: format, signature and encryption by recipient,
  domain and sender.** Settings → Composing → **Recipient rules** chooses
  plain text or formatted, no signature or a signature of its own, and
  encryption **When possible** or **Always** (OpenPGP, S/MIME or either)
  for particular addresses and domains (subdomains included), for everyone
  inside or outside the organization, or for everyone, optionally only for
  one mailbox or sending address, which gives it its own defaults: plain
  text for `lists.kernel.org`, a formal signature outside the company and
  none inside, always encrypted to `legal@example.com`. The composer
  applies them as recipients and the sender change and says what they did.
  **Always** fails closed: encryption stays on, and a message to someone
  it covers isn't sent while their key is missing, expired or revoked
  (OpenPGP keys are looked up, and refreshed for revocations and
  renewals, first; S/MIME certificates are checked against their issuers'
  revocation lists, and a rule can require that check), whatever made it:
  scheduled mail whose key expired meanwhile, the Outbox, automatic
  replies. Invitations, their answers and read receipts go encrypted to
  them, redirects go as encrypted attachments, and their drafts reach the
  server only sealed. Drafts remember what was chosen by hand, so reopened
  ones follow the rules for the rest.

- **A command line for launchers, scripts and window managers.**
  `picacho unread` prints the unread count (`--by-account` for each
  account's), `picacho search` the newest messages matching a search as the
  message list takes it (a word anywhere in a subject, a sender or a
  preview: `voice` finds "invoice"), with the link that opens each, `picacho sync`
  checks for new mail now and waits until it's done, `picacho lock` locks
  Picacho, and `picacho compose --to … --subject … --attach …` opens a new
  message with its files (nothing is sent). Each asks the Picacho that's
  running, over the socket a second launch uses (only your own programs are
  answered), or answers by itself when none runs; `--json` prints the whole
  answer, and the exit status says what went wrong. Commands that touch
  mail answer only once Settings → Privacy → **Programs on This Computer**
  lets programs in, and wait behind the app lock. Picacho starting in the
  background (at sign-in, or for a push) while a command answers by itself
  waits for it to finish, rather than not starting.

- **The command line speaks to other programs and agents in one shape.**
  `--format json` (or `--json`) prints every answer and every error,
  mistakes in the command itself included, as one versioned object
  (`schema_version`, `ok`, `command`, then `data` or an `error` with a
  stable `code`, a message and the exit status); `--format jsonl` prints a
  line per message or account and a closing summary, and `--format
  markdown` prints tables. `picacho help search` (or `picacho search
  --help`) explains one command. `--input-json -` or `--input-json @FILE`
  takes the request's fields as JSON, options typed after it adding to
  them; `--dry-run` checks a request (its accounts, files and the lock) and
  prints it without doing it; `--idempotency-key KEY` makes `sync`, `lock`
  and `compose` sent again with the same key answer as the first time
  instead of opening a second message, for a day, even when the retry
  reaches a Picacho started since (the window opened after the command
  line answered by itself, or Picacho opened again); and `--non-interactive` never waits
  for a person, refusing standard input from a terminal and a new message
  while Picacho is locked.

- **Scripts and agents can look around, and read results a page at a
  time.** `picacho status` says how Picacho is: which process answered,
  whether it's locked, what programs may ask and whether Pause Agent Access
  is on, and, where programs may count mail, the accounts, unread mail and
  workspace on. `picacho accounts`, `picacho folders` and `picacho
  workspaces` list what programs may name (never accounts or folders kept
  from them). Searches and lists come a page at a time: each answer says
  `has_more` and gives `next_cursor` for `--cursor` (or skip with
  `--offset`), and a search's next page stays put while new mail arrives
  and never repeats a message shown under another label. A search also
  says `total`: how many messages match.
  `--fields id,subject` prints only those fields, `--compact` a few, and
  `--full` every one, with each message's text under **Read mail** (cut by
  `--max-body-chars`, sign-in codes and passwords hidden).

- **The command line says what it can do.** `picacho capabilities` lists
  each command with how far it reaches (reading counts, reading mail,
  changing something in Picacho, or opening something for you to finish),
  its limits, options, formats and exit statuses, and what the Picacho
  that's running can do, so a script can tell when it needs restarting
  after an update. `picacho schema search` (or `picacho schema` for
  every command) prints the JSON Schema of what a command takes and
  prints. A request the running Picacho is too old for is refused as
  `unsupported`, naming what's missing.

- **Conversations as a tree.** Settings → Reading → **Show conversations
  as a tree** (or **Tree** beside a conversation's heading in the reader)
  lists the whole conversation above the open message by who replied to
  whom: each reply indented under the message it answers (In-Reply-To, and
  the newest of References the conversation holds, so a reply whose parent
  wasn't downloaded hangs from the nearest ancestor that was), replies to
  one message oldest first, the open message marked. A long conversation
  shows the way from its first message to the open one and the open one's
  replies, folding the rest. **By date** goes back to oldest first. With
  **Group by Conversation**, the message list shows conversations as trees
  too: a chevron on a conversation's row opens it into its messages in
  reply order, each indented under the one it answers, and closes it again
  (desktop rows, the table and phones); conversations left open are still
  open the next time Picacho starts. **Show conversations as a tree** is
  shared by Settings Sync with the other reading settings.
  References that loop are broken, and a message whose References doesn't
  name the message In-Reply-To answers now names it last.

- **Patches in mail.** Plain-text messages with a patch in them (`git
  format-patch` and `git send-email`'s, or a `.diff` pasted in) show it as
  a colored diff: each file under its path with how many lines it adds and
  removes, added lines on green and removed ones on red with their line
  numbers, hunk headers and diffstats colored, and the message's own words
  around it as before. In a line replaced by another, the words that
  changed are marked on a stronger tint. Merges' combined diffs (`diff
  --cc`, `@@@ … @@@`) are read by their column of signs per parent, and a
  line one side removed has its changed words marked against what was
  added over that side. Diff
  lines can be selected and copied like the message's words (without
  their line numbers), and Find in Message keeps the diff's colors while it
  searches. A hunk holds exactly the lines its header counts, so
  the "-- " and Git version after a patch, or a list after it, aren't
  colored. Reviews' quoted hunks (`> +added`, `> -removed`), trimmed and
  with comments between, are colored inside their quote. Each hunk has
  **Quote in Reply**, which answers quoting just that hunk and its file's
  header, to comment under it (again with a reply open, it adds the next
  hunk to that reply; a formatted reply quotes it as a `diff` code block),
  and **Copy**. A patch's characters that reorder text (as "Trojan Source"
  hides changes with them) show as their codes, with a warning above it. A
  long patch shows its first 800 lines until **N more lines of the patch**;
  past 5,000 lines the rest is plain text. The attachment preview colors
  `.patch` and `.diff` files the same way.

- **Sync Diagnostics.** Settings → Developer → Sync Diagnostics, off until
  you turn on **Record Sync Diagnostics** (nothing is recorded before, and
  turning it off forgets it all), shows, for each account, its servers and
  what they say they can do (IMAP, POP3, SMTP and ManageSieve capabilities,
  a JMAP session's, Exchange's version, a CalDAV or CardDAV server's
  compliance classes), each with the RFC that defines it; how Picacho's
  last connection to each was secured (TLS version, cipher suite,
  certificate, verified, pinned or by an exception, a client certificate
  presented, how long it took, or why it failed), for web connections and
  Proton's API and Drive as for mail protocols; and its recent syncs, draft
  syncs, calendar and contacts syncs and sends, how long each took and each
  error, with the typical and slowest times and failures in a row.
  Calendars and contacts that use no mail account (CalDAV, CardDAV,
  subscribed calendars, directories) have an entry of their own. **Run
  Checks** looks at each server's TLS and certificate chain and its DANE
  (TLSA) records, validated with DNSSEC and matched against what it shows,
  and at the email domain's MX records, MTA-STS policy (and the MX hosts it
  doesn't name), TLS-RPT addresses and DANE. **Export Redacted Diagnostic
  Bundle** saves a ZIP for a bug report, with passwords, tokens, keys, your
  addresses, names and folders' names scrubbed and no mail at all; **Copy
  Summary** copies the account's part, redacted the same way. The background
  process's syncs are recorded too, and follow the switch; **Clear** forgets
  it all.

- **Read Aloud.** Listen to a message or the Daily digest with your
  system's own voices, without running a screen reader: from a message's
  menu, the reader's toolbar (add **Read Aloud** in Settings → Appearance →
  Toolbars), the digest page, the command palette or ⌘⌥U (Ctrl+Alt+U). A
  player over the bottom of the window shows the sentence being read with
  its word highlighted, and goes back or on a sentence, pauses and resumes,
  and reads from 0.5× to 3× (Settings → Reading → Read Aloud). Messages are
  read with their sender, subject and date, links named by their site, and
  each part in a voice of its language; quoted text and signatures are left
  out unless you choose otherwise. It uses AVSpeechSynthesizer on macOS and
  iOS, Windows' speech voices, Android's text-to-speech (only voices on the
  device) and Speech Dispatcher on Linux, which the Flatpak can now reach.
  Pausing stops at the word being read and resumes from it, and on iPhone
  and iPad reading goes on in the background and with the screen locked,
  with play, pause and next and previous sentence on the lock screen and
  in Control Center.

- **Dictate messages.** The composer's microphone button (⌘⌥D, Ctrl+Alt+D)
  types what you say with your system's speech recognition: macOS's own
  Dictation on a Mac, and on iPhone, iPad, Android and Windows a
  "Listening…" line with the words as they're recognized, each phrase typed
  at the cursor when you pause. iOS keeps recognition on the device, and
  Android uses its on-device recognizer where it has one.

- **Keyboard shortcut presets.** Settings → Keyboard Shortcuts starts every
  shortcut from the mail app you're used to in one click: Picacho Default,
  Gmail / Superhuman, Apple Mail, Thunderbird or Vim / Mutt. Change single
  shortcuts on top of it; resetting one, or all, goes back to the preset's
  keys. Single-key shortcuts such as Gmail's `e` or Mutt's `d` work whenever
  you aren't typing in a field or looking at a dialog, and can now be
  recorded for any action outside the composer.

- **Syntax-highlighted code and LaTeX math in formatted mail.** Code blocks
  are sent colored by language, in a box of your chosen colors (Settings →
  Composing → Code and math), as inline styles every mail app keeps. Name
  the language after the ```` ``` ```` that starts a block (```` ```rust ````),
  or Picacho recognizes it from the code. Turn on **Render LaTeX math** to
  send `$…$`, `$$…$$`, `\(…\)` and `\[…\]` equations (and ```` ```math ````
  blocks) as pictures drawn on your device, with their LaTeX as the text
  shown where pictures are blocked; prices like "$5 or $10" stay text. The
  draft and the plain-text version keep what you wrote.

- **A Board for tasks.** Tasks can be shown as a board instead of a list,
  in columns by status (Not started, In progress, Waiting, Completed) or by
  priority (High, Medium, Low, No priority). Drag a card to another column
  to start a task, mark it waiting, finish it, open it again from
  Completed, or change its priority; Undo puts it back. Each card's Move
  menu does the same from the keyboard and on phones, and the task editor
  sets a task's status too. Statuses are kept where your tasks are:
  CalDAV, JMAP, Exchange and Microsoft To Do keep them on the server, and
  Google Tasks on this device.

- **Time-blocking from your inbox.** Drag an email or a task onto the
  calendar to block out focus time for it: on the Day or Week grid where you
  drop it, on a day of the Month grid at that day's first free time.
  Dragging over the sidebar's Calendar opens it. **Plan** shows your open
  tasks and flagged and unread mail beside the calendar, each also blocked
  out at your next free time with one click (and from a message's menu or a
  task's row). Each block links back: the event opens its email or task
  again, and Undo takes it away.
- **A second time zone** beside the Day and Week grids' hours, chosen with
  the globe in the toolbar (a city or a zone), marking where it's already
  the next day.
- **Insert Available Times** in the composer (More, or `/available`): your
  free times within your working hours, from the calendar, written into the
  reply as a list by day, in your zone and optionally theirs.

- **Trips in the Summary.** Flights, trains, buses, hotel stays and rental
  cars your mail says are booked now show as trips: a **Trips** widget with
  your next trips and what's next in each, and a **Trips** page with every
  trip as a card and its bookings as a timeline, with confirmation codes
  (PNR), departure and arrival, check-in and boarding times, gates,
  terminals, platforms and seats. **Add to Calendar** puts a booking, or a
  whole trip, in your calendar in one click, in the departure airport's time
  zone with the details in its notes and a reminder; adding it again after a
  gate change updates the event. Without a calendar connected, it saves a
  calendar file for any calendar app. Bookings are read on this device from
  the reservation markup airlines and hotels send, or else from the email's
  text (in English, German, Spanish, French, Italian, Portuguese and Dutch);
  later emails update gates, times and cancellations. The briefing mentions your next trip, the Desktop
  Widget window has a Trips tab, and KDE Plasma a Picacho Trips widget.
  While mail is hidden outside Picacho, widgets say only that a trip is
  coming, not where.

- **Pin to Top, kept by the server.** Pinning a message keeps it anchored
  above newer mail in its folder, apart from its star, and now syncs: the
  `$Pinned` keyword over IMAP (each mailbox's own), `$pinned` over JMAP,
  Outlook's own pin for Microsoft 365, Outlook.com and Exchange (pins made
  in Outlook show here too), and Pinal Mail's zero-access flags. POP3,
  Gmail through its API, Proton and IMAP mailboxes that refuse new keywords
  have Picacho keep the pin, shared with your other computers and phones
  through the account's server as notes on messages are; POP3's stay on
  this computer. A folder keeps up to five pinned, counting what the server
  has pinned there (Settings → Rules & Layout → **Pinned messages per
  folder**, 2 to 5);
  in a list grouped by conversation the whole conversation is anchored.
  A pin belongs to its folder: moving the message unpins it, and Undo pins
  it again. Pinned mail stays on this computer past the sync window. Pins
  made by earlier versions are kept, in each folder their message is in.
- **Split and merge conversations by hand.** **Split from Conversation**
  in a message's menu takes it, and the replies to it, into a conversation
  of their own, for two unrelated alerts grouped by a shared subject (or by
  a server that threads by subject); with several messages selected,
  **Merge Conversations** puts back together what a mail app that broke
  In-Reply-To split apart. Later replies follow. **Group Automatically
  Again** undoes either. Kept on this computer only, and followed by the
  list, the reader, muting and watching, and summaries.
- **Storage cleanup.** Settings → **Storage** shows what your mail takes and
  what to clean up first: each account's server storage (its quota, the
  deleted mail the server still keeps where it says, and its largest
  folders on servers with STATUS=SIZE) beside what its mail takes here;
  the room Picacho takes on this device as one bar, split into the mail
  database (with **Give Back Free Space**), Maildir storage, Local
  Folders, Local AI's and translation's models, opened attachments' copies
  (**Clear**) and unfinished downloads; and the top senders by size, the
  largest messages and the largest attachments, of one account or all of
  them, with the largest messages in Local Folders. **Strip** takes a
  message's attachments out (one, or all of them), on its server too,
  leaving a short note in each one's place; **Detach…** saves them to a
  file first. Local Folders' messages can now be stripped and detached
  too, from Storage, a message's menu or the attachments in its preview:
  the file is rewritten in place, keeping its name and marks, and never
  over a change another app made meanwhile.
- **Attachments previewed inside Picacho.** **Preview** beside a PDF, text
  file, source code, CSV or TSV, Word, Excel, PowerPoint, OpenDocument,
  Rich Text or HTML file or an archive (and **View** in the attachment
  browser) shows it in Picacho's own read-only preview instead of another
  app: a PDF's pages, zoomed, and its text; a Word or OpenDocument
  document with its headings, bold and italic text, lists and tables; an
  Excel or OpenDocument spreadsheet's sheets as tables; code coloured; a
  CSV's table; an HTML file's text and source, with nothing in it loaded
  or run; other documents' text and an archive's file names. A PDF that
  needs a password asks for it, and forgets it when the preview closes.
  **Copy Text**, **Open in Another App** and **Save…** are at its foot.
  PDF pages and text are read by a renderer written in Rust that forbids
  unsafe code (hayro), in a separate process held to memory and time
  limits that can't open files or connections (Linux, macOS, FreeBSD) or
  write the person's files, start programs or use the clipboard
  (Windows), so a hostile PDF can't harm Picacho. Characters that would
  disguise text or a file's name ("Trojan Source") are shown as their codes.
- **Unlock with a security key.** Settings → Privacy → App Lock →
  **Unlock with a security key** sets up FIDO2 security keys (YubiKey,
  Nitrokey, SoloKey, Token2 and most others) that unlock Picacho with a
  touch, and their PIN if they have one: on a computer the lock screen looks
  for one as it appears, so plugging it in and touching it unlocks. It uses
  the keys' `hmac-secret` extension, so Picacho keeps nothing that unlocks
  without the key itself. For Linux desktops without a fingerprint reader
  especially; also on Windows (through Windows' security key dialog, on
  Windows 10 21H2 and later), and over NFC on phones. Keys are named as
  they're added, and can be renamed.
- **A security key for the encrypted database.** With the local database
  encrypted, **Require a security key to open Picacho** keeps its key only
  wrapped by your security keys instead of in the system keychain: Picacho
  opens once one is plugged in and touched (and the app lock doesn't ask
  again). Mail isn't checked in the background until then, and a
  notification says so; set up a spare key.

- **Network settings per account.** Settings → Network → **Settings for**
  gives one account settings of its own instead of the profile's: a personal
  or Proton account through Tor or a SOCKS5 proxy while a work Exchange or
  Microsoft 365 account goes straight to its servers or follows the
  company's PAC file, without a profile for each. They cover all of the
  account's connections (mail servers, web services, sign-in renewals,
  pushes, its messages' remote content), with its own proxy password, its
  own Tor circuits and its own PAC file's answers.
- **Proton Mail through Tor and proxies.** Proton accounts now connect
  through the proxy or Tor chosen in Settings → Network, the profile's or
  their own, rather than always the system's proxy. Their push
  notifications still don't go through Tor; Picacho checks for new mail
  instead.
- **Tracking pixels blocked, even with remote images on.** Mail whose remote
  images you load still doesn't load open-tracking pixels: HubSpot's,
  Mailchimp's, SendGrid's, Salesforce's, Mixmax's and other mail services'
  tracking addresses (in images, CSS backgrounds or redirects), and hidden
  1×1 tracking images from anyone. The pictures those services host still
  show. Neither do pictures whose address carries your own email address
  (as written, encoded, or hashed), whatever their size or site, nor sites
  you block yourself: **Block content from…** on an image's menu, or
  **Settings → Reading → Blocked trackers** (synced with your other reading
  settings). A small shield beside **Remote images** shows how many
  trackers were blocked, naming the services in its tooltip.
- **Find a Time.** The event editor's **Find a Time** shows a grid of the
  event's day, in the event's time zone, with a row for you and each guest:
  everyone's busy time, the time outside their working hours shaded, and
  the event's time over every row (red where someone is busy, yellow where
  it's outside their hours). Press a slot to move the event there, keeping
  its length, or pick one of the times everyone is free and at work. The
  event being moved doesn't count against you. Free/busy and working hours
  come from the calendar's server: CalDAV free-busy queries and scheduling
  (BUSY-UNAVAILABLE, and your RFC 7953 working hours), Microsoft Graph's
  and EWS's schedules with each person's working hours, Google's and JMAP's.
- **Day view by calendar.** The Day view's **By Calendar** shows a column
  for each calendar shown, side by side, and remembers the choice.
- **One-click Join Meeting.** Events with a Zoom, Google Meet, Microsoft
  Teams, Jitsi Meet, Webex or BigBlueButton meeting (found in RFC 7986's
  CONFERENCE, Google's, Microsoft's and Proton's meeting properties, or a
  link in the place, URL or notes) show a **Join** button in the event
  editor, invitation cards, the Agenda, Summary's Coming Up, the desktop
  widget window and the Calendar widgets on KDE Plasma, Windows, Android and
  iOS, and on the event's reminder notification. Only `https` links open.
- **Picacho in German.** The whole interface, the mail it writes (reply
  and forward headers, invitations, read receipts), dates, notifications,
  widgets, the installer and the app-store listing are in German, and
  Picacho follows a German system language by itself.
- **Picacho in Japanese.** The whole interface, the mail it writes (reply
  and forward headers, invitations, read receipts), dates, notifications,
  widgets, the installer and the app-store listing are in Japanese, and
  Picacho follows a Japanese system language by itself.
- **Picacho in Traditional Chinese.** The whole interface, the mail it
  writes, dates, notifications, widgets, the installer and the app-store
  listing are in Traditional Chinese, and Picacho follows a Traditional
  Chinese system language (zh-TW, zh-HK, zh-Hant) by itself.
- **Picacho in Russian.** The whole interface, the mail it writes (reply
  and forward headers, invitations, read receipts), dates, notifications,
  widgets, the installer and the app-store listing are in Russian, and
  Picacho follows a Russian system language by itself.
- **Picacho in Arabic.** The whole interface, the mail it writes (reply
  and forward headers, invitations, read receipts), dates, notifications,
  widgets, the installer and the app-store listing are in Arabic, laid out
  right to left, and Picacho follows an Arabic system language by itself.
- **Five more languages, translated by the community.** French,
  Brazilian Portuguese, Simplified Chinese, Arabic and
  Hebrew join Settings → General → Language (and Android's and
  iOS's per-app language settings), each with how much of Picacho it
  translates so far; English fills in the rest. Arabic and Hebrew lay the
  whole interface out right to left. Picacho follows the system's
  language only for languages translated throughout (English, Spanish,
  German, Japanese, Traditional Chinese and Russian). Translations are written on Weblate and arrive as pull
  requests; CI checks every language's messages against English's and
  reports each one's coverage. See docs/TRANSLATING.md to help.

- **Notebooks on every computer, whatever the account.** Settings →
  Backup & Sync → Settings Sync, encrypted, has a **Notebooks** group:
  the Notes view's notebooks on this computer and their notes go to your
  other computers sealed with the sync passphrase, through the sync
  account's server, so notes follow you with Gmail, Outlook, Exchange,
  iCloud and JMAP too, whose calendars keep no journals. Changes merge
  note by note (the newer wins, the same on each computer even for
  changes within one second) and deletions follow; the newest notes are
  shared, as many as fit in 2 MB compressed, and Settings says how many
  older ones stay on the computer they're on.
- **Full archives and scheduled backups.** Settings → Backup & Sync →
  **Export Archive…** writes everything in one ZIP file: every account's
  mail in all its folders (as mbox files, in the folders' tree, every
  message the server has, downloaded whole with its attachments and let
  go again once written), Local
  Folders, calendars and tasks (`.ics`), contacts (`.vcf`), notes
  (iCalendar journals and Markdown files), the notes on messages and a
  backup of the settings and accounts, with a `manifest.json`. With a
  passphrase the archive is encrypted as it's written (Argon2id, then
  AES-256-GCM in 64 KiB chunks), never touching the disk unencrypted;
  **Open Encrypted Archive…** opens one back into its ZIP file. **Scheduled
  Backups** makes backups on its own, daily or weekly, of the settings and
  accounts or of everything, always encrypted with a passphrase kept in
  the keychain, into a folder (on an iPhone or iPad the app's Documents,
  shown in Files; on Android a folder chosen with the document picker) or
  whichever cloud storage is set up for large attachments (its `Backups`
  folder), keeping the newest
  3, 7, 14, 30 or all; the window and the background each make them when
  due, on a thread of their own, and Settings says how the last one went,
  with **Back Up Now**.
- **An Outbox for mail sent offline.** A message sent with no connection
  (or with its server down) no longer comes back to its composer with an
  error: it waits in the Outbox, kept with the drafts, and is sent as soon
  as a connection lets it, whether the window is open (at once when one
  of the account's checks gets through, otherwise a minute later, then
  less often, up to every quarter hour) or Picacho runs in the background.
  The sidebar (and, on a phone, the mailboxes) says how many wait and how
  many the server refused; the Outbox dialog lists each with where it
  stands (waiting since when, how often tried and why it didn't go, or
  why the server refused it) and offers **Send Now** / **Try Again**,
  **Edit** (it isn't sent while open), **Move to Drafts** and **Delete**.
  A message the server refuses stays in the Outbox, saying why, until it's
  changed and sent again.
- **Offline reading per folder.** A folder's menu in the sidebar has
  **Offline Reading…**, and an account's Settings lists its folders' own
  policies: how far back the folder's mail downloads for reading offline
  (the last 30 or 90 days, a year, all of it, or only when opened), with
  or without attachments, in place of the account's. **Free up space from
  older mail** (for an account, or a folder) removes from the device what
  was downloaded of mail that falls out of the range, keeping its text and
  starred mail; the rest downloads again when opened. The account's own
  range offers 3 months too. Policies follow folders renamed and go with
  folders deleted, and are this device's own (not shared by Settings
  Sync).
- **Large attachments from Proton Drive, Dropbox, S3-compatible storage
  and iCloud Drive** (Settings → Composing → Large attachments). Proton
  Drive uses a Proton account's own sign-in: files are encrypted on the
  device before they're uploaded, each into a folder of the message's own,
  with a public view-only link (its password after the `#`) that ends
  after the days chosen, up to 90. Dropbox is
  connected once in the browser; its files get public, view-only links
  (ending after the days chosen where the plan allows). Amazon S3 and the
  services speaking its API (Cloudflare R2, Backblaze B2, Wasabi,
  DigitalOcean Spaces, MinIO, Ceph…) take an endpoint, bucket and access
  key, the secret kept in the keychain and never sent: requests and links
  are signed (SigV4), links working for up to 7 days, or without end under
  a public address of the bucket's. Large files go up in parts, and an
  upload given up is aborted. On a Mac, iPhone or iPad, iCloud Drive:
  files go in Picacho's folder there (its own iCloud container, where the
  build is signed with it; on a Mac without it, the iCloud Drive folder)
  and iCloud makes the links. Attachments are now read from disk as
  they are uploaded, to every storage, rather than whole into memory.
- **Import from Outlook for Mac, Evolution, KMail and Google Takeout**
  (Settings → Backup & Sync → Import from Another App). Outlook for Mac's
  `.olm` archives: each account's and On My Computer's mail with its
  attachments and marks, contacts, calendars and tasks. Evolution and
  KMail (also their Flatpaks): accounts to set up, mail kept on this
  computer, IMAP accounts' offline copies (KMail's where Akonadi's
  database is SQLite), address books, calendars and task lists, and
  their filters as rules. Google Takeout's `.zip` or `.tgz` downloads
  (every part), their unpacked folder or Gmail's mbox: each Gmail label
  a mailbox, imported together in one reading of the file, unread and
  starred kept; contacts, calendars, Google Tasks and Gmail's exported
  filters. Archives are read where they are, never unpacked to the disk.
  Attachments with names that aren't ASCII keep them in messages made
  from PST and `.msg` files too.

- **Import from another app into Local Folders**: mail found in
  Thunderbird, Apple Mail, Outlook PST files or mail files chosen by hand
  can go into Local Folders on this computer instead of an account's
  server (Settings → Backup & Sync → Into → Local Folders), each mailbox
  into a folder of its names inside “Imported”, the other app's tree kept.
  Nothing is uploaded; importing again adds nothing twice. With no account
  added yet, Local Folders is chosen already. Importing files into a local
  folder no longer duplicates messages the folder has.

- **Calendars, contacts, tasks, filters and OpenPGP keys from other
  apps** (Settings → Backup & Sync → Import from Another App): Outlook PST
  files' calendar, task and contact folders, and Thunderbird's calendars
  kept on this computer, its message filters and its OpenPGP keys.
  Appointments keep their time zone, repeat rule with the occurrences
  taken out and changed, reminders, attendees and categories; tasks their
  due dates, priority, progress and repeat rule; contacts their addresses,
  phone numbers, birthdays and pictures, distribution lists becoming
  groups. Events and tasks go into the calendar and task list chosen, no
  invitations are sent, and importing again adds nothing twice.
  Thunderbird's filters become rules for the accounts they're for (those
  testing what rules can't are left out rather than made broader). Your
  Thunderbird keys come in unlocked with the passphrase Thunderbird made
  for them (its Primary Password asked for where one is set), and other
  people's keys as Thunderbird had them accepted. A PST file's mailboxes
  no longer include its calendar, contacts and tasks folders.
- **Importing calendar files sends no invitations**: the meetings in an
  imported `.ics` file are no longer sent to their attendees by Google,
  Exchange or a CalDAV or JMAP server that schedules. Every Windows time
  zone name Outlook and Exchange write is understood (CLDR's table), not
  only the most common ones.
- **More attachments found by search**: Rich Text (.rtf), Office 97–2003
  documents (.doc, .xls, .ppt) and archives (.zip, .tar, .tar.gz, .gz,
  .epub, .rar) are read into the local full-text index: an archive's file
  names, and the text of the documents inside it (a .rar's are named). Mail indexed before is read
  again in the background where it has such attachments.
- **Text in pictures and scans** (Settings → Local AI, off by default):
  pictures and scanned PDFs among attachments are read with Tesseract on
  this computer, so searching finds their words. Nothing is downloaded and
  nothing leaves the computer; Picacho decodes each picture itself and
  hands Tesseract only plain pixels. Needs Tesseract installed (the
  Flatpak includes it, with English and Spanish).
- **`bcc:`, `body:` and `filename:` in search**: `bcc:boss` finds mail you
  blind-copied someone on (your own copies in Sent and Drafts name them;
  Bcc now comes with the list headers of mail synced from now on),
  `body:invoice` finds words in a message's text but not its subject or
  people, and `filename:pdf` (or `attachment:`) finds mail with an
  attachment of that name or type. They work in the search field, in
  saved searches and on the server: IMAP's `BCC` and `BODY`, JMAP's `bcc`
  and `body`, Gmail's `bcc:` and `filename:`, Microsoft's and Exchange's
  `bcc:`, `body:` and `attachment:`; what a server can't be asked (a
  file's name over IMAP and JMAP, the text alone on Gmail) is asked more
  widely and narrowed down here. Excluding something a server can only be
  asked for more widely (`-filename:pdf`, `-has:package`) no longer
  leaves out mail that should be listed.
- **LibreTranslate servers of your own without keys**: naming a server in
  `PICACHO_LIBRETRANSLATE_URL` (Settings → Developer or the environment)
  is enough to translate with a self-hosted LibreTranslate that asks for
  no API key; the key is sent only where one is set. A server that turns
  out to want one says so, naming the setting. Allowing mail to go to
  LibreTranslate is now for the server named: naming another asks again.
- **Notes on messages for every account**: a note added to a message in
  the reader (a line or a few, never sent) is kept for Gmail, Microsoft
  365, Exchange, JMAP, Proton, zero-access Pinal Mail and every IMAP
  server, not only those with ANNOTATE, and shared with your other
  computers and phones through the account's own server (a private METADATA
  annotation on the inbox, else the read message "Picacho: notes on
  messages" in the Picacho folder). A note follows its message from folder
  to folder (by its Message-ID). POP3 accounts and Local Folders keep notes
  on the computer. Where an IMAP server keeps notes itself, the note is
  still its annotation (now of several lines, or in any script, too); one
  written while it can't be reached is written there later. Messages with a
  note show a mark in the list. Sharing can be turned off at the bottom of
  the Notes view.
- **Notes**: a Notes view beside Calendar, Tasks and Contacts, for notes
  of their own with a title, text and tags, found by their words, in
  notebooks kept on this computer or on a CalDAV server that keeps journal
  entries (VJOURNAL: Nextcloud, Radicale, Baïkal, SOGo and others), where
  other journal apps see them too. Changes are kept at once and written to
  the server after, so nothing is lost offline; a note changed on the
  server meanwhile isn't written over, the change made here kept beside it.
  Notebooks are made, renamed and deleted in the view; **Add to Notes** on
  a message, or on the text chosen in it, makes a note linking back to the
  email.
- **Encrypted Settings Sync**: Settings → Backup & Sync → Settings Sync
  takes a passphrase (the same on each computer, at least 10 characters).
  With it, what's synced is encrypted on the computer before it reaches the
  server (Argon2id, then AES-256-GCM), the copy in the clear is replaced by
  a marker, and four more groups can be synced: **Workspaces** (their
  accounts by address, calendars, notifications and schedules),
  **Cleanup Rules** (folder cleanup rules, emptying Trash and Spam on
  closing, archiving by date), **Local AI Learning** (how mail was sorted
  into inbox categories, and the suggested replies chosen or turned away)
  and **Junk Filter** (its settings, and the mail marked as junk or not,
  each computer learning from its own copy). A computer without the
  passphrase asks for it and shares nothing in the clear meanwhile; a
  changed passphrase is asked for on the others; what can't be decrypted
  is never taken or written over. Settings taken from another computer now
  show in the open window at once for rules, inbox control, label colors,
  workspaces, cleanup rules, the junk filter and Local AI.
- **Client certificates beyond IMAP and POP3**: JMAP and Exchange Server
  accounts can present a TLS client certificate too (Settings → Accounts →
  Client certificate), to their server's sessions, push and Autodiscover
  within their domain; calendars and contacts signing in as an account
  (CalDAV, CardDAV, or the account's JMAP or Exchange) present the
  account's. A CalDAV server, calendar feed, CardDAV server or LDAP
  directory with a sign-in of its own can have a certificate of its own
  (Settings → Calendar or Contacts → Client certificates, desktops), tried
  once before it's kept; a directory read without a user then signs in with
  it (SASL EXTERNAL) where it takes that. Servers others name (downloads
  redirected elsewhere, time zone services on another host, redirects to
  another server) never get it.
- **Text of mail with attachments offline on Gmail, Outlook and
  Exchange**: accounts that use the Gmail API, Microsoft Graph or
  Exchange Web Services now download the text of mail with attachments
  ahead of time, as IMAP, JMAP and Proton accounts do, without the
  attachments (unless "Download attachments too" is on), so it can be read
  offline. Saving one of its attachments downloads that file alone, and a
  message too large to download whole through the API shows its text and
  saves its attachments one at a time instead of failing to open.
- **Proton calendars made, renamed and deleted, and events with guests**:
  a Proton account's calendars (without Bridge) are now made (with a key
  of their own), renamed, recoloured and deleted from Settings → Calendar;
  one shared with you is left instead. Events with guests are saved to
  Proton Calendar as Proton's apps save them: guests who use Proton get
  the event in their calendar at once, everyone gets the invitation by
  mail from the calendar's address, and their answers show as Proton has
  them. Answering an invitation in a Proton calendar records your answer
  at Proton, and between Proton users tells the organizer's Proton
  Calendar it's recorded. Events keep every property when saved there,
  move between Proton calendars with their guests, and get Proton's own
  identifiers. A Proton calendar's public link can be subscribed to.
- **Google contact photos and Workspace directories**: a photo set on a
  Google contact is uploaded (made at most 1024 pixels a side, without
  where it was taken) and one taken off is removed. **Search the server**
  finds people in a Google Workspace account's directory, and so does
  sharing, once Google has given access.

- **Exchange tasks, task lists and repeating tasks**: an Exchange Server
  account's tasks (EWS) show in Tasks with its calendars, or on their own
  from Task services: its Tasks folder and the task folders in it are
  lists, and tasks are added, edited, moved between lists (moved at
  Exchange, keeping all they have), done, made to do again and deleted
  there. What Exchange has no field for (the exact priority, the time of
  day a task is due, subtasks, a task's link to its email) rides on the
  task in properties of Picacho's own, so every computer reads it back.
  Repeating tasks: Outlook's daily, weekly, monthly and yearly rules (and
  its "after it's done" ones) are read and kept; the editor's **Repeat**
  sets one on an Exchange task; done, a repeating task comes back due
  next, as Outlook does it. **New list**, **Rename list** and **Delete
  list** in Tasks make and change lists on Exchange, JMAP servers,
  Microsoft To Do and Google Tasks; each service's own list stays.

- **More of what you do offline waits for the connection**: besides
  marking, starring, labeling and moving mail, folders made, renamed,
  moved, subscribed to and deleted, mail deleted for good (and Trash or
  Spam emptied), server filters and the away reply, and events, tasks and
  contacts saved or deleted now show at once and reach the server with the
  next connection, in the order they were made (a folder is made before
  mail moves into it). A new folder the server names otherwise (inside the
  inbox, say) takes its name, and what was moved into it follows. Nothing
  waiting is dropped for its age any more: changes are sent so that a late
  one can't do harm (an event or contact edited elsewhere meanwhile isn't
  overwritten; a folder deleted offline is kept if mail arrived in it
  since; emptying Trash deletes just the messages it showed). What a server
  refuses is listed in the account's, Calendar's or Contacts' Settings,
  with **Dismiss**. Servers that refuse the connection, or can't be reached
  over the web (Gmail, Microsoft 365, CalDAV, CardDAV), now count as
  offline too.

- **Screen readers hear notices, sync progress and errors** without focus
  moving: the notice at the bottom of the window (and its Undo), errors at
  once (interrupting), why a message didn't send, a wrong app-lock passcode,
  a new problem with an account (once, not at every check), Refresh starting
  and finishing (or which accounts couldn't be reached), and downloads, the
  listing of a large mailbox and a mail merge's sending that take a while
  (every half minute at most, then when they finish or pause). On the desktop they are live
  regions in the window in front (VoiceOver, NVDA, Narrator, Orca); on
  phones, TalkBack's and VoiceOver's own announcements while Picacho is in
  front. Nothing is said while Picacho is locked.
- **Screen readers read an HTML email's structure**: its headings, its
  paragraphs with their links where they are in the text, its images by
  their alt text, its lists (with each item's position), and the tables
  that hold data, as rows and cells with their headers (tables used only
  for layout are read as their content). Each part is outlined where it is
  shown, and moving to one below the window scrolls to it. This replaces a
  plain text of paragraphs followed by a list of up to 200 links. The
  structure is built only while a screen reader listens, and an email past
  3,000 parts or 512 KB of text says where it was cut.
- **Screen readers read the formatted message editor**: its text, line by
  line as it is laid out, with paragraphs, pictures read by their
  descriptions, and the caret and selection, on VoiceOver, NVDA, Narrator
  and Orca. Screen readers and voice control can move the caret, select,
  type over the selection and replace the text, each undone as one step,
  and a line read out of view scrolls into view.

- **Picacho in Spanish**: the whole interface, its dates and the mail it
  writes (reply and forward headers, invitations, read receipts) are
  translated into Spanish, as are the notifications, widgets, share
  extensions, installers and store listings on every platform. Picacho
  shows Spanish where the system prefers it, and Settings → General →
  Language now offers English, Español or the system's choice, with a
  separate choice for outgoing mail. Replies quoting mail Picacho wrote in
  either language are recognized as quotes.

- **Right-to-left layouts and bidirectional text**: in Arabic, Hebrew,
  Persian or Urdu (or wherever Settings → General → Layout direction
  chooses Right to left) the whole interface is mirrored: the sidebar,
  list and reader run from the right, menus and panels open toward the
  left, swipes, the back gesture and dragged panes follow, and arrows,
  chevrons and the reply, forward and send icons point the other way.
  Text in either direction is laid out by the Unicode Bidirectional
  Algorithm everywhere, and wrapped paragraphs of Arabic or Hebrew now keep
  their reading order line by line. A Hebrew sender's name keeps its place
  in an English sentence (and an address its own in an Arabic one), mail
  written in a right-to-left language is shown right to left wherever it
  doesn't say otherwise, paragraphs you write in one are aligned to the
  right with arrow keys that move the way they point, and the mail you send
  carries `dir="auto"` so other mail apps show it the same way. On Windows,
  Arabic and Hebrew words are no longer drawn reversed.

- **Picacho as a .deb, an .rpm and an AppImage**: besides the Flatpak,
  each release (and the beta) has packages for Debian, Ubuntu and their
  relatives, for Fedora, openSUSE and theirs, and an AppImage that runs on
  any of them without installing, for x86_64 and aarch64 (systems from 2022
  on). The packages install the KDE Plasma widgets, mail in GNOME's and
  KDE's searches, and the polkit action that unlocks Picacho with your
  computer's sign-in; the AppImage carries what Proton's verification
  window needs, starts itself again from the AppImage file (its login item,
  background process and menu entry), and updates with AppImageUpdate.
  `scripts/package-linux.sh` builds all three.

- **Unread Mail widget for KDE Plasma**: in a panel or the system tray,
  Picacho's icon with your unread count on it; click for the count, the
  newest unread message and Compose, middle-click for the inbox. It counts
  All Inboxes (the workspace's) or one account, chosen in its settings or by
  clicking the account name, and hides in the system tray while nothing is
  unread. On the desktop it shows the same, as the Windows widget does.

- **Share to Picacho on macOS**: Picacho is in the Share menu of Finder,
  Safari, Photos, Notes and other apps. Text, a link, pictures, movies and
  files (up to twenty, 100 MB in all) start a new message with them
  attached, and a shared folder or package is attached as a zip file. The
  extension is sandboxed and only hands what you shared to Picacho, which
  opens the message and sends nothing until you do. It's built by
  `scripts/bundle.sh` with the widgets, when signing with a team's identity.

- **Unread count and workspaces in the macOS and Windows tray**: as on
  Linux, the tray icon's tooltip (the menu bar's on macOS, the notification
  area's on Windows) says how much unread inbox mail there is, and in which
  workspace, and its menu has a **Workspace** submenu to switch between
  **Everything** and each workspace, also while Picacho runs in the
  background.

- **Windows widgets in the installer, on x64 and ARM64**: Picacho's MSI now
  installs the Windows 11 Widgets Board provider (Inbox, Unread Mail,
  Calendar, Packages and Receipts) and registers it for you, and there's an
  MSI for Windows on Arm with a native ARM64 build of Picacho and its
  widgets. Releases sign the widgets with the app.

- **Per-account Windows widgets**: the Windows Inbox and Unread Mail widgets
  can show one account, like the Packages and Receipts widgets: tap the
  account name at the top to go through your accounts, or choose one in the
  widget's **Customize**, where the Inbox widget can also show unread
  messages only. They open, and compose from, that account. All Accounts is
  now the workspace's in every Windows widget, as elsewhere.

- **Desktop biometric app lock**: on Windows 10 and later, **Unlock with
  Windows Hello** unlocks Picacho with Windows Hello's face, fingerprint or
  PIN, in a prompt over Picacho's window. On Linux, **Unlock with
  Fingerprint** reads a finger enrolled with fprintd (also in the Flatpak),
  with the lock screen saying when to touch or swipe the reader; the
  reader is held only while asking and given back when Picacho leaves the
  front, and after five fingers not recognized in a row the passcode is
  needed. Without a fingerprint, **Unlock with Computer Sign-In** shows the
  desktop's authentication dialog through polkit, where Picacho's polkit
  action is installed (`packaging/linux/tech.pinal.picacho.policy`); it's
  off until turned on, and refused where the system would allow it
  without asking. Each kind is turned on by itself.

- **Show mail in phone search** (Android 12 and later, Settings → Privacy,
  off by default): messages go to Android's AppSearch, so the phone's search
  surfaces that show app content can find them by subject, people and
  text, and choosing one opens it in Picacho. As elsewhere, junk and trash
  stay out, and it can't be on while mail is hidden outside Picacho or the
  database is encrypted. Where AppSearch runs out of room, the newest mail
  is kept. On every system, turning system search on now adds the newest
  messages first.

- **Tablet ergonomics**: on a tablet, **Attachments** previews a file beside
  the list (a narrower preview on an iPad mini held upright), and **Local
  Folders** shows the folders, the messages and the open message side by
  side in landscape, keeping the folders beside the messages upright; on a
  phone Back now steps back through a preview and an open folder before
  leaving them. The **command palette** has a button of its own (⌘, atop
  the Mailboxes screen and the message list), with rows a fingertip tall
  that stay above the keyboard, and key hints only while a hardware
  keyboard is connected. A tablet with a hardware keyboard (as Android's
  configuration or iPadOS's GameController tells, or once a key only a
  hardware keyboard sends is pressed) offers Settings → **Keyboard
  Shortcuts**, sized for touch; an iPad's shortcuts use ⌘, as iPadOS's do,
  rather than Ctrl. Settings → Encryption no longer shows **Security keys**
  on phones and tablets, which have no smart card service or PKCS#11
  modules to reach them, nor does the reader offer to unlock one there.

- **Printing on Android, iPhone and iPad**: **Print** in a message's menu,
  the reader's **More** menu and the calendar now shows the system's own
  print dialog (Android's print framework; AirPrint on iOS), with its
  preview, printers, copies, page ranges and Save as PDF, starting on the
  message's paper and orientation. Print can also be added to the reader's
  bar on phones. Devices without printing no longer offer it.

- **Several windows on iPad, and Stage Manager**: messages and messages
  being written open in windows of their own beside the mail window (a
  message's **Open in New Window**; the composer's new-window button, or
  Settings → Composing → **New messages open: New window**), each a window
  iPadOS arranges, resizes and puts on an external display like any other.
  Adding a Picacho window (App Exposé's **+**, Picacho dragged from the Dock)
  brings the mail window there. Message windows, and messages being written
  (as last saved), come back where they were when Picacho starts again. Each window keeps clear of the keyboard and the
  window controls, and shows its subject in App Exposé, but only
  "Picacho" while the app lock is on. The app lock goes by whether any of
  Picacho's windows is in front, and a locked window brings the mail window
  forward to unlock. iPhones keep their one window.

- **Instant notifications on iPhone and iPad**: new mail is announced as it
  arrives, whether Picacho is open or not, for JMAP accounts and Microsoft
  365 and Outlook accounts read through Microsoft Graph, rather than when
  iOS next lets Picacho check (background app refresh: 15 minutes at the
  soonest, often hours). The server pushes to
  a Picacho push relay you host yourself (`relay/`, a server of its own;
  Pinal doesn't run one, so there is none until Settings → Developer →
  Config or the build names one), which passes it on through Apple's push
  service to a Notification Service Extension: it checks the account with
  the same filtering as every check (rules, junk filter, Screener, VIPs,
  quiet hours) and shows who wrote and about what, with the usual buttons,
  or nothing where nothing new arrived. JMAP's pushes are encrypted to keys
  that never leave the device, and of Microsoft's notifications nothing is
  passed on; the relay keeps nothing. Settings → General →
  **Instant notifications** (on by default where a relay is set; not with
  an encrypted local database). The mail store moves into the App Group container the app
  shares with its extensions, and credentials become readable after the
  phone's first unlock, in a keychain group the extension shares. See
  `docs/PUSH.md`.

- **Instant notifications through a self-hosted push relay on every
  platform, and for Gmail**. The push relay (`relay/`, which you run
  yourself: Pinal doesn't) now takes Gmail's notifications as well as JMAP's
  and Microsoft Graph's (Gmail's `users.watch` on a Cloud Pub/Sub topic of
  your Google Cloud project, whose push subscription posts to the relay),
  and reaches every device: through Apple's push service on iPhone and
  iPad, through the UnifiedPush distributor on Android and Linux (the
  relay's message encrypted to the device and signed with the relay's VAPID
  key), and through Firebase Cloud Messaging elsewhere, over one connection
  Picacho keeps itself to the relay's Firebase project, with no Google
  library: Windows, macOS, and Android and Linux without a distributor.
  Microsoft 365, Outlook and Gmail accounts get new mail pushed on all of
  them, their watchers asking every ten minutes rather than every half
  minute while pushes come; on Windows and macOS, JMAP accounts too.
  Settings → General → Instant notifications now shows on Windows and
  macOS once a relay and its Firebase project are set (Settings → Developer
  → Config → Push relay, or `PICACHO_PUSH_RELAY` and `PICACHO_RELAY_FCM_*`
  at build time). The relay can run without APNs, serving only the other
  transports; it posts to devices' push services only on the public
  internet, and keeps Gmail's registrations (an HMAC of each address, the
  endpoints sealed) in `RELAY_STATE_DIR`. Every part of the relay (each
  transport, Gmail, Proton) is off until its operator turns it on. See
  `relay/README.md` and `docs/PUSH.md`.

- **Proton Mail's pushes through a self-hosted push relay, on iPhone and
  iPad, and on Android and Linux with a UnifiedPush distributor**. Where
  the relay takes them (`RELAY_PROTON=1`), it holds the FCM connection
  Proton pushes to, logged in with a registration Picacho makes itself with
  Proton's Firebase project, and passes each push on still encrypted to the
  device key, which never leaves the device: Picacho registers its sessions
  with Proton from the device, and the relay never talks to Proton. On iOS
  the push wakes the Notification Service Extension, which checks the
  account; on Android and Linux it comes through the distributor and is
  shown as before, without Picacho keeping a connection of its own.
  Elsewhere Picacho keeps its own connection, as before.

- **Instant notifications on Linux through the desktop's push service**:
  JMAP accounts get new mail pushed through the desktop's UnifiedPush
  distributor over D-Bus (KDE Plasma's, configured in System Settings →
  Push Notifications, or another), as on Android. The distributor keeps one
  connection for every app, so while Picacho runs an account whose server
  verified its subscription holds no event source of its own, and with
  Keep running in the background on, a push starts Picacho in the
  background when it doesn't run (D-Bus activation; not after it was
  quit). Pushes are encrypted to keys that never leave the computer, only
  the distributor Picacho registered with is listened to, and changes that
  came without a push have the subscription made again. Settings → General
  → **Instant notifications** (on by default, where a distributor runs).
  The Flatpak may talk to distributors and exports the activation for its
  default profile. See `docs/PUSH.md`.

- **Picacho as the default mail app on iPhone and iPad**, as on the other
  systems: `mailto:` links start a message, and Picacho can be chosen in
  Settings → Apps → Default Apps → Email (iOS 18.2 and later; 17.4 and later
  in the EU). Settings → **Default email app** opens Picacho's page in the
  Settings app. `.eml` and Outlook `.msg` files from Files, Mail or another
  app's **Open in Picacho** open as a message covering the screen, with
  Reply, Reply All, Forward and Edit as New.

- **Show Whole Conversation** in a message's right-click menu: the
  account's All Mail, searched here and on the server for the message's
  conversation as its server keeps it, wherever its messages are filed
  (THREADID on IMAP servers with OBJECTID, X-GM-THRID on Gmail, JMAP
  threads, Gmail's API, Microsoft 365 and Exchange conversations).
  Opening a message now completes its conversation in the reader from
  those servers too, not only from JMAP servers.
- **Events locked while you edit them** on CalDAV servers that lock
  (WebDAV LOCK): no one else changes the event meanwhile, the editor says
  so (or that someone else is editing it), and the lock is released when
  you save, delete or close it, or quit Picacho (or at the next launch,
  if Picacho ended unexpectedly).
- **One event in several calendars** (RFC 5842 BIND) on CalDAV servers
  that bind: the event editor's **Also In** shows it in more of the
  server's calendars, the same event in each; it shows once in the views,
  and deleting it takes it out of all of them (separate copies of an
  event in other calendars stay).
- **Autocrypt's encryption recommendation** (Autocrypt 1.1 §2.3) in the
  composer, for OpenPGP mail once you have a key: worked out off the
  window's thread as the recipients settle, from each recipient's key and
  what their mail's Autocrypt headers said, your **Ask for encrypted
  replies** choice for the From address, and whether the message answers
  encrypted mail. Only a suggestion, never turning Encrypt on by itself:
  when everyone prefers encryption a bar offers **Encrypt** (or **Not
  Now**); while encrypting, a bar warns when some recipient may not read it
  (their mail has come without Autocrypt for over 35 days, or their key came
  only from someone else's message), which sending also asks about, or says
  that some recipient has no key yet. The Encrypt button's tip says the
  same.
- **Reset Autocrypt** (Settings → Encryption): forgets what someone's
  Autocrypt headers told Picacho (whether they prefer encrypted mail, and a
  key only Autocrypt gave), from a key's row (marked **From Autocrypt**) or
  for an address typed. Keys imported, found on the domain or a keyserver,
  or checked are never touched.
- **Searches kept on the server** (IMAP FILTERS, RFC 5466): the message
  list's filter menu offers the searches kept on an IMAP account's server,
  by Picacho, other mail apps or its administrators for everyone (**On
  the Server: name**), and so does the command palette; choosing one has
  the server run it on the open folder (All Mail and Starred: on the
  account's folders) and lists what it finds, shown in the search bar
  with **Show All Mail** to go back, and kept by tabs. Settings → account
  → **Saved searches on the server** lists them, reads them again and
  removes your own, beside **Copy to Server**.
- **Sorting on the server** (SORT, RFC 5256; SORT=DISPLAY, RFC 5957):
  sorted by **Sender** or **Recipient**, an IMAP folder whose server sorts
  by the names shown is listed in the server's order, which orders names
  as other mail apps on the account do; by **Subject** or **Size**, while
  the folder has mail not listed yet. The server's order places every
  message of the folder, rows not listed yet too, instead of leaving them
  last. Mail arriving since follows until the server is asked again.
- **Moving and subscribing to JMAP folders**: on JMAP accounts, a server
  folder's menu has **Move Folder To…**, which moves it to the top level
  or into another of the account's folders. Its subfolders, mail,
  favorites, virtual folders and cleanup rules go with it. The menu's
  **Subscribed** check changes the folder's subscription on the server.
  Settings → account → **Folder subscriptions** lists every folder with a
  switch, and **Only subscribed folders** now works for JMAP too.
  Unsubscribed folders show fainter in the sidebar.
- **Sharing JMAP calendars and address books**: Settings → Calendar's and
  Settings → Contacts' **Share** now works on JMAP servers too (RFC 9670):
  see who a calendar or address book is shared with, give someone Free/busy
  (calendars), Read or Read & write, change it or stop sharing, and find
  people in the server's directory by name or address. **Search the
  server** in Contacts looks in a JMAP server's directory of people as well.
- **Sharing Google, Microsoft 365 and Exchange calendars and address
  books**: Settings → Calendar's **Share** works for Google calendars you
  own (their access list: free/busy, read, read & write, also showing
  groups, your domain and public access), Microsoft 365 calendars (their
  permissions, your organization's too) and Exchange Server calendars
  (folder permissions); Settings → Contacts' **Share** works for Exchange
  Server's contacts and delegates Google Workspace contacts (read &
  write; Google asks for permission once). **Find** offers the address
  typed, your contacts and the people the service knows. Calendars that
  are someone else's no longer offer Share. Microsoft 365 address books
  can't be shared by apps, which Settings now says.
- **Folder sharing** (IMAP ACL, RFC 4314): **Sharing…** in a server
  folder's menu lists who may use the folder and how (Read, Read & write,
  Full control, or right by right as the server offers them), changes their
  access, stops sharing, and shares with someone new by their user name on
  the server. Without the right to manage sharing, it shows your own access.
  Taking away your own right to manage sharing asks first.
- **Zero-access Pinal Mail**: a Pinal Mail account whose mail is sealed to
  its own keys (Private or Open mode in Pinal's Privacy tab) works in
  Picacho. Signing in asks Pinal for a key grant (Picacho shows the
  confirmation code Pinal's consent screen shows); the keys are checked
  against the account's identity key and kept in the system keychain with
  its tokens, never in the database. Mail is read sealed over Pinal Mail's
  API and opened on this device (newest first, then only what changed);
  marking, labels, moves, folders, deleting, Trash, snoozing and Undo work
  as for other accounts; drafts, Sent copies and imports are sealed before
  they're uploaded; sending hands the message to Pinal Mail to deliver;
  searching the server opens and matches each message's index here. After
  a key rotation, signing in again gets the new key and what was sealed to
  the old one is resealed in the background, then the old key is retired.
  Calendars, their tasks, and contacts (Settings → Calendar or Contacts →
  use the account) are sealed and opened here too. Mail with attachments
  downloads only its text ahead of time (the encrypted chunks it's in),
  the rest when it's opened. Settings → Accounts shows Mail's mode as Pinal
  last said it; in Open mode it can read the mailbox over IMAP with an app
  password instead.
- **Remote content per sender**: while remote content is blocked, it can
  load for chosen senders' mail, by address or for everyone at a domain:
  from the arrow beside a message's Remote images switch, or Settings →
  Reading → Load remote content from, which lists, adds and removes them. A
  message's own switch still decides for that message.
- **Text Encoding…** (an email's right-click menu, the toolbar's ⋯ menu):
  read a message whose character set was labelled wrongly in another
  encoding, kept for that message.
- **Client certificates**: an IMAP or POP3 account can present a TLS client
  certificate (a `.p12` or `.pfx` file, kept in the system keychain) to its
  incoming, outgoing and filter servers, and signs in with it (SASL
  EXTERNAL) where they offer that; Settings → Accounts → Client certificate
  (desktops).
- Link warnings: a link whose text shows one site's address but goes to
  another (`https://www.mybank.com` leading elsewhere) is held back with a
  warning that names both, on desktops (and in message windows) as on phones.
- **Developer Settings** (Settings → Developer → Config): the sign-in
  registrations, Pinal servers, Proton app registrations, Firebase project
  and translation keys that builds compile in from `.env` can be set or
  changed in the app. The build's value is each one's default. What's saved
  is kept in the system keychain and left out of backups; values changed
  outside Picacho aren't used until reviewed, with a warning. Developer
  Settings also has a diagnostics summary to copy into bug reports, the
  logs' last lines (in a Logs subtab), where Picacho keeps its files, a phone layout preview
  for desktops, and where Local AI models come from. `.env.example` now
  lists and explains every key.
- **Summaries** (Settings → Local AI → Summaries, off by default), first
  part: Picacho now chooses who summarizes mail, entirely on the device and
  in the language you read: Apple's Foundation Models (macOS and iOS 26),
  Gemini Nano (Android's Play build, on phones with AICore), or else Qwen3
  0.6B on phones and Qwen3 1.7B on computers (Alibaba, Apache 2.0),
  downloaded straight to disk and checked before it's kept. Summaries of
  encrypted mail are kept in memory only. What a summary reads is each
  message's own text, labelled with its sender and date: quoted replies,
  signatures and hidden text left out, forwarded messages kept, mail under
  about 150 words skipped, and long threads summarized in parts that are
  then combined. Summaries are now written and kept: Apple's Foundation
  Models and Gemini Nano are asked through the system, and Qwen3 runs in
  Picacho itself (the `qwen3` build feature, on by default) with a leaner
  network than the one measured before (the embedding kept quantized, one
  key-value cache sized to the request, faster attention on long mail).
  The mail is fenced off as data, its special tokens read as text, and the
  task repeated after it; what comes back is plain text without links,
  addresses or markup, and never acts. If one service declines, the next
  is tried. Summaries are kept per message (by Message-ID), per thread
  (until a new message), per model and per language, and redone when the
  mail's text changes; those of encrypted mail stay in memory only.
  Turning Summaries off forgets them all. On macOS and iOS 26, Apple's
  model is asked through a small library of Picacho's (built into the Mac
  app when Xcode 26 is there, and linked into the iOS app) that checks
  Apple Intelligence is available and writes your language, gives each
  thread a session of its own with no tools, and refuses oversized
  requests. On Android's Play build, Gemini Nano is asked through ML
  Kit's GenAI summarization (the F-Droid build has none, and nothing of
  Google's): it writes one to three bullets in its own style about mail in
  English, Japanese or Korean, so the daily digest, mail in a language other
  than the one you read, and any summary it writes in the wrong language go
  to Qwen3 instead. It runs one summary at a time, and every wait on it is
  bounded. In the reader, a banner beside the translation banner (and a
  message's menu) offers **Summarize** for a long message and **Catch Me
  Up** for a conversation; a summary kept from before shows at once. A
  summary is written in the background, can be stopped, and shows labelled
  as a summary with who wrote it, as plain text. Settings → Local AI →
  Summaries turns them on or off, says who summarizes, downloads or deletes
  Qwen3 and puts it first. New mail is now summarized as it arrives: new
  conversations and conversations with a new message are summarized in the
  background (after the window's inbox checks, in the background on a
  computer or in Android's mail service, and in iOS's few seconds of
  background refresh), so their summaries show as soon as you open them
  (a reply shows its conversation's). Only with a model already on the
  device, a few at a time, newest first, and a summary you ask for always
  comes first; work cut short goes on later from where it stopped, even
  part way through a long conversation (a summary you stop does too). Mail
  in Spam or Trash, and mail encrypted end to end that you haven't opened,
  isn't summarized; encrypted mail's summaries stay in memory. **Summarize
  new mail as it arrives** in Settings → Local AI → Summaries turns it
  off. The **daily digest** puts the day's mail together from what Picacho
  already has, without reading any mail again: a one-line overview, what
  needs you, a line per conversation in Primary (VIPs first) written from
  its kept summary, template lines for purchases, deliveries, bills and
  travel from the parcel and receipt finders, and counts of newsletters,
  promotions and the rest; mail waiting in the Screener is left out. Only
  the overview, what needs you and Primary's lines are written by a model,
  each conversation's line and the overview from one conversation alone (what needs you only from people you know, said as theirs), by a model that
  takes Picacho's instructions (Gemini Nano doesn't, so Qwen3 writes them
  there, or a template does). Every line opens its conversation. Each
  inbox's **Summary** has a **Daily digest** widget beside Packages and
  Receipts (All Accounts' for every inbox), showing the latest digest, with
  **Set Up** until it's set up and when the next is written, and a page
  showing one digest at a time (earlier and later a click away) as cards:
  the overview with its counts, Needs you, Primary, purchases, bills,
  travel and the other mail's counts. **Customize** sets each time's
  period and days of the week, which sections it includes, how many of
  Primary's conversations it shows (Brief, Standard, Full), and whether
  it sends a notification.
  Digests are written at the times each inbox sets (say 7:00 for
  yesterday's mail and 18:00 for today's), by the window, the background
  or iOS's background refresh (within its few seconds: what doesn't fit
  stays a template, and is written once you open the digest), and arrive
  as a notification that opens it in its Summary. The Daily digest page
  keeps the inbox's last week, with **Write One Now** and **Write It
  Again**. A digest with anything from
  encrypted mail is kept in memory only, and its notification says only how
  much it holds.
- **Summary, redesigned**: each inbox's Summary (and All Accounts') opens
  with a greeting and the day, then a few plain sentences about the inbox
  (what's unread, what the digest found needs you, the replies you're
  waiting on and any overdue, what's next on the calendar, packages on
  their way, snoozed mail coming back, what was spent this month), each
  fact a link to where it's found, and nothing said where there's nothing
  to say. Its widgets sit in two columns on a
  wide window: the Daily digest; **Coming Up**, the calendar's next events
  and snoozed mail coming back; **Waiting for Replies**, sent mail waited
  on, overdue first; **Inbox Activity**, two weeks of new mail as a bar
  chart with the week's trend and who wrote most; Packages, now named by
  what they are or who sent them; and Receipts, with sender avatars. All of
  it comes from what's already on the device. The Receipts page's month
  headings no longer overlap their first receipt.
- **Translation** (Settings → Translation, off by default): the reader
  offers to translate mail written in a language you don't read, replacing
  its subject and text in place until **Show Original**, with **Always** and
  **Never translate** per language. On the device with Apple's Translation
  framework (macOS and iOS 26 and later), Google's ML Kit (a new `play`
  Android build, beside the free-software-only `fdroid` one) or Picacho's
  own models, Envoy Translate (from OPUS-MT and HPLT; 37 languages, each pair through English), downloaded per language from Settings → Translation or the banner; or with
  DeepL or LibreTranslate when their API keys are set in the environment,
  after you allow sending mail to them, and never for encrypted mail.
- **Favorite folders**: **Add to Favorites** in any folder's menu (an
  account's, All Accounts' or an alias's) pins it in a **Favorites** section
  atop the sidebar (and the phone's Mailboxes, and the collapsed sidebar's
  buttons), with its unread count and whose it is; synced or restored to
  another computer, they find its accounts by address. Favorites open, take dropped messages, open in a new tab with
  ⌘/Ctrl-click, move up and down from their menu and from Settings → Rules &
  Layout → Favorite folders, follow folders renamed on the server and go
  with folders deleted.
- **Virtual folders**: saved searches that look only in chosen folders, of
  one account or several ("Unread in these 3 folders"). **New Virtual
  Folder…** in the sidebar's Add menu, in a folder's menu (with that folder
  chosen) or in Settings → Rules & Layout → Saved searches opens an editor:
  a name, a search (or none, for everything in the folders) and the folders,
  each account's as chips. They read and refresh only their folders, not
  every account's mail. They're listed under **Saved Searches** with their
  unread count when they find unread mail, open as results titled by their
  name, keep their folders when searched in further (and in **Save Search**),
  come back in tabs after a restart, and follow renamed folders. Any saved
  search can now be edited and reordered from its menu.
- **Local Folders**: a tree of mail folders on this computer that belongs to
  no account, as a view of its own in the sidebar (Mailboxes on phones, or
  the command palette). Archive a mailbox there from its menu (**Archive to
  Local Folders…**: all of it or only mail older than a month to 2 years,
  optionally removing each message from the server once it's saved, 50 at a
  time, never twice), or copy and move messages there from a message's or
  a selection's menu. Folders nest, are renamed, moved, imported into from
  mbox/`.eml`/Maildir files, exported as mbox, shown in the file manager and
  deleted; messages are previewed, opened in a window, marked, moved or
  copied between folders, saved as `.eml`, moved or copied back into any
  account's mailbox, and deleted. Each folder is a plain Maildir directory
  (one file per message as delivered, marks in file names) in Picacho's
  data folder or a location chosen, readable by mutt, notmuch, Thunderbird
  or a backup tool; large folders list from an index kept in the database.
  Archiving lists the whole mailbox on the server first, so mail never
  downloaded here is archived too. Deleting goes through Local Folders'
  Trash. The preview draws formatted mail (remote content blocked until
  allowed) and saves attachments, on phones too. With the database
  encrypted, Local Folders' files are encrypted as well (and converted when
  that's turned on or off); Pinal Mail kept there always is.
- **Quick Filter bar** above the message list (the header's button, View →
  Quick Filter Bar, or ⌘⇧K/Ctrl+Shift+K): one-click toggles for Unread,
  Starred, Contacts (senders in the address book), Attachments and Tags
  (any tag, or those picked from the listed mail's), combined, and a text
  filter matched in the sender, recipients, subject and text, each scope
  turned on or off (the text of downloaded mail through the full-text
  index). A pin keeps the filters from one mailbox to the next; the bar's
  being shown, pinned and its scopes are kept, and each tab keeps its
  filters. Phones gain Contacts and Tags chips, and their filter chips now
  combine too.
- **Label colors**: give labels and keywords (IMAP keywords, Gmail's labels,
  Outlook's and Exchange's categories, JMAP keywords) one of twelve colors
  or any color typed as hex, in Settings → Rules & Layout → **Labels**, from
  **Label Colors…** in the label menu, or by right-clicking a label under
  the reader's subject. Rows of messages with a colored label are tinted
  and striped with its color (the first in Settings' order when there are
  several, reordered with the arrows), and rows show their labels as chips
  after the subject, colored ones first; the table view gains a **Labels**
  column, the label menu shows each label's color, and the reader's chips
  take their colors. Both can be turned off. Labels are matched by name in
  every account, case aside; Thunderbird's tags (`$label1`–`$label5`) come
  colored as Thunderbird colors them and are shown as Important, Work,
  Personal, To Do and Later. Colors are shared by Settings Sync.
- **Table view of the message list** (desktop): the filter menu's **Table
  with Columns**, or Settings → Rules & Layout → Rows → **Table**, lists a
  row per message across columns — Select, Star, Unread, Attachments,
  Priority, From, To, Subject, Date, Size, Account and Folder. Click a
  column's header to sort by it (again for the other way), drag the header
  onto another to move it, and drag its edge to resize it; right-click the
  headers (or **Columns…** in the filter menu) to show or hide columns,
  move one, or reset them. The subject takes the room the others leave, and
  a table wider than the list scrolls sideways. The columns' order and
  widths are kept, and shared by Settings Sync; phones keep the cards.
- **Sort the message list** by sender, recipient, subject, size, unread,
  starred, attachments or priority, as well as by date, either way round
  (the filter menu's **Sort By…**, or the **Sort** chip on phones). Ties stay
  newest first. Incoming mail's priority is now read from its X-Priority,
  Importance, Priority, X-MSMail-Priority and MT-Priority headers (and
  Exchange's and Microsoft Graph's importance) as it is listed.
- **Watch Conversation**, the inverse of Mute Conversation, in a message's
  menu (desktop and phone): rows of a watched conversation are highlighted
  (an accent stripe and a ringing bell), and its new mail is always
  announced, as a VIP's is — whatever the notification mode, silent
  categories, the Screener or a rule that silences, marks read or files it
  away (the rule's changes still apply). Quiet hours hold it back unless
  VIPs break through; a pause by hand, a workspace keeping the account
  quiet, blocked senders and junk still win. Replies are recognized as
  muted ones are (the server's thread, or what they refer to), by the
  window, the background monitor, and for Proton's pushes once the pushed
  message is fetched. Watching a conversation unmutes it and muting stops
  watching it.
- **Delete and Detach Attachments** of mail already received, to free room
  on the server and here: **Detach…** and **Delete Attachment…** in an
  attachment's ⋯ menu, **Detach Attachments…** and **Delete
  Attachments…** in a message's menu, and **Delete from Messages…** for
  the attachments checked in the Attachments view. Picacho asks first;
  detaching saves each attachment (a file, or a folder for several) and
  removes nothing unless all were saved. A short note stays in each
  attachment's place (Thunderbird's `text/x-moz-deleted`, so Thunderbird
  shows it too); the message keeps its headers, text, marks, labels and
  date. The rewritten copy is added before the original goes, so a failure
  leaves both: REPLACE (RFC 8508) or APPEND and UID EXPUNGE on IMAP, in
  place for POP3, and elsewhere the original goes to Trash once the copy is
  checked. Mail a service wouldn't keep whole without them is refused, which
  on Outlook is most mail from others. Encrypted mail, drafts and messages
  over 200 MB are
  refused; a signed message's signature goes with the attachments.
  Thunderbird's notes for removed attachments are no longer listed as
  attachments.
- **Copy to Folder…**, beside Move to Folder… in a message's and a
  selection's menu and the selection summary, and **Copy to…** in the
  command palette: puts a copy of the messages in one of the account's own
  server folders and leaves them where they are (UID COPY on IMAP, a label
  on Gmail, an upload elsewhere). Only folders the account is known to
  have are accepted, never the one the mail is already in.
- **Reply to List**, from the Message menu, a message's menu, the reader's
  toolbar and the buttons under the message, the message window, the Reply
  menu on phones or ⌘⌥P / Ctrl+Alt+P: answers a mailing list's mail at its
  List-Post address (RFC 2369 §3.4), only the list, in the thread. It shows
  only for mail from a list that takes posts by email. A message's details
  now show its mailing list (List-Id) with its Help, Subscribe, Post, Owner
  and Archive addresses: email ones write a message in Picacho, web ones
  open as the email's links do, and each can be copied. A message keeps at
  most 16 list addresses, each up to 2 KB.
- **Redirect** (also called Bounce or Resend), from a message's menu, the
  Message menu, a toolbar button (Settings → Appearance → Toolbars) or
  ⌘⌥E / Ctrl+Alt+E: sends a message on as it is, from its original sender,
  with its headers, text and attachments unchanged (its DKIM signature still
  holds), and Resent-From, Resent-To, Resent-Date and Resent-Message-ID
  fields saying you redirected it (RFC 5322 §3.6.6). Addresses are
  suggested from your contacts, and it waits out the composer's Undo delay
  before it goes. It goes through SMTP, or JMAP with an envelope of its own;
  its delivery's Return-Path and any Bcc are left out, and no copy goes to
  Sent. Gmail's and Microsoft's APIs, Exchange and Proton take recipients
  from a message's headers, so there it is sent as an attachment instead,
  and the dialog says so.
- **Edit as New Message**, from a message's menu, the Message menu, the
  message window, a toolbar button (Settings → Appearance → Toolbars) or
  ⌘⇧E / Ctrl+Shift+E: opens a received or sent message as a new draft with
  its recipients, subject, text (formatted as it was, inline pictures
  included) and attachments, to change and send again. Your own mail is
  sent again from the address it came from; someone else's, from the
  address of yours it was sent to, without their Reply-To or Bcc.
- More send-time checks (Settings → Composing → Sending): **Warn about
  recipients outside your organization** (the domains listed, or the one you
  send from unless it's a public service like Gmail), naming who is outside
  it; and **Confirm replies to many people**, which asks before a reply
  (such as an accidental Reply All) goes to 10 or more people (5, 20, 50 or
  Off). Answers to encrypted mail sent in the clear are checked too.
- **Spelling language** for each message, from the composer's footer:
  **Automatic** (the app's and the system's languages) or any language with
  a dictionary installed (Hunspell on Linux, the system's on macOS and
  Windows). The draft keeps it, through the server's Drafts folder too.
- Spelling in plain text messages: misspelled words are underlined once
  typing pauses (not in quoted lines), with spellings, Learn and Ignore on
  a right click, as in formatted ones.
- **Automatic Cc** and **Automatic Bcc** for each sending address (the
  mailbox's own and its other addresses, Settings → account → Sending):
  put in the composer's Cc and Bcc as a message is started, and swapped for
  the new sender's when From changes.
- Per-message sending options in the composer's **More** menu: **Ask for a
  read receipt** and **Ask for delivery reports** for this message, starting
  from the mailbox's settings; **Custom headers** (`X-Name: value`, one a
  line, checked as they're typed); and **Edit HTML**, which sends a
  formatted message's HTML as written (pictures of the draft inline, no
  scripts or event handlers). Drafts keep all three through the server's
  Drafts folder.
- Reply and signature placement (Settings → Composing): **Write replies**
  above the quoted message or below it (bottom-posting), with the cursor,
  suggested replies and templates placed where the reply is written;
  **Signature in replies and forwards** above the quote or at the end; and
  **Signature separator** to turn the `-- ` line before the signature off.
- Archives by year or month (Settings → Rules & Layout → **Archiving**):
  archived mail is filed into folders for its year or month, inside the
  server's Archive folder on IMAP (as Thunderbird does:
  `Archives/2026/2026-11`) and JMAP, and in a folder of the account's own
  called `Archives` on Gmail, Proton, Outlook and Exchange. Folders are made
  as needed; Undo brings mail back from them.
- Folder cleanup rules (Settings → Rules & Layout → **Folder Cleanup**, or
  **Cleanup Rule…** in a folder's menu): remove a folder's mail older than
  so many days, or all but its newest so many messages, to Trash or for
  good, sparing starred (and optionally unread) mail. They run every few
  hours, in the window or the background, asking the server for all of the
  folder's mail; **Clean Up Now** runs them at once.
- Trash and Spam can be emptied as Picacho closes, per account (Settings →
  Rules & Layout → **When Picacho Closes**), within 15 seconds.

- Server filters can be written as a Sieve script by hand (Settings →
  account → Filters & vacation → **Write filters as: Script**), for
  ManageSieve and JMAP servers: for variables, notifications, spam scores
  and the server's other extensions. It starts from the Sieve the rules
  make, or from another app's active script; Picacho checks its grammar
  and the extensions it requires, naming the line, **Check Script** has
  the server check it without saving, and Save shows the server's
  warnings. Switching back to rules says first what would be lost.
- Rules on this computer do more (Settings → Rules & Layout): **Forward**,
  **Redirect** (sent on unchanged, with Resent- fields), **Reply with
  template** (an automatic reply, once a week per sender, never to lists,
  automatic mail or no-reply addresses), **Copy to folder**, **Delete
  permanently**, **Play sound** and, on desktops, **Run command** (without
  a shell, the message on its input and its details in the environment;
  a command runs only on computers where it was allowed). Rules can also
  apply **After sending**, to each message as it is sent and to its copy
  in Sent. Each forward, reply, copy and command is done once per message,
  mail rules send is marked as automatic so rules can't loop, and rules
  send at most 100 messages an hour from an account.
- A junk filter on this computer, beside the server's (Settings → Rules &
  Layout → Junk Mail). It learns from the mail you move into and out of
  Spam (undoing a move forgets it) and, once taught at least ten messages
  each way, moves new inbox mail it's sure is junk to Spam before any rule
  runs and without announcing it, in the window and in the background.
  Sensitivity is Cautious, Balanced or Aggressive; people in the address
  book or written to are spared; junk can be marked read; accounts can be
  left out. **Learn from Mail Here** teaches it from each account's Spam
  and read inbox mail, **Check Inboxes Now** moves the junk already there,
  and **Forget What It Learned** starts over. What it learns stays on this
  computer as salted fingerprints of words, never the words, and is
  bounded in size. **Servers' Spam Headers** believe an account's
  server's spam filter (SpamAssassin's `X-Spam-Status`, Rspamd's
  `X-Spamd-Result`, Microsoft 365's spam confidence level, bare
  `X-Spam-Flag`s), per filter and optionally from a score of your own; a
  server saying mail isn't spam never keeps it out of Spam, and only the
  topmost header, the receiving server's, counts. The reader says when a
  server's spam filter called a message spam, with its score.

- Certificates trusted in Picacho, without changing the system's trust
  store (Settings → Network → Certificates). **Certificate authorities**
  such as a company's root (PEM, DER or PKCS#7 files) are trusted for
  connections, for S/MIME signatures, or both. **Server exceptions**
  accept one server's exact certificate (self-signed, expired, for another
  name) by its SHA-256 fingerprint, and refuse any other certificate from
  it. **Examine** shows the certificate a server presents (STARTTLS
  included), what's wrong with it and whether Picacho accepts it, with
  one-click trust from there; connections lately refused for their
  certificate are listed to examine, and their error points there.

- LDAP and LDAPS directories as an address book: Active Directory,
  OpenLDAP, 389 Directory Server, FreeIPA and the like. Settings → Contacts
  takes an `ldaps://` address (or `ldap://`, which requires StartTLS),
  optionally with a base DN, scope and filter (RFC 4516), or one without a
  host (`ldap:///dc=example,dc=com`) whose servers are found in DNS. It
  signs in as a DN or `user@domain`, with Kerberos (this computer's ticket,
  bound to the TLS connection), or reads without signing in. People with an
  address are kept for suggestions as you type (search only, 1000, 5000 or
  10,000 of them), the directory is asked as you type a recipient (**Look
  up as you type**), and **Search the server** finds anyone else. A
  directory is read-only: editing one of its people keeps a copy on this
  device.

- Profiles: separate sets of accounts, settings and mail on one computer.
  `picacho --profile Work` opens one by name, `--profile-manager` (or
  `-P`) shows the **Profile Manager** to choose, make, rename and remove
  profiles before Picacho opens (and **Ask which profile to open when
  Picacho starts** shows it every time), and Settings → **Backup & Sync**
  does the same from inside Picacho, opening another profile as a Picacho
  of its own.
- Backups: Settings → Backup & Sync → **Back Up…** writes settings, rules,
  signatures, contacts and calendars kept here, accounts, keyboard
  shortcuts and themes to one `.picacho-backup` file, encrypted with a
  passphrase, optionally with passwords and keys; **Restore…** brings them
  into this or another profile or computer.
- Moving from another mail app: Settings → Backup & Sync → **Import from
  Another App** finds Thunderbird, Apple Mail and Outlook (PST files, and
  Outlook's accounts on Windows), sets up their accounts through the usual
  setup with the servers filled in, imports the mail they keep on this
  computer into an account's folders, and adds their address books to
  Contacts. Mail imports also take Maildir folders and Apple Mail `.emlx`
  messages and mailboxes.
- Settings Sync: Picacho's appearance, reading and privacy settings, rules
  and inbox control can be kept the same on each computer through one of
  your accounts' servers, as snoozes and follow-up reminders already were.
- Maildir storage: Settings → Backup & Sync → Storage keeps downloaded
  mail as Maildir files (readable by mutt, notmuch and backup tools) rather
  than inside the database, moving what's downloaded already either way.
- Search understands `OR` (or `|`), `NOT` and parentheses —
  `(from:ana OR from:bo) -is:read`, `from:(ana OR bo)` — absolute dates
  (`after:2026-03-01`, `before:2026-04-01`, `on:2026-03-05`), sizes
  (`larger:5M`, `smaller:200K`, `size:`) and where mail is (`folder:`,
  `in:sent`, `account:work@example.com`), in the list and in server
  searches, which are written in each server's own syntax (IMAP SEARCH,
  JMAP filters, Gmail's, KQL for Microsoft and Exchange) and narrowed down
  here where a server can't be asked. Words in an `OR` or a group are
  found in messages' text too, and a search naming another folder
  (`in:sent` in the Inbox) offers to search there.

- Calendar files: Settings → Calendar → **Calendar files** imports `.ics`
  files into a calendar (events already there are replaced, repeating
  events keep their changed repeats) and exports a calendar, or every one,
  to a single `.ics` file.
- The calendar can be printed: the printer button in its toolbar prints the
  month, weeks, year, day, week or agenda shown.
- Print preview: **Print…** (⌘P) now shows the message laid out on pages
  as it prints, beside the layout's choices: paper (Automatic, A4, A5,
  Letter, Legal), portrait or landscape, margins, scale (50–200%), the
  headers (full, compact or none, and which of From, To, Cc, Date and
  Attachments show), page numbers and a title with the date at the foot of
  each page. The choices are kept for next time. From the preview the
  message is printed through the system's print dialog or saved as a PDF,
  an HTML page or plain text.
- Several messages print together: select them and press ⌘P, the
  selection bar's printer button, or Print… in one of their menus (up to 50
  at once, one after another or each on a page of its own).
- **Save as HTML…** and **Save as Text…** in a message's menu. The HTML
  page is self-contained (inline pictures embedded), with scripts, frames,
  forms and remote content (where the reader blocks it) taken out, and a
  Content Security Policy against the rest.
- The calendar has **4 Weeks** and **Year** views beside Agenda, Day, Week
  and Month.
- With a mouse, events are dragged to another time on the Day and Week
  grids, their bottom edge dragged to change when they end, and dropped on
  another day in the 4 Weeks and Month grids; guests of events you organize
  are sent the new time.
- Contacts import CSV (Google Contacts, Outlook, Thunderbird) and LDIF files
  beside vCard, and export to CSV and LDIF.
- **Find Duplicates** in Settings → Contacts lists people kept more than
  once across your address books and merges each into one card.
- Settings has an **Appearance** page: light or dark, the theme, the accent
  color, and motion and contrast in emails, moved from General.
- Custom themes: Settings → Appearance shows Picacho's own look and the
  themes in the `themes` folder of Picacho's settings folder as a gallery,
  each drawn in its own colors and corners, and **New Theme**,
  **Edit** and **Duplicate** open an editor with a color picker for each of
  the interface's colors (light and dark separately), its corner sizes and
  its fonts (chosen from searchable lists of the installed fonts, or
  typed), showing every change across the app as it is made. Themes are
  JSON files that give only what they change; colors that go together are
  worked out from the ones given. Editing a theme file applies it as soon as
  it is saved, and Settings says when a file can't be read, a font isn't
  installed or two colors read poorly together.
- Toolbars can be laid out: Settings → Appearance → **Toolbars** chooses
  the buttons above an open message and their order (Star, Move to Spam,
  Move to folder, Show original, a **More** menu, flexible spaces and
  separators are new among them), and whether buttons show their names;
  on a phone, the bar below the message. What is left off stays in the
  message's menu.
- Notification sounds: Settings → Inbox Control → Notifications →
  **Sound** chooses the system's sound, none, one of Picacho's five, or a
  sound file of your own, and each account can have its own (also on the
  account's page), so you can tell whose mail arrived by ear. Computers
  only; phones keep using the system's settings for the app.
- Proxies: Settings → **Network** chooses the proxy Picacho's connections
  go through: the system's (as before), **No proxy**, one given by hand
  (HTTP with CONNECT, or SOCKS5, with an optional user name and a password
  kept in the keychain, names looked up through the proxy, and servers to
  reach directly), **Tor** (its SOCKS port; every connection on a circuit
  of its own per server, nothing going around it, and Picacho's own DNS
  checks left out), or **Automatic (PAC)** from a proxy auto-configuration
  file. Mail servers (IMAP, POP3, SMTP, ManageSieve), JMAP's WebSocket
  pushes, message tracking and settings discovery now go through the proxy
  too (**Use for mail servers**, on by default); with the system's
  settings, mail uses `ALL_PROXY`. **Test** connects to your first
  account's server through the settings before they're saved. PAC files
  run in a process of their own, stopped if they run too long or use too
  much memory. With Tor, Kerberos sign-in and Proton Mail accounts don't
  connect, as their connections would go around it.

- **Unread count on the app icon**: how much unread inbox mail there is
  (the workspace's, as the tray and widgets count it) shows on Picacho's
  Dock icon on macOS, as an overlay on its taskbar button on Windows, on
  its Home Screen icon on iPhone and iPad (also set by instant
  notifications while Picacho isn't running), and on its icon in docks and
  task managers that show counts on Linux (KDE Plasma, Dash to Dock,
  Ubuntu's dock and others). iOS asked for permission to badge the icon
  but never set it. Settings → General → **Unread count on app icon** (on
  by default).

- **Contrast in emails' Automatic follows KDE Plasma, Android and iOS**:
  a high-contrast Plasma color scheme, Android's contrast level above
  standard (Android 14 and later) or High contrast text, and iOS's Increase
  Contrast ask emails for their `prefers-contrast` styles, as macOS's,
  Windows' and GNOME's settings already did. On Linux the desktop portal's
  contrast setting is read first, so GNOME's high contrast is followed in
  the Flatpak too, and changes are noticed whenever Picacho's window comes
  to the front.

### Changed

- **Clearer refusals from JMAP and web APIs.** Errors a server explains
  with problem details are read as RFC 9457 has it (it replaced RFC 7807):
  in JSON or XML, ignoring malformed fields, and no longer showing
  `about:blank` as the reason.
- **DMARC reports and checks follow DMARCbis.** DMARC report cards read
  the new report format (RFC 9990) as well as the old one, and show a
  domain's test mode and its policy for subdomains that don't exist. DMARC
  failure reports show which checks weren't aligned, the failed signature,
  the SPF record and what the receiver did (RFC 9991). Domain health finds
  the policy by DMARCbis's DNS tree walk, doesn't count test mode (`t=y`)
  as enforcing, and points out a `pct=` that DMARC no longer has (RFC
  9989).
- **New JMAP contacts are JSContact 2.0.** Contacts added on a JMAP
  server are written as JSContact 2.0 (RFC 9982); a server that only
  takes 1.0 gets them as 1.0. Editing a contact that has no uid no longer
  gives it one.

- **A message's right-click menu is about half as long.** Common actions stay at the top; the rest are in submenus (Forward & Redirect, Move, Conversation, Sender, Add To, More), shown with a chevron. A submenu with one entry shows it in place.

- **Picacho names itself plainly to servers.** Your accounts' servers and
  the services you set up see `Picacho/<version> (<system>)`
  (`Picacho/0.2.0 (Linux)`), Proton's and Tuta's included. Servers that
  strangers chose (images and unsubscribe links in mail, senders' logos and
  avatars, others' keys and certificates) see only `Picacho`, so a sender
  learns neither your version nor your system. The push relay sends
  `PicachoRelay/<version> (<system>; +https://github.com/pinaltech/Picacho)`.
- **macOS notifications use Notification Center's current system.**
  Picacho asks once whether it may notify. A notification's buttons are
  under its Options menu, and clicking one still works after Picacho
  quits and starts again. Notifications show while Picacho is in front
  too.
- **Attachment types are told from a newer list.** File names with
  recent extensions get the right type when attached.
- **vCard 4.0 stays 4.0.** Address books that take vCard 4.0 are read as
  4.0, so a server keeping 4.0 cards no longer hands them over as 3.0 and
  drops what 3.0 can't hold, and 4.0 cards are saved labelled as 4.0.
- **Tuta drafts change in place.** Saving a Tuta draft again changes
  Tuta's copy instead of replacing it with a new one, so a draft open in
  Tuta's apps stays open and keeps its conversation, and its attachments
  aren't uploaded again unless they changed.
- **Proton's check no longer signs you out.** When Proton wants to check
  it's you in the middle of using an account, its check opens at once and
  what you were doing goes on once it's passed, instead of asking you to
  sign in again.
- **JMAP changes don't overwrite changes made elsewhere.** Moving or
  deleting mail, changing folders, sending identities, filters and the
  away reply over JMAP first checks that what it would undo hasn't
  changed on the server since Picacho read it. A message moved elsewhere
  meanwhile isn't moved back, and a message restored from Trash elsewhere
  isn't deleted, even in a folder not synced yet. Filters and the away
  reply are only refused when they themselves changed elsewhere. Picacho
  says when something changed meanwhile.
- **JMAP mail is made from its parts.** Sent mail and drafts reach a JMAP
  server as headers, texts and attachments, and the server writes the
  message. Signed or encrypted mail, redirects and replies to invitations
  still go up as they are.
- **Taking back a held JMAP message** also removes the server's record of
  its sending.
- **Receipts, redirects and invitation answers keep to your server's
  limits.** Messages Picacho sends as they are go to as many recipients at
  once as the outgoing server allows (LIMITS), the rest in further
  messages or over a new connection, and a server that asks for fewer
  recipients gets the others next. Messages with binary content go as
  such (BINARYMIME) where the server takes it.
- **Solicitations say so.** A message with a Solicitation field names its
  keywords to outgoing servers that screen them (NO-SOLICITING), so
  recipients who opted out aren't sent it.
- **Mail waiting at your relay arrives faster and safer.** On-demand relay
  (ODMR) now takes the relay's mail in pipelined batches and chunks, and
  says the largest message it takes. Mail already taken is kept when the
  relay drops the connection, and a turn with more mail than fits leaves
  the rest at the relay for next time. Relayed mail your inbox can't take
  right away is kept on this device and put in your inbox the next time,
  never lost.
- **Scheduled mail leaves the server at its exact time.** A server that
  holds mail for later (FUTURERELEASE) is given the moment you chose
  (HOLDUNTIL), not a delay counted from when it got the message.
- **Outgoing servers hear who submits.** Once signed in, Picacho names the
  submitter with each message (MAIL FROM's AUTH=).
- **More color, less green.** Inbox categories each have a color of
  their own, on their tabs, the phone's chips and the tags in All Mail.
  People's initials come in nine colors, the same person always in the
  same one, in dark mode too. The sidebar's Calendar, Tasks, Notes,
  Contacts, Attachments, Local Folders and Search Everything, the
  Summary's widgets and the banners above a message (snoozed, translated,
  summarized, waiting for a reply, a sender that may be impersonated)
  each have theirs. Snoozed and waiting-for-reply marks are violet and
  blue, tasks under way and low priority blue, and a calendar without a
  color of its own blue. Green, the default theme color, is a little
  cleaner, and selection in dark mode calmer.
  Themes can change each of these colors (`hue_green` to `hue_amber`,
  under **Other colors** in the theme editor); text drawn in one is
  adjusted until it reads.

- **New notebooks and task lists are made from a button at the top of
  the page,** beside Read Now and New Note (or New Task), instead of a
  “+ New notebook” or “+ New list” chip or sidebar row.
- **Calendar's and Contacts' settings open as a page of their own.** The
  gear opens them in a column laid out like a Settings page, with
  “‹ Calendar” or “‹ Contacts” above the title to go back (Back on a
  phone), instead of a full-width page with a Done button. Connecting a
  first calendar is laid out the same way.

- **Config has its own subtab in Developer settings.** Settings →
  Developer → Config holds the sign-in registrations, servers and keys
  that used to sit below General's diagnostics. Developer opens on it
  when the config was changed outside Picacho.

- **Choices from a list that grows are dropdowns**: the language and
  outgoing language, Sync Settings Through, where imported mail, events
  and tasks go, the account for cloud storage and Proton forwarding, the
  calendar new events go to, a workspace's Write From, the signature
  being edited, an auto-reply rule's template, and the notebook or task
  list for a new note, task or list are each a button that opens a menu,
  rather than a row of choices that grew with every language, account or
  calendar.
- **Event and task notes are several lines**: Calendar's event editor
  (and the note sent with a proposed time), the Tasks editor and
  Calendar's task editor take notes in a field that grows with them (3 to
  12 lines, then scrolls). Enter starts a new line, Tab moves to the next
  field and Ctrl+Enter (⌘↩ on a Mac) saves. Notes written elsewhere keep
  their line breaks: the one-line field dropped them, so saving an event
  or task joined its lines. Saved notes have one kind of line break, no
  control characters and no trailing blank lines, and notes over 1 MB are
  refused rather than sent. Saving twice quickly no longer closes the
  editor without saving the second time.

- **Copying formatted text keeps its formatting on Android, iPhone and
  iPad**: text copied from a formatted message pastes into other apps
  (Gmail, Outlook, Notes, Docs and others) bold, in lists, with its links
  and headings, as it already did on computers. Android gets the HTML with
  the text (`ClipData.newHtmlText`); iOS gets HTML, a web archive (which
  Notes, Mail and Pages paste formatted) and the text. The draft's pictures
  go along while they fit: on Android, whose clipboard hands only about a
  megabyte between apps, larger pictures are left out and the formatting
  kept. Copies on computers are bounded too, so a selection of many large
  pictures no longer takes unbounded memory.
- **Signed Windows releases**: the beta's and each release's Windows
  installer, and `picacho.exe` inside it, are signed by Pinal Tech with
  Azure Artifact Signing, so Windows names the publisher rather than
  warning about an unknown one; every signature is checked (valid,
  timestamped, Pinal Tech's) before anything is published. Pull requests
  and the dev branch build the installer unsigned in CI, and their code
  never runs where the signing credentials are. `scripts\bundle-windows.ps1`
  also signs with Artifact Signing, a certificate in Windows' store
  (hardware tokens and cloud HSMs) or a `.pfx`, and checks the signatures;
  `PICACHO_REQUIRE_SIGNING=1` refuses to build unsigned.
- An IMAP folder renamed in another mail app keeps its downloaded mail
  here, and its favorites, virtual folders and cleanup rules follow it, as
  soon as the folder list is read, before any folder is checked: on
  servers with OBJECTID and LIST-STATUS, each folder's permanent id
  (MAILBOXID, RFC 8474) comes with the list. Other OBJECTID servers still
  catch it when the renamed folder is first opened.
- On macOS and Windows, notifications make the system's notification sound
  (they were silent), and on Linux they ask for the sound theme's new-mail
  sound; choose **None** under Settings → Inbox Control → Sound to keep
  them quiet. The Flatpak can now play sound (`--socket=pulseaudio`).
- On Linux, Picacho follows the XDG base directories: what can be fetched
  again (opened attachments' copies, senders' logos, revocation lists)
  moves from its data folder to `~/.cache/picacho`, and it writes logs
  (`picacho.log` and `background.log`, new) to `~/.local/state/picacho`;
  the Flatpak uses the same folders in its sandbox.
- Settings (theme, language, toggles) are kept in `settings.json` in
  Picacho's settings folder, and the window's layout in `state.json`,
  rather than in the database: they can be read and edited, and Start Over
  keeps them. Contacts, events, tasks and OpenPGP keys are kept a row each
  in the database, so a change writes only what changed.
- On macOS and Windows, Picacho keeps everything in one folder,
  `~/Library/Application Support/Picacho` or `%LOCALAPPDATA%\Picacho`, with
  `data/`, `config/` (keyboard shortcuts and themes) and `models/` (Local
  AI models), moved there from where earlier versions kept them on first
  launch, and writes logs to `Picacho` in the temporary folder.
  `PICACHO_HOME` chooses such a folder on any system.
- Attachments no longer download ahead of time: mail in an account's
  offline range downloads its text in the background, and its attachments
  when you open it. Settings → **Download attachments too**, under
  Download for offline reading, downloads them ahead of time as before.
  Accounts using Gmail's or Microsoft's mail APIs, and Exchange (EWS)
  accounts, download mail with attachments only when it is opened.
- Adding or editing a contact, task or event opens it in a panel over the
  window, which moves by its header and can be made full size, or in a
  window of its own, as Settings → General → **Contacts, tasks and events
  open** chooses. Each moves to the others from its header, keeping what
  was written, and its Save button stays in view. The view or message
  underneath stays, so Add contact in the contact panel no longer leaves
  the message. On phones the editor covers the screen, and Back closes it.
- A contact's email addresses, phone numbers, addresses, nicknames, links,
  social profiles, pronouns, contact forms and group members, an event's
  guests and a task's tags each get a field per value, with **+** to add
  another and **−** to remove one, instead of being separated by commas.
  A value can now hold a comma, as an address does.
- With several calendars, the event editor chooses which one an event goes
  in (moving it there when edited), and the Calendar view shows each
  calendar's events in its colour, with a row of calendars to show or hide
  (kept between launches).
- With several address books, the contact editor chooses which one a new
  contact goes in and says which one a contact is in, and Contacts can list
  one address book alone and names each person's book.
- **Extract Action Items adds each task once.** An item whose task you
  already finished lately (in Completed), or that comes twice in the same
  conversation, isn't added again, and a task renamed only in its case or
  spacing still counts as the same one.

### Fixed

- **Filters that file mail also mark it.** Mail a filter on the server moved
  to a folder arrived unread, without its star or labels, because the folder
  was written first. Saving your filters again puts it right.
- **Contacts on JMAP servers keep all their details.** Job title, nicknames,
  web pages, chat addresses, anniversary and related people were lost at the
  next sync. Labels other apps gave these stay when you edit a contact.
- **Calendar defaults kept by the server are used.** On servers with JMAP's
  calendar preferences, Picacho asked for them without naming the capability,
  so the server refused and Picacho fell back to each calendar's own mark.
- **Pinal Mail's old keys are retired after a rotation.** Picacho asked Pinal
  Accounts in a way it didn't accept, so old keys stayed for good. Now they
  go once everything is sealed to the new ones, which Picacho looks through
  a second time to be sure of.
- **Signing in to zero-access Pinal Mail works.** Picacho refused the keys
  Pinal Accounts gave it, and showed another confirmation code than Pinal's
  page. An account without zero-access storage now says so in its settings,
  with a link to turn it on.
- **Every Ed25519 key from GnuPG can be imported.** About 1 in 256 secret
  keys exported without a password failed with "That secret key couldn't be
  read".
- **Mail goes to a key that can be encrypted to.** When someone had two
  OpenPGP keys, Picacho could pick one that only signs, or whose encryption
  part had expired, and sending failed with an obscure error. It now picks the
  other one, and says what is wrong when there is none. Encryption parts that
  expire before the key itself are noticed before you send.
- **Your OpenPGP key signs only if it's meant to.** An expired or revoked key
  of yours no longer comes before a good one, here or on a security key, and
  you can create a new key once the old one is revoked.
- **Find Key says when a key is replaced.** It tells you when the key found is
  a different one from the key you had, and why a key it found isn't used.
- **Removing attachments never takes another file.** Deleting or detaching
  the same file twice, or two at once, could take out another file of the
  same name, or save the note left behind in its place. Picacho now checks
  what each file holds, saves a detached file to disk in full, and reads the
  rewritten message back before it's used. Anything it can't be sure of stays
  as it was, and it says why.
- **A detached file never replaces another.** Two detached at once to the same
  name, or into one folder, could leave only the last. Each now gets a file of
  its own, and one you chose to replace is only replaced while it's unchanged.
- **The original stays until its copy is whole.** Removing attachments on
  Outlook could lose an invitation, the plain text or the conversation, on
  Tuta the plain text, and on Gmail both messages if the connection broke.
  Picacho now reads the copy back first, moves the original to Trash instead of
  deleting it, and refuses where the service wouldn't keep all of it. Labels
  and categories stay on.
- **Moving mail to Outlook, Exchange, Proton or Tuta keeps the original in
  Trash**, as they may leave parts of a message out. **Move Mail** only copies
  to Outlook and Tuta for the same reason.
- **Archiving to Local Folders checks what's there.** A message whose copy
  there had lost its attachments counted as kept, and the server's was
  deleted. It's now kept whole first.
- **Files next to one you remove keep their bytes.** In a message with a file
  sent in binary, removing another attachment could change that file's line
  endings. It's refused now.
- **TalkBack finds things where they are on Android 14 and older.** Everything
  was read and outlined a status bar's height too low, so touching a button
  could read the one above it.
- **Digits show in mail where an emoji font comes first.** On Linux, with the
  system's fonts set to try an emoji font before any other, mail lost its
  digits and its spaces grew wide. Text now comes from the first font that has
  letters and digits, and emoji still from yours.
- **Exchange setup leaves the server empty** until you type it. Without an
  address yet, it filled in "mail." and kept that.
- **Settings' bottom corners are round** in the light theme too, and the phone
  layout shown on a desktop (Settings → Developer) isn't cut off on the right.
- **Mail from people who use GnuPG opens.** If your key was made with
  GnuPG 2.3 or later, GnuPG encrypts mail to you in its own format (LibrePGP's
  OCB), which Picacho couldn't open. Now it does.
- **GnuPG's own kinds of keys work.** Version 5 keys and Kyber keys, which GnuPG
  makes and few other apps read, can be imported: signatures by them are
  checked, mail to them opens, and you can reply encrypted. Someone who also has
  a key every app reads is still sent mail for that one. With a version 5 key of
  your own, Picacho opens mail but doesn't sign: another key of yours does, here
  or on a security key, and you can create one beside it. Fingerprints can be
  checked as `gpg --fingerprint` shows them.
- **A key that can't be used says why.** Importing one used to say that no
  OpenPGP keys were found. One that only can't be encrypted to is kept, and its
  row in Settings → Encryption names the algorithm.
- **A signature Picacho can't read isn't called a bad one.** It now says the
  signer's key isn't known.
- **Attachments from old Macs open.** Files sent as AppleDouble, AppleSingle,
  MacBinary or BinHex (`.hqx`) show as the file itself, under its own name, and open, save,
  preview and forward as any other. The separate resource-fork file some Mac
  mail came with no longer shows. One that is damaged, or holds only a
  resource fork, shows as it was sent.
- **Renaming a folder never removes mail from it.** On IMAP servers without
  UNSELECT, renaming the open folder permanently removed messages another app
  had marked deleted.
- **What your mail server warns of is shown.** Notices such as a planned
  shutdown, a full mailbox or an expiring password show as a notification
  wherever the server sends them, also while signing in and waiting for
  mail. Each shows once a day at most, even with the account's notifications
  off.
- **Labels, pins and marks reach more IMAP servers.** Servers that don't say
  which marks a folder keeps, or list them one by one, no longer have labels
  refused or marks kept on this computer only.
- **Drafts no longer pile up on some IMAP servers.** Where an earlier copy
  couldn't be removed, the same draft was uploaded again with every check.
- **Older mail read, starred or labelled in another app shows so** on IMAP
  servers that don't track changes (CONDSTORE). Read and starred show within
  about ten minutes, labels in large folders later.
- **Checking mail and downloading attachments put up with changes made
  meanwhile in another app**, which could fail the check or say the message
  no longer exists.
- **Archive, Trash and Spam aren't mistaken for a folder that can't be
  opened** where an IMAP server lists a placeholder with that name.
- **Smaller IMAP fixes.** Passwords go by AUTHENTICATE PLAIN before the older
  LOGIN command. One folder the server won't measure no longer hides all
  folder sizes. Folders whose message numbers change each time aren't
  downloaded again with every check, and their mail opens after another
  folder was. Shared folders with names in other
  scripts are found, and mail marked both spam and not spam has both marks
  cleared.
- **Passwords with characters like ½ or ﬁ sign in to more servers.** Picacho
  prepares them as RFC 8265 has it, then the older way if the server refuses.
- **Other apps' filters are no longer shown as doing more than they do.** A
  filter that sends mail on with options Picacho can't show, or that applies
  only when an earlier one didn't, is counted as left out instead.
- **Check sender works with internationalized domains.** Mail that names
  its domains in Unicode, such as bücher.example, has SPF, DMARC, its brand
  logo and one-click unsubscribing checked properly (RFC 8616), and the
  details show the domain in its own script unless it could pass for another.
- **Other apps' filters that use lists aren't misread.** A filter testing an
  address book was taken for one looking for the list's name as text, and one
  sending mail on to a list for one sending it to a single address.
- **Separate elliptic-curve encryption certificates are kept.** When someone
  signed with one certificate and was written to at another, the second was
  ignored if its key was elliptic-curve, and Picacho said there was no
  certificate for them.
- **Merge Conversations is in the menu of selected messages.** It was offered only where it couldn't show; now it's under Conversation when several selected messages are in different conversations of one account.

- **Some marketing mail no longer crashes Picacho when opened.** HTML
  padded with invisible characters (as in some event invitations) closed
  the app while it looked for one-time codes to hide.
- **Fewer "TLS handshake failed" warnings when checking mail.** When an
  IMAP or POP server hangs up during the handshake, Picacho tries again
  once instead of showing an error, and changes made meanwhile wait for
  the next connection.
- **Accounts no longer fail with "DANE records failed DNSSEC checks".**
  On some networks (systemd-resolved, slow DNS) mail servers with no DANE
  records, such as Gmail's, were refused at startup. They now connect
  with the usual certificate check.
- **Connected apps get what their queries ask for.** Searches and
  time ranges from apps using Picacho's calendars and contacts (Settings
  → Connected Apps) now leave out repeating events, tasks and notes
  outside the range, and match by property, parameter and text; contact
  searches keep to their filter and result limit, and syncs to their
  limit. Apps also see that they can make calendars and address books.
  Times without a time zone and all-day events are read in the zone the
  app or the calendar names, and repeats after a "this and future"
  change keep to the changed time.
- **Sharing address books on contacts-only servers.** Finding people to
  share an address book with no longer asks a CardDAV server about
  calendar addresses: it searches by name and the addresses the server
  keeps for contacts, and asks by name alone where it won't search those.
- **Event files while the event is locked.** Attaching or removing a file
  on an event you have open no longer fails because of your own lock.
- **Times in time zones an invitation defines itself.** Zones that change
  clocks every few years, for a set number of years, on "the second
  Sunday" written as a Sunday from the 8th to the 14th, on the last of
  several days, or monthly or weekly, now give the right time, as do zones
  that moved their offset once, years ago.
- **Reminders of repeating events after one was dismissed elsewhere.**
  A reminder another app had dismissed once no longer stays silent for
  every later repeat, and reminders at a time or sounded (not only those
  shown) go off.
- **Social profile services with quotes or line breaks.** A service name
  with a quote, a caret or a line break is now written with vCard's caret
  escapes, so it reads back as typed rather than losing those characters.
- **A card's other-language forms aren't read as values.** A title, address
  or number given again in another language (ALTID) no longer replaces the
  card's own or shows twice.
- **Events left out by an exception rule.** Repeating events with an
  exception rule (EXRULE), from older apps and servers, no longer show
  the times the rule leaves out, and keep the rule when edited. On iPhone
  and iPad, Apple's Calendar leaves those times out too.
- **Free/busy and all-day events.** Find a Time now counts an all-day event
  only when it's marked busy, as the rest of Picacho does.
- **Tuta events keep their reminders.** Events from a Tuta calendar now
  show your reminders, and editing an event here no longer removes them.
- **Tuta's scheduled mail isn't shown as archived.** Mail in Tuta's
  Scheduled folder is listed in a Scheduled folder of its own.
- **JMAP away replies keep their formatting.** Saving the away reply no
  longer removes the formatted version another app set, also when saved
  offline; changing the text updates it to match.
- **JMAP contact photos are uploaded.** A photo added to a JMAP contact
  is uploaded as a file rather than written into the card.
- **JMAP lists don't skip mail that arrives while they load.** Each page
  of a JMAP listing starts after the last message of the one before, so
  new or removed mail no longer repeats or skips messages.
- **JMAP task notices.** Reading and clearing who changed your JMAP tasks
  now names JMAP for Tasks in the request, so servers no longer refuse it.

- **Server notes of several lines or in any script.** Lists, settings,
  team notes and kept searches stored on an IMAP server (METADATA) are
  sent as literals when they aren't one line of plain ASCII, so servers
  without UTF8=ACCEPT take them.
- **IMAP servers that limit commands (MESSAGELIMIT, SAVELIMIT).** Every
  listing of headers and drafts goes past the server's limit, where only
  flag checks did, and a large listing cut short no longer loses its
  continuation. Imports send no more messages per command than the server
  saves at once, and when part of a batch fails the part already filed
  isn't filed twice.
- **A new password on the open IMAP connection.** It signs in again with
  the method a new connection would choose (SCRAM and others), not only
  PLAIN, and turns QRESYNC and UTF-8 back on, forgetting what the old
  sign-in saw.
- **Faster checks on IMAP servers that refuse a resynchronizing
  SELECT.** Removed mail is read from `UID FETCH … VANISHED` instead of a
  full search; resynchronizing sends fewer known UIDs on mailboxes with
  scattered ones, so the command stays within server limits.
- **Proton's "no app registration" notice is in your language.** When a
  copy of Picacho can only connect Proton Mail through Bridge, Add Account
  now says so in the app's language instead of always in English.

- **Summaries take far less memory.** Writing a summary of a long
  conversation with the on-device model used to take Picacho past 3.5 GB,
  and 1.2 GB of it stayed until the model was let go. It now peaks around
  1.4 GB less and lets go of what it used once the summary is written.

- **Linux: the window's corners are rounded.** On KDE and other
  desktops where Picacho draws its own title bar, the window had square
  white corners and a square shadow around its rounded frame.

- **Scrolling a box inside a page scrolls only the box.** The Developer
  logs, the mailbox list when importing from another app and writing
  help's text no longer move the whole page along with them. A box whose
  text fits lets the page scroll.

- **Android: Picacho's notes are notes in jtx Board.** Notes dated the day
  they were made, as Picacho dates them, went in among jtx Board's journal
  entries; now only notes about a day of their own do, and one turned into
  a journal entry in jtx Board (or back) stays as it was turned.

- **Android: the keyboard stays up moving from one field to the next.**
  It used to go down and often not come back.

- **Android: every icon draws in debug builds.** Settings' General,
  Appearance, Calendar and Network, and the menu button, were blank.

- **Picacho no longer closes now and then as it opens on Android.** The
  colors of the status and navigation bars were changed while Android was
  drawing them, which could crash the app as its window appeared.

- **A tab shows Calendar, Tasks, Notes, Contacts, Attachments or Local
  Folders while it's open,** with its name and icon, instead of the
  mailbox behind it. Each tab keeps the view it showed, and switching back
  to it opens that view again.

- **Links in plain-text mail open the right address.** A link such as
  `https://addons.mozilla.org/…` was shown and opened with a backslash
  before each dot.

- **Storage settings measure an encrypted database.** Settings → Storage
  said "Couldn't measure storage: Invalid column type Text at index 0,
  name: cipher_page_size" when the local database was encrypted.

- **The Attachments tab's kinds have icons again.** Images, Documents,
  Spreadsheets, Archives, Audio and Video showed no icon, and the
  toolbar editor's Space and Separator didn't either.

- **Always Translate's languages lose the empty space on their right.**
  Each language's remove button (and a delivery time's, in Inbox
  Control) drew no ×; it now does.

- **Fastmail accounts can be added over JMAP.** Adding one stopped with
  "The JMAP server sent Picacho on to phl1-www.fastmailusercontent.com",
  because Fastmail keeps downloads on another domain. Picacho now uses the
  addresses a JMAP server's session names, over https.

- **Cancelling a Proton sign-in closes Windows Hello's dialog.** It used
  to stay open until it was closed or timed out.
- Find a Time no longer shows you busy for events in CalDAV calendars you
  marked as not counting for free/busy (transparent, RFC 6638 §9.1).

- `picacho action-items extract` gives an all-day item's date as its own
  day: west of UTC it said the day before.

- Text in saved and printed PDFs drawn with a font's alternate shapes
  (a colon between figures, parentheses and dashes beside them) can be
  searched and copied; it was left out of the PDF's text.

- The Settings shortcut (⌘, / Ctrl+,) works again: the comma it ends with
  was read as separating two shortcuts. A shortcut ending in a comma
  (`secondary-,`) is read as the comma key, and the shortcuts file writes
  the comma and # keys as `comma` and `hash`.

- Escape and ⌘W / Ctrl+W close message and editor windows in every
  language, not only in English.

- Editing a CalDAV task that was in progress no longer made it "needs
  action" again and dropped its percent complete, and editing a cancelled
  one no longer reopened it.

- While mail is hidden outside Picacho, the widgets' Packages and Receipts
  rows named their account as it is, not by number as the rest of the
  snapshot does.

- Outlook mail stopped downloading with "Unable to parse status
  response" when the server described a message in a way Picacho couldn't
  read (a malformed BODYSTRUCTURE). Outlook's -1 for a size it doesn't
  know, given when it describes a multipart message as a single part, is
  now read, and such a message downloads whole. Any other description that
  can't be read also falls back to downloading the message whole.
  A message whose source can't be read is skipped and noted in the log,
  and the rest of the mail keeps downloading. The connection is no longer
  thrown away when such a reply comes.
- On Linux, the BSDs, Windows and macOS, every notification opens what it
  tells of when clicked, and its buttons (Mark as Read, Archive, Delete,
  Reply) work, however many are shown. Past 32 notifications waiting at
  once, newer ones showed without opening anything or offering buttons.
  Each no longer holds a thread (and, on Linux, a connection to the
  session bus) while it waits: Linux's all go out and are heard on one
  connection, Windows' toasts and macOS's notifications call back as
  they're clicked (Picacho-Patches' mac-notification-sys 0001). The
  oldest are forgotten only past a thousand still waiting.

- On Linux, a notification server that shows formatting no longer takes
  markup in a subject or sender's name (a link, an image) as its own: the
  text is shown as written.

- Tapping a calendar reminder's notification opens the event: the
  Calendar on its day, with the event (that repeat of a repeating one)
  open; a task's reminder opens it in Tasks. It did nothing before. When
  Picacho ran in the background, tapping a Daily digest's notification
  now opens the digest too, rather than nothing.

- KDE Plasma's Inbox, Packages and Receipts widgets show the workspace's
  accounts for All Accounts, as Picacho's other widgets do, and All
  Accounts again when the account they were set to is removed; the Inbox
  widget is named for the workspace. KDE's widgets also no longer miss a
  change Picacho wrote within the same second as the one before (an unread
  count going from 3 to 4, say).

- Home-screen and desktop widgets set to one account, or to unread mail
  alone, showed few or none of that account's messages while other
  accounts got more mail: widgets now have each account's newest messages,
  and its newest unread ones however old.

- On Android, every way of saving a file asks where with the system's
  document picker, as saving a message's source already did: saving and
  detaching attachments (one as a file, several into a folder), saving
  messages as PDF, HTML or text, exporting a mailbox or a Local Folder as
  mbox, a Local Folders message as `.eml` and its attachments, a calendar
  (ICS), contacts (vCard, CSV, LDIF), your public key, a revocation
  certificate and WKD files, and backups. They did nothing before. The
  picker asks first; the file is then written in Picacho's own storage and
  copied where you chose, and a save that fails removes the empty file the
  picker made. Detached attachments are taken out of the message only once
  they are in the place you chose. On computers, a save dialog that fails
  to open now says so rather than doing nothing.

- **Open in New Window** on a computer crashed Picacho as the message
  window opened.

- On iPhone and iPad, opening a database from the recovery screen (**Try
  again**, **Start over**) left the screen blank or closed Picacho: the
  mail window that replaced the recovery window was never shown, and the
  screen kept drawing the window that had closed.

- On iOS, links from Picacho's home-screen widgets opened Picacho without
  going where they linked: the scene handed them to GPUI, which only logged
  them. They now open their inbox, message or new message; `mailto:` links
  and email files opened in Picacho are never written to the log.

- IMAP replies that carry a string as a literal (a NAMESPACE prefix, an ID
  or ACL value, a folder note of several lines) are read whole, so the
  command no longer fails or is refused. Folder notes and filters under
  entries other standards define (IMAPSIEVE's `/shared/imapsieve/script`,
  FILTERS' `/private/filters/…`), folder names sent as atoms or literals in
  METADATA replies, and message notes (ANNOTATE) with quotes or bytes that
  aren't UTF-8 are read as the server sent them (Picacho-Patches'
  imap-proto 0008–0011).

### Security

- **Client keys sign for one sign-in service only.** Where your
  administrator gave Picacho a key instead of a client secret, what it signs
  now names the sign-in service itself rather than an address the service
  gave (RFC 10070), so another service can't get one it could use there.
  Microsoft Entra and Okta get the address they document.
- **Mail servers' certificates must name them properly.** IMAP, POP3,
  SMTP and ManageSieve connections accept a certificate only if its DNS
  names (or IP addresses) include the server, as RFC 9525 has it. One that
  names the server only in its common name is refused as for another name,
  even where the system would accept it; a server exception still allows
  it.
- **Hostile HTML can't exhaust memory or the stack.** Printing,
  translating, summarizing and reading mail for other programs parse a
  message's HTML into a tree with limits on its size and nesting: past
  512 levels, deeper content follows its ancestor, as browsers do, and a
  message past 250,000 elements is read up to that point.
- **Tuta mail stays out of programs and the system's search.** Tuta
  mail is now kept from the system's search, from programs reading mail
  (the CLI and MCP tools), and summaries of it are kept in memory only, as
  Proton's are.
- **Proton connections are pinned.** Every connection to Proton's API,
  including Picacho's own for contacts and calendars and Proton Drive's
  file storage, must show one of
  Proton's keys, as Proton's apps require; a mismatch is refused and said
  so, and reported to Proton through the account's own proxy settings.

- **DANE is enforced.** Where a mail server's DANE records are signed
  with DNSSEC, IMAP, POP3, SMTP, filter and directory connections, and
  JMAP, Exchange, CalDAV and CardDAV connections to your account's
  servers, are refused unless the server's certificate matches them, and
  records that fail DNSSEC refuse the connection. Signed CNAMEs are
  followed to the records where they lead. A self-signed server that publishes
  its key this way connects without an exception.
- **OpenPGP without known timing leaks.** The RSA and post-quantum
  signature code Picacho used could tell someone measuring it closely
  something about your key; both are replaced (rPGP 0.23).
- **OpenPGP keys and messages are read more strictly.** Armored text
  whose checksum doesn't match what it holds is refused, a key that
  states more than one expiry expires when the last one says, and mail
  is no longer encrypted to a malformed X25519 key that would make its
  secret all zeros (rPGP 0.22).

- **Exchange setup signs in only where your address's domain says.** An
  Autodiscover answer naming an EWS server outside your domain (or
  Microsoft's cloud) is no longer taken, so a website on your domain's
  name can't have Picacho send your sign-in elsewhere; such a server can
  still be entered by hand.
- **Rule extensions never run unconfined by mistake.** On Linux, where
  Landlock is there but an extension's confinement can't be set up (a
  folder it writes to is gone), it doesn't start, rather than running
  without it. On macOS, an extension's program can't be named like an
  option and so replace its sandbox.
- **Zero-access Pinal Mail stays out of caches and the system's search.**
  Summaries and daily digests of zero-access Pinal Mail are kept in
  memory only, as Proton's are, and neither account's mail goes to
  Spotlight, Windows Search, Android's search or the desktop's search;
  what was given before is taken back out.
- **Links can't add options to Picacho on Windows.** A `mailto:` or
  `picacho:` link with quotes in it could add options such as
  `--data-dir` when Windows started Picacho for it. Picacho now registers
  itself so that a link is read as one link and nothing after it, and an
  `.eml` or `.msg` file as a file.
- **Pictures in an email's `<svg>` are checked under any prefix.** One
  named through another XLink prefix (`x:href`) skipped the size checks
  remote content and pictures inside the email keep to.
- **Restoring a backup doesn't let programs in.** What programs on this
  computer may do (Programs on This Computer) is no longer taken from a
  backup, as the app lock and allowed rule commands already weren't.
- **Relay: a Proton device's registration can't be replaced without its
  credentials**, and registrations at once can't pass the relay's limit or
  leave a connection running that nothing stops.
- **Pasted styles can't hide remote pictures behind a string.** A `/*`
  inside a quoted string in CSS no longer hides what follows from the
  checks for remote content and unsafe styles.
- **An unchecked key can't vouch for a protected sender.** An encrypted
  message whose protected From differs from its outer From warns unless a
  key you have checked (not one that came in mail) signed it.
- **Send in clear leaves out a forward on the first line.** An answer to
  encrypted mail sent unencrypted left the forwarded message in when its
  header was the first line.
- **Programs see no subject of drafts kept in memory**, those to be sent
  encrypted or written in zero-access mailboxes, and fingerprints (which
  aren't listed in Agent Activity) are given only for what MCP resources
  watch, never for a search.
- **Imported signatures come only from where signatures are.** A
  Thunderbird or KMail profile's signature file is read inside the
  profile or where programs may attach files, never through a link or
  from a hidden folder such as `~/.ssh`, and a profile's mail folders stay
  inside it.
- **Encryption rules aren't satisfied by a pasted encrypted block.** A
  message counts as encrypted already only when all of it is: an
  armored block beside an HTML version or an unencrypted file is
  encrypted as the rule says.
- **Join Meeting waits for the app lock.** A reminder has no Join Meeting
  button while the app lock is on, and one pressed after the lock came on
  opens the event in Picacho once it's unlocked.
- **Trust changes apply at once.** A certificate authority removed is no
  longer trusted for up to an hour by connections verified before, nor
  for remote pictures until Picacho restarts, and a server exception's
  certificate that OpenSSL would take as an authority doesn't stand as one
  for other servers.
- **Android: another app can't crash Picacho through UnifiedPush.**

- **AI agents never see text hidden in HTML mail in search results.**
  Previews and texts of search results (`picacho search`, the MCP server's
  `search` tool) are now read as `message get` reads mail: what the HTML
  hides from you (hidden by style or attribute, white on white, too
  small, off the page) and characters that aren't drawn or that reorder
  text (zero-width characters, bidirectional overrides, Unicode tags) are
  taken out, so instructions written for machines can't reach an agent
  through a search. Senders and subjects of results lose those characters
  too.
- **An organization's switch turning programs off that can't be read turns
  them off.** A policy whose `DisableMcp` or `DisableCliAutomation` isn't
  `true` or `false` (or `1`/`0`, `yes`/`no`) now turns the MCP server or
  the command line off, as a mistaken `AllowedAutomationScopes` already
  allows nothing, rather than being left out. Settings → Privacy names it
  among the policy's problems, saying programs are allowed nothing it could
  have allowed rather than that it isn't used.
- **Programs attach only ordinary files to new messages and drafts.**
  Files `picacho compose --attach` and `picacho draft create|update`
  (and AI agents asking Picacho through an MCP server) attach must be
  regular files that aren't links or hard links, aren't hidden or in a
  hidden folder (so `~/.ssh` keys and `~/.config` tokens can't be
  attached), aren't the system's (`/proc`, `/etc`…), apps' own data or
  Picacho's own (wherever the profile is), and hold at most 1 GiB
  together. Each is copied into the message from the file as Picacho
  checked it, so swapping or changing the original afterwards changes
  nothing that's sent. Others are refused with the code `path_refused`,
  which names the reason. Settings → Privacy → Programs on This Computer →
  **Hidden folders programs may use** lets programs use a hidden folder
  you choose (not the hidden folders inside it). Files you attach in the
  window are as before.
- **Attachments programs save can't be steered through a link.**
  `picacho attachment save` writes through its folder opened without
  following links (on Windows, every folder of the path held open so none
  can be renamed or swapped meanwhile), so a folder swapped for a link
  after it was checked makes the save fail instead of writing elsewhere.
  Files programs attach are opened the same way.

- **Copied sign-in codes stay out of clipboard histories on every system**:
  Copy Code now marks the code sensitive on macOS, iPhone and iPad, Windows
  and Linux, as it already did on Android. Clipboard managers that honor
  these markers (Windows' Win+V history, Klipper, CopyQ, cliphist, Maccy
  and others) leave it out, Windows' cloud clipboard doesn't sync it,
  and Apple's Universal Clipboard doesn't hand it to your other devices. On
  computers, iPhone and iPad the code is also cleared from the clipboard
  after two minutes, unless you've copied something else since. Something
  that doesn't look like a code (too long, or with line breaks or other
  control characters) is no longer copied.

- A mail server can no longer keep Picacho busy for hours with one reply:
  each IMAP response is now read whole and parsed once, rather than parsed
  again from its start after every line, which a reply full of small
  literals made take time growing with the square of its size (Picacho-Patches'
  imap 0001).

- An email's `<svg>` can no longer smuggle markup past Picacho's checks
  as the text of an HTML element inside it (`<desc><plaintext>`): such
  elements are removed, and the SVG is written out for its renderer with
  all text escaped (Picacho-Patches' blitz-dom 0010). The pictures inside
  an email's SVGs (and an SVG attachment's preview) share one budget of
  pixels with its other images, so many pictures each within the limit
  can't add up to gigabytes; an SVG the checks can't read is refused.
- A server's SCRAM sign-in must now end with its proof: one that accepts
  before sending it (or after a step of the sign-in failed) is refused, over
  IMAP, SMTP, POP3 and ManageSieve. Exchange's Kerberos sign-in likewise
  needs the server's own answer where the ticket asked for one.
- A TLS client certificate goes only to a server verified within the
  handshake: under a certificate exception, against the exception's own
  certificate (a self-signed one), so a machine in the middle never sees it.
  An exception whose certificate is expired or issued by an authority that
  isn't trusted no longer works together with a client certificate (add the
  authority instead). Web clients presenting a certificate verify in one
  handshake, without the second connection they made while any exception
  existed.
- Android: another app can no longer make itself Picacho's UnifiedPush
  distributor (and receive every JMAP account's push token) with a forged
  broadcast: a distributor change is honored only for one of Picacho's own
  tokens, and from Android 14 only from the distributor in use. Push
  broadcasts are handled by two threads at most.
- iPhone and iPad: closing or moving a window no longer risks a crash when a
  frame is asked for at the same moment, and a notification about to time
  out is never changed while iOS shows it. A shared file named
  `share.json` is kept as it was, rather than replaced by the share's own
  list.
- Restoring a backup never names a PKCS#11 library to load (security keys
  are added again from the key), and a backup holding passwords without a
  passphrase is refused.
- Opening an attachment that is a program with Open With… shows it in its
  folder, as Open does. Links in an email that Picacho wouldn't open
  (`file:`, `javascript:`) aren't handed to screen readers' accessibility
  tree, and an email link in a message's own window writes a message in
  Picacho.
- S/MIME reads what a certificate may be used for from its extensions, not
  OpenSSL's printed text, which a crafted certificate could make say more.
- Calendar feeds and redirects presenting a client certificate are never
  sent from https to plain http; a time zone service a calendar server names
  on another host is never one on this computer or its network.
- IMAP: folder note and filter names that need it are quoted, and a note's
  text sent as a LITERAL+ literal is never read as another literal's start.
  xCal and xCard never write a property's name as markup, and deeply nested
  calendars are refused rather than read without end.
- OpenPGP checks at most 16 signatures of each signed part, and a signature
  naming a key that isn't here is no longer tried against every key in the
  keyring.
- Reading attachments' text and importing archives is bounded: a PDF's
  images for OCR inflate within the message's allowance, PST messages by
  what is actually read, Outlook for Mac archives found in Downloads by a
  budget for the whole scan, Takeout `.tgz` archives to a hundred times
  their size, and a `.gz` attachment within its archive's allowance; a tar
  header claiming an impossible size is damage. Encrypted inline-PGP files
  decrypt within one allowance together.
- Flatpak: Picacho no longer sees every device and the host's whole Secret
  Service. USB security keys take `flatpak override --user --device=all
  tech.pinal.picacho` (Picacho says so when it finds none); a desktop without
  a Secret portal takes `flatpak override --user
  --talk-name=org.freedesktop.secrets tech.pinal.picacho`.
- Push relay: protocol detection has a time limit (a connection that sends
  nothing no longer holds a slot), `X-Forwarded-For` is believed only from
  configured proxies, IPv6 clients are limited by their /64, a flood of new
  clients no longer resets everyone's limits, pushes are limited per device
  and per sender too, unsigned pushes no longer use up a VAPID endpoint's
  allowance, APNs' development environment needs `RELAY_ALLOW_SANDBOX=1`,
  and endpoints name their app by its bundle ID's hash, so `APNS_TOPICS` can
  be edited (see relay/README.md).

### Performance

- **Connecting no longer stalls when IPv6 is broken.** Picacho tries a mail
  server's IPv6 and IPv4 addresses a quarter of a second apart and keeps
  whichever answers first, instead of waiting up to 3 seconds for each in
  turn. Servers that only have IPv4 also work on IPv6-only networks with
  NAT64.
- **The first sync of a large mailbox is faster.** On IMAP servers with
  UIDBATCHES (RFC 10022), a mailbox of 10,000 messages or more lists its
  newest messages without the server searching all of it first; the rest
  is listed in the background as before.
- **Delegates load faster.** On servers that can, the people you're a
  delegate of, and your delegates, come with their names in one request.
- **Sending several messages is quicker.** The connection to your
  outgoing server stays open for 45 seconds after a send, so the next
  message to it skips connecting and signing in again. At most four are
  kept, and each is checked before it's used again.
- **Less memory while the window is open, and when you switch away.**
  Newsletter photos far wider than the reader can show are scaled down
  before they're loaded, so a long newsletter takes a fraction of the
  memory it did, and looks the same. Scrolling an email keeps fewer
  painted pieces of it around and uses less memory while it paints. An
  unencrypted database uses much smaller caches of its own, relying on
  the system's, and extra database connections open only when needed and
  close again. Switching away from Picacho gives back database caches,
  and on a phone the email's painted pieces too. Code-coloring grammars
  are let go a couple of minutes after the last code block, and DNS
  checks and Proton share background threads. A long mailbox's list takes
  a third less memory: names, addresses, accounts and labels that many
  messages share are kept once, and refreshing the list no longer holds a
  second copy of every message while it's read again (unchanged messages
  aren't even read again, so it's quicker too). A mailbox of tens of
  thousands of messages now keeps in memory only the messages around what
  you're looking at, the open conversation and what you've selected; the
  rest are read again from the database as you scroll to them, search
  them or act on them. Refreshing such a mailbox no longer briefly needs
  memory for all of it, a search reads only the messages that could
  match (and one only of marks, folders, labels or dates, like
  `is:unread`, reads none), and acting on thousands of selected messages,
  pinning them too, no longer holds up the window while they're read. A
  subscription's mail is listed the same way, and so is marking a
  mailbox read that hides an alias's mail. Each message you're not
  looking at takes about a sixth less memory than before. The summary, search and
  translation models are used from their files where they are instead of
  being read into memory, so loading one no longer briefly takes as much
  memory again, and the system can reclaim that memory when it's short.
  Text fields for pages you haven't opened (contacts, events, calendar
  and address book sign-ins, key tools) are made only when first shown,
  and the patterns that find trips, receipts and parcels in mail are let
  go a couple of minutes after use.
- **Picacho holds much less memory in many places.** A small
  spreadsheet attachment can no longer swell to gigabytes when previewed.
  Proton server search and a full Gmail resync read cached mail a page at
  a time, not the whole mailbox at once. Summaries and search models are
  let go when Picacho locks or a phone puts it in the background, like
  translation models already were. The search model also stays unloaded
  when no message needs indexing. Other languages' text is no longer kept
  loaded for the whole session. Leaving the Attachments view, opening
  another mailbox, or replacing a print or attachment preview now frees
  their pictures and pages. Contacts, Tasks and Calendar stop re-reading
  their data on every frame. The background mail check uses smaller
  database caches and returns them between checks. Emptying Trash or
  Spam no longer reads every message first. Printing a very large page
  on Windows now prints at a lower resolution instead of running out of
  memory.
- **Less memory as mail arrives, as you read, and in Contacts.** New
  mail no longer makes the widgets list a whole account's messages at
  once to look for parcels, receipts and trips: they go through it a page
  at a time, and load the parcel model only when something needs
  reading again. Saving an attachment from a downloaded message writes it
  as it is decoded, and reading or saving no longer copies a message that
  isn't encrypted: saving a large attachment takes about a third of the
  memory it did, reading a large message about half. Contacts, Calendar and Tasks keep what they read while mail syncs,
  rather than reading it again after every setting saved, and Contacts
  holds each card's photo once. Tasks no longer copies the whole
  Completed history to count it. Encrypted mail read over a long session
  keeps only what lists show of each message. Mark All Read in a view
  reads only the unread mail.
- **Envoy Translate gives its memory back.** Translation models are let
  go after two minutes unused, when Picacho locks, and when a phone puts
  it in the background, rather than staying loaded (about half a gigabyte
  through English) until Picacho quits. Each loaded model takes about
  125 MB less, and installing or loading one no longer holds its whole
  file in memory as well.
- **iOS notifications for new mail are far less likely to be cut off.**
  Handling a push reads only your contacts' addresses (not their photos
  and vCards), opens fewer database connections, lists fewer messages, and
  lets go of everything once it's done.
- **Exchange (EWS) attachments and messages use a fraction of the
  memory.** A large attachment or message is no longer copied four or five
  times while it is downloaded or sent, and address books and calendars
  are read a batch at a time.
- **Closed messages give back their memory.** A message opened from a file
  on a phone, or previewed in Local Folders, no longer keeps its pictures
  in video memory (and its document in memory) after it is closed.
- **Contacts' photos are drawn at avatar size.** The Contacts list decodes
  each photo once, small, off the window's thread, and lets them go when
  it closes, rather than decoding every photo at full size on every frame.
- **Phones keep less in memory for previews, printing and pictures.**
  PDF pages kept for scrolling, pictures inside PDFs, what printing lays
  out and how large a picture may be to be made smaller before sending
  are all held to lower limits on phones; a picture already small enough,
  or over 50 MB (25 MB on a phone), isn't read whole to be made smaller.
- **Translated messages, package and receipt searches, undo and CSV
  previews use less memory.** Translations kept are held to about 24 MB;
  the emails' text a package or receipt search reads is kept as its
  distinct words; a draft's undo history is held to about 16 MB; a CSV
  file's cells take about a third of the memory they did.
- **Reading aloud on Android holds a long passage's sound about half as
  many times over.**
- **Saving one contact or event no longer writes the whole address book or
  calendar out as one piece of text first.** Exporting or emptying a
  large mailbox goes through it a few hundred messages at a time.
- Summaries' and search by meaning's models give their memory back to the
  system on Linux once let go; the fonts read to preview an SVG are let go
  after it, and only read for one with text.

- **A small spreadsheet can't use up memory in its preview.** A value
  repeated over many rows and columns (or a shared string used in many
  cells) is kept once, cut to what a cell shows.
- **Invitations with huge repeat intervals, or THISANDFUTURE changes with
  long descriptions or attachments, don't stall the calendar or use up
  memory.**
- With Maildir storage on, the background check no longer reads the whole
  sources table every 20 seconds once everything has moved.
- An account's labels, and how many messages have search vectors, are
  read from indexes; mail kinds list each account's messages once.
- Opening an HTML message in dark mode reads it once, not twice, on the
  window's thread, and its links are cleaned on the document's own
  thread; whether a sent message can be tracked is asked off the window's
  thread.
- Takeout imports inflate ZIP entries only as far as `.tgz` ones may, and
  import at most 16 labels at once; ManageSieve answers are bounded.
- A full archive lets go of mail downloaded for it every 64 MiB, rather
  than after each whole mailbox.
- Signed and encrypted OpenPGP mail is decrypted once, not twice, unless
  an unchecked key could have signed it.
- Relay: registrations are written to disk off the threads serving
  requests, and without holding them up.
- What an import read of a Takeout archive is let go of once it's no
  longer used, or when Picacho locks.

- **Large files programs attach aren't held in memory while the database
  is encrypted.** They're encrypted into the message's own files a piece
  at a time as they're copied, and cloud storage uploads read them back
  the same way.

- The Summary lists each account's messages once to look for packages,
  receipts and trips, rather than once for each.

- Push relay: real pushes to APNs work (the HTTP/2 client had no timer and
  panicked at its first connection), idle APNs connections are kept alive,
  and many pushes refused at once with an expired provider token make one
  new token, not one each.
- Marking messages read, starred or labelled, and server conversation ids,
  write the message's row alone, without reading or rewriting its text.
  Follow-ups are checked for replies in one pass, not one each.
- Maildir housekeeping writes each step in one transaction.
- Exchange (NTLM) signs in once per connection rather than before every
  request, and other sign-ins no longer wait on one another.
- Opening a long plain-text message whose quote runs to its end no longer
  takes time growing with the square of its length. The formatted editor
  keeps its layout while an input method composes, checks spelling again
  only in the paragraph changed, and no longer copies the document on every
  frame. Grouping conversations checks each message once.
- A notification's Reply and a widget's message link look the message up,
  and decrypt it, off the window's thread.
- iPhone and iPad: shares are collected off the main thread, and their old
  files removed. Android: widgets are drawn off the main thread, a language
  change redraws them once, and pushes no longer leave a thread waiting out
  the half minute.
- Web clients for public lookups are kept rather than built for each,
  checking recipients' MTA-STS policies uses at most eight threads, and
  caches of time zones, servers' details and sender checks are bounded.
- Takeout `.tgz` archives: small files (contacts, calendars, tasks) are kept
  as they're looked at, rather than inflated from the archive's start again
  for each import.
- KDE Plasma's widgets ask Picacho for a snapshot once, not every few
  seconds while there is none.
- **Searching and filtering a large mailbox with conversations on is
  faster and churns far less memory.** What grouping into conversations
  looks messages up by is worked out once for the list and kept until the
  list changes, instead of being rebuilt, with copies of every message's
  subject, Message-ID and references, on each keystroke or refresh.
- **Backups, archives and sending hold less at their peak.** A settings
  backup is written to its file as it's made, sealed a piece at a time,
  with your address books and calendars read an item at a time, so they
  are never held whole for it; restoring reads it the same way. Archiving
  a whole mailbox (by hand or on a backup schedule) no longer holds its
  cached messages twice. Large attachments are encoded straight from disk
  into the message as it's sent or uploaded as a draft, rather than read
  whole and held encoded twice, and the copy kept for Sent is no longer
  duplicated.
  Exporting, moving, importing and copying messages as drafts no longer
  copies each message that needs no change. The phone's and the
  background check's database caches are given back after each pass, and
  a Proton account's watch remembers only its latest notices.

## [0.2.0] - 2026-11-28

### Added

- JMAP accounts on Android get new mail pushed through a UnifiedPush
  distributor (ntfy, NextPush…) when one is installed, so it arrives even
  while Android has stopped Picacho's connection. Subscriptions are kept
  up while Picacho runs, and made again when they lapse.
- Calendars and address books that take only jCal/xCal or jCard/xCard are
  read and written; time zones a calendar server leaves out are fetched
  from its time zone service.
- Events repeating by the Hebrew, Chinese, Islamic, Ethiopian and other
  calendars (anniversaries in Adar I, Chinese New Year) show on the right
  days; invitations show their participants, places, resources, links and
  related events.
- Contacts keep pronouns, grammatical gender, social profiles, language,
  places and dates of birth and death, and contact forms, and the contact
  editor edits them; the contact panel shows pronouns and social profiles.
- Settings → Calendar shares a calendar on a CalDAV server with other
  people there (free/busy only, read, or read and write), finds them by
  name or address, and changes or stops their access; Settings → Contacts
  shares address books the same way. Working hours set there are kept on
  the server, which shows you busy outside them in free-busy answers.
- A changed password signs an IMAP account's open connection in again
  where the server can (UNAUTHENTICATE), rather than opening a new one.
- The reader shows SMTP TLS reports for your domain, a JMAP server's own
  check of S/MIME signatures, and internationalized addresses that were
  downgraded on the way as they were written; replies go out from the
  address a message was delivered to, also when you got it by Bcc.
- IMAP servers' messages come in your language where they offer it, and
  a server can point Picacho to another server for your account.
- Messages sent with delivery receipts through a server that tracks mail
  (MTRK) have **Track Delivery**, on the sent message and on a delivery
  report about it: the servers that handled it say where each recipient's
  copy is now (MTQP), following it from server to server.
- Where an IMAP server offers them, an account's Settings shows folders'
  notes, sets the filter the server runs on mail moved to Junk (one that
  teaches its spam filter, say), and copies your saved searches to the
  server for other mail apps; the reader shows and edits a message's
  note. For a domain whose mail waits at the outgoing server, Settings
  asks the server to send it on or takes it into the inbox; for your own
  domain, it checks where mail servers are asked to send TLS reports.
- Search finds signed mail (`is:signed`) and mail whose S/MIME signature
  a JMAP server verified (`is:verified`). The message details list parts
  a server converted on the way.
- Mail in the system's search (Settings → Privacy, off by default): **Show
  mail in Spotlight** on macOS and iOS, **Show mail in Windows Search** on
  Windows and **Show mail in desktop search** on Linux (GNOME's Activities
  search and KDE's KRunner) find messages by subject, people and text, and
  choosing one opens it in Picacho. Junk and Trash stay out; new, changed,
  moved and deleted mail follows in the background. On Linux Picacho answers
  from its own index while it runs, copying nothing. Not while mail is
  hidden outside Picacho, nor (but on Linux) while the database is
  encrypted.
- Command palette (⌘K/Ctrl+K, View → Command Palette…): find and run any
  action, account, folder, label, saved search, contact or template by
  typing a few of its letters, with quick actions on the open or selected
  messages: Move to…, Snooze until… and Apply label…. In a composer
  ⌘K/Ctrl+K still inserts a link; a custom shortcut sequence starting with
  ⌘K/Ctrl+K now competes with it in the main window.
- Attachments: a view of its own in the sidebar (and Mailboxes on phones),
  ⌥⌘A/Ctrl+Alt+A, and Browse Attachments in a mailbox's menu, listing every
  attachment of an account, a mailbox or All Accounts together. Filter by
  kind, find words in names, senders, subjects and (from the local full-text
  index) what attachments say, sort by date, size or name, preview pictures
  and documents' text beside the list, and open, save, or pick several and
  save them into a folder at once.
- Contact panel: a drawer beside the open message (the panel button in the
  reader's toolbar) with its other person's contact card, their latest mail
  with you, the attachments of that mail and the events with them ahead,
  together (⌥⌘I/Ctrl+Alt+I); Add to Contacts for people not in the address
  book.
- Tasks: a view of its own in the sidebar (and Mailboxes on phones), beside
  Calendar and Contacts, with how many are due today or overdue. Today (with
  what's overdue), Upcoming, Overdue, All and Completed; every source's task
  lists together, by list and by tag; a quick-add field and an editor with
  due date, notes, priority, tags and list; subtasks; and the history of
  tasks done lately (here and on the servers), each to do again. Moving a
  task to another list keeps all it has and takes its subtasks along. Add to
  Tasks on a message (the reader's toolbar, the message menu, or the text
  chosen in it) makes a task at once, with Undo, that opens the email again.
  Microsoft To Do (for Outlook on Microsoft Graph; a task's steps are its
  subtasks) and Google Tasks can be added there as task sources beside
  CalDAV and JMAP; what they don't keep (a Google task's priority and tags,
  the time a task is due, a step's notes) Picacho keeps. Workspaces can pick
  task lists as they pick calendars.
- Workspaces: named sets of accounts, calendars and address books, such as
  Work and Personal, switched between at the top of the sidebar, with ⌘⌥]
  and ⌘⌥[, or from the tray (Linux). The sidebar, All Accounts and its
  unread counts, the calendar, contacts and the composer's suggestions, and
  home-screen, desktop and Waybar widgets show only the workspace's. Each
  decides which notifications get through (its own, everything or nothing),
  which account new messages in All Accounts come from, and when it turns on
  by itself. Settings → Workspaces starts them from Work, Personal or Focus,
  each with a page of its own, on phones too.
- Tabs (desktop): several mailboxes and searches open at once in the title
  bar, each keeping its search (server searches and results on this computer
  included), filter and open message. With one tab only a + button shows.
  Open in New Tab (sidebar menu, ⌘/Ctrl-click, middle click), ⌘T, ⌘⇧W,
  Ctrl+Tab; drag to reorder; reopened at launch.
- Composer authoring: tables in formatted messages (insert from a size grid,
  add and remove rows and columns, widen, narrow or even out columns, drag
  column edges; Tab moves between cells). Text color, highlight, font and
  size. Markdown typed as shortcuts ("- ", "1. ", "> ", "## ", `**bold**`,
  `*italic*`, `` `code` ``, `~~struck~~`, "---"), undone with one ⌘Z
  (Settings → Composing → Markdown shortcuts). A "/" menu of blocks, tables,
  emoji, the date and your templates as snippets. An emoji picker, and Find
  and Replace (⌘F, ⌘⇧F/Ctrl+H) in formatted and plain messages. Snippets
  (Settings → Composing), put where the cursor is from the "/" menu or the
  templates menu, or saved from a selection.
- Photos are made smaller as they're sent (Large, 2048 px, by default;
  Settings → Composing → Send pictures at, and per message), without their
  location metadata. The draft keeps the originals.
- Large attachments as links: with Nextcloud, a WebDAV folder, or a mail
  account's Google Drive or OneDrive set up in Settings → Composing → Large
  attachments, a message too large for its outgoing server sends its largest
  files as links instead. Never for encrypted messages.
- Signing a Google account in again keeps the calendar, contacts and Drive
  access it was given; an Outlook account keeps its OneDrive access.
- Mail merge: one personalized message per row of a CSV spreadsheet, its
  columns as placeholders, previewed and sent one after another (the
  footer's More menu); an unfinished merge goes on after Picacho restarts.
- Security keys: OpenPGP keys on a YubiKey, Nitrokey, Gnuk or other OpenPGP
  card, and S/MIME certificates on a PKCS#11 token (a YubiKey's PIV through
  ykcs11 or OpenSC, a smart card), sign and decrypt on the key itself: the
  private key never leaves it and isn't kept in the keychain. Add them in
  Settings → Encryption → Security keys; the PIN is asked there, or above a
  message encrypted to the key, and kept in memory only until unused for 30
  minutes or Picacho locks. Desktop only.
- Brand logos (BIMI): checking a sender also looks up its domain's verified
  logo, shown in place of the initials on the message's row and header. Only
  for a message that passed DMARC with an enforcing policy, and only with a
  Verified Mark or Common Mark Certificate from a Mark Verifying Authority
  (DigiCert, GlobalSign, SSL.com), whose embedded logo is shown. Settings →
  Privacy → **Check senders when messages open** does it without asking (off
  by default: the lookups reach the sender's DNS).
- Fastmail's Masked Email in Settings → Forwarding, with an API token or
  through a Fastmail account already added (its JMAP session): list, make,
  describe, turn off and delete masked addresses. DuckDuckGo Email
  Protection makes new Duck Addresses there too (its API can't list, turn
  off or delete them, so those made in Picacho are kept here).
- Inbox Control (Settings → Inbox Control). **VIPs**: senders or whole
  domains whose mail is marked with a crown, gathered under VIPs in the
  sidebar, and always announced. **The Screener**: mail from first-time
  senders (not in your contacts, never written to) waits in the Screener,
  unannounced, until you approve, block or route the sender to a category;
  nothing moves on the server. **Notifications**: alert for everything, only
  Primary and VIPs, or only VIPs, and keep any inbox tab silent. **Quiet
  hours**: scheduled Do Not Disturb times on chosen days, which VIPs may
  break through, and pausing notifications for an hour or until morning.
  They apply with the window open, in the background and to Proton's pushes;
  "Notify only for Primary" carries over.
- Rules applied by Picacho have several conditions (all or any of them) and
  several actions in order (as label, mark read and archive): conditions on
  the text, a header, the mailing list, the size, attachments and the inbox
  category besides sender, recipients and subject; contains, is, starts
  with, ends with or a regular expression; and Don't notify and Stop after
  this rule. Rules can be edited and reordered.
- Server filters (Sieve, Gmail, Microsoft 365 and Exchange) have several
  tests (all or any) and several actions, with tests for attachments and for
  mail smaller than a size. Filters with several tests or actions made in
  other apps are shown and edited rather than left aside, where the service
  can say them.
- Snoozed mail is shared with Picacho on your other computers on every kind
  of account, not only IMAP servers with METADATA: a message snoozed on one
  shows as snoozed on the others and comes back there at its time, and one
  woken or unsnoozed on one is no longer snoozed on the others (before,
  another computer's older copy could bring it back). Without METADATA the
  times are kept in a message in the Picacho folder.
- Follow-up reminders: **Remind me if no reply** in the composer (in a day,
  2 or 3 days, a week or two weeks), or on a message already sent (its menu,
  or the reader's button in Sent), waits on a reply to it. If nobody answers
  in time, Picacho reminds you (a notification, also from the background
  monitor with no window open), and the message shows a banner offering to
  follow up, be reminded again, or stop waiting. A reply stops the wait by
  itself: any message naming it in References or In-Reply-To, or in the same
  Gmail, Microsoft, JMAP or OBJECTID conversation, that isn't yours and
  isn't an automatic reply or bounce. **Waiting For** in the sidebar (under
  each account and All Accounts, while something is waited on) lists that
  sent mail, with how many are overdue. What's waited on is shared with
  Picacho on your other computers (an IMAP METADATA annotation, or else a
  message in a Picacho folder, on every kind of account); before reminding,
  the server is asked for a reply not downloaded yet, on every kind of
  account; and automatic replies are told apart by their headers, Exchange's
  message classes, Proton's automatic flag, and common subjects in several
  languages.
- Inbox categories: an inbox (or All Accounts' inbox) is sorted into
  Primary, Transactions, Travel, Finance, Updates, Newsletters, Promotions
  and Social, shown as tabs above it with each one's unread count, then All
  Mail, the whole inbox with each message tagged with its category (**Open
  the inbox on All Mail** in Settings makes it the first tab and the one the
  inbox opens on); Forums can be turned on too. A category without a tab
  shows in the one it belongs to (Travel in Transactions; Finance and
  Newsletters in Updates). Where the tabs don't fit, the row scrolls (the
  wheel scrolls it sideways), and an end with more tabs past it fades out
  under an arrow; on phones the chips fade at their ends as the filters do.
  Mail is sorted on this computer from its sender, list headers and words,
  so it works for every kind of account, and follows Gmail's own categories
  and Outlook's Focused Inbox on accounts that use their APIs. Mail from
  people you write to, mail you replied to and sign-in codes stay in
  Primary. **Move to Category…** in a message's menu, or dragging messages
  onto a tab, sorts their sender there from now on. Searches look in every
  tab, and `category:promotions` finds a category's mail. Settings → Rules &
  Layout turns categories or single tabs off (their mail shows in Primary),
  lists sorted senders, and can announce only Primary's new mail. **Show
  Categories** in the filter menu turns them off and on.
- Sort the inbox (Settings → Local AI): a 1.2 MB model that runs on this
  computer helps sort mail into the inbox's categories where the rules
  aren't sure, in the same 37 languages as the other local models (as do the
  rules), and learns from the mail you move to another category, on this
  computer only (**Forget** clears what it learned). It never takes mail out
  of Primary unless it's very sure. The model is published as
  [pinaltech/sift-categories](https://huggingface.co/pinaltech/sift-categories)
  and downloaded from there, checked against its size and SHA-256, like the
  other models.
- Start in the background when you sign in (Settings → General): Picacho
  starts with your computer without a window, showing its tray icon and
  checking for mail. Turning off running in the background turns it off too.
- Closing Picacho blurs its window behind "Closing Picacho…" or "Moving
  Picacho to the background…" until it's gone, while it saves and tidies its
  cache. (On macOS and Windows the window is covered without the blur.) The
  window goes as soon as the cover is done; the cover's logo breathes and
  its spinner turns, and where Picacho draws its own title bar the bar stays
  clear and its window buttons keep working.
- On Linux, the dock or task manager shows Picacho as starting from the
  moment it's launched until its window opens, also when it was running in
  the background.
- Opening Picacho from its tray icon brings the window to the front on
  Wayland, and the icon pulses until the window opens.
- Tasks on JMAP servers (JMAP for Task Lists): with calendars from a JMAP
  account, its open tasks are listed in Settings → Calendar and can be
  added, edited, marked done and deleted, as on CalDAV servers. A repeating
  task is done one occurrence at a time, and changes others make to shared
  task lists are told with calendar notices.
- Task reminders, from CalDAV and JMAP servers alike, are shown with the
  calendar's, before each task is due.
- Formatted messages are written as they will look, no longer as Markdown:
  bold, italic, underline and the other formats show as such, lists, quotes
  and headings as they're sent, links as links. Underline (⌘U/Ctrl+U),
  alignment and Clear formatting are new in the toolbar. Pictures pasted or
  dropped on the text show where they go, in the line when they fit, and are
  sent there; drag a selected picture's corner to resize it. Tables show as
  tables. Copying keeps the formatting (and pictures) in other apps.
- Spelling in formatted messages: misspelled words are underlined, with
  spellings, Learn and Ignore on a right click (Settings → Composing → Check
  spelling). macOS and Windows use the system's spellchecker, Linux the
  Hunspell dictionaries installed.
- Phones and tablets: a long press in a formatted message selects a word,
  with handles and a Cut, Copy, Paste menu; dragging scrolls.
- Drafts written in other mail apps keep their HTML formatting: fonts,
  colors, alignment, tables and styles open as written and are sent as they
  were, and their pictures show in the text. Picacho's own formatted drafts
  are saved as HTML too, so other apps show their formatting.
- Gmail and Outlook accounts can use their provider's own API instead of
  IMAP and SMTP: **Use the Gmail API** or **Use Microsoft Graph** when
  adding the account. Microsoft 365 organizations that turn IMAP off can be
  added this way. Mail, folders and labels, search, drafts, sending and
  snoozing work as for other accounts; Gmail's filters and Outlook's inbox
  rules, and each one's away reply, are edited in Settings. With Microsoft
  Graph, Exchange's calendars and contacts and the organization's directory
  are offered in Calendar and Contacts: repeating events as their series,
  with occurrences changed or cancelled on their own. Exchange holds
  scheduled mail and sends it at its time; imported mail arrives as mail,
  not drafts; new mail is noticed within half a minute. An existing account
  switches either way in its Settings.
- Exchange Server in an organization's own data center, through Exchange Web
  Services: found by Autodiscover, signed in with NTLMv2 or Kerberos, or
  through Microsoft Entra where the organization uses hybrid modern
  authentication. A server that offers only Basic sign-in, which sends the
  password itself, is used only once you turn on **Allow Basic sign-in**
  (offered when adding the account, and in its Settings), and only over
  HTTPS. Mail, folders, drafts, sending and scheduled sending, inbox rules
  and Out of Office, calendars (with availability), contacts and the
  organization's directory. New mail is noticed as it arrives (Exchange's
  streaming notifications). Servers requiring Extended Protection for
  Authentication are signed in to. Autodiscover also follows Exchange's
  redirects and SRV records within the domain, and asks SOAP Autodiscover
  where the older form is off.
- Exchange Server and Microsoft Graph accounts show how much space their
  mail takes.
- Several calendar and address-book sources side by side: a work account
  (Exchange through Microsoft Graph or EWS) beside a personal one (JMAP,
  iCloud, Nextcloud, any CalDAV/CardDAV server, Google or Proton). Settings
  → Calendar → **More Calendars** and Settings → Contacts → **More Address
  Books** add another account's calendars or contacts (a mail account's
  provider, or another server), each read again or removed on its own; every
  source's events, calendars, tasks and contacts show together. **New events
  go to** chooses among every source's calendars; an event moved to another
  account's calendar is made there and taken out of the one it was in, and
  each event, task and contact is changed where it is. What was set up
  before stays the first source, as it was.
- Google calendars and contacts through Google's own APIs: the Google
  Calendar API (repeating events with their changed and cancelled
  occurrences, reminders, guests, when people are busy; Google sends
  invitations itself, and invitations answered from mail are answered in the
  calendar too) and the People API for contacts. Google asks once for
  calendar or contacts access on top of mail.
- Subscribed calendar feeds (Settings → Calendar → **Subscribe**):
  `webcal://` and `.ics` addresses (holidays, sports, a team's schedule)
  read again hourly, every 6 hours, daily or weekly (chosen per feed), shown
  beside your calendars and never changed; an unchanged feed isn't
  downloaded again (ETag, Last-Modified).
- Proton Calendar and Proton Contacts for Proton accounts signed in without
  Bridge, end-to-end encrypted with the account's own keys: contacts read,
  added, edited and deleted; calendars read, and events without guests
  added, changed and deleted (events with guests are left to Proton
  Calendar, which sends their invitations).
- Proton's own aliases (hide-my-email aliases, kept in Proton Pass) in
  Settings → Forwarding, for Proton accounts signed in without Bridge:
  choose **Proton** and the account, with no API key. Aliases are listed,
  made (with a chosen domain and prefix, or random), turned on and off,
  described, named, pinned, pointed at mailboxes and deleted; their
  contacts' reverse aliases are listed, added, blocked and deleted; and mail
  can be sent as an alias, as with SimpleLogin. An account that has never
  used Proton Pass gets a vault for its aliases when it makes one, and
  Pass's extra password is asked for where the account has one. The
  account's own Proton addresses (but its original one) are listed with its
  aliases: turned on and off, named, shown on their own, deleted, and sent
  as directly.
- Undo after moving mail (archiving, deleting, marking as spam, moving to a
  folder, a swipe on a phone) or snoozing it, also with ⌘Z/Ctrl+Z outside a
  text field: the notice shows at once, and Undo pressed before the server
  is done waits for the move and puts the mail back. Deleting a draft offers
  Undo too.
- Inline PGP, for apps without PGP/MIME: received inline PGP mail keeps its
  attachments and decrypts encrypted ones, and with OpenPGP the composer's
  inline PGP button signs the text in the clear or replaces it with an
  armored encrypted message, and encrypts (`name.pgp`) or signs (`name.sig`)
  each attachment on its own. Plain text only. Attachments that a message's
  signature or encryption doesn't cover are named in the message details,
  which then don't show the message as fully signed or encrypted.
- The interface is ready for translation: its text is in Fluent message
  files (`locales/`), shown in the system's language where Picacho has it
  (English for now), with each language's plural rules.
- iOS catches up with Android: system notifications for new mail with Mark
  as Read, Archive, Delete and Reply; checking for mail in the background
  through background app refresh (scheduled mail and snoozes too); Proton
  sign-in with a security key held to the iPhone (NFC) or a passkey on
  another device by QR code, and Proton's human verification (CAPTCHA); a
  Share extension that starts a message with what was shared; and app icons
  at every iPhone and iPad size.
- App lock (Settings → Privacy): a passcode, Touch ID, Face ID or Android's
  fingerprint or face unlock when Picacho opens and after it has been away
  for a chosen time, Lock Picacho (⌥⌘L / Ctrl+Alt+L), covers over its other
  windows and, on phones, the app switcher's picture (Android 13 and later
  also keep it out of Recents), and slower tries after wrong passcodes.
- Hide mail outside Picacho (Settings → Privacy, on with the app lock or
  encryption): notifications and widgets say how much new mail there is, not
  who it's from or what it says.
- An optional encrypted local database (SQLCipher, AES-256) with its key in
  the system keychain, turned on and off in place (Settings → Privacy). A
  database that can't be opened at launch (its key gone, the keychain
  locked) gets a window offering Try Again or moving it aside to start over.
  Turning encryption on or off converts the drafts' files kept beside the
  database too, reporting success only once every file is converted and read
  back, and carrying on after a failure or crash. The pieces of a large
  message kept on disk so its download can resume are encrypted too.
- Group by Conversation in the message list (grouped as the reader gathers a
  conversation), compact rows, and the reader below the list; Pin to Top and
  Mute Conversation; dragging messages onto sidebar folders (within an
  account, across accounts, onto All Mail to archive, or onto Drafts to
  start new drafts).
- Find in Message (⌘F / Ctrl+F) with highlighted matches; ⌥⌘F searches the
  mailbox.
- Print without a browser or another app (the system print dialog on Linux,
  macOS and Windows; on Linux without a print portal, the message opens as a
  PDF to print from the viewer) and vector Save as PDF with full formatting,
  images and embedded Unicode fonts. On Windows, Windows' own print dialog
  (printer, Preferences, copies, page ranges, kept for next time) and print
  system: the message is laid out on the printer's paper and printed as
  vectors with Direct2D, or as pictures through GDI where that fails.
- Attachments open from their saved file or a single cached copy beside the
  mail store, with the system's app, Quick Look (macOS), Open With…
  (Windows, macOS and Linux) and Show in Folder; PNG, JPEG, GIF, WebP, SVG,
  BMP, ICO, TIFF, TGA, PNM, QOI and HDR images (plus HEIC/HEIF/AVIF on
  macOS) preview in the reader.
- A local full-text index of downloaded mail (SQLite FTS5) covering whole
  messages and their attachments' text (text files, HTML, attached emails,
  PDFs, Word, Excel, PowerPoint and OpenDocument files): words find message
  text also beside `from:`-style operators, servers are asked about mail
  downloaded only in part, and Search All Mail on This Computer lists every
  account's matches as results of their own; Saved Searches in the sidebar.
- Blocked senders and rules applied by Picacho to new inbox mail, for every
  service, by the window and in the background; Apply Rules Now for mail
  already in the inboxes (Settings → Rules & Layout).
- Signatures per mailbox and per sending address (Markdown or raw HTML,
  swapped automatically when changing From in an open draft), and templates
  with placeholders (`{name}`, `{first_name}`, `{date}`, `{subject}`…) in
  the composer.
- Calendar and Contacts as views of their own on desktops and phones, the
  calendar's hour-by-hour Day and Week time grids and Month grid, and custom
  repeat rules across daily, weekly, monthly and yearly schedules.
- Publishing your OpenPGP key on keys.openpgp.org or, once confirmed, on an
  HKP keyserver (`keyserver.ubuntu.com` or one typed in; these list every
  address at once and for good), or exporting Web Key Directory (WKD) files
  for your own domains. Keys are never looked up on HKP keyservers, which
  don't check the addresses keys are listed under.
- Picacho as the default email app (`mailto:`) and for `.eml` and Outlook
  `.msg` files on macOS, Linux, Windows and Android; Settings → General
  reports default-app status and jumps directly to Picacho's page in Windows
  Default apps (or sets it directly via `xdg-mime`/`xdg-settings` on Linux);
  requests forwarded through the background process hand over cleanly
  through a private handover file inside the data directory.
- Mark as Read, Archive, Delete and Reply buttons on new-mail notifications,
  and Mark All as Read, Archive All and Delete All on ones for several
  messages (Linux, Windows, macOS, Android), also while Picacho runs in the
  background.
- Home-screen and desktop widgets across Android, iOS, macOS, Linux and
  Windows: a resizable **Inbox** widget (recent messages, unread badge,
  optional per-account and unread-only filter, and quick Compose), a compact
  **Unread Mail** widget (also on the iOS Lock Screen), an upcoming
  **Calendar** agenda widget, and **Packages** and **Receipts** widgets
  showing as many of your recent deliveries and receipts/refunds as their
  size fits (whole rows, never scaled), with **View all N** at the top,
  following Picacho's theme accent color and Local AI's sign-in code hiding
  — natively via Android AppWidgets, iOS and macOS WidgetKit, KDE Plasma 6
  Plasmoids, Windows 11 Widgets Board Adaptive Cards,
  `--widget-json`/`--widget-waybar` CLI output, and a built-in **Desktop
  Widget** window (Window menu, tray menu, or `--widget`).
- Keyboard shortcuts changed in Settings → **Keyboard Shortcuts**: click a
  shortcut and press new keys, or keys one after another for a sequence
  (keys another action had are taken from it), reset one or all, or take one
  away. Tooltips name the shortcuts as they are now. Every shortcut is
  listed there, the composer's formatting ones too, in place of the old
  Keyboard Shortcuts dialog and Rules & Layout's shortcuts section. They're
  kept in `shortcuts.txt`, whose edits apply live without restarting
  Picacho.
- IMAP and POP3 servers that only offer STARTTLS (ports 143 and 110): the
  connection is upgraded before anything is sent, and never used plain.
  Found by autoconfig and port probing, or chosen in manual setup.
- POP3: older mail is listed by its headers (TOP) and downloads whole when
  opened; servers asking to wait (LOGIN-DELAY, IN-USE, SYS/TEMP) pause
  background checks instead of being taken for a wrong password; UTF-8 (RFC
  6856) where offered.
- Filters (ManageSieve): room is checked first (HAVESPACE), Picacho's
  inactive script is replaced whole (RENAMESCRIPT), and QUOTA, TRYLATER and
  REFERRAL refusals say what they mean.
- SMTP: a message's priority (composer button; MT-PRIORITY, Importance and
  X-Priority), and **Give up on delivery after** a few hours (DELIVERBY).
- IMAP: IMAP4rev2 is turned on where offered beside rev1; searches use
  `newer:`/`older:` (WITHIN), approximate words (SEARCH=FUZZY), one sorted
  page (ESORT), one search across All Mail (MULTISEARCH); long commands
  reporting progress (INPROGRESS) aren't timed out; Storage shows the
  fullest quota root, and suggests JMAP where the server offers it
  (JMAPACCESS).
- Calendars and contacts over JMAP sync only what changed
  (CalendarEvent/changes, ContactCard/changes), page through every event and
  card, and refuse to overwrite one changed elsewhere. Free/busy and your
  invitation addresses come from JMAP Principals, and shared-calendar
  notices show in Settings → Calendar.
- CalDAV and CardDAV: calendars and address books can be renamed and
  deleted; edits use Schedule-Tag where the server schedules, and its
  scheduling inbox is read; events and cards too large for the server are
  refused before sending; files can be attached to events where the calendar
  keeps them (RFC 8607); new cards go as vCard 4.0 to books that take only
  that; the calendar server's storage is shown.
- Events in a time zone carry its VTIMEZONE, so Outlook and Exchange show
  them at the right time.
- Single sign-on for IMAP and POP3 accounts with an organization's identity
  provider (OpenID Connect / OAuth 2.0: Okta, Entra ID, Keycloak, Authentik,
  ADFS…), including those that sign people in with SAML 2.0 behind it. Found
  from the domain's autoconfig file where it says so, or set up under Server
  settings with the sign-in service's address. Picacho registers itself
  where the provider allows, or uses a client id from the administrator; the
  mail servers get the token with OAUTHBEARER or XOAUTH2.
- Kerberos sign-in (SASL GSSAPI, RFC 4752) for IMAP and POP3 accounts, and
  their outgoing and filter servers, with the ticket the computer already
  has. Uses the system's Kerberos (GSS-API on Linux, the BSDs and macOS,
  SSPI on Windows); no password is kept or sent, and a server without GSSAPI
  is never tried with a password.
- POP3: **Remove from the server** after download, after a week or after a
  month, and **Delete on the server too** for mail deleted here for good.
  Both off by default; only mail saved here completely is removed, once the
  server confirms.
- Tasks can be edited and deleted, have no due date, and keep what other
  apps set on them (priority, categories, alarms).
- **Let the server send invitations**: a CalDAV server that schedules (RFC
  6638) can send the invitations, updates and cancellations for events you
  organize, instead of Picacho mailing them.
- Calendars and address books read only what changed since the last sync
  (WebDAV sync-collection, RFC 6578; else the collection's ctag), rather
  than everything each time. Calendars for tasks only are left out, and
  calendars keep their colour.
- CalDAV and CardDAV servers are found from a domain's `_caldavs._tcp` and
  `_carddavs._tcp` records (RFC 6764), where the server is in the domain.
- Calendars and contacts from Fastmail and other JMAP servers, signed in as
  the mail account already is (Settings → Calendar / Contacts).
- Tasks (open VTODOs) in Settings → Calendar, added and marked done there;
  reminders on events, shown as notifications; and "When Are They Free?" for
  an event's guests, where the calendar server schedules (RFC 6638).
- New calendars and address books can be made on the server.
- Contacts keep and edit postal addresses, birthdays and photos, and groups
  with their members.
- JMAP: messages handed to the server to send later are listed and can be
  taken back (Settings → Calendar → Held to send later). Sent messages say
  what became of each recipient's copy (Delivery). The server's own sending
  addresses are shown and can be renamed, added or removed. Conversations
  include messages in other mailboxes, and messages can be copied to another
  account the same sign-in reaches. Attached messages can be previewed
  without downloading them, and read receipts are sent by the server where
  it can (RFC 9007).
- JMAP mailboxes that changed are brought up to date from what changed in
  their listing (Email/queryChanges), rather than listed again.
- IMAP: drafts are replaced in one step (REPLACE), imported mail goes in
  batches (MULTIAPPEND), sign-in takes one round trip (SASL-IR), a missing
  Sent or Archive folder is made where the server can mark it
  (CREATE-SPECIAL-USE), storage used is shown on servers without QUOTA
  (STATUS=SIZE), and a snoozed message is woken by the server's own search
  result (SEARCHRES).
- Large messages on IMAP servers with BURL and URLAUTH are filed in Sent
  first and sent from there, crossing the network once; a forward with the
  original attached has the server put the original in itself (CATENATE).
- SCRAM-SHA-256-PLUS and SCRAM-SHA-1-PLUS: sign-in is tied to the TLS
  connection (tls-server-end-point), for IMAP, SMTP, POP3 and ManageSieve.
- SMTP: BINARYMIME for messages with binary content, and HELO for servers
  from before ESMTP.
- Sending to more recipients than the server takes at once (RCPTMAX, or a
  452 "too many recipients") sends to the rest in another round. Refusals
  say what the server's code means ("That mailbox doesn't exist"). Delivery
  reports name each recipient as written (ORCPT).
- Windows: an installer for the current user (`scripts\bundle-windows.ps1`,
  unsigned for now), with Picacho's icon, version information and a Start
  menu shortcut. No console window opens. Notifications are Picacho's and
  open the message when clicked. The data folder is limited to your account.
  Picacho starts without WebView2 or Windows Hello: it says when Proton's
  check needs WebView2, and offers security keys and phone passkeys itself
  where Windows Hello isn't available.
- Events have a time zone: times are written in it, and Picacho says what
  time that is for you. Events elsewhere show both times.
- Guests' answers and the times they propose come back to the organizer:
  note the answer, move the event, or keep the time. Guests can propose
  another time, and updated invitations offer to update your calendar.
- Every repeating rule other apps make is expanded (such as "the last
  weekday of the month"), and extra dates (RDATE) are shown.
- Checking a found key: its fingerprint and QR code, and a field to paste
  the fingerprint its owner gave you, which Picacho compares. Your own key
  shows yours, for others to check.
- Repeating events show once for each time they happen, and one repeat can
  be changed or deleted on its own. Events can be made to repeat daily,
  weekly, monthly or yearly.
- Events can have guests: they're sent an invitation from your account when
  the event is saved, and a cancellation when it's deleted.
- With Local AI → Understand dates, event times can be written as "tomorrow
  at 10" or "every monday at 9"; an empty end is an hour later.
- Keys Picacho finds for people are marked "not checked" until you compare
  the fingerprint and mark them checked, and sending says when one wasn't
  checked.
- Encrypting the subject also hides the thread it's part of (In-Reply-To,
  References), Reply-To and Keywords.
- S/MIME drafts sync with the server's Drafts, sealed to your certificate.
- Reduce motion's Automatic follows Android's and iOS's settings, and
  notices changes whenever Picacho's window comes to the front.
- Windows builds include OpenSSL, and the Android build script finds Android
  Studio's SDK and NDK by itself.
- Invitations in mail show what, when, where and who above the message, with
  Accept, Maybe and Decline; the organizer is told (iMIP), from the address
  that was invited.
- Settings → Calendar: calendars on a CalDAV server (Fastmail, iCloud,
  Nextcloud, Radicale…). Accepted invitations go in, declined and cancelled
  ones come out, and events can be added, edited and deleted.
- Settings → Contacts: contacts can be added, edited and deleted, on the
  CardDAV server when there is one; what other apps keep on a card stays.
- OpenPGP keys are found automatically: on the address's domain (WKD), on
  keys.openpgp.org, and in Autocrypt headers; signed mail sends yours the
  same way. Settings → Encryption → Find Key looks one up. A key from an
  Autocrypt header, which anyone can forge, never replaces one found on the
  domain or a keyserver, and such keys are limited in size and number. Key
  lookups (WKD) only go to plain domain names, and read at most 1 MB.
- Encrypt the subject too: with OpenPGP, the composer can hide the subject
  inside the encryption (others see "...").
- Drafts to be sent encrypted sync with the server's Drafts, sealed to your
  own OpenPGP key, instead of staying on one device.
- S/MIME: import your certificate (.p12/.pfx), read and check S/MIME mail,
  keep senders' certificates, and sign and encrypt with S/MIME instead of
  OpenPGP. A sender's certificate is kept only for the address its message
  is from, and a self-signed one never replaces one already kept.
- Accessibility: menus are menus to screen readers and take the keyboard
  when they open; contacts, events, invitations, keys and certificates are
  named. Settings → General → Reduce motion follows the system's setting (or
  yours): nothing slides or fades, and spinners stand still.
- Settings → Encryption: OpenPGP for every account. Import your key and
  others' public keys (armored `.asc` files from GnuPG, Thunderbird,
  Proton…); they're kept in the system keychain. Mail encrypted to you
  (PGP/MIME) opens when read and stays encrypted on disk; signatures are
  checked, and the message's details say who signed it, or that it was
  changed. The composer's Sign and Encrypt buttons sign with your key and
  encrypt to each recipient's and yours. Drafts to be sent encrypted aren't
  uploaded to the server.
- Settings → Contacts: address books read from a CardDAV server (Fastmail,
  iCloud, Nextcloud, Radicale…), and vCard files imported and exported. The
  composer suggests these people first, then people from your mail.
- A mailbox's menu has Export as Mbox… (all its messages in one mbox file,
  for other mail apps or a backup) and Import Messages… (`.mbox` files and
  `.eml` messages, added to it on the server).
- Screen readers: buttons, links, switches, choices, settings pages, folders
  (with unread counts) and messages (unread, sender, subject, date, preview)
  say what they are and whether they're on or selected, and the sidebar,
  message list, reader and composer are named regions. Tab and Shift-Tab
  move between controls, with a visible focus ring.
- The Summary's Receipts page shows what each receipt lists, under Details:
  its items, subtotal, shipping, fees, tip, taxes and discounts, and its
  total. They're read from the email's text or the sender's markup. Receipts
  can be searched by what they list too.
- Settings → Local AI → Suggest replies: a small model on this computer
  reads received mail and offers a few short replies under it (and in the
  Reply menu on phones and tablets), chosen for what the message says and
  worded in its language, in 37 languages: "Let me check my calendar." for a
  meeting request, "Das passt mir." for a German one. Choosing one starts a
  reply with it written in. Replies you choose are offered more, and
  right-clicking one stops it (Forget, beside the setting, starts over).
  Nothing is offered for mailing lists, no-reply senders, sign-in codes,
  receipts or package updates.
- JMAP: delivery receipts are asked for where the server can (DSN), the away
  reply works on servers that have only JMAP's own (VacationResponse, such
  as Fastmail), mail accounts shared with your sign-in can be added from the
  account's settings (Shared with you), search results show the part of each
  message that matched, and servers that push changes only over a WebSocket
  are followed too. Picacho reads the session again when the server says it
  changed, and keeps to its request limits.
- Settings → Sending → Let the server send scheduled messages: a message
  sent later goes to the server at once, which holds it and sends it at its
  time even with Picacho closed (SMTP FUTURERELEASE, JMAP HOLDUNTIL).
- Outgoing servers: TLS from the start on any port (not only 465), chosen in
  setup and for sending addresses' own servers, and found by
  autoconfiguration; relays that take mail without signing in work too.
- IMAP: Only subscribed folders (account settings) shows the folders
  subscribed to on the server; other users' and shared folders (NAMESPACE)
  are listed; servers speaking only IMAP4rev2 are understood (with
  Picacho-Patches' imap-proto patch 0005); moved and saved messages show in
  their new folder at once (COPYUID, APPENDUID); folders the listing shows
  unchanged aren't opened to check (LIST-STATUS); and server searches ask
  only for the newest page of results where the server can (PARTIAL).
- IMAP: on servers offering UIDONLY, messages are named only by their UIDs,
  sparing the server its sequence numbers (with Picacho-Patches' imap-proto
  patch 0006, which reads its UIDFETCH replies; until then it stays off).
- Phones and tablets: tapping a link in an email first shows where it goes,
  warns of known tricks (look-alike letters, bare IP addresses, unencrypted
  pages), and offers Go Back, Open Anyway or Always Trust the site. Turn it
  off, or remove trusted sites, in Settings → Reading.
- Desktop: hovering a link in an email shows its address at the bottom left
  of the mail view.
- Phones and tablets: Edit on the Mailboxes screen sorts accounts by
  dragging their handles, in the same order as the desktop's sidebar.
- Pasting copied rich text into a message pastes it as plain text, with a
  “Paste with formatting” button to keep its bold, links and lists instead.
  Turn on Settings → Composing → Paste with formatting to make that the
  default, with “Paste without formatting” offered instead.
- Picacho keeps running in the background when its window closes, checking
  for new mail and notifying you of it, with a tray icon to open it again or
  quit. Turn it off, or show the tray icon while the window is open too, in
  Settings → General. Launching Picacho again opens the running one. In the
  background Picacho is a small process of its own, using a fraction of the
  window's memory.
- Scheduled mail (Send Later) is sent, and snoozed mail comes back to the
  inbox, while Picacho runs in the background (desktop and Android), each
  with a notification.
- Android: new-mail notifications, and checking for mail in the background
  (with an ongoing notification) after Picacho is closed, also after a
  restart. Turn it off in Settings → General.
- Android: signing in to Gmail, Outlook and Pinal opens the provider's page
  over Picacho (a Custom Tab), and its last page brings Picacho back.
- Android: Proton's human verification (its CAPTCHA) shows in Picacho.
- Android: Proton's second factor with a security key, held to the phone
  (NFC) or plugged in (USB), or with a passkey from your password manager
  (Android 14 and later, where it lets Picacho ask).
- Android: attaching files, and choosing an account picture, with the
  system's file picker.
- Android: Back goes back through Picacho's screens (a back swipe drags the
  screen as it goes), and from the first screen home, keeping Picacho where
  it was.

### Changed

- Settings is reorganized: every page groups its settings into titled cards,
  with controls beside their names where they fit and long explanations
  trimmed to a few words. A mailbox's page starts with its picture (Change
  Picture is beside it), then Account, Sync, Sending, Delivery, Storage and
  Filters; Contacts and Calendar show your contacts, events and tasks before
  their server settings.

### Fixed

- Usage notes no longer describe a "Load more" step the message list doesn't
  have.
- Leaving an IMAP folder (to delete it) uses UNSELECT where offered, so
  messages another app marked deleted aren't removed.
- HTML email: a newsletter inside a form shows instead of nothing; content
  that fades in at first shows; wide emails are scaled to fit rather than
  cut off; absolutely positioned content and fixed bars are shown once, in
  place; sliced images in table cells meet without gaps; old attributes
  (centered tables, images aligned left or right, cell background images,
  `<font>` colors and sizes, named `bgcolor`s) apply; a body background
  reaches the edges; short words in narrow cells no longer break letter by
  letter.
- HTML email: blocked images show their alt text, and tracking pixels sized
  in CSS stay invisible. Images load several at a time, and long newsletters
  load all of theirs.
- HTML email in dark colors: an email whose dark styles only swap a logo is
  no longer shown as light text on a white page; dark text on a pastel color
  stays dark; black borders and rules turn light; links are readable; SVG
  images keep their colors.
- HTML email: `#` links and Tab scroll to their target; the email's own
  scrolling boxes scroll; double- and triple-click, shift-click and Ctrl/⌘A
  select text; Chinese, Japanese and Thai words are selected and wrapped as
  words.
- Sign-in in the browser no longer fails when a stray connection reaches
  Picacho's sign-in page before the browser does.
- A message encrypted with OpenPGP in an account other than Pinal Mail no
  longer asks to unlock Pinal Mail: it opens with your own key (Settings →
  Encryption), or says it is encrypted.
- Proton (Direct): a refused sign-in no longer says Proton ended the
  session; it says which step was refused and what Proton answered.
- Phones and tablets: the filter chips over the message list fade out at an
  edge with more chips scrolled past it.
- Tablets: with the list and a message side by side, going back (Back, the
  back button or an edge swipe) only moves the column that changes; closing
  the message no longer slides the whole screen. Opening a message, and the
  next or previous one, likewise moves only the message's column.
- Tablets: in Settings beside its list, choosing a page or going back from
  an alias's reverse aliases moves only the page's column, and a back swipe
  no longer drags the whole screen. Back from reverse aliases returns to
  Forwarding instead of closing Settings.
- Phones and tablets: All Accounts (or an alias's view) names itself under
  the mailbox's name, rather than one of its accounts.
- Tapping a notification opens what it tells of: new mail opens the message
  in its mailbox (taken from the cache, or fetched from Proton, when it
  isn't listed yet; one not synced yet opens once it arrives), mail back
  from snooze the inbox (or the message), a sent or failed scheduled message
  Sent or Drafts. On Android it did nothing; on Linux clicking one now does
  this too while Picacho's window is open. Proton's pushes also fetch the
  message they announce (with its text, where mail is kept offline), so it's
  in the inbox before it's tapped.
- Android: the keyboard shows for text fields, and Paste pastes what other
  apps copied (and Copy reaches them).
- Android: Picacho scrolls and animates at the display's full refresh rate
  (such as 120 Hz) rather than 60, also where the system caps apps it
  doesn't know (ColorOS), and lets the display slow down again when still.
- Android 15 and later: the top of the app no longer runs under the status
  bar, nor the bottom under the navigation bar, and the keyboard no longer
  covers the field being typed in.
- Selecting text in an email starts and ends under the pointer. In columns
  and centered layouts it ran well to the right of it, and in vertically
  centered cells a line away; links there are clicked where they are shown.
- Phones and tablets: text in an email can be selected and copied. A long
  press selects a word, moving the finger before lifting it selects more,
  and lifting it offers Copy, with the link or image pressed.
- Phones: a row swipes only when the pan is clearly sideways, and archives
  or deletes only once it has crossed a good part of the row (not a fixed 88
  points), so a brush on the way to scrolling no longer moves mail.
- Phones: Back from a message opened in search results goes back to the
  results, rather than closing the search under the message and leaving it
  open; Back pressed again while the screen slides away is no longer
  dropped.
- Add Account: Exchange, alone on the last row of services, is as wide as
  the other cards and centered under them, rather than the row's whole
  width. On a phone the sheet no longer scrolls into empty space (an open
  folding phone shows every service without scrolling), and switching
  between Proton Mail's Direct and Bridge sign-ins changes the form in
  place rather than playing the sheet's entrance again.
- Notices (Archived, Undo…) show above open composers, beside them where
  there is room, rather than hidden under them.
- Tasks' Due fields read a due date in this computer's time zone rather
  than the one last chosen for an event, and with Understand dates say
  under the field what the words were read as; so do an event's Starts
  and Ends and a proposed new time. A vacation reply's dates and a custom
  repeat's last day can be written in words too.
- Tablets and open folding phones: the email's controls row shows icons
  beside the list where its labels don't fit, rather than running past the
  reader; Settings opens with its list coming in from the left and the
  page from the right; the list of Settings' pages shows every mailbox
  above About Picacho, rather than cutting the last ones off.
- Long names, addresses and labels end in an ellipsis or wrap within their
  place rather than running past it: the reader's sender (and the message
  window's), conversation cards, label chips and smart replies, the
  message details' signature and security lines, delivery reports, the
  link warning's address, dialog and page titles, the attachments
  browser's mailbox menu, and contact suggestions in a phone's composer.
  Controls that ran off narrow screens wrap or scroll instead: a phone's
  composer tools, Reply/Reply all/Forward under a message, Add Condition
  in rules, and the key type in Encryption.
- Tasks, Calendar and Contacts are redesigned. Tasks shows its filters, lists and
  tags in a rail beside the tasks on a wide window (above them on a narrow
  one or a phone), under a title saying what's shown; a task is added in
  one bar with its due date, clicking a task opens it, and its email and
  Subtask are icons; Task services are behind their own entry rather than
  always at the bottom. Calendar has a toolbar with the period shown,
  Previous/Today/Next, the views and New Event, and its agenda is grouped
  by day with each event's times; the calendar's server, calendars and
  sources are behind the toolbar's gear and in Settings → Calendar, rather
  than listed under the calendar.
  Contacts lists people by first letter with their initials or photo,
  under a search field, and on a wide window opens the one chosen beside
  the list; its address books, server and vCard files are behind the gear
  and in Settings → Contacts.

### Security

- Release builds ignore environment variables that would point sign-in and
  Pinal Mail at other servers.
- A received message's Message-ID, read-receipt address or invitation
  organizer can no longer add headers to the read receipts, replies and
  calendar answers Picacho sends.
- Email images are never loaded from your computer or local network, and an
  email's images can't run Picacho out of memory. Requests to addresses
  strangers chose (email images, one-click unsubscribing, MTA-STS policies,
  key lookups, revocation checks) don't go through a proxy set for the
  system, since a proxy looks names up itself and could reach your local
  network. If your proxy refuses such requests itself, turn on **Proxy
  blocks local network** in Settings → Reading (shown when a proxy is set),
  or set `PICACHO_PROXY_BLOCKS_LOCAL_NETWORK=1` for the whole computer.
- Connections use TLS 1.2 or later.
- Copied sign-in codes are marked sensitive on Android, so they don't show
  in the clipboard preview.
- Mail sent over SMTP has every line ending made CRLF before it is sent, so
  nothing in a forwarded message can end the data early (SMTP smuggling).
- An email whose start looks almost like a DOCTYPE no longer fails to
  render.
- Release builds' signing key is only given to builds that publish, never to
  a pull request's.
- A signed message with no From, or with its From only inside the signed
  part, is no longer shown as signed by its sender; a signed or encrypted
  part without Header Protection can't add headers (From, Reply-To) of its
  own. S/MIME signatures made with MD5 or SHA-1, or under a revoked
  intermediate authority, aren't accepted, and an AES-GCM tag cut short is
  refused on security tokens too.
- Brand logos, Microsoft uploads, Exchange Autodiscover, keyserver
  publishing, account setup and JMAP downloads can't be sent to your
  computer or local network; JMAP sessions, and Fastmail Masked Email's,
  keep your password and token within the server's own domain.
- An email can't run Picacho out of memory with a crafted web font or SVG,
  or load documents through hidden frames, with remote content blocked or
  not.
- With the local database encrypted, widgets leave out what mail says
  (unless **Show mail in widgets while encrypted** is on) and desktop search
  on Linux finds no mail (unless **Answer desktop search while encrypted**
  is on); it also finds none while Picacho is locked. Widget snapshots name
  accounts and workspaces by number when mail is hidden, are readable only
  by you on Windows, and stay out of Time Machine.
- With the app lock on, notifications offer no Archive, Delete or Mark as
  Read; a button pressed on an older one opens Picacho, which acts once
  unlocked. Private keys are forgotten from memory when Picacho locks, and
  removing a long credential removes all of it from the keychain.
- Inside Flatpak, credentials are kept in a keyring file encrypted with a
  key from the Secret portal, rather than in the host's Secret Service;
  those saved by earlier versions move across the first time they're read.
- HTML signatures from a provider are cleaned as the composer cleans pasted
  HTML; obfuscated CSS no longer gets past the composer's filters.
- Android: other apps can no longer crash Picacho with malformed extras;
  saved attachments go through the app's own cache.

### Performance

- Reading a message of thousands of parts no longer takes time growing with
  the square of their number, and at most 4096 parts are looked at.
- Verification results are kept for recently read messages only, and
  pictures in quoted replies are decoded within the same limits as
  attachment previews.
- An open email's thread, and Proton accounts' watches, sleep instead of
  waking several times a second.
- Syncing Proton accounts, marking a mailbox read and emptying a folder no
  longer read every cached message's text; All Mail and Starred read only
  the messages they show.
- Deleting or labelling thousands of chosen messages no longer stalls the
  window.
- Renaming a Proton folder no longer reads every message's text at once;
  listing more of a large IMAP mailbox looks up only its own messages.
- Less memory: the message list keeps only the open message's text, not
  every message read since the mailbox was opened; only the latest 32
  decrypted messages keep their text in memory; previews are at most 400
  characters; a message's raw source isn't kept once another opens; and on
  Linux memory an email or a long list used goes back to the system.
- Counting subscriptions and code mail, and finding parcels and receipts, no
  longer hold every message of an account at once.
- Marking a Proton folder read keeps only the unread messages' ids, not the
  whole folder's listing.
- A message's text is kept apart from its other details, so marking it
  read, listing mail and every sync no longer read or rewrite it (done once
  for an existing cache, at the first start). Syncing Gmail API, Microsoft
  Graph, Exchange, JMAP and Proton accounts compares ids alone.
- Background downloads save several messages at once; attachments are
  counted rather than decoded, and only files whose text is indexed are
  read; large Exchange downloads come in smaller batches.
- The sidebar, Command Palette, label menu, Local AI settings, plain-text
  Find and message windows no longer read the database or the disk on
  every frame, and selecting thousands of messages no longer slows drawing.
- Repeating events from large invitations, calendars with many time zone
  changes, malformed mbox files, heavy-shopping accounts' widgets, the
  Screener with many approved senders and large CalDAV/CardDAV collections
  no longer take time or memory growing with the square of their size.
- KDE Plasma widgets read Picacho's snapshot only when it changed, and find
  it under Flatpak.

## [0.1.0] - 2026-11-16

### Added

- First release for Android (APK, through Picacho's F-Droid repository) and
  Linux (Flatpak, through Picacho's Flatpak repository).
