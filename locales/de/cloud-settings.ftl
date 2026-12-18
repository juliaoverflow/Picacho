# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

cloud-settings-explained = Anhänge, die für Ihren Postausgangsserver zu groß sind, werden hierhin hochgeladen und stattdessen als Links gesendet: zu Nextcloud, einem WebDAV-Ordner, Google Drive, OneDrive, Proton Drive oder Tuta Drive eines E-Mail-Kontos, Dropbox, einem S3-kompatiblen Bucket oder iCloud Drive. Verschlüsselte Nachrichten werden nie auf diese Weise geteilt.

cloud-settings-kind = Speicher

cloud-settings-server-address = Serveradresse

cloud-settings-folder-address = Ordneradresse

cloud-settings-user-name = Benutzername

cloud-settings-app-password = App-Passwort

cloud-settings-password-kept = Im Schlüsselbund gespeichert; geben Sie ein neues ein, um es zu ändern

cloud-settings-folder = Ordner

cloud-settings-folder-caption = Wohin die Dateien kommen, die jeder Nachricht in einem eigenen Ordner

cloud-settings-public-address = Öffentliche Adresse

cloud-settings-public-address-caption = Die Webadresse, unter der die Dateien des Ordners zu sehen sind, falls nicht ihre WebDAV-Adresse

cloud-settings-links-expire = Links funktionieren nicht mehr nach

cloud-settings-never = Nie

cloud-settings-days = { $days } Tagen

cloud-settings-in-use = Große Dateien werden über { $host } geteilt.

cloud-settings-not-set-up = Nicht eingerichtet: Große Anhänge werden per E-Mail gesendet.

cloud-settings-check = Prüfen

cloud-settings-checking = Wird geprüft …

cloud-settings-connected = Verbunden.

cloud-settings-remove = Entfernen

cloud-settings-save = Speichern

cloud-settings-saved = Cloudspeicher gespeichert

cloud-settings-needs-address-and-user = Geben Sie die Adresse des Speichers und Ihren Benutzernamen ein.

cloud-settings-account = Konto

cloud-settings-account-caption = Sein eigener Speicher, angemeldet wie das Konto. Picacho erhält nur Zugriff auf die Dateien, die es dort ablegt.

cloud-settings-no-google-account = Fügen Sie ein mit Google angemeldetes Gmail-Konto hinzu, um dessen Drive zu verwenden.

cloud-settings-no-graph-account = Fügen Sie ein Outlook-Konto mit Microsoft Graph hinzu, um dessen OneDrive zu verwenden.

cloud-settings-choose-an-account = Wählen Sie das Konto, dessen Speicher verwendet werden soll.

cloud-settings-connect = Verbinden

cloud-settings-connecting = Warten auf die Anmeldung in Ihrem Browser …

cloud-settings-in-use-elsewhere = { $host } ist auf einem Apple-Gerät eingerichtet: Große Anhänge werden hier per E-Mail gesendet.

cloud-settings-needs-password = Geben Sie das Passwort oder den geheimen Schlüssel ein: Der gespeicherte war der von Dropbox.

cloud-settings-needs-endpoint-and-key = Geben Sie den Endpunkt des Speichers und Ihre Zugriffsschlüssel-ID ein.

cloud-settings-endpoint = Endpunkt

cloud-settings-endpoint-caption = Etwa s3.eu-west-1.amazonaws.com, <account>.r2.cloudflarestorage.com oder s3.us-west-004.backblazeb2.com

cloud-settings-bucket = Bucket

cloud-settings-region = Region

cloud-settings-region-placeholder = Aus dem Endpunkt ermittelt

cloud-settings-region-caption = Leer lassen für AWS und Cloudflare R2; sonst wie der Dienst sie nennt (us-east-1, wenn er keine hat)

cloud-settings-access-key = Zugriffsschlüssel-ID

cloud-settings-secret-key = Geheimer Zugriffsschlüssel

cloud-settings-s3-public-address-caption = Wo die Dateien des Buckets öffentlich zu sehen sind (ein öffentlicher Bucket oder ein CDN), für Links, die nicht ablaufen; leer für signierte Links

cloud-settings-s3-links-expire-caption = Signierte Links funktionieren höchstens 7 Tage; mit einer öffentlichen Adresse laufen sie nicht ab.

cloud-settings-dropbox-caption = Dateien kommen in den Picacho-Ordner in Ihrer Dropbox, jede mit einem Link, über den jeder sie ansehen kann, der ihn hat.

cloud-settings-dropbox-connected = Verbunden als { $account }. Verbinden Sie sich erneut, um ein anderes Konto zu verwenden.

cloud-settings-dropbox-not-connected = Nicht verbunden: „Verbinden“ öffnet Dropbox in Ihrem Browser.

cloud-settings-dropbox-not-registered = Dieser Build von Picacho hat keinen Dropbox-App-Schlüssel (Einstellungen → Entwickler → Konfiguration).

cloud-settings-dropbox-links-expire-caption = Ablaufende Links erfordern einen kostenpflichtigen Dropbox-Tarif; sonst laufen sie nicht ab.

cloud-settings-icloud-explained = Dateien werden in den Picacho-Ordner in iCloud Drive gelegt, und iCloud erstellt einen Link, über den jeder eine Kopie herunterladen kann, sobald sie hochgeladen sind. iCloud entscheidet, wie lange Links funktionieren.

cloud-settings-no-proton-account = Fügen Sie ein Proton-Konto hinzu (direkt bei Proton angemeldet, nicht über Bridge), um dessen Proton Drive zu verwenden.

cloud-settings-proton-account-caption = Sein eigenes Proton Drive, über die Anmeldung des Kontos. Dateien werden vor dem Hochladen auf diesem Gerät verschlüsselt; Links enthalten ihr Passwort nach dem #.

cloud-settings-not-allowed = { $host } ist eingerichtet, wird aber von Ihrer Organisation nicht erlaubt: Große Anhänge werden per E-Mail gesendet.

cloud-settings-turned-off-by-organization = Ihre Organisation erlaubt es nicht, große Anhänge über Cloud-Speicher zu teilen.

cloud-settings-limited-by-organization = Ihre Organisation erlaubt nur die hier aufgeführten Speicher.

cloud-settings-no-tuta-account = Fügen Sie ein Tuta-Konto hinzu, um dessen Tuta Drive zu nutzen.

cloud-settings-tuta-account-caption = Das eigene Tuta Drive, über die Anmeldung des Kontos. Dateien werden vor dem Hochladen auf diesem Gerät verschlüsselt; Links tragen ihren Schlüssel nach dem #.

cloud-settings-link-password-on = Links brauchen ein Passwort

cloud-settings-link-password-on-caption = Geben Sie das Passwort den Empfängern auf anderem Weg weiter. Aus: Jeder mit dem Link kann die Datei öffnen.

cloud-settings-link-password = Link-Passwort

cloud-settings-needs-link-password = Geben Sie ein Passwort für die Links ein.

cloud-settings-links = Gesendete Links

cloud-settings-links-caption = Kopieren, ändern oder beenden Sie die Links zu Dateien, die Sie aus Tuta Drive gesendet haben.

cloud-settings-links-show = Anzeigen

cloud-settings-links-refresh = Aktualisieren

cloud-settings-links-loading = Wird geladen …

cloud-settings-links-none = Noch keine Links gesendet.

cloud-settings-links-more = { $count ->
        [one] { $count } älterer Link wird nicht angezeigt.
       *[other] { $count } ältere Links werden nicht angezeigt.
    }

cloud-settings-link-sent = Gesendet am { $date }

cloud-settings-link-ends = Endet am { $date }

cloud-settings-link-no-end = Endet nicht

cloud-settings-link-protected = Braucht das Passwort

cloud-settings-link-copy = Link kopieren

cloud-settings-link-copied = Link kopiert

cloud-settings-link-new-end = Funktioniert nicht mehr nach

cloud-settings-link-add-password = Passwort hinzufügen

cloud-settings-link-remove-password = Passwort entfernen

cloud-settings-link-password-title = Link ändern?

cloud-settings-link-password-body = { $name } erhält einen neuen Link, und der alte funktioniert nicht mehr. Picacho kopiert den neuen Link, damit Sie ihn senden können.

cloud-settings-link-new-copied = Neuer Link kopiert. Der alte funktioniert nicht mehr.

cloud-settings-link-changed = Link geändert

cloud-settings-link-stop = Nicht mehr teilen

cloud-settings-link-stop-title = { $name } nicht mehr teilen?

cloud-settings-link-stop-body = Der Link funktioniert nicht mehr. Die Datei bleibt in Tuta Drive.

cloud-settings-link-stopped = Link beendet
