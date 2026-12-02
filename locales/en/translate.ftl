# src/manage/translate, src/display/translate.rs: translating mail.
# { $service } is a product name (DeepL, LibreTranslate, Apple Translate,
# ML Kit, Envoy Translate); { $language } a language's name.

manage-translate-not-agreed = Picacho won’t send mail to { $service } until you allow it.

manage-translate-unavailable = Nothing on this device translates between these languages.

manage-translate-incomplete = { $service } didn’t translate the whole message.

manage-translate-couldnt-reach = Couldn’t reach { $service }.

manage-translate-key-refused = { $service } turned down its API key.

# { $variable } is the setting's name, PICACHO_LIBRETRANSLATE_API_KEY.
manage-translate-key-needed = { $service } asks for an API key: set { $variable } in Settings → Developer.

manage-translate-quota = The { $service } API key has used up its quota for now.

manage-translate-busy = { $service } is taking too many requests right now. Try again later.

manage-translate-answered = { $service } answered with error { $status }.

# { $message } is the server's own explanation, as it gave it.
manage-translate-answered-with = { $service } answered with error { $status }: { $message }

manage-translate-system-failed = { $service } couldn’t translate the message.

manage-translate-model-wont-load = The translation model { $model } won’t load. Delete it and download it again.

# The reader's banner.

translate-this-message-is-in = This message is in { $language }.

translate-translate = Translate

translate-always-translate = Always translate { $language }

translate-never-translate = Never translate { $language }

translate-translating-from = Translating from { $language }…

translate-allow = Allow { $service }

translate-download-instead = Download a model instead ({ $size })

translate-sends-to = Translating this { $language } message sends it to { $service } ({ $host }).

translate-needs-download = Translating { $language } on this device needs its Envoy Translate model ({ $size } download).

translate-download = Download

translate-downloading = Downloading the { $language } translation model… { $percent }%

translate-original-in = Showing the original, in { $language }.

translate-translated-from = Translated from { $language } by { $service }.

translate-show-translation = Show Translation

translate-show-original = Show Original

translate-couldnt = Couldn’t translate this { $language } message: { $error }

translate-try-again = Try Again

translate-nothing-translates = This message is in { $language }, which nothing on this device translates yet.

translate-nothing-translates-keys = This message is in { $language }. Picacho has no translation model for it yet, and no translation service is set up: set { $variables } in Settings → Developer (or Picacho’s environment) to use one.

# Settings → Translation.

translate-translation = Translation

translate-translate-mail = Translate mail

translate-translate-mail-caption = Offer to translate messages written in languages you don’t read. Turning this off deletes the translation models Picacho downloaded.

translate-into = Translate into

translate-into-system = Your system’s language

translate-target-system = System language ({ $language })

translate-always-title = Always translate

translate-always-caption = Messages in these languages are translated as soon as they open.

translate-never-title = Don’t offer to translate

translate-never-caption = Languages you read besides { $language }.

translate-add = Add

translate-services = Who Translates

translate-services-caption = Tried in this order: the first that knows the message’s language translates it. Encrypted mail is never sent anywhere.

translate-pill-on-device = On this device

translate-pill-sends = Sends mail to { $host }

translate-asks-first = Asks first

translate-stop-allowing = Stop Allowing

translate-services-need-keys = Set { $variables } in Settings → Developer (or Picacho’s environment) to translate with more services.

translate-models = Envoy Translate

translate-own-models = Use them first

translate-own-models-caption = Translate on this device with Envoy Translate before the system’s translation and services.

translate-models-caption = Each language downloaded translates into { $language }, about 80 MB.

translate-download-language = Download a Language

translate-language-size = { $language } · { $size }

translate-none-downloaded = No languages downloaded yet.

translate-no-models-into = Envoy Translate doesn’t translate into { $language } yet.

translate-no-models-here = This build of Picacho has no Envoy Translate models to download yet.

translate-model-downloading = Downloading… { $percent }%

translate-delete = Delete

translate-models-credit = Picacho’s own translation models, on this device. Built from Helsinki-NLP’s OPUS-MT (Apache-2.0) and the HPLT project’s (CC-BY-4.0) models, converted to 8 bits by Picacho.

translate-local-ai-link = Local AI Settings

translate-mb = { $mb } MB

# Settings → Local AI's line about translation.

translate-local-ai-off = Off. Envoy Translate, Picacho’s own translation models, translates mail on this device, downloaded per language.

translate-local-ai-none = No Envoy Translate languages downloaded.

translate-local-ai-downloaded = { $count ->
    [one] 1 language downloaded, { $size } MB
   *[other] { $count } languages downloaded, { $size } MB
}

translate-open-settings = Translation Settings
