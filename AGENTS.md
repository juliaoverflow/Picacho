# AGENTS.md

Picacho: native email/PIM client in Rust on GPUI (HTML mail rendered by Blitz). Desktop, Android, iOS.

- Code map: `docs/ARCHITECTURE.md` (one paragraph per subsystem; grep it for the feature name, don't read it whole).
- Build, toolchain, packaging, debugging, releases: `docs/DEVELOPING.md`.
- User-facing behaviour of a feature: `docs/USAGE.md` indexes one page per area in `docs/usage/`; read only the page you need.
- Directory rules: `src/sync/`, `src/manage/`, `src/display/`, `locales/` each have an `AGENTS.md`.

## Layout

`src/sync` (protocols, no DB/UI) ← `src/manage` (`Backend`, `Store`, domain types) ← `src/display` + `src/display-mobile` (GPUI views). Platform glue: `android/`, `packaging/`. `relay/` and `models/translation/tool` are separate crates. `spikes/` isn't built.

Large files (`display/ui.rs`, `manage/store.rs`, `manage/backend.rs`): use `rg`, read around the symbol.

## Before finishing

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked          # slow: run a subset first, e.g. `cargo test --locked i18n::`
```

## Don't

- Edit `[patch]` or switch path/git deps in `Cargo.toml` unless asked
- Raise `rust-version` (1.98), or bump `libc`/`command-fds` in `Cargo.lock`.
- Read, print or commit `.env` (real secrets). Document keys in `.env.example`.
- Touch `target` (a symlink to a shared cache).
- Push, open PRs, or run `scripts/release/*` unless asked.

## Commits and changelog

Conventional Commits in plain voice: `fix(applock): no notification buttons act on mail while the lock is on`. User-facing changes go under `## [Unreleased]` in `CHANGELOG.md`: **bold one-line summary**, then what the user sees.
