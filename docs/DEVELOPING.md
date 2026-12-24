# Developing Picacho

Reference for building, checking and releasing. For the code map, see `ARCHITECTURE.md`. For per-platform user build steps, see `README.md`.

## Toolchain

- Rust 1.100.1+ (edition 2024). Don't raise it: the Flatpak builds with the GNOME SDK's Rust.
- Linux: dev libraries for ALSA, X11/XCB, XKB, Wayland, fontconfig, FreeType, Vulkan, EGL, OpenSSL, D-Bus, Secret Service, and WebKitGTK 4.1 + GTK 3 (Proton's verification window, `--proton-verify`).
- AWS-LC (rustls' crypto) always builds from source: `.cargo/config.toml` sets `AWS_LC_SYS_USE_SYSTEM=0`. Without it, `aws-lc-sys` adopts a system AWS-LC (Arch's `libcrypto-awslc`), links `-lcrypto`, gets OpenSSL's, and fails with undefined `EVP_aead_*`/`CBS_*` symbols.
- macOS: Xcode (`xcodebuild -downloadComponent MetalToolchain` if Metal is missing), XcodeGen.
- Windows: MSVC, Windows SDK, Perl, .NET 8+ (WiX from `.config/dotnet-tools.json`).
- Android: SDK/NDK, JDK 17+, `cargo-ndk`, `aarch64-linux-android` and `x86_64-linux-android` targets.
- iOS: Xcode signed in, XcodeGen, the `aarch64-apple-ios` target.

## Patched crates

`[patch]` in `Cargo.toml` takes each patched crate (and `gpui-mobile`) from [pinaltech/Picacho-Patches](https://github.com/pinaltech/Picacho-Patches) at one pinned commit of its `vendor-split-dev` branch.
Each entry's comment says why it is patched. `scripts/check-patches.sh` (CI and release) refuses `path = "../…"` and git dependencies without a 40-hex `rev`.
To change a patch: get it merged into Picacho-Patches' `vendor-split-dev` (with a merge commit, so the commit pinned stays on the branch), set every `rev` to it, then run `cargo update -p <crate>`.
To try a patch before then, point a `[patch]` entry at a local checkout for the build only;
`check-patches.sh` refuses it.
It also holds `rust-version` at 1.100.1 and refuses a `[patch]` for `safe_email_bridge`/`protected_email_bridge`, whose two `rev`s must match.

## Features

Default: `pinal` (Pinal Mail in Add Account), `envoy` (on-device translation), `qwen3` (on-device summaries). Optional: `sample-data` (fictional inbox for UI work), `stalls` (Linux stall watchdog, never in releases).

## Running

```sh
cargo run --release --locked
cargo run --features sample-data
PICACHO_MOBILE=1 cargo run               # phone UI in a window
PICACHO_HOME=/tmp/picacho-dev cargo run  # isolated profile
```

## Tests

- Protocol tests run production code over loopback TLS with test-only trust roots: they need OpenSSL and local sockets, no real accounts. Headless view tests use GPUI's test platform.
- About 2,600 tests. CI runs `cargo test --locked` on macOS, `scripts/l10n/coverage.py --check` on Ubuntu, and Windows MSI builds with widget tests.
- Local-AI tests download models once into `target/test-models` (pinned in `src/manage/local_ai/mod.rs`), so the first run needs network access.
- Tests make their files under `crate::sys::temp_dir()`, never `std::env::temp_dir()`: in tests it's one folder for the run (`/tmp/pt-<pid>`), removed when the run ends, or by the next run if it was killed.
- `#[ignore]` tests are live tests. Their file headers say how to run them (for example `manage/pinal_tests.rs`). Dovecot comparisons use `scripts/local-mail-server.py` with `PICACHO_DOVECOT_PREFIX`.

## Emoji fonts

Sillymoji isn't released yet, so both fonts in `src/manage/emoji_fonts.rs` are `local: true`: Picacho reads them from `../Sillymoji/dist/fonts` (`bun run build:fonts colrv1 extended` there), or the folder `PICACHO_LOCAL_FONTS` names.
A build run where neither exists shows the system's emoji.

Before a Picacho release, once Sillymoji's `v0.1.0` is out: set each font's `sha256` and `size` to the released file's (`sha256sum`, `stat -c %s`) and `local` to `false`.
The released files are built anew, so the values there now won't match.

## Cross-target checks

- Windows from Linux: `cargo clippy --target x86_64-pc-windows-gnu`.
- Android: `cargo ndk -t arm64-v8a clippy --lib`.
- Platform slices from any OS: `scripts/check-{macos-shares,ios-paste,ios-rich-clipboard,ios-secret-clipboard,spotlight,tray}.sh`.

## Packaging

These scripts load `.env` (keys documented in `.env.example`).

| Script | Output |
| --- | --- |
| `scripts/bundle.sh` | `dist/Picacho.app` (macOS) or `dist/picacho` (Linux) |
| `scripts/package-linux.sh [deb\|rpm\|appimage]` | `dist/linux/` |
| `scripts/flatpak-local.sh` | Local Flatpak |
| `scripts/bundle-windows.ps1` | `dist\Picacho-<ver>-<arch>.msi` (with `picacho-cli.exe`, the console shim, as `bin\picacho.exe`) |
| `scripts/bundle-windows.sh` | Debug exe cross-built from Linux |
| `scripts/build-android.sh` | APKs (`fdroid`, `play` flavours) |
| `scripts/bundle-ios.sh` | iOS app installed on a device |

## Debugging

- `PICACHO_DEV_DIR=<dir>` (debug builds, macOS and Linux): drive the window from `<dir>/cmd` (see `src/display/devdriver.rs`).
- `PICACHO_HTTP1_ONLY=1`: web connections offer HTTP/1.1 alone (no `h2` in ALPN, `trust::web_alpn`), so JMAP's WebSocket opens over HTTP/1.1 too; for telling an HTTP/2 problem from another.
- Visual checks on Linux without touching your session: `scripts/dev-desktop.sh` (needs KDE's `kwin_wayland` and `spectacle`) runs a debug build on a headless KWin desktop with a fresh profile, so screenshots never catch your other windows:

  ```sh
  scripts/dev-desktop.sh start --sample          # builds with sample-data; --mobile for the phone UI, --no-build to skip
  scripts/dev-desktop.sh do 'size 1400 900' 'action alltab' 'select 0'
  scripts/dev-desktop.sh snap inbox              # prints the PNG's path
  scripts/dev-desktop.sh do 'action light'       # also: dark, summary, calendar-view, tasks, notes, settings, theme-editor…
  scripts/dev-desktop.sh stop
  ```
- Stalls: build with `--features stalls` and `CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`, run with `PICACHO_STALLS=1`, and read `stalls.txt` in the logs folder (or `PICACHO_STALLS_FILE`): each stall of the window's thread over 250 ms, with its stack (`display/stalls.rs`, needs elfutils' `eu-stack`).
- Logs: `~/.local/state/picacho` on Linux.
- CLI: `picacho unread|search|sync|lock|compose|capabilities|schema|help` (`docs/usage/cli-mcp.md`).
  On Windows, try release-mode behaviour through the console shim: `cargo build --release` then `target\release\picacho-cli.exe unread` (it starts the `picacho.exe` beside it and waits).
  A new command or request option goes in the registry (`manage/automation/operations.rs`, schema in `schema.rs`) and, when the socket answers it, in `CAPABILITIES` (never in `BASELINE`);
  `PROTOCOL` changes only for what an older peer would misread. `scripts/check-json-schemas.py` checks every schema with Python's `jsonschema` (in a virtual environment: `pip install jsonschema`) besides the tests' own validator: that each is valid draft 2020-12 and passes or fails each value the schema tests try as they do (it runs the ignored `schemas_agree_with_another_validator`, which writes them to `PICACHO_SCHEMA_SAMPLES`).
  What programs and agents read is held to golden files (`src/manage/automation/golden/`, `src/manage/mcp/golden/`): a change to a schema, an envelope, an error code or the MCP server's tools fails `cargo test --locked conformance` until `PICACHO_UPDATE_GOLDEN=1 cargo test --locked conformance` writes them again;
  review the difference, and raise `SCHEMA_VERSION` where a field's meaning changed or one went away.
  `tests/mcp_stdio.rs` holds the built binary to the same files (`cargo test --locked --test mcp_stdio`).

## Checks and hooks

- `scripts/check-quick.sh` (seconds): `check-patches.sh`, `scripts/l10n/copy-lint.py` (AI-speak in English copy), `scripts/check-sizes.sh` and `scripts/docs/reflow.py --check` (doc lines short enough to grep).
- `scripts/check-sizes.sh` holds the biggest source files to the line limits in `scripts/size-limits.txt`, so they only shrink; `--update` lowers the limits after a file shrinks.
- `.ignore` keeps other languages' translations, `CHANGELOG.md` and large data files out of a bare `rg`. Naming a path searches it anyway; `rg -u` ignores the file.
- `clippy.toml` turns `src/sync/AGENTS.md`'s connection rule and `save_to.rs`'s rule into `disallowed-methods`.
  The modules that implement the sanctioned way allow it per function, with a `reason`; tests are exempt (`src/main.rs`).
- Git hooks: `git config core.hooksPath .githooks`.
  `pre-commit` refuses `.env` and `target/`, and runs `cargo fmt --check` and the quick checks for what's staged; `commit-msg` holds subjects to Conventional Commits.
- pi: `.pi/extensions/picacho-rules.ts` (loads once the project is trusted) blocks `.env`, writes to `target/`, `cargo clean`, hand edits to `Cargo.lock` and `--no-verify`.
  It asks before `git push`, PRs, releases, Cargo.toml source changes and raising `size-limits.txt`.
  For tokens: a read of a file over 100 KB needs `offset` and at most 1000 lines, cargo's build/check/clippy/test/doc get `-q`, and cargo's output loses passing tests and build progress.
  When a run that changed files ends, it runs the quick checks and `cargo fmt --check` and asks for clippy and tests if Rust changed since they last ran: one extra turn at most, only for failures that run caused.

## Branches and releases

- `dev` is where changes land. `beta` publishes the rolling beta on every push. `stable` takes PRs only, and merging tags `vX.Y.Z`. Work happens on `feat/*` and `fix/*` branches.
- To release: bump the version in `Cargo.toml`, rename `## [Unreleased]` to `## [X.Y.Z] - YYYY-MM-DD`, then open a PR into `stable`. Signing happens only in `release.yml`.

## Verification record

After a significant change, append to `VERIFICATION.md`:

```
## <Topic> (<Month D, YYYY>)

Verified on <OS/arch> with Rust <ver>: <commands> pass (N passed, M ignored).

Tests cover: …

Not verified here: …
```

## Docs to keep current

`ARCHITECTURE.md` and `architecture/*.md` (subsystems and entry points), `SYNCHRONIZATION.md` (protocols), `DISPLAY.md` (view behaviour), `USAGE.md` and `usage/*.md` (user-facing behaviour, one page per area), `PUSH.md`, `ZERO-ACCESS.md`, `TRANSLATING.md`, `README.md` (build steps and features).
