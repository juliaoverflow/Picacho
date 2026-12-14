# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

security-keys-no-reader = Kein Smartcard-Leser oder Sicherheitsschlüssel ist verbunden.

security-keys-no-pcsc-service = Der Smartcard-Dienst läuft nicht (pcscd unter Linux).

security-keys-no-card-in-reader = Es ist keine Karte im Leser.

security-keys-pcsc-error = Der Smartcard-Dienst antwortete { $code }.

security-keys-no-pcsc-library = Der Smartcard-Dienst ist nicht installiert ({ $error }). Installieren Sie unter Linux pcsc-lite und starten Sie pcscd; in einem Flatpak braucht Picacho Zugriff darauf.

security-keys-not-on-this-device = Sicherheitsschlüssel über USB sind auf diesem Gerät nicht verfügbar.

security-keys-no-pinpad = Leser mit eigenem PIN-Pad werden nicht unterstützt.

security-keys-insert-the-card = Verbinden Sie den Sicherheitsschlüssel { $ident }.

security-keys-insert-the-token = Verbinden Sie den Sicherheitsschlüssel oder stecken Sie die Smartcard ein.

security-keys-enter-the-pin = Geben Sie die PIN des Sicherheitsschlüssels ein.

security-keys-wrong-pin = { $tries ->
        [0] Die PIN ist falsch, und der Schlüssel hat sie gesperrt. Entsperren Sie sie mit ihrer PUK oder Admin-PIN.
        [one] Die PIN ist falsch. Ein Versuch bleibt, bevor der Schlüssel sie sperrt.
       *[other] Die PIN ist falsch. { $tries } Versuche bleiben, bevor der Schlüssel sie sperrt.
    }

security-keys-the-card-refused-the-pin = Der Sicherheitsschlüssel hat die PIN abgelehnt. Entsperren Sie ihn erneut.

security-keys-the-token-refused-the-pin = Die PIN ist falsch. Jeder falsche Versuch zählt bis zur Sperrung.

security-keys-the-pin-is-blocked = Die PIN ist gesperrt. Entsperren Sie sie mit den Werkzeugen des Schlüssels.

security-keys-unlock-to-use = Entsperren Sie den Sicherheitsschlüssel { $name }, um ihn zu verwenden.

security-keys-the-card-doesnt-sign = Dieser Sicherheitsschlüssel hat keinen Signaturschlüssel.

security-keys-the-card-holds-another-key = Der Sicherheitsschlüssel enthält einen anderen Schlüssel als den hinzugefügten. Entfernen Sie ihn und fügen Sie ihn erneut hinzu.

security-keys-the-certificate-isnt-the-cards = Dieses Zertifikat gehört nicht zu den Schlüsseln auf diesem Sicherheitsschlüssel.

security-keys-no-module-there = Unter { $path } gibt es kein PKCS#11-Modul.

security-keys-module-wont-load = Das PKCS#11-Modul konnte nicht geladen werden: { $error }

security-keys-no-identity-on-the-token = Der Sicherheitsschlüssel enthält kein S/MIME-Zertifikat für eine E-Mail-Adresse mit dem zugehörigen privaten Schlüssel.

security-keys-the-key-isnt-on-the-token = Der private Schlüssel ist nicht mehr auf dem Sicherheitsschlüssel.

security-keys-paste-the-certificate = Picacho konnte das Zertifikat dieses Schlüssels (seinen öffentlichen Schlüssel) weder hier noch unter der URL des Schlüssels noch auf keys.openpgp.org finden. Importieren Sie es mit „Schlüssel importieren“ (exportiert aus GnuPG oder der App Ihres Schlüssels) und fügen Sie den Sicherheitsschlüssel dann erneut hinzu.

security-keys-no-longer-added = Dieser Sicherheitsschlüssel ist nicht mehr hinzugefügt.

security-keys-title = Sicherheitsschlüssel

security-keys-none-yet = Noch keine Sicherheitsschlüssel. Ihre Schlüssel auf einem YubiKey, Nitrokey oder einer Smartcard signieren und entschlüsseln dort und verlassen sie nie.

security-keys-pin = PIN

security-keys-pin-caption = Die PIN des Sicherheitsschlüssels zum Entsperren oder Hinzufügen. Sie wird nur im Arbeitsspeicher gehalten, bis sie 30 Minuten unbenutzt ist oder Picacho sperrt; falsche PINs zählen bis zur Sperrung des Schlüssels.

security-keys-pin-placeholder = PIN

security-keys-openpgp-cards = OpenPGP-Karten

security-keys-openpgp-cards-caption = YubiKey, Nitrokey, Gnuk und andere OpenPGP-Karten über den Smartcard-Dienst. Das Zertifikat Ihres Schlüssels wird hier, unter der URL der Karte oder auf keys.openpgp.org gefunden.

security-keys-find-cards = Sicherheitsschlüssel suchen

security-keys-looking = Wird gesucht …

security-keys-no-new-cards = Es ist keine OpenPGP-Karte verbunden, die nicht bereits hinzugefügt ist.

security-keys-card-facts = { $ident } · { $tries ->
        [one] 1 PIN-Versuch übrig
       *[other] { $tries } PIN-Versuche übrig
    }

security-keys-add = Hinzufügen

security-keys-added = { $name } wurde hinzugefügt

security-keys-pkcs11 = PKCS#11-Token (S/MIME)

security-keys-pkcs11-caption = Ein PKCS#11-Modul, etwa das von OpenSC oder Yubicos ykcs11, erreicht die S/MIME-Zertifikate auf einer Smartcard oder im PIV eines YubiKey.

security-keys-pkcs11-found = Ein PKCS#11-Modul, etwa das von OpenSC oder Yubicos ykcs11, erreicht die S/MIME-Zertifikate auf einer Smartcard oder im PIV eines YubiKey. Hier gefunden: { $modules }

security-keys-module-placeholder = Pfad zum PKCS#11-Modul

security-keys-add-from-token = Zertifikate hinzufügen

security-keys-certificates-added = { $count ->
        [one] 1 Zertifikat wurde hinzugefügt
       *[other] { $count } Zertifikate wurden hinzugefügt
    }

security-keys-kind-openpgp = OpenPGP-Karte

security-keys-kind-smime = S/MIME-Token

security-keys-locked = Gesperrt

security-keys-unlocked = Entsperrt

security-keys-unlock = Entsperren

security-keys-unlock-named = { $name } entsperren

security-keys-lock = Sperren

security-keys-remove = Entfernen

security-keys-message-needs-key = Diese Nachricht ist für Ihren Sicherheitsschlüssel verschlüsselt. Geben Sie seine PIN ein, um sie zu lesen.

security-keys-on-key = Auf { $name }

security-keys-piv-pin-length = Eine PIV-PIN hat 6 bis 8 Zeichen. Sie wurde nicht gesendet, es wurde also kein Versuch verbraucht.

security-keys-piv-card-refused = Die PIV-Karte hat den Vorgang abgelehnt ({ $code }).

security-keys-piv-unsupported-key = Der Schlüssel der PIV-Karte ist von einer Art, die S/MIME hier nicht verwenden kann (RSA mit 1024 bis 4096 Bit oder EC P-256 oder P-384).

security-keys-piv-yubikey = YubiKey { $serial }

security-keys-piv-card = PIV-Karte { $serial }

security-keys-already-added = Die Zertifikate der angeschlossenen Sicherheitsschlüssel sind bereits hinzugefügt. Um einen weiteren Schlüssel hinzuzufügen, schließen Sie ihn an.

security-keys-no-answer = Der Sicherheitsschlüssel antwortet nicht mehr.

security-keys-connection-lost = Die Verbindung zum Sicherheitsschlüssel ist abgebrochen. Verbinden Sie ihn erneut.

security-keys-reader-error = Das Kartenlesegerät hat einen Fehler gemeldet ({ $code }).

security-keys-reader-unsupported = Dieses Kartenlesegerät wird nicht unterstützt. Sicherheitsschlüssel wie YubiKey oder Nitrokey schon.

security-keys-busy = Der Sicherheitsschlüssel ist beschäftigt. Versuchen Sie es erneut.

security-keys-cancelled = Abgebrochen.

security-keys-hold-to-device = Halten Sie Ihren Sicherheitsschlüssel an den oberen Rand Ihres iPhone.

security-keys-none-found = Kein Sicherheitsschlüssel gefunden. Halten Sie ihn an das Telefon oder stecken Sie ihn ein und versuchen Sie es erneut.

security-keys-none-found-nfc-off = Kein Sicherheitsschlüssel gefunden. Stecken Sie ihn ein, oder schalten Sie NFC ein und halten Sie ihn an das Telefon.

security-keys-waiting-hold = Halten Sie den Sicherheitsschlüssel flach an die Rückseite des Telefons, oder stecken Sie ihn ein.

security-keys-waiting-plug-in = Stecken Sie Ihren Sicherheitsschlüssel ein.

security-keys-cancel = Abbrechen

security-keys-openpgp-cards-caption-phone = YubiKey, Nitrokey und andere OpenPGP-Karten, eingesteckt oder an das Telefon gehalten. Das Zertifikat Ihres Schlüssels wird hier, unter der URL der Karte oder auf keys.openpgp.org gesucht.

security-keys-piv = S/MIME-Zertifikate (PIV)

security-keys-piv-caption-phone = S/MIME-Zertifikate im PIV eines YubiKey oder auf einer anderen PIV-Karte, eingesteckt oder an das Telefon gehalten.

security-keys-read-with-key = Mit Sicherheitsschlüssel lesen

security-keys-message-needs-tap = Diese Nachricht ist für Ihren Sicherheitsschlüssel verschlüsselt. Stecken Sie ihn ein oder halten Sie ihn an das Telefon, um sie zu lesen.
