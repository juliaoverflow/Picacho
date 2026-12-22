# Settings, privacy and network

The General, Privacy and Network pages, error display and window sizes. Settings an organization's policy sets are marked in place and can't be changed; see [Managed deployment](managed.md).

**Settings** (⌘, on macOS, Ctrl+, elsewhere) has a General page, an **Appearance** page for light, dark, or automatic appearance, the theme, the accent color, motion and contrast in emails, a global **Reading** page for HTML rendering and remote-content defaults, and a page per mailbox for:


- **Keep mail from**: 2 weeks, 1 month, 3 months, 1 year, or all mail. Older mail stays on the server and leaves the local cache at the next sync. (IMAP accounts.)
- **Check for new mail**: every 1, 5, 15, 30, or 60 minutes, or manually.
- **Notifications**: a system notification for new inbox mail while Picacho is in the background, and (on computers) its **Notification sound**, the default one unless the account is given its own.

**Search Settings**, the field above the list of pages (on a phone, above Settings' list), finds settings by what they're called and what they say, and anything else a page shows (buttons, choices such as **Tor** or **Dropbox**, notes), on every page, each mailbox's page and Developer's subtabs, and pages by their names: type a few words, in any order, upper or lower case, with or without accents, and the results take the page's place, best first, each with its page, section and the setting it's by.
Choosing one (or pressing Return for the first) opens its page with the setting tinted (and the button or link found ringed) and scrolled into view;
Escape empties the field. A setting that shows only once another is turned on or chosen (**Sensitivity** under the junk filter, a manual proxy's **Server**) is found too, marked **Under** that setting;
opening it marks that setting and says what to change. Settings that don't apply here (another platform's, another kind of account's) aren't found.

General's **Background** section:


- **Keep running in the background** (on by default): closing Picacho's last window leaves it running, without the window, checking every mailbox's inbox on its schedule (and with IDLE or Proton's events) and notifying of new mail.
  Scheduled mail (Send Later) is sent when due, snoozed mail comes back to the inbox, and sent mail nobody replied to in time is recalled (follow-up reminders), each with a notification;
  a scheduled message that can't be sent stays in Drafts saying why, as with the window open.
  A tray icon shows meanwhile (in KDE's or the AppIndicator extension's tray on Linux, the notification area on Windows, the menu bar on macOS);
  its tooltip says how much unread inbox mail there is, and its menu switches workspaces, opens Picacho again or quits it, as **Quit Picacho** (⌘Q, Ctrl+Q) does from the window.
  Launching Picacho again, or clicking its Dock icon, opens the window. Turned off, closing the last window quits.
- **Show tray icon while open**: shows the tray icon while a window is open too.
- **Unread count on app icon** (on by default; not on Android, whose launchers count notifications): how much unread inbox mail there is, in the accounts the workspace on shows, on Picacho's Dock icon (macOS), its taskbar button (Windows, an overlay at the icon's corner: up to 99, then 99+), its Home Screen icon (iOS, where Settings → Notifications → Picacho allows badges;
  instant notifications update it while Picacho isn't running), or its icon in docks and task managers that show counts (Linux and BSD: KDE Plasma, Dash to Dock, Ubuntu's dock and others, through the Unity launcher API).
  It follows the count while Picacho runs in the background too, on iOS and Linux.
- On Android, **Check for mail in the background** (on by default) keeps checking after Picacho is closed (swiped away from Recents) and after the phone restarts, with an ongoing notification whose **Stop** ends it until Picacho is opened again.
- On iOS, **Check for mail in the background** (on by default) asks iOS to wake Picacho from time to time while it isn't open: each time, it checks each inbox that's checked on a schedule once, announces new mail, sends scheduled mail and brings back snoozed mail.
  iOS decides how often (by how you use Picacho) and does it only while Background App Refresh is on for Picacho in iOS's Settings;
  mail isn't pushed the moment it arrives, as it is while Picacho is open.
- On iOS, **Instant notifications** (on by default where a push relay is set) announce new mail as it arrives, for JMAP accounts (Fastmail, Stalwart and others), Microsoft 365 and Outlook accounts read through Microsoft's API, Gmail accounts read through Gmail's API, Proton Mail accounts with Push notifications on (where the relay takes Proton's pushes), and Tuta Mail accounts (where the relay takes Tuta's), whether Picacho is open or not: the server pushes to a Picacho push relay that you or whoever built your copy hosts (`relay/`;
  Pinal doesn't run one, so it's offered only once the build or Settings → Developer → Config names a relay), which passes it on through Apple's push service, and Picacho checks the account in the moment iOS gives it and announces what arrived, as it would itself: the sender and subject (or only how many, with **Hide mail outside Picacho**), with the same buttons, after blocked senders, muted conversations, rules, the junk filter, the Screener, VIPs and quiet hours.
  A push that brought nothing new (mail filed away by a rule, a change made on another device) shows nothing.
  The relay and Apple see that a push arrived, not what it says: a JMAP server's is encrypted to keys that never leave the device, and of Microsoft's and Gmail's notifications nothing is passed on but that the account has news (for Gmail, the relay learns the account's address, which Gmail's notifications name;
  for Tuta, it follows Tuta's notification stream for a push identifier Picacho registers with your Tuta account, listed in Tuta's settings as Picacho, and learns when mail arrives, not what it is).
  Turning it off removes the accounts' subscriptions from their servers. It isn't offered while the local database is encrypted.
  IMAP and other accounts keep checking in the background as above.
- On Windows and macOS, **Instant notifications** (Settings → General, on by default once a push relay and its Firebase project are set: Settings → Developer → Config → Push relay) announce new mail in JMAP, Microsoft 365, Outlook and Gmail accounts as it arrives: their servers push to your relay, which passes it on over one Firebase Cloud Messaging connection Picacho keeps for every account, rather than a connection (or a question every half minute) for each.
  On Linux, the same relay carries Microsoft 365, Outlook, Gmail and Tuta accounts' pushes to the desktop's UnifiedPush distributor (or, without one, over the relay's FCM), and on Android to the distributor app (or FCM while Picacho's mail service runs);
  for Tuta that matters while Picacho isn't running, as it follows Tuta's own event channel while it is.
  Turning it off removes the subscriptions and stops the connection.

**Privacy**:


- **Lock Picacho** asks for a passcode (at least 4 characters) when Picacho opens and when it comes back after being away, that is with none of its windows in front (on a phone, in the background), for the chosen time: immediately, or after 1, 5, 15 or 60 minutes.
  **Unlock with Touch ID / Face ID / Fingerprint or Face** appears on macOS, iOS and Android 10 and later when the device has biometrics set up, and **Unlock with Windows Hello** on Windows 10 and later when Windows Hello is set up (its face, fingerprint or PIN, in a prompt over Picacho's window).
  On Linux, **Unlock with Fingerprint** appears when fprintd has a finger of yours enrolled (also inside Flatpak): the lock screen says when to touch or swipe the reader, which is held only while it asks and given back when Picacho leaves the front;
  three fingers not recognized end the prompt, and after five in a row the reader isn't used again until the passcode is.
  Without a fingerprint, **Unlock with Computer Sign-In** shows the desktop's authentication dialog (polkit) for whatever your sign-in accepts, such as your account's password, where Picacho's polkit action is installed (`packaging/linux/tech.pinal.picacho.policy`, not available in Flatpak);
  it's off until turned on, and isn't offered where the system would allow it without asking.
  Each is turned on for its own kind: if fingerprints are removed, Computer Sign-In stays off until turned on itself.
  The passcode always works too. **Lock Now**, the Picacho menu's **Lock Picacho** and ⌥⌘L (Ctrl+Alt+L) lock at once.
  While locked, the main window shows only the lock screen and message, composer, Settings and widget windows show a cover;
  mail is still checked and announced, and the background process and Android's service never ask.
  After five wrong passcodes each try waits, 30 seconds and then twice as long each time (up to an hour), across restarts.
  Changing the passcode or turning the lock off needs the current passcode. A forgotten passcode can only be cleared by removing Picacho's data directory.
  On phones, with the lock on, the screen is covered whenever Picacho leaves the front, so the app switcher's picture shows no mail;
  Android 13 and later also leave Picacho's picture out of Recents (screenshots still work).
- **Unlock with a security key** (under the app lock, once it is on) sets up FIDO2 security keys (YubiKey, Nitrokey, SoloKey, Token2 and others with the `hmac-secret` extension, which most FIDO2 keys have;
  up to 8) that unlock Picacho: **Add Security Key** asks you to plug one in and touch it twice (entering its PIN if it has one), and is then named (**Rename** names it again;
  **Remove** removes it). The lock screen then offers **Use Security Key**, and on a computer looks for a key as soon as it appears, so plugging one in and touching it unlocks (a search that finds no key within a minute ends quietly;
  the passcode always works). Each key gets a credential of its own for the relying party `picacho:unlock` (not discoverable, so it takes none of the key's passkey slots, and no website can ask for it), and Picacho keeps only that credential's ID and a one-way digest (HKDF) of the secret the key works out for a random salt;
  unlocking asks the key for that secret again and compares. A key with a PIN or a fingerprint verifies its user each time, and is asked the same way it was set up (the key's secret differs with and without verifying), so a key whose PIN is removed, or that is reset, must be set up again.
  Keys are reached over USB on Linux, the BSDs and macOS; on Windows 10 1903 and later through Windows' own security key dialog (which asks for the key's PIN itself, and needs Windows 10 21H2 or Windows 11 for this;
  on older versions the option isn't offered), so there the lock screen waits for **Use Security Key** rather than looking by itself, and directly over USB on older Windows;
  on Android a key is held to the phone (NFC) or plugged in, and on iPhones held to the top of it (not iPads, which have no NFC).
  A key set up on one of these works on the others for the same profile. Inside Flatpak, keys need the `--device=all` permission (Flatseal), as for Proton's security keys.
- **Hide mail outside Picacho** keeps senders, subjects and previews out of notifications (they say how many new messages, for which account) and out of widgets, whose snapshot keeps its rows, counts and dates but not who, what, events' names and places, packages', receipts' and trips' details (where a trip goes, its flights and confirmation codes), or accounts' and workspaces' names and addresses (they are numbered, rows of packages, receipts and trips included).
  With the app lock on, notifications have no Archive, Delete or Mark as Read buttons, and a button pressed on an older notification opens Picacho, which acts once it is unlocked.
  Turning on the app lock or encryption turns it on; it can be turned off again.
- **Show mail in Spotlight** (macOS, iOS), **Show mail in Windows Search** (Windows), **Show mail in phone search** (Android 12 and later) and **Show mail in desktop search** (Linux), off by default, let the system's search find messages by subject, sender, recipients and text (or preview, for mail not downloaded);
  junk and trash stay out, as do attachments and the mail of Proton, Tuta and zero-access Pinal Mail accounts (decrypted only in memory).
  Messages are added in the background, a hundred at a time, and kept up to date as they arrive, change, move or are deleted, also by the background process;
  Settings shows how many are still being added. On macOS and iOS they are Core Spotlight items in Picacho's own index (on macOS it needs the app bundle, not `cargo run`), and choosing one opens the message in Picacho.
  On Linux nothing is copied: GNOME's Activities search and KDE Plasma's KRunner (and the launcher's search) ask Picacho over D-Bus as you type, and it answers from its own full-text index with the subject, sender and date of what matches, while it runs, in a window or in the background.
  KRunner finds Picacho through a plugin file it installs in `~/.local/share/krunner/dbusplugins` (or the Flatpak's);
  GNOME reads its search provider file only from the system's folders, so it needs the Flatpak or a system package.
  On Linux it stays off while the database is encrypted (any program on the session bus could otherwise search it) unless **Answer desktop search while encrypted** is on, and searches get no answer while Picacho is locked (a background process with no window, while the lock is on).
  On Windows, Picacho keeps one small `.eml` file per message (headers and text only) in `%LOCALAPPDATA%\pinal\picacho\data\Search`, readable only by you, and adds that folder to Windows Search's indexed locations;
  Windows indexes it with its own email filter, so messages show up in Start and File Explorer searches by subject, people and words.
  Opening a result opens the message in Picacho when Picacho is the app for `.eml` files (otherwise the file opens in that app).
  Where the Windows Search service is off or won't take the folder, Settings says so, with **Open Indexing Options** to add it by hand.
  On Android 12 and later, **Show mail in phone search** puts each message (subject, people, a preview and up to 16,000 characters of its text) in Picacho's own AppSearch database, of a type the system's search surfaces may show, such as a launcher's search where it reads app content from AppSearch;
  choosing a result opens the message in Picacho. A result carries a key only this install knows, so other apps can't have Picacho open things through it, and turning the setting off removes every message from AppSearch and makes a new key.
  AppSearch keeps a limited number of documents per app: where it runs out of room, older messages make way for newer ones, and Settings says how many didn't fit.
  Android 11 and earlier have no AppSearch, so the setting isn't offered there. It can't be turned on while **Hide mail outside Picacho** is on, nor while the database is encrypted (on macOS, iOS, Windows and Android at all), since those systems keep their index outside it;
  turning either on (or this off) takes all of Picacho's mail back out of the system's search.
- **Encrypt the local database** rewrites the mail cache with SQLCipher (AES-256 pages with HMACs, its write-ahead log too) under a random 256-bit key kept in the system keychain (Keychain, Credential Manager, Secret Service (inside Flatpak, the Secret portal's keyring), or Android Keystore–protected storage), and turned off rewrites it unencrypted and removes the key.
  The keychain entry's name (not the key) is kept beside the database in `mail.sqlite3.keychain`.
  Picacho opens the database without asking, so this protects the files at rest (a copied disk or backup), not a running, unlocked session;
  use the app lock with it. If the key is lost, the database can't be read. Picacho then opens a window saying so instead of the mail window, with **Try Again** (for a keychain that was locked or refused), **Quit**, and, when the key is gone or wrong, **Start Over**, which moves the database aside as `mail.sqlite3.unreadable-<time>` (with the name of its key beside it;
  nothing is deleted, and with its key back it could be put back) and starts with an empty one: accounts are added again and mail on their servers downloads again, while local-only drafts and POP mail removed from the server stay in the old file.
  Settings (`settings.json`) and the window's layout (`state.json`) are kept in files of their own, so Start Over keeps them;
  they hold only choices (theme, language, toggles, pane widths), nothing written or sent, and are outside the encryption.
  Widget snapshots (`widget-snapshot.json`) stay outside the encrypted database, so while it is encrypted they are redacted as with **Hide mail outside Picacho** (accounts and workspaces by number), unless **Show mail in widgets while encrypted** is on;
  opened-attachment copies are kept a day rather than a month, and pages freed before encryption on the disk itself stay outside it.
- **Require a security key to open Picacho** (while the database is encrypted) keeps the database's key only wrapped by security keys rather than in the system keychain, for devices whose keychain opens with the session (or that have no fingerprint reader to guard the app lock).
  **Add Security Key** sets one up as the app lock does (its own credential); the database's key is then encrypted (AES-256-GCM, under a key derived with HKDF-SHA-256 from what the security key works out for the file's salt with `hmac-secret`) and kept beside the database in `mail.sqlite3.securitykeys`, one entry per key (up to 8), and once that file is written and read back, the keychain's copy is removed.
  From then on Picacho opens with a window asking for one of those keys (**Use Security Key**, which a computer starts by itself: plug one in and touch it, entering its PIN if asked;
  a phone waits for the button, then for the key held to it); a key that unwraps the key opens Picacho, and the app lock, which would ask for the same touch again, starts unlocked.
  Picacho can't check mail in the background (the background process started at sign-in, Android's service after the phone restarts, instant notifications) until it has been opened and unlocked this way, and says so in a notification when it would have;
  once unlocked, it checks in the background as usual until it quits (on Android, until Android ends its process).
  Without any of the keys the database can't be read: set up a spare. **Add Another Key** adds one (each is named as it is added;
  **Rename** names it again), and **Remove** removes one without asking for it; removing the last puts the database's key back in the system keychain first.
  Turning encryption off removes them all. Start Over (when no key is at hand) moves the file aside with the database.
- **Programs on This Computer** (computers) chooses what programs running as you, such as scripts and AI agents using the `picacho` command line, may ask: a tier (**Nothing**, **Counts and senders**, **Read mail**, **Read and draft**, **Read, draft and calendars**, which adds and completes tasks too;
  those the organization's policy allows), the accounts they see, the folders kept from them (**Choose Folders**), the hidden folders they may use for files anyway (**Hidden folders programs may use**), and **Hide sign-in codes from programs** and **Hide passwords and keys from programs** (both on unless turned off).
  Programs get nothing about mail until you choose a tier here (**Nothing** is chosen to start).
  **Pause Agent Access**, at the top, stops programs and AI agents getting anything about mail at once, whatever the tier, until it's turned off;
  the choices below it are kept meanwhile, and programs can still lock Picacho. See [the command line](cli-mcp.md#what-programs-may-ask).
- **Agent Activity** (computers) lists what programs and AI agents asked Picacho on this computer, newest first: when, the command (with whether the command line or an MCP server asked), the account it named (**All accounts** when none), the profile, and how it ended (**Answered**, **Partly done**, **Checked, not done** for a dry run, **Not done: you didn't allow it** for a risky change you declined when an AI agent asked you, **Not done: needed your confirmation** for one an agent couldn't ask you about under `picacho mcp --require-confirmation`, or why it was refused or failed).
  An agent watching a resource for changes isn't listed for each look, as a look tells it only whether something changed;
  reading it again is listed. It never records what was searched for, a message's subject, text or recipients, or files attached.
  The newest 1,000 requests are kept in Picacho's database (encrypted with it, never synced);
  **Refresh** reads it again, **Show More** shows more of it, and **Clear Log** forgets it.
  Requests Picacho turned away before answering (unreadable, too many at once, cancelled before they started) are listed too, as **Unreadable request** where it couldn't tell what was asked.
  A profile renamed since is shown by its new name. Unread counts the command line answers while Picacho isn't running are noted in a small file beside the database (readable only by you) and join the log the next time Picacho opens.

**Network** chooses the proxy connections go through:


- **System** (the default): web requests use the system's proxy (`HTTP_PROXY`, `HTTPS_PROXY` and `NO_PROXY`, or macOS's and Windows' settings); mail servers use `ALL_PROXY`, the variable for every protocol, when it's set.
- **No proxy**: every server directly, whatever the system says.
- **Manual**: an HTTP proxy (mail goes through it with `CONNECT`, which the proxy must allow to the mail ports) or a SOCKS5 proxy, with an optional user name and password (kept in the system keychain), **Look up names through the proxy** (SOCKS5;
  on by default), and **Connect directly to**: servers that don't go through it, as `NO_PROXY` lists them (names cover their subdomains;
  addresses and ranges such as `10.0.0.0/8`; `<local>` for names without a dot).
- **Tor**: Tor's SOCKS port on this computer (9050 for the Tor service, 9150 for Tor Browser).
  Every connection goes through it, names are looked up by Tor, each server gets a circuit of its own (stream isolation), and nothing goes around it: if Tor isn't running, nothing connects.
  Picacho then makes no DNS lookups of its own, so senders' DKIM, SPF and DMARC records and servers' DANE records aren't checked, and Kerberos sign-in (whose realm's servers the system's Kerberos contacts itself) doesn't connect.
  Proton Mail accounts connect through Tor too (their API, Drive and Pass requests), but don't take push notifications, which arrive over Firebase's own connection (Picacho checks for new mail instead);
  Proton's human verification is shown through Tor where the system's webview can take a proxy (Linux and Windows), and otherwise not at all.
  With a manual proxy or a PAC file, Kerberos still reaches its realm's servers as the system's Kerberos is set up.
- **Automatic (PAC)**: a proxy auto-configuration file at an `http://`, `https://` or `file://` address, fetched directly (never through a proxy), at most 1 MB, and fetched again hourly.
  It runs in a JavaScript engine built into Picacho, limited in time, loops and recursion and, on computers, in a process of its own that is stopped when an answer is late and ends past 256 MB of memory, with the standard helpers (`isInNet`, `dnsResolve`, `shExpMatch`, `weekdayRange` and the rest, and Microsoft's IPv6 ones).
  Mail servers are asked for as `imap://host:port/`, `smtp://…`, `pop://…` and `sieve://…`;
  `PROXY`, `SOCKS`, `SOCKS5` and `DIRECT` answers are tried in order (`HTTPS` proxies serve web requests only).
  The file is loaded as soon as it's chosen and its answers are kept for five minutes (used while it's asked again after that), so only a server's first connection waits for it, at most four seconds.
  If the file can't be fetched or doesn't answer in time, Picacho connects directly, as browsers do, and Settings shows why.

**Use for mail servers** (on by default) sends IMAP, POP3, SMTP and ManageSieve through the proxy as well as web requests;
JMAP's WebSocket pushes, message tracking and the probes of settings discovery follow it too.
Servers on this computer (`localhost`, `127.0.0.1`, `::1`, such as Proton Mail Bridge) are always reached directly.
TLS still runs end to end with the mail server, whose certificate is verified as without a proxy, so the proxy sees only where the connection goes.
An HTTP proxy's user name and password cross the network to it as HTTP Basic authentication.
**Test** connects to the first account's server (or the account's whose settings are shown) through the settings shown, before they're saved.
The settings belong to this computer: they're kept in the local database, not shared by Settings Sync.
Proton Mail accounts follow them as well; where a proxy is set that the system's webview can't take (one with a password, or any on macOS and phones), Proton's human verification isn't shown, rather than shown around it.


**Encrypted DNS** (below the proxy) chooses how Picacho looks up names: **Off** uses the system's resolver;
**Cloudflare**, **Google** or **Quad9**, or **Custom**, sends each lookup to that service encrypted instead, so the network in between sees neither the names Picacho asks for nor the answers.
**My network's resolver** keeps the resolver your network gives this computer and encrypts lookups to it where it offers that (RFC 9462).
A line below says whether they're encrypted now, and where they aren't, why; they then go to the system's resolver, as with **Off**.
The resolver has to prove it's the same one with a certificate for its own IP address, which public resolvers can have and a home router's private address can't.
With more than one resolver, each has to.
**Protocol** chooses **DNS over HTTPS**, **DNS over TLS** or, for Quad9 and custom services, **DNS over QUIC**, which needs a network that lets UDP port 853 through.
Over HTTPS, a custom service is its `https://` address (RFC 8484's URI template, such as `https://dns.example/dns-query{?dns}`, is taken as is);
over TLS or QUIC, its name, with the port where it isn't 853 (`dns.example`, `dns.example:853`, `tls://dns.example` or `quic://dns.example`).
It covers the mail, calendar and web servers Picacho connects to, the images in mail, and the records it checks itself (DKIM, SPF, DMARC, MX, DANE).
Names only your network knows (`localhost`, names without a dot, `.local`, `.home.arpa`, `.internal`) are still asked of the system;
any other name a public service can't answer fails rather than going to the system.
Lookups go straight to the service, not through the proxy set above.
A custom service's own name is looked up once with the system's resolver, and its certificate is checked.

On Linux and Android, with OpenSSL 4 or later, web connections also hide the server's name from the network where the server publishes how (Encrypted Client Hello): JMAP, calendars, contacts, pictures in mail and the like, not mail servers over IMAP, POP3 or SMTP, nor connections through a proxy.
It works without encrypted DNS too, but then the lookup shows the name.
A company's or antivirus's inspection certificate trusted on this computer can turn it off.
Where a web server's name has an HTTPS record (RFC 9460), such as a site behind a CDN, Picacho connects to the addresses it names first.
Through Tor, Tor looks names up and this setting doesn't apply. Like the proxy, it belongs to this computer.

**Settings for** (at the top, with an account) chooses whose settings the page shows: the profile's, which every account follows, or one account's own instead, so a personal or Proton account can go through Tor or a SOCKS5 proxy while a work Exchange or Microsoft 365 account goes straight to its servers or follows the company's PAC file, in one profile.
An account's own settings are any of the above but **Profile's** (follow the profile's again, forgetting its own and their password) and cover all its connections: its mail servers, its web services (JMAP, Exchange, Graph, Gmail, CalDAV and CardDAV signed in as it), its sign-in renewals, its push connections, and the remote content of its messages.
Each account with settings of its own has its own proxy password in the keychain, its own Tor circuits (accounts can't be tied together at a Tor exit by sharing one), and its own PAC file's answers (one worker per file).
Saving lets go of the account's open connections, so the next ones take the new way.
Work that isn't any one account's (looking up a new account's settings, translations, an address book's directory) follows the profile's settings, except to a server only accounts with settings of their own use, which follows theirs (the most private where accounts differ);
and while any account goes through Tor, Picacho looks up no names of its own for work it can't tie to an account.
Removing an account removes its network settings and their password.


A red warning beside a mailbox (also in the collapsed sidebar) means it needs

attention. Click it, or open that mailbox's settings, for the operation, time,

underlying cause, and recovery actions. Background failures keep cached mail

available and do not create global error toasts or appear in unrelated settings.

Authentication or Keychain failures pause automatic work for that mailbox until

you retry or sign in again. Connection failures follow the normal polling

schedule. Sign in again preserves the mailbox's identity, cached mail, drafts,

and synchronization preferences. Sending errors also stay in the compose form

so the unsent draft can be corrected.


The window adapts down to 360 × 320 logical pixels. At narrow widths, opening a message shows a full reader with Back navigation; settings moves account navigation above the page and wraps synchronization choices. See [DISPLAY.md](DISPLAY.md) for layout rules and checks.
