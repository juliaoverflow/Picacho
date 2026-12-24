# Sync, providers and servers

POP3, IMAP, JMAP, Gmail API, Graph, Exchange, Sieve, push, aliases and diagnostics.

POP3 downloads are identified by stable UIDL values, cached, and deduplicated. Read/star flags and folder moves are local.
Refresh preserves these local changes. Originals remain on the server unless Settings → account → **Remove from the server** says otherwise (After download, after a week, after a month;
Never by default). Only messages whose whole source is saved here are removed, after the download is committed, and the server removes them only when it confirms the session's end (`QUIT`);
a check that ends without that confirmation removes nothing and the next one decides again.
Mail deleted permanently here is remembered so it doesn't download again, and with **Delete on the server too** it is removed from the server at the next check.
Sent messages are saved locally after SMTP acceptance.


- Proton's own aliases (Settings → Forwarding → Add Service → Proton): for a Proton account signed in without Bridge, its hide-my-email aliases (kept in Proton Pass, separate from a SimpleLogin account of your own) are listed and managed without an API key: with the account's own sign-in, or, in builds with a Proton Pass registration, a Pass sign-in of its own when the service is added, in the same steps as signing in to Proton Mail (password, then the account's second factor).
  They work as SimpleLogin's do, reverse aliases included; descriptions and display names are the alias's own, not its Pass item's, and contacts' counts cover the last 14 days.
  The account's own addresses, all but its original one (and the one it signs in with here), are listed with the Pass aliases, marked with their kind (Proton address, your domain, premium, external): they can be turned on and off, named, shown on their own and deleted (where Proton allows it), and sent as directly, since Proton sends from them itself;
  they have no descriptions, pins, mailboxes or reverse aliases. Where Proton lets an address's end-to-end encryption change (an address elsewhere that signs in to Proton, or one at your domain whose mail doesn't reach Proton;
  turning it off needs a paid plan), **Encrypt with PGP** in its menu turns it on and off.
  Pass's aliases have no such switch: their mail is kept encrypted in your Proton mailbox.
  Making the first alias of an account that has never used Pass makes it a vault named Personal.
  An account that protects Pass with an extra password needs it entered there too (kept in the system keychain).
  When Proton ends the Pass session, the service's card says so with **Sign In…** (also **Sign In to Proton Pass…** in its menu): a dialog like signing in to a Proton Mail account again, with the password and extra password, then the account's second factor;
  the new session replaces the old one, which is signed out.
- Fastmail's Masked Email (Settings → Forwarding → Add Service → Fastmail): with an API token made in Fastmail's settings with access to Masked Email, or, without one, through a Fastmail account added to Picacho (its own JMAP sign-in, when that may use Masked Email).
  Masked addresses are listed (deleted ones left out; the site each was made for shown when it has no description), made (Fastmail picks the address;
  the description is yours), turned off and on (mail to a disabled address goes to Trash) and deleted.
  Replies go out through Fastmail as it routes them; Picacho doesn't write new mail as a masked address.
  DuckDuckGo Email Protection (Add Service → DuckDuckGo, with the token from its autofill settings) makes new Duck Addresses;
  its API can't list, turn off or delete them, so those made in Picacho are kept here, with descriptions of your own, and **Forget Address…** only removes one from Picacho.
  iCloud Hide My Email has no API for other apps and isn't offered.
- Send only as aliases (Settings → Forwarding, per service that can send): the mailboxes the service forwards to can't write as themselves.
  New mail and replies start out as an alias (the one a message came to or went out as, else the first pinned or turned-on alias), the From menu leaves those mailboxes out, and sending without an alias is refused.
  Wherever the mailbox's address appears in its received and sent mail (headers, details, body, quotes in replies and forwards), the alias used is shown instead.
  Recipients written to through a SimpleLogin reverse alias (in To and Cc, and in replies and forwards) show as the contact the reverse alias forwards to;
  From on sent mail still shows the alias. Contacts are learned when sending, when an alias's reverse aliases are listed, and, for older mail, fetched once per alias per session when such a message is opened.
- **Sync Diagnostics** (Settings → Developer → Sync Diagnostics, a subtab beside General, Config and Logs): off until **Record Sync Diagnostics** is turned on.
  While it's off nothing is recorded at all (no connection, capability or sync, in the window or the background process, which follows the switch at its next sync), and the subtab shows only the switch;
  turning it off forgets everything recorded. On, it shows one account at a time (chosen at the top), or **Calendars & Contacts**: the calendar and contacts sources that use no mail account (CalDAV, CardDAV, subscribed calendars, LDAP directories), with their servers and syncs (their names hidden in the bundle as `<source-1>`);
  sources that use a mail account (JMAP, Microsoft, Exchange, Google, Proton, Pinal) are that account's.
  **Overview**: its provider, how it signs in (never with what), its last successful sync and last error, and of its recent syncs and sends how many failed, how many in a row, and the typical and slowest sync times.
  **Servers**: each server its settings name (incoming, outgoing, its API, its sending addresses' own outgoing servers) and any other its connections reached (its filters' ManageSieve server, its calendars' and contacts' servers), with how Picacho's last connection to it was secured (TLS version, cipher suite, how long it took, verified or by a certificate exception, a client certificate presented, or why the handshake failed;
  the certificate's subject, issuer, expiry, names and SHA-256), and what it last said it can do: IMAP's CAPABILITY, SMTP's EHLO, POP3's CAPA, ManageSieve's capabilities and Sieve extensions, a JMAP session's capabilities and limits, Exchange's version, a DAV server's compliance classes, each with the RFC that defines it, the sign-in methods it offers and its greeting.
  **Recent syncs**: the last 30 mail syncs, draft syncs, calendar and contacts syncs and sends, with when, what (the folder or source), the protocol or API, how long, how many items, and the error.
  Proton accounts' connections (its API, Drive's storage) are shown as the bridge sees them: the version, cipher suite and certificate, **Certificate verified and pinned** where Proton's pins apply, without a handshake time.
  **Security checks** (**Run Checks**, never by itself): a TLS handshake to each server (STARTTLS where the account uses it) showing the version, cipher suite and chain, what's wrong with it and whether Picacho accepts it, and its DANE records (`_<port>._tcp.<host>`, validated with DNSSEC and matched against the chain);
  then the email domain as other servers deliver to it: its MX records (signed or not), its MTA-STS policy (mode, `mx` patterns, `max_age`, and MX hosts it doesn't name), its TLS-RPT addresses, and DANE for its MX hosts;
  and who may send as it: SPF, DKIM keys, DMARC, its BIMI record and mark certificate, the key its Web Key Directory serves for the account's address, and which authorities may issue S/MIME certificates for its addresses (CAA `issuemail`) (as **Domain health** on the account's page).
  **DNSBL** warns where a DNS blocklist (Spamhaus ZEN and DBL, SpamCop, PSBL; RFC 5782) names the domain, its MX hosts' addresses or the account's outgoing servers' addresses, with the list's reason, since receivers that use it refuse or junk that mail.
  Where a name can't be looked up, or fails DNSSEC, the page adds what your DNS server says about it (Extended DNS Errors, RFC 8914): blocked, filtered, an expired signature, its own words. Unless DNS is encrypted, anyone on the network could have written that, so it changes no result.
  Each list's test entries are asked first: a list that doesn't answer them rightly through your DNS server (Spamhaus refuses public resolvers) is named as not checked rather than counted as clean, and private addresses are never asked about.
  DMARC is checked as DMARCbis (RFC 9989) has it: the policy found by its DNS tree walk, test mode (`t=y`) not counted as enforcing, and a `pct=` pointed out as no longer part of DMARC.
  Only what that takes is sent: no password, no mail. **Export Redacted Diagnostic Bundle** saves a ZIP (`picacho-diagnostics-<date>.zip`, readable by you alone) with every account's part of the page, this session's checks and Picacho's own lines from the end of its logs, as `diagnostics.json`, `summary.txt` and `README.txt`: passwords, tokens, keys, cookies and anything that looks like one are scrubbed, your addresses, user names and names become `<account-1>`, `<user-1>`, `<name-1>`, other addresses keep only their domain, IP addresses but your servers' become `<ip>`, folders' names `<folder-1>`, and there is no mail in it.
  **Copy Summary** copies the account's part, scrubbed the same way. What's recorded is the last 50 syncs and sends of each account (and its last 10 failures) and what its connections heard of each server, kept in the database (so the background process's are shown too, and it's encrypted with the database), never synced, and removed with the account;
  **Clear** forgets it all.
- **Developer Settings** (Settings → Developer, the last of Settings' pages), in subtabs: General, Config, Logs and Sync Diagnostics (above).
  **Logs**: the last 40 lines of `picacho.log` and `background.log`, read on opening it, with **Refresh** and **Open** for the logs folder.
  **General**: **Diagnostics**: **Copy** puts a summary for bug reports on the clipboard (version, channel, debug or release, platform, features, the phone preview, and where each Config value comes from, never the values, addresses or folders).
  **Data Locations**: the data, settings, window state, cache, models, logs and other profiles' folders, each with **Open** (not on phones), and the keychain service name.
  **Phone Layout Preview** (desktops): shows the phone presentation in a phone-sized window from the next launch, with the room left above and below in points;
  each choice wins over `PICACHO_MOBILE`, `PICACHO_MOBILE_TOP` and `PICACHO_MOBILE_BOTTOM`, which stay the defaults, and is this computer's (not backed up).
  **Config**, its own subtab: the values builds otherwise compile in from `.env` (see `.env.example`): the Google, Microsoft and Fastmail sign-in registrations, Pinal's accounts server, client, mail domains and servers, Proton's app registrations (mail, push, Pass), the Firebase project for Proton's push notifications, the DeepL and LibreTranslate keys and server, and where Local AI models are downloaded from (`PICACHO_MODELS_URL`, still checked against the published files) or installed from (`PICACHO_LOCAL_MODELS`), and where Sillymoji is read from until it is released (`PICACHO_LOCAL_FONTS`).
  Each field starts with the build's value (or the environment's, where Picacho reads it: always for the translation keys and models, in development builds only for the rest, never for Proton's registrations);
  **Save** keeps what differs, which is then used instead (saved empty, the value is turned off), and **Use Default** goes back to the build's.
  What's saved is kept in the system keychain, one entry per profile; the database holds only which entry and a digest of what Picacho wrote, and neither is backed up.
  If the entry is changed or removed outside Picacho, Picacho warns when it starts and on the Config subtab (which Developer then opens on), uses the defaults meanwhile, and offers **Use These Values** or **Discard**.
  New sign-ins and requests use what's saved right away; accounts already added keep the registration they signed in with.
- SMTP delivery; failed sends retain the draft. Where the server offers them, the sender and recipients go in one round trip (`PIPELINING`) and the message goes as is in `BDAT` chunks (`CHUNKING`).
- A sign-in name for servers that don't use the email address (Settings → account → Sign-in, or when entering server settings by hand), used for IMAP, POP3 and SMTP.
- **Act as** (IMAP and POP3 accounts, Settings → account): a shared or delegated mailbox your sign-in may use.
  Picacho signs in to the incoming, outgoing and filter servers as you, naming that mailbox as the one to act as (SASL's authorization identity), and only with sign-in methods that can carry it (SCRAM, PLAIN, a client certificate, Kerberos, OAUTHBEARER).
  A server offering none of them is refused with nothing sent. Leave it empty for your own mailbox.
- **DANE**: where a server's DANE records (TLSA) are signed with DNSSEC, IMAP, POP3, SMTP, filter (ManageSieve) and directory (LDAP) connections, and JMAP, Exchange, CalDAV and CardDAV connections to the account's servers, must show a certificate they name, or they are refused;
  records that fail DNSSEC refuse the connection. A server whose name is a signed CNAME is held to the records where the CNAME leads.
  A self-signed server publishing its own key (DANE-EE) connects without a certificate exception (a web server only while Settings → Network → Certificates has some exception).
  Servers without signed records are checked as before. Not with Tor, where Picacho looks no names up itself.
- Storage use and limit for IMAP mailboxes whose server has quotas (Settings → account → Storage).
- Server read/star flags and atomic IMAP moves where the server supports `MOVE`; elsewhere, a copy and removal of just the moved messages (`UID EXPUNGE`).
- New inbox mail shows as it arrives on servers with IMAP `IDLE`; scheduled checks continue as before.
- POP3 drafts stay on this device. IMAP drafts sync as described above; drafts written elsewhere open with their text, recipients, attachments and HTML formatting: fonts, colors, alignment, tables and the other app's styles are kept and sent as they were, and its pictures by Content-ID show in the text.
  Scripts, forms and frames are left out. Table columns show the widths the table's cells give (in percent or pixels;
  the rest share what's left), and widths set while editing are written on every cell of their column.
- IMAP moves use `MOVE` where offered; otherwise a copy and `UID EXPUNGE` of just those messages, or, without UIDPLUS, a plain `EXPUNGE` only when no other message there is marked deleted. The app never expunges unrelated messages.
- **Use the Gmail API** and **Use Microsoft Graph**, chosen when adding a Gmail or Outlook account (before the browser): the account reaches its mailbox through the provider's own API instead of IMAP and SMTP, and never connects over IMAP.
  For Microsoft 365 organizations that turn IMAP off it is the only way in. Mail is listed, read (as MIME), flagged, labeled, moved, searched (with the provider's own search), deleted and sent through the API;
  drafts stay in step with the server's, offline changes are sent once back online, and snoozed mail waits in Picacho/Snoozed (a label at Gmail).
  At Gmail, a message is one row in the mailbox its labels put it in (Inbox, Trash, Spam or Drafts;
  else under the first of your labels, which act as folders; else Sent; else Archive), your other labels are its labels, and changes made elsewhere are read from Gmail's history.
  At Microsoft, folders nest as in Outlook, categories are labels, Flagged is Starred, and replied and forwarded show as Outlook marks them.
  Settings → account → Filters edits Gmail's filters or Outlook's inbox rules (several tests and actions each, as each service can say them: Gmail's tests all match, or one of a group;
  Outlook's all match, or one of several values of one kind; those set elsewhere that Picacho can't say are kept as they are and counted) and the away reply.
  With Microsoft Graph, Calendar and Contacts in Settings offer the account: Exchange's calendars (a repeating event is one series with its rule, its occurrences changed on their own and those cancelled;
  changing or deleting one occurrence changes just that one at Exchange; Exchange sends invitations itself, and invitations answered from mail are answered in the calendar too), its contacts, and the people search (**Search the Server** in Contacts), which for work and school accounts covers the organization's directory.
  New mail is noticed within half a minute: neither provider's push reaches a desktop app, so Picacho asks whether the mailbox changed (one small request).
  With **Let the server send scheduled messages**, Exchange holds scheduled mail and sends it at its time with Picacho closed (deferred delivery);
  Gmail's API has no such thing. Imported mail and copies of mail sent as another address through its own server arrive at Microsoft as mail, made from their parts (signed or encrypted mail keeps its form only as MIME, which Microsoft keeps as a draft).
  Sending through Microsoft takes messages up to 4 MB in one request; larger ones go as a draft whose files upload in pieces.
  Signed or encrypted mail that large goes as inline PGP (each file protected on its own) where it is plain text with OpenPGP, and is otherwise refused, saying so.
  Not available through the APIs: the server's quota, and sharing folders (ACL). **Use the Gmail API** / **Use Microsoft Graph** in an existing account's Settings switches it either way: it signs in again in the browser and reads the account's mail again;
  drafts are kept.
- **Exchange Server** (in the setup's list): an organization's own Exchange (2010 SP2 and later) through Exchange Web Services, for those whose IMAP is off or who want their Exchange calendars and contacts.
  Sign in with the address and password (and the sign-in name, `DOMAIN\name`, where it isn't the address), with Kerberos, or, where the organization set up hybrid modern authentication, with **Sign in with your organization**: Microsoft Entra signs you in in the browser (its sign-in service is `https://login.microsoftonline.com/<tenant>/v2.0`;
  enter the Exchange server too, as the sign-in is for it); Picacho signs in with NTLMv2 (never the older, crackable answers), or Basic over TLS where that is all the server takes.
  The server is found by Autodiscover from the address, or typed (a server name, or the whole `https://…/EWS/Exchange.asmx`).
  Everything the Gmail API and Microsoft Graph accounts do works here too: mail, folders, categories as labels, flags, replied and forwarded marks, search (Exchange's own), drafts in step, sending (Bcc named for Exchange), scheduled mail held by Exchange, snoozing, undoing moves, imports and sent copies as delivered mail, inbox rules and Out of Office in Settings → Filters, new mail noticed as it arrives (Exchange's streaming notifications;
  every half minute where those don't get through), the space the mail takes in the account's Settings.
  Calendar and Contacts in Settings offer the account: Exchange's calendars (read as iCalendar, repeating events with their changed occurrences;
  Exchange sends invitations itself, and invitations answered from mail are answered in the calendar too), when people are busy (Exchange's availability), its contacts, and the organization's directory for finding people.
  An item's id changes when it moves at Exchange, so a moved message's row takes its new id.
  Changing an Exchange event saves it anew (Exchange takes events only as a whole), so guests receive it as an update;
  the earlier copy goes only once the new one is saved. Servers requiring Extended Protection for Authentication are signed in to, as the sign-in is bound to the TLS connection.
  A server with Exchange ActiveSync and no EWS (EWS turned off, or a server that speaks only ActiveSync) is reached through ActiveSync instead: setup tries it on its own when EWS isn't there, or type its address (`https://…/Microsoft-Server-ActiveSync`) as the server.
  Picacho shows up as a mobile device named Picacho in the account's list of devices (Outlook on the web → Settings → Mobile devices), and accepts the organization's device policy where it's asked to;
  a policy that requires a device password or encryption is answered as partly applied, since Picacho doesn't enforce those, and the organization may refuse it.
  Picacho never erases anything when asked to wipe the device; it stops syncing the account and says so.
  Through ActiveSync, mail, folders, read and flagged marks, categories as labels, moves, deleting, emptying Deleted Items and sending (the server keeps the copy in Sent Items) work as above, and new mail is heard of at once (Ping).
  Pins, the replied and forwarded marks Picacho sets, and drafts stay on this device;
  server search, filters and Out of Office, scheduled sending held by the server, shared mailboxes, imports, and calendars, contacts and tasks aren't available.
- Gmail/Outlook save their own sent mail, except mail sent as another address through another server.
  For custom IMAP, and for those addresses, the app appends a sent copy (within the server's `APPENDLIMIT`).
  If that fails, the "Message sent" notice says so, and the accepted message is not reported as unsent.
  The copy is kept on this computer and saved with later mail checks (before drafts are synced), oldest first.
  It isn't saved twice: the Sent folder is first searched for its Message-ID. A copy that is too large for the server isn't kept, and one that still can't be saved after two weeks is dropped.
  The "Message sent" notice also says when delivery receipts were asked for and the server can't send them.
- Replies and forwards mark their original `\Answered` / `$Forwarded`; moving mail into or out of Spam sets `$Junk` / `$NotJunk` where the server keeps keywords;
  read receipts can be sent or declined (`$MDNSent`). Changes made offline are queued and sent first with the next connection, however long that takes: marks, stars, labels and moves;
  folders made, renamed, moved, subscribed to and deleted; mail deleted for good and Trash or Spam emptied (just the messages shown);
  server filters and the away reply; and in Calendar and Contacts, events, tasks and contacts saved or deleted.
  They show at once. An event or contact changed elsewhere meanwhile isn't overwritten, and a folder deleted offline is kept if mail arrived in it since;
  what a server refused is listed in the account's (or Calendar's, or Contacts') Settings with **Dismiss**, beside how many changes are still waiting.
  A message sent offline (or while its server is down) waits in the **Outbox** instead of coming back to its composer: it is sent as soon as a connection lets it (at once when one of the account's checks gets through;
  otherwise tried again after a minute, then less often, up to every 15 minutes), by the window or by Picacho in the background.
  The sidebar's **Outbox** line (on a phone, a row atop the mailboxes; also in the command palette) opens the list: each message says how long it has waited, how often it was tried and why it didn't go, with **Send Now**, **Edit** (not sent while open;
  sending it again from the composer puts it back if still offline), **Move to Drafts** and **Delete**.
  One the server refuses (an address it won't take, a message too large) stays there marked **Not sent**, with the reason and **Try Again**;
  a notification says so when Picacho runs in the background.
- Server filters and vacation replies (ManageSieve, port 4190, STARTTLS) are in Settings → account → Filters & vacation, for IMAP servers that offer it, and for JMAP servers with JMAP for Sieve Scripts.
  A filter has one or more tests (**Add Test**), all matching (`allof`) or any one (`anyof`): sender, recipients, Cc or Bcc alone, subject, mailing list, text, a header, the address it was delivered to, larger or smaller than so many KB, or attachments (Sieve's `mime` extension);
  and one or more actions (**Add Action**) run in order. Another app's filters with several tests and actions are read and can be taken over too.
  Where the server has `processcalendar` (RFC 9671), **Add to calendar** has the server put the invitations, updates and cancellations a message carries on your calendar itself, optionally **Only update events already there**, **Events without invitations too** and **Remove cancelled events**;
  one filter at most can do it, and not beside one that refuses mail. Use it only for senders you trust.
  Where the server has `extlists` (RFC 6134), as Proton does, a filter on From, To, Cc, Bcc or the delivered-to address can test for **address book**: whether the address is (or, with **doesn't**, isn't) in the address book the mail server keeps for the account, which may differ from Picacho's contacts.
  Where the server can notify by mail (`enotify`, RFC 5436), **Notify** has it send another address, such as a phone's, a short email for each message, with a subject you write or the message's own; the message is kept as usual.
  Where the server has `snooze`, **Snooze** keeps mail in Snoozed until a time of day, on the weekdays you choose (any day without one), in this computer's time zone; with **Move to folder** too, it comes back to that folder rather than the inbox.
  Where the server has `redirect-dsn` (RFC 6009), **Send on** can go with **No failure notices**: if mail can't be delivered to the address, nobody is told.
  Where the server has `mailboxid` (RFC 9042), filters (and the away reply's copy) name their folders by the server's permanent id as well as by name, so a folder renamed elsewhere still gets the mail, and the filter shows its new name next time.
  For what the rules can't say (variables, other notifications, spam scores, `editheader` and the server's other extensions), **Write filters as: Script** edits Picacho's script as Sieve by hand, starting from the Sieve its rules make (or, with **Start from “…”**, from the other app's active script as it is).
  Picacho checks its grammar, `require` coming first, `elsif`/`else` after an `if`, that each extension it requires is one the server lists, and that each it uses is in `require` or found by an `ihave` test (RFC 5463), naming the line of what's wrong, before anything is uploaded;
  **Check Script** then has the server check it without saving (CHECKSCRIPT, or JMAP's SieveScript/validate), and Save shows any warnings the server gave.
  The script keeps its lines (the marker that it was written by hand is its last line), so the line numbers in the server's errors are the editor's.
  Scripts are up to 512 KB and can't hold control characters other than tabs. Switching back to **Rules** reads the script as rules;
  where parts can't be shown as rules, it says how many would be lost first. A script with nothing but comments turns Picacho's filters off.
  Gmail's filters, Outlook's inbox rules and a JMAP server with only an away reply aren't Sieve, so they have no Script.
- JMAP servers (Fastmail, Stalwart, Cyrus, Apache James…): Fastmail is in the service list, and signs in in the browser (in builds with Picacho's Fastmail registration) or with an API token.
  For others, **Use another provider** finds the JMAP server from the address where the domain publishes an `_jmap._tcp` SRV record or answers at `/.well-known/jmap`.
  Otherwise, **Server settings** → **JMAP** takes the server by hand. **Sign in with the browser instead** uses the server's own sign-in page, or that of the identity provider it names (Picacho Server with single sign-on, for example), where that lets apps register.
  Where it doesn't, ask your administrator to register Picacho there (a public client, PKCE, redirect `http://127.0.0.1/callback` on any port) and enter its **Client ID** first.
  Reading, sending, drafts, folders, labels (keywords), server search, snooze, quota, filters and vacation replies (JMAP for Sieve Scripts, where offered) and push all go through that one server.
  Where the server offers JMAP over WebSocket, requests go over a WebSocket kept open instead of one HTTP request each;
  if it fails, they go over HTTP for a while. A JMAP server with calendars, contacts or tasks and no mail for you can be added the same way: it shows no folders or messages, and serves as the source for Settings → Calendar and Settings → Contacts.
  Signing in with the browser asks only for what the server lists among its scopes: mail, sending, filters, calendars, contacts, tasks, sharing, quotas, away replies, read receipts, blobs, S/MIME checks, the WebSocket and Fastmail's Masked Email.
- More of what JMAP servers do: a server search marks the words found in each result's subject and preview;
  Settings → account → Addresses on the server → **Edit** changes an address's name, Reply-To, Bcc and signatures on the server;
  **Delivery** on a sent message says who received it and who read it; a server that snoozes mail itself brings snoozed mail back at its time even while Picacho isn't running;
  where the server keeps files, an attachment's **Keep on Server** puts it in a Mail Attachments folder there (and copies its web link, where the server has one), and the composer's **Attach from Server Files** attaches one of the server's newest files;
  and where a server has Sieve filters and an away reply of its own set by another app, Filters & vacation shows that reply (**Edit Here** moves it into Picacho's, turned off on the server once saved;
  **Turn Off** stops it). An away reply's formatted version, set by another app, shows under its text as **Formatted version**: edit it and it's sent as written;
  change only the text and it's made again from the text; empty it to send the text only.
  A dated away reply taken in where the server's filters can't tell dates stays the server's own.
  Servers that take one method a request, lack download or upload addresses, or take requests as REST calls (the JMAP Essential and REST drafts) work too, more slowly.
- **Switch to JMAP** (Settings → account → Storage, for IMAP accounts whose server names a JMAP server for the same mailbox, RFC 9698): the account moves to that JMAP server, keeping its settings, rules and signatures and signing in the same way.
  Its mail is read again over JMAP; favorites, virtual folders, cleanup rules and snoozed mail follow its folders to their JMAP names.
  Only a JMAP server in the IMAP server's own domain is used, since the password goes there;
  changes made offline must reach the IMAP server first.
- New mail is pushed with IMAP `IDLE` (one extra connection per account, renewed every nine minutes;
  with NOTIFY it covers every mailbox, otherwise the open folder gets an IDLE connection of its own) and also found by polling on each mailbox's schedule, while Picacho is open or running in the background once its windows close (a small process with a tray icon on desktops, a foreground service on Android).
  POP3 has no push.
