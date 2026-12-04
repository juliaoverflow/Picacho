# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

forwarding-description = Beschreibung

forwarding-display-name = Anzeigename

forwarding-the-name-recipients-see-like-jane = Der Name, den Empfänger sehen, z. B. Erika Mustermann

forwarding-unknown-contact = Unbekannter Kontakt

forwarding-last-written = Zuletzt geschrieben { $date }

forwarding-received = Empfangen

forwarding-sent = Gesendet

forwarding-d-total = { $what } { $recent } ({ $contact_recent_days } T.) · { $total }{ $partial ->
        [yes] +
       *[no] {""}
    } insgesamt

forwarding-cancel = Abbrechen

forwarding-forwarding = Weiterleitung

forwarding-add-service = Dienst hinzufügen

forwarding-add-a-service = Einen Dienst hinzufügen

forwarding-api-key = API-Schlüssel

forwarding-proton-account = Proton-Konto

forwarding-proton-pass-extra-password = Zusätzliches Proton-Pass-Passwort

forwarding-proton-password = Proton-Passwort

forwarding-sign-in-to-proton-pass-to-manage = Proton hat die Proton-Pass-Sitzung beendet. Melden Sie sich erneut bei Proton Pass an, um diese Aliasse zu verwalten.

forwarding-proton-ended-the-pass-session-sign-in = Proton speichert diese Aliasse in Proton Pass, das sich eigenständig anmeldet. Melden Sie sich mit dem Proton-Passwort des Kontos an.

forwarding-sign-in = Anmelden …

forwarding-sign-in-to-proton-pass-again = Bei Proton Pass anmelden …

forwarding-signed-in-to-proton-pass = Bei Proton Pass angemeldet

forwarding-proton-pass-signs-in-on-its-own = Proton Pass, wo Proton diese Aliasse speichert, meldet sich eigenständig an: Proton gibt der E-Mail-Anmeldung keinen Zugriff darauf. Nur die Pass-Sitzung wird gespeichert, im Schlüsselbund des Systems; das Passwort nicht.

forwarding-only-if-you-protect-proton-pass = Nur wenn Sie Proton Pass mit einem zusätzlichen Passwort schützen. Es wird wie API-Schlüssel im Schlüsselbund des Systems gespeichert.

forwarding-no-proton-account = Hier ist kein Proton-Konto direkt angemeldet, oder die Aliasse aller Konten sind bereits aufgeführt. Fügen Sie zuerst ein Proton-Konto hinzu (nicht über Proton Mail Bridge).

forwarding-open = Öffnen

forwarding-server = Server

forwarding-only-for-a-self-hosted-server = Nur für einen selbst gehosteten Server. Leer verwendet { $default_server }.

forwarding-connecting = Verbindung wird hergestellt …

forwarding-loading-proton-addresses = Ihre Proton-Adressen und -Aliasse werden geladen …

forwarding-connect = Verbinden

forwarding-alias = { $count ->
        [one] { $count } Alias
       *[other] { $count } Aliasse
    }

forwarding-to = an { $email }

forwarding-to-any-mailbox = an ein beliebiges Postfach

forwarding-more = Mehr

forwarding-remove-its-aliases-keep-working-picacho = { $label } entfernen? Seine Aliasse funktionieren weiter; Picacho verwaltet sie nicht mehr.

forwarding-remove = Entfernen

forwarding-a-removed-mailbox = ein entferntes Postfach

forwarding-any-mailbox = Beliebiges Postfach

forwarding-where-the-aliases-mail-arrives-any = Wo die E-Mails der Aliasse ankommen. „Beliebiges Postfach“ sucht in allen Konten.

forwarding-send-as-an-alias-by-choosing = Senden Sie als Alias, indem Sie ihn unter „Von“ wählen. Er wird von { $mailbox } gesendet, das ein bestätigtes Postfach bei { $label } sein muss.

forwarding-only-relays-replies-to-mail-it = { $label } leitet nur Antworten auf weitergeleitete E-Mails weiter; neue Nachrichten können nicht als Alias gesendet werden.

forwarding-forwards-to = Leitet weiter an

forwarding-new-alias = Neuer Alias

forwarding-no-mailbox-here-receives-its-aliases = Noch empfängt kein Postfach hier seine Aliasse; wählen Sie eines unter „Leitet weiter an“.

forwarding-cant-write-as-new-mail-and = { $aliases } kann nicht als { $count ->
        [one] sich selbst
       *[other] sich selbst
    } schreiben: Neue E-Mails und Antworten werden als Alias gesendet, und der verwendete Alias wird überall dort angezeigt, wo seine Adresse stand, in empfangenen und gesendeten E-Mails.

forwarding-send-only-as-aliases = Nur als Aliasse senden

forwarding-no-aliases-yet = Noch keine Aliasse.

forwarding-no-alias-matches = Kein Alias passt.

forwarding-of-aliases = { $count ->
        [one] { $first }–{ $end } von { $count } Alias
       *[other] { $first }–{ $end } von { $count } Aliassen
    }

forwarding-first = « Erste

forwarding-previous = ‹ Zurück

forwarding-page-of = Seite { $page } von { $pages } · { $label }

forwarding-next = Weiter ›

forwarding-last = Letzte »

forwarding-a-prefix = ein Präfix ({ $to_lowercase })

forwarding-a-random-prefix = ein zufälliges Präfix

forwarding-creates = Erstellt { $prefix }{ $suffix }

forwarding-creates-with = Erstellt { $random } mit { $suffix }

forwarding-creates-with-this-domain-only-takes = Erstellt { $random } mit { $suffix }. Diese Domain akzeptiert nur zufällige Aliasse.

forwarding-loading-domains = Domains werden geladen …

forwarding-default-domain = Standarddomain

forwarding-wont-make-more-aliases-on-this = { $label } erstellt mit diesem Tarif keine weiteren Aliasse.

forwarding-couldnt-list-domains-new-aliases-use = Domains konnten nicht aufgelistet werden: { $e }. Neue Aliasse verwenden die Standarddomain.

forwarding-try-again = Erneut versuchen

forwarding-new-alias-2 = Neuer Alias

forwarding-forwards-to-2 = Leitet weiter an { $email }

forwarding-random-prefix = Zufälliges Präfix

forwarding-creating = Wird erstellt …

forwarding-create = Erstellen

forwarding-forward-mail-sent-to-this-alias = An diesen Alias gesendete E-Mails weiterleiten

forwarding-off = Aus

forwarding-own-account = Eigenes Konto

forwarding-save = Speichern

forwarding-delete-mail-sent-to-it-will = { $email } löschen? An diese Adresse gesendete E-Mails werden abgelehnt.

forwarding-delete = Löschen

forwarding-reverse-aliases = Umkehr-Aliasse

forwarding-refresh = Aktualisieren

forwarding-writing-to-one-of-these-from = Wenn Sie aus Ihrem Postfach an einen davon schreiben, wird als Alias gesendet. Sie sind hier teilweise verborgen; kopieren Sie einen, um ihn zu verwenden.

forwarding-loading = Wird geladen …

forwarding-adding = Wird hinzugefügt …

forwarding-add = Hinzufügen

forwarding-delete-the-contact-its-reverse-alias = Kontakt { $title } löschen? Sein Umkehr-Alias funktioniert dann nicht mehr.

forwarding-none-yet-simplelogin-makes-one-for = Noch keine. { $label } erstellt einen für jede Person, die an diesen Alias schreibt oder der Sie von ihm aus schreiben; fügen Sie oben einen hinzu, um jemand Neuem zu schreiben.

forwarding-no-contact-matches = Kein Kontakt passt.

forwarding-of-contacts = { $total_shown ->
        [one] { $first }–{ $end } von { $total_shown } Kontakt
       *[other] { $first }–{ $end } von { $total_shown } Kontakten
    }

forwarding-blocked = Blockiert

forwarding-copy-reverse-alias = Umkehr-Alias kopieren

forwarding-copy-reverse-alias-2 = Umkehr-Alias kopieren

forwarding-unblock-contact = Kontakt entsperren

forwarding-block-contact = Kontakt blockieren

forwarding-delete-contact = Kontakt löschen …

forwarding-contact-deleted = Kontakt gelöscht

forwarding-enter-the-address-you-want-to = Geben Sie die Adresse ein, an die Sie schreiben möchten.

forwarding-reverse-alias-for-ready-copied = Umkehr-Alias für { $contact } bereit · kopiert

forwarding-default-recipient = Standardempfänger

forwarding-an-alias-needs-at-least-one = Ein Alias braucht mindestens ein Postfach.

forwarding-refresh-aliases = Aliasse aktualisieren

forwarding-remove-service = Dienst entfernen …

forwarding-copy-address = Adresse kopieren

forwarding-add-description = Beschreibung hinzufügen …

forwarding-edit-description = Beschreibung bearbeiten …

forwarding-set-display-name = Anzeigenamen festlegen …

forwarding-edit-display-name = Anzeigenamen bearbeiten …

forwarding-unpin = Lösen

forwarding-pin = Anheften

forwarding-encrypt-with-pgp = Mit PGP verschlüsseln

forwarding-hide-reverse-aliases = Umkehr-Aliasse ausblenden

forwarding-show-reverse-aliases = Umkehr-Aliasse anzeigen

forwarding-show-in-its-mailbox = In seinem Postfach anzeigen

forwarding-show-as-its-own-account = Als eigenes Konto anzeigen

forwarding-delete-alias = Alias löschen …

forwarding-delete-address = Adresse löschen …

forwarding-the-mailbox-you-write-from = das Postfach, aus dem Sie schreiben
