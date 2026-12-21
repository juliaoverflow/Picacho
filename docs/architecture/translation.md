# Translating mail

Translating mail: `manage/translate` decides who translates (`services`, `plan`: the system's in `system.rs`, Apple through `packaging/apple/translation.swift` and Android through `Translation.java`'s `play` and `fdroid` builds;
DeepL and LibreTranslate in `remote.rs`, gated by `keys.rs`'s environment variables (LibreTranslate by its key or a server named alone, self-hosted without keys) and the consent preference (LibreTranslate's bound to the server, `libretranslate@host`);
Envoy Translate, Picacho's own models, in `manage/local_ai/marian`, Marian networks with q8_0 weights run with candle, packed and listed by `models/translation/tool`;
a model's file is read in place (`Package::open`; `Package::load_mapped` maps the GGUF part, `local_ai::mapped`), at most two are kept loaded, let go after two minutes unused (`watch`) and by `unload_all` when the app lock locks or a phone leaves the front), tells a message's language (`detect.rs`) and translates its text in place (`text.rs`).
`display/translate.rs` holds each message's `Translation`, the reader's banner and Settings → Translation;
the reader shows `translated_subject`/`translated_html`/`translated_body` while a translation is shown.
