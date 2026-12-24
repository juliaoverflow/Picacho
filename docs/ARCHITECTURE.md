# Architecture

Picacho has three units. `main.rs` only opens the data directory and starts the app.

| Unit | Responsibility | Entry points |
| --- | --- | --- |
| **Sync** (`src/sync/`) | Provider APIs, discovery, OAuth, verified TLS, IMAP/POP3/SMTP and JMAP exchanges, MIME decoding | `imap`, `pop`, `smtp`, `jmap`, `discover`, `oauth` |
| **Manage** (`src/manage/`) | Account operations, per-account serialization, cache reconciliation, SQLite, local drafts, encryption and readable in-memory messages | `Backend`, `Store`, domain types in `model` |
| **Display** (`src/display/`) | GPUI events and views, settings, message reader, assets and notifications | `run`, `ui`, `settings`, `reader` |
| **Display, mobile** (`src/display-mobile/`) | The phone and tablet presentation of the same `MailApp` state: navigation stack, bottom bars, sheets, swipes, safe area and keyboard | `mobile_root`, `Mobile` |

Display invokes Manage on GPUI's background executor. Manage coordinates Sync and persists completed results.
Sync's protocol helpers have no database or UI access. Domain types are shared from Manage.
OAuth currently saves refreshed credentials through Manage's keychain helper; credentials never enter SQLite.
The internal `transport` facade keeps the coordinator's imports small, while protocol implementations remain in separate files.

## Where to make changes

One line per subsystem. Short ones are here in full; the rest link to a page in `architecture/`. Find the subsystem with `rg -n '<feature>' docs/ARCHITECTURE.md`, then read only that page.

- New provider: start with Sync discovery/OAuth and Manage's `Service`/`Account`. Keep server-specific behavior out of views.
- Incoming protocol: change Sync's `imap.rs` or `pop.rs`; update the coordinator in `manage/backend.rs` for persistence policy.
- [Tuta Mail (`Provider::Tuta`, `Account::tuta`)](architecture/tuta.md): `sync/tuta.rs`, `sync/tuta/webauthn.rs`, `manage/tuta_security.rs`
- [JMAP (RFC 8620/8621)](architecture/jmap.md): `sync/jmap.rs`, `sync/jmap/link.rs`, `sync/websocket.rs`
- [The Gmail API and Microsoft Graph (`Account::api`, Gmail and Outlook accounts only)](architecture/gmail-api-and-graph.md): `sync/gmail.rs`, `sync/graph.rs`, `sync/rest.rs`
- [LDAP directories (contacts only)](architecture/ldap.md): `sync/ldap.rs`, `sync/sasl.rs`, `sync/gss.rs`
- Exchange Web Services (`Provider::Ews`): `sync/ews.rs` is the SOAP client (Autodiscover, sign-in by NTLMv2 in `sync/ews/ntlm.rs`, Kerberos through `sync/gss.rs`, Basic, or an organization's token;
  NTLM and Kerberos bound to the TLS channel; streaming notifications for push), `manage/ews.rs` what each account operation does, dispatched like Graph's (`Account::ews`).
  Inbox rules come back in Graph's JSON shape so `manage/api_filters.rs` serves both.
  Calendars and contacts read Exchange's MIME content (iCalendar, vCard) with the CalDAV/CardDAV parsers.
  The fake (`sync/ews/tests.rs`) checks NTLMv2 answers against its password and serves `manage/ews_tests.rs`.
- [Exchange ActiveSync (`Account::activesync`, an Exchange account whose `ews_url` is `/Microsoft-Server-ActiveSync`)](architecture/exchange-activesync.md): `sync/ews/activesync.rs`, `sync/ews/activesync/wbxml.rs`, `manage/activesync.rs`
- [Proxies (Settings → Network)](architecture/proxies.md): `sync/proxy/`, `proxy/eyeballs.rs` (Happy Eyeballs), `proxy/tunnel.rs`, `proxy/pac.rs`
- [Name lookups (Settings → Network → Encrypted DNS)](architecture/dns.md): `sync/dns.rs`, `sync/dns_ddr.rs`, `sync/dns_gateway.rs`, `sync/dns_svcb.rs`, `sync/dns_ede.rs`, `sync/trust/ech.rs`, `display/network.rs`, `auth.rs`
- [OAuth beyond the browser (`sync/oauth/`)](architecture/oauth.md): `sync/oauth/`, `jose.rs`, `dpop.rs`, `mtls.rs`
- [Certificate trust (Settings → Network → Certificates)](architecture/certificate-trust.md): `sync/trust/`, `manage/smime.rs`, `trust/http.rs`
- [IMAP extensions and the session stream (COMPRESS, IDLE waits)](architecture/imap-extensions.md): `sync/imap.rs`, `sync/stream.rs`, `sync/imap_session.rs`
- [Running without a window](architecture/background-monitor.md): `manage/background.rs`, `manage/follow_up.rs`, `manage/shared.rs`
- [Organization policies (managed deployment)](architecture/organization-policies.md): `manage/policy.rs`, `policy_tests.rs`, `display/applock_programs.rs`
- [Memory of what's kept for long](architecture/memory.md): `manage/shared_str.rs`, `model.rs`, `manage/memory.rs`
- Database/cache: change `manage/store.rs`. Existing profiles open without a migration or data-directory rename in this reorganization.
  SQLite is SQLCipher's (rusqlite's `bundled-sqlcipher`), which reads and writes plain files without a key;
  `manage/vault.rs` keeps the optional database key in the keychain (or, with `manage/vault_keys.rs`, only wrapped by security keys) and tells encrypted files from plain ones, and `Store::set_encrypted` rewrites the file with `sqlcipher_export` while holding every connection.
  Open stores with `Store::open` (the keychain) or, in tests, `Store::open_with_keys` with `vault::MemoryKeys`.
- Storage of a message: its row in `messages` holds its metadata as JSON (`data`), without its text and HTML, which are in `message_bodies` (so flag changes and list queries don't read or rewrite them;
  `write_messages` keeps both, and `FULL_DATA` with `BODIES` reads a whole message back), and its downloaded source in `message_sources`.
  Triggers on each keep the full-text index (`message_text`), the scan generation and the system search queue up to date.
- Credentials: `store::secret_entry`, the system keychain through keyring; inside Flatpak, `manage/portal_keyring.rs`, an oo7 keyring file encrypted with the Secret portal's key, which moved each credential an earlier build left in the host's Secret Service on first read while the transition release (0.2.0) allowed `org.freedesktop.secrets`;
  the manifest no longer does (a desktop without a Secret portal opts in with `flatpak override --user --talk-name=org.freedesktop.secrets tech.pinal.picacho`, and credentials still in the host's service then move across as before).
- [App lock](architecture/app-lock.md): `manage/applock.rs`, `display/applock.rs`, `display/biometric.rs`
- [Code and math in formatted mail](architecture/code-and-math.md): `manage/typeset/`, `sync/smtp.rs`, `code.rs`
- Zero-access Pinal Mail (`docs/ZERO-ACCESS.md`, "Picacho, as built"): `sync/za/` (formats, routes, events, sharing) and `manage/zero_access.rs`, with `za_share.rs` (sharing, sealed names), `za_push.rs` (what changed, Web Push), `za_watch.rs` (the event stream) and `calendar_pinal.rs` (calendars, busy times) beside it.
- Encryption: Pinal Mail's zero-access encryption is `manage/crypto.rs`; OpenPGP with the person's own keys (keyring in the keychain, PGP/MIME reading, signature checks, signing and encrypting outgoing mail) is `manage/openpgp.rs`, reached through `Backend::plaintext_of` when reading and `smtp::protected` when sending;
  Mail in LibrePGP's OCB packet, which GnuPG sends to keys it made, is opened in `openpgp/nested.rs`; `openpgp/librepgp.rs` tests it with GnuPG's own output.
  LibrePGP's version 5 keys, their signatures and Kyber are read by our patched `pgp` (patches 0004 to 0008 in Picacho-Patches, with a guide to them in its `pgp/LIBREPGP.md`); `openpgp/v5.rs` decides when mail is encrypted to them (only without another key), and keeps them out of Autocrypt headers and key directories.
  What a key can be used for (whether mail can be encrypted to it, whether it signs, by its subkeys, algorithm and key flags) and which of several keys is chosen is `openpgp/usable.rs`.
  Post-quantum OpenPGP (RFC 9980: ML-KEM and ML-DSA keys made and read, ML-KEM subkeys preferred, AES-256 for them) is `manage/openpgp/pqc.rs`, on rPGP's `pqc` feature.
  Settings → Encryption is `display/encryption.rs`, with S/MIME certificates and key lookup.
  Plaintext from encrypted mail must stay in memory (`Protection::Pinal` keeps it out of the cache for both).
- [Shared and delegated mailboxes](architecture/delegated-mailboxes.md): `manage/model.rs`, `display/settings.rs`, `sync/smtp.rs`
- [Recipient rules (Settings → Composing → Recipient rules)](architecture/recipient-rules.md): `manage/compose_rules.rs`, `manage/rules_enforcement.rs`, `crl_files.rs`
- [Patch series](architecture/patch-series.md): `manage/patch_series.rs`, `patch_series_tests.rs`, `display/patch_series.rs`
- [Contacts and calendars](architecture/contacts-and-calendars.md): `sync/dav.rs`, `sync/dav/expand.rs`, `sync/dav/ordered.rs`, `sync/caldav/expansion.rs`
- [Security keys](architecture/security-keys.md): `manage/hardware.rs`, `manage/openpgp/card.rs`, `sync/pcsc.rs`
- Brand logos (BIMI): `sync/bimi.rs` reads the record (`default` selector only), fetches and verifies the mark certificate against `assets/bimi/roots.pem` (the Mark Verifying Authorities' roots, with their sources and fingerprints) and draws the certificate's embedded SVG;
  `manage/bimi.rs` keeps each domain's logo (PNG in `bimi/`, rechecked weekly, revocation through `smime::revocation`) and which checked messages showed it, so a row never shows a logo for a message that wasn't itself checked.
  It runs inside Check sender (`MailApp::check_sender`), or on opening with the `bimi_auto` preference.
- [Senders' pictures](architecture/sender-pictures.md): `manage/sender_pictures.rs`, `sync/avatars.rs`, `sync/site_icon.rs`
- Fastmail's Masked Email is `sync/masked_email.rs` (an API token's own session, or `jmap::Session` implementing `masked_email::Caller`), dispatched from `manage/forwarding.rs` as `Api::Masked`;
  DuckDuckGo's Duck Addresses go through `sync/forwarding.rs`'s REST client, kept here since its API can't list them (`ForwardingService::lists_aliases`).
  iCloud Hide My Email has no API for other apps (only Apple's own, behind an Apple ID session), so it isn't offered.
- Reports that arrive as mail are read by `sync/dsn.rs` (delivery, RFC 3464), `sync/tls_rpt.rs` (TLS-RPT, RFC 8460), `sync/dmarc_report.rs` (DMARC aggregate, RFC 9990, and RFC 7489's) and `sync/arf.rs` (feedback reports, ARF, RFC 5965 with RFC 6430, RFC 6591, RFC 6692 and RFC 9991), once per message in `Backend::reports` (`manage/message_reports.rs`), and drawn above the text by `display/report_cards.rs`.
- Unobtrusive signatures (draft-ietf-mailmaint-unobtrusive-signatures, reading only): `manage/unobtrusive.rs` finds them, `openpgp::open` and `smime::open_checked` check them; one that fails is never mentioned.
- Who may issue S/MIME certificates for a domain's addresses (CAA `issuemail`, RFC 9495): `sync/caa.rs`, for domain health.
- A domain's own configuration for mail apps (PACC): `sync/pacc.rs`, the first of `discover.rs`'s sources.
- OBJECTID+ (IMAP): `sync/imap_objectid.rs` rewrites its replies into RFC 8474's as `ImapSession` reads them.
- Whether a DKIM signature asked for reports of its failure, and a domain's reporting record (RFC 6651): `sync/dkim_reports.rs`, for the report card and domain health.
- Server filters that look in an address book (`sync/sieve_lists.rs`, RFC 6134), notify by mail (`sync/sieve_notify.rs`, RFC 5436), send mail on without failure notices (`sync/sieve_delivery.rs`, RFC 6009) or snooze mail (`sync/sieve_snooze.rs`), beside `sync/sieve.rs` (writing) and `sync/sieve_parse.rs` (reading, and checking a script written by hand).
  The check follows which extensions a script may use where (`sync/sieve_ihave.rs`, RFC 5463; `sync/sieve_needs.rs` says what needs which) and the arguments of `environment` (`sync/sieve_environment.rs`, RFC 5183) and `convert` (`sync/sieve_convert.rs`, RFC 6558).
- Report Abuse sends such a report: `manage/abuse_reports.rs` (whom to, from Picacho's own sender checks), `sync/arf/compose.rs` (RFC 5965's parts, as `Draft::abuse_report`) and `display/abuse_report.rs` (the dialog).
  The sender's own complaint address (CFBL-Address, RFC 9477) is read by `sync/cfbl.rs`, which believes it only by the verified signatures `auth::check` leaves in `Details::signatures`; `sync/arf/xarf.rs` writes the report as XARF for those that ask.
- Sign-ins' TLS channel bindings (`tls-exporter`, `tls-server-end-point`) and which one a server takes: `sync/sasl_binding.rs`, used by `sync/sasl.rs`; sign-ins run in `sasl::signing_in`.
- Passwords as SCRAM hashes them: `sync/precis.rs` (OpaqueString, RFC 8265, on RFC 8264's FreeformClass; and SASLprep), tried in turn by `sasl::signing_in`.
- OpenPGP key discovery (WKD, keys.openpgp.org, Autocrypt) is `sync/keys.rs`; S/MIME is `manage/smime.rs`, on the OpenSSL already linked for TLS. Both are read in `Backend::plaintext_of` and written in `smtp::protected`; sealed drafts are `Backend::draft_upload` and `draft_from`.
  S/MIME certificate handling (RFC 8550, RFC 9598): addresses and comparing them in `smime/address.rs`, key usage and weak keys in `smime/profile.rs`, signingCertificate attributes in `smime/ess.rs`, CRLs carried in mail in `smime/revocation.rs` (kept by `Backend::keep_carried_crls`).
  Certificates without revocation information (noRevAvail, RFC 9608), and what makes one invalid, are `smime/no_rev_avail.rs`: every revocation check asks `skips_revocation` first.
  Name constraints over SmtpUTF8Mailbox, which OpenSSL misreads, are checked in `smime/constraints.rs` (through a libcrypto verify callback); keeping correspondents' certificates, with SMIMEEncryptionKeyPreference (RFC 8551 §2.5.3), is `smime/learning.rs`.
  What their mail or their certificate (RFC 4262) says they can decrypt, and the cipher chosen from it, is `smime/capabilities.rs`.
- [Signatures on attached documents (PAdES, XAdES, CAdES, ASiC, eIDAS)](architecture/document-signatures.md): `manage/esign.rs`, `manage/esign/`, `smime/document.rs`, `smime/cades.rs`, `smime/evidence.rs`, `display/esign.rs`
- [S/MIME with Ed25519, X25519, ML-DSA and ML-KEM](architecture/smime-algorithms.md): `smime/keys.rs`, `smime/signatures.rs`, `smime/x25519.rs`
- Reduce motion: `display/motion.rs` reads the system's setting and feeds `App::set_reduce_motion`, which GPUI's animations follow; spinners read `STILL`. The system's contrast setting (`system_prefers_contrast`; on Linux and the BSDs the desktop portal, then KDE's `kdeglobals` in `display/desktop_contrast.rs` or GNOME's gsettings) feeds emails' `prefers-contrast`.
- [Inbox categories (Primary, Promotions, Social…)](architecture/inbox-categories.md): `manage/categories.rs`, `display/categories.rs`, `manage/gmail.rs`
- [The message list's order](architecture/list-sort.md): `display/list_sort.rs`, `display/thread.rs`, `display/listed.rs`
- [Pin to Top and conversations split or merged by hand](architecture/pins.md): `manage/pins.rs`, `manage/threading.rs`, `store_pins.rs`
- [The Quick Filter bar](architecture/quick-filter.md): `display/quick_filter.rs`
- [Junk filter](architecture/junk.md): `manage/junk.rs`, `manage/junk/bayes.rs`, `manage/junk/headers.rs`
- [Look-alike senders (display-name impersonation and look-alike domains)](architecture/impersonation.md): `manage/impersonation.rs`, `impersonation_tests.rs`, `display/impersonation.rs`
- Mail carrying someone else's sign-in code: `manage/device_codes.rs`, `display/device_codes.rs` ([Cross-device sign-in and RFC 10027](architecture/oauth.md))
- [Archiving by date and folder cleanup](architecture/retention.md): `manage/retention.rs`, `display/retention.rs`
- [The message list's table view](architecture/list-columns.md): `manage/list_columns.rs`, `display/list_table.rs`
- [Secondary colors](architecture/hues.md): `display/hues.rs`
- [Emoji fonts](architecture/emoji.md): `manage/emoji_fonts.rs`, `display/emoji/`, `display/theme_emoji.rs`
- [Label colors](architecture/label-colors.md): `manage/label_colors.rs`, `display/label_colors.rs`
- Expires (RFC 10080): `manage/expiry.rs` reads the header's date and offers the composer's choices; `Mail::expires` keeps it, `display/expiry.rs` draws the row's mark and the reader's banner, `display/composer/expiry.rs` sets `Draft::expires_at`, which `smtp::build` writes; `is:expired` is in `manage/search.rs`.
- What senders say of a message, read by `sync/mime/sender_fields.rs` for a source and for every listing, kept by `Mail::authors`, `security_label` and `context`, and drawn by `display/sender_fields.rs`:
  - Author (RFC 9057): `manage/author.rs` parses it and tells mail a list seems to have sent on (`sent_by_its_list`). Only shown, beside From, which every check stays with; `SenderChecks::author_clear` decides whether a row may use its name; `sync/smtp/sender_fields.rs` writes it on mail to a known list (`Backend::writes_to_list`).
  - SIO-Label (RFC 7444): `manage/security_label.rs` (marking, colors, classification, history), `sync/mime/parameters.rs` (RFC 2231 parameters read and written), `display/composer/security_label.rs` (the choice, from `Policy::security_labels`), `manage/decrypted_rows.rs` (labels hidden by encryption, and answers' labels).
  - Message-Context (RFC 3458): `manage/message_context.rs`; `has:voice-message` and the like are in `manage/search.rs`.
  - `manage/store_sender_fields.rs` reads all three once from mail downloaded before they were kept.
- multipart/multilingual (RFC 8255): `sync/mime/multilingual.rs` finds the part, ranks its languages against `i18n::reading_languages` (`order`) and reads the chosen one (`read_language`), whose files get numbers past the message's leaves (`mime::nested_part`, found again by `mime::with_part`/`part_bytes`); `Mail::languages` lists the versions.
  `manage/multilingual.rs` keeps a message's chosen language (`Backend::chosen_language`, chosen from `display/reading_choices.rs`) and reads kept mail again when the person's languages change (`follow_reading_languages`); read-ahead paths send it to a whole download (`Leaf::multilingual`, `sync/jmap/multilingual.rs`, Gmail's `full_parts`, `text_only_row`).
- Archived-At (RFC 5064): `list_headers::archived_at` reads it (and X-Archived-At) in `sync/mime.rs`; `Mail::archived_at` keeps it, and the reader's mailing-list row (`display/reader.rs`, `mailing_list_row`) shows **View in archive**.
- Reactions (RFC 9078, and Gmail's `text/vnd.google.email-reaction+json`): `sync/mime/reaction.rs` reads them from a source into `Mail::reaction`, `manage/store_reactions.rs` finds a message's by its Message-ID (index `reactions`), `manage/reactions.rs` checks emoji (UTS #51), Gmail's limits and sends one (`Draft::reaction`, built by `sync/smtp/reaction.rs`);
  `display/reactions.rs` draws them under the message and the emoji row.
- Problem details (RFC 9457): `sync/problem.rs` reads a refusal's JSON or XML problem for `sync/jmap.rs` and `sync/rest.rs`.
- [RFC 9979's keywords and mailbox attributes (flag colors, muted and followed conversations, memos)](architecture/rfc9979-keywords.md): `manage/keywords.rs`, `manage/thread_marks.rs`, `display/keyword_marks.rs`
- [Inbox control (VIPs, the Screener, notification policy and quiet hours)](architecture/inbox-control.md): `manage/inbox_control.rs`, `display/inbox_control.rs`, `manage/delivery.rs`
- [Widgets](architecture/widgets.md): `manage/widgets.rs`, `widget-snapshot.json`, `customize.json`
- [macOS's extensions](architecture/macos-extensions.md): `packaging/macos/project.yml`, `scripts/bundle.sh`, `manage/group_container.rs`
- [Workspaces (sets of accounts, calendars and address books shown together)](architecture/workspaces.md): `manage/workspaces.rs`, `display/tray.rs`, `shell.rs`
- [Attachments across mail and the reader's contact panel](architecture/attachments.md): `manage/attachments.rs`, `manage/detach.rs`, `manage/detach_copy.rs`, `manage/removal.rs`, `manage/saving.rs`, `sync/mime/removal.rs`, `sync/mime/strip.rs`
- [Files packed inside a part (winmail.dat, uuencode)](architecture/packed-files.md): `sync/mime/inside.rs`, `sync/mime/tnef.rs`, `sync/mime/uuencode.rs`, `sync/msg.rs`
- [Companies and Keep in Touch (Contacts' tabs)](architecture/relationships.md): `manage/relationships.rs`, `relationships_tests.rs`, `display/relationships.rs`
- [Settings → Storage](architecture/storage-report.md): `manage/storage.rs`, `store_storage.rs`, `local_folders.rs`
- [Attachments' text for the full-text index](architecture/attachment-text.md): `manage/attachment_text.rs`, `attachment_text/`, `rtf.rs`
- [Local Folders (mail apart from any account)](architecture/local-folders.md): `manage/local_folders.rs`, `local_folders_tests.rs`, `manage/store_local.rs`
- Export and import of mail as mbox/`.eml`: `manage/archive.rs`, offered in each mailbox's menu (`MailApp::mailbox_entries`).
  Imports go through `Backend::import_stream` (each protocol's own way of adding a message);
  `archive::read_mail_path` reads mbox files, `.eml`/`.msg`/`.emlx` messages and folders, the last two through `manage/mail_files.rs` (Maildir folders with their flags, Apple Mail's `.emlx`).
- [The command line](architecture/cli.md): `display/cli.rs`, `main.rs`, `manage/automation/`
- [The MCP server](architecture/mcp.md): `manage/mcp/`, `jsonrpc_tests.rs`, `tools_tests.rs`
- Profiles: `manage/profiles.rs` (`Registry`, `profiles.json` in the settings folder;
  new profiles' folders in `paths::profiles_dir`, which share the default profile's models through `paths::models_dir_for`).
  `main.rs` resolves `--profile`/`PICACHO_PROFILE`, or runs the Profile Manager (`display/profiles.rs`, `display::run_profile_manager`, a window before any store opens, as the recovery window is) for `--profile-manager`, `-P` or **Ask at startup**;
  it then starts the profile as `main` does (`instance::claim`, then the store, or the recovery window).
  Settings opens another profile as a process of its own (`resident::open_profile`);
  `instance::running` says whether one runs.
- [Backup & migration (Settings → Backup & Sync)](architecture/backup-and-migration.md): `display/migration.rs`, `manage/backup.rs`, `manage/importers/`
- [Moving mail between accounts, Settings → Backup & Sync → Move Mail](architecture/mail-move.md): `manage/mail_move.rs`, `mail_move_tests.rs`, `jmap_tests.rs`
- Notes on messages: `manage/message_notes.rs`, a `shared::ListKind` (`MESSAGE_NOTES_LIST`) kept in `store_notes.rs`'s tables, every provider but POP3;
  on IMAP servers with ANNOTATE the note is the message's `/comment` annotation instead (`message_note`, `set_message_note`), the list holding one written offline until it's written there.
  The reader (`display/server_extras.rs`) shows what's kept here at once, then the server's;
  rows mark messages with notes (`has_message_note`, the keys read once per account until notes change).
  The Notes view (`display/notes.rs`) shares them now and then (`share_notes`, in the window's tick;
  the background's `remind_follow_ups` too).
- [Team inboxes](architecture/team-inboxes.md): `manage/team.rs`, `team_tests.rs`, `display/team.rs`
- [Notes view](architecture/notes-view.md): `manage/journal.rs`, `manage/journal_pinal.rs`, `manage/proton_pim.rs`
- [Proton Mail's own features](architecture/proton-mail-extras.md): `sync/proton/mail_extras.rs`, `mail_extras_tests.rs`, `manage/proton_extras.rs`
- [Proton's transport, security and other apps](architecture/proton-transport.md): `sync/proton/routing.rs`, `sync/proton/kt.rs`, `kt_data.json`
- [A Proton account's tasks and notes](architecture/proton-tasks-and-notes.md): `manage/proton_pim.rs`, `calendar.rs`, `proton_pim_tests.rs`
- [The CalDAV/CardDAV server for apps on this device (Settings → Connected Apps, off by default)](architecture/dav-server.md): `sync/dav_server/`, `props.rs`, `moves.rs`
- [The phone's own apps (Android; Settings → Connected Apps → This Phone's Apps, off by default)](architecture/android-apps.md): `manage/android_bridge.rs`, `android_bridge_tests.rs`, `manage/android_rows.rs`
- [The iPhone's own apps (iOS; Settings → Connected Apps → This iPhone's Apps, off by default, the page's only group there)](architecture/ios-apps.md): `manage/ios_bridge.rs`, `ios_bridge_tests.rs`, `packaging/ios/ContactProvider/`
- [Settings sync](architecture/settings-sync.md): `manage/settings_sync.rs`, `settings_sync_seal.rs`, `settings_sync_learning.rs`
- [Maildir storage](architecture/maildir.md): `manage/maildir.rs`, `manage/store_maildir.rs`
- [The attachment preview](architecture/attachment-preview.md): `manage/preview.rs`, `preview/text.rs`, `preview/code.rs`
- Parsed HTML: `manage/html_tree.rs` is html5ever's tree for Picacho's own walks (printing, translation, summaries, `untrusted_body`, the formatted composer's import): nodes in one arena (`Dom`, read through `NodeRef`, changed through `Dom::node_mut`/`create`), so no reference cycles or recursive drops.
  `Dom::parse` feeds the source in `CHUNK`s and stops at `MAX_NODES`, then lifts anything deeper than `MAX_DEPTH` to follow its ancestor at that depth in document order;
  template contents stay apart and aren't written back (`Dom::to_html`).
- [Printing](architecture/printing.md): `manage/printing.rs`, `manage/html_tree.rs`, `display/html/print.rs`
- [Mail in the system's search](architecture/system-search.md): `manage/system_search/`, `ios.rs`, `android.rs`
- [Instant notifications on Linux and the BSDs (`docs/PUSH.md`)](architecture/unified-push.md): `manage/unified_push.rs`, `watch.rs`, `display/push_activation.rs`
- [The search field's language](architecture/search-language.md): `manage/search.rs`, `display/organize.rs`, `display/later.rs`
- [Favorites and virtual folders](architecture/favorites-and-virtual-folders.md): `manage/organize.rs`, `display/virtual_folders.rs`, `virtual_folders_tests.rs`
- [Accessibility](architecture/accessibility.md): `display/rich_editor/a11y.rs`
- HTML renderer: `display/html/` is a reusable component with no mailbox, database, or MailApp dependencies.
  `document.rs` owns Blitz layout and vector painting, `fonts.rs` the fonts (a default family that would blank digits, as an emoji font set first does, goes after the first that writes text), `view.rs` adapts GPUI input and visible-tile painting, and `resources.rs` is the only resource-loading boundary.
  The reader supplies HTML and a per-email remote-content policy. Reading defaults live in `manage/reading.rs`;
  both defaults and overrides use Store preferences. See [Picacho-Patches](https://github.com/pinaltech/Picacho-Patches/tree/HEAD/stylo_derive) for the scoped upstream compatibility patch.
- [Translating mail](architecture/translation.md): `system.rs`, `remote.rs`, `keys.rs`
- [Copied secrets (Local AI's sign-in codes, `MailApp::copy_code`)](architecture/secret-clipboard.md): `display/secret_clipboard.rs`, `secret_clipboard_tests.rs`, `secret_clipboard_ios.rs`
- [Summarizing mail](architecture/summarize.md): `system.rs`, `scripts/bundle.sh`, `system_tests.rs`
- [Writing help in the composer](architecture/writing-help.md): `compose_assist_tests.rs`, `prompt_tests.rs`, `output_tests.rs`
- [Ask Your Inbox](architecture/ask.md): `ask_tests.rs`, `retrieve_tests.rs`, `prompt_tests.rs`
- [Search Everything](architecture/search-everything.md): `manage/everywhere.rs`, `everywhere_tests.rs`, `display/everywhere.rs`
- [Notes' Markdown and links (backlinks)](architecture/note-links.md): `manage/note_links.rs`, `note_links_tests.rs`, `display/notes.rs`
- [Searching by meaning (hybrid search)](architecture/semantic-search.md): `semantic_tests.rs`, `period_tests.rs`, `net.rs`
- [Extracting action items](architecture/action-items.md): `manage/action_items.rs`, `action_items_tests.rs`, `action_items_model.rs`
- [Trips](architecture/trips.md): `manage/trips/`, `tests.rs`, `markup.rs`
- [The Summary's overview](architecture/summary-overview.md): `display/overview.rs`, `summary_tests.rs`
- [Read Aloud](architecture/read-aloud.md): `manage/speech/`, `script.rs`, `player.rs`
- [Reading (the newsletter stream)](architecture/newsletters.md): `display/newsletters.rs`, `newsletters_tests.rs`
- [Dictation](architecture/dictation.md): `manage/speech/dictation/`, `apple.rs`, `windows.rs`
- [Voice notes](architecture/voice-notes.md): `manage/voice_note.rs`, `display/composer/voice.rs`, `display/voice_notes.rs`
- [Picture mark-up and metadata](architecture/image-edit.md): `manage/image_edit.rs`, `image_edit_tests.rs`, `display/composer/markup.rs`
- [The daily digest](architecture/daily-digest.md): `manage/summarize/digest.rs`, `digest_tests.rs`, `store_digests.rs`
- [Interface text](architecture/interface-text.md): `scripts/l10n/weblate.py`, `locales/`, `i18n/catalog.rs`
- [Sync Diagnostics (Settings → Developer, `DevTab::Sync`)](architecture/sync-diagnostics.md): `sync/health.rs`, `trust/http.rs`, `sync/dane.rs`
- Settings or reader layout: use `display/settings.rs` or `display/reader.rs`. Shared view state lives in `display/ui/state.rs`, `MailApp`'s methods in `display/ui/<area>.rs` (map in `src/display/AGENTS.md`), event handling in `ui/dispatch.rs`.
- Boxes that scroll inside a scrolling page (the Developer logs, migration's mailbox list, writing help's text): `display/scroll_box.rs`.
  GPUI hands a wheel gesture to every scroller under the pointer, so `ScrollBoxes::column(id)` keeps a `ScrollHandle` per id and stops the gesture at the box while its content overflows;
  a box whose content fits lets the page scroll. `MailApp::scroll_boxes` and `Assist::scroll_boxes` hold them.
- [Settings' search](architecture/settings-search.md): `display/settings_search.rs`, `settings_search_tests.rs`
- Toolbar layouts: `manage/toolbar.rs` (the `toolbar-layouts` preference: a `Tool` list per `Bar`, `None` following the default, and `Labels`);
  `display/toolbar.rs` draws the desktop reader's buttons from it (`reader_tools`, each tool only where it applies to the message) and Settings → Appearance → Toolbars (`toolbar_rows`);
  the phone's bar is drawn in `display-mobile/reader.rs` from `Bar::MobileReader`.
  A new reader action that belongs on a toolbar becomes a `Tool`, offered by `Bar::offered`, with a label in `locales/en/toolbar.ftl` and an arm in both drawings.
- [Desktop notifications](architecture/desktop-notifications.md): `display/notify.rs`, `notify/xdg.rs`, `notify/toast.rs`
- Notification sounds: `manage/sounds.rs` (`SoundSettings`, kept in `inbox_control::Notifications::sounds`;
  each process's copy is loaded with the store and before each background check, and set again when Inbox Control is saved).
  `notify::show_with` picks the sound by the target's account: the system's own is asked of the notification (a sound name or `suppress-sound` hint on Linux, the toast's or UNNotificationSound's default), Picacho's built-in tones (synthesized in `sounds::samples`) and chosen files (copied by `sounds::adopt`) are played with rodio on a thread of their own, the notification shown silently.
  Phones leave sounds to the system.
- [Saving files](architecture/saving-files.md): `display/save_to.rs`
- [Phones and tablets](architecture/mobile.md): `src/display-mobile/`, `display/hardware_keyboard.rs`, `display/shortcut_presets.rs`
- [iOS's system side](architecture/ios.md): `src/ios.rs`, `ios/push.rs`, `manage/apns_push.rs`
- [iPad windows (multitasking, Stage Manager)](architecture/ipad-windows.md): `project.yml`
- [Linux packages](architecture/linux-packages.md): `scripts/package-linux.sh`, `scripts/release/l10n.py`, `scripts/release/appdir.py`
- [The `picacho` command on each system](architecture/picacho-command.md): `src/main.rs`, `src/shim/main.rs`, `main_tests.rs`
- Files, threads, the clock and the temporary folder go through `src/sys.rs` (`crate::sys::fs`, `crate::sys::thread`, `crate::sys::temp_dir`, `web_time`), which the browser build replaces: `src/web/`, `web/README.md`
