# Using Picacho

## Run

The ready-to-open macOS application is **`dist/Picacho.app`**.

```sh
open dist/Picacho.app
```

Or run from source:

```sh
cargo run --release --locked
```

With no accounts, Picacho opens a short setup: choose your provider, sign in, and your mail starts syncing. **Add Account** (in the sidebar, Settings, or the File menu) shows the same setup in a dialog.

The welcome screen also offers **Restore a backup or import from another app**, which opens Settings → Backup & Sync (below) before any account is added.

### Profiles

A profile is a separate set of accounts, settings and cached mail: work and home, or a test profile beside your own. Each runs as a Picacho of its own, so two may be open at once. The default profile is Picacho's usual data folder and is always there; others are made in `picacho-profiles` beside it (`~/.local/share/picacho-profiles` on Linux, `profiles/` in Picacho's folder on macOS and Windows), or an existing data folder is added as it is. `profiles.json` in Picacho's settings folder lists them, which one starts when none is named, and whether Picacho asks at startup.

- `picacho --profile Work` (or `PICACHO_PROFILE=Work`) opens a profile by name; `picacho --profile-manager` (or `-P` alone) shows the **Profile Manager** first: choose the profile to open (double-click opens it), make, rename or remove one (from the list only, or with its folder, which must hold a Picacho data folder or nothing), choose the one that starts by default, and **Ask which profile to open when Picacho starts**.
- Settings → **Backup & Sync** → Profiles does the same from inside Picacho; **Open** starts Picacho on another profile (or brings it forward if it runs). The profile open can't be removed from inside itself.
- `--data-dir` and `PICACHO_DATA_DIR` still name a data folder directly, profiles aside. Profiles other than the default keep their `settings.json` inside their folder; keyboard shortcuts, themes and Local AI's models are shared.

### The command line and AI agents

Scripts, launchers and window managers can ask Picacho for things with the `picacho` command (`picacho status`, `picacho search`, `picacho draft create`…), and AI agents (Claude Desktop, Cursor, VS Code, Antigravity) can connect to its MCP server, `picacho mcp`. What they may ask is chosen in Settings → Privacy → **Programs on This Computer**. Every command, the JSON other programs read, the MCP server's tools, resources and prompts, how to set it up in each agent, and what an agent never gets are in [The command line and the MCP server](usage/cli-mcp.md).

A fictional sample inbox is available for development and screenshots. It is compiled out by default; enable it with `cargo run --features sample-data` and choose **Explore a sample inbox** on the welcome screen.

## Topics

Each page is a reference for one area. Read only the one you need.

| Page | Covers |
| --- | --- |
| [Sign-in and connection security](usage/sign-in.md) | How accounts sign in, certificates, client certificates |
| [Settings, privacy and network](usage/settings.md) | General, background checking, app lock, encrypted database, proxies, error display |
| [Managed deployment](usage/managed.md) | Organization policies: required encryption and app lock, AI and cloud storage, proxies, authorities, single sign-on |
| [Sync, providers and servers](usage/sync.md) | POP3, IMAP, JMAP, Gmail API, Graph, Exchange, Sieve, push, aliases, diagnostics |
| [Folders, list, search and organizing](usage/mailbox.md) | Sidebar, filters, search, Search Everything, conversations, junk, archiving, Local Folders, notes and their links, snooze |
| [Reading, printing and attachments](usage/reading.md) | Reader, HTML, tracking protection, printing, attachments, accessibility, Read Aloud |
| [Composing and sending](usage/composing.md) | Composer, dictation, send options, signatures, replies, forwards, reminders |
| [OpenPGP, S/MIME and security keys](usage/encryption.md) | Keys, certificates, signing and encrypting |
| [Local AI, translation, summaries](usage/ai.md) | On-device models, daily digest, writing help, suggested replies, search by meaning, Ask Your Inbox, model servers |
| [Inbox control, categories, workspaces](usage/inbox-control.md) | VIPs, Screener, quiet hours, scheduled delivery, workspaces |
| [Calendar, contacts and tasks](usage/pim.md) | Sources, sharing, time-blocking, meetings, tasks |
| [Appearance, shortcuts, widgets, platforms](usage/appearance.md) | Themes, toolbars, default email app, iPad windows, palette, widgets |
| [Backup, import and settings sync](usage/backup.md) | Backups, archives, importers, Settings Sync, Maildir, Mbox |
| [Performance and storage](usage/storage.md) | Responsiveness, where data lives |
| [Plugins](usage/plugins.md) | WebAssembly add-ons: the side panel's tabs, badges, composer buttons, permissions, what confines them |
| [The command line and the MCP server](usage/cli-mcp.md) | `picacho` commands, JSON for programs, tiers for programs, MCP setup for Claude Desktop, Cursor, VS Code and Antigravity, what agents never get |

## Platform status

- The app is verified on macOS. The code builds for Windows (with OpenSSL built in), Linux and Android (`sh scripts/build-android.sh` finds Android Studio's SDK and newest NDK when `ANDROID_HOME`/`ANDROID_NDK_HOME` aren't set). Windows has a per-user installer (`scripts\bundle-windows.ps1`), built in CI for every pull request (unsigned) and signed by Pinal Tech in the beta and each release; its unit tests pass under Wine, but the app hasn't been tried on Windows itself. S/MIME drafts sync sealed to your own certificate, as OpenPGP drafts are to your key.

## Verification

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

The integration tests use local loopback servers and freshly generated, properly verified TLS certificates. They require `openssl` (included with the macOS developer environment) and permission to open local sockets. They do not contact live providers or send email to external recipients. `cargo test -- --ignored live` runs an opt-in discovery check against public autoconfig servers.

The tests cover IMAP sync/read/flags/atomic moves/cache reconciliation, SMTP STARTTLS authentication and MIME attachment delivery, POP3 TLS downloading and deduplication/local-folder preservation, MIME decoding, POP3 dot unstuffing and command validation, cache/account isolation, local drafts, PKCE generation, autoconfig/MX parsing, and headless UI tests of onboarding, settings discovery, and the account menu. OAuth against live Gmail and Microsoft accounts requires a user to sign in with their own application registration; it cannot be validated without that setup.

See [VERIFICATION.md](VERIFICATION.md) for the recorded checks and [SYNCHRONIZATION.md](SYNCHRONIZATION.md) for failure contracts, reference-client review and the reproducible Dovecot comparison.
