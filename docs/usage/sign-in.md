# Sign-in and connection security

How accounts sign in and how connections are secured.

Browser sign-in finds out which address was chosen from the provider, so the address is never typed.


For another provider, settings discovery asks for the domain's own configuration for mail apps (PACC) first, then follows Thunderbird's order: the domain's autoconfig file, Mozilla's ISPDB, the domain's MX records (which detect Google Workspace and Microsoft 365 custom domains, then use those services' sign-in), and common hostnames such as `imap.<domain>`.


**Organizations' single sign-on.** An IMAP or POP3 account can sign in in the browser with its organization's identity provider (Okta, Microsoft Entra ID, Keycloak, Authentik, ADFS and others that speak OpenID Connect or OAuth 2.0), including ones that sign people in through SAML 2.0 behind it: Picacho only sees their pages in the browser.
The servers found are named above the password, so a mistyped address shows before you sign in.
Where the domain's autoconfig file says its servers take OAuth2 tokens and names the identity provider (Thunderbird's `<oAuth2>`), this is set up by itself.
Where it doesn't, Picacho asks the domain's web server which sign-in service your address belongs to (WebFinger, RFC 7033). If it names one, **Sign in with your organization** shows on the form with that service's address, turned off: turn it on if your mail server takes its sign-in instead of a password.
That question holds your address and goes to your own domain, or the service it points to, over HTTPS. Public mailbox providers such as Yahoo or GMX aren't asked. Without an answer, setup goes on as before.
For Exchange, turn on **Sign in with your organization** on its form: Picacho then asks your domain the same way and fills in the service's address if it names one, for you to check before you connect.
Otherwise turn on **Sign in with your organization** under **Server settings** and enter the sign-in service's address (its issuer URL), and the client id your administrator registered for Picacho where the provider doesn't let apps register themselves (a public client, PKCE, redirect `http://127.0.0.1`).
The mail servers have to accept the provider's tokens (OAUTHBEARER or XOAUTH2).
Where the administrator registered Picacho with a key instead of a client secret, **Choose key file…** under the client id takes the private key in PEM (with its certificate in the same file, which Microsoft Entra asks for): Picacho signs a short-lived assertion with it at each token request (RFC 7523, `private_key_jwt`), addressed to that sign-in service alone (RFC 10070).
RSA keys of 2048 bits or more, P-256, Ed25519 and Ed448 keys work; for the last two the sign-in service has to list them by those names (RFC 9864).
Where Picacho was registered with a certificate instead (mutual TLS, RFC 8705), choose a file with both the key and the certificate, and any intermediate ones: Picacho shows the certificate to the sign-in service, and to your Exchange server when the service ties its tokens to it.
IMAP, POP3 and SMTP servers aren't shown it, so for those the tokens must work without.
The key is kept in the system keychain, never in the database.

**Sign in on another device.** Microsoft accounts, JMAP servers and organizations' sign-ins whose identity provider offers it can sign in without a browser on this computer (a server, a remote session, a computer without a browser): **Sign in on another device** under the sign-in button, or **Sign in again** on an account, shows an address and a code.
Open the address on a phone or another computer, enter the code and sign in there;
Picacho finishes by itself (RFC 8628). **Copy code** copies it, and **Open here** opens the address in this computer's browser after all.
Only enter a code you see in Picacho yourself. A code someone sends you signs them in to your account.
Where no browser can be opened here, Picacho shows the code by itself. Google doesn't let mail apps sign in this way.

**Google Workspace service accounts.** An administrator can sign a Workspace mailbox in without the browser, with a service account that has domain-wide delegation for `https://mail.google.com/` (and, for the Gmail API, `https://www.googleapis.com/auth/gmail.settings.basic`): on Gmail's sign-in, **Choose key file…** under **Google Workspace service account** takes its JSON key file, and **Address it acts for** the mailbox.
Picacho signs a grant naming that address and gets an hour's token (RFC 7523); each renewal signs another, so there's no refresh token.
The key file is kept in the system keychain.

**Sign-in hardening.** Where an identity provider takes them, the sign-in request is sent to it before the browser opens (pushed authorization requests, RFC 9126), so the browser's address holds only a reference to it, and JMAP, CalDAV and CardDAV tokens are bound to a key Picacho makes for the sign-in (DPoP, RFC 9449): each request carries a proof signed with that key, so a token copied off the wire or from a server's log is no use alone.
IMAP, POP3 and SMTP tokens stay bearer tokens, as those protocols have no place for a proof.
Where a sign-in uses a private key in place of a client secret and the identity provider takes them, the request itself is signed with that key (RFC 9101), so nothing in it can be changed on the way;
a provider that only takes signed requests says so if there's no key.

**When a server wants a newer or stronger sign-in.** Some organizations' servers refuse a sign-in that's too old, or that was made without, say, a security key (RFC 9470).
Picacho then says the server wants a newer or stronger sign-in: sign in to the account, or to the calendar or contacts server, again, and Picacho asks the sign-in service for what the server named.
If the server still refuses, Picacho says so instead of asking you over and over; its administrator knows what it needs.

**Calendars and contacts with your organization's sign-in.** When you sign in to a CalDAV or CardDAV server with the browser, and its sign-in is the same identity provider an organization account already uses, Picacho first asks the provider to exchange that account's token for one for the server (RFC 8693).
If the provider allows it, no browser opens; if not, the browser opens as before.


Incoming connections use implicit TLS with certificate and hostname verification.
The one exception is Proton Mail Bridge, which only runs on this computer: Picacho upgrades its connection with STARTTLS and still verifies the certificate, so Bridge's certificate must be trusted, by the system (Bridge offers to install it on macOS) or in Picacho (Settings → Network → Certificates, below).
SMTP requires STARTTLS, or implicit TLS on port 465. Plaintext connections are not offered, and a certificate that doesn't verify is only ever accepted as one exact certificate you chose to trust for one server.


A mail server's certificate (IMAP, POP3, SMTP, ManageSieve) must name the server among its DNS names, or its IP address among its addresses, as RFC 9525 has it: a certificate naming the server only in its common name is refused as for another name.
Certificates are verified against the system's trusted authorities, plus any trusted in Picacho in Settings → **Network** → Certificates, without changing the system's trust store:


- **Certificate authorities**: **Add authority…** reads `.pem`, `.crt`, `.cer` (PEM or DER) and `.p7b` files, such as a company's root.
  Each is trusted for **Connections** (mail, calendar, contacts, directory and web servers, single sign-on and PAC files), for **S/MIME** signatures, or both;
  added, it is trusted for connections only. A file holding a server's whole chain has its authorities taken and the server's own certificate left out.
  Expired certificates and certificates that aren't authorities are refused. At most 64.
- **Server exceptions**: one server's (name and port) exact certificate accepted although it doesn't verify: self-signed, expired, for another name or from an unknown issuer. An exception names the certificate by its SHA-256 fingerprint; if the server shows any other certificate, the connection is refused before anything is sent. It covers that server and port only. At most 256.
- **Examine a server's certificate**: enter a server and port (and, for STARTTLS, its protocol: IMAP, POP3, SMTP, ManageSieve or LDAP) to see the certificate it shows (subject, issuer, names, validity, serial number, SHA-256 fingerprint, the chain), what's wrong with it, and whether Picacho accepts it now.
  Only reaching TLS is sent, no credentials. From there, **Trust this certificate for this server** makes an exception, and **Trust its authority** trusts the root of the chain the server sent.
  Only trust a certificate whose fingerprint the server's administrator confirmed.
  Connections lately refused for their certificate are listed above the form, to examine in one click;
  their error says where to go.

Changes apply at once: kept connections are closed and S/MIME signatures checked again.
The settings belong to this computer: they're kept in the local database and never shared by Settings Sync.
Proton Mail's own client (without Bridge) uses the system's trust only, and on top of it requires Proton's own keys (certificate pinning, as Proton's apps do): a connection to Proton (its API, and Proton Drive's file storage) that shows another key is refused, says so, and is reported to Proton through the account's own proxy settings.


Proton Mail can also connect without Bridge: Picacho signs in to Proton's API itself (SRP, so the password never crosses the wire, with the server's SRP modulus checked against Proton's signing key), with an authenticator app's code when two-factor authentication is on and the mailbox password in two-password mode.
When Proton asks to check that it's you (its CAPTCHA, or a code by email or text), its page opens in a window of the system's own webview (WKWebView, WebView2 or WebKitGTK);
once it passes, the sign-in continues by itself. That window only goes to Proton and the CAPTCHA services it uses, keeps no cookies, and opens other links in the browser.
A check Proton asks for later, while the account is in use, opens the same way at once (only while Picacho's window is open: in the background, the check waits until the window asks again), and what was being done goes on once it passes;
closed, it isn't shown again for ten minutes, and the account says the check wasn't passed until it is.
Choosing Proton Mail offers two tabs: Direct (this) and Proton Mail Bridge. Direct signs in in steps: the password, then, where the account has them, its second factor and its mailbox password.
The second factor is the code from an authenticator app, or a security key or passkey: a USB security key (asked for its PIN if it has one), or a passkey on a phone, by scanning a QR code with the phone's camera, with Bluetooth on on both devices so the phone can show it's nearby.
On Windows 10 1903 and later, Windows Hello handles passkeys and security keys itself;
on earlier versions Picacho offers them as on other systems. Passkeys kept in macOS's iCloud Keychain or a browser can't be used for Proton by other apps.
The password isn't kept: the keychain holds the session and the salted key passphrase that unlocks the account's keys.
Messages are decrypted on this computer when they're opened or downloaded for offline reading, and cached as standard MIME, as mail through Bridge is.
Sending goes through Proton, which encrypts for the recipients it can and keeps a copy in Sent.
It offers what the same account offers through Bridge, using the same Proton APIs Bridge does: drafts sync with Proton's Drafts, new mail is pushed (from Proton's events, every 20–40 seconds), changes made offline wait and reach Proton with the next connection, Mark All Read covers the whole mailbox, and a copy of what an address sends through its own outgoing server is added to Sent.
Server search lists the whole mailbox from Proton and matches it here: on what Proton says about each message, and on its contents where they're downloaded (Proton can't search encrypted contents itself;
Bridge searches the copies it keeps the same way). Mail snoozed from the inbox is snoozed by Proton itself and comes back at its time even with Picacho closed;
other snoozed mail waits in Picacho/Snoozed at Proton. Proton's Snoozed and Scheduled show among the folders.
Messages over 200 MB are read without their attachments, which download when saved.

More of Proton through the same session: Settings → the account → Filters & vacation edits Proton's filters (Picacho's rules saved as one Sieve filter at Proton named Picacho, or a script written by hand, checked by Proton;
Proton's other filters keep running and are counted) and Proton's automatic reply.
The composer's **More → Password and expiration** sets a password for recipients Proton can't encrypt for (they read the message on Proton's site;
give them the password another way; at least 8 characters, with an optional hint) and has the message delete itself for everyone after an hour, a day, a week or four weeks.
**Undo** after sending takes the message back from Proton, which holds it for the undo delay;
with **Let the server send scheduled messages**, Send Later hands the message to Proton, which sends it at its time with Picacho closed, and **Take back** in the reader returns a scheduled message to Drafts.
A message that deletes itself says when, with **Keep it**. A message linking to a password-protected Proton message shows a password field: **Open** shows it in a window of its own, without keeping it, and **Send Reply** answers it with what you type (several lines) and any files from **Attach Files…** (up to 10, 25 MB together;
files alone are a reply too), as Proton's page for it does. Settings → the account → Proton lists the account's addresses (make one the default, reorder, change its display name and signature, add one at Proton's domains or yours, activate the pm.me address), custom domains (add one, see which DNS records it still needs, check again, remove it, choose its catch-all address), Proton's mail settings, folders' and labels' colours (and labels renamed or removed), the newsletters Proton found (unsubscribe through Proton, archive all their mail, remove), Easy Switch imports from another account over IMAP (started, listed, cancelled), and **Proton Scribe**, which has writing help ask Proton's servers first for this account's drafts that aren't encrypted and don't answer mail.
One-click unsubscribing from Proton mail is done by Proton, so the sender doesn't see your device.
Proton's Views have no API, so the list's own settings stand in for them.

Settings → the account → **Proton security** shows the account's security as Proton's settings do: **Proton Sentinel** (where the plan has it), the apps and browsers signed in (**Sign out** one, or **Sign out everywhere else**, Picacho staying signed in), the sign-in log (off, sign-ins, or with IP addresses;
**Clear log**), and each address's keys: **New key** (it becomes the primary one), **Make primary**, **Mark compromised** or **Mark obsolete** (and back), delete one that isn't primary, **Import key…** from a file with its passphrase, and **Copy public key**.
**Post-quantum encryption** → **Turn on** adds keys that combine ML-KEM and ML-DSA with today's X25519 and Ed25519: a new primary account key and a v6 key for each address, beside its current one, so people whose apps lack them can still write to you.
It can't be turned off. The confirmation names any end-to-end encrypted forwardings that stop working.
If an address doesn't get its key, **Make missing keys** tries again. A recovery phrase set before no longer covers the new key;
set it again in Proton's settings. Proton asks for the password (and the authenticator code) before some of these: type them in the panel's fields first;
they're used for that change and cleared. **Verify keys with Key Transparency** is Proton's own setting: with it on, mail through Proton isn't sent to someone whose keys Proton's public log contradicts (the message says whose), and once a day while the account is followed, and with **Check now**, the account's own keys are checked against the log;
a problem found is notified. Checking uses the log's data in this Picacho (its certificates and logs, as Proton's web app has them), which stops being used 70 days after it was taken, as in Proton's apps;
a later Picacho brings it up to date.

Settings → the account → **Proton Drive** browses **My files** or **Shared with me** (what other Proton users shared with you): open a folder (the path above goes back), **Download** a file to where you choose (decrypted on this device, its signature checked: one that doesn't match is saved and said so), **Upload…** files (encrypted on this device, named apart from a file already there), make a folder, rename, **Move…** (pick the items, open the folder they go to, then **Move here**;
within the same drive), and **Move to trash**. Settings → the account → **Proton Pass** lists the items in your vaults (search by title or user name): open one to see its fields, secrets hidden until **Show**, and **Copy** puts a secret on the clipboard marked so clipboard histories leave it out, for two minutes;
a login's one-time code is worked out here. Files attached to an item are listed with it, and **Download** saves one where you choose.
**New login** and **New note** make one in the vault chosen; **Edit** changes any item's title, note and fields (a card's number, an identity's details, an SSH key, a Wi-Fi password, custom fields and sections;
a date as YYYY-MM-DD), keeping everything else it holds; **Move to trash** moves any.
What's decrypted is kept in memory while the item is open, never saved. Pass goes through the Pass sign-in your Proton aliases use, where this Picacho signs in to Pass apart.

Where Proton can't be reached directly (a network or country blocking it), Picacho looks up Proton's relays through public DNS-over-HTTPS services (Cloudflare, Google, Quad9) and goes through whichever answers first, checked against the relays' own keys, as Proton's apps do.
**Reach Proton through its relays when blocked** (the account's Sync settings) turns this off;
it's never used where the account's connections go through a proxy or Tor.

Tuta Mail connects through Tuta's own API: Picacho signs in with the password (only a key derived from it is sent) and, where the account has one, a second factor: an authenticator app's code, or a security key (FIDO2 or older U2F, by USB, NFC, a passkey on your phone by QR code, or Windows Hello;
on Android, a security key alone), which Picacho asks itself as Tuta's web app at app.tuta.com would (keys added at tutanota.com, and older U2F keys, are tried in turn: touch the key again if it asks).
Whatever the account has, **Approve on another device** waits up to five minutes for you to approve the sign-in in Tuta's app where you're signed in.
The password isn't kept: the keychain holds the session and its wrapped key, which only Tuta's record of the session unwraps.
Mail is decrypted on this device when it's opened or downloaded for offline reading, and cached as standard MIME.
Sending goes through Tuta, end to end encrypted for other Tuta users; mail to other addresses leaves Tuta as it would from Tuta's own apps.
The composer's **More → Password for recipients outside Tuta** encrypts it for everyone else too: they read it in a mailbox of their own at Tuta with that password (at least 8 characters;
give it to them another way), and Settings → the account → **Use contacts' passwords for recipients outside Tuta** uses the passwords saved with their Tuta contacts where the message has none (only when every such recipient has one).
Shared mailboxes can't send password-protected mail. With **Let the server send scheduled messages** on, Send Later hands the message to Tuta, which keeps it in its **Scheduled** folder and sends it on time even with Picacho closed, on plans with scheduled mail (otherwise Picacho sends it);
**Take back** on a message there returns it to Drafts. With an undo delay (Settings → Composing), a Tuta message goes to Tuta 10 seconds before the delay ends, and Tuta holds it for those last seconds: Undo takes it back from Tuta.
A link to a password-protected Tuta message in any account's mail shows a password field;
**Open** reads it in a window of its own, nothing of it kept. The banner's reply field and **Send Reply** answer its sender from that mailbox at Tuta, as Tuta's page does: plain text of several lines, with up to 10 files (25 MB together) from **Attach Files…**, encrypted end to end, in its conversation, with the message quoted below it (its HTML cleaned of scripts, frames and handlers;
left out when the two wouldn't fit in Tuta's 1 MB body); the password stays typed until a reply goes.
Folders and labels are Tuta's own, conversations are Tuta's, changes made offline reach Tuta with the next connection, and server search lists the mailbox and matches it here, since Tuta can't read your mail: a search for what mail says looks in the text of mail already downloaded, and decrypts the 300 newest others to look in theirs (kept, so the next search finds them on this device, and searching again goes 300 further back).
Drafts sync with Tuta's Drafts (a draft changed here changes Tuta's copy in place, so other apps keep it open, and attachments it already had aren't uploaded again), snoozed mail waits in Picacho/Snoozed, and Picacho's notes (follow-ups, snoozes shared with your other devices) are kept in the Picacho folder.
Tuta has no stars, so a star is a **Starred** label in the mail's mailbox (the one you have, or made with your first star;
a mailbox shared with you gets its own, which its other members see): it shows in Tuta's apps and on your other devices, and stars kept on this device before are added to it.
Pins are Picacho's own, shared with your other devices through the Picacho folder.
New mail arrives as Tuta pushes it. Tuta's calendars and contacts can be used too (Settings → Calendar or Contacts, then the account): events and contacts are read and written through Tuta's own encryption;
each event comes with your own reminders on it (those other members of a shared calendar set stay theirs), and saving an event keeps them;
invitations go out by mail from your Tuta address, as Tuta's servers don't send them.
Calendar colours are Tuta's own, and your calendars can be shared with other Tuta users to read or to change.
The account's Tuta Drive can hold large attachments shared as links (Settings → Composing → Large attachments).
Storage used shows in the account's settings. Mailboxes shared with you at Tuta are listed with the account's folders, each inside a folder of its own name (its Inbox, Sent and the rest inside it);
mail written from one of its addresses is sent from that mailbox, and Settings → the account → **Shared mailboxes** offers **Send from it** for each address.
Settings → the account → Filters & vacation edits Tuta's inbox rules (all of a rule's tests must match, only the first matching rule runs;
tests on From, To, Cc, Bcc, the subject, a header or attachments; move to a folder, label, mark read, or keep in the inbox, which keeps the mail out of Spam;
rules Picacho can't show are kept and counted) and Tuta's out-of-office reply, between two days.
Tuta's servers don't sort new mail themselves: the app Tuta names to do it sorts it into Spam and by the rules.
Picacho does so when Tuta names it, or when no Tuta app is following the account, with a spam filter trained on this account's own past mail.

A Tuta account's aliases are its sending addresses: signing in adds each enabled alias to the account's addresses (Settings → the account → Sending), named with the sender name Tuta's apps use for it, and the account takes its own address's sender name.
Settings → the account → Tuta → **Addresses and signatures** (**Show** reads them) lists the primary address and its aliases: **Sender name** sets the name an address sends with (here and in Tuta's apps), **Set as default** picks the address Tuta's apps write from, **Make primary** makes an alias the primary address (Picacho keeps signing in as before), and **Turn off** stops an alias receiving and sending (**Turn on** brings it back).
Aliases made in Tuta's apps are added, and those turned off dropped, by the inbox's next check (at most every 15 minutes) or when this list is read again.
New messages from the account start from the default sender (replies still go from the address the mail came to).
**New alias** adds one: type the part before the @, then pick the domain (Tuta's, or one of yours), within your plan's aliases;
an address that's taken is refused before anything changes. **Signature for new mail** and **for replies and forwards** choose what Tuta's apps sign with: the app's own, none, the company signature (where your organization has one), or one of your **Signatures** (HTML, added, edited and removed here);
**Use** makes the one for new mail this account's signature in Picacho (Settings → Composing → Signature).
With **Write plain text only** on, new messages from the account start as plain text here too (formatting can still be turned on for one);
**Add recipients to contacts** is Tuta's apps' setting. The customer's administrator also sees **Custom domains**: each domain's TXT record (add it at your DNS provider before adding the domain), **Check** for the MX, SPF, DKIM, DMARC and MTA-STS records Tuta still misses or finds wrong, the **Catch-all** mailbox for mail to unknown addresses at it, and **Remove**.
**Labels** lists the account's Tuta labels: a colour picks the colour Tuta's apps show it in (and Picacho's own label colour for it;
Tuta's colours are used here for labels Picacho has no colour for), **No colour** clears it, **Rename** and **Remove** change it at Tuta, and mail here labelled with it is read again.
**Mail moved to Spam** is Tuta's own setting: **Always report** sends Tuta each message you move to Spam (with that message's key, so Tuta can read that message and no other) to improve its filter, **Ask each time** asks whether to after each move, and **Never report** doesn't.
Whatever it says, a Tuta message's menu has **Report spam** and **Report phishing**, which report it and move it to Spam.
Unsubscribing from a sender whose signed `List-Unsubscribe` header offers one click is done by Tuta's servers, so the sender doesn't see your device;
if Tuta can't, Picacho asks as it does for other accounts.

Settings → the account → Tuta security (**Show** reads it) lists the apps signed in to the account, each with when it was last used and, where Tuta keeps it, its IP address: **Sign out** ends one, and **Sign out everywhere else** ends all but Picacho (Picacho's own ends when the account is removed).
**Two-step sign-in** lists the authenticator apps and security keys asked for at sign-in: **Add authenticator app** shows a QR code and a key to add to your app, and **Add** takes a code from it, so a key typed wrong can't lock you out.
**Add security key** (and, where this device can, **Add passkey on your phone** or **Add with Windows Hello**) adds a security key with the name typed beside it: you use the key twice, once to add it and once to sign in with it on a session Picacho ends at once, and a key Tuta doesn't take that way is removed again, so a key added here always signs in (to Tuta's apps too).
A key with a PIN asks for it in **Key PIN**. **Remove** takes one away. **Recovery code** shows the account's recovery code, which resets your password or two-step sign-in if you lose them (**Make one** where there's none, **Make a new one** replaces it and the old one stops working;
**Copy** and **Hide**); showing it, adding a security key and removing a sign-in step ask for your Tuta password in **Confirm with your password**, checked on this device, used once and not kept.
**Key rotation** says whether Tuta asked for the account's keys to be replaced: Picacho does it once each time it opens the account, as Tuta's apps do after signing in, and **Replace keys now** does it at once (keys of an organisation with several administrators may wait for the others).

The same panel verifies keys as Tuta's apps do (TutaCrypt's Ed25519 identity keys).
**Your identity key** shows its fingerprint (**Copy**) and **Show QR code**, for a contact to scan with Tuta's app;
an account made before identity keys has none until **Make one**. **Shared mailboxes' keys** shows each shared mailbox's fingerprint and QR code the same way, for people writing to its addresses (only its administrators can make one, in Tuta's app).
**Contacts' keys** lists the keys of people you've written to: trusted the first time Tuta needed them, or **Verified** by you.
Type an address and **Look up** (or **Compare** on a contact's line) to see Tuta's fingerprint for them, compare it with the one their Tuta app shows for themselves, and **They match** verifies it;
the key must still be the one shown, or nothing is verified. **Verify with a QR code** reads a contact's code from a picture of it (**From a picture…**, a screenshot or a photo in PNG, JPEG, WebP and the other formats Picacho opens, up to 32 MB;
or **Paste picture** for one copied), or takes the text any QR reader read from it, and verifies them when it matches;
a code for another key is refused. A contact whose key changed since it was trusted is marked **Key changed** and listed first: Tuta won't send to them until **Accept new key** (compare fingerprints with them first if you can), or until it's verified.
**Check for changes** asks Tuta about every contact listed; **Forget** drops one, trusted again the next time you write.
What's trusted stays on this device, in the keychain with the account's session.
Writing from a Tuta account, the composer checks the recipients once you stop typing and names those whose keys changed, with **Accept new keys**.
A message whose encryption names a sender whose key didn't encrypt it, or that came with older encryption than your keys ask for, shows a warning above it with **Check key**, which opens this panel on the sender's key;
the message's details say **Tuta verified the sender's key** when it did, adding **which you verified** when it's a key you verified (from the next check for mail after verifying it).
Tuta's apps decide this when they sort new mail; mail they haven't sorted yet is checked here when it's downloaded, the same way, without changing it at Tuta.
A check that can't be made then (offline, or Tuta not answering) is made again with each check for mail, up to 20 messages at a time, until it's decided.


Passwords sign in with the strongest method the server offers. IMAP, POP3 and SMTP use SCRAM-SHA-256 or SCRAM-SHA-1 where offered: the password never crosses the wire, and the server has to prove it knows the password too.
Where the server takes it (the `-PLUS` methods), the sign-in is also bound to the TLS connection, so it can't be passed on by someone in between.
The first time, a server may be asked twice, once for each kind of binding, so a wrong password can count as two tries.
A password with characters such as ½, ﬁ or full-width letters can be stored in two ways (RFC 8265's and the older SASLprep's): Picacho tries the newer first, then the older, so a wrong one can count as one more try, three at most.
Otherwise IMAP uses `LOGIN` and POP3 `USER`/`PASS`, SMTP uses `PLAIN` or `LOGIN`, all inside TLS.
An IMAP server that refuses `LOGIN` gets `PLAIN` or `LOGIN`, then NTLM (NTLMv2 only, bound to the TLS connection and to the server, as Exchange's IMAP takes it), then CRAM-MD5, which is used only where nothing else is offered.
A public IMAP server offering anonymous access (SASL ANONYMOUS) is signed in to anonymously when the account's user name is `anonymous`: its password field is sent as the trace the server may log (an address, or anything;
leave it as you'd like the server to see it). When an account's password changes, its open IMAP connection signs out and in again on the same connection (UNAUTHENTICATE), choosing a method the same way, where the server offers it.
Browser sign-in (OAuth) uses OAUTHBEARER where the server offers it, otherwise XOAUTH2.


**Client certificates.** An IMAP or POP3 account can present a TLS client certificate to its incoming, outgoing and filter (ManageSieve) servers, for servers that ask for one (Settings → Accounts → the account → **Client certificate**, desktops only): type the file's password, then **Choose Certificate…** and pick the `.p12` or `.pfx` file your organization gave you.
Picacho signs in to the incoming server with it once before keeping it, and keeps nothing if that fails.
Where a server offers SASL EXTERNAL, the certificate signs in by itself (no password is sent);
where it doesn't, the account's password signs in as before, the certificate having only let the connection through.
An IMAP server that signs the connection in by itself (its greeting is PREAUTH, RFC 9051 §7.1.4), by the certificate or otherwise, is used without sending a password or token.
Over STARTTLS that greeting would leave the connection unencrypted, so Picacho closes it and says why.
The certificate and its key are kept in the system keychain (not the file's password, and never in the database or backups);
files protected the old way (RC2, triple DES) work too. Servers with a certificate exception (Settings → Network → Certificates) get it as well.
**Remove** stops presenting it and removes it from the keychain, as removing the account does.


JMAP and Exchange Server accounts take a client certificate the same way: it's presented to the server for the account's session, push (WebSocket, EventSource, Exchange's streaming notifications) and Autodiscover within the address's domain, beside the account's usual sign-in.
Calendars and contacts that sign in as an account (a CalDAV or CardDAV server using the account's sign-in, or the account's own JMAP or Exchange) present the account's certificate.
A calendar or contacts source with a sign-in of its own (a CalDAV server, a calendar feed, a CardDAV server or an LDAP directory) can have a certificate of its own instead: Settings → Calendar or Settings → Contacts → **Client certificates** lists them, with the same password field and **Choose Certificate…**;
the server is read with it once before it's kept, and disconnecting the source removes it.
A directory read without a user signs in with the certificate (SASL EXTERNAL) where it takes that, and is read without signing in where it doesn't.
The certificate only goes to the server it's for: a download a JMAP server sends elsewhere, a time zone service on another host, a feed or time zone redirect to another server, and Exchange Autodiscover outside the address's domain never get it.
