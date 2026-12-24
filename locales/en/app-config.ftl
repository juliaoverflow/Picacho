# Settings → Developer, and its Config section: the values builds take from
# .env, set in the app (src/sync/app_config.rs, src/display/developer.rs).

developer-title = Developer
app-config-title = Config
app-config-explained = Sign-in registrations, servers and service keys that are usually compiled in when Picacho is built (from .env). Each field starts with the build's value, or the environment's where Picacho reads it; what you save here is used instead, and Use Default goes back to it.
app-config-applies = New sign-ins and requests use what's saved right away. Accounts already added keep the registration they signed in with until they sign in again.
app-config-secrets = What's saved here is kept in the system keychain, not in Picacho's database, and isn't included in backups.

## Changed outside Picacho

app-config-outside-notice = Developer config was changed outside Picacho. It isn't used until you review it in Settings → Developer.
app-config-outside-warning = The developer config in the keychain was changed outside Picacho. Until you choose, Picacho uses the defaults. Only use these values if you changed them yourself: they decide where sign-ins, tokens and mail are sent.
app-config-outside-removed = The saved config was removed from the keychain.
app-config-outside-empty = (empty)
app-config-outside-accept = Use These Values
app-config-outside-discard = Discard

## Groups

app-config-group-google = Google
app-config-group-microsoft = Microsoft
app-config-group-fastmail = Fastmail
app-config-group-dropbox = Dropbox (large attachments)
app-config-group-pinal = Pinal
app-config-group-push-relay = Push relay (self-hosted)
app-config-group-proton = Proton Mail
app-config-group-proton-push = Proton push notifications
app-config-group-proton-pass = Proton Pass
app-config-group-firebase = Firebase (Proton push)
app-config-group-translation = Translation services
app-config-group-local-ai = Local AI models

## Values

app-config-google-client-id = OAuth client ID
app-config-google-client-secret = OAuth client secret
app-config-microsoft-client-id = Entra application (client) ID
app-config-fastmail-client-id = OAuth client ID
app-config-dropbox-app-key = App key
app-config-pinal-accounts = Pinal Accounts server
app-config-pinal-client-id = OAuth client ID
app-config-pinal-mail-domains = Mail domains (comma-separated)
app-config-pinal-imap = IMAP server (host:port)
app-config-pinal-smtp = SMTP server (host:port)
app-config-pinal-mail-api = Mail API for zero-access mail (address)
app-config-push-relay = Push relay for instant notifications (address)
app-config-proton-app-token = App name token
app-config-proton-app-version = App version
app-config-proton-app-platform = Platform override
app-config-proton-push-app-token = App name token
app-config-proton-push-app-version = App version
app-config-proton-push-app-platform = Platform
app-config-proton-pass-app-token = App name token
app-config-proton-pass-app-version = App version
app-config-proton-pass-app-platform = Platform
app-config-fcm-api-key = Web API key
app-config-fcm-app-id = Android app ID
app-config-fcm-project-id = Project ID
app-config-fcm-sender-id = Sender ID (project number)
app-config-fcm-package = Android package name
app-config-fcm-cert-sha1 = Signing certificate SHA-1
app-config-fcm-vapid-key = Web push VAPID key
app-config-deepl-api-key = DeepL API key
app-config-libretranslate-api-key = LibreTranslate API key (not needed for your own server without keys)
app-config-libretranslate-url = LibreTranslate server
app-config-models-url = Download models from (checked as the published files)
app-config-local-models = Folder of unpublished models
app-config-local-fonts = Folder of unreleased emoji fonts

## Where each value comes from

app-config-source-default = { $variable } · default
app-config-source-default-none = { $variable } · not set
app-config-source-fallback = { $variable } · not set, so { $fallback }
app-config-source-settings = { $variable } · set here
app-config-source-off = { $variable } · turned off here
app-config-use-default = Use Default

## Saving

app-config-save = Save
app-config-saving = Saving…
app-config-saved = Configuration saved
app-config-unchanged = Nothing changed
app-config-invalid-text = can't hold line breaks or other control characters.
app-config-invalid-url = isn't an http or https address.
app-config-invalid-dropbox-app-key = isn't a Dropbox app key (letters and digits).
app-config-invalid-server = isn't a host and port, such as mail.example.com:993.
app-config-invalid-push-relay = isn't an https address with nothing after the host (http only for this device).

app-config-invalid-libretranslate-url = isn't an https address (http only for this computer), or holds a user name, password, query or fragment.
app-config-unknown = isn't a value Settings sets.

## Developer: diagnostics

developer-diagnostics-title = Diagnostics
developer-diagnostics = Diagnostics summary
developer-diagnostics-caption = Picacho's version, build and platform, and where each Config value comes from, without the values, addresses or folders: to paste into a bug report.
developer-copy-diagnostics = Copy
developer-diagnostics-copied = Diagnostics copied
developer-logs = Logs
developer-logs-caption = The last lines the window and the background process wrote. Logs are kept only when Picacho isn't started from a terminal.
developer-refresh-logs = Refresh
developer-open-folder = Open
developer-log-none = No log yet.
developer-log-empty = The log is empty.
developer-couldnt-open-folder = Couldn't open the folder: { $error }

## Developer: data locations

developer-locations-title = Data Locations
developer-location-data = Data (accounts, the mail cache, the database)
developer-location-settings = Settings (settings.json, shortcuts, themes)
developer-location-state = Window state (state.json)
developer-location-cache = Cache (safe to delete)
developer-location-models = Local AI models
developer-location-logs = Logs
developer-location-profiles = Other profiles
developer-location-keychain = Keychain service
developer-location-keychain-caption = Passwords, tokens and the developer config are kept in the system keychain under this name.

## Developer: phone layout preview

developer-preview-title = Phone Layout Preview
developer-preview = Show the phone layout
developer-preview-caption-set = Chosen here. Takes effect the next time Picacho starts.
developer-preview-caption-env-on = On by default (PICACHO_MOBILE). Takes effect the next time Picacho starts.
developer-preview-caption-env-off = Off by default (PICACHO_MOBILE). Takes effect the next time Picacho starts.
developer-preview-top = Room above (points)
developer-preview-bottom = Room below (points)
developer-preview-inset-caption = Empty: { $points }, the default.
developer-preview-saved = Saved. Takes effect the next time Picacho starts.
developer-preview-bad-inset = The room above and below must each be a number of points from 0 to 200.

## Developer: subtabs

developer-tab-general = General
developer-tab-logs = Logs
developer-logs-title = Logs

app-config-group-tuta = Tuta Mail
app-config-tuta-client-version = Client version
app-config-tuta-client-name = Client name
app-config-tuta-platform = Platform override
app-config-tuta-api = API server
app-config-tuta-mail-namespace = Mail namespace
app-config-tuta-system-sender = System sender
app-config-invalid-mail-namespace = isn't lower-case letters only.
app-config-invalid-address = isn't an email address.
app-config-invalid-tuta-platform = isn't linux, macos, windows, android, ios or web.
