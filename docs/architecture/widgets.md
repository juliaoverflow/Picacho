# Widgets

Widgets: `manage/widgets.rs` writes `widget-snapshot.json` (`snapshot`: each account's newest `messages_per_account` inbox rows and, from the `unread` index by date through `Store::newest_unread`, its newest unread ones however old, `account_messages`;
`MAX_MESSAGES` in all), which every host filters by account or the workspace (`filtered_*`).
The Windows 11 provider is `packaging/windows/widgets` (C#, .NET 8, Windows App SDK 1.6): `Cards.cs` turns a snapshot and a widget's `WidgetState` (account, unread only;
kept as the board's custom state) into each Adaptive Card template's data, with no Windows API, tested by `packaging/windows/widgets.Tests`;
`SnapshotReader` reads the file bounded and plain (no Markdown links); `WidgetProvider.cs` is the board's `IWidgetProvider`/`IWidgetProvider2` (the account chip's `cycleAccount`, Customize's `customize.json`);
`PackageRegistration.cs` registers the sparse package (`-RegisterPackage`, `-UnregisterPackage`, run by `picacho.wxs`'s custom actions).
`scripts/windows/Widgets.psm1` builds it per architecture, makes and checks the package (`AppxManifest.xml` with the build's architecture, version and signer) and writes the MSI's fragment for `INSTALLDIR\Widgets`.
KDE Plasma's widgets are `packaging/linux/plasmoids/` (QML, Plasma 6: Inbox, Unread Mail, Calendar, Packages, Receipts), each reading the snapshot through Plasma's executable engine (a shell command, its paths quoted: QML can't read local files) when its time and size (`stat -c '%y %s'`) changed, at most 8 MiB of it, filtering by account or the workspace's `shown` accounts as `filtered_*` does, with Picacho's words from the snapshot's `labels`.
`display/desktop.rs` installs them in `~/.local/share/plasma/plasmoids` from `PLASMOIDS` (its tests check that list against the folder), their names translated in `metadata.json` (`named`, as `scripts/release/l10n.py plasmoid` does for packages), unless the system's data folders (`system_data_dirs`, `$XDG_DATA_DIRS` less the user's own) have them, where it removes its copies;
likewise KRunner's plugin and its desktop entry (only one it wrote, marked `X-Picacho-Generated`).
