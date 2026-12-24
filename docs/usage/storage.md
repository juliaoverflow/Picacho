# Performance and storage

How the app stays responsive and where it keeps data.

`uniform_list` draws only visible message rows. Filtering runs on preloaded summaries. DNS, TLS, authentication, sync, MIME parsing, downloads, and delivery run on GPUI's background executor. Per-account serialization prevents concurrent network requests from overwriting each other's state while keeping rendering and input responsive.


IMAP lists every message in a mailbox from its first check: rows on screen are listed first, and the rest of the headers arrive in the background, 200 at a time, newest first, with no **Load more** step (see [SYNCHRONIZATION.md](SYNCHRONIZATION.md#catalog-and-placeholder-rows)).
Full MIME messages then download in the background in small batches (so other operations on the account are not blocked), newest first.
Opening a message that is not downloaded yet fetches it immediately. SQLite uses WAL mode and a mailbox/date index.
Credentials and OAuth tokens are stored in the system keychain, not SQLite. The local message cache and drafts are SQLite data in a directory restricted to the current user, unencrypted unless Settings → Privacy → **Encrypt the local database** is on (SQLCipher;
see Settings above).


On Linux and the BSDs, Picacho follows the XDG base directories: its data (accounts, the mail cache and everything else the app stores, with downloaded Local AI models in `models/` and emoji fonts in `fonts/`) in `$XDG_DATA_HOME/picacho` (`~/.local/share/picacho`);
its settings (`shortcuts.txt` and the `themes` folder) in `$XDG_CONFIG_HOME/picacho` (`~/.config/picacho`);
what can be fetched or made again (opened attachments' copies, senders' logos, fetched revocation lists) in `$XDG_CACHE_HOME/picacho` (`~/.cache/picacho`), safe to delete;
and its logs in `$XDG_STATE_HOME/picacho` (`~/.local/state/picacho`). The Flatpak uses the same folders inside `~/.var/app/tech.pinal.picacho` (`data/picacho`, `config/picacho`, `cache/picacho`, `.local/state/picacho`).
On macOS and Windows it keeps a folder of its own, `~/Library/Application Support/Picacho` or `%LOCALAPPDATA%\Picacho`, with `data/`, `config/` and `models/` in it, and writes its logs to `Picacho` in the user's temporary folder (`$TMPDIR`, `%TEMP%`).
The settings folder also holds `settings.json`, the app's settings (theme, accent, language, motion and contrast, link and privacy toggles, background and tray, system search, Local AI's switches), and the state folder (on macOS and Windows, the settings folder) `state.json`, how the window was left (panes open and their widths) and the accent worked out from the theme for widgets.
Both are JSON, may be edited (Picacho reads changes within a second), and hold only choices: anything with addresses, names or what was written (accounts, workspaces, rules, trusted sites, the app lock) stays in the database, which can be encrypted.
The logs are `picacho.log` and `background.log`, what the window's and the background process write about themselves when not started from a terminal (each set aside as `.old.log` past 4 MB).
Phones keep everything in the app's own data. Data, settings and models from earlier builds on macOS and Windows (`~/Library/Application Support/tech.pinal.picacho`, `%APPDATA%\pinal\picacho`) are moved there on first launch.
For development or isolated tests, set `PICACHO_HOME` to use one folder anywhere, with `data/`, `config/`, `models/` and `logs/` in it (nothing is moved into it), or `PICACHO_DATA_DIR` to put only the data elsewhere (its models are then kept inside it);
profiles (above) keep their data folders in `picacho-profiles` beside the default one, or `profiles/` in Picacho's own folder.
Account removal clears that account's local cache, drafts, and Keychain entry; it leaves server mail intact.
