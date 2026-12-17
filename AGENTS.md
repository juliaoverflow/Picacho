# AGENTS.md

Picacho: native email/PIM client in Rust on GPUI (HTML mail rendered by Blitz). Desktop, Android, iOS.

- Code map: `docs/ARCHITECTURE.md` (one paragraph per subsystem; grep it for the feature name, don't read it whole).
- Build, toolchain, packaging, debugging, releases: `docs/DEVELOPING.md`.
- User-facing behaviour of a feature: `docs/USAGE.md` indexes one page per area in `docs/usage/`; read only the page you need.
- Directory rules: `src/sync/`, `src/manage/`, `src/display/`, `locales/` each have an `AGENTS.md`.
- Looking at the UI (Linux): never screenshot the real desktop. Run Picacho on a virtual one with `scripts/dev-desktop.sh` (`start --sample`, `do '<devdriver command>'`, `snap <name>`, `stop`; see `docs/DEVELOPING.md` → Debugging), and check light and dark.

## Layout

`src/sync` (protocols, no DB/UI) ← `src/manage` (`Backend`, `Store`, domain types) ← `src/display` + `src/display-mobile` (GPUI views). Platform glue: `android/`, `packaging/`. `relay/` and `models/translation/tool` are separate crates. `spikes/` isn't built.

Large files (`display/ui.rs`, `manage/store.rs`, `manage/backend.rs`): use `rg`, read around the symbol.

## Before finishing

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked          # slow: run a subset first, e.g. `cargo test --locked i18n::`
```

## Our own libraries

`safe_email_bridge` and `protected_email_bridge` (Tuta and Proton) are ours, in `../ProtectedEmailBridge` (`pinaltech/Protected-Email-Bridge`). Change them there, never by patching: commit and push the library, then point both `rev`s in `Cargo.toml` at the new commit. No `[patch]`, path override or vendored copy in Picacho-Patches for them. Picacho-Patches is for third-party crates only.

## Don't

- Edit `[patch]` or switch path/git deps in `Cargo.toml` unless asked
- Raise `rust-version` (1.98), or bump `libc`/`command-fds` in `Cargo.lock`.
- Read, print or commit `.env` (real secrets). Document keys in `.env.example`.
- Touch `target` (a symlink to a shared cache).
- Push, open PRs, or run `scripts/release/*` unless asked.
- Implement or propose RSS/Atom feeds, NNTP/Usenet, or public-inbox (public-mailbox) support unless explicitly asked.

## Code Comments, Fluent (.ftl) Copy & Writing Style
### Code Comments
- **Explain *why*, never *what*.** Do not narrate code (`// increment counter`, `// fetch user`, `// return early`). Only comment non-obvious workarounds, edge cases, constraints, or business rules.
- **Keep comments sparse.** No section banners (`// === Helpers ===`), no inline change narration (`// added null check`), and no repeating what the function or variable name already says.
- **No docstrings on internal helpers.** Skip JSDoc/docstrings/type-narration on private functions, small utilities, or self-explanatory methods.

### Fluent (`.ftl`) Copy
- **Short, plain, and human.** Write everyday copy without corporate fluff, fake apologies, or filler (use `"Save failed. Try again."` instead of `"We're sorry, an unexpected error occurred while attempting to save your changes."`).
- **One idea per string.** Avoid multi-sentence explanations in UI labels, tooltips, or error messages unless explicitly asked.
- **Minimal `.ftl` comments.** Only use `#` comments when translators need context (variable types, UI placement, or ambiguity). Never explain obvious strings.

### No AI-Speak (UI Copy, Docs, Commits & Replies)
- **Ban AI buzzwords.** Avoid words like *delve, seamless, effortlessly, streamline, elevate, empower, unlock, robust, leverage, comprehensive,* and *crucial*.
- **Avoid robotic phrasing.** Skip "Not just X — it's Y" constructions, excessive em-dashes, filler adverbs (*simply, easily, seamlessly*), and sycophantic or overly polite openers (*"Great!", "Feel free to..."*).
- **Default to brevity.** Cut throat-clearing, hedging, and redundant adjectives. Say it in 5 words instead of 15; if a word adds no information, delete it.

## Commits and changelog

Conventional Commits in plain voice: `fix(applock): no notification buttons act on mail while the lock is on`. User-facing changes go under `## [Unreleased]` in `CHANGELOG.md`: **bold one-line summary**, then what the user sees.
