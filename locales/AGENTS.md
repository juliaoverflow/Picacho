# locales

English (`en/`) is the source. Rules for writing messages are in `docs/TRANSLATING.md`.

- A new English message also needs the complete languages: `es de ja zh-Hans zh-Hant ar he ru` (`catalog::COMPLETE`). Community languages (`fr`, `pt-BR`) may lag.
- `cargo test` fails on an id missing from English, and on an English message nothing uses.
- Counts use plural selectors, never `if n == 1` in code.
- Text in outgoing mail uses `i18n::in_outgoing`. Text matched again later uses `i18n::in_every_language`.
- Check with `python3 scripts/l10n/coverage.py --check` and `cargo test --locked i18n::`.
