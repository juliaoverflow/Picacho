# Verification record

Environment: macOS on Apple Silicon, Rust 1.96.0, GPUI 0.2.2, GPUI Component 0.5.1.

Result: all nine automated tests passed; formatting and strict Clippy checks passed; the optimized `.app` built and launched successfully. The bundle is approximately 16 MB. An idle UI sample showed 0.0% CPU and approximately 92 MB resident memory; this is a point-in-time observation, not a frame-rate or load benchmark.

## Automated coverage

The suite exercises real TCP/TLS protocol exchanges with local servers. Test roots are injected only in `#[cfg(test)]` builds. Production uses the operating system's normal trust store; no certificate verification bypass is compiled into the application.

| Test | What it verifies |
| --- | --- |
| `imap_tls_sync_read_flags_move_and_reconcile` | Authenticated IMAP over TLS, header-only sync, lazy body download, read/star flag updates, atomic UID MOVE, UIDVALIDITY-aware IDs, and removal of messages no longer in a mailbox |
| `smtp_starttls_auth_delivery_and_attachment` | STARTTLS upgrade, authentication, sender and recipient envelopes, MIME delivery with an attachment, draft removal after acceptance, and local POP3 Sent copy |
| `smtp_pipelining_chunking_requiretls_and_sign_in_methods` | Pipelined MAIL/RCPT (the fixture answers only once all have arrived), BDAT without dot-stuffing, DATA with dot-stuffing on servers without CHUNKING, REQUIRETLS on MAIL and refusal where it isn't offered, CRAM-MD5 and LOGIN sign-in |
| `scram_sha_1_matches_rfc_5802`, `scram_sha_256_matches_rfc_7677_and_checks_the_server`, `cram_md5_matches_rfc_2195` | SASL mechanisms against the RFCs' examples, and refusal of a server that can't sign SCRAM or extend the nonce |
| `other_addresses_send_through_their_own_server` | A sending address's own SMTP server, sign-in name and envelope sender are used, not the mailbox's |
| `sent_copies_that_failed_are_saved_later_once` | A Sent copy refused by the server waits and is saved later, and one already in Sent (by Message-ID) isn't saved again |
| `send_later_waits_in_drafts_until_due` | Scheduled drafts wait with their time, aren't sent early or while their account can't sign in, and say why when sending fails |
| `pop3_tls_download_is_deduplicated_and_local_moves_survive_sync` | TLS POP3, stable UIDL deduplication, cached MIME reads, and preservation of local archive/read changes across sync |
| `pop3_loopback_uidl_and_dot_unstuffing` | UIDL parsing and POP3 dot unstuffing |
| `parses_mime_body_and_attachment` | Encoded headers, UTF-8 subject, plain text, attachment filename and decoded size |
| `html_does_not_display_script` | HTML-to-text conversion excludes script/style contents |
| `rejects_pop_command_injection` | Newline-bearing POP3 commands are rejected |
| `cache_roundtrip_and_account_isolation` | SQLite cache and raw MIME round trips, folder projections, account isolation, reconciliation, and draft persistence |
| `pkce_is_url_safe_and_correct_length` | OAuth PKCE verifier/challenge encoding |

## Native UI walkthrough

The application is launched as a macOS `.app` and inspected through its actual rendered window.
The walkthrough checks initial layout, typing/search, message selection, compose fields, draft saving and reopening, folder navigation, account forms, validation, light/dark appearance, and keyboard shortcuts.
It uses a separate data directory (now `PICACHO_DATA_DIR`) so test drafts and preferences do not enter the user's normal profile.

The saved draft was confirmed after restarting the application, with its recipient, subject, and body preserved. The account form rejected a missing email address before attempting any network connection. Both appearance modes were inspected in the running release app.

## Limits of verification

Local protocol tests cannot validate a particular provider's tenant policies, consent configuration, password, or OAuth registration. Live Gmail and Outlook OAuth consent/token refresh require the user's credentials and registered client. No real mailbox was connected and no external email was sent during development.

## Picacho update (October 24, 2026)

Rename to Picacho, provider list, Pinal sign-in, Settings, and menu bar. `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, and `cargo test --locked` pass (18 tests, 1 ignored live test).
New tests cover the provider list and discovery fallback, the Add Account dialog, theme color and per-mailbox settings persistence, ID-token addresses, the loopback callback rejecting a forged state, and IMAP STARTTLS with a date-limited sync window.
The release `.app` builds and launches. The redesigned screens were not inspected visually in this pass, and browser sign-in was not run against live Google, Microsoft, or Pinal servers.

## Three-unit reorganization (October 26, 2026)

Verified on Linux x86_64 with Rust 1.96.0. `cargo fmt --check`, strict Clippy for all targets, `cargo build --locked`, and `cargo test --locked -- --test-threads=1` pass: 27 passed, 1 opt-in discovery test ignored.
The protocol tests used real loopback sockets and verified TLS certificates. The Linux GPUI dependency compatibility fix is recorded in ARCHITECTURE.md;
no third-party source files were patched. The refactor preserves the existing database format, cache identities, and GPUI action namespace.

## Synchronization reliability (October 26, 2026)

Linux x86_64, Rust 1.96.0: formatting, strict all-target Clippy, and the full suite pass (41 tests passed, 2 opt-in checks ignored).
Local fault coverage includes incomplete/failed IMAP snapshots, transient reconnect, expunge races, missing/reset UIDVALIDITY, unsolicited flags, cleanup disconnects, partially accepted bulk changes, invalid/duplicate POP3 UIDL rows, interrupted RETR, repair of a summary without raw data, transactional database failures, dot unstuffing, response-size limits and command deadlines.

The opt-in Dovecot comparison also passes: Dovecot 2.4.1-4 (7d8c0e5759), verified loopback TLS, isolated Maildir, Picacho versus Python imaplib/poplib UID/flag/body-hash results.
IMAP moves, POP3 deduplication and local-folder preservation were exercised. Thunderbird and NeoMutt source reviews and exact reproduction instructions are recorded in [docs/SYNCHRONIZATION.md](SYNCHRONIZATION.md).
Full desktop clients were not run against real user accounts.

## Responsive Display (October 26, 2026)

Formatting, strict all-target/all-feature Clippy, normal and sample-data builds pass. Both default and `sample-data` full test configurations pass with 45 tests and 2 opt-in checks ignored. The separate Dovecot comparison passes as well.

Four new GPUI tests cover eight viewport sizes from 1440×1000 to 360×320: settings bounds, wrapping synchronization choices, scrolling to account controls, locked-reader toolbar/password sizing, scrolling to Unlock, inline blank-input feedback and focus, narrow-reader Back navigation, bulk-selection controls, compose footer actions, onboarding and Add Account.
Existing UI interaction tests also pass.

The native Linux GPUI application launched under Xvfb/Mesa; general and account settings were visually inspected at 1440×1000, 640×480 and 360×320.
Long account names, horizontal account navigation and wrapping controls were checked using an isolated profile with synthetic accounts.
Native encrypted-message unlocking was not exercised against a live Pinal account;
its pane layout/interaction is covered by the headless GPUI tests. See [docs/DISPLAY.md](DISPLAY.md).

## Mailbox errors and independent synchronization (October 26, 2026)

Linux x86_64, Rust 1.96.0: formatting, strict all-target/all-feature Clippy,
default and `sample-data` builds pass. Both complete test configurations pass:
50 passed, 2 existing opt-in checks ignored. Protocol tests require local socket
access; they use verified loopback TLS and do not contact real mail providers.

New tests cover cached Keychain denial and explicit retry, account isolation,
actionable IMAP authentication rejection without automatic replay, preservation
of cached mail/drafts after failed reauthentication, sidebar warning clicks in
expanded/collapsed modes, account-only details, clearing resolved failures without
losing unrelated SMTP/change failures, and coalesced polling while other UI work
is busy. Existing snapshot, protocol, encryption, responsive-layout and bulk
rollback checks continue to pass.

The native client was built and launched under Xvfb/Mesa with isolated profiles.
First-run onboarding, a mailbox with unavailable Keychain credentials, its red
sidebar warning and account-details/recovery panel, and General settings were
inspected. No real account was connected or external email sent. macOS signing,
Keychain ACL prompts, and live browser reauthentication cannot be exercised in
this Linux environment. The bundle script accepts a stable signing identity;
the README documents why ad-hoc rebuilds can change Keychain access identity and
how to verify the remaining macOS behavior.

## Interactive HTML email (October 26, 2026)

Linux x86_64, Rust 1.96.0: default and `sample-data` builds and full suites pass
(57 passed, 2 existing opt-in checks ignored in each configuration). Formatting
and strict all-target/all-feature Clippy pass. The unchanged ignored checks need
live discovery or a separate Dovecot installation.

New coverage exercises decoded HTML/plain alternatives, attachment exclusion,
old-cache compatibility, actual Blitz CSS painting, pointer-driven disclosure
expansion, long-message/HiDPI visible-tile rendering, per-email toggle clicks,
independent account/message choices, persisted defaults and overrides after
reopening, and narrow-window settings/controls. A loopback HTTP server verifies
that blocked HTML makes zero requests, enabling remote content loads CSS imports,
fonts/background/image resources, and requests carry no cookies or referrer.
Filesystem/unsafe URL schemes are refused; embedded data resources remain local.
The existing Pinal encryption test now also encrypts and opens HTML, verifies that
SQLite retains only encrypted raw mail and no readable HTML, restores HTML from
memory on reload, and discards it on locking even with a denied Keychain entry.

The native GPUI client ran under Xvfb/Mesa with an isolated synthetic profile.
HTML formatting/tables, disclosure expansion, plain-text switching, per-message
remote loading and the global Reading tab were visually inspected. The loopback
server received no request while blocked, then received the SVG request when
remote content was enabled. Reading settings and reader scrolling were checked
at 1440×1000, 640×480 and 360×320. No real mail account was connected. Native
macOS/Windows builds and OS browser/Keychain integration were not exercised here.

The renderer embeds Blitz 0.3.0-beta.7's DOM/HTML/paint crates without its standalone
shell or unrestricted network client. The scoped Stylo derive patch needed to
compile alongside GPUI is documented in
[Picacho-Patches](https://github.com/pinaltech/Picacho-Patches/tree/HEAD/stylo_derive); Linux's
Fontconfig API features are aligned in Cargo.toml.

## Incremental sync and Gmail limits (November 5, 2026)

Verified on macOS (Apple Silicon). `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test` pass: 70 passed, 2 ignored (live discovery, Dovecot not installed).
New tests use a scripted CONDSTORE + X-GM-EXT-1 server over local TLS: an unchanged mailbox costs one SELECT;
new mail and flag changes use `UID FETCH n:*` and `CHANGEDSINCE` with no SEARCH;
a removal falls back to one SEARCH; everything uses one sign-in. Placeholder rows fill on demand;
each Gmail message downloads once across labels; a `[THROTTLED]` reply pauses background work without contacting the server.
A GPUI test draws placeholder rows and checks that they cannot be opened, selected or matched by filters.
Eight reliability tests had been failing on macOS because their fixture's accepted sockets inherited non-blocking mode;
the fixture now clears it, and they pass. Gmail's pre-login CAPABILITY was checked live (it lists `X-GM-EXT-1`);
CONDSTORE is detected after sign-in at runtime and was not checked against a live Gmail account.
The debug app launched with an empty profile; the new rows were not inspected against a real mailbox.

## Review fixes for subscriptions and sender checks (November 12, 2026)

Rust 1.98 is now the minimum: mail-auth 0.14 and later depend on mail-parser 1.0, which requires it.
Older mail-auth releases need the same mail-parser, so pinning one would not help;
`rust-version` in Cargo.toml and the README say so. Verified on macOS (Apple Silicon) with Rust 1.98.0: `cargo build --locked --all-targets` and `cargo test --locked -- --test-threads=1` pass: 143 passed, 2 ignored.
Strict Clippy reports three lints in code this change does not touch (`forwarding.rs`, `ui.rs` nickname input, `html/document.rs`), and `cargo fmt --check` was already failing before it.

Unsubscribing trusts List-Unsubscribe only as far as a DKIM signature from the From address's domain covers it (RFC 8058).
The newest of a sender's last five messages with a signed header is used, so a forged message can't redirect it;
one click is used only when List-Unsubscribe-Post is signed too. Everything else asks first, naming the address or page.
A mailto goes to one plain address with a fixed body; extra recipients, `cc`/`bcc` and the body are ignored.
Junk and Trash are never offered, and one-click redirects must stay on HTTPS. Tests sign messages with RFC 8463's example key and check forged, replayed, unsigned and other-domain headers, and a GPUI test checks that Cancel sends nothing.

Sender checks (SPF, DKIM, DMARC) now wait for Check sender in a message's details, since each lookup reaches the sender's DNS when it is made.
A message over a week old whose signature no longer verifies, or whose key is gone or revoked, reads "couldn't verify (key may have changed)" rather than failed;
a changed body still fails. Exchange Online's internal hops (2603:10a6, 2603:10b6 and 2603:1096, named in Microsoft's domains at both ends) are skipped when finding where mail arrived, so SPF checks the sender's server.
An unclosed `<head>` ends at `<body>` or block content, and previews decode entities once.
The one-time subscription pass works in batches of 100.

Not verified here: keyring 4 finding Secret Service passwords saved by keyring 3 on Linux (the backend moved from dbus-secret-service to zbus); this needs a check on a Linux desktop.

## Security keys, brand logos and more alias services (November 27, 2026)

Verified on Linux x86_64 with Rust 1.100: `cargo build`, `cargo check --features sample-data`, `cargo check --target x86_64-pc-windows-gnu`, `cargo check --target aarch64-linux-android --lib` and `cargo test` pass (1280 passed, 17 ignored).
Strict Clippy reports no lints in the files this change adds or edits; lints remain in code it doesn't touch (`composer.rs`, `views.rs`, `summary.rs` and others), and `cargo fmt --check` was already failing before it.

Tests cover: Fastmail's Masked Email against a fake account (listing without deleted addresses, making with a prefix, turning off, describing, deleting, refused updates, sessions that lack the capability or HTTPS) and reading a new Duck Address;
BIMI with real, published mark certificates kept as fixtures (PayPal's VMC from DigiCert, SSL.com's CMC), checked at fixed times: chain to the bundled roots, expiry and not-yet-valid, another domain, a chain to no known root, VMC versus CMC, the embedded gzipped SVG drawn as PNG, and logos that reach outside themselves refused;
logos shown only for messages that passed an enforced DMARC; S/MIME decryption with the private key behind the token interface for RSA and EC (P-256, ECDH with X9.63 and AES key wrap) recipients and AES-CBC and AES-GCM content, encrypted by OpenSSL's CMS;
RSA and ECDSA SignedData written for a token and checked by the existing reader;
a locked OpenPGP card passed over without asking; keyring cards counting as your key without anything secret kept;
the PIN cache.

Not verified here: no OpenPGP card, YubiKey or PKCS#11 token was connected, so the PC/SC loader (`sync/pcsc.rs`), openpgp-card's signing and decryption on a card, and cryptoki against a real module (OpenSC, ykcs11) were not exercised;
nor were macOS's PCSC framework or Windows' WinSCard run (Windows only compiles).
Fastmail and DuckDuckGo were not contacted with real accounts, and DuckDuckGo's address endpoint is the one its browser extensions and password managers use, not a documented API.
BIMI lookups and certificate fetches were not run against live DNS by the tests.

## Junk filter on this computer (November 29, 2026)

Verified on Linux with Rust 1.100.0: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo check --locked --features sample-data` and `cargo test --locked` pass (1688 passed, 21 ignored).

Tests cover the server header parser (SpamAssassin's status, level and hits forms, Rspamd's result line and milter action, Microsoft's SCL in both headers, bare flags, the preference for a spam verdict among several filters, keys matched only at word starts, values cut at 4 KB, and NaN, infinite and out-of-range scores refused);
that only the topmost header counts, read through `parse_message` from a message carrying a forged "No" below the server's "Yes";
the verdict kept with the cached row, nothing stored without one, and an unreadable saved verdict losing only itself.
The tokenizer is checked for senders, domains, subjects, linked sites, long words and ideographic scripts, and for its 500-token bound on a 20,000-word message;
hashes for depending on the salt and its length; the chi-squared score for junk, good, mixed and unknown evidence, and for 5,000 clues without underflow.
The store's tests teach, reteach the other way (taking back exactly what the first lesson added), forget, reset and bound token lists, including a torn blob.
The judge is taught a dozen messages each way through a real store and backend: it judges nothing before, then calls new junk junk and new good mail good, spares starred mail, accounts left out and the filter off, judges mail moved out of Spam as taught, and by its words again once forgotten;
trusted headers junk mail, a server's "not spam" never spares it, and taught junk stays junk.
Organizing's test checks junk going to Spam before any rule while blocked senders still go to Trash.
GPUI tests turn the filter on from Settings (saved), learn from the account's Spam and read inbox mail, set a server's trust rule (a filter left out, a score of 5, saved), ask before forgetting, and show the reader's banner only on mail the server's filter called spam.
IMAP's listing is checked to ask for every header the parser reads.

Not verified here: real SpamAssassin, Rspamd and Microsoft 365 servers' headers beyond the documented formats tested, and JMAP servers other than the test fake answering `header:…:asText:all` properties (RFC 8621 §4.1.3 requires them).

## Instant notifications on iPhone and iPad (December 1, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass (2215 passed, 25 ignored);
the library type-checks and passes Clippy for `aarch64-apple-ios` (with a stand-in C compiler for the C dependencies' build scripts, as no iOS SDK is installed here) and for `aarch64-linux-android` through cargo-ndk, with no lints in this crate (gpui-mobile, a patched dependency, has two "unnecessary unsafe" warnings of its own).
The relay (`relay/`, its own lockfile) passes `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` (20 passed).

Tests cover: the relay's sealed endpoints (round trip, every byte tampered with refused, another relay's key, key rotation, Graph endpoints apart from Web Push's, malformed registrations);
VAPID (RFC 8292 and the scheme before it, wrong audience, expired, lasting over a day, another key, a tampered token, keys off the curve);
Web Push headers (TTL, Urgency, Topic, the `aes128gcm` encoding, short bodies);
APNs payloads within 4 KiB (bodies too large go flagged without them), provider tokens signed and verifiable, APNs' answers mapped (410 and `BadDeviceToken` to `410 Gone`, throttling, failures);
the HTTP API end to end with a fake APNs (register, push, idempotent endpoints, limits, 413/415/404/405, VAPID-restricted endpoints, Graph's validation echo and its `202` with the push delivered after);
the rate limiter's refill and bound. In the app: the relay client (https only but for loopback, endpoints only on the relay's own origin and push path, a refusal's reason);
payloads read from APNs' `userInfo` (version, instance, base64 and its bounds);
endpoints kept and bounded; a JMAP account registered with the relay (device token, instance, VAPID key) and subscribed to its endpoint, kept so the relay isn't asked again, a verification pushed through the relay answered quietly, a change and a push too large for APNs checked, a cancelled check, another device's message and an unknown account refused, and everything removed when turned off;
a Graph account's inbox subscribed to the relay's endpoint, kept, extended within a day of expiring, made again where Graph lost it, checked by a push and unsubscribed when turned off (against the Graph fake);
the store moved into the App Group container, an encrypted one kept in or moved back to the app's own, leftovers put aside;
keychain items moved over to the shared, after-first-unlock item as they're read, writes and removals covering both (keyring-core's mock store);
a second process's writes noticed through `data_version`, and its opening leaving an encryption switch alone;
the write activity on while writing and ended after; push state left out of backups;
the Notification Service Extension's stand-ins covering every function the library calls in the app's Swift.

Not verified here: nothing on Apple's side was built or run. Swift, Objective-C and `project.yml` weren't compiled (no Xcode or XcodeGen on this machine;
the YAML, plists, string catalogs and `HostStubs.c` were checked for syntax only), no APNs key or device was used, and the relay wasn't run against APNs, a JMAP server's real pushes or Microsoft Graph.
Still to check on a device: the extension linking `libpicacho.a` with dead code stripping and staying within its memory, iOS letting the app be suspended with the store open in the App Group container (WAL readers) and the write activity's background time, Keychain access from the extension while locked (after first unlock), the filtering entitlement dropping pushes that brought nothing, and Apple's `aps-environment` detection from the provisioning profile.

## Signed Windows builds in CI and releases (December 1, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check` (after formatting one line in `display/ui.rs` that was already off), `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2280 passed, 27 ignored);
no Rust changed. The workflows pass actionlint 1.7.9. The PowerShell (`scripts/bundle-windows.ps1`, `scripts/windows/Signing.psm1` and its tests) parses, and PSScriptAnalyzer's syntax, command and type compatibility rules find nothing for Windows PowerShell 5.1 or PowerShell 7.
`scripts/windows/Signing.Tests.ps1` passes under PowerShell 7.5.4 on Linux (67 passed).

The tests cover: choosing how to sign (none, Artifact Signing, a certificate in the store, a .pfx, and which variable wins), signing required but not set up, and an expected signer required with it;
Artifact Signing's endpoint (https, only `<region>.codesigning.azure.net`, no path, port, query or user name), account and profile names, its own timestamp server kept, one Azure credential excluding the others, and the dlib's metadata;
timestamp URLs (http(s) only, no user name, no spaces); thumbprints and store names;
signtool's arguments for each way, a .pfx's password passed but never shown; signature checks (valid, timestamped, the expected subject compared as a distinguished name but with its case, the expected thumbprint, unsigned files);
and signing end to end with a stand-in signtool and signature reader: one signing for several files, tried again after failing and failing after three tries, a file signed by someone else or left unsigned after signing, a missing file or signtool.
The pinned packages were checked: Microsoft.ArtifactSigning.Client 1.0.151's and WiX 5.0.2's SHA-256 as downloaded from nuget.org, and the dlib's Authenticode signature (Microsoft Corporation, with an RFC 3161 timestamp) read with OpenSSL.

Not verified here: nothing ran on Windows or on GitHub's runners. signtool, the Artifact Signing dlib, Get-AuthenticodeSignature, WiX and the workflows' Windows jobs weren't run, and no Azure Artifact Signing account, certificate or OpenID Connect sign-in was used, so the first beta after the `windows-signing` environment is set up is the first real signing.
On Windows, the tests also check a real Microsoft signature (the SDK's signtool.exe);
that part was skipped here. The Windows 11 Widgets provider (`packaging/windows/widgets`) wasn't part of the MSI then (see below).

## Windows widgets in the MSI, ARM64, and per-account Inbox and Unread widgets (December 1, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2284 passed, 27 ignored;
in one earlier full run `display::biometric::fprintd::tests::three_misses_give_up_and_five_lock_the_reader` and `display::ui::scenes_tests::restored_scenes_get_their_drafts_back` failed and both passed when run again: the fprintd test fails whenever it runs beside the scenes test, through its process-wide miss count, untouched here).
The widgets' C# (`packaging/windows/widgets`) builds with the .NET 8 SDK 8.0.428 on Linux (`EnableWindowsTargeting`) for `win-x64` and `win-arm64`, locked to `packages.lock.json`, with the recommended analyzers and warnings as errors: no warnings;
`dotnet publish` makes the self-contained folder (214 files, about 110 MB) for each.
`packaging/windows/widgets.Tests` passes (16 passed). The workflows pass actionlint 1.7.9.
The PowerShell parses and PSScriptAnalyzer 1.23.0 finds nothing beyond style rules the scripts already don't follow (Write-Host, verbs), and nothing for its syntax, command and type compatibility rules for Windows PowerShell 5.1 and PowerShell 7.
`scripts/windows/Widgets.Tests.ps1` (13 passed) and `Signing.Tests.ps1` (67 passed) pass under PowerShell 7.4.6 on Linux.
WiX 5.0.2, under Wine 11.23 with the Windows .NET 8 runtime, compiles and links `picacho.wxs` with a fragment from `New-PicachoWidgetsWxs` for x64 and ARM64 (every reference resolved: `WIDGETSDIR`, `WidgetsExeFile`, the custom actions and their sequence);
it then failed making the cabinet (`wixnative.exe`: invalid handle, with or without the new compression level), Wine's doing, so no MSI was written here.

The tests cover: in Rust, each account keeping its newest inbox mail and its older unread mail however busy another account is (a quiet account's three messages beside a busy one's 80;
three unread messages older than its newest 25), All Accounts still newest first, the share shrinking with many accounts and bounded in all, `Store::newest_unread` (an account's and mailbox's alone, newest first, no bodies, from the `unread` index without sorting) and an older `unread` index made again with dates, once.
In C#: a widget's state (this version's JSON, an earlier version's account id, broken, non-object, too long, too deep or wrongly typed state as the default, control characters and over-long ids refused, round trips) and a customization card's inputs;
the snapshot read with nulls, rows and text bounded, Markdown links and template expressions broken, sizes and depths refused;
the Inbox widget set to one account (its mail, unread count, chip, links to its inbox and composer, ids escaped), unread mail alone (and its empty text), All Accounts as the workspace's (a hidden account's mail and packages left out, named for the workspace or the only account), the Unread Mail widget per account (count, Picacho's words for it, latest unread and its link), a removed account falling back to All Accounts, the chip's cycle, Packages and Receipts per account with their totals, the customization card (choices, selection, unread only for the Inbox alone), Picacho's own words, every template's expressions present in its data and every template drawn, and the snapshot file read again only when changed with the last good one kept.
In PowerShell: architectures, MSIX versions from Cargo.toml's, the Windows App SDK version agreeing with the manifest's runtime, the manifest given the build's architecture, version, publisher (the unsigned OID when unsigned) and runtime version, with Customize on the four account widgets, bad versions, publishers and runtimes refused, a DTD refused, a package's identity read from its zip, stable GUIDs, the WiX fragment (every file, one component per folder with an HKCU key path and RemoveFolder, unique valid ids, nested folders, deterministic, unsafe names refused, escaping), and the folder digest the release jobs compare.

Not verified here: nothing ran on Windows. The provider wasn't started by the Widgets Board, `PicachoWidgets.exe -RegisterPackage` and `-UnregisterPackage` (PackageManager, the unsigned-package option, the Windows App SDK runtime's installation), makepri, makeappx, signing the widgets and their package, WiX's binding and ICE validation, the MSI's custom actions (on install, repair, upgrade, uninstall and rollback), and the ARM64 cross-build of `picacho.exe` (OpenSSL, ring and GPUI for `aarch64-pc-windows-msvc`) weren't run;
the workflows' Windows jobs are their first run. Still to check on Windows 11: that the board lists the five widgets and shows Customize on four, that a sparse package's COM server started by the board has package identity without a `msix` element in the exe's manifest, that `Get-AuthenticodeSignature` verifies the signed MSIX in the signing job, and the self-contained provider's start time.


## KDE Plasma's Unread Mail widget, and the .deb, .rpm and AppImage (December 1, 2026)

Verified on Linux x86_64 (CachyOS, KDE Plasma 6.8.3) with Rust 1.100: `cargo fmt --check`, `cargo check --locked`, `cargo check --locked --features sample-data`, `cargo clippy --all-targets --locked -- -D warnings` (and for `x86_64-pc-windows-gnu`) and `cargo test --locked` pass (2307 passed, 27 ignored;
in one earlier full run `sync::oauth::tests::loopback_callback_ignores_forged_state` failed with a reset loopback connection and passed when run again, untouched here).
The release workflow passes actionlint 1.7.9 (without shellcheck). `qmllint` finds nothing in the widgets, and each of the five loads in `plasmoidviewer` (offscreen, a scratch home and a made-up snapshot) without a QML error.

Checked by hand: the Unread Mail widget's count, account name, subtitle, newest unread message and Plasma status for All Inboxes, each account, an account the workspace hides (counted only when chosen, its mail left out of All Inboxes) and a removed one (All Inboxes again), with nothing unread (status passive: hidden in the tray) and with the workspace's name;
the Inbox widget likewise, with its links. `scripts/package-linux.sh` built the `.deb` (with Arch's dpkg-deb 1.23.11, and without it by `ar` and `tar`, both read back by dpkg-deb: control fields, every file root's, modes, the Plasma widgets' translated metadata at this version) byte for byte the same twice, and the AppImage, which started on its own (`--widget-json` in a scratch home).
The AppImage's verification window, run in `kwin_wayland --virtual` with the working folder and variables `prepare_webview` sets, ran the AppImage's WebKitWebProcess and WebKitNetworkProcess (not the system's), loaded its injected bundle, glib-networking and GnuTLS, and held HTTPS connections to Proton's verification page.
Picacho itself, built from this tree and run from the AppImage in that compositor with a private session bus and home, wrote its desktop entry starting the `.AppImage` file (not the folder it mounts) and installed the five widgets and KRunner's plugin;
run again with a staged package's `/usr/share` in `XDG_DATA_DIRS`, it removed all of them.
The tests cover the AppImage found only by the executable inside it (another AppImage's variables, relative or missing paths and a file name with a line break refused), the webview's variables for what the AppImage holds, every file in `packaging/linux/plasmoids` installed (and nothing else), each widget's names and version, a packaged widget replacing Picacho's copy, only desktop entries Picacho marked removed, and the system's data folders without the user's own or relative ones.
The script refuses bad formats, pre-release versions, labels, update information and build folders, and its pinned downloads (appimagetool 1.9.1, runtime 20251108) are checked by SHA-256.

Not verified here: nothing ran on Ubuntu, Debian, Fedora or openSUSE, nor on aarch64.
dpkg-shlibdeps (no dpkg database here) and rpmbuild's library dependencies weren't checked: Arch's rpm 6, run from a folder of its own, found none even for a one-file spec, so the script's check stopped the `.rpm` here as it should;
the workflow's `linux-packages` job (Ubuntu 22.04 build, the `.deb` installed there, the `.rpm` and AppImage on Fedora) is their first run, and Picacho hasn't been built on Ubuntu 22.04 before (its libraries are older than the Flatpak's GNOME 51).
The AppImage was built from this system's libraries (which have no GdkPixbuf loaders of their own, and needed patchelf 0.18.0 from NixOS's release), not Ubuntu 22.04's;
WebKit's patched helper folder there is `/usr/lib/<triplet>/webkit2gtk-4.1`, which `appdir.py` finds the same way.
Proton's CAPTCHA wasn't solved, and Plasma's real panel and system tray (the badge's size, the passive status hiding it, the popup) were seen only through the offscreen viewer's logs.

## Copied sign-in codes marked sensitive on every system (December 1, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2312 passed, 27 ignored;
in one earlier full run `display::biometric::fprintd::tests::three_misses_give_up_and_five_lock_the_reader`, which shares a static miss counter with its neighbors, failed and then passed alone three times and in the next full run, untouched here).
The binary passes Clippy with `-D warnings` for `x86_64-pc-windows-gnu` and for `aarch64-apple-darwin` (with a stand-in C compiler that preprocesses with clang and writes empty objects, and an empty `shaders.metallib`, as no macOS SDK is installed here;
this also showed two dead-code warnings for `NativeModel`, used on macOS only by tests, now allowed there outside tests);
the library passes it for `aarch64-linux-android` through cargo-ndk; `scripts/check-ios-secret-clipboard.sh` passes for `aarch64-apple-ios`.

Tests cover: what may be copied (empty, too long, newlines, carriage returns, escapes and NUL refused, the clipboard left alone);
a copied code cleared once `LIFETIME` has passed and not a second before; something copied since left on the clipboard;
and a later copy lasting its own lifetime, not cleared by an earlier copy's expiry (all through GPUI's test clipboard, which the unmarked fallback uses).

Not verified here: nothing ran on macOS, iOS or Windows, and Picacho's own clipboard wasn't checked on this computer's desktop (left alone: the copy would have replaced what was on it).
Still to check by hand: on macOS, `pbpaste` and a clipboard manager (Maccy) seeing the code without recording it, and Universal Clipboard not offering it to an iPhone;
on iOS, the code pasting in Safari and gone after two minutes, and not offered to a Mac;
on Windows, Win+V's history and cloud clipboard leaving it out; on Linux, `wl-paste --list-types` listing `x-kde-passwordManagerHint` under KDE Plasma (data-control) and Klipper not recording it, the code pasting on GNOME (no data-control, so arboard's X11 through XWayland) and inside the Flatpak (no X11 socket alongside Wayland, so the unmarked fallback), and the clipboard cleared after two minutes in each.

## Client certificates for JMAP, Exchange, CalDAV, CardDAV and LDAP (December 2, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2450 passed, 27 ignored). The binary passes Clippy with `-D warnings` for `x86_64-pc-windows-gnu`, and the library for `aarch64-linux-android` through cargo-ndk.

Tests cover: web clients presenting an account's certificate to a server that refuses the handshake without one, verified through an authority, under an exception (the lenient connector carries it), and through the second handshake made while other servers have exceptions;
refused without it and for `Tls::public` (servers others name), and `Tls`'s debug form never showing the key;
an LDAPS directory asking for a certificate signed in to with SASL EXTERNAL (no DN, no authorization identity), staying anonymous where EXTERNAL isn't supported, refusing on invalid credentials, and nothing sent over a plain connection;
a calendar feed over HTTPS asking for a certificate, refused without one, a wrong password keeping nothing, the certificate tried once before it's kept, then presented when the calendar is read (the event read), kept when the server's settings are written again, gone from the keychain once removed or the source disconnected;
sources signing in as a mail account presenting the account's certificate and taking none of their own, API sources neither;
which accounts take one.

Not verified here: nothing ran on macOS, iOS or Windows, and no real JMAP, Exchange, CalDAV, CardDAV or LDAP server asking for a certificate was tried.
Still to check by hand: an Exchange Server with IIS client certificate mapping (Autodiscover, EWS and streaming notifications), a JMAP server behind a proxy requiring certificates (WebSocket push included), Nextcloud or Radicale behind nginx `ssl_verify_client on`, and OpenLDAP with `TLSVerifyClient demand` and an `authz-regexp` for EXTERNAL;
and the Settings → Calendar and Contacts → Client certificates group on each desktop.

## Event and task notes on several lines (December 2, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo check --locked --all-targets`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2603 passed, 29 ignored).

Tests cover: a task's notes opened with their line breaks and taller than a one-line field;
Enter adding a line, Tab moving focus without changing the notes, and Ctrl+Enter (`secondary-enter`) saving the Tasks editor and the event editor;
an event's notes kept, as a multi-line field, when the editor moves to its own window and back;
notes over 1 MB refused with the editor left open; cleaning (CRLF, lone CR and Unicode separators to `\n`, control characters dropped, tabs kept, trailing blanks trimmed, the limit counted in bytes as saved);
and iCalendar's TEXT escaping every line break, a lone CR included.

Not verified here: nothing ran on macOS, Windows, Android or iOS, and the fields weren't tried by hand in a running window (growing to 12 lines and scrolling, ⌘↩ on a Mac, the phone keyboard's Return key adding a line).

## Security and performance review fixes (December 3, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass (2624 passed, 30 ignored);
the binary passes Clippy with `-D warnings` for `x86_64-pc-windows-gnu`, and the library for `aarch64-linux-android` through cargo-ndk;
the Android app's Java compiles (`:app:compileFdroidDebugJavaWithJavac`). The relay passes `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` (33 passed).
Picacho-Patches' blitz-dom passes its SVG tests (12, with the patched stylo) and `scripts/vendor.sh check blitz-dom`.
Cargo.lock gains blitz-dom's `imagesize` edge (a crate already locked). `cargo test --target x86_64-pc-windows-gnu` doesn't build here, for an unused `mut` in `manage/shares.rs` that this change doesn't touch.

Tests cover: an `<svg>` whose `<desc>` holds an HTML raw text element with an `<image>` in its text reaching usvg as text (fails without both fixes), its pictures sharing the email's pixel budget, the SVG guard refusing what it can't read and its XML parser being usvg's (Cargo.lock);
SCRAM refused when the server accepts before its first challenge or after a failed step;
a client certificate presented to a server showing the excepted self-signed certificate and never to an impostor, over plain TLS and web clients (a server recording what it was sent);
S/MIME's key usages from DER against a Netscape Comment written to look like them;
a backup restoring S/MIME identities without their PKCS#11 library and refusing unsealed credentials;
PDF image bombs bounded by the allowance and by tries; tar sizes that can't be padded;
`.gz` inflating within the archive's allowance; Takeout entries kept and read back from memory;
a LITERAL+ literal's content not split; entries quoted where they need it; xCal names never markup and nesting bounded;
OpenPGP signatures naming absent keys trying none; `split_quoted` on 200,000 quoted lines;
local index moves with non-ASCII names; the relay's protocol sniffing (silent clients dropped, bytes read again), LRU limiter under floods, IPv6 /64 keys, trusted proxies, unsigned pushes not using up a VAPID endpoint, device limits, the sandbox gate, sealed topics by name (format 1 still opened), and provider tokens refreshed once.

Not verified here: nothing ran on macOS, iOS or Windows. The iOS changes (`main.m`'s waker tokens, the Notification Service Extension's copy, `Shares.swift` off the main thread, the share extension's `share.json`) weren't compiled (no iOS SDK).
No real APNs connection was made (the relay's client now has its timers; its handshake path has no test), and no real Exchange NTLM or Kerberos server, UnifiedPush distributor, Flatpak with and without `--device=all`, or KDE Plasma widget was tried.

## Look-alike sender warnings (December 4, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo check --locked` and `cargo clippy --all-targets --locked -- -D warnings` pass;
`cargo test --locked` has 3112 passed, 2 failed, 31 ignored. The two failures are `i18n::tests::every_translation_has_every_english_message_with_englishs_variant_words` and `every_message_formats_without_errors_in_every_language`: the complete languages don't have the 11 new English messages yet (`links-sender-*`, `links-trust-sender`, `links-mail-from-address-wont-be-questioned`, `settings-senders`, `settings-trusted-senders*`, `settings-warn-about-look-alike-senders*`).
They're left for translation. The new files pass `rustfmt --check`. `cargo fmt --check` for the whole crate still reports files changed elsewhere in the working tree.

Tests cover: familiar senders (contacts, VIPs, people written to, frequent senders, your own addresses) aren't questioned;
a known name from another address is flagged however it's written (case, word order, accents, Cyrillic twins, zero-width characters), also from a From's own display name and from a name that is a familiar address;
a new address at the same organisation isn't flagged, but one at a shared provider is;
role names, names used at three organisations, short names and names relayed by a list aren't compared;
look-alike domains by letters (digits, Cyrillic in punycode), spelling (one letter, swapped letters, another suffix), and added words, including against a VIP `@domain` and under a subdomain;
short domains flagged only for exact twins; shared providers never treated as look-alikes;
the distance's early stop; skeletons; bounds on recipients counted, long names and malformed addresses;
reading from the store along the `mailbox` index without sorting, with Spam left out;
and in the window, the reader's banner for both kinds, none for the real sender, Trust Sender (saved lowercase, listed in Settings → Reading, removable), turning the warnings off (saved), and the trusted list kept unique and bounded.

Not verified here: nothing ran on macOS, Windows, Android or iOS, and `cargo test --features sample-data` wasn't run. Not checked by hand in a running window: the banner on a phone, the message window's warning line, and how often real mailboxes give false alarms.

## Security keys on phones, tablet panes for Calendar, Tasks and the composer (December 13, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo ndk -t arm64-v8a clippy --lib --locked -- -D warnings` and `cargo test --locked` pass (4013 passed, 43 ignored);
`scripts/l10n/coverage.py --check` passes. `sync/phone_cards.rs` and `ios/cards.rs` pass Clippy for `aarch64-apple-ios` in a crate of their own (the app's C dependencies need Xcode);
`SmartCards.java` compiles against Android 36's `android.jar`.

Tests cover: CCID framing (the class descriptor found after a YubiKey's endpoints, TPDU-level readers refused, time extensions waited through, answers split over reads, commands and answers chained, a reader's failure and an oversized length refused);
a key waited for only inside a `Tap`, found again while it's held, let go of after the grace, a plugged-in key ending the NFC search, Cancel ending the wait and the rest of the work not asking again;
the application selected again after another operation selected another; short APDUs for a key held to the phone;
Settings → Encryption on a phone without the module field, and the prompt with Cancel;
on tablets, the composer beside the list and full screen and back, editors beside Contacts at 1366 and 1024 points and covering upright at 768, the calendar's week as seven columns (no sideways scroll) on tablets and not on a phone, and the Tasks rail with fingertip rows.

Not verified here: no security key was connected to an Android phone, iPhone or iPad, so USB host permission, CCID with a real YubiKey or Nitrokey, Android's reader mode with an OpenPGP or PIV card, CryptoTokenKit's slots (with the managed `com.apple.security.smartcard` entitlement, which `TKSmartCardSlotManager` needs on iOS and `scripts/bundle-ios.sh` leaves out unless `PICACHO_IOS_SMARTCARD=1`) and Core NFC's selection of the OpenPGP and PIV applications were not exercised.
`SmartCards.swift` wasn't compiled. Nothing ran on a real tablet: the panes were laid out by GPUI's test platform only.

## RSCALE at every frequency, RSCALE in the repeat editor, RDATE periods and VTIMEZONE rules (December 15, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check` and `cargo check --locked --all-targets` pass;
`cargo clippy --all-targets --locked -- -D warnings` reports one lint, `clippy::manual_checked_ops` in `src/manage/local_ai/parcel.rs`, from other work in the tree, and passes with that lint allowed.
`cargo test --locked` has 4544 passed, 3 failed, 43 ignored in the app's tests;
the three failures are the `i18n::tests` checks that the complete languages have every English message, which failed before this change too (other work's messages) and also lack this change's new ones, left for translation.
The shim's 22 and `tests/mcp_stdio.rs`'s 3 pass. `cargo test --locked --features sample-data --bin picacho -- calendar sync::ical` passes (291).

Tests cover: RFC 7529's examples; rata die against chrono's day count; HOURLY, MINUTELY and SECONDLY in the Gregorian and Hebrew calendars with BYHOUR, BYMINUTE, BYSECOND as limits and expansions and DTSTART counted by COUNT;
times of day expanding a day and BYSETPOS picking among them; WKST, BYWEEKNO, BYYEARDAY, year-wide BYDAY ordinals and Friday the 13th from RFC 5545's examples;
week 1 of Hebrew years; `RSCALE=GREGORIAN` agreeing with the `rrule` crate on fourteen rules, and from twenty years after the start;
bounds on huge intervals, a century of seconds, every second of every day and huge BYSETPOS values;
RDATE periods by end and by duration, in UTC and in a zone, kept through `occurrences` (one begun before the range included), written back and read again, with bad ends and overflowing durations kept as starts;
`Rule` reading leap months and SKIP and describing them; the custom repeat form's RSCALE, leap months, SKIP and month-number parsing;
VTIMEZONE observances by BYDAY within BYMONTHDAY, BYSETPOS over several weekdays, INTERVAL, COUNT (and a COUNT of billions, bounded), and a rule-less observance years back.

Checked by hand on the virtual desktop (`scripts/dev-desktop.sh`), light and dark: the custom repeat form with Yearly and the Hebrew calendar chosen (calendar pills, the month-number field, the missing-date choice).

Not verified here: nothing ran on macOS, Windows, Android or iOS; Google Calendar and the Android calendar bridge weren't sent an RDATE period.

## RDATE periods on Google, phones and all-day events; leap seconds, SKIP before the 1st, non-yearly VTIMEZONE rules (December 17, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` pass.
`cargo test --locked -- sync::ical calendar android_bridge pim_tests google jscal caldav` passes (407), and with `--features sample-data` `calendar sync::ical` (328).
The whole suite ran while another change to the mail-category model was being made in the same tree;
its failures (`local_ai::categories`, `categories_tests`, and the `i18n::tests` translation checks) moved between runs and are in files this change doesn't touch.

Tests cover: an RDATE period sent to a loopback Google as a changed instance with its end, kept with the overrides and not added twice;
sent to the phone's provider as an exception and read back with its length, and dropped with its RDATE;
an all-day event's period written as a RECURRENCE-ID component and read back; an already changed occurrence left as it is;
BYSECOND=60 alone and beside 59; BYMONTHDAY=-31 with SKIP=BACKWARD and FORWARD;
MONTHLY and bi-weekly VTIMEZONE observances.

Not verified here: Google's real API and a real Android calendar provider weren't sent an RDATE period.

## OAuth device sign-in, DPoP, JWT assertions, pushed requests, DNS over HTTPS (December 17, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` pass.
`cargo test --locked`: 4811 passed, 45 ignored, 17 failed, none in this change: the three `i18n::tests` completeness checks (they already fail at e83cffd, on Spanish's calendar messages) and the `local_ai` tests that need `models/otp/otp-v2.bin`, which a fresh worktree lacks.
The sign-in screen's code from another device, Gmail's service account link and Settings → Network → DNS over HTTPS were looked at on `scripts/dev-desktop.sh`, light and dark.

Tests cover: ES256 and RS256 signatures and RFC 7638 thumbprints; DPoP proofs (`htm`, `htu`, `ath`, `jti`, nonces by origin), the token endpoint's `use_dpop_nonce`, DPoP-bound versus bearer tokens;
a JMAP session and a DAV client sending `Authorization: DPoP` with proofs and answering a resource's nonce;
pushed authorization requests, their fallback and `require_pushed_authorization_requests`;
private-key client assertions with `x5t#S256`, the key never sent, also at revocation;
a service account's sign-in and renewal by assertion, Google only; the device grant's code, polling, `authorization_pending`, `access_denied`, cancelling and refused answers;
DNS over HTTPS addresses, presets over HTTPS, local names kept with the system;
Settings → Network's custom service refused when not https; key files read and put where the sign-in takes them.

Not verified here: Microsoft's real device endpoint, Google's real service-account token endpoint, a real DPoP or PAR server, lookups through a real DNS over HTTPS service; Android, iOS, macOS and Windows builds.

## `display/ui.rs` split by area (December 17, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (4858 passed, 45 ignored) and `cargo test --locked --features sample-data` (4858 passed, 45 ignored) pass.
`cargo check --locked --all-targets --features sample-data,stalls`, `cargo check --locked --no-default-features`, `cargo clippy --target x86_64-pc-windows-gnu` and `cargo ndk -t arm64-v8a clippy --lib` pass.

`ui.rs` went from 23,419 lines to 5,468: `MailApp`'s 243-method `impl` moved into 20 files under `display/ui/` by area, the render impls into `ui/render.rs`, the tests into `ui/tests.rs`.
Then the rest moved too, leaving `ui.rs` at 707 lines (module declarations, imports, `actions!`): `MailApp`'s struct and inputs to `ui/state.rs`, `Action` to `ui/action.rs`, the small types and constants to `ui/types.rs`, free functions to `ui/helpers.rs`, `run` and the main window to `ui/launch.rs`, re-exported by globs that keep each item's path and visibility (`Action` named, as `gpui::*` has one).
A script compared each moved method, the render block and the tests with the original, ignoring whitespace: the same apart from the intended changes (private methods made `pub(super)`, `pub(super)` ones `pub(in crate::display)`, `super::` paths one level deeper) and the trailing commas rustfmt adds when a signature wraps.

One default-features run failed `patch_view_tests::a_patchs_lines_select_and_copy_without_their_numbers` (the selected text, a process-wide value, was empty); it passed five times alone and in the next full run, and its code wasn't moved.

Not verified here: macOS and iOS builds (35 `target_os = "macos"`/`"ios"` spots moved; their C dependencies don't cross-build from Linux).
No moved item shares a name with what `gpui` exports on Apple platforms alone.

## DNS over TLS, HTTPS records, feedback reports, token exchange, signed authorization requests (December 18, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh` and `cargo test -q --locked` (4877 passed, 45 ignored) pass;
`cargo check -q --locked --features sample-data` too.
Settings → Network → Encrypted DNS (its Protocol row, the TLS address caption) and a feedback report's card in the reader were looked at on `scripts/dev-desktop.sh`, light and dark (`dohcustom`, `action dnstls`, `feedback`).

Tests cover: DNS over TLS names and ports (`tls://`, IPv6, bad forms), presets and custom services on 853 checked by name, a choice saved before TLS read back as over HTTPS;
HTTPS records' AliasMode (followed, bounded, looping), ServiceMode order and hints, and records passed over (another port, no HTTP/2 or 1.1, an unknown mandatory key);
RFC 5965's example report, an RFC 6591 auth-failure report with headers only, reports forwarded inside another message, other reports refused, repeated fields bounded, and the card drawing;
request objects signed with the client's key (claims, `typ`, `aud`, signature), pushed, and refused unsigned where required;
token exchange's request and answer, the issued type checked, a server without the grant not asked, and exchanged tokens renewed by exchanging again.

Not verified here: lookups through a real DNS over TLS service or a real site's HTTPS record, a real feedback loop's report, a real identity provider with token exchange or signed requests (Keycloak, Entra); Android, iOS, macOS and Windows builds.

## UIDBATCHES, RFC 9525 name checks, JSContact 2.0, task extensions, DMARCbis (December 18, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check` and `cargo test -q --locked` (4889 passed, 45 ignored) pass.
One full run failed `summarize::tests::another_seed_samples_again_and_the_same_seed_repeats`, which passed three times alone; nothing here touches it.
The Tasks view was opened on `scripts/dev-desktop.sh`, but the sample profile has no task source, so a failed task and an estimate were only drawn by the tests.

Tests cover: UIDBATCHES replies (RFC 10022's example, empty, UID 0, too many ranges) and a large mailbox's first sync against a loopback server (one batch searched, the next sync incremental);
certificate names (no common name, a partial wildcard, a DNS name that looks like an address) and a connection to a server whose certificate names it only in its common name refused, DANE-TA's name check with a DNS name;
a new JSContact card's version 2.0, and no uid added to a card without one;
RFC 9990's sample report and a `policy_test_mode` reason, RFC 9991's DMARC failure fields, DMARCbis tags, the tree walk's names (RFC 9989 §4.10's example) and its policy and organizational domain (B.4.2, B.4.3, `psd=n`);
RFC 10051's §7.2 task (FAILED, its VSTATUS components ordered by DTSTAMP, ESTIMATED-DURATION, TASK-MODE kept, a VSTATUS added when it's done), PENDING kept, DTSTART with DURATION as the due time, DURATION alone, PARTSTAT=FAILED, JMAP Tasks' `failed` and `estimatedDuration`, focus time from an estimate, and the Board's Failed column.

Not verified here: a real server with UIDBATCHES, a real JMAP server refusing JSContact 2.0, real DMARCbis reports, a real domain's tree walk, a CalDAV server holding RFC 10051 tasks; Android, iOS, macOS and Windows builds.

## Task extensions: failed answers, estimates in the editor, TASK-MODE (December 18, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check` and `cargo test -q --locked` (4894 passed, 45 ignored) pass.

Tests cover: a task assigned by mail, accepted, then marked failed on the Board, its organizer told (a REPLY over a loopback SMTP server) and the kept copy's PARTSTAT=FAILED;
the editor's estimate saved, ESTIMATED-DURATION set and taken off in a VTODO with VSTATUS components and in a new task, and JMAP's `estimatedDuration` sent only where it changed;
TASK-MODE's outcomes (completion only once everyone's done, failure on a FAILED answer or past due, CLIENT left alone, a VSTATUS added), and answers to a task you organize noted from mail (a forged one refused), completing and failing it, and the overdue sweep failing once.

Not verified here: the new card buttons and the editor's Estimate row looked at on screen (the sample profile has no task source); a real assignee's client answering, a real organizer's server with TASK-MODE.

## RFC 9979 keywords and mailbox attributes, RFC 9980 post-quantum OpenPGP (December 18, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check`, `cargo test -q --locked` (4912 passed, 45 ignored) and `cargo test -q --locked --features sample-data --bin picacho display::` pass.
Settings → Encryption's Key type (Standard, Modern, Post-quantum) looked at on the headless desktop in light and dark.

Tests cover: post-quantum keys made (v6, ML-DSA-65+Ed25519 and ML-KEM-768+X25519, AES-256 and AES-256/OCB first), renewed, and mail between two of them signed, encrypted in SEIPD v2 with AES-256/OCB and opened;
a v4 key writing to a post-quantum one and back (SEIPD v1, v3 PKESKs); an ML-KEM subkey chosen over an X25519 one; AES-256 for post-quantum certificates that don't list it, AES-128 where a classic recipient lists only that;
RFC 9979's keywords read from IMAP FETCH (never as labels, refused as label names), `$HasAttachment`, set and removed with UID STORE (added only where PERMANENTFLAGS has `\*`), unstarring clearing the flag color bits, against a loopback server;
JMAP's patches for keywords and unstarring, its `memos` role not a folder; IMAP's `\Snoozed` and `\Memos` mailboxes found and `\Memos` left out of the folders;
conversations muted or followed by other apps' keywords (followed winning, replies found by References), arriving mail carrying the mark on, a mute made here confirmed and then undone by another app, keywords set here kept where a mailbox takes no new ones, `$notify` announced;
a memo read, replaced (APPEND to `\Memos` with `$memo`, the old one erased) and removed with `$hasmemo` against a loopback IMAP server, and a memo's message shaped as a reply; flag colors after Table 1; the window's Star Color menu, muting and unmuting a conversation's listed messages, and `$new` cleared on opening.

Not verified here: a real server's keywords (Fastmail, Dovecot, Apple Mail's flag colors), memos read and written on a real Fastmail account (JMAP memo writing has no loopback test), a post-quantum key read by another OpenPGP implementation (GnuPG 2.5, Sequoia, OpenPGP.js);
the Star Color menu and the reader's keyword line on screen (the sample profile's mail belongs to no account);
Android, iOS, macOS and Windows builds.

## RFC 10080 Expires, RFC 9042 Sieve mailboxid, RFC 9671 Sieve processcalendar (December 18, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check`, `cargo test -q --locked` (4920 passed, 45 ignored;
one unrelated test failed in each of two full runs, a different one each time, `sync::oauth::tests::loopback_callback_ignores_forged_state` and `display::ui::patch_view_tests::a_patchs_lines_select_and_copy_without_their_numbers`, both passing alone) and `cargo test -q --locked --features sample-data --bin picacho display::` pass.
An expired and a not yet expired message (loaded with the development driver's `eml`) looked at on the headless desktop in light and dark: the expired row's grey sender and subject and its mark, and the reader's banner.

Tests cover: Expires read from a message's headers (RFC 5322 dates, other zones, nothing for an unreadable or overlong value), kept in the row's JSON only when set, and written by `smtp::build` for a draft with an expiry;
the composer's quick choices by weekday and hour, and the expiry set from the More menu's picker, shown in its bar and removed there;
the expired row's mark, the reader's banner only for expired mail, and `is:expired` matched here and asked of IMAP (`HEADER Expires ""`) and JMAP (`header`);
`fileinto :mailboxid` and `:fcc … :mailboxid` with the ids kept for the folders named, never with `:specialuse`, nothing written for an id that can't be one, rules and the away reply's copy following a rename, a folder gone keeping its id, and a JMAP server's mailbox ids saved and read back;
`processcalendar` with its switches and the account's addresses, refused without the extension, twice, or beside `reject`, another app's read as a rule only with its switches, and the filter editor adding it once with its switches.

Not verified here: a real Sieve server with `mailboxid` or `processcalendar` (Cyrus, Fastmail, Stalwart); the composer's expiry picker and the filter editor's calendar switches looked at on screen (the development driver can't open the More menu or account settings' filters); Graph, Exchange and Proton reading Expires from a real server's message source; Android, iOS, macOS and Windows builds.

## RFC 9078 reactions with Gmail's, RFC 9457 problem details (December 18, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check`, `cargo test -q --locked` (4969 passed, 45 ignored) and `cargo test -q --locked --features sample-data --bin picacho display::` (1149 passed, 6 ignored) pass.
A message with reactions, its emoji row (the first eight, and every emoji), and a reaction message looked at on the headless desktop in light and dark, from a profile seeded with an IMAP account and cached mail (the development driver can't click on Linux: the row was opened by a build made for it).

Tests cover: RFC 9078 §5.1's example, its line of emoji read one by one (other words left out, two lines not a reaction), a reply that only says 👍 not one;
Gmail's examples (multipart/alternative, a single part in base64, nested in multipart/related) and its invalid ones (malformed JSON, version missing, 2, "1" or 1.0, an empty or non-emoji or broken ZWJ emoji, an attachment, In-Reply-To naming none or two messages);
UTS #51 sequences (skin tones, flags, keycaps, ZWJ and tag sequences, code points not yet assigned) told from text;
what `smtp::build` sends (RFC 9078's part first, Gmail's JSON between text and HTML, In-Reply-To) read back as the same reaction, and only an emoji sent; the reaction's draft (reply to all, from the address it came to, no signature or receipts, the original not marked answered);
Gmail's limits (lists, more than 20 recipients, not addressed to you unless at an alias or plus address, 20 of your own); reactions gathered by emoji and person, copies counted once; the store's index used, Trash left out; the reader's row and emoji row in the window;
RFC 9457 §3's examples and Appendix B's XML, members of the wrong type ignored, `about:blank` saying nothing past the status, relative types resolved, text bounded, a DTD refused; JMAP's request errors over HTTP and WebSocket as before.

Not verified here: a reaction sent to or received from a real Gmail account, Thunderbird or another RFC 9078 reader; Proton, Tuta and Exchange delivering the reaction's parts as sent; a real server answering with problem details; the emoji row's clicks and the phone layout on screen; Android, iOS, macOS and Windows builds.

## RFC 6692 source ports in ARF reports, RFC 5782 DNS blocklists in Sync Diagnostics (December 21, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check` and `cargo test -q --locked` (4975 passed, 45 ignored;
one unrelated test failed, `display::instance::tests::serving_can_be_stopped`, passing alone) pass.
A feedback report with `Source-Port` looked at on the headless desktop in light and dark (the `feedback` dev driver command): the sending server reads `192.0.2.1:56789`.
`dnsbl::check` run once against the real lists through a home router's resolver: SpamCop and PSBL answered their test entries and were asked, Spamhaus ZEN and DBL (refused through that resolver) were reported as not checked, and a private address wasn't asked about.

Tests cover: `Source-Port` read beside `Source-IP` and shown as `ip:port` or `[ip]:port`, an out-of-range or lone port ignored;
RFC 5782 §2.1 and §2.4's query names, A records outside 127.0.0.0/8, 127.0.0.1 and Spamhaus's 127.255.255.x and 127.0.1.255 not counted as listings, §5's test entries (DBL's `dbltest.com`) deciding whether a list counts, private, shared, link-local and IPv4-mapped private addresses never asked about;
the DNSBL row bad on a listing with the list's reason, good when clean, unknown when no list answered, and the lists that didn't named.

Not verified here: a real listing (none of the addresses at hand is listed); Spamhaus through a resolver it answers; the DNSBL row in Run Checks and Domain health on screen; Android, iOS, macOS and Windows builds.

## RFC 8305 Happy Eyeballs v2 for direct connections (December 21, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh` and `cargo test -q --locked` (4990 passed, 46 ignored;
one unrelated test failed, `display::ui::patch_view_tests::a_patchs_lines_select_and_copy_without_their_numbers`, passing alone) pass.
The ignored `an_encrypted_service_answers_each_family_by_itself` run once against Cloudflare over HTTPS: AAAA and A answers came separately.

Tests cover, over stand-in servers: silent IPv6 giving way to IPv4, a slower first attempt still winning, families taking turns at least 10 ms apart, the 50 ms wait for AAAA and its end on an empty answer, late addresses joining, NAT64 after everything failed and after 2 seconds, the errors for no address, a private address and a timeout, and the 32-attempt limit;
RFC 6724 §10.2's examples (rules 3, 4 and 7 aside), RFC 6052 §2.4's table, and a real loopback connection handed over in blocking mode.

Not verified here: a network with broken IPv6, an IPv6-only network with NAT64 (the prefix lookup against a real DNS64 resolver); Android, iOS, macOS and Windows builds.

## RFC 9849 and 9848 Encrypted Client Hello, RFC 9266 tls-exporter, RFC 6650 abuse reports (December 21, 2026)

Verified on Linux x86_64 with OpenSSL 4.1.1, against native-tls and reqwest with their patches 0003 (a local build): `cargo fmt --check`, `cargo clippy -q --all-targets -- -D warnings`, `python3 scripts/l10n/coverage.py --check`, `cargo test -q` (5028 passed, 47 ignored;
one unrelated test failed, `display::ui::patch_view_tests::a_patchs_lines_select_and_copy_without_their_numbers`, passing alone) and `cargo test -q --features sample-data --bin picacho display::` (1151 passed, 6 ignored) pass.
The ignored `a_public_server_takes_it` run once: `crypto.cloudflare.com` was reached with the configuration of its real HTTPS record and answered `sni=encrypted`.
The Report Abuse dialog looked at on the headless desktop in light and dark (the `abuse` dev driver command): several recipients, a free provider's account, nobody to report to, and a message too long to attach.

Tests cover, against `openssl s_server` with what the client sent kept and searched for the server's name: ECH taken;
a stale configuration replaced by the server's, once; the new ones refused too;
ECH turned off by the public name's server, for one connection only; a refusal with an unknown authority's certificate, another name's, or one only an exception accepts;
a server that hangs up or speaks TLS 1.2 alone;
no fallback to the name's own addresses where every endpoint has `ech`, and one where some don't; a dummy extension without a configuration or with none usable; the second handshake while exceptions exist, a server's own exception, a client certificate never given to a refusing server, a WebSocket's connection, the certificate probe, and a CONNECT proxy;
RFC 9848 §3's example, `mandatory=ech`, malformed lists, other ports' records, and failed lookups told from empty ones;
SCRAM-SHA-256-PLUS over real TLS 1.3 and 1.2 connections with the server's own export and certificate hash, servers that take only one binding or neither, wrong passwords, `y` after `-PLUS` is hidden, one `tls-exporter` sign-in a connection;
a report written and read back by the same parser, whole and headers only, sent through a loopback SMTP server from the account's address; forged From, Reply-To and Return-Path never choosing a recipient; sender text never making a field; the dialog sending nothing until confirmed.

Not verified here: a real mail server taking `tls-exporter` or refusing it; a real abuse desk reading a report, and Proton, Tuta, Gmail, Graph and Exchange delivering its parts as sent; ECH through encrypted DNS and on Android; the dialog on a phone's layout; a real inspecting proxy; Android, iOS, macOS and Windows builds.

## S/MIME with Ed25519, X25519, ML-DSA and ML-KEM: RFC 8418, 8419, 9629, 9882, 9936 (December 21, 2026)

Verified on Linux x86_64 with OpenSSL 4.1.1: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check` and `cargo test -q --locked` (5020 passed, 47 ignored;
one unrelated test failed, `manage::local_ai::tests::the_published_models_are_the_ones_the_app_expects`, for want of the trained `categories-v2.bin`, which isn't in Git) pass.
The S/MIME tests (127 passed, 1 ignored) also run against OpenSSL 3.6.3, and against 3.0.15, where those that need ML-DSA or ML-KEM do nothing.
A list of certificates with RSA, Ed25519, X25519, ML-DSA, ML-KEM and EC keys looked at in Settings → Encryption on the headless desktop in light and dark, put there by a build made for it.
Bouncy Castle 1.86 opened one message to RSA, EC, X25519, X448, ML-KEM-512, 768 and 1024 certificates as each of them, in AES-256 CBC and GCM, and verified an Ed25519 and three ML-DSA signatures (`writes_mail_for_other_programs`, then `tests/fixtures/smime/bouncy-castle/Interop.java`).

Tests cover: RFC 9882 Appendix B's three messages with RFC 9881's certificates, and RFC 9936 Appendix C's message with its key;
RFC 8410's, RFC 9881's and RFC 9935's private keys (seed, expanded and both) imported from PKCS#12, `openssl pkcs12` files with only a seed or only the expanded key, and the RFCs' seven inconsistent keys refused;
signatures checked by `openssl cms -verify`, and `openssl cms`'s and Bouncy Castle's here, with signed attributes and without; changed content, another algorithm, parameters where there are none, another digest under Ed25519, SHA-1 under ML-DSA, CMSAlgorithmProtection that doesn't match and attributes given twice refused; ML-DSA's digest algorithm ignored without signed attributes;
ML-KEM mail opened by `openssl cms -decrypt` and `openssl cms -encrypt`'s here with both key wraps; Bouncy Castle's X25519 and X448 mail (HKDF with each SHA-2, AES-128 and 256 key wrap, a ukm); the X9.63 KDF; one message to RSA, EC, X25519, X448 and ML-KEM recipients opened by each and by no one else;
changed ciphertexts, ephemeral keys and wrapped keys opening nothing, small-order X25519 keys refused;
key usage, separate signing and encryption certificates in either order, half an identity, which certificate signs and which is written to, SMIMEEncryptionKeyPreference and SMIMECapabilities sent and learned, a stranger's ML-KEM certificate not displacing a kept one, a given-up ML-KEM certificate dropped on newer mail only.

Not verified here: certificates from a real authority, or another mail app reading or writing this mail (Outlook, Apple Mail and Thunderbird weren't tried); importing such a file through the window; X25519 against anything but Bouncy Castle, since `openssl cms` can't; Ed25519 and X25519 keys on security keys, which aren't supported; OpenSSL 3.1 to 3.5; Android, iOS, macOS and Windows builds.

## OAuth: step-up authentication (RFC 9470), client assertions (RFC 10070), cross-device review (RFC 10027) (December 21, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh` and `python3 scripts/l10n/coverage.py --check` pass.
`cargo test -q --locked`: 5058 passed, 48 ignored, 15 failed, none of them about sign-in.
Fourteen need the trained `otp-v2.bin`, which isn't in Git, and fail the same way without these changes; `sorting_a_large_inbox_is_quick` measures time and failed on a busy computer, passing in a smaller run.
The code for another device looked at on the headless desktop in light and dark (the `devicecode` dev driver command).
Microsoft's, Okta's and Google's documentation read for the audience and type of their assertions, on this date.

Tests cover, against loopback servers: a step-up challenge reported by the JMAP, CalDAV, Gmail and Graph (`rest.rs`), Google Drive, OneDrive and Exchange clients and a WebSocket's handshake;
an organization's sign-in refused, made again with `acr_values` and `max_age` in a signed, pushed request, and refused again without another request or sign-in;
a CalDAV server wanting a newer sign-in given a browser's token and not an exchanged one, with `max_age` in the address; the parameters in a request for a device's code;
malformed, repeated, oversized and unterminated challenges, other schemes' and other errors'; a renewed token counted as the same sign-in; `unmet_authentication_requirements`;
`aud` and `typ` of the assertions sent to the token, pushed request, device, exchange and revocation endpoints; Entra's and Okta's exceptions, and other servers naming their endpoints; a service account's grant as before.

The two changes together, with the trained models in place: `cargo test -q --locked --no-fail-fast` passes.

Not verified here: a real server sending a step-up challenge, or a real sign-in service taking `acr_values`, `max_age` or either form of assertion (no provider was contacted with credentials); Okta behind an organization's own domain, AD FS and other older servers with the issuer as `aud`; Pinal's API sending the challenge; Android, iOS, macOS and Windows builds.

## S/MIME capabilities in certificates: RFC 4262 (December 21, 2026)

Verified on Linux x86_64 with OpenSSL 4.1.1: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh` and `cargo test -q --locked smime` (142 passed, 1 ignored) pass.
`cargo test -q --locked` run twice: 5053 passed, 14 failed, 48 ignored, then 5051 passed, 16 failed, 48 ignored.
The 14 are `local_ai` tests wanting the trained `otp-v2.bin`, which isn't in Git; the same 14 fail without this change.
The other two, `the_background_waits_for_the_command_line_to_finish` and `a_note_moves_whole_on_its_caldav_server`, failed only in the second run, on a busy machine, and each passed three times alone.

Tests cover, with certificates made for them that carry the extension: AES-256 GCM and CBC listed first, for RSA, EC, X25519, X448 and ML-KEM-768 keys, the mail sent and opened again; no extension; only weak, unknown or unrelated algorithms, or none; an OID with an arc past 64 bits;
malformed lists, every truncation of a good one and each of its octets changed, one over 4096 octets, the extension twice, and marked critical;
a list learned from signed mail a second before the certificate began, at that second and a minute later, each way round; a real signed message whose list goes to the encryption certificate it names; mail from before a renewal with the same key, which verifies with the new certificate;
one message to recipients known by their certificate, by their mail and not at all.

Not verified here: a certificate from a real authority that carries the extension, or another mail app opening mail sent because of one; OpenSSL older than 4.1.1; Android, iOS, macOS and Windows builds.

## Warning about sign-in codes sent by someone else: RFC 10027 §6.1.5 (December 21, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check` and `cargo test -q --locked --no-fail-fast` (5088 passed, 48 ignored) pass.
The banner looked at on the headless desktop in light and dark (the `codemail` dev driver command, which shows it on a sample message).

Tests cover: Microsoft's, Google's, GitHub's and Okta's pages with codes in their shapes, in the subject, text and HTML; an address with the code in it; a link behind other words or inside a mail filter's; a page or a code alone, words in capitals, years and look-alike hosts left alone; long and broken mail;
the banner in the reader and in a message's own window; with codes hidden, **Copy Code** left out for such a message and kept for others.

Not verified here: real mail of this kind, or how often ordinary mail is warned about; the banner on a phone's layout; translations read by native speakers; Android, iOS, macOS and Windows builds.

## QR codes in the warning about sign-in codes (December 21, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh` and `cargo test -q --locked --no-fail-fast` (5094 passed, 48 ignored) pass.

Tests cover: QR codes made for them in `cid:`, `data:` and attached pictures, several in one picture, on a transparent background, and holding only a code; other QR codes left alone; text after a large embedded picture; pictures past the limits, cut short or not pictures; the reader's banner for an attached one; Tuta's key codes read as before.

Not verified here: real mail of this kind; photos of codes; how long a message of many large pictures takes; Android, iOS, macOS and Windows builds.

## DKIM failure reports (RFC 6651), internationalized mail (RFC 8616), Sieve lists and notifications (RFC 6134, RFC 5436) (December 21, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check` and `cargo test -q --locked --no-fail-fast` (5109 passed, 48 ignored) pass.
The report card and the filter editor looked at on the headless desktop in light and dark (the `feedback dkim` and `filters` dev driver commands, on made-up data).

Tests cover: RFC 6651's example record and signature, bad and repeated records, a request by a signature other than the failed one, and the record in domain health;
DKIM, SPF with `%{d}`, DMARC and one-click unsubscribing with a domain in Unicode or A-labels on either side, SPF terms with a local part that isn't ASCII, BIMI's domain, selectors in Unicode, and a server's `Authentication-Results`;
RFC 6134 §2.5's names for the default address book, `:list` written and read back, refused without the extension or on text, Proton's name for it, and `redirect :list` left out of the rules;
`notify` written and read back, addresses with characters a URI can't hold, other methods and tags left out of the rules, NOTIFY's schemes, and the filter editor adding both.

Not verified here: a real Sieve server with `extlists` or `enotify`, Proton's included (its `:addrbook:personal` is from its support page); a real internationalized message or DKIM failure report; `notificationMethods` from a real JMAP server; the reporting record looked up in real DNS;
"address book" is cut short on its button in the Settings dialog at its usual width; translations read by native speakers; Android, iOS, macOS and Windows builds.

## Sieve ihave, environment, delivery reports and convert (RFC 5463, 5183, 6009, 6558), and sign-in and DNS RFCs (9864, 8914, 8265, 8705) (December 21, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh` and `python3 scripts/l10n/coverage.py --check` pass.
`cargo test -q --locked --no-fail-fast`, run after 11 PM: 5157 passed, 49 ignored, 2 failed. The two (`follow_ups_and_snoozed_mail_show_in_the_overview`, `the_overview_shows_the_calendars_next_events_and_the_inboxs_activity`) expect an hour from now to be today, and pass with `TZ=Etc/UTC`.
`an_encrypted_service_says_why_too` (ignored by default) read a real reason from Cloudflare for dnssec-failed.org.
Seen once each and not again: `a_patchs_lines_select_and_copy_without_their_numbers` failed with an empty selection, and `loopback_callback_ignores_forged_state` timed out.
Looked at on the headless desktop in light and dark, on made-up data: the filter editor (`filters redirect`; also on the phone layout in light) and the DNS reasons in Sync Diagnostics.

Tests cover: the example scripts of RFC 6009 (one with its missing brace added) and RFC 6558, checked and read;
`ihave` through `allof`, `anyof`, `not`, `elsif` and `else`, with the server's extensions known and not, and `variables` never turned on by it;
values and combinations of `redirect`'s tags and the envelope parts; `environment`'s items and match types; each left out of the rules;
mail sent on without failure notices written and read back, refused without `redirect-dsn` and by Gmail and Microsoft 365, and the filter editor adding it; every kind of rule Picacho writes passing its own check;
RFC 8037's Ed25519 key, thumbprint and signature, Ed448, and servers listing only `EdDSA`;
reasons from a loopback name server with several response codes, several at once, and hostile text;
RFC 8265's password examples, RFC 8264's classes and RFC 5892's contexts, and how many sign-ins each kind of password costs;
RFC 8705's example metadata and claims, a TLS server that asks for a certificate, aliases, chains, bound and wrongly bound tokens, the change between assertion and certificate, redirects, and Exchange and CalDAV shown the certificate.

Not verified here: a real Sieve server with any of these extensions; a real identity provider or Exchange server with mutual TLS; a real server with SASLprep verifiers; translations read by native speakers; Android, iOS, macOS and Windows builds.

## DNS over QUIC (RFC 9250) and the network's own resolver encrypted (RFC 9462) (December 22, 2026)

Verified on Linux x86_64: `cargo fmt --check` (for the files changed here), `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check` and the `dns`, `i18n::`, `network` and `auth` tests pass.
`quad9_answers_over_quic` (ignored by default) looked a name up through Quad9's real DNS over QUIC.

Tests cover, against servers on the same computer: queries' IDs, streams, lengths, FIN and padding; certificates for another name, expired and from nobody trusted; another protocol; answers with an ID or cut short; an idle connection made again;
QUIC refused for Cloudflare and Google, port 53, older saved choices read back;
mail-auth's own queries padded; protocol errors, cancelled queries, a changed address, idle connections and servers without DNS over QUIC, in Picacho-Patches' `hickory-net`;
discovery over QUIC, TLS and HTTPS with the resolver's address in the certificate, and refused without it; no SNI, and the address (IPv6 too) and port in the URI; unknown mandatory keys, malformed records, nothing offered, silence, aliases and their loops, ports, `dohpath` templates;
every resolver needing one, another network, expiry, and a server that goes away; systemd-resolved's own servers;
silent servers beside a good one, the preferred of several, discovery ahead of the first lookup, and the same addresses behind another router;
the protocols shown for each service, and what Settings says of each outcome.

Not verified here: a real resolver that designates one (the network used answers port 53 itself); a real change of network; translations read by native speakers; iOS and macOS builds, and running it on Android or Windows.

## LDAP sorting, "Who am I?", password changes and content synchronization (RFC 2891, 4532, 3062, 4533) (December 22, 2026)

Verified on Linux x86_64: `cargo fmt --check`, `cargo clippy -q --all-targets --locked -- -D warnings`, `sh scripts/check-quick.sh`, `python3 scripts/l10n/coverage.py --check` and the `ldap`, `contacts`, `directory`, `password`, `backup`, `keyboard`, `settings_search` and `i18n` tests pass.

Tests cover, against a directory on the same computer:
sorting with and without pages, ignored, refused, run out of time, by the server's own rules, and a connection closed because of it;
every form of "Who am I?" answer, too long, missing or failed ones included;
a password changed over TLS, a wrong current one, refusals with and without a reason, one the server makes up, an unreadable value, an answer that never comes, an expired password, a keychain that fails, and the form in Settings;
present and delete phases with entries and UUID sets, both in one poll, lost and ignored cookies, cookies in Sync Info, too long or missing, renamed people and their old DN taken by someone else, references, more people than are kept, malformed answers, a server that hangs up, and a read cut short between saving people and cookie.

On the headless desktop, in light and dark: who is signed in, the Change Password form, and My network's resolver, which said the home router's offer couldn't be confirmed.
The full test suite ran with this and the DNS changes above: 5,221 passed and 2 failed, `a_patchs_lines_select_and_copy_without_their_numbers` and the timed `sorting_a_large_inbox_is_quick`; both pass run on their own.

Later the same day: password changes for every source with the same sign-in, directories only searched, the refresh a server names a cookie for, and listening for changes (`refreshAndPersist`).
Tests cover, against the same directory: which sign-ins share a password, one source's keychain failing, and another server never seeing it;
listening after each kind of refresh, changes, renames and deletions one by one and together, a quiet server and a silent one, a refused sign-in, a server that refuses, breaks off, asks for a refresh or sends what isn't a change, more people than are kept, and stopping over TLS.

Against a real OpenLDAP 2.7.2 (Arch's package, its signature checked, unpacked and run without being installed) with `syncprov`, `sssvlv` and `ppolicy` and 601 people, `cargo test -q a_real_directory -- --ignored` passes over LDAPS and over StartTLS:
signing in, "Who am I?", people in order at 1, 249, 250, 251, 600 and 601 kept, additions, changes, renames and deletions by polling and as they come (300 at once too), cookies too old, unreadable and from the future, a password change, a policy's refusal, and a password that must be changed.
It passes with a session log, with a short one and `syncprov-reloadhint`, and without one.
By hand: a server stopped and started again, and one frozen for five seconds, were listened to again and nothing was missed; its log shows Abandon and Unbind when Picacho stops.
It answered differently from the test directory in these ways, which that now copies:
without a session log it names everyone there is before it sends those that are new (each addition had cost a whole read);
it sends an empty cookie when nothing changed (which had cost the kept one);
it answers a cookie it can't read with everyone, marked as if only deletions were left out, and an empty cookie (people who had left would have stayed);
it says the first content ends a delete phase, and gives cookies with sets of deletions.

The full test suite ran with this: 5,248 passed and 1 failed, `a_long_press_selects_a_word_in_an_email_and_offers_to_copy_it`, which fails on this computer without these changes too (at f196b6ae).

Not verified here: other real directories (389 Directory Server, FreeIPA, Active Directory), and one that names a cookie with `e-syncRefreshRequired`, which OpenLDAP doesn't; a real keychain refusing the new password; a connection left open for hours; translations read by native speakers; iOS and macOS builds, and running it on Android or Windows.
With this and the DNS changes above, `cargo clippy` for `x86_64-pc-windows-gnu` and `cargo ndk -t arm64-v8a clippy --lib` pass too.
With Picacho-Patches' `hickory-net` pinned, the full test suite passes (5,251, with the system's default fonts), and `quad9_answers_over_quic` too.

## WebDAV ordered collections (RFC 3648) (December 22, 2026)

Tests cover, against a server on the same computer:
homes ordered, unordered, without the property, with it in a 404 propstat, too long, or on another origin;
`calendar-order` on none, some and all of an ordered home's calendars, and address books in an ordered and an unordered home;
segments with other percent-encoding, escapes, no last slash, and addresses not directly in the home or on another origin;
ORDERPATCH bodies, and answers of 200, 204, 207 with and without failures, 302, 403, 404, 405, 409, 412, 423, 500, 501, 502 and 503;
a move by one ORDERPATCH read back by a sync, one written as `calendar-order` because a calendar has it or the server refused, one kept here through syncs until the server's order changes, and one that waits for a lock.
The tests from before of servers without the class pass unchanged.

`sh scripts/check-quick.sh` passes, and so do the `ordered`, `calendar_order`, `dav`, `caldav`, `carddav`, `calendar` and `contacts` tests.
`cargo clippy -q` and `cargo fmt --check` name nothing in these files; both stopped on other work in progress in the same tree, and the full test suite hasn't run with this yet.

Not verified here: any real server with this class; `scripts/dav` only has fixtures and clients for Picacho's own server, which doesn't offer it.

## Author, security labels and Message-Context (RFC 9057, RFC 7444, RFC 3458) (December 22, 2026)

Tests cover:
RFC 7444's examples (ESS, X.411, XML in pieces, the extended form, the history of §5), RFC 2231 values in pieces, percent-encoded and quoted, and what is written read back;
colors by name, `fuschia` and `fuchsia`, unreadable pairs, colors without a marking, repeated labels, markings with line breaks and direction marks, labels and fields past their limits, BER that isn't a label's;
rows kept and read back, rows from before, and rows with values of another shape; mail downloaded before, read again from its source;
IMAP's, Gmail's, JMAP's, Microsoft Graph's and Exchange Web Services' listings, and properties cut at 255 characters;
drafts read back from their server copy plain and sealed, labels in sent mail, a line break in a label unable to add a header, a label hidden with the subject in OpenPGP and S/MIME and kept out of the cache, one changed outside a signature, and Proton and Tuta refusing one;
Author identical to From on mail to a known list, also from another address and a plus address, and absent on mail to people, from aliases and in drafts;
Author ignored where repeated, malformed or a group, never the sender, the reply's recipient or the server's verdict; rows keeping to From for direct mail, a List-Id of another domain, a borrowed name, and until names can be checked;
the marks and the label's banner on both layouts, what screen readers hear, the composer's choice, and answers whose original's label isn't offered.

On the headless desktop, in light and dark, with a policy offering three labels: the banner, rows, details, the list's and the unverified writer, a reply starting with its original's label, and the composer's choices, also in the phone's layout.
The open choices were drawn by a build that starts with them open, as the driver can't click on Linux.

`sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy` pass.
Of the 1,894 tests of mail, sending, encryption, the store, search and the composer, one fails: `a_long_press_selects_a_word_in_an_email_and_offers_to_copy_it`, as before on this computer, whose monospace font isn't one.
The full test suite hasn't run with this.

Not verified here: a real Exchange or Microsoft 365 server listing these headers (whether it keeps them as properties for mail from outside is its own choice; opening the message reads them either way), labels a real server adds or changes, Group Policy, macOS and Android reading the new policy key, a printed page looked at, and the translations read by native speakers.

With all four RFCs above in one tree, `sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite ran: 5,329 passed and 2 failed, `a_patchs_lines_select_and_copy_without_their_numbers` and `a_long_press_selects_a_word_in_an_email_and_offers_to_copy_it`, both noted above as failing on this computer before.

## IMAP servers that leave things out or say more (December 22, 2026)

Tests cover, against servers on the same computer (`imap_robustness_tests.rs`):
leaving a folder without UNSELECT, with EXAMINE taken and refused;
labels where PERMANENTFLAGS lists them, doesn't, or is absent;
a draft edited while another app's message is marked deleted on a server without UIDPLUS, checked three times, then discarded;
`[ALERT]`s in untagged and tagged replies, a refusal, a BYE and IDLE, repeated, and with notifications off;
LOGOUT after a failed operation;
a second FETCH reply about a message, for its flags and for a part;
a folder whose STATUS is refused; older mail read and starred elsewhere without CONDSTORE;
a mailbox with `[UIDNOTSTICKY]` keeping a downloaded source, and its mail opened and starred after another folder was selected, found by search and without; a label changed on older mail; a watch stopped while idle, which sends DONE and LOGOUT; and messages marked `$Junk` and `$NotJunk`.
Placeholders with a standard folder's name, namespace prefixes in UTF-8, response codes in any case and the order of sign-in methods are tested where they are read.

`sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite ran: 5,326 passed and 1 failed, `a_long_press_selects_a_word_in_an_email_and_offers_to_copy_it`, noted above as failing on this computer before.
Mail without a Message-ID, copies alike, drafts and work across selections where UIDs don't last are tested too.

Both Dovecot comparisons pass with Dovecot 2.4.1 (Debian's 2.4.1+dfsg1-6+deb13u7, extracted, `PICACHO_DOVECOT_PREFIX`).
`dovecot_matches_without_its_extensions` runs with all its extensions and with bare IMAP4rev1: leaving a folder, an edited draft, and labels, with mail another client marked deleted, and older mail read, starred and labelled by that client.

A stopped wait on Windows: `sync/wire.rs`'s tests pass under Wine, built alone for `x86_64-pc-windows-gnu`, and `cargo check -q` of the whole app passes for it.

Not verified here: a real server with `[UIDNOTSTICKY]` or `[ALERT]`s, Windows itself, an alert's notification on a desktop or phone, and an alert in a greeting, which no test sends.

## Certificates without revocation, complaint addresses and WebFinger: RFC 9608, RFC 9477, RFC 7033 (December 22, 2026)

Tests cover, for certificates with noRevAvail (`smime/no_rev_avail_tests.rs`): each extension RFC 9608 §3 forbids beside it, a value that isn't NULL, ocsp-nocheck;
no list or responder asked, lists added or carried left alone, and the usual checks for a certificate without it;
an invalid signer's signature, an intermediate authority carrying the extension alone and beside a valid one, and Check sender and a recipient rule's check with the issuer absent.

For CFBL-Address (`sync/cfbl_tests.rs`, `abuse_reports_tests.rs`): RFC 9477's §3.1 examples and what falls short of each, a field added above the signed one, real Ed25519 signatures checked by `auth::verify`, several addresses each sent its report through a loopback SMTP server, ARF and XARF with only the identifying fields, and the dialog's least-by-default choice.
The JSON a test expects of XARF was checked once with Python's `jsonschema` against the version 3 Spam schema at commit cc1a6e6: valid, and invalid without `SourceIp`.

For WebFinger (`sync/webfinger.rs`, `responsive_tests.rs`): §3.1's query and answer, encoding, a hosted service's redirect, subjects and issuers refused, answers too long, endless redirects, and the offer never replacing an issuer from elsewhere.

`sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite ran: 5,336 passed and 16 failed.
Fourteen need `models/otp/otp-v2.bin`, which isn't in Git, and `a_long_press_selects_a_word_in_an_email_and_offers_to_copy_it` was noted above as failing on this computer; all 15 fail without these changes too.
`the_background_waits_for_the_command_line_to_finish` failed while other builds ran, and passes alone.
With `--features sample-data`, `display::` has 1,159 passed and 5 failed, all among those.

The Report Abuse dialog with a complaint address (`abuse feedback`) and account setup with an offered sign-in service (`issuer`) looked at on the headless desktop in light and dark.

Not verified here: a sender or mailing service acting on a report, a certificate authority's own noRevAvail certificate, a sign-in through a WebFinger answer, and the translations read by native speakers.
WebFinger with a real domain and both dialogs in the phone layout were checked afterwards (below).

## Files packed in winmail.dat (December 22, 2026)

Tests build TNEF streams as MS-OXTNEF lays them out (`sync/mime/tnef_tests.rs`):
files in attributes alone and with MAPI properties around named, multi-valued and padded ones, a long Unicode name, MIME type and Content-ID, an empty file, contents ending in line breaks;
names in Windows-1251, ISO 8859-5 and Shift_JIS by each source of the code page;
a message attached to a message attached;
the only body as HTML in Windows-1251, as HTML kept in compressed RTF, and as RTF; a message's own text winning;
streams that aren't TNEF, are cut at every byte, or have any byte changed; counts that claim more than there is; streams nested 500 deep; 261 files;
names and types trying to add headers, folders, or a type that would hide the file.
`opened.rs` checks opening, saving, forwarding, Edit as New, the index, and that removing one is refused, on a message first listed with winmail.dat alone.
HTML kept in RTF follows MS-OXRTFEX §3.1's example.

Read once, not added here: 27 samples from the test suites of Apache POI and verdammelt/tnef, some of them real mail.
The files named in the lists that come with 15 of them are all shown, and streams with nothing in them stay winmail.dat.

Not verified here: mail from a current Outlook or Exchange server.

## LibrePGP, GnuPG's OpenPGP (December 22, 2026)

Against draft-koch-librepgp-05, with keys and messages GnuPG 2.4.9 and 2.5.25 made for the tests, each in a keyring of its own.
2.5.25 was built from gnupg.org's release, its signature checked.
`manage/openpgp/librepgp.rs` and `v5_tests.rs` test Picacho; `tests/librepgp.rs` in the patched `pgp` crate (Picacho-Patches) tests the formats and the cryptography.

| Feature | Before | Now | Tested with |
| --- | --- | --- | --- |
| OCB packet (tag 20) to a version 4 key | Opens, signature checked | The same | GnuPG 2.4.9: PGP/MIME and inline, one chunk and many, compressed and not; chunks removed, swapped, cut, bytes changed |
| Version 5 keys, public and secret | "No OpenPGP keys were found" | Imported, stored, written back octet for octet | GnuPG 2.4.9 and 2.5.25: Ed25519, Ed448, X25519 (both OIDs), X448, RSA, NIST and Brainpool P-384; 750 more with zeros in front; GnuPG reads them again |
| Locked version 5 keys | Not imported | Open with their passphrase | CFB: GnuPG; OCB: a key locked by a script after the draft, as GnuPG doesn't write or read that |
| Signatures by version 5 keys | Unknown key | Good, or Bad when changed; unknown without the key | GnuPG: detached (binary and text), cleartext, in messages, with a version 4 signature beside; every octet changed, cut anywhere, moved from one kind to another, checked with other keys |
| Mail encrypted to a version 5 subkey | Not opened | Opens | GnuPG: X25519, X448, NIST P-521, Brainpool P-384, RSA, hidden recipient, five at once |
| Kyber subkeys, of version 4 and 5 keys | Dropped on import | Imported, also from GnuPG's own secret key format, locked and not | GnuPG 2.5.25: ML-KEM-768 with X25519 and Brainpool P-256, ML-KEM-1024 with X448 and Brainpool P-384 |
| Mail encrypted to Kyber | Not opened | Opens | GnuPG 2.5.25, and samples 1 to 4 of its test suite (read once, not added); 900 messages in a row |
| Encrypting to version 5 and Kyber keys | Not possible | Only where there's no other key; SEIPD version 1 with version 3 PKESKs | GnuPG 2.5.25 opened 1,200 in a row and Picacho's replies, 2.4.9 those without Kyber |
| Keys with Brainpool P-512 | Kyber subkeys dropped; "signatures don't check out" for a primary key | A key with such a Kyber subkey is kept and says it can't be encrypted to; one that signs with it isn't imported, and says why | GnuPG 2.5.25 |
| Mail sent to a key asking for OCB | OpenPGP (SEIPD v1) | The same | Its packets read back |
| Autocrypt headers, gossip, WKD, key servers | No version 5 keys | The same; version 5 subkeys are left out | Tests |

Key confusion: a version 5 key packet marked as version 2, 3, 4, 6 or 7, the same key material as version 4, session keys renamed to other keys' IDs (version 4, version 5, Kyber), and signatures marked as other versions all fail.
Changing any octet of a key, signature, session key packet or message, and cutting them short, never panics.

Where GnuPG differs from the draft, Picacho does as GnuPG:
over Brainpool curves Kyber's key derivation hashes the whole point;
384-bit ECDH keys wrap with AES-256;
Kyber secret keys are exported as S-expressions (S2K usage 255, "GNU" mode 3).
GnuPG 2.5.25 can't read a Kyber secret key in the draft's own form, and writes unlocked version 5 RSA secret keys that nothing reads, itself included; locked ones are fine.

Settings → Encryption was looked at on the headless desktop, light and dark, with a version 5 key, a Kyber key and one that can't be encrypted to.

Not verified here: a version 5 key on a hardware key; other LibrePGP programs than GnuPG; OCB with Camellia, which GnuPG uses only when told to, and which isn't in pgp.

## Uuencoded files in text (December 22, 2026)

Tests (`sync/mime/uuencode_tests.rs`) cover files of 1 to 1,000 bytes with zeros written as spaces and as backquotes, as sent and with the spaces at the ends of lines lost; two in one message; `begin-base64`;
the text around them in its charset, a chosen one, quoted-printable and `format=flowed`; several text parts beside a file; an attached email's; names with folders; 266 blocks, and 5,000 beginnings without an end.
Twenty-three texts stay as they are: prose starting with "begin", quoted, indented and cut blocks, wrong modes, lengths and characters, and lines out of order.
One block is as Python's `binascii.b2a_uu` writes it.

On the headless desktop, in light and dark: the files of a sample winmail.dat, a text only winmail.dat has, and a photo and notes uuencoded in a message.
Digits are missing there from that text's HTML, and as much when the same HTML is sent as an ordinary message: this computer's default serif font is an emoji font, which is probably why.

With winmail.dat, LibrePGP and uuencode in one tree, `sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite ran: 5,361 passed and 15 failed, all of which also fail without these changes:
`a_long_press_selects_a_word_in_an_email_and_offers_to_copy_it`, noted above, and 14 that need `models/otp/otp-v2.bin`, which isn't in Git and wasn't in this checkout.

Not verified here: real mail from the 1990s.

## Files old Macs sent, and signatures on documents (December 22, 2026)

AppleDouble, AppleSingle and BinHex: tests cover a BinHex file written by Python 3.10's `binascii` (names in Mac OS Roman, repeated bytes, literal `0x90`s), RFC 1741's own run-length examples, any one character changed and any cut, lengths that promise more than there is;
AppleDouble with names on its data fork, its header, its multipart, in Real Name and nowhere, names with quotes, line breaks and slashes, header or data missing or not what they say;
AppleSingle whose type is only the Finder's; a program under another name on the part; a wrapped picture in the HTML;
opening, saving, forwarding, the search index, and Delete Attachment taking both forks and leaving the other parts' numbers alone.

Canonical XML: the examples of C14N 1.0 §3.1 to §3.4 and §3.6 (without their DTDs, which Picacho refuses) and of Exclusive C14N §2.1 and §2.2, and a document with every kind of node as libxml2 2.15.4 writes it in each mode.
Signatures: files signed by xmlsec1 1.3.13 (C14N 1.0, 1.1 and exclusive, RSA, RSA-PSS and ECDSA, enveloped, enveloping, over one element, two signers) and by pyHanko 0.29.1 (PAdES, PKCS#7, signature and document timestamps, two signers), made by `tests/fixtures/esign/make.py`;
changed content, wrapped elements, ids given twice, forged and overflowing ByteRanges, a SHA-1 signature, a certificate swapped, DTDs, deep nesting and many namespaces.
Trusted lists: ETSI TS 119 615's Tables 1 and 2 cell by cell, qualifiers and criteria, histories, a list signed by someone else, changed, wrapped in another, expired or older, and a pivot.
Qualified is shown to be refused for a revoked certificate, no answer about revocation, no list, a withdrawn service and an ended certificate.

The EU's own lists as published on December 22, 2026 (`PICACHO_EU_LISTS=… cargo test the_eus_own_lists_are_read -- --ignored`): the LOTL (number 399, signed by a certificate of Official Journal C/2026/1944, whose six certificates were compared with the notice from the Publications Office), and the 30 country lists that could be downloaded (the United Kingdom's closed one among them), each with its signature checked and every service read.
Portugal's server refused the connection.
Real signed PDFs, asked online: the Czech list's (a qualified signature, with a timestamp by a listed service), the Norwegian (issuer not on the list, not qualified), the Spanish and Luxembourg (self-signed, unknown).

On the headless desktop, in light and dark and in the phone's layout: the details open under an attachment, with two signatures, before and after asking (`signedfile` and `signedfile asked` in the dev driver, which shows made-up results).

`sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite ran: 5,382 passed and 16 failed.
Fourteen are the sign-in code model's (`local_ai`), whose trained file isn't in the repository, and `a_long_press_selects_a_word_in_an_email_and_offers_to_copy_it`; all fifteen fail the same way without these changes.
`a_patchs_lines_select_and_copy_without_their_numbers` failed in the full run and passes alone, with these changes and without.

Not verified here: mail a real old Mac sent, signed files from other signing software than the above, Check Online clicked in the app (its parts were run against the real servers), a signature by a card or in the LT and LTA forms, macOS, Windows and phones, and the translations read by native speakers.

## Dependencies with advisories, arrow keys and TalkBack (December 22, 2026)

fcm_receiver_rs on reqwest 0.13 and p256 0.14 (Picacho-Patches' 0004): its own tests pass, among them the example of draft-ietf-webpush-encryption-04 decrypted with a key saved by the version before,
and registering, as an Android app and as a web push client, against a loopback HTTPS server that checks what is sent.
h2 0.3 and rustls-pemfile are no longer linked, nor, since pgp 0.23, is crypto-bigint 0.5.

gpui-base's own tests pass with its patches: 2,290, and 3 ignored.
In a right-to-left window a line of digits now takes the arrow keys as it is drawn, left to right.

TalkBack's positions, on an Android 14 emulator (1080 by 2400, status bar 63 pixels high), as `uiautomator dump` gives them for Get Started, drawn from 1212 to 1338: 1276 to 1402 before, 1213 to 1339 now.

## Default fonts, window frames, and what the first round left of RFC 7033 and RFC 9477 (December 22, 2026)

Fonts, on a computer whose Fontconfig puts an emoji font (Sillymoji: digits without width, a space 1.2 em wide) before sans-serif, serif and monospace: tests with fonts made for them (letters, emoji, Arabic alone, digits without a shape), and digits and spaces measured in an email in the generic families, a family nobody has, and none.
`a_long_press_selects_a_word_in_an_email_and_offers_to_copy_it`, noted above as failing on this computer, passes there now.
On the headless desktop, one email with digits, emoji, keycaps, Cyrillic, Chinese, Arabic and an SVG, with that setup and with the emoji font left out: digits in both, emoji from that font in the first and from Noto Color Emoji in the second.

Settings' corners in light and dark, in the dialog, with the theme editor over it and in a window of its own; the phone layout in a desktop window (list, Settings, account setup with an offered sign-in service, Report Abuse with a complaint address), light and dark.

WebFinger with a real domain: `gitlab.com` answers for any name, so it was asked about one that is nobody's, through Exchange's setup form in the app (`issuer <address>` in the dev driver), and by `cargo test -q a_real_domain_answers -- --ignored`, which has `example.com` without an answer too.

The review's findings were each reproduced by a test that failed first, but the one about logos, whose test needs the change itself:
a replayed message whose text continues its header, for complaint addresses and for List-Unsubscribe;
the address in `Referer`; ocsp-nocheck on ordinary and authorities' certificates;
an authority with noRevAvail past a message's 64th certificate, and two steps above a logo's;
words in a From domain; an issuer written with a backslash; public mailbox providers;
the found issuer on the server settings.

Not verified here: a sign-in through a WebFinger answer, an Exchange server taking the sign-in it names, a quoted complaint address at a real server, other desktops' Fontconfig setups, and macOS, Windows and phones.

`sh scripts/check-quick.sh` and `cargo fmt --check` pass, and so does `cargo clippy -q --all-targets --locked -- -D warnings`.
The full test suite ran with this computer's own fonts: 5,457 passed and one failed.
`mailbox_warning_opens_its_details_in_tree_and_rail_without_global_errors` failed while other builds ran, and passes alone (40 of 40 runs) and with the other `display::ui` tests.

## Packed files: deleting them, Outlook items, very large mail, and plain text (December 22, 2026)

Tests cover (`sync/mime/repack_tests.rs`, `tnef_items_tests.rs`, `inside_limits_tests.rs`, `packed_parts_tests.rs`, and those of each format):
a file taken out of winmail.dat with every other byte of it unchanged, its last file with and without a text or meeting left in it, a text only it has kept when winmail.dat itself goes;
a uuencoded file cut from 8-bit, base64 and signed text; both through a POP3 account's Delete and Detach.
Meeting requests, answers, proposals and cancellations with the UID and times of MS-OXCICAL §3.3's example, one occurrence, and those that don't say enough; attached contacts with a picture, tasks, appointments and requests; every byte of an item changed.
Wrong checksums (one, all, the message class's), MS-OXRTFCP §3.1.1's CRC, MacBinary of both versions with any header byte changed, links to the web and to a server, a disk, a script and an address with a user name.
uuencode in HTML and as a transfer encoding, and HTML that only looks like it.
A 500 MB message over a loopback IMAP server: winmail.dat, uuencoded text, AppleDouble and BinHex listed as their files, opened, saved and forwarded; a part that can't be opened asked for once.

A review found, and tests now hold, that a message unpacks to 500 files and 100 MB of BinHex at most, also in the index; that a text only winmail.dat has is shown or winmail.dat listed; damage between a stream's attributes; typed drafts; and in OpenPGP, a bad signature after one that can't be read, and names of unsigned files.
Each failed before its fix.

Read once, not added here: the 27 streams noted above.
All their files are listed as before, each file was deleted in turn and left the others, and two streams that are appointments give an event.

Plain text in the reader lost its line breaks, runs of spaces and indentation: gpui-base joins and folds them since 0.13 (December 8, after 0.2.0), in 1.0 and 1.1 alike.
Tests compare what its Markdown parser gives with the text for lists, tables, code, quotes, tabs and headings, draw a message and copy all of it back unchanged, and write and read 40,000 lines.

On the headless desktop, in light and dark: an invitation from winmail.dat with a file beside it, and plain text with columns, code and quotes.
In one of them only: a contact and a link from winmail.dat, a file from HTML mail, and plain text of 20,000 lines.

`sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite ran with other builds beside it: 5,484 passed and 2 failed, `the_background_waits_for_the_command_line_to_finish` and `a_disconnected_directory_leaves_no_one_behind`, which wait for time to pass and pass alone.

Not verified here: mail from a current Outlook or Exchange, answers taken by Outlook, and very large mail on JMAP, Proton, Tuta, Gmail, Graph and Exchange accounts, whose parts go through the same code as IMAP's.

## Signed files: old certificates, containers, and what came later (December 22, 2026)

The review of the document signatures: each of its seven findings, and both notes on the lists' cache, has a test that fails without its fix (`src/manage/esign/review_tests.rs`).

Generated files (`tests/fixtures/esign/make_later.py`), signed in 2021 with certificates that ended in 2022 and judged in 2026:
PAdES, XAdES and CAdES with validation data and archive timestamps are still good, and not without the archive timestamp;
a certificate revoked before the signature, and after it;
what an archive timestamp is over, changed; lists and answers by another authority or about another certificate;
ASiC-S and ASiC-E with XAdES and CAdES, extended, with more files than are signed and with changed ones; zips two programs could read differently, or that unpack without end;
a `.p7s` and a XAdES file beside what they are of and beside other files; a `.p7m` in a `.p7m`;
PDFs signed again, timestamped, filled in, commented on, changed, with a script added, at each DocMDP level and under a FieldMDP lock, and with bytes no section accounts for.

Trusted lists: a new Official Journal notice named above the old one, the old one taken off, and one whose certificates can't be told.
With the EU's own files (`PICACHO_EU_LISTS`, ignored tests): from the 2019 notice's certificates, the pivots lead to the one of C/2026/1944 known here.

The 745 test documents of the European Commission's DSS library, which aren't in the repository: none makes it panic, and the slowest takes about a second (51 signatures).
What they led to: signed attributes out of DER's order are checked as they were sent (12 signatures had been called changed), and RSASSA-PSS with a digest other than the SignerInfo's is unread, not changed.

On the headless desktop, with real pointer clicks and mail kept in a test account: the Czech trusted list's PDF is "not confirmed" when opened, with nothing downloaded;
**Check Online** asked the real servers and it became a qualified signature, not revoked, its timestamp proven, by a service on the EU list (Czechia).
A certified form filled in against the signer's word, a container with a file nobody signed, a `.p7m` with **Open Signed File** and a `.p7s` beside its file, in light mode.

`sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite ran: 5,511 passed, none failed.

Not verified here: **Open Signed File** clicked (a test opens the file through the same backend call), encrypted mail with a real security key (a test takes the keys away once the message is open), old signatures from real life rather than from the test corpora, a new Journal notice, as there has been none, macOS, Windows and phones, and the translations read by native speakers.

## Removing attachments, checked by what they hold (December 22, 2026)

A second review's findings were each reproduced by a test that failed first.
Four of them were in Picacho before packed files were (`712e13e2`), tried there with ordinary attachments:
the same file deleted twice from one listing took the other file of its name;
detached twice, it saved the note as the file and then removed the other;
a file sent in binary beside the one removed had its line endings changed;
and text after a `WWW.` address could be a link under another name.

`manage/removal_tests.rs` makes messages at random (text, base64, binary, unnamed and same-named files, uuencoded text, x-uuencode, winmail.dat with several files and damage after them, BinHex, AppleDouble, text beside HTML) and deletes or detaches files one after another, half the time from an older listing.
After each step every file and word not chosen is there, byte for byte, each file saved holds what was chosen, and a removal refused left the source as it was.
A file listed now, or told apart in an older listing, is never refused.
`PICACHO_REMOVALS` sets how many messages it makes: 120 with the suite, and 2,000 once here, where 7,864 removals were done (997 from an older listing) and 2,809 refused.

`sync/mime/removal_tests.rs` changes a rewritten message in eleven or twelve ways (another file, a word, a header field, a picture, a note, a file or the text of winmail.dat), each of which the check refuses.
Over loopback IMAP: a large message whose part fails to download at first, one over 25 MB opened when asked, and the account free while a part downloads.

Not verified here: a phone (the document written there is now synced; `SaveFile.java` was only compiled for errors of its own), opening a winmail.dat over 25 MB in the window, and services other than POP3 and IMAP.
What a server stored isn't downloaded again to be compared: the copy is checked before it's sent.

`sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite passed, 5,520 tests.
In the run before it, `a_patchs_lines_select_and_copy_without_their_numbers` failed with nothing selected; it passed 25 times alone, and in the last run.

## OpenPGP keys that can't be used for what they were picked for (December 22, 2026)

A review found that a key nothing can be encrypted to counted as usable, and came before one that works.
Each case in `manage/openpgp/usable_tests.rs` failed first with ordinary version 4 keys:
a key that only signs, or whose encryption subkey ended, chosen before a good one (PGP/MIME and inline);
an RSA primary key encrypted to against its flags;
a primary key that only certifies signing mail;
an expired key of yours signing though a good one, or a card, was there;
a new key refused though the only one was revoked;
and a lookup trading a usable key for one that isn't.

Keys without key flags, as old ones are, still encrypt and sign: an RSA key and a key with subkeys, with the flags taken out and signed again, and a DSA and Elgamal key made with GnuPG 2.4.9.
pgp can't encrypt to Elgamal, so that key is refused in words instead of with pgp's error.

`ed25519_zeros_tests.rs` imports two unlocked keys from GnuPG 2.4.9 whose secret starts with a zero octet, and signs with them.

Not verified here: a real card beside an expired key (a test uses a card's record without the card), and the translations read by native speakers.

## Signed files: a second review, hostile files and random changes (December 22, 2026)

The second review's eight findings and its notes on slow answers and deleted mail have tests that failed before their fixes (`second_review_tests.rs`, `hostile_tests.rs`, `trusted_list_tests.rs`, `revocation.rs`, `decrypted_rows_tests.rs`).
The files that crashed Picacho or kept it busy are made and read in a process of their own (`hostile_tests.rs`): lengths that refer to each other, crowded object streams and sections, fields and annotations without end, half a million `Include`s, two hundred thousand hashes, thirty million elements of two bytes, one list named hundreds of times.
Before, four of them crashed and five took more than 50 seconds; now each takes under 150 MB and, unoptimized, a few seconds (one, which looks for ids in a long document 16 times, about 12).

`mutation_tests.rs` changes 50 signed files at random (bytes, objects added with a table of their own, elements moved, files in containers renamed, signatures and validation data added the way they may be or nearly) and holds what is said against checks of its own.
Twenty-five minutes on eight processors, 2,477,099 changed files, 937,000 of them still with a signature that matches: no crash, none over 0.6 seconds, and none said to be as signed, or qualified, that isn't.
It found three of the gaps fixed here: an element around signed content, what an unsigned attribute says to read it as, and an empty folder in a container.
Taking out a check at a time (what the signed document refers to, a field's size, leftover objects, names in META-INF, what stands beside signed content, what follows the last signature, digests, the limit on lengths) makes it fail each time.

The 745 test documents of the European Commission's DSS library: the same answers as before but for three, now more cautious, and none runs out of its budget.
Of the 161 signatures there whose documents were only signed or timestamped again, 146 are now said to have something changed after them: those programs also write visible fields, form resources or metadata.

`sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite ran: 5,577 passed and one failed, `sorting_a_large_inbox_is_quick`, which compares two times and passes alone; it ran beside the eight processes above.

On the headless desktop, in light and dark: a form filled in and a PDF signed twice, a `.p7s` naming its file while closed, and one beside two files of one name, which couldn't be checked.

Not verified here: the phone's layout, macOS and Windows, and the new translations read by native speakers.

## Signed files: a third review (December 22, 2026)

Its six findings and its notes have tests that failed before their fixes (`third_review_tests.rs`, `hostile_tests.rs`, `crl_files.rs`).
Nothing added to a PDF is called harmless any more, and the code that compared its revisions is gone.
`preview_tests.rs` has Picacho's own preview read a PDF whose last section it can't, and show other text than was signed: such a file isn't checked.

Hostile files, before: one kept a processor busy past 50 seconds, and three took 0.8, 1.4 and 2.6 GB.
Looking through the loops again found another that didn't end (text and comments by the hundred thousand in a signature).
Now none of the 23 takes over 150 MB, and all but one end within a few seconds unoptimized (the one that looks for ids in a long document 16 times takes about 16).

`mutation_tests.rs` now holds who signed, when, revocation and qualified status against what is said of each file unchanged, and fails where too few signatures still match, as a reader that answers nothing would be.
It found six things passed over under "covers the whole file": loose text among a signature's unsigned properties, in another signature left out of what is signed, and in a container's other signature file; a stylesheet before a signature that holds its document; a manifest whose own signature no longer matches; and text after a `.p7m`'s end (seen on the desktop, then put into the test).
Twenty-five minutes on ten processors, 3,515,055 changed files, 1,310,000 of them still with a signature that matches: no crash, none over a second, and nothing said that isn't so.

The 745 test documents of the European Commission's DSS library: two PDFs now aren't checked, as their sections aren't as the format has them (one was made broken on purpose), and 33 signatures in containers with evidence records, or archive timestamps that don't match, now name those as not covered.

On the headless desktop: an 11 MB `.p7m` and a PDF with something added after both its signatures.

## Signed files: a fourth review (December 23, 2026)

Four readings in a row had each found another way for a stranger's file to crash Picacho or keep it busy once its message was opened, so opening one parses nothing any more (`Backend::seem_signed`); **Check Signature** reads a file, on a thread of its own.

The review's findings have tests that failed before their fixes (`fourth_review_tests.rs`, `document_tests.rs`, `hostile_tests.rs`):
60,000 elements between what one reader takes for a comment and another for CDATA overflowed the stack, and folders in folders ran past 50 seconds;
hundreds of signatures of a thousand long names took 498 MB, now 2;
an authority limited to other names, or to websites, vouched for a signer; `lnvoice.pdf` passed for `Invoice.pdf`; judging went on after its time; and XML too large to read was called unsigned.
Of the 27 hostile files none takes over 200 MB, and unoptimized the slowest takes about 20 seconds.

`mutation_tests.rs` for five minutes on eight processors: 497,076 changed files, nothing said that isn't so, none over 0.2 seconds.
The 745 test documents of the European Commission's DSS library: the same answers but for two damaged files, now said to be unreadable instead of unsigned.
The EU's own trusted lists are still read (`PICACHO_EU_LISTS`).

On the headless desktop, with pointer clicks, in light and dark: files that seem to be signed, a PDF and a container checked, the container's files a line each.

`sh scripts/check-quick.sh`, `cargo fmt --check` and `cargo clippy -q --all-targets --locked -- -D warnings` pass.
The full test suite ran: 5,562 passed and one failed, `writes_keep_the_activity_on_until_they_stop`, which waits for a moment when no other test writes; it passes alone.

Not verified here: **Cancel** clicked while a large file is read (a test stops a check through the same action), encrypted mail with a real security key, the phone's layout, macOS and Windows, and the new translations read by native speakers.

## Which key is chosen beside a version 5 key (December 22, 2026)

A review of how version 5 and Kyber keys are chosen was gone through; each finding failed first as a test in `openpgp/v5_choice_tests.rs`:
a version 4 key that expired, was revoked or only signs came before a version 5 key that works;
keys whose X448 subkey ended counted as usable, and an RSA key whose Kyber subkey isn't supported was encrypted to against its flags;
a key from an Autocrypt header, which anyone can send, kept out the one a lookup found;
a version 5 key hid the key on a card, kept its owner from creating another, and offered to ask for encrypted replies without an Autocrypt header to do it in;
a primary key that only certifies signed in place of a version 5 subkey;
and a key with a signing subkey over Brainpool P-512 was called one whose signatures don't check out.

`gpg --fingerprint` and `--with-fingerprint` (2.4.9, and `format_hexfingerprint` in 2.5.25) show the first 50 digits of a version 5 fingerprint, in fives; `gpg -k` and `--with-colons` all 64.
Both are taken when a key is checked. 50 digits are 200 bits, more than a version 4 fingerprint has.

The keys were made with GnuPG 2.5.25.
After patch 0003 the crate and GnuPG 2.5.25 opened 1,200 of each other's messages each way, to keys made anew, and GnuPG 2.4.9 70 without Kyber (`pgp/librepgp-interop/run.sh` in Picacho-Patches).

No independent review of the LibrePGP patches to `pgp` has been completed yet: `pgp/LIBREPGP.md` in Picacho-Patches is a guide for one.

Not verified here: a real card beside a version 5 key (a test uses a card's record without the card), **Find Key** against a server, and the translations read by native speakers.

## Removing attachments: where the original goes (December 23, 2026)

A third review's findings, each by a test that failed first (`manage/detach_tests.rs`, `detach_copy_tests.rs`, `saving_tests.rs`, `sync/mime/removal_tests.rs`), but for Android's:
two detaches to one new file, eight at once into one folder, a link in the way; all of a listing that didn't know of a file in the text;
an invitation, a reply's References, a list's header and a plain text beside HTML on the Graph fake, which now gives back only what it was given, and one that loses files;
the Gmail fake and an IMAP server answering with the original, also with the next upload failing; IMAP servers that don't say where the copy is, or have another message there; a contact with a manager, and a Mac file with a resource fork.

`sync/mime/stored_tests.rs` changes a copy put together another way in fourteen ways, each of which the comparison refuses.
Tuta's rule is tested against `safe_email_bridge`'s own parser, not a server.

Twelve of the new tests ran on `712e13e2` too, and all fail there: detaching over another file (one name, one folder, a link), the Graph and Gmail ones, the IMAP ones, and the two below about moving and archiving.
"All" of a listing taking a file it didn't name came after it, as did Outlook items and Mac files shown as other files.

Other places that delete an original after copying it were read.
Mail moved to a service that makes it anew was deleted for good, and archiving to Local Folders took a message for kept by its Message-ID alone; each has a test that failed first.

Three tests that failed now and then had causes in the code.
`a_disconnected_directory_leaves_no_one_behind`: a directory's watch stopped while keeping a change ended without a goodbye.
`serving_can_be_stopped`: the instance lock was closed but not let go of, so a program being started at that moment held it on.
`the_background_waits_for_the_command_line_to_finish`: a background process asking the command line's Picacho as that stopped got no answer, took it for one that stays, and didn't start.
The first two passed 60 times in a row after, and all three 200 times, 40 at once.
The third's own failure, once in a full run, wasn't seen again on the old code either: its fix has a test of that moment.

`cargo ndk check` passes for `arm64-v8a`; `SaveFile.java` compiles by itself.

Not verified here: any of these services' real servers, reading a document back on a phone, and Windows' and macOS' save dialogs.

## `dev` merged: the browser build and Pinal's key grants (December 23, 2026)

`dev`'s `src/sys.rs` rewrite was applied to both sides and to their common ancestor before merging, which left 36 of 94 conflicting files.

Pinal Accounts' key grants were read in a layout it doesn't send, and the confirmation code was derived another way.
`grant.rs` now follows `vault.svelte.js` and `za.js`, as `dev`'s `pinal_za.rs` did, and opens the vectors za.js made (`opens_what_za_js_seals`).

Not verified here: a sign-in with a real zero-access Pinal account.
`grant::retire` after a key rotation didn't work then; see the next entry.
The browser build doesn't compile (745 errors in the first pass; `web/README.md`).

## Server snoozing, unobtrusive signatures, PACC, OBJECTID+ and `issuemail` (December 23, 2026)

Pinal key rotation: Picacho sends `{below}` with its access token once a whole pass finds nothing sealed to an older key.
Pinal Accounts takes that from an app listed as holding the mail keys (its `server/key-app.js`, on the local branch `feat/retire-mail-keys-from-picacho`).
Its test signs tokens with its own keys and tries eleven that must be refused; Picacho's runs a rotation against its fake server, with mail sealed to the old key turning up between the passes.
Until that branch is deployed, Pinal Accounts answers 401 as before and the old keys stay.

IMAP `SNOOZE`: `live_imap_snooze` ran against Picacho Server at `043a0a2` with `imap.snooze` on (IMAP4rev2, UIDONLY and QRESYNC in use): snoozed, given another time in the Snoozed folder, brought back by the server unread, snoozed again and unsnoozed.
Fakes cover a server that makes the folder itself, one that refuses, one without SNOOZE, mail moved out by hand, an undone change of time, and mail the server never woke.

Sieve `snooze`: the same server's `SieveScript/validate` takes two scripts typed in the form Picacho writes, and refuses the time Picacho's own check refuses.
Picacho's own output is checked by its tests, not by a server.
The filter form and the setup screen naming the servers were looked at in light and dark.

Unobtrusive signatures: the draft's five test messages (Appendix A of -03) are read as signed, with the keys of draft-bre-openpgp-samples and RFC 9216's CA; changed, or put elsewhere, they're unsigned.

PACC is tested on the draft's example and on documents that break its schema; `issuemail` on RFC 9495's examples; OBJECTID+ against a fake server.

Not verified here: a rotation with a real zero-access account; PACC, `issuemail` and OBJECTID+ against real domains and servers (none known has them yet); macOS, Windows and iOS builds; Picacho run on an Android device.

`cargo test -q --locked --no-fail-fast` on Linux: 5664 passed, 63 ignored in the main suite; `cargo ndk -t arm64-v8a clippy --lib --locked` is clean.
`another_seed_samples_again_and_the_same_seed_repeats` had failed once: its model's weights were drawn afresh each run, and 11 of 2000 such models gave one answer whatever the seed. They come from a fixed seed now.

## Emoji fonts (December 23, 2026)

Looked at on a virtual desktop (Linux), with the fonts Sillymoji's checkout had built: Sillymoji, Sillymoji Extended, the system's (Noto Color Emoji) and Noto Color Emoji as an installed font, each switched to with an email open.
A test email had ZWJ sequences, skin tones, keycaps, flags, signs with and without U+FE0F, right-to-left text, and `font-family` lists naming other systems' emoji fonts; its subject, list row, a plain-text message and a quoted reply had emoji too.
The choice then moved into themes: the theme editor was looked at in light and dark in the phone layout, and saved themes naming `system` and an installed font were opened.
The email saved as PDF has the same emoji, and `pdftotext` reads them back.

`cargo test -q --locked --no-fail-fast` on Linux: 5677 passed, 63 ignored in the main suite.
`cargo ndk -t arm64-v8a clippy --lib --locked` is clean and `cargo check --target x86_64-pc-windows-gnu --locked` passes.

Not verified here: the download, as Sillymoji has no release yet (its checks are tested with a stand-in); Picacho run on Windows, macOS, Android or iOS; a macOS or iOS build.

## Zero-access sharing, busy times and events (December 23, 2026)

Picacho's own code against a real Picacho Server (043a0a2, two zero-access accounts, a loopback test server): a calendar with a sealed name shared to read and write, changed by the other account and read back, made read-only (the change refused), then no longer shared, its events still opening for the owner under the new key.
Busy times were published with no titles and withdrawn.
Following `/v1/mail/za/events`, new mail was heard 0.4 s after it was delivered and an event saved by another device 0.2 s after.
The same paths, a changed key, a server claiming the account's own calendar is someone else's, a server without the stream, and pushes (subscribed, verified, read, dropped) are tested against a fake server.
The Share panel, the calendar list and **Show when I'm busy** were looked at in light and dark on a virtual desktop.

Not verified here: a push through a real distributor (the server took the subscription as far as looking up the made-up endpoint's host); two real Pinal accounts; a proxy that holds the stream back; macOS, iOS and Android running.

## JMAP sign-in at a server's identity provider (December 23, 2026)

Tested against loopback servers that answer as Picacho Server does (its 401 with a Basic and a Bearer challenge, its protected resource metadata) and as its identity provider: signing in, renewing, giving the tokens up, with a client registered and with one typed in.
Refused there: metadata for another server or path, a provider's document naming another issuer, a challenge or redirect to another origin, and a callback from another issuer or from none.
The account form was looked at in light and dark on a virtual desktop.

`cargo test` ran for `oauth`, `jmap`, `sso`, `i18n::`, `backup`, `manage::model` and `display::`, not the whole suite.

Not verified here: a sign-in at a real Picacho Server with a real identity provider, on any system.

## JMAP share invitations (December 23, 2026)

Picacho's own code against a real Picacho Server (a local debug build of the same day, two accounts, `dav.ask_before_sharing` on):
one account shared a calendar and an address book from Picacho, and the other heard of both through the event source;
the calendar was accepted with a comment and listed with the owner's name, the address book declined with one, and no "shared with you" notice came for the calendar;
the owner read both answers and dismissed one.
With the same sign-in set up over CalDAV as well, the invitation was listed once.
The refusals, a state too old, more invitations than are kept, and a server without the capability are tested against a fake server.
Settings → Calendar and Contacts were looked at in light and dark, in Arabic, and Calendar in the phone layout, on a virtual desktop, with made-up invitations.

Seen there, in how Picacho draws text and not in this feature: a text starting with a number in a right-to-left language is drawn without the number (the day in "22 ديسمبر، 21:26").

Not verified here: a push through a real distributor; macOS, iOS and Android running.
