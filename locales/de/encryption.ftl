# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

encryption-never = Nie

encryption-1-year = 1 Jahr

encryption-years = { $n } Jahre

encryption-good = Gültig

encryption-untrusted-no-trusted-authority-vouches-for = Nicht vertrauenswürdig: Keine vertrauenswürdige Stelle bürgt für das Zertifikat

encryption-weak-a-key-in-its-chain-is-too-short = Schwach: Ein Schlüssel in der Zertifikatskette ist zu kurz, um ihm zu vertrauen

encryption-unverified-the-message-doesnt-include-the = Nicht verifiziert: Die Nachricht enthält das Zertifikat nicht

encryption-revoked-the-certificate-was-withdrawn = Widerrufen: Das Zertifikat wurde zurückgezogen

encryption-bad-the-signature-doesnt-match = Ungültig: Die Signatur stimmt nicht überein

encryption-expired = abgelaufen { $date }

encryption-expires = läuft ab { $date }

encryption-your-key = Ihr Schlüssel

encryption-public-key = öffentlicher Schlüssel

encryption-revoked = widerrufen

encryption-no-name = (kein Name)

encryption-revoked-2 = Widerrufen

encryption-your-key-2 = Ihr Schlüssel

encryption-found-automatically-checked-by-you = Automatisch gefunden, von Ihnen geprüft

encryption-found-automatically-not-checked-compare-the = Automatisch gefunden, nicht geprüft: Vergleichen Sie den Fingerabdruck mit seinem Inhaber

encryption-public-key-2 = Öffentlicher Schlüssel

encryption-remove-expiry = Ablaufdatum entfernen

encryption-renew = Verlängern …

encryption-show = Anzeigen

encryption-fingerprint = Fingerabdruck

encryption-check = Prüfen …

encryption-remove = Entfernen

encryption-no-keys-yet = Noch keine Schlüssel.

encryption-openpgp-keys = OpenPGP-Schlüssel

encryption-import-keys = Schlüssel hinzufügen

encryption-new-and-renewed-keys-expire = Neue und verlängerte Schlüssel laufen ab:

encryption-import-keys-2 = Schlüssel importieren …

encryption-create-a-key = Schlüssel erstellen

encryption-share-your-public-key = Ihren öffentlichen Schlüssel teilen

encryption-save-public-keys = Öffentliche Schlüssel sichern …

encryption-publish-on-keys-openpgp-org = Auf keys.openpgp.org veröffentlichen

encryption-export-for-wkd = Für WKD exportieren …

encryption-publish-on-keyserver = Auf Schlüsselserver veröffentlichen …

encryption-ask-for-encrypted-replies = Um verschlüsselte Antworten bitten ({ $email })

encryption-find-keys = Schlüssel suchen

encryption-looking = Wird gesucht …

encryption-find-key = Schlüssel suchen

encryption-import-certificates = Zertifikate importieren

encryption-your-own-p12-pfx-with-the = .p12 oder .pfx (mit der Passphrase oben), .pem, .crt oder .cer.

encryption-import-certificates-2 = Zertifikate importieren …

encryption-signers = Signierende

encryption-certificates-in-this-message = Zertifikate in dieser Nachricht

encryption-this-message-carries-certificates = { $count ->
        [one] Diese Nachricht enthält { $count } Zertifikat
       *[other] Diese Nachricht enthält { $count } Zertifikate
    }

encryption-imported-they-let-you-write-to = Importiert ermöglichen sie Ihnen, ihren Inhabern verschlüsselt zu schreiben. Ein Import bürgt für nichts: Jeder kann ein Zertifikat senden, und einer Signatur damit wird nur vertraut, wenn eine Stelle, der Ihr System vertraut, es ausgestellt hat.

encryption-import-certificates-3 = Zertifikate importieren

encryption-revocation-lists-crl = Sperrlisten (CRL)

encryption-lists-of-withdrawn-certificates-as-your = Zurückgezogene Zertifikate, gegen die Signaturen geprüft werden (.crl oder .pem).

encryption-revocation-lists = Sperrlisten

encryption-revoked-3 = { $revoked } widerrufen

encryption-an-unnamed-issuer = Ein unbenannter Aussteller

encryption-add-revocation-lists = Sperrlisten hinzufügen …

encryption-save-revocation-certificate = Widerrufszertifikat sichern …

encryption-keep-it-somewhere-safe-away-from = Bewahren Sie es an einem sicheren Ort auf, getrennt von diesem Gerät. Ein Import, hier oder in einer beliebigen App, widerruft diesen Schlüssel endgültig: Verwenden Sie es nur, wenn der Schlüssel verloren ist oder jemand anderes ihn haben könnte.

encryption-autocrypt-setup-message = Autocrypt-Einrichtungsnachricht

encryption-your-encryption-key-from-another-mail = Ihr Verschlüsselungsschlüssel aus einer anderen E-Mail-App

encryption-type-the-setup-code-that-app = Geben Sie den Einrichtungscode ein, den diese App Ihnen gezeigt hat (36 Ziffern), um hier denselben Schlüssel zu verwenden.

encryption-import-key = Schlüssel importieren

encryption-import = Importieren

encryption-isnt-an-armored-key-file = { $path } ist keine ASCII-armierte Schlüsseldatei.

encryption-imported-keys = { $n ->
        [one] { $n } Schlüssel importiert
       *[other] { $n } Schlüssel importiert
    }

encryption-your-key-from-the-other-app = Ihr Schlüssel aus der anderen App ist einsatzbereit

encryption-add-an-account-first-the-key = Fügen Sie zuerst ein Konto hinzu: Der Schlüssel ist für dessen Adresse.

encryption-your-new-key-is-ready-save = Ihr neuer Schlüssel ist bereit. Sichern Sie Ihren öffentlichen Schlüssel, um ihn zu teilen.

encryption-renewed-share-your-public-key-again = Verlängert. Teilen Sie Ihren öffentlichen Schlüssel erneut, damit andere das neue Datum sehen.

encryption-the-fingerprints-match-the-key-is = Die Fingerabdrücke stimmen überein: Der Schlüssel ist geprüft

encryption-key-marked-as-checked = Schlüssel als geprüft markiert

encryption-key-removed = Schlüssel entfernt

encryption-public-key-saved = Öffentlicher Schlüssel gesichert

encryption-revocation-certificate-saved-keep-it-somewhere = Widerrufszertifikat gesichert. Bewahren Sie es an einem sicheren Ort auf.

encryption-found-the-key-on-keys-openpgp = Schlüssel auf keys.openpgp.org gefunden

encryption-enter-an-email-address-or-a = Geben Sie eine E-Mail-Adresse oder den Fingerabdruck eines Schlüssels ein, um danach zu suchen.

encryption-no-key-was-found-for = Für { $email } wurde kein Schlüssel gefunden.

encryption-found-the-key-for-on = Schlüssel für { $email } auf { $label } gefunden

encryption-found-another-key-for-on = Anderer Schlüssel für { $email } auf { $label } gefunden. Er ersetzt den bisherigen.

encryption-imported-certificates = { $n ->
        [one] { $n } Zertifikat importiert
       *[other] { $n } Zertifikate importiert
    }

encryption-without-an-email-address-an-authoritys = { $skipped ->
        [one] { $skipped } Zertifikat ohne E-Mail-Adresse (das einer Stelle) ausgelassen
       *[other] { $skipped } Zertifikate ohne E-Mail-Adresse (die von Stellen) ausgelassen
    }

encryption-imported-and-left-out = { $imported }; { $left_out }

encryption-add = Hinzufügen

encryption-couldnt-be-added = { $path } konnte nicht hinzugefügt werden.

encryption-added-revocation = { $n ->
        [one] { $n } Sperrliste hinzugefügt
       *[other] { $n } Sperrlisten hinzugefügt
    }

encryption-revocation-list-removed = Sperrliste entfernt

encryption-certificate-removed = Zertifikat entfernt

encryption-fingerprint-of = Fingerabdruck von { $who }

encryption-your-fingerprint = Ihr Fingerabdruck

encryption-check-2 = { $who } prüfen

encryption-read-it-out-to-people-who = Lesen Sie ihn Personen vor, die Ihnen verschlüsselt schreiben, oder lassen Sie sie den Code scannen, damit sie wissen, dass ihr Schlüssel Ihrer ist.

encryption-ask-them-for-their-fingerprint-in = Fragen Sie die Person nach ihrem Fingerabdruck (persönlich, telefonisch oder anders als über diese E-Mail) und vergleichen Sie. Wenn sie ihn Ihnen schickt, fügen Sie ihn unten ein.

encryption-fingerprint-2 = Fingerabdruck { $fingerprint }

encryption-qr-code-of-this-keys-fingerprint = QR-Code des Fingerabdrucks dieses Schlüssels

encryption-compare = Vergleichen

encryption-they-match-compared-in-person = Sie stimmen überein (persönlich verglichen)

encryption-no-certificates-yet = Noch keine Zertifikate.

encryption-expires-2 = { $who }, { $own ->
        [yes] Ihr Zertifikat
       *[no] Zertifikat
    }, läuft ab { $expires }

encryption-issued-by-expires = { $kind } · ausgestellt von { $issuer } · läuft ab { $expires }

encryption-s-mime-certificates = S/MIME-Zertifikate

encryption-standard-v4 = Standard (v4)

encryption-modern-v6 = Modern (v6)

encryption-post-quantum-keys-are-readable-by = Erst wenige E-Mail-Apps können Post-Quanten-Schlüssel lesen.

encryption-post-quantum = Post-Quanten

encryption-cant-encrypt-to-it = Verschlüsseln nicht möglich: { $algorithm }

encryption-key-type = Schlüsseltyp:

encryption-modern-keys-arent-yet-readable-by = Viele E-Mail-Apps können moderne Schlüssel noch nicht lesen.

encryption-out-of-date-since-add-a = veraltet seit { $d }: Fügen Sie eine neuere hinzu

encryption-next-update = nächste Aktualisierung { $d }

encryption-your-certificate-2 = Ihr Zertifikat

encryption-certificate = Zertifikat

encryption-an-unnamed-issuer-2 = ein unbenannter Aussteller

encryption-you-already-have-a-key-for = Sie haben bereits einen Schlüssel für { $email }.

encryption-no-key-with-that-fingerprint-was = Es wurde kein Schlüssel mit diesem Fingerabdruck gefunden.

encryption-the-key-found-couldnt-be-read = Der gefundene Schlüssel konnte nicht gelesen werden.

encryption-you-already-have-a-key-for-2 = Sie haben bereits einen selbst importierten Schlüssel für { $email }.

encryption-found-key-isnt-the-checked-one = Der gefundene Schlüssel für { $email } ist nicht der geprüfte, den Sie haben. Falls er sich geändert hat, entfernen Sie zuerst den alten.

encryption-found-key-is-no-use = An den gefundenen Schlüssel für { $email } kann nicht verschlüsselt werden, daher bleibt Ihr bisheriger.

encryption-found-key-is-gnupgs = Außer GnuPG lesen nur wenige Apps den gefundenen Schlüssel für { $email }, daher bleibt Ihr bisheriger.

encryption-from-autocrypt = Von Autocrypt

encryption-reset-autocrypt = Autocrypt zurücksetzen

encryption-reset-autocrypt-for = Autocrypt für jemanden zurücksetzen

encryption-reset-autocrypt-caption = Vergisst, was die Autocrypt-Header in den E-Mails einer Person Picacho mitgeteilt haben: ob sie verschlüsselte E-Mails bevorzugt und einen Schlüssel, den nur Autocrypt geliefert hat. Schlüssel, die Sie importiert, auf ihrer Domain oder einem Schlüsselserver gefunden oder geprüft haben, bleiben. Ihre nächste Nachricht beginnt von vorne.

encryption-enter-an-email-address-to-reset = Geben Sie die E-Mail-Adresse ein, deren Autocrypt-Zustand zurückgesetzt werden soll.

encryption-autocrypt-reset = Autocrypt für { $email } zurückgesetzt

encryption-autocrypt-nothing-to-reset = Autocrypt hatte nichts über { $email } gelernt
