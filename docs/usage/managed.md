# Managed deployment (organization policies)

An organization can set some of Picacho's settings for everyone on a computer. The policy is read only: Picacho never writes it, it isn't kept in any profile's database, and Settings can't change what it sets. Settings → Privacy shows **Managed by Your Organization** with what the policy sets, where it was read from, and anything in it that couldn't be used.

## Where the policy is read

| System | Source |
| --- | --- |
| Linux, BSDs | `/etc/picacho/policy.json` (FreeBSD also `/usr/local/etc/picacho/policy.json`). The file must be owned by root and writable by no one else, or it isn't used. |
| Flatpak | The host's `/etc/picacho/policy.json`, once the administrator shares the host's `/etc` with the app: `flatpak override --system --filesystem=host-etc:ro tech.pinal.picacho`. |
| macOS | The managed preferences an MDM configuration profile installs for `tech.pinal.picacho` (`/Library/Managed Preferences/`, the user's over the computer's). `packaging/macos/tech.pinal.picacho.policy.mobileconfig` is an example. |
| Windows | Group Policy: `HKLM\SOFTWARE\Policies\PinalTech\Picacho` (Computer Configuration) over `HKCU\SOFTWARE\Policies\PinalTech\Picacho` (User Configuration). The ADMX template is `packaging/windows/policy/picacho.admx` with `en-US/picacho.adml`: copy them to `%SystemRoot%\PolicyDefinitions` or the domain's Central Store. |

On Android, the app's managed configuration is read too, as the same settings: a device management console (Android Enterprise) offers the keys `res/xml/app_restrictions.xml` declares, **DisableDavServer**, **DisableSystemBridges** and **ModelServers**, and any other key below set as a managed configuration value is read alike.
On iPhone and iPad, the app's managed configuration (the `com.apple.configuration.managed` dictionary a device management server sends with the app) is read the same way: each key below is a key of that dictionary.
The policy is read when Picacho starts: a change applies the next time it opens.

## Settings

Every source holds the same settings (`packaging/linux/policy.example.json` is an example). Names are read without regard to case. A setting whose value isn't valid is left out and named on the Settings page and in Picacho's log; the others still apply. Where two sources set the same top-level name, the first in the table above wins.

```json
{
  "RequireDatabaseEncryption": true,
  "AppLock": { "Required": true, "MaxTimeoutMinutes": 5 },
  "DisableExternalAI": true,
  "ModelServers": "loopback",
  "DisableCloudStorage": false,
  "AllowedCloudStorage": ["nextcloud", "webdav"],
  "DisableCliAutomation": false,
  "DisableMcp": true,
  "DisableDavServer": true,
  "DisableSystemBridges": true,
  "AllowedAutomationScopes": ["read_metadata", "read_body"],
  "Proxy": { "Mode": "pac", "PacUrl": "https://wpad.corp.example/proxy.pac", "Locked": true },
  "Certificates": { "Authorities": ["/etc/pki/corp-root.pem"], "SMIMEAuthorities": [] },
  "SingleSignOn": { "Domains": ["corp.example"], "Issuer": "https://login.corp.example/realms/mail", "ClientId": "picacho" },
  "SecurityLabels": ["marking=\"UNCLASSIFIED\"; fgcolor=white; bgcolor=green", "marking=\"SECRET\"; fgcolor=white; bgcolor=red; type=\":ess\"; label=\"MQYGASkCAQQ=\""]
}
```

- **RequireDatabaseEncryption**: the local database is encrypted (SQLCipher, its key in the system's keychain) when the window opens, with a notice; if that fails (no keychain), Picacho says why and tries again at the next launch. **Encrypt the local database** can't be turned off.
- **AppLock.Required**: a window with no passcode set shows only **Choose a Passcode** until one is chosen; the lock can't be turned off afterwards.
- **AppLock.MaxTimeoutMinutes** (0 to 1440): the longest Picacho may be away before asking for the passcode again. Longer choices aren't offered, and one already chosen is cut to it.
- **DisableExternalAI**: translation services that run elsewhere (DeepL, LibreTranslate, also a server of the organization's own) aren't offered and nothing is sent to them, whatever keys are set. The system's on-device translation, Picacho's own models and summaries (all on the device) still work. Ask Your Inbox's model server may then only be one on this computer (as `ModelServers` `loopback`).
- **ModelServers**: how far Ask Your Inbox may send mail to a language model server someone runs (Ollama, llama.cpp, LM Studio…): `off` (none;
  Settings can't turn one on), `loopback` (on this computer only), or `network` (this computer and private networks: RFC 1918 addresses, link-local, carrier-grade NAT such as Tailscale's 100.64.0.0/10, IPv6 unique local;
  the default). A server on the internet is never used, whatever it says. With `DisableExternalAI` set, `network` counts as `loopback`.
  A value that isn't one of these allows none, and is named among the policy's problems.
- **DisableCloudStorage**: large attachments are never shared from cloud storage, and backups don't go there. **AllowedCloudStorage** instead lists the only ones offered: `nextcloud`, `webdav`, `google_drive`, `onedrive`, `proton_drive`, `tuta_drive`, `dropbox`, `s3`, `icloud_drive` (an empty list allows none). Storage set up before isn't used.
- **DisableCliAutomation**: the command line (`picacho unread`, `search`, `accounts`, `folders`, `workspaces`, `message get`, `thread get`, `attachment list`, `attachment save`, `summary get`, `ask`, `digest show`, `action-items extract`, `parcels list`, `receipts list`, `trips list`, `draft create`, `draft list`, `draft update`, `draft delete`, `message mark`, `message move`, `message archive`, `message trash`, `message snooze`, `message undo`, `calendar list`, `calendar events`, `calendar freebusy`, `calendar event create`, `calendar event update`, `contacts search`, `contacts get`, `tasks list`, `tasks add`, `tasks complete`, `sync`, `compose`, `open`) answers nothing about mail, calendars, contacts or tasks, refusing with the code `policy`;
  `picacho lock` and `picacho capabilities` still work, and `picacho status` names the policy's key (`blocked_by_policy`) without counting mail.
  Settings → Privacy → Programs on This Computer says so. **DisableMcp** does the same for Model Context Protocol servers (AI agents) that ask Picacho, while leaving the command line as Settings has it;
  `picacho mcp` then offers only the tools that need no tier, and no resources or prompts.
  `picacho mcp` likewise offers only what `AllowedAutomationScopes` reaches. Either set to something that isn't `true` or `false` (`1`/`0` and `yes`/`no` are read too) turns its programs off rather than being left out;
  Settings names it among the policy's problems as allowing programs nothing. Which client asks is told by the program on the other end of Picacho's socket, not by what the request says: only Picacho's own program (its command line, `picacho session`, `picacho mcp`) is taken as the client it says it is, and a request from any other program is held to both switches (refused with `policy` where either is set) and shown in Agent Activity as **Another program**.
  A program, an AI agent among them, can still run Picacho's own command line: `DisableMcp` alone keeps agents from Picacho's MCP server, not from `picacho search`;
  set both to keep every program from mail. Where the system can't say which program connected (a Flatpak command line run in a sandbox of its own, whose processes Picacho's sandbox can't see), the request counts as another program's.
- **DisableDavServer**: Settings → Connected Apps can't be turned on, and a server already on stops: apps on the computer (Thunderbird, Evolution, KDE, macOS Calendar and Contacts) can't connect to Picacho's calendars, contacts, tasks and notes over CalDAV and CardDAV. A value that isn't `true` or `false` turns it off too, and is named among the policy's problems.
- **DisableSystemBridges**: Settings → Connected Apps → This Phone's Apps (Android) can't be turned on, and Picacho's accounts already in the phone's Calendar, Contacts, OpenTasks, Tasks.org and jtx Board are removed the next time it starts (the collections chosen are kept for when it's allowed again).
  On iPhone and iPad, This iPhone's Apps can't be turned on, and the copies in Calendar, Reminders and Contacts, and Contacts' list of Picacho's, are removed the next time Picacho starts.
  Nothing changes on computers, which have no such bridge. A value that isn't `true` or `false` forbids it too.
- **AllowedAutomationScopes**: the only tiers Settings → Privacy → Programs on This Computer offers (`read_metadata`, `read_body`, `triage_and_drafts`, `pim_write`;
  `off` always is), as a list or a comma-separated string. A tier chosen beyond them comes down to the highest allowed below it (a list with a gap, `["read_metadata", "pim_write"]`, gives `read_metadata` to someone who chose `triage_and_drafts`).
  An empty list allows only `off`, and so does a list with a name that isn't a tier (named among the policy's problems), rather than allowing every tier.
- **Proxy**: how Picacho connects, with the names of Settings → Network: `Mode` (`system`, `direct`, `manual`, `pac`, `tor`), `Kind` (`http`, `socks5`), `Host`, `Port`, `Username`, `RemoteDNS`, `PacUrl`, `Bypass` (a list or a comma-separated string), `TorHost`, `TorPort`, `Mail` (mail servers go through it too) and `Locked`.
  Locked, these replace the profile's settings and accounts' own, and Settings → Network says so and can't save others;
  not locked, they are the default until someone saves their own. A policy can't carry a proxy password: for a proxy that asks for one, leave it unlocked so each person can enter theirs.
- **Certificates**: `Authorities` are trusted for Picacho's connections (mail, calendar and contacts servers, single sign-on, PAC files) and `SMIMEAuthorities` for S/MIME signatures, beside the system's and the profile's own.
  Each entry is a file's full path (`.pem`, `.crt`, `.cer` or `.p7b`; on Linux and macOS owned by root and writable by no one else) or the certificate itself in PEM.
  Expired certificates and ones that aren't authorities are left out, at most 64.
  Settings → Network → Certificates lists them as **Trusted by your organization**, without Remove.
- **SingleSignOn**: the organization's identity provider for addresses at its `Domains`.
  Setting up an account at one of them by its servers (IMAP, POP3, JMAP or Exchange) turns on **Sign in with your organization** with this `Issuer` (an `https://` address), `ClientId` (the registration for Picacho;
  empty, the provider registers Picacho itself where it allows that) and `Scope` (empty: `openid email offline_access`), over what the domain's own configuration says.
  Domains hosted at Google or Microsoft still sign in with them.
- **SecurityLabels**: the security labels the composer offers, in this order, at most 64. Each is written as the SIO-Label header it sends (RFC 7444): `marking` (what people see), `fgcolor` and `bgcolor` (`#rrggbb` or a color name), and `type` with `label` for software that reads them.
  A text value, as Android's managed configuration may need, holds one a line. A label that can't be read is left out and named among the policy's problems.
  Nobody has to choose a label, and Picacho doesn't act on them: rules about labelled mail are the mail server's to enforce.

A policy only adds requirements to Picacho on that computer: someone with their own administrator rights, or a Flatpak user who removes the override, can still run Picacho without it.
