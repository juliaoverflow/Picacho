# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

developer-title = Entwickler

app-config-title = Konfiguration

app-config-explained = Anmelderegistrierungen, Server und Dienstschlüssel, die normalerweise beim Erstellen von Picacho einkompiliert werden (aus .env). Jedes Feld beginnt mit dem Wert des Builds oder dem der Umgebung, wo Picacho ihn liest; was Sie hier speichern, wird stattdessen verwendet, und „Standard verwenden“ kehrt dazu zurück.

app-config-applies = Neue Anmeldungen und Anfragen verwenden das Gespeicherte sofort. Bereits hinzugefügte Konten behalten die Registrierung, mit der sie sich angemeldet haben, bis sie sich erneut anmelden.

app-config-secrets = Was hier gespeichert wird, liegt im Schlüsselbund des Systems, nicht in der Datenbank von Picacho, und ist nicht in Backups enthalten.

app-config-outside-notice = Die Entwicklerkonfiguration wurde außerhalb von Picacho geändert. Sie wird erst verwendet, wenn Sie sie unter Einstellungen → Entwickler prüfen.

app-config-outside-warning = Die Entwicklerkonfiguration im Schlüsselbund wurde außerhalb von Picacho geändert. Bis Sie sich entscheiden, verwendet Picacho die Standardwerte. Verwenden Sie diese Werte nur, wenn Sie sie selbst geändert haben: Sie bestimmen, wohin Anmeldungen, Tokens und E-Mails gesendet werden.

app-config-outside-removed = Die gespeicherte Konfiguration wurde aus dem Schlüsselbund entfernt.

app-config-outside-empty = (leer)

app-config-outside-accept = Diese Werte verwenden

app-config-outside-discard = Verwerfen

app-config-group-google = Google

app-config-group-microsoft = Microsoft

app-config-group-fastmail = Fastmail

app-config-group-dropbox = Dropbox (große Anhänge)

app-config-group-pinal = Pinal

app-config-group-push-relay = Push-Relay (selbst gehostet)

app-config-group-proton = Proton Mail

app-config-group-proton-push = Proton-Push-Benachrichtigungen

app-config-group-proton-pass = Proton Pass

app-config-group-firebase = Firebase (Proton-Push)

app-config-group-translation = Übersetzungsdienste

app-config-group-local-ai = Lokale KI-Modelle

app-config-google-client-id = OAuth-Client-ID

app-config-google-client-secret = OAuth-Client-Geheimnis

app-config-microsoft-client-id = Entra-Anwendungs-ID (Client-ID)

app-config-fastmail-client-id = OAuth-Client-ID

app-config-dropbox-app-key = App-Schlüssel

app-config-pinal-accounts = Pinal-Accounts-Server

app-config-pinal-client-id = OAuth-Client-ID

app-config-pinal-mail-domains = Mail-Domains (durch Kommas getrennt)

app-config-pinal-imap = IMAP-Server (Host:Port)

app-config-pinal-smtp = SMTP-Server (Host:Port)

app-config-pinal-mail-api = Mail-API für Zero-Access-E-Mail (Adresse)

app-config-push-relay = Push-Relay für sofortige Benachrichtigungen (Adresse)

app-config-proton-app-token = App-Namens-Token

app-config-proton-app-version = App-Version

app-config-proton-app-platform = Plattform überschreiben

app-config-proton-push-app-token = App-Namens-Token

app-config-proton-push-app-version = App-Version

app-config-proton-push-app-platform = Plattform

app-config-proton-pass-app-token = App-Namens-Token

app-config-proton-pass-app-version = App-Version

app-config-proton-pass-app-platform = Plattform

app-config-fcm-api-key = Web-API-Schlüssel

app-config-fcm-app-id = Android-App-ID

app-config-fcm-project-id = Projekt-ID

app-config-fcm-sender-id = Absender-ID (Projektnummer)

app-config-fcm-package = Android-Paketname

app-config-fcm-cert-sha1 = SHA-1 des Signaturzertifikats

app-config-fcm-vapid-key = Web-Push-VAPID-Schlüssel

app-config-deepl-api-key = DeepL-API-Schlüssel

app-config-libretranslate-api-key = LibreTranslate-API-Schlüssel (für Ihren eigenen Server ohne Schlüssel nicht nötig)

app-config-libretranslate-url = LibreTranslate-Server

app-config-models-url = Modelle herunterladen von (geprüft wie die veröffentlichten Dateien)

app-config-local-models = Ordner mit unveröffentlichten Modellen

app-config-local-fonts = Ordner mit unveröffentlichten Emoji-Schriften

app-config-source-default = { $variable } · Standard

app-config-source-default-none = { $variable } · nicht gesetzt

app-config-source-fallback = { $variable } · nicht gesetzt, daher { $fallback }

app-config-source-settings = { $variable } · hier gesetzt

app-config-source-off = { $variable } · hier ausgeschaltet

app-config-use-default = Standard verwenden

app-config-save = Speichern

app-config-saving = Wird gespeichert …

app-config-saved = Konfiguration gespeichert

app-config-unchanged = Nichts geändert

app-config-invalid-text = darf keine Zeilenumbrüche oder anderen Steuerzeichen enthalten.

app-config-invalid-url = ist keine http- oder https-Adresse.

app-config-invalid-dropbox-app-key = ist kein Dropbox-App-Schlüssel (Buchstaben und Ziffern).

app-config-invalid-server = ist kein Host mit Port, etwa mail.example.com:993.

app-config-invalid-push-relay = ist keine https-Adresse ohne etwas nach dem Host (http nur für dieses Gerät).

app-config-invalid-libretranslate-url = ist keine https-Adresse (http nur für diesen Computer) oder enthält einen Benutzernamen, ein Passwort, eine Abfrage oder ein Fragment.

app-config-unknown = ist kein Wert, den die Einstellungen setzen.

developer-diagnostics-title = Diagnose

developer-diagnostics = Diagnosezusammenfassung

developer-diagnostics-caption = Version, Build und Plattform von Picacho und woher jeder Konfigurationswert stammt, ohne die Werte, Adressen oder Ordner: zum Einfügen in einen Fehlerbericht.

developer-copy-diagnostics = Kopieren

developer-diagnostics-copied = Diagnose kopiert

developer-logs = Protokolle

developer-logs-caption = Die letzten Zeilen, die das Fenster und der Hintergrundprozess geschrieben haben. Protokolle werden nur gespeichert, wenn Picacho nicht aus einem Terminal gestartet wird.

developer-refresh-logs = Aktualisieren

developer-open-folder = Öffnen

developer-log-none = Noch kein Protokoll.

developer-log-empty = Das Protokoll ist leer.

developer-couldnt-open-folder = Der Ordner konnte nicht geöffnet werden: { $error }

developer-locations-title = Speicherorte

developer-location-data = Daten (Konten, E-Mail-Cache, Datenbank)

developer-location-settings = Einstellungen (settings.json, Tastenkürzel, Designs)

developer-location-state = Fensterzustand (state.json)

developer-location-cache = Cache (kann gelöscht werden)

developer-location-models = Lokale KI-Modelle

developer-location-logs = Protokolle

developer-location-profiles = Andere Profile

developer-location-keychain = Schlüsselbund-Dienst

developer-location-keychain-caption = Passwörter, Tokens und die Entwicklerkonfiguration werden unter diesem Namen im Schlüsselbund des Systems gespeichert.

developer-preview-title = Vorschau des Telefonlayouts

developer-preview = Telefonlayout anzeigen

developer-preview-caption-set = Hier gewählt. Wird beim nächsten Start von Picacho wirksam.

developer-preview-caption-env-on = Standardmäßig ein (PICACHO_MOBILE). Wird beim nächsten Start von Picacho wirksam.

developer-preview-caption-env-off = Standardmäßig aus (PICACHO_MOBILE). Wird beim nächsten Start von Picacho wirksam.

developer-preview-top = Platz oben (Punkte)

developer-preview-bottom = Platz unten (Punkte)

developer-preview-inset-caption = Leer: { $points }, der Standard.

developer-preview-saved = Gespeichert. Wird beim nächsten Start von Picacho wirksam.

developer-preview-bad-inset = Der Platz oben und unten muss jeweils eine Anzahl Punkte von 0 bis 200 sein.

developer-tab-general = Allgemein

developer-tab-logs = Protokolle

developer-logs-title = Protokolle

app-config-group-tuta = Tuta Mail
app-config-tuta-client-version = Client-Version
app-config-tuta-client-name = Client-Name
app-config-tuta-platform = Plattform überschreiben
app-config-tuta-api = API-Server
app-config-tuta-mail-namespace = Mail-Namensraum
app-config-tuta-system-sender = Systemabsender
app-config-invalid-mail-namespace = besteht nicht nur aus Kleinbuchstaben.
app-config-invalid-address = ist keine E-Mail-Adresse.
app-config-invalid-tuta-platform = ist nicht linux, macos, windows, android, ios oder web.
