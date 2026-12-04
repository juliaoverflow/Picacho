# Translating Picacho

Picacho's interface is written in English and translated with
[Fluent](https://projectfluent.org). Every sentence it shows is a message in
`locales/<language>/*.ftl`; `locales/en` is the source, and a message a
translation lacks shows in English, never as its id.

## Languages

| Language | Code | Tier |
|---|---|---|
| English | `en` | source |
| Spanish | `es` | complete |
| French | `fr` | complete |
| German | `de` | complete |
| Portuguese (Brazil) | `pt-BR` | complete |
| Japanese | `ja` | complete |
| Chinese (Simplified) | `zh-Hans` | complete |
| Chinese (Traditional) | `zh-Hant` | complete |
| Arabic | `ar` | complete, right to left |
| Hebrew | `he` | complete, right to left |
| Russian | `ru` | complete |

`python3 scripts/l10n/coverage.py` shows how far each one has come, and
every CI run puts the same table in its summary.

- **Complete** languages (`COMPLETE` in `src/i18n/catalog.rs`) have every
  message and the platforms' own words (Android, Apple, Windows, the app
  stores). Picacho picks one of these by itself when it's the system's
  language.
- **Community** translations are still being written. Settings → General →
  Language lists them with how much is translated ("简体中文 (42%)"), and
  they show only when chosen there, or in Android's or iOS's per-app
  language setting. English fills in whatever isn't translated yet.

Arabic and Hebrew lay the whole interface out mirrored, right to left
(`src/i18n`, "Right-to-left languages"). Word selection and line breaking
for Chinese and Japanese text come from ICU4X's dictionaries, so neither
needs anything from the translation.

## Translating on Weblate

Translations are written on [Hosted Weblate](https://hosted.weblate.org),
in the **Picacho** project (`scripts/l10n/weblate.py` sets it up). Each
file in `locales/en` is a component there (*App*, *Settings*, *Composer*,
…), plus *Store: Listing* for the app stores' text. Weblate commits to its
own fork and opens a pull request into `dev`, and CI checks it like any
other pull request. Weblate never pushes to `dev` itself.

When English changes, Weblate picks it up from `dev`: new messages wait
to be translated, and its cleanup add-on removes the ones English dropped.
If an English message's meaning changes, its id changes too, so its old
translations go away rather than say the wrong thing.

Some files matter more than others, so start with these: `app.ftl`,
`ui.ftl` (the main window), `settings.ftl`, `composer.ftl`, `reader.ftl`,
`mobile.ftl` (phones), `outgoing.ftl` (text that goes into mail other
people receive) and `dates.ftl` (date patterns).

### Writing messages

The comments in each English file explain where a message shows. Weblate
shows them beside the message. Things to keep:

- **Variables** stay as they are: `{ $name }`, `{ $count }`. Move them
  wherever your language needs them. Don't add a variable the English
  message doesn't have, because CI refuses it.
- **Plurals** use your language's own forms (CLDR's: `zero`, `one`,
  `two`, `few`, `many`, `other`), with `*[other]` as the default:

  ```ftl
  tray-unread =
      { $count ->
          [one] { $count } message non lu
         *[other] { $count } messages non lus
      }
  ```

  A language without plural forms (Japanese, Chinese) can write the
  sentence once: `tray-unread = 未読メッセージ { $count } 件`.
- **Other variants** that aren't plural forms (`[accepted]`, `[week]`)
  are values Picacho passes in. Keep each of them, and translate only
  the text after the key.
- **A leading `@`** in tooltip text marks where Picacho puts the
  keyboard shortcut. Keep it.
- **`dates-…` messages** are chrono patterns (`%-d %b`), not text. Put
  the fields in your language's order. CI checks that chrono can
  write each one.
- **`app-sentences`** joins two sentences. Leave out the space if your
  language uses none (Chinese, Japanese).
- **`desktop.ftl`** and **`store/listing.ftl`** are plain text, with no
  `{ }`.

## Checks

CI runs two checks on every pull request:

- `scripts/l10n/coverage.py --check` (the *Translations* job) checks that
  every language has exactly English's files, no message is defined twice
  or missing from English (or sits in a different file than English's),
  and the complete languages have every message. The job summary shows
  the coverage table.
- `cargo test i18n::` (the *Test* job) checks that the files parse, each
  message uses only English's variables, variant keys are kept, every
  message formats without errors in every language, and dates are
  patterns chrono can write.

Locally:

```sh
python3 scripts/l10n/coverage.py              # the table
python3 scripts/l10n/coverage.py --missing fr # French's untranslated messages, by file
cargo test i18n::
```

## Moving a language to complete

Once a community translation has every message (`coverage.py` shows 100):

1. Add its code to `COMPLETE` in `src/i18n/catalog.rs`.
2. Translate the platforms' own words, which
   `every_complete_language_has_the_platforms_own_words` lists:
   Android's `values-<qualifier>/strings.xml` (`values-fr`,
   `values-pt-rBR`, `values-b+zh+Hans`), macOS's
   `packaging/macos/<code>.lproj/InfoPlist.strings`, the iOS
   `.xcstrings` catalogs, the Windows installer's
   `packaging/windows/picacho.<culture>.wxl`, and the widgets'
   `Strings.<code>.resx` and `Strings/<culture>/Resources.resw` with the
   culture in `AppxManifest.xml`.
3. Run `cargo test i18n::`.

## Adding a language

New languages are added in the repository, not on Weblate, because the app
builds each language in:

1. `locales/<code>/`: every file `locales/en` has, each starting with only
   a header comment (see `locales/fr` for one).
2. In `src/i18n/catalog.rs`: a `files!("<code>")` constant, the language in
   `LANGUAGES`, and its own name in `NAMES`.
3. Add the code to Android's `res/xml/locales_config.xml`,
   `packaging/Info.plist` and `packaging/ios/project.yml`
   (`the_platforms_list_the_languages_picacho_has`), and give it a Windows
   culture in `windows_culture` (`src/i18n/tests.rs`).
4. Once it's merged, Weblate's discovery add-on finds the new files, and
   the language opens for translation.
