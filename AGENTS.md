# AGENTS.md

Picacho: native email/PIM client in Rust on GPUI (HTML mail rendered by Blitz). Desktop, Android, iOS.

- Code map: `docs/ARCHITECTURE.md`, one line per subsystem linking to `docs/architecture/<topic>.md`. `rg -n '<feature>' docs/ARCHITECTURE.md`, then read only that page.
- Build, toolchain, packaging, debugging, releases: `docs/DEVELOPING.md`.
- User-facing behaviour of a feature: `docs/USAGE.md` indexes one page per area in `docs/usage/`; read only the page you need.
- Directory rules: `src/sync/`, `src/manage/`, `src/display/`, `locales/` each have an `AGENTS.md`.
- Looking at the UI (Linux): never screenshot the real desktop. Run Picacho on a virtual one with `scripts/dev-desktop.sh` (`start --sample`, `do '<devdriver command>'`, `snap <name>`, `stop`; see `docs/DEVELOPING.md` → Debugging), and check light and dark.

## Layout

`src/sync` (protocols, no DB/UI) ← `src/manage` (`Backend`, `Store`, domain types) ← `src/display` + `src/display-mobile` (GPUI views). Platform glue: `android/`, `packaging/`. `relay/` and `models/translation/tool` are separate crates. `spikes/` isn't built.

Large files (`manage/store.rs`, `manage/backend.rs`, the rest of `scripts/size-limits.txt`): use `rg`, read around the symbol. They may not grow: put new code in a sibling module. `MailApp`, `Action` and their methods are split by area under `display/ui/` (map in `src/display/AGENTS.md`).

`.ignore` keeps translations other than English, `CHANGELOG.md` and big data files out of a bare `rg`; name the path to search them (`rg <id> locales/de`).

## Reading big docs

Never read these whole. `rg -n` for the term, then read ~30 lines around the hit.

- `docs/SYNCHRONIZATION.md` (~260 KB, protocol contracts): `rg -n '^## ' docs/SYNCHRONIZATION.md` lists its sections.
- `CHANGELOG.md` (~300 KB): `rg -n '^##' CHANGELOG.md | head` finds `## [Unreleased]` and its `### Added/Changed/Fixed`; add the entry at the top of the right one.
- `docs/VERIFICATION.md`: append; read only its last entry for the format.
- `docs/usage/*.md`: one page per area, listed in `docs/USAGE.md`.

When you write docs, keep one sentence (or clause) per line so a hit is one readable line: `scripts/docs/reflow.py <file>` does it without changing the rendered page. A new subsystem gets a line in `docs/ARCHITECTURE.md`, plus a page in `docs/architecture/` if it takes more than a few sentences.

## Before finishing

```sh
sh scripts/check-quick.sh    # seconds: Cargo sources, English copy, file sizes, doc line lengths
cargo fmt --check
cargo clippy -q --all-targets --locked --message-format short -- -D warnings   # drop --message-format short for fix hints
cargo test -q --locked       # slow: run a subset first, e.g. `cargo test -q --locked i18n::`
```

## Our own libraries

`safe_email_bridge` and `protected_email_bridge` (Tuta and Proton) are ours, in `../ProtectedEmailBridge` (`pinaltech/Protected-Email-Bridge`). Change them there, never by patching: commit and push the library, then point both `rev`s in `Cargo.toml` at the new commit. No `[patch]`, path override or vendored copy in Picacho-Patches for them. Picacho-Patches is for third-party crates only.

## Don't

In pi, `.pi/extensions/picacho-rules.ts` enforces most of these (`docs/DEVELOPING.md` → Checks and hooks).

- Edit `[patch]` or switch path/git deps in `Cargo.toml` unless asked
- Raise `rust-version` (1.100.1), or edit `Cargo.lock` by hand.
- Read, print or commit `.env` (real secrets). Document keys in `.env.example`.
- Touch `target` (a symlink to a shared cache).
- Push, open PRs, or run `scripts/release/*` unless asked.
- Implement or propose RSS/Atom feeds, NNTP/Usenet, public-inbox (public-mailbox), AMP for Email, Matrix/XMPP/IRC/MLS support unless explicitly asked.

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
