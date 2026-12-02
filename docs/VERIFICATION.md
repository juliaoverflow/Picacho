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

The application is launched as a macOS `.app` and inspected through its actual rendered window. The walkthrough checks initial layout, typing/search, message selection, compose fields, draft saving and reopening, folder navigation, account forms, validation, light/dark appearance, and keyboard shortcuts. It uses a separate data directory (now `PICACHO_DATA_DIR`) so test drafts and preferences do not enter the user's normal profile.

The saved draft was confirmed after restarting the application, with its recipient, subject, and body preserved. The account form rejected a missing email address before attempting any network connection. Both appearance modes were inspected in the running release app.

## Limits of verification

Local protocol tests cannot validate a particular provider's tenant policies, consent configuration, password, or OAuth registration. Live Gmail and Outlook OAuth consent/token refresh require the user's credentials and registered client. No real mailbox was connected and no external email was sent during development.

## Picacho update (October 24, 2026)

Rename to Picacho, provider list, Pinal sign-in, Settings, and menu bar. `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, and `cargo test --locked` pass (18 tests, 1 ignored live test). New tests cover the provider list and discovery fallback, the Add Account dialog, theme color and per-mailbox settings persistence, ID-token addresses, the loopback callback rejecting a forged state, and IMAP STARTTLS with a date-limited sync window. The release `.app` builds and launches. The redesigned screens were not inspected visually in this pass, and browser sign-in was not run against live Google, Microsoft, or Pinal servers.

## Three-unit reorganization (October 26, 2026)

Verified on Linux x86_64 with Rust 1.96.0. `cargo fmt --check`, strict Clippy for all targets, `cargo build --locked`, and `cargo test --locked -- --test-threads=1` pass: 27 passed, 1 opt-in discovery test ignored. The protocol tests used real loopback sockets and verified TLS certificates. The Linux GPUI dependency compatibility fix is recorded in ARCHITECTURE.md; no third-party source files were patched. The refactor preserves the existing database format, cache identities, and GPUI action namespace.

## Synchronization reliability (October 26, 2026)

Linux x86_64, Rust 1.96.0: formatting, strict all-target Clippy, and the full suite pass (41 tests passed, 2 opt-in checks ignored). Local fault coverage includes incomplete/failed IMAP snapshots, transient reconnect, expunge races, missing/reset UIDVALIDITY, unsolicited flags, cleanup disconnects, partially accepted bulk changes, invalid/duplicate POP3 UIDL rows, interrupted RETR, repair of a summary without raw data, transactional database failures, dot unstuffing, response-size limits and command deadlines.

The opt-in Dovecot comparison also passes: Dovecot 2.4.1-4 (7d8c0e5759), verified loopback TLS, isolated Maildir, Picacho versus Python imaplib/poplib UID/flag/body-hash results. IMAP moves, POP3 deduplication and local-folder preservation were exercised. Thunderbird and NeoMutt source reviews and exact reproduction instructions are recorded in [docs/SYNCHRONIZATION.md](SYNCHRONIZATION.md). Full desktop clients were not run against real user accounts.

## Responsive Display (October 26, 2026)

Formatting, strict all-target/all-feature Clippy, normal and sample-data builds pass. Both default and `sample-data` full test configurations pass with 45 tests and 2 opt-in checks ignored. The separate Dovecot comparison passes as well.

Four new GPUI tests cover eight viewport sizes from 1440×1000 to 360×320: settings bounds, wrapping synchronization choices, scrolling to account controls, locked-reader toolbar/password sizing, scrolling to Unlock, inline blank-input feedback and focus, narrow-reader Back navigation, bulk-selection controls, compose footer actions, onboarding and Add Account. Existing UI interaction tests also pass.

The native Linux GPUI application launched under Xvfb/Mesa; general and account settings were visually inspected at 1440×1000, 640×480 and 360×320. Long account names, horizontal account navigation and wrapping controls were checked using an isolated profile with synthetic accounts. Native encrypted-message unlocking was not exercised against a live Pinal account; its pane layout/interaction is covered by the headless GPUI tests. See [docs/DISPLAY.md](DISPLAY.md).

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

The renderer embeds Blitz 0.3.0-beta.6's DOM/HTML/paint crates without its standalone
shell or unrestricted network client. The scoped Stylo derive patch needed to
compile alongside GPUI is documented in
[Picacho-Patches](https://github.com/pinaltech/Picacho-Patches/tree/HEAD/stylo_derive); Linux's
Fontconfig API features are aligned in Cargo.toml.

## Incremental sync and Gmail limits (November 5, 2026)

Verified on macOS (Apple Silicon). `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test` pass: 70 passed, 2 ignored (live discovery, Dovecot not installed). New tests use a scripted CONDSTORE + X-GM-EXT-1 server over local TLS: an unchanged mailbox costs one SELECT; new mail and flag changes use `UID FETCH n:*` and `CHANGEDSINCE` with no SEARCH; a removal falls back to one SEARCH; everything uses one sign-in. Placeholder rows fill on demand; each Gmail message downloads once across labels; a `[THROTTLED]` reply pauses background work without contacting the server. A GPUI test draws placeholder rows and checks that they cannot be opened, selected or matched by filters. Eight reliability tests had been failing on macOS because their fixture's accepted sockets inherited non-blocking mode; the fixture now clears it, and they pass. Gmail's pre-login CAPABILITY was checked live (it lists `X-GM-EXT-1`); CONDSTORE is detected after sign-in at runtime and was not checked against a live Gmail account. The debug app launched with an empty profile; the new rows were not inspected against a real mailbox.

## Review fixes for subscriptions and sender checks (November 12, 2026)

Rust 1.98 is now the minimum: mail-auth 0.14 and later depend on mail-parser 1.0, which requires it. Older mail-auth releases need the same mail-parser, so pinning one would not help; `rust-version` in Cargo.toml and the README say so. Verified on macOS (Apple Silicon) with Rust 1.98.0: `cargo build --locked --all-targets` and `cargo test --locked -- --test-threads=1` pass: 143 passed, 2 ignored. Strict Clippy reports three lints in code this change does not touch (`forwarding.rs`, `ui.rs` nickname input, `html/document.rs`), and `cargo fmt --check` was already failing before it.

Unsubscribing trusts List-Unsubscribe only as far as a DKIM signature from the From address's domain covers it (RFC 8058). The newest of a sender's last five messages with a signed header is used, so a forged message can't redirect it; one click is used only when List-Unsubscribe-Post is signed too. Everything else asks first, naming the address or page. A mailto goes to one plain address with a fixed body; extra recipients, `cc`/`bcc` and the body are ignored. Junk and Trash are never offered, and one-click redirects must stay on HTTPS. Tests sign messages with RFC 8463's example key and check forged, replayed, unsigned and other-domain headers, and a GPUI test checks that Cancel sends nothing.

Sender checks (SPF, DKIM, DMARC) now wait for Check sender in a message's details, since each lookup reaches the sender's DNS when it is made. A message over a week old whose signature no longer verifies, or whose key is gone or revoked, reads "couldn't verify (key may have changed)" rather than failed; a changed body still fails. Exchange Online's internal hops (2603:10a6, 2603:10b6 and 2603:1096, named in Microsoft's domains at both ends) are skipped when finding where mail arrived, so SPF checks the sender's server. An unclosed `<head>` ends at `<body>` or block content, and previews decode entities once. The one-time subscription pass works in batches of 100.

Not verified here: keyring 4 finding Secret Service passwords saved by keyring 3 on Linux (the backend moved from dbus-secret-service to zbus); this needs a check on a Linux desktop.

## Security keys, brand logos and more alias services (November 27, 2026)

Verified on Linux x86_64 with Rust 1.100: `cargo build`, `cargo check --features sample-data`, `cargo check --target x86_64-pc-windows-gnu`, `cargo check --target aarch64-linux-android --lib` and `cargo test` pass (1280 passed, 17 ignored). Strict Clippy reports no lints in the files this change adds or edits; lints remain in code it doesn't touch (`composer.rs`, `views.rs`, `summary.rs` and others), and `cargo fmt --check` was already failing before it.

Tests cover: Fastmail's Masked Email against a fake account (listing without deleted addresses, making with a prefix, turning off, describing, deleting, refused updates, sessions that lack the capability or HTTPS) and reading a new Duck Address; BIMI with real, published mark certificates kept as fixtures (PayPal's VMC from DigiCert, SSL.com's CMC), checked at fixed times: chain to the bundled roots, expiry and not-yet-valid, another domain, a chain to no known root, VMC versus CMC, the embedded gzipped SVG drawn as PNG, and logos that reach outside themselves refused; logos shown only for messages that passed an enforced DMARC; S/MIME decryption with the private key behind the token interface for RSA and EC (P-256, ECDH with X9.63 and AES key wrap) recipients and AES-CBC and AES-GCM content, encrypted by OpenSSL's CMS; RSA and ECDSA SignedData written for a token and checked by the existing reader; a locked OpenPGP card passed over without asking; keyring cards counting as your key without anything secret kept; the PIN cache.

Not verified here: no OpenPGP card, YubiKey or PKCS#11 token was connected, so the PC/SC loader (`sync/pcsc.rs`), openpgp-card's signing and decryption on a card, and cryptoki against a real module (OpenSC, ykcs11) were not exercised; nor were macOS's PCSC framework or Windows' WinSCard run (Windows only compiles). Fastmail and DuckDuckGo were not contacted with real accounts, and DuckDuckGo's address endpoint is the one its browser extensions and password managers use, not a documented API. BIMI lookups and certificate fetches were not run against live DNS by the tests.

## Junk filter on this computer (November 29, 2026)

Verified on Linux with Rust 1.100.0: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo check --locked --features sample-data` and `cargo test --locked` pass (1688 passed, 21 ignored).

Tests cover the server header parser (SpamAssassin's status, level and hits forms, Rspamd's result line and milter action, Microsoft's SCL in both headers, bare flags, the preference for a spam verdict among several filters, keys matched only at word starts, values cut at 4 KB, and NaN, infinite and out-of-range scores refused); that only the topmost header counts, read through `parse_message` from a message carrying a forged "No" below the server's "Yes"; the verdict kept with the cached row, nothing stored without one, and an unreadable saved verdict losing only itself. The tokenizer is checked for senders, domains, subjects, linked sites, long words and ideographic scripts, and for its 500-token bound on a 20,000-word message; hashes for depending on the salt and its length; the chi-squared score for junk, good, mixed and unknown evidence, and for 5,000 clues without underflow. The store's tests teach, reteach the other way (taking back exactly what the first lesson added), forget, reset and bound token lists, including a torn blob. The judge is taught a dozen messages each way through a real store and backend: it judges nothing before, then calls new junk junk and new good mail good, spares starred mail, accounts left out and the filter off, judges mail moved out of Spam as taught, and by its words again once forgotten; trusted headers junk mail, a server's "not spam" never spares it, and taught junk stays junk. Organizing's test checks junk going to Spam before any rule while blocked senders still go to Trash. GPUI tests turn the filter on from Settings (saved), learn from the account's Spam and read inbox mail, set a server's trust rule (a filter left out, a score of 5, saved), ask before forgetting, and show the reader's banner only on mail the server's filter called spam. IMAP's listing is checked to ask for every header the parser reads.

Not verified here: real SpamAssassin, Rspamd and Microsoft 365 servers' headers beyond the documented formats tested, and JMAP servers other than the test fake answering `header:…:asText:all` properties (RFC 8621 §4.1.3 requires them).

## Instant notifications on iPhone and iPad (December 1, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass (2215 passed, 25 ignored); the library type-checks and passes Clippy for `aarch64-apple-ios` (with a stand-in C compiler for the C dependencies' build scripts, as no iOS SDK is installed here) and for `aarch64-linux-android` through cargo-ndk, with no lints in this crate (gpui-mobile, a patched dependency, has two "unnecessary unsafe" warnings of its own). The relay (`relay/`, its own lockfile) passes `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` (20 passed).

Tests cover: the relay's sealed endpoints (round trip, every byte tampered with refused, another relay's key, key rotation, Graph endpoints apart from Web Push's, malformed registrations); VAPID (RFC 8292 and the scheme before it, wrong audience, expired, lasting over a day, another key, a tampered token, keys off the curve); Web Push headers (TTL, Urgency, Topic, the `aes128gcm` encoding, short bodies); APNs payloads within 4 KiB (bodies too large go flagged without them), provider tokens signed and verifiable, APNs' answers mapped (410 and `BadDeviceToken` to `410 Gone`, throttling, failures); the HTTP API end to end with a fake APNs (register, push, idempotent endpoints, limits, 413/415/404/405, VAPID-restricted endpoints, Graph's validation echo and its `202` with the push delivered after); the rate limiter's refill and bound. In the app: the relay client (https only but for loopback, endpoints only on the relay's own origin and push path, a refusal's reason); payloads read from APNs' `userInfo` (version, instance, base64 and its bounds); endpoints kept and bounded; a JMAP account registered with the relay (device token, instance, VAPID key) and subscribed to its endpoint, kept so the relay isn't asked again, a verification pushed through the relay answered quietly, a change and a push too large for APNs checked, a cancelled check, another device's message and an unknown account refused, and everything removed when turned off; a Graph account's inbox subscribed to the relay's endpoint, kept, extended within a day of expiring, made again where Graph lost it, checked by a push and unsubscribed when turned off (against the Graph fake); the store moved into the App Group container, an encrypted one kept in or moved back to the app's own, leftovers put aside; keychain items moved over to the shared, after-first-unlock item as they're read, writes and removals covering both (keyring-core's mock store); a second process's writes noticed through `data_version`, and its opening leaving an encryption switch alone; the write activity on while writing and ended after; push state left out of backups; the Notification Service Extension's stand-ins covering every function the library calls in the app's Swift.

Not verified here: nothing on Apple's side was built or run. Swift, Objective-C and `project.yml` weren't compiled (no Xcode or XcodeGen on this machine; the YAML, plists, string catalogs and `HostStubs.c` were checked for syntax only), no APNs key or device was used, and the relay wasn't run against APNs, a JMAP server's real pushes or Microsoft Graph. Still to check on a device: the extension linking `libpicacho.a` with dead code stripping and staying within its memory, iOS letting the app be suspended with the store open in the App Group container (WAL readers) and the write activity's background time, Keychain access from the extension while locked (after first unlock), the filtering entitlement dropping pushes that brought nothing, and Apple's `aps-environment` detection from the provisioning profile.

## Signed Windows builds in CI and releases (December 1, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check` (after formatting one line in `display/ui.rs` that was already off), `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2280 passed, 27 ignored); no Rust changed. The workflows pass actionlint 1.7.9. The PowerShell (`scripts/bundle-windows.ps1`, `scripts/windows/Signing.psm1` and its tests) parses, and PSScriptAnalyzer's syntax, command and type compatibility rules find nothing for Windows PowerShell 5.1 or PowerShell 7. `scripts/windows/Signing.Tests.ps1` passes under PowerShell 7.5.4 on Linux (67 passed).

The tests cover: choosing how to sign (none, Artifact Signing, a certificate in the store, a .pfx, and which variable wins), signing required but not set up, and an expected signer required with it; Artifact Signing's endpoint (https, only `<region>.codesigning.azure.net`, no path, port, query or user name), account and profile names, its own timestamp server kept, one Azure credential excluding the others, and the dlib's metadata; timestamp URLs (http(s) only, no user name, no spaces); thumbprints and store names; signtool's arguments for each way, a .pfx's password passed but never shown; signature checks (valid, timestamped, the expected subject compared as a distinguished name but with its case, the expected thumbprint, unsigned files); and signing end to end with a stand-in signtool and signature reader: one signing for several files, tried again after failing and failing after three tries, a file signed by someone else or left unsigned after signing, a missing file or signtool. The pinned packages were checked: Microsoft.ArtifactSigning.Client 1.0.151's and WiX 5.0.2's SHA-256 as downloaded from nuget.org, and the dlib's Authenticode signature (Microsoft Corporation, with an RFC 3161 timestamp) read with OpenSSL.

Not verified here: nothing ran on Windows or on GitHub's runners. signtool, the Artifact Signing dlib, Get-AuthenticodeSignature, WiX and the workflows' Windows jobs weren't run, and no Azure Artifact Signing account, certificate or OpenID Connect sign-in was used, so the first beta after the `windows-signing` environment is set up is the first real signing. On Windows, the tests also check a real Microsoft signature (the SDK's signtool.exe); that part was skipped here. The Windows 11 Widgets provider (`packaging/windows/widgets`) wasn't part of the MSI then (see below).

## Windows widgets in the MSI, ARM64, and per-account Inbox and Unread widgets (December 1, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2284 passed, 27 ignored; in one earlier full run `display::biometric::fprintd::tests::three_misses_give_up_and_five_lock_the_reader` and `display::ui::scenes_tests::restored_scenes_get_their_drafts_back` failed and both passed when run again: the fprintd test fails whenever it runs beside the scenes test, through its process-wide miss count, untouched here). The widgets' C# (`packaging/windows/widgets`) builds with the .NET 8 SDK 8.0.428 on Linux (`EnableWindowsTargeting`) for `win-x64` and `win-arm64`, locked to `packages.lock.json`, with the recommended analyzers and warnings as errors: no warnings; `dotnet publish` makes the self-contained folder (214 files, about 110 MB) for each. `packaging/windows/widgets.Tests` passes (16 passed). The workflows pass actionlint 1.7.9. The PowerShell parses and PSScriptAnalyzer 1.23.0 finds nothing beyond style rules the scripts already don't follow (Write-Host, verbs), and nothing for its syntax, command and type compatibility rules for Windows PowerShell 5.1 and PowerShell 7. `scripts/windows/Widgets.Tests.ps1` (13 passed) and `Signing.Tests.ps1` (67 passed) pass under PowerShell 7.4.6 on Linux. WiX 5.0.2, under Wine 11.23 with the Windows .NET 8 runtime, compiles and links `picacho.wxs` with a fragment from `New-PicachoWidgetsWxs` for x64 and ARM64 (every reference resolved: `WIDGETSDIR`, `WidgetsExeFile`, the custom actions and their sequence); it then failed making the cabinet (`wixnative.exe`: invalid handle, with or without the new compression level), Wine's doing, so no MSI was written here.

The tests cover: in Rust, each account keeping its newest inbox mail and its older unread mail however busy another account is (a quiet account's three messages beside a busy one's 80; three unread messages older than its newest 25), All Accounts still newest first, the share shrinking with many accounts and bounded in all, `Store::newest_unread` (an account's and mailbox's alone, newest first, no bodies, from the `unread` index without sorting) and an older `unread` index made again with dates, once. In C#: a widget's state (this version's JSON, an earlier version's account id, broken, non-object, too long, too deep or wrongly typed state as the default, control characters and over-long ids refused, round trips) and a customization card's inputs; the snapshot read with nulls, rows and text bounded, Markdown links and template expressions broken, sizes and depths refused; the Inbox widget set to one account (its mail, unread count, chip, links to its inbox and composer, ids escaped), unread mail alone (and its empty text), All Accounts as the workspace's (a hidden account's mail and packages left out, named for the workspace or the only account), the Unread Mail widget per account (count, Picacho's words for it, latest unread and its link), a removed account falling back to All Accounts, the chip's cycle, Packages and Receipts per account with their totals, the customization card (choices, selection, unread only for the Inbox alone), Picacho's own words, every template's expressions present in its data and every template drawn, and the snapshot file read again only when changed with the last good one kept. In PowerShell: architectures, MSIX versions from Cargo.toml's, the Windows App SDK version agreeing with the manifest's runtime, the manifest given the build's architecture, version, publisher (the unsigned OID when unsigned) and runtime version, with Customize on the four account widgets, bad versions, publishers and runtimes refused, a DTD refused, a package's identity read from its zip, stable GUIDs, the WiX fragment (every file, one component per folder with an HKCU key path and RemoveFolder, unique valid ids, nested folders, deterministic, unsafe names refused, escaping), and the folder digest the release jobs compare.

Not verified here: nothing ran on Windows. The provider wasn't started by the Widgets Board, `PicachoWidgets.exe -RegisterPackage` and `-UnregisterPackage` (PackageManager, the unsigned-package option, the Windows App SDK runtime's installation), makepri, makeappx, signing the widgets and their package, WiX's binding and ICE validation, the MSI's custom actions (on install, repair, upgrade, uninstall and rollback), and the ARM64 cross-build of `picacho.exe` (OpenSSL, ring and GPUI for `aarch64-pc-windows-msvc`) weren't run; the workflows' Windows jobs are their first run. Still to check on Windows 11: that the board lists the five widgets and shows Customize on four, that a sparse package's COM server started by the board has package identity without a `msix` element in the exe's manifest, that `Get-AuthenticodeSignature` verifies the signed MSIX in the signing job, and the self-contained provider's start time.


## KDE Plasma's Unread Mail widget, and the .deb, .rpm and AppImage (December 1, 2026)

Verified on Linux x86_64 (CachyOS, KDE Plasma 6.8.3) with Rust 1.100: `cargo fmt --check`, `cargo check --locked`, `cargo check --locked --features sample-data`, `cargo clippy --all-targets --locked -- -D warnings` (and for `x86_64-pc-windows-gnu`) and `cargo test --locked` pass (2307 passed, 27 ignored; in one earlier full run `sync::oauth::tests::loopback_callback_ignores_forged_state` failed with a reset loopback connection and passed when run again, untouched here). The release workflow passes actionlint 1.7.9 (without shellcheck). `qmllint` finds nothing in the widgets, and each of the five loads in `plasmoidviewer` (offscreen, a scratch home and a made-up snapshot) without a QML error.

Checked by hand: the Unread Mail widget's count, account name, subtitle, newest unread message and Plasma status for All Inboxes, each account, an account the workspace hides (counted only when chosen, its mail left out of All Inboxes) and a removed one (All Inboxes again), with nothing unread (status passive: hidden in the tray) and with the workspace's name; the Inbox widget likewise, with its links. `scripts/package-linux.sh` built the `.deb` (with Arch's dpkg-deb 1.23.11, and without it by `ar` and `tar`, both read back by dpkg-deb: control fields, every file root's, modes, the Plasma widgets' translated metadata at this version) byte for byte the same twice, and the AppImage, which started on its own (`--widget-json` in a scratch home). The AppImage's verification window, run in `kwin_wayland --virtual` with the working folder and variables `prepare_webview` sets, ran the AppImage's WebKitWebProcess and WebKitNetworkProcess (not the system's), loaded its injected bundle, glib-networking and GnuTLS, and held HTTPS connections to Proton's verification page. Picacho itself, built from this tree and run from the AppImage in that compositor with a private session bus and home, wrote its desktop entry starting the `.AppImage` file (not the folder it mounts) and installed the five widgets and KRunner's plugin; run again with a staged package's `/usr/share` in `XDG_DATA_DIRS`, it removed all of them. The tests cover the AppImage found only by the executable inside it (another AppImage's variables, relative or missing paths and a file name with a line break refused), the webview's variables for what the AppImage holds, every file in `packaging/linux/plasmoids` installed (and nothing else), each widget's names and version, a packaged widget replacing Picacho's copy, only desktop entries Picacho marked removed, and the system's data folders without the user's own or relative ones. The script refuses bad formats, pre-release versions, labels, update information and build folders, and its pinned downloads (appimagetool 1.9.1, runtime 20251108) are checked by SHA-256.

Not verified here: nothing ran on Ubuntu, Debian, Fedora or openSUSE, nor on aarch64. dpkg-shlibdeps (no dpkg database here) and rpmbuild's library dependencies weren't checked: Arch's rpm 6, run from a folder of its own, found none even for a one-file spec, so the script's check stopped the `.rpm` here as it should; the workflow's `linux-packages` job (Ubuntu 22.04 build, the `.deb` installed there, the `.rpm` and AppImage on Fedora) is their first run, and Picacho hasn't been built on Ubuntu 22.04 before (its libraries are older than the Flatpak's GNOME 51). The AppImage was built from this system's libraries (which have no GdkPixbuf loaders of their own, and needed patchelf 0.18.0 from NixOS's release), not Ubuntu 22.04's; WebKit's patched helper folder there is `/usr/lib/<triplet>/webkit2gtk-4.1`, which `appdir.py` finds the same way. Proton's CAPTCHA wasn't solved, and Plasma's real panel and system tray (the badge's size, the passive status hiding it, the popup) were seen only through the offscreen viewer's logs.

## Copied sign-in codes marked sensitive on every system (December 1, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2312 passed, 27 ignored; in one earlier full run `display::biometric::fprintd::tests::three_misses_give_up_and_five_lock_the_reader`, which shares a static miss counter with its neighbors, failed and then passed alone three times and in the next full run, untouched here). The binary passes Clippy with `-D warnings` for `x86_64-pc-windows-gnu` and for `aarch64-apple-darwin` (with a stand-in C compiler that preprocesses with clang and writes empty objects, and an empty `shaders.metallib`, as no macOS SDK is installed here; this also showed two dead-code warnings for `NativeModel`, used on macOS only by tests, now allowed there outside tests); the library passes it for `aarch64-linux-android` through cargo-ndk; `scripts/check-ios-secret-clipboard.sh` passes for `aarch64-apple-ios`.

Tests cover: what may be copied (empty, too long, newlines, carriage returns, escapes and NUL refused, the clipboard left alone); a copied code cleared once `LIFETIME` has passed and not a second before; something copied since left on the clipboard; and a later copy lasting its own lifetime, not cleared by an earlier copy's expiry (all through GPUI's test clipboard, which the unmarked fallback uses).

Not verified here: nothing ran on macOS, iOS or Windows, and Picacho's own clipboard wasn't checked on this computer's desktop (left alone: the copy would have replaced what was on it). Still to check by hand: on macOS, `pbpaste` and a clipboard manager (Maccy) seeing the code without recording it, and Universal Clipboard not offering it to an iPhone; on iOS, the code pasting in Safari and gone after two minutes, and not offered to a Mac; on Windows, Win+V's history and cloud clipboard leaving it out; on Linux, `wl-paste --list-types` listing `x-kde-passwordManagerHint` under KDE Plasma (data-control) and Klipper not recording it, the code pasting on GNOME (no data-control, so arboard's X11 through XWayland) and inside the Flatpak (no X11 socket alongside Wayland, so the unmarked fallback), and the clipboard cleared after two minutes in each.

## Client certificates for JMAP, Exchange, CalDAV, CardDAV and LDAP (December 2, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2450 passed, 27 ignored). The binary passes Clippy with `-D warnings` for `x86_64-pc-windows-gnu`, and the library for `aarch64-linux-android` through cargo-ndk.

Tests cover: web clients presenting an account's certificate to a server that refuses the handshake without one, verified through an authority, under an exception (the lenient connector carries it), and through the second handshake made while other servers have exceptions; refused without it and for `Tls::public` (servers others name), and `Tls`'s debug form never showing the key; an LDAPS directory asking for a certificate signed in to with SASL EXTERNAL (no DN, no authorization identity), staying anonymous where EXTERNAL isn't supported, refusing on invalid credentials, and nothing sent over a plain connection; a calendar feed over HTTPS asking for a certificate, refused without one, a wrong password keeping nothing, the certificate tried once before it's kept, then presented when the calendar is read (the event read), kept when the server's settings are written again, gone from the keychain once removed or the source disconnected; sources signing in as a mail account presenting the account's certificate and taking none of their own, API sources neither; which accounts take one.

Not verified here: nothing ran on macOS, iOS or Windows, and no real JMAP, Exchange, CalDAV, CardDAV or LDAP server asking for a certificate was tried. Still to check by hand: an Exchange Server with IIS client certificate mapping (Autodiscover, EWS and streaming notifications), a JMAP server behind a proxy requiring certificates (WebSocket push included), Nextcloud or Radicale behind nginx `ssl_verify_client on`, and OpenLDAP with `TLSVerifyClient demand` and an `authz-regexp` for EXTERNAL; and the Settings → Calendar and Contacts → Client certificates group on each desktop.

## Event and task notes on several lines (December 2, 2026)

Verified on Linux x86_64 with Rust 1.100.1: `cargo fmt --check`, `cargo check --locked --all-targets`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` pass (2603 passed, 29 ignored).

Tests cover: a task's notes opened with their line breaks and taller than a one-line field; Enter adding a line, Tab moving focus without changing the notes, and Ctrl+Enter (`secondary-enter`) saving the Tasks editor and the event editor; an event's notes kept, as a multi-line field, when the editor moves to its own window and back; notes over 1 MB refused with the editor left open; cleaning (CRLF, lone CR and Unicode separators to `\n`, control characters dropped, tabs kept, trailing blanks trimmed, the limit counted in bytes as saved); and iCalendar's TEXT escaping every line break, a lone CR included.

Not verified here: nothing ran on macOS, Windows, Android or iOS, and the fields weren't tried by hand in a running window (growing to 12 lines and scrolling, ⌘↩ on a Mac, the phone keyboard's Return key adding a line).
