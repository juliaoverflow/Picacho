# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

sync-auth-dns-isnt-available = DNS ist nicht verfügbar

sync-auth-dns-didnt-answer-in-time = DNS hat nicht rechtzeitig geantwortet

sync-auth-s-mail-servers-dns-records-fail = Die DNS-Einträge der Mailserver von { $domain } bestehen die DNSSEC-Prüfung nicht

sync-auth-s-dane-records-fail-dnssec-validation = Die DANE-Einträge von { $host } bestehen die DNSSEC-Prüfung nicht, daher können E-Mails an { $domain } nicht sicher zugestellt werden

sync-auth-not-an-address = Keine Adresse

sync-caldav-the-calendar-server-didnt-list-your = Der Kalenderserver hat Ihre Aufgaben nicht aufgelistet.

sync-caldav-the-server-couldnt-say-when-free = Der Server konnte nicht sagen, wann { $people } Zeit { $count ->
        [one] hat
       *[other] haben
    }.

sync-caldav-the-servers-answer-couldnt-be-read = Die Antwort des Servers konnte nicht gelesen werden.

sync-caldav-the-time-asked-about-ends-before = Die angefragte Zeit endet, bevor sie beginnt.

sync-caldav-this-calendar-takes-at-most-guests = Dieser Kalender nimmt höchstens { $most } Gäste pro Termin an.

sync-caldav-this-calendar-doesnt-take-events-at = Dieser Kalender nimmt an diesem Datum keine Termine an.

sync-caldav-this-calendar-takes-at-most-repeats = Dieser Kalender nimmt höchstens { $most } Wiederholungen eines Termins an. Geben Sie den Wiederholungen ein Ende.

sync-caldav-the-event-has-no-identifier = Der Termin hat keine Kennung.

sync-caldav-this-event-is-too-large-for = Dieser Termin ist zu groß für den Kalender (höchstens { $kilobytes } KB). Kürzen Sie seine Notizen oder entfernen Sie Gäste.

sync-caldav-give-the-calendar-a-name = Geben Sie dem Kalender einen Namen.

sync-caldav-save-the-event-before-attaching-files = Speichern Sie den Termin, bevor Sie Dateien anhängen.

sync-caldav-this-calendar-server-cant-keep-attachments = Dieser Kalenderserver kann keine Anhänge speichern.

sync-caldav-this-event-has-as-many-attachments = Dieser Termin hat so viele Anhänge, wie der Server erlaubt ({ $most }).

sync-caldav-this-attachment-isnt-kept-by-the = Dieser Anhang wird nicht vom Kalenderserver gespeichert.

sync-caldav-this-event-has-no-resource-name = Dieser Termin hat keinen Ressourcennamen.

sync-caldav-this-calendar-server-cant-show-one-event = Dieser Kalenderserver kann einen Termin nicht in mehreren Kalendern anzeigen.

sync-caldav-this-file-is-too-large-to-mb = Diese Datei ist zu groß, um sie an diesen Termin anzuhängen (höchstens { $megabytes } MB).

sync-caldav-this-file-is-too-large-to-kb = Diese Datei ist zu groß, um sie an diesen Termin anzuhängen (höchstens { $kilobytes } KB).

sync-carddav-write-something-to-look-for = Geben Sie einen Suchbegriff ein.

sync-carddav-no-resource-name = Dieser Kontakt hat auf dem Server keinen Namen, über den er sich verschieben lässt.

sync-carddav-give-the-address-book-a-name = Geben Sie dem Adressbuch einen Namen.

sync-carddav-no-address-book-on-the-server = Kein Adressbuch auf dem Server kann neue Kontakte aufnehmen.

sync-carddav-this-contact-is-too-large-for = Dieser Kontakt ist zu groß für das Adressbuch (höchstens { $kilobytes } KB). Verwenden Sie ein kleineres Foto.

sync-dav-the-servers-answer-couldnt-be-read = Die Antwort des Servers konnte nicht gelesen werden.

sync-dav-couldnt-reach = { $host } war nicht erreichbar

sync-dav-the-server-is-out-of-storage = Der Server hat keinen Speicherplatz mehr für Ihr Konto. Schaffen Sie dort Platz und versuchen Sie es erneut.

sync-dav-the-server-didnt-accept-the-user = Der Server hat Benutzername und Passwort nicht akzeptiert.

sync-dav-this-was-changed-on-the-server = Dies wurde inzwischen auf dem Server geändert. Lesen Sie es erneut und versuchen Sie es noch einmal.

sync-dav-the-server-sent-picacho-to-an = Der Server hat Picacho zu einer Adresse ohne Verschlüsselung weitergeleitet.

sync-dav-the-server-sent-picacho-to-outside = Der Server hat Picacho zu { $host } weitergeleitet, außerhalb seiner Domain; geben Sie stattdessen diese Adresse ein, falls sie stimmt.

sync-dav-the-server-redirected-too-many-times = Der Server hat zu oft weitergeleitet.

sync-dav-this-server-doesnt-say-where-your = Dieser Server gibt nicht an, wohin Ihre Sammlungen kommen.

sync-dav-this-server-cant-say-when-people = Dieser Server kann nicht sagen, wann Personen Zeit haben (kein Scheduling-Postausgang).

sync-dav-the-server-refused = Der Server hat { $properties } abgelehnt.

sync-dav-the-server-didnt-say-the-saved = Der Server hat das ETag der gespeicherten Version nicht angegeben.

sync-dav-the-server-didnt-accept-the-new = Der Server hat den neuen Namen oder die neue Farbe nicht akzeptiert.

sync-dav-this-server-has-no-scheduling-inbox = Dieser Server hat keinen Scheduling-Posteingang.

sync-dav-the-server-has-no-room-for = Der Server hat keinen Platz für diesen Anhang.

sync-dav-the-server-didnt-change-the-attachment = Der Server hat den Anhang nicht geändert ({ $status }).

sync-dav-a-copy-or-move-stays-on = Kopieren oder Verschieben bleibt auf einem Server.

sync-dav-the-server-didnt-all-of-it = { $action ->
        [copy] Der Server hat nicht alles kopiert.
       *[move] Der Server hat nicht alles verschoben.
    }

sync-dav-the-server-didnt-say-the-locks = Der Server hat das Token der Sperre nicht angegeben.

sync-dav-someone-else-is-editing-this-on = Jemand anderes bearbeitet dies auf dem Server. Versuchen Sie es erneut, wenn diese Person fertig ist.

sync-dav-the-servers-answer-is-too-large = Die Antwort des Servers ist zu groß.

sync-dav-the-servers-changes-came-without-a = Die Änderungen des Servers kamen ohne Sync-Token.

sync-dav-enter-the-servers-address = Geben Sie die Adresse des Servers ein.

sync-dav-the-servers-address-isnt-valid = Die Adresse des Servers ist ungültig.

sync-dav-the-servers-address-must-start-with = Die Adresse des Servers muss mit https:// beginnen.

sync-dav-this-server-doesnt-list-any-for = Dieser Server listet keine für Ihr Konto auf.

sync-dav-nothing-was-found-on-the-server = Auf dem Server wurde für Ihr Konto nichts gefunden.

sync-dav-the-server-no-longer-knows-what = Der Server weiß nicht mehr, was sich seit der letzten Synchronisierung geändert hat.

sync-dav-the-server = der Server

sync-dav-another-server = ein anderer Server

sync-dav-this-file-is-larger-than-the = Diese Datei ist größer, als der Kalenderserver annimmt.

sync-dav-this-event-has-as-many-attachments = Dieser Termin hat so viele Anhänge, wie der Server erlaubt.

sync-dav-that-attachment-is-no-longer-on = Dieser Anhang ist nicht mehr am Termin. Lesen Sie ihn erneut.

sync-dav-that-occurrence-isnt-part-of-the = Dieses Vorkommen gehört nicht zum Termin.

sync-dav-the-calendar-server-refused-the-attachment = Der Kalenderserver hat den Anhang abgelehnt.

sync-dav-the-server-doesnt-allow-this-change = Der Server erlaubt diese Änderung nicht.

sync-dav-another-address = eine andere Adresse

sync-dav-the-server-has-no-such-item = Der Server hat keinen solchen Eintrag (404).

sync-dav-the-server-answered = Der Server antwortete { $status }.

sync-dav-the-server-is-busy-seconds = Der Server ist beschäftigt; versuchen Sie es in { $seconds ->
        [one] { $seconds } Sekunde
       *[other] { $seconds } Sekunden
    } erneut.

sync-dav-the-server-is-busy-minutes = Der Server ist beschäftigt; versuchen Sie es in { $minutes ->
        [one] { $minutes } Minute
       *[other] { $minutes } Minuten
    } erneut.

sync-dav-the-server-moved-this-to = Der Server hat dies nach { $host } verschoben.

sync-dsn-status = { $action ->
        [failed] { $recipient } konnte nicht zugestellt werden.
        [delayed] { $recipient } ist verzögert; der Server versucht es weiter.
        [delivered] { $recipient } wurde zugestellt.
        [relayed] { $recipient } wurde an einen Server weitergereicht, der keine Zustellung meldet.
        [expanded] { $recipient } wurde zugestellt und an andere Adressen weitergereicht.
        [transferred] { $recipient } wurde an einen anderen Server weitergegeben, der E-Mails verfolgt.
        [opaque] { $recipient } hat diesen Server vielleicht erreicht oder nicht; er sagt es nicht.
       *[other] { $recipient } hat einen unbekannten Status.
    }

sync-dsn-status-why = { $action ->
        [failed] { $recipient } konnte nicht zugestellt werden: { $why }.
       *[delayed] { $recipient } ist verzögert; der Server versucht es weiter: { $why }.
    }

sync-fido-proton-didnt-say-which-security-keys = Proton hat nicht angegeben, welche Sicherheitsschlüssel verwendet werden sollen.

sync-fido-proton-sent-no-challenge = Proton hat keine Challenge gesendet.

sync-fido-proton-didnt-name-itself-for-the = Proton hat sich für den Schlüssel nicht benannt.

sync-fido-proton-asked-for-a-security-key = Proton hat nach einem Sicherheitsschlüssel für { $rp_id } gefragt, was nicht Proton ist.

sync-fido-this-security-key-is-locked-after = Dieser Sicherheitsschlüssel ist nach zu vielen falschen PINs gesperrt. Ziehen Sie ihn ab und stecken Sie ihn wieder ein, oder setzen Sie ihn zurück.

sync-fido-the-security-key-wasnt-touched-in = Der Sicherheitsschlüssel wurde nicht rechtzeitig berührt. Versuchen Sie es erneut.

sync-fido-using-the-security-key-was-cancelled = Die Verwendung des Sicherheitsschlüssels wurde abgebrochen.

sync-fido-picacho-isnt-allowed-to-use-bluetooth = Picacho darf hier keine Bluetooth- oder USB-Sicherheitsschlüssel verwenden. Erlauben Sie es in den Systemeinstellungen und versuchen Sie es erneut.

sync-fido-a-passkey-on-another-device-needs = Ein Passkey auf einem anderen Gerät braucht eingeschaltetes Bluetooth, hier und dort, um zu wissen, dass es in der Nähe ist. Schalten Sie Bluetooth ein (und erlauben Sie Picacho die Verwendung unter Einstellungen → Datenschutz & Sicherheit → Bluetooth), oder verwenden Sie einen Sicherheitsschlüssel.

sync-fido-a-passkey-on-a-phone-needs = Ein Passkey auf einem Telefon braucht Bluetooth auf diesem Computer, um zu wissen, dass das Telefon in der Nähe ist. Schalten Sie Bluetooth ein oder verwenden Sie einen Sicherheitsschlüssel.

sync-fido-that-key-or-passkey-isnt-registered = Dieser Schlüssel oder Passkey ist für dieses Proton-Konto nicht registriert. Verwenden Sie einen anderen oder den Code aus Ihrer Authenticator-App.

sync-fido-the-connection-to-the-security-key = Die Verbindung zum Sicherheitsschlüssel wurde unterbrochen. Lassen Sie ihn an seinem Platz, bis es fertig ist, und versuchen Sie es erneut.

sync-fido-the-security-key-or-passkey-didnt = Der Sicherheitsschlüssel oder Passkey hat nicht funktioniert ({ $error }).

sync-fido-windows-hello-isnt-available-on-this = Windows Hello ist in dieser Version von Windows nicht verfügbar.

sync-fido-that-security-key-couldnt-be-used = Dieser Sicherheitsschlüssel konnte nicht verwendet werden. Lassen Sie ihn an seinem Platz, bis es fertig ist, oder versuchen Sie einen anderen.

sync-fido-no-security-key-was-found-plug = Es wurde kein Sicherheitsschlüssel gefunden. Stecken Sie einen ein und versuchen Sie es erneut.

sync-fido-flatpak-cant-see-security-keys = Es wurde kein Sicherheitsschlüssel gefunden: Dieses Flatpak sieht USB-Sicherheitsschlüssel nur, wenn Sie ihm Zugriff auf Ihre Geräte geben. Führen Sie `flatpak override --user --device=all tech.pinal.picacho` aus, starten Sie Picacho neu und versuchen Sie es erneut.

sync-fido-sign-in-cancelled = Anmeldung abgebrochen.

sync-fido-your-phone-didnt-connect-in-time = Ihr Telefon hat sich nicht rechtzeitig verbunden. Versuchen Sie es erneut, mit Bluetooth auf beiden Geräten.

sync-fido-proton-named-itself-oddly-for-the = Proton hat sich für den Schlüssel seltsam benannt.

sync-fido-windows-hello-stopped-unexpectedly = Windows Hello wurde unerwartet beendet ({ $error }).

sync-fido-that-security-key-couldnt-be-used-2 = Dieser Sicherheitsschlüssel konnte nicht verwendet werden. Halten Sie ihn an seinem Platz, bis es fertig ist, oder versuchen Sie einen anderen.

sync-fido-use-a-security-key = Sicherheitsschlüssel verwenden

sync-fido-use-a-passkey = Passkey verwenden

sync-fido-use-a-passkey-on-another-device = Passkey auf einem anderen Gerät verwenden

sync-fido-use-a-passkey-on-your-phone = Passkey auf Ihrem Telefon verwenden

sync-fido-use-a-passkey-or-security-key = Passkey oder Sicherheitsschlüssel verwenden

sync-fido-connecting-to-your-phone = Verbindung mit Ihrem Telefon wird hergestellt …

sync-fido-confirm-the-sign-in-on-your = Bestätigen Sie die Anmeldung auf Ihrem Telefon.

sync-fido-talking-to-your-phone = Kommunikation mit Ihrem Telefon …

sync-fido-that-pin-isnt-right-enter-your = Diese PIN stimmt nicht. Geben Sie die PIN Ihres Sicherheitsschlüssels ein.

sync-fido-this-security-key-has-a-pin = Dieser Sicherheitsschlüssel hat eine PIN. Geben Sie sie ein, um den Schlüssel zu verwenden.

sync-fido-that-pin-isnt-the-right-length = Diese PIN hat nicht die richtige Länge. Geben Sie die PIN Ihres Sicherheitsschlüssels ein.

sync-fido-plug-in-your-security-key-or = Stecken Sie Ihren Sicherheitsschlüssel ein, oder schalten Sie NFC ein, um ihn an Ihr Telefon zu halten …

sync-fido-plug-in-your-security-key = Stecken Sie Ihren Sicherheitsschlüssel ein …

sync-fido-keep-holding-your-security-key = Halten Sie Ihren Sicherheitsschlüssel weiter …

sync-fido-that-security-key-couldnt-be-used-3 = Dieser Sicherheitsschlüssel konnte nicht verwendet werden.

sync-fido-the-security-key-didnt-sign-in = Der Sicherheitsschlüssel hat nicht angemeldet.

sync-forwarding-enter-the-servers-address-like-https = Geben Sie die Adresse des Servers ein, z. B. https://…

sync-forwarding-the-server-must-use-https = Der Server muss https:// verwenden.

sync-forwarding-enter-an-api-key = Geben Sie einen API-Schlüssel ein.

sync-forwarding-the-api-key-has-a-line = Der API-Schlüssel enthält einen Zeilenumbruch.

sync-forwarding-could-not-reach = { $label } war nicht erreichbar

sync-forwarding-did-not-accept-the-api-key = { $label } hat den API-Schlüssel nicht akzeptiert. Prüfen Sie ihn und versuchen Sie es erneut.

sync-forwarding-answered = { $label } antwortete { $status }{ $detail }

sync-forwarding-sent-a-reply-picacho-cant-read = { $label } hat eine Antwort gesendet, die Picacho nicht lesen kann

sync-forwarding-firefox-relay-sent-an-unexpected-reply = Firefox Relay hat eine unerwartete Antwort gesendet

sync-forwarding-simplelogin-wont-make-more-aliases-on = SimpleLogin erstellt mit diesem Tarif keine weiteren Aliasse.

sync-forwarding-simplelogin-no-longer-offers-that-domain = SimpleLogin bietet diese Domain nicht mehr an. Wählen Sie eine andere.

sync-forwarding-simplelogin-has-no-mailbox-to-forward = SimpleLogin hat kein Postfach, an das der Alias weiterleiten könnte

sync-forwarding-the-new-alias-was-made-but = Der neue Alias wurde erstellt, aber seine Adresse fehlte in der Antwort

sync-forwarding-answered-2 = { $label } antwortete { $status }

sync-forwarding-simplelogin-did-not-change-the-alias = SimpleLogin hat den Alias nicht geändert

sync-forwarding-only-simplelogin-has-reverse-aliases = Nur SimpleLogin hat Umkehr-Aliasse

sync-forwarding-listing-the-reverse-aliases-failed = Das Auflisten der Umkehr-Aliasse ist fehlgeschlagen

sync-forwarding-only-simplelogin-lists-an-aliass-activity = Nur SimpleLogin listet die Aktivität eines Alias auf

sync-forwarding-reading-the-aliass-activity-failed = Die Aktivität des Alias konnte nicht gelesen werden

sync-forwarding-only-simplelogin-contacts-can-be-blocked = Nur SimpleLogin-Kontakte können blockiert werden

sync-forwarding-simplelogin-did-not-say-whether-the = SimpleLogin hat nicht angegeben, ob der Kontakt blockiert ist

sync-forwarding-only-simplelogin-contacts-can-be-deleted = Nur SimpleLogin-Kontakte können gelöscht werden

sync-forwarding-simplelogin-did-not-give-an-address = SimpleLogin hat keine Adresse für den Kontakt geliefert

sync-forwarding-firefox-relay-aliases-have-no-display = Firefox-Relay-Aliasse haben keinen Anzeigenamen

sync-forwarding-firefox-relay-aliases-cant-be-pinned = Firefox-Relay-Aliasse können nicht angeheftet werden

sync-forwarding-an-alias-needs-somewhere-to-forward = Ein Alias braucht ein Weiterleitungsziel.

sync-forwarding-firefox-relay-forwards-to-your-accounts = Firefox Relay leitet an die Adresse Ihres Kontos weiter

sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = Nur SimpleLogin verschlüsselt weitergeleitete E-Mails pro Alias

sync-forwarding-simplelogin-did-not-give-an-address-2 = SimpleLogin hat keine Adresse geliefert, um an { $contact } zu schreiben

sync-gss-kerberos-sign-in-failed-get-a = Kerberos-Anmeldung fehlgeschlagen: { $detail }. Holen Sie sich zuerst ein Ticket für Ihren Realm (kinit oder Anmeldung an Ihrer Domäne) und versuchen Sie es dann erneut.

sync-gss-this-computer-has-no-kerberos-gss = Dieser Computer hat keine Kerberos-Bibliothek (GSS-API){ $detail }. Installieren Sie das Kerberos-Paket Ihres Systems (krb5 oder heimdal).

sync-gss-the-kerberos-library-lacks = Der Kerberos-Bibliothek fehlt { $function }

sync-gss-the-kerberos-library-doesnt-name-host = Die Kerberos-Bibliothek benennt keine hostbasierten Dienste

sync-gss-the-kerberos-library-has-no-host = Die Kerberos-Bibliothek hat keinen Namenstyp für hostbasierte Dienste.

sync-gss-the-kerberos-sign-in-was-already = Die Kerberos-Anmeldung war bereits abgeschlossen.

sync-gss-the-servers-kerberos-answer-was-replayed = Die Kerberos-Antwort des Servers wurde wiederholt oder kam in falscher Reihenfolge; nicht angemeldet.

sync-gss-the-server-didnt-prove-it-is = Der Server hat nicht nachgewiesen, dass er der Dienst ist, der er vorgibt zu sein (keine gegenseitige Kerberos-Authentifizierung); nicht angemeldet.

sync-gss-the-kerberos-sign-in-has-no = Die Kerberos-Anmeldung hat keinen Integritätsschutz; nicht angemeldet.

sync-gss-the-kerberos-sign-in-isnt-complete = Die Kerberos-Anmeldung ist nicht abgeschlossen.

sync-gss-the-servers-kerberos-message-couldnt-be = Die Kerberos-Nachricht des Servers konnte nicht gelesen werden: { $error }

sync-gss-picacho-couldnt-sign-its-kerberos-answer = Picacho konnte seine Kerberos-Antwort nicht signieren: { $error }

sync-gss-the-servers-kerberos-message-couldnt-be-2 = Die Kerberos-Nachricht des Servers konnte nicht gelesen werden (SSPI { $status }).

sync-gss-the-servers-kerberos-message-couldnt-be-3 = Die Kerberos-Nachricht des Servers konnte nicht gelesen werden.

sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = Picacho konnte seine Kerberos-Antwort nicht signieren (SSPI { $status }).

sync-gss-kerberos-sign-in-isnt-available-on = Die Kerberos-Anmeldung ist auf Telefonen und Tablets nicht verfügbar.

sync-gss-windows-has-no-kerberos-credentials-for = Windows hat keine Kerberos-Anmeldeinformationen für Sie (SSPI { $status })

sync-gss-sspi-refused = SSPI hat abgelehnt ({ $status })

sync-ical-this-invitation-has-no-identifier-to = Diese Einladung hat keine Kennung, auf die geantwortet werden kann.

sync-ical-this-invitation-doesnt-say-who-to = Diese Einladung gibt nicht an, wem geantwortet werden soll.

sync-ical-the-time-proposed-ends-before-it = Die vorgeschlagene Zeit endet, bevor sie beginnt.

sync-ical-accepted = Zugesagt

sync-ical-tentatively-accepted = Vorläufig zugesagt

sync-ical-declined = Abgesagt

sync-ical-invitation = Einladung

sync-ical-delegated = Delegiert

sync-ical-completed = Abgeschlossen

sync-ical-in-progress = In Bearbeitung
sync-ical-failed = Gescheitert

sync-ical-join = Teilnehmen
sync-ical-join-meeting = An Besprechung teilnehmen
sync-ical-join-service = { $service } beitreten

sync-ical-where = Wo

sync-ical-categories = Kategorien

sync-ical-privacy = Datenschutz

sync-ical-confidential = Vertraulich

sync-ical-private = Privat

sync-ical-min-before = { $how ->
        [email] E-Mail { $minutes } Min. vorher
        [sound] Ton { $minutes } Min. vorher
       *[other] Andere { $minutes } Min. vorher
    }

sync-ical-min-after = { $how ->
        [email] E-Mail { $minutes } Min. danach
        [sound] Ton { $minutes } Min. danach
       *[other] Andere { $minutes } Min. danach
    }

sync-ical-more-every-min = { $reminder }, { $repeat } weitere alle { $minutes } Min.

sync-ical-reminders = Erinnerungen

sync-ical-all-day = { $date }, ganztägig

sync-ical-every = { $unit ->
        [day] { $interval ->
            [1] Jeden Tag
           *[other] Alle { $interval } Tage
        }
        [week] { $interval ->
            [1] Jede Woche
           *[other] Alle { $interval } Wochen
        }
        [month] { $interval ->
            [1] Jeden Monat
           *[other] Alle { $interval } Monate
        }
       *[year] { $interval ->
            [1] Jedes Jahr
           *[other] Alle { $interval } Jahre
        }
    }

sync-ical-month-name = { $month ->
        [1] Januar
        [2] Februar
        [3] März
        [4] April
        [5] Mai
        [6] Juni
        [7] Juli
        [8] August
        [9] September
        [10] Oktober
        [11] November
       *[12] Dezember
    }

sync-ical-in-months = im { $months }

sync-ical-on-the-nth-kind-of-day = am { $pos ->
        [-1] letzten
        [1] ersten
        [2] zweiten
        [3] dritten
        [4] vierten
       *[other] { $pos }.
    } { $kind ->
        [weekday] Werktag
       *[weekend] Wochenendtag
    }

sync-ical-weekday-name = { $day ->
        [0] Montag
        [1] Dienstag
        [2] Mittwoch
        [3] Donnerstag
        [4] Freitag
        [5] Samstag
       *[6] Sonntag
    }

sync-ical-nth-weekday = { $pos ->
        [0] { $day }
        [-1] letzten { $day }
        [1] ersten { $day }
        [2] zweiten { $day }
        [3] dritten { $day }
        [4] vierten { $day }
       *[other] { $pos }. { $day }
    }

sync-ical-month-day = { $kind ->
        [last] letzten Tag
        [before-end] { $before_end ->
            [one] { $before_end }. Tag vor dem Ende
           *[other] { $before_end }. Tag vor dem Ende
        }
       *[day] { $day }.
    }

sync-ical-on-days = am { $days }

sync-ical-times = { $count ->
        [one] { $count }-mal
       *[other] { $count }-mal
    }

sync-ical-until = bis { $date }

sync-ical-repeat-detail = { $repeat } { $detail }

sync-ical-repeat-end = { $repeat }, { $end }

sync-imap-imap-tls-handshake-failed = IMAP-TLS-Handshake fehlgeschlagen: { $error }

sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } bietet keine Kerberos-Anmeldung an (AUTH=GSSAPI). Schalten Sie Kerberos für dieses Konto aus, um ein Passwort zu verwenden.

sync-imap-offers-no-sign-in-method-picacho = { $host } bietet keine Anmeldemethode an, die Picacho unterstützt.

sync-imap-imap-authentication-failed = IMAP-Authentifizierung fehlgeschlagen
sync-imap-session-cant-send-command = Dieser Befehl kann nicht an den Server gesendet werden.
sync-imap-session-idle-refused = Der Server hat das Warten auf neue E-Mails (IDLE) abgelehnt.
sync-imap-session-cant-send-sign-in = Anmeldename oder Passwort können nicht an diesen Server gesendet werden.
sync-imap-session-sign-in-too-many-steps = Die Anmeldung hat zu viele Schritte gebraucht.

sync-imap-the-server-refused-the-token = Der Server hat das Token abgelehnt ({ $reason })

sync-imap-imap-server-rejected-connection = Der IMAP-Server hat die Verbindung abgelehnt

sync-imap-the-imap-server-refused-capability = Der IMAP-Server hat CAPABILITY abgelehnt

sync-imap-the-imap-servers-reply-is-too = Die Antwort des IMAP-Servers ist zu lang

sync-imap-the-imap-server-closed-the-connection = Der IMAP-Server hat die Verbindung geschlossen

sync-imap-is-no-longer-on-the-server = „{ $name }“ ist nicht mehr auf dem Server.

sync-imap-is-one-of-the-mailboxs-standard = „{ $name }“ ist einer der Standardordner des Postfachs und kann nicht gelöscht werden.

sync-imap-has-folders-inside-it-delete-those = „{ $name }“ enthält Ordner. Löschen Sie diese zuerst.

sync-imap-enter-a-name-for-the-folder = Geben Sie einen Namen für den Ordner ein.

sync-imap-folder-names-cant-contain-line-breaks = Ordnernamen dürfen keine Zeilenumbrüche oder Steuerzeichen enthalten.

sync-imap-folder-names-cant-contain-or = Ordnernamen dürfen * oder % nicht enthalten.

sync-imap-folder-names-cant-contain = Ordnernamen dürfen „{ $delimiter }“ nicht enthalten.

sync-imap-that-folder-name-is-too-long = Dieser Ordnername ist zu lang.

sync-imap-is-the-name-of-a-standard = „{ $label }“ ist der Name eines Standardordners. Wählen Sie einen anderen Namen.

sync-imap-theres-already-a-folder-named-there = Dort gibt es bereits einen Ordner namens „{ $label }“.

sync-imap-is-no-longer-on-the-server-2 = „{ $folder }“ ist nicht mehr auf dem Server.

sync-imap-folders-cant-be-made-inside = In „{ $folder }“ können keine Ordner erstellt werden.

sync-imap-the-server-doesnt-allow-folders-inside = Der Server erlaubt keine Ordner in „{ $folder }“.

sync-imap-is-one-of-the-mailboxs-standard-2 = „{ $folder }“ ist einer der Standardordner des Postfachs und kann nicht umbenannt werden.

sync-imap-all-mail-is-not-a-folder = „Alle E-Mails“ ist kein Ordner auf dem Server.

sync-imap-the-server-has-no-folder = Der Server hat keinen Ordner { $label }.

sync-imap-invalid-imap-starttls-response = Ungültige IMAP-STARTTLS-Antwort

sync-imap-imap-starttls-was-rejected-credentials-were = IMAP STARTTLS wurde abgelehnt; Ihr Passwort wurde nicht gesendet

sync-imap-unexpected-data-following-starttls = Unerwartete Daten nach STARTTLS

sync-imap-rights-are-written-as-letters-rfc = Rechte werden als Buchstaben geschrieben (RFC 4314 §2.1), etwa „lrs“.

sync-imap-enter-a-name-for-the-label = Geben Sie einen Namen für das Label ein.

sync-imap-labels-on-this-server-cant-contain = Labels auf diesem Server dürfen keine Leerzeichen, Akzente oder ( ) {"{"} {"}"} % * " \ ] enthalten. Versuchen Sie „{ $suggestion }“.

sync-imap-is-used-by-mail-apps-themselves = „{ $label }“ wird von E-Mail-Apps selbst verwendet. Wählen Sie einen anderen Namen.

sync-imap-is-one-of-gmails-own-labels = „{ $label }“ ist eines der eigenen Labels von Gmail.

sync-imap-invalid-mailbox-name-from-the-server = Ungültiger Postfachname vom Server

sync-imap-the-server-did-not-supply-a = Der Server hat keine gültige UIDVALIDITY gesendet; die E-Mails hier bleiben erhalten.

sync-imap-invalid-imap-fetch = Ungültiges IMAP FETCH

sync-imap-invalid-imap-response = Ungültige IMAP-Antwort

sync-imap-the-message-is-too-large-for = Die Nachricht ist zu groß für diesen Server.

sync-imap-a-folder-with-that-name-already = Ein Ordner mit diesem Namen existiert bereits.

sync-imap-that-folder-doesnt-exist-on-the = Dieser Ordner existiert nicht mehr auf dem Server.

sync-imap-the-folder-doesnt-exist-on-the = Der Ordner existiert nicht auf dem Server; erstellen Sie ihn zuerst.

sync-imap-this-account-isnt-allowed-to-do = Dieses Konto darf das hier nicht.

sync-imap-someone-or-something-else-is-using = Jemand oder etwas anderes verwendet diesen Ordner gerade; versuchen Sie es gleich noch einmal.

sync-imap-the-server-cant-do-that-its = Der Server kann das nicht (seine Regeln erlauben es nicht).

sync-imap-that-goes-past-one-of-the = Das überschreitet eine der Grenzen des Servers.

sync-imap-some-of-those-messages-were-deleted = Einige dieser Nachrichten wurden inzwischen gelöscht.

sync-imap-the-server-says-that-folder-is = Der Server meldet, dass dieser Ordner beschädigt ist; fragen Sie seinen Administrator.

sync-imap-the-server-failed-try-again-later = Der Server ist fehlgeschlagen; versuchen Sie es später erneut.

sync-imap-the-server-wants-an-encrypted-connection = Der Server verlangt dafür eine verschlüsselte Verbindung.

sync-imap-the-server-asks-you-to-contact = Der Server bittet Sie, seinen Administrator zu kontaktieren.

sync-imap-delete-the-folders-inside-it-first = Löschen Sie zuerst die Ordner darin.

sync-imap-that-folder-can-only-be-read = Dieser Ordner kann nur gelesen, nicht geändert werden.

sync-imap-this-folder-cant-keep-message-numbers = Dieser Ordner kann keine Nachrichtennummern behalten; er wird möglicherweise vollständig neu gelesen.

sync-imap-the-server-cant-search-for-text = Der Server kann nicht nach Text in diesem Alphabet suchen.

sync-imap-ext-the-server-only-accepts-utf-8 = Der Server akzeptiert nur UTF-8-Sitzungen und hat abgelehnt, eine zu aktivieren.

sync-imap-ext-the-server-only-accepts-utf-8-2 = Der Server akzeptiert nur UTF-8-Sitzungen und hat keine aktiviert.

sync-imap-ext-invalid-imap-sequence-set = Ungültige IMAP-Sequenzmenge

sync-imap-ext-invalid-imap-uid-0 = Ungültige IMAP-UID 0

sync-imap-ext-the-servers-search-result-is-too = Das Suchergebnis des Servers ist zu groß

sync-imap-ext-invalid-imap-search = Ungültige IMAP-Suche

sync-imap-ext-invalid-imap-uid-in-search-response = Ungültige IMAP-UID in der Suchantwort

sync-imap-ext-invalid-imap-sort-response = Ungültige IMAP-SORT-Antwort

sync-imap-ext-invalid-imap-thread-response = Ungültige IMAP-THREAD-Antwort

sync-imap-ext-invalid-metadata-entry = Ungültiger METADATA-Eintrag

sync-imap-ext-the-server-didnt-describe-this-messages = Der Server hat die Teile dieser Nachricht nicht beschrieben.

sync-imap-ext-invalid-imap-section = Ungültiger IMAP-Abschnitt

sync-imap-ext-this-part-is-larger-than-picacho = Dieser Teil ist größer, als Picacho herunterlädt ({ $megabytes } MB).

sync-imap-ext-the-message-no-longer-exists-on = Die Nachricht existiert nicht mehr auf dem Server

sync-imap-ext-the-server-named-an-invalid-transfer = Der Server hat eine ungültige Transferkodierung angegeben.

sync-imap-ext-this-connection-cant-send-text-with = Diese Verbindung kann keinen Text mit Akzenten an die Suche des Servers senden.

sync-imap-extra-this-connection-cant-send-this-note = Diese Verbindung kann keine Notiz mit mehreren Zeilen oder mit Akzenten an den Server senden.

sync-jmap-the-jmap-server-sent-picacho-on = Der JMAP-Server hat Picacho ohne https:// an { $target } weitergeleitet, daher wurde dem nicht gefolgt.

sync-jmap-the-jmap-server-sent-picacho-on-2 = Der JMAP-Server hat Picacho an { $target } weitergeleitet; geben Sie stattdessen das als Server ein.

sync-jmap-jmap-failed = { $what ->
        [sign-in] JMAP-Anmeldung fehlgeschlagen
        [download] JMAP-Download fehlgeschlagen
        [upload] JMAP-Upload fehlgeschlagen
        [event-stream] JMAP-Ereignisstrom fehlgeschlagen
       *[request] JMAP-Anfrage fehlgeschlagen
    }

sync-jmap-the-jmap-server-answered = Der JMAP-Server antwortete { $status }: { $detail }

sync-jmap-enter-your-password-or-api-token = Geben Sie Ihr Passwort oder API-Token ein.

sync-jmap-your-sign-in-expired-reconnect-the = Ihre Anmeldung ist abgelaufen. Verbinden Sie das Konto erneut.

sync-jmap-the-jmap-server-redirected-without-saying = Der JMAP-Server hat weitergeleitet, ohne zu sagen, wohin.

sync-jmap-the-jmap-server-didnt-accept-the = Der JMAP-Server hat die Anmeldung nicht akzeptiert. Prüfen Sie das Passwort, oder verwenden Sie ein API-Token, falls der Server eines verlangt.

sync-jmap-doesnt-offer-jmap-no-well-known = { $host } bietet kein JMAP an (kein /.well-known/jmap).

sync-jmap-couldnt-read-the-jmap-servers-session = Die Sitzung des JMAP-Servers konnte nicht gelesen werden.

sync-jmap-the-jmap-servers-session-isnt-json = Die Sitzung des JMAP-Servers ist kein JSON, das Picacho lesen kann.

sync-jmap-the-jmap-server-redirected-too-many = Der JMAP-Server hat zu oft weitergeleitet.

sync-jmap-this-jmap-server-doesnt-offer-mail = Dieser JMAP-Server bietet keine E-Mails an.

sync-jmap-this-jmap-account-has-no-mail = Dieses JMAP-Konto hat keine E-Mails.

sync-jmap-this-shared-mail-account-is-no = Dieses geteilte E-Mail-Konto ist nicht mehr mit Ihnen geteilt.

sync-jmap-the-jmap-session-has-no = Die JMAP-Sitzung hat kein { $key }.

sync-jmap-the-jmap-sessions-isnt-an-address = { $key } der JMAP-Sitzung ist keine Adresse.

sync-jmap-the-jmap-servers-doesnt-use-https = { $key } des JMAP-Servers verwendet kein https://.

sync-jmap-this-jmap-server-takes-only-method = { $max_calls ->
        [one] Dieser JMAP-Server nimmt nur einen Methodenaufruf auf einmal an.
       *[other] Dieser JMAP-Server nimmt nur { $max_calls } Methodenaufrufe auf einmal an.
    }

sync-jmap-this-request-is-larger-than-the = Diese Anfrage ist größer, als der JMAP-Server annimmt (höchstens { $max_request } Byte).

sync-jmap-the-jmap-server-no-longer-accepts = Der JMAP-Server akzeptiert die Anmeldung nicht mehr.

sync-jmap-couldnt-read-the-jmap-servers-reply = Die Antwort des JMAP-Servers konnte nicht gelesen werden.

sync-jmap-the-jmap-servers-reply-isnt-json = Die Antwort des JMAP-Servers ist kein JSON.

sync-jmap-the-jmap-servers-reply-has-no = Die Antwort des JMAP-Servers enthält keine Methodenantworten.

sync-jmap-the-jmap-server-didnt-answer = Der JMAP-Server hat nicht auf { $name } geantwortet.

sync-jmap-the-jmap-servers-mailboxes-arent-in = Die Postfächer des JMAP-Servers liegen nicht in einer Form vor, die Picacho lesen kann.

sync-jmap-this-server-takes-folder-names-of = Dieser Server nimmt Ordnernamen bis zu { $max_size_mailbox_name } Byte an.

sync-jmap-this-server-makes-new-folders-only = Dieser Server erstellt neue Ordner nur innerhalb anderer.

sync-jmap-you-may-not-make-folders-inside = Sie dürfen in „{ $name }“ keine Ordner erstellen.

sync-jmap-this-server-takes-folders-only-deep = Dieser Server nimmt Ordner nur bis zu { $most } Ebenen tief an.

sync-jmap-the-server-didnt-make-the-folder = Der Server hat den Ordner nicht erstellt: { $error }

sync-jmap-the-server-didnt-say-which-folder = Der Server hat nicht angegeben, welchen Ordner er erstellt hat.

sync-jmap-you-may-not-the-folder = { $what ->
        [rename] Sie dürfen den Ordner „{ $name }“ nicht umbenennen.
        [move] Sie dürfen den Ordner „{ $name }“ nicht verschieben.
       *[subscribe] Sie dürfen den Ordner „{ $name }“ nicht abonnieren.
    }

sync-jmap-the-server-didnt-the-folder = { $what ->
        [rename] Der Server hat den Ordner nicht umbenannt: { $error }
        [move] Der Server hat den Ordner nicht verschoben: { $error }
       *[subscribe] Der Server hat den Ordner nicht abonniert: { $error }
    }

sync-jmap-you-may-not-delete-the-folder = Sie dürfen den Ordner „{ $name }“ nicht löschen.

sync-jmap-the-folder-still-has-mail-in = Der Ordner enthält noch E-Mails. Verschieben oder löschen Sie zuerst seine E-Mails.

sync-jmap-the-folder-has-folders-inside-it = Der Ordner enthält Ordner. Löschen Sie diese zuerst.

sync-jmap-the-server-didnt-delete-the-folder = Der Server hat den Ordner nicht gelöscht: { $error }

sync-jmap-the-jmap-server-didnt-answer-the = Der JMAP-Server hat die Abfrage nicht beantwortet.

sync-jmap-the-jmap-servers-messages-arent-in = Die Nachrichten des JMAP-Servers liegen nicht in einer Form vor, die Picacho lesen kann.

sync-jmap-you-may-not-put-messages-in = Sie dürfen keine Nachrichten in den Ordner „{ $name }“ legen.

sync-jmap-the-server-didnt-change = Der Server hat { $count ->
        [one] { $count } Nachricht
       *[other] { $count } Nachrichten
    } nicht geändert: { $reasons }

sync-jmap-the-server-didnt-delete = Der Server hat { $count ->
        [one] { $count } Nachricht
       *[other] { $count } Nachrichten
    } nicht gelöscht: { $reasons }

sync-jmap-message-no-longer-exists-on-the = Die Nachricht existiert nicht mehr auf dem Server

sync-jmap-message-exceeds-the-download-limit = Die Nachricht überschreitet das Download-Limit.

sync-jmap-jmap-download-failed = JMAP-Download fehlgeschlagen

sync-jmap-the-jmap-download-address-isnt-an = Die JMAP-Download-Adresse ist keine Adresse.

sync-jmap-the-jmap-server-redirected-the-download = Der JMAP-Server hat den Download weitergeleitet, ohne zu sagen, wohin.

sync-jmap-the-jmap-server-redirected-the-download-2 = Der JMAP-Server hat den Download an eine Adresse weitergeleitet, die nicht https:// ist.

sync-jmap-the-jmap-server-redirected-the-download-3 = Der JMAP-Server hat den Download zu oft weitergeleitet.

sync-jmap-the-message-is-larger-than-the = Die Nachricht ist größer, als der Server annimmt.

sync-jmap-couldnt-read-the-jmap-servers-answer = Die Antwort des JMAP-Servers auf den Upload konnte nicht gelesen werden.

sync-jmap-the-jmap-uploads-reply-isnt-json = Die Antwort auf den JMAP-Upload ist kein JSON.

sync-jmap-the-jmap-server-didnt-say-where = Der JMAP-Server hat nicht angegeben, wohin der Upload ging.

sync-jmap-this-server-keeps-a-message-in = { $most ->
        [one] Dieser Server bewahrt eine Nachricht in höchstens { $most } Ordner auf.
       *[other] Dieser Server bewahrt eine Nachricht in höchstens { $most } Ordnern auf.
    }

sync-jmap-the-attachments-are-larger-than-this = Die Anhänge sind größer, als dieser Server sendet (höchstens { $megabytes } MB).

sync-jmap-this-jmap-server-doesnt-send-mail = Dieser JMAP-Server sendet keine E-Mails.

sync-jmap-the-jmap-servers-identities-arent-in = Die Identitäten des JMAP-Servers liegen nicht in einer Form vor, die Picacho lesen kann.

sync-jmap-this-jmap-server-cant-promise-this = Dieser JMAP-Server kann nicht zusichern, dass diese Nachricht durchgehend verschlüsselt bleibt (er bietet kein REQUIRETLS an), daher wurde sie nicht gesendet. Schalten Sie „Verschlüsselung bei der Übertragung verlangen“ aus (Einstellungen → Senden), um sie trotzdem zu senden.

sync-jmap-this-jmap-server-cant-hold-a = Dieser JMAP-Server kann eine Nachricht nicht so lange vor dem Senden zurückhalten.

sync-jmap-the-time-to-send-is-out = Der Versandzeitpunkt liegt außerhalb des zulässigen Bereichs.

sync-jmap-the-account-has-neither-a-drafts = Das Konto hat weder einen Entwürfe- noch einen Gesendet-Ordner, aus dem gesendet werden kann.

sync-jmap-the-jmap-server-didnt-answer-the-2 = Der JMAP-Server hat auf das Senden nicht geantwortet.

sync-jmap-the-server-didnt-send-the-message = Der Server hat die Nachricht nicht gesendet.

sync-jmap-the-server-didnt-send-the-message-2 = Der Server hat die Nachricht nicht gesendet: { $error }

sync-jmap-the-server-didnt-say-whether-it = Der Server hat nicht angegeben, ob er die Nachricht gesendet hat.

sync-jmap-the-server-kept-its-record-of = Der Server hat seinen Versandeintrag behalten: { $error }

sync-jmap-the-server-couldnt-take-the-message = Der Server konnte die Nachricht nicht zurücknehmen: { $error }

sync-jmap-the-server-didnt-change-the-sending = Der Server hat die Absendeadresse nicht geändert: { $error }

sync-jmap-the-server-doesnt-let-this-account = Der Server lässt dieses Konto nicht als { $email } senden.

sync-jmap-the-server-didnt-add-the-sending = Der Server hat die Absendeadresse nicht hinzugefügt: { $error }

sync-jmap-the-server-didnt-say-which-sending = Der Server hat nicht angegeben, welche Absendeadresse er hinzugefügt hat.

sync-jmap-the-server-didnt-remove-the-sending = Der Server hat die Absendeadresse nicht entfernt: { $error }

sync-jmap-the-jmap-servers-reading-of-the = Die Auswertung der Nachricht durch den JMAP-Server liegt nicht in einer Form vor, die Picacho lesen kann.

sync-jmap-the-server-didnt-take-the-data = Der Server hat die Daten nicht angenommen: { $error }

sync-jmap-the-server-didnt-say-where-it = Der Server hat nicht angegeben, wo er die Daten gespeichert hat.

sync-jmap-the-servers-data-isnt-base64 = Die Daten des Servers sind kein Base64.

sync-jmap-the-servers-data-doesnt-match-its = Die Daten des Servers passen nicht zu ihrem Digest; sie wurden unterwegs verändert.

sync-jmap-this-jmap-server-cant-send-read = Dieser JMAP-Server kann keine Lesebestätigungen senden.

sync-jmap-the-server-didnt-send-the-read = Der Server hat die Lesebestätigung nicht gesendet: { $error }

sync-jmap-the-jmap-servers-away-reply-isnt = Die Abwesenheitsnotiz des JMAP-Servers liegt nicht in einer Form vor, die Picacho lesen kann.

sync-jmap-this-jmap-server-doesnt-offer-an = Dieser JMAP-Server bietet keine automatische Antwort bei Abwesenheit an.

sync-jmap-the-server-didnt-save-the-away = Der Server hat die Abwesenheitsnotiz nicht gespeichert: { $error }

sync-jmap-this-jmap-server-doesnt-push-changes = Dieser JMAP-Server sendet keine Änderungen per Push.

sync-jmap-the-jmap-event-stream-answered = Der JMAP-Ereignisstrom antwortete { $status }.

sync-jmap-the-jmap-event-stream-sent-more = Der JMAP-Ereignisstrom hat mehr gesendet, als ein Ereignis sein kann.

sync-jmap-this-jmap-server-doesnt-offer-server = Dieser JMAP-Server bietet keine Serverfilter an (JMAP for Sieve Scripts).

sync-jmap-the-jmap-servers-filter-scripts-arent = Die Filterskripte des JMAP-Servers liegen nicht in einer Form vor, die Picacho lesen kann.

sync-jmap-these-filters-are-larger-than-the = Diese Filter sind größer, als der Server speichert (höchstens { $most } Byte). Entfernen Sie einige Regeln.

sync-jmap-this-server-takes-filter-names-of = Dieser Server nimmt Filternamen bis zu { $most } Byte an.

sync-jmap-the-filter-server-rejected-the-filters = Der Filterserver hat die Filter abgelehnt: { $error }

sync-jmap-the-server-keeps-at-most-filter = Der Server speichert höchstens { $most } Filterskripte und hat bereits so viele. Entfernen Sie zuerst eines.

sync-jmap-the-server-didnt-save-the-filters = Der Server hat die Filter nicht gespeichert: { $error }

sync-jmap-the-server-didnt-take-the-message = Der Server hat die Nachricht nicht angenommen: { $error }

sync-jmap-the-server-didnt-say-where-the = Der Server hat nicht angegeben, wohin die Nachricht ging.

sync-jmap-the-jmap-server-didnt-answer-2 = Der JMAP-Server hat nicht auf { $method } geantwortet.

sync-jmap-another-server = ein anderer Server

sync-jmap-couldnt-reach-the-jmap-server = Der JMAP-Server war nicht erreichbar: { $error }

sync-jmap-the-server-didnt-copy-message = Der Server hat die Nachricht { $id } nicht kopiert: { $error }

sync-jmap-the-jmap-event-stream-went-silent = Der JMAP-Ereignisstrom ist verstummt.

sync-jmap-the-jmap-server-is-limiting-requests = Der JMAP-Server begrenzt Anfragen ({ $status }); die Synchronisierung im Hintergrund wartet eine Weile.

sync-jmap-the-jmap-server-refused-the-request = Der JMAP-Server hat die Anfrage abgelehnt

sync-jmap-the-jmap-server-refused-method = Der JMAP-Server hat { $method } abgelehnt

sync-jmap-this-account-is-shared-with-you = Dieses Konto ist schreibgeschützt mit Ihnen geteilt und kann daher nicht geändert werden ({ $method }).

sync-jmap-the-jmap-server-cant-say-what = Der JMAP-Server kann nicht sagen, was sich geändert hat ({ $method }), daher wird alles neu gelesen.

sync-jscal-this-jmap-server-has-no-calendars = Dieser JMAP-Server hat keine Kalender.

sync-jscal-this-jmap-server-doesnt-keep-those = Dieser JMAP-Server speichert diese nicht.

sync-jscal-only-calendars-and-address-books-are = Nur Kalender, Aufgabenlisten und Adressbücher werden auf diese Weise geteilt.

sync-jscal-the-server-didnt-share-it = Der Server hat es nicht geteilt: { $error }

sync-jscal-this-jmap-server-has-no-directory = Dieser JMAP-Server hat kein Personenverzeichnis.

sync-jscal-this-jmap-server-doesnt-share = Dieser JMAP-Server teilt keine Kalender, Aufgabenlisten oder Adressbücher: Er hat kein Personenverzeichnis.

sync-jscal-not-an-id-the-server-gave = Das ist keine ID, die dieser Server vergeben hat.

sync-jscal-address-books-have-no-free-busy = Adressbücher werden zum Lesen oder zum Lesen und Schreiben geteilt; Frei/Gebucht gehört zu einem Kalender.

sync-jscal-the-server-no-longer-has-it = Der Server hat es nicht mehr. Lesen Sie Ihre Kalender oder Adressbücher erneut.

sync-jscal-its-yours-already = Es gehört bereits Ihnen: Teilen Sie es mit jemand anderem.

sync-jscal-the-server-didnt-change-the-event = Der Server hat den Termin nicht geändert: { $error }

sync-jscal-the-server-didnt-add-the-event = Der Server hat den Termin nicht hinzugefügt: { $error }

sync-jscal-the-server-didnt-say-which-event = Der Server hat nicht angegeben, welchen Termin er hinzugefügt hat.

sync-jscal-the-server-didnt-remove-the-event = Der Server hat den Termin nicht entfernt.

sync-jscal-the-server-didnt-make-the-calendar = Der Server hat den Kalender nicht erstellt: { $error }

sync-jscal-no-calendar-id = Keine Kalender-ID.

sync-jscal-this-jmap-server-has-no-contacts = Dieser JMAP-Server hat keine Kontakte.

sync-jscal-the-server-didnt-change-the-contact = Der Server hat den Kontakt nicht geändert: { $error }

sync-jscal-no-address-book-on-the-server = Kein Adressbuch auf dem Server kann neue Kontakte aufnehmen.

sync-jscal-the-server-didnt-add-the-contact = Der Server hat den Kontakt nicht hinzugefügt: { $error }

sync-jscal-no-contact-id = Keine Kontakt-ID.

sync-jscal-this-contact-isnt-on-the-jmap = Dieser Kontakt ist nicht auf dem JMAP-Server.

sync-jscal-the-server-didnt-remove-the-contact = Der Server hat den Kontakt nicht entfernt.

sync-jscal-the-server-didnt-make-the-address = Der Server hat das Adressbuch nicht erstellt: { $error }

sync-jscal-no-address-book-id = Keine Adressbuch-ID.

sync-jscal-your-calendar-server-cant-say-when = Ihr Kalenderserver kann nicht sagen, wann andere Zeit haben.

sync-jscal-the-server-didnt-rename-the-calendar = Der Server hat den Kalender nicht umbenannt: { $error }

sync-jscal-the-server-didnt-delete-the-calendar = Der Server hat den Kalender nicht gelöscht: { $error }

sync-jscal-the-server-didnt-rename-the-address = Der Server hat das Adressbuch nicht umbenannt: { $error }

sync-jscal-the-server-didnt-delete-the-address = Der Server hat das Adressbuch nicht gelöscht: { $error }

sync-jscal-this-jmap-server-doesnt-offer-calendars = Dieser JMAP-Server bietet keine Kalender an.

sync-jscal-this-jmap-server-doesnt-offer-contacts = Dieser JMAP-Server bietet keine Kontakte an.

sync-jscal-someone = Jemand

sync-jscal-a-calendar = einen Kalender

sync-jscal-stopped-sharing-with-you = { $who } teilt { $name } nicht mehr mit Ihnen.

sync-jscal-shared-with-you = { $who } hat { $name } mit Ihnen geteilt.

sync-jscal-changed-what-you-may-do-with = { $who } hat geändert, was Sie mit { $name } tun dürfen.

sync-jscal-an-event = einen Termin

sync-jscal-added = { $who } hat { $title } hinzugefügt.

sync-jscal-removed = { $who } hat { $title } entfernt.

sync-jscal-changed = { $who } hat { $title } geändert.

sync-jscal-refused = abgelehnt

sync-jscal-this-jmap-server-has-no-tasks = Dieser JMAP-Server hat keine Aufgaben.

sync-jscal-the-server-didnt-make-the-task-list = Der Server hat die Aufgabenliste nicht erstellt: { $error }

sync-jscal-the-server-didnt-rename-the-task-list = Der Server hat die Aufgabenliste nicht umbenannt: { $error }

sync-jscal-the-server-didnt-delete-the-task-list = Der Server hat die Aufgabenliste nicht gelöscht: { $error }

sync-jscal-no-task-list-id = Keine Aufgabenlisten-ID.

sync-jscal-the-server-didnt-change-the-task = Der Server hat die Aufgabe nicht geändert: { $error }

sync-jscal-the-server-didnt-add-the-task = Der Server hat die Aufgabe nicht hinzugefügt: { $error }

sync-jscal-the-server-didnt-say-which-task = Der Server hat nicht angegeben, welche Aufgabe er hinzugefügt hat.

sync-jscal-the-server-didnt-remove-the-task = Der Server hat die Aufgabe nicht entfernt.

sync-jscal-you-may-not-make-task-lists = Dieses Konto lässt Sie keine Aufgabenlisten erstellen.

sync-jscal-a-task = eine Aufgabe

sync-keys-the-key-found-is-too-large = Der gefundene Schlüssel ist zu groß.

sync-keys-keys-openpgp-org-couldnt-be-reached = keys.openpgp.org war nicht erreichbar.

sync-keys-keys-openpgp-org-answered = keys.openpgp.org antwortete { $status }.

sync-keys-enter-a-keyserver-address = Geben Sie eine Schlüsselserveradresse ein.

sync-keys-that-isnt-a-valid-keyserver-address = Das ist keine gültige Schlüsselserveradresse.

sync-keys-keyservers-must-use-https-or-hkps = Schlüsselserver müssen HTTPS (oder hkps://) verwenden.

sync-keys-keyserver-address-has-no-host = Die Schlüsselserveradresse hat keinen Host.

sync-keys-couldnt-be-reached = { $host } war nicht erreichbar.

sync-keys-answered = { $host } antwortete { $status }.

sync-keys-no-email-addresses-on-your-keys = Keine E-Mail-Adressen auf Ihren Schlüsseln konnten für WKD exportiert werden.

sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org antwortete { $status }: { $why }

sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org hat nicht wie erwartet geantwortet.

sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org konnte die Bestätigungs-E-Mail nicht senden ({ $status }).

sync-keys-a-whole-fingerprint-is-needed-to = Zum Suchen eines Schlüssels ist ein vollständiger Fingerabdruck nötig.

sync-keys-the-addresss-own-domain-wkd = die eigene Domain der Adresse (WKD)

sync-keys-the-addresss-domains-dnssec-signed-dns = das DNSSEC-signierte DNS der Domain der Adresse (OPENPGPKEY)

sync-keys-the-addresss-domains-dns-openpgpkey-unverified = das DNS der Domain der Adresse (OPENPGPKEY, nicht verifiziert)

sync-keys-it-refused-the-key = er hat den Schlüssel abgelehnt

sync-mime-end-to-end-encryption = Ende-zu-Ende-Verschlüsselung

sync-mime-encrypted-but-not-decrypted-here = Verschlüsselt, aber hier nicht entschlüsselt

sync-mime-standard-encryption-tls = Standardverschlüsselung (TLS)

sync-mime-not-encrypted-in-transit = Bei der Übertragung nicht verschlüsselt

sync-mime-not-recorded = Nicht aufgezeichnet

sync-mime-attachment-deleted-note = Der Anhang „{ $name }“ ({ $size }, { $kind }) wurde am { $date } aus dieser Nachricht gelöscht.

sync-mime-attachment-detached-note = Der Anhang „{ $name }“ ({ $size }, { $kind }) wurde am { $date } von dieser Nachricht abgetrennt und gesichert als: { $path }

sync-mime-choose-attachments-to-remove = Wählen Sie die zu entfernenden Anhänge.

sync-mime-the-attachment-is-no-longer-in = Der Anhang ist nicht mehr in dieser Nachricht. Öffnen Sie die Nachricht erneut.

sync-mime-only-attachments-can-be-removed = Nur Anhänge können aus einer Nachricht entfernt werden, nicht ihr Text.

sync-mime-the-message-couldnt-be-rewritten = Die Nachricht konnte nicht ohne ihre Anhänge neu geschrieben werden; sie wurde gelassen, wie sie war.

sync-mime-still-holds-files = { $name } enthält auch { $files }. Entfernen Sie diese ebenfalls oder behalten Sie die Datei.

sync-mime-formatted-version-differs = { $name } ist in der Textfassung und der formatierten Fassung nicht gleich und kann deshalb nicht entfernt werden.

sync-mime-line-endings-cant-be-kept = Beim Entfernen würde eine andere Datei dieser Nachricht verändert, daher wurde nichts entfernt.

sync-mime-saved-file-is-incomplete = Der gesicherten Datei würde etwas fehlen, daher bleibt diese in der Nachricht. Sichern oder löschen können Sie sie trotzdem.

sync-models-couldnt-reach-the-model-download = Der Modell-Download war nicht erreichbar

sync-models-the-model-download-answered = Der Modell-Download antwortete { $status }

sync-models-the-model-download-is-larger-than = Der Modell-Download ist größer als erwartet

sync-models-the-model-download-was-interrupted = Der Modell-Download wurde unterbrochen

sync-msg-this-msg-file-couldnt-be-read = Diese .msg-Datei konnte nicht gelesen werden.

sync-msg-this-msg-file-is-too-large = Diese .msg-Datei ist zu groß zum Öffnen.

sync-msg-embedded-msg-files-are-nested-too = Eingebettete .msg-Dateien sind zu tief verschachtelt.

sync-msg-unexpected-end-of-msg-file = Unerwartetes Ende der .msg-Datei

sync-msg-not-a-valid-outlook-msg-file = Keine gültige Outlook-.msg-Datei (OLE2-Header fehlt).

sync-msg-unsupported-msg-sector-size = Nicht unterstützte .msg-Sektorgröße.

sync-msg-unsupported-msg-mini-sector-size = Nicht unterstützte .msg-Mini-Sektorgröße.

sync-msg-empty-msg-directory = Leeres .msg-Verzeichnis.

sync-msg-missing-msg-stream = Fehlender .msg-Stream

sync-msg-this-msg-file-is-larger-than = Diese .msg-Datei ist größer, als sie angibt.

sync-msg-sector-overflow = Sektorüberlauf

sync-msg-truncated-msg-sector = Abgeschnittener .msg-Sektor

sync-msg-mini-sector-overflow = Mini-Sektorüberlauf

sync-msg-an-embedded-message-in-this-msg = Eine eingebettete Nachricht in dieser .msg-Datei verweist auf sich selbst.

sync-msg-truncated-compressed-rtf = Abgeschnittenes komprimiertes RTF

sync-msg-compressed-rtf-too-large = Komprimiertes RTF zu groß

sync-msg-unsupported-compressed-rtf-magic = Nicht unterstützte Kennung für komprimiertes RTF

sync-mta-sts-the-policy-gives-twice = die Richtlinie gibt { $key } doppelt an

sync-mta-sts-unknown-policy-mode = unbekannter Richtlinienmodus { $mode }

sync-mta-sts-max-age-isnt-a-number = max_age ist keine Zahl

sync-mta-sts-not-an-stsv1-policy = keine STSv1-Richtlinie

sync-mta-sts-the-policy-has-no-mode = die Richtlinie hat keinen Modus

sync-mta-sts-the-policy-names-no-mail-servers = die Richtlinie nennt keine Mailserver

sync-mta-sts-the-policy-has-no-max-age = die Richtlinie hat kein max_age

sync-mta-sts-the-policys-max-age-is-too = das max_age der Richtlinie ist zu groß

sync-mta-sts-isnt-a-domain-name-that-can = { $domain } ist kein Domainname, der eine Richtlinie veröffentlichen kann

sync-mta-sts-couldnt-fetch = { $url } konnte nicht abgerufen werden

sync-mta-sts-answered = { $url } antwortete { $status }

sync-mta-sts-isnt-plain-text = { $url } ist kein reiner Text

sync-mta-sts-couldnt-read = { $url } konnte nicht gelesen werden

sync-mta-sts-is-too-large = { $url } ist zu groß

sync-mta-sts-isnt-a-domain-name = { $domain } ist kein Domainname

sync-oauth-the-servers-sign-in-keys-jwks = Die Anmeldeschlüssel des Servers (jwks_uri) werden nicht über https bereitgestellt.

sync-oauth-the-servers-sign-in-doesnt-support = Die Anmeldung des Servers unterstützt kein PKCE mit S256, was Picacho verlangt.

sync-oauth-the-servers-sign-in-settings-have = Die Anmeldeeinstellungen des Servers haben keinen https-Autorisierungsendpunkt.

sync-oauth-the-servers-sign-in-settings-have-2 = Die Anmeldeeinstellungen des Servers haben keinen https-Token-Endpunkt.

sync-oauth-doesnt-offer-browser-sign-in-for = { $host } bietet E-Mail-Apps keine Anmeldung im Browser an{ $detail }. Verwenden Sie stattdessen ein Passwort oder ein API-Token.

sync-oauth-the-sign-in-services-address-isnt = Die Adresse des Anmeldedienstes ist ungültig.

sync-oauth-the-sign-in-services-address-must = Die Adresse des Anmeldedienstes muss mit https:// beginnen.

sync-oauth-its-sign-in-settings-are-for = seine Anmeldeeinstellungen gelten für { $named }, nicht für { $issuer }

sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } ist kein Anmeldedienst, den Picacho verwenden kann{ $detail }. Prüfen Sie die Adresse mit Ihrer Organisation.

sync-oauth-its-sign-in-settings-name-no = seine Anmeldeeinstellungen nennen keinen Issuer

sync-oauth-its-sign-in-settings-are-for-2 = seine Anmeldeeinstellungen gelten für { $issuer }, nicht für { $origin }

sync-oauth-the-server-registered-picacho-without-a = Der Server hat Picacho ohne Client-ID registriert.

sync-oauth-couldnt-reach-the-server-to-register = Der Server war nicht erreichbar, um Picacho für die Anmeldung zu registrieren.

sync-oauth-the-server-didnt-register-picacho-for = Der Server hat Picacho nicht für die Anmeldung im Browser registriert.

sync-oauth-tokens-are-only-given-up-over = Tokens werden nur über https herausgegeben.

sync-oauth-unexpected-profile-picture-address = Unerwartete Adresse des Profilbilds

sync-oauth-could-not-open-the-system-browser = Der Browser des Systems konnte nicht geöffnet werden

sync-oauth-sign-in-cancelled = Anmeldung abgebrochen.

sync-oauth-sign-in-timed-out-please-try = Zeitüberschreitung bei der Anmeldung. Versuchen Sie es erneut.

sync-oauth-the-sign-in-answered-for-another = Die Anmeldung antwortete für einen anderen Server ({ $given }); es wurde nichts angemeldet.

sync-oauth-the-sign-ins-id-token-couldnt = Das ID-Token der Anmeldung konnte nicht gelesen werden.

sync-oauth-the-sign-ins-id-token-came = Das ID-Token der Anmeldung stammt von einem anderen Server ({ $issuer }).

sync-oauth-the-sign-ins-id-token-was = Das ID-Token der Anmeldung wurde für eine andere App ausgestellt.

sync-oauth-the-sign-ins-id-token-doesnt = Das ID-Token der Anmeldung gibt nicht an, für welche seiner Apps es ausgestellt wurde.

sync-oauth-the-sign-ins-id-token-has = Das ID-Token der Anmeldung hat kein Ablaufdatum.

sync-oauth-the-sign-ins-id-token-has-2 = Das ID-Token der Anmeldung ist abgelaufen. Prüfen Sie die Uhr dieses Geräts.

sync-oauth-the-sign-ins-id-token-doesnt-2 = Das ID-Token der Anmeldung gehört nicht zu dieser Anmeldung.

sync-oauth-the-sign-ins-id-token-names = Das ID-Token der Anmeldung nennt kein Konto.

sync-oauth-only-google-accounts-are-asked-for = Nur Google-Konten und Outlook-Konten mit Microsoft Graph werden auf diese Weise um mehr Zugriff gebeten.

sync-oauth-doesnt-let-mail-apps-sign-in = { $host } lässt E-Mail-Apps sich nicht im Browser anmelden, ohne sie vorher zu registrieren. Verwenden Sie stattdessen ein Passwort oder ein API-Token.

sync-oauth-your-organizations-sign-in-doesnt-let = Die Anmeldung Ihrer Organisation lässt E-Mail-Apps sich nicht selbst registrieren. Bitten Sie Ihren Administrator um eine Client-ID für Picacho (ein öffentlicher Client mit Weiterleitung auf http://127.0.0.1) und geben Sie sie unter Servereinstellungen ein.

sync-oauth-the-sign-in-didnt-allow-everything = Die Anmeldung hat nicht alles erlaubt, worum Picacho gebeten hat ({ $scopes } wurde nicht gewährt). Melden Sie sich erneut an und erlauben Sie es.

sync-oauth-could-not-reach-pinal-accounts-check = Pinal Accounts war nicht erreichbar. Prüfen Sie Ihre Verbindung.

sync-oauth-pinal-accounts-is-not-answering-sign = Pinal Accounts beantwortet keine Anmeldeanfragen.

sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts ist falsch konfiguriert

sync-oauth-pinal-accounts-returned-an-unexpected-sign = Pinal Accounts hat eine unerwartete Anmeldeadresse zurückgegeben.

sync-oauth-pinal-accounts-answered-for-another-account = Pinal Accounts hat für ein anderes Konto geantwortet.

sync-oauth-has-no-pinal-mail-address-pinal = { $account } hat keine Pinal-Mail-Adresse. Pinal Mail ist für Konten, die mit einer @{ $domain }-Adresse erstellt wurden.

sync-oauth-pinal-did-not-let-picacho-stay = Pinal hat Picacho nicht angemeldet bleiben lassen. Versuchen Sie es erneut.

sync-oauth-sign-in-failed-at-the-token = Die Anmeldung ist beim Token-Schritt fehlgeschlagen ({ $status }: { $code }{ $aadsts }). Versuchen Sie es erneut.

sync-oauth-provider-did-not-return-an-access = Der Anbieter hat kein Zugriffstoken zurückgegeben

sync-oauth-the-sign-in-issued-a-token = Die Anmeldung hat { $kind ->
        [untyped] ein Token ohne Typ
       *[other] ein { $kind }-Token
    } ausgestellt, das Picacho nicht verwenden kann; es braucht ein Bearer-Token.

sync-oauth-your-sign-in-expired-reconnect-the = Ihre Anmeldung ist abgelaufen. Verbinden Sie das Konto erneut.

sync-oauth-no-issuer = kein Issuer

sync-oauth-sign-in-was-cancelled = Die Anmeldung wurde abgebrochen.

sync-oauth-sign-in-was-declined = Die Anmeldung wurde abgelehnt: { $error }

sync-oauth-sign-in-complete-you-can-return = Angemeldet. Kehren Sie zu Picacho zurück.

sync-oauth-sign-in-could-not-be-completed = Die Anmeldung ist fehlgeschlagen. Kehren Sie zu Picacho zurück und versuchen Sie es erneut.

sync-oauth-none-named = keiner genannt

sync-oauth-this-pinal-account = Dieses Pinal-Konto

sync-pop-incomplete-or-oversized-pop3-status = Unvollständiger oder zu großer POP3-Status

sync-pop-invalid-pop3-status = Ungültiger POP3-Status

sync-pop-invalid-pop3-message-number = Ungültige POP3-Nachrichtennummer

sync-pop-invalid-pop3-command = Ungültiger POP3-Befehl

sync-pop-the-server-refused-the-token = Der Server hat das Token abgelehnt ({ $reason })

sync-pop-invalid-pop3-sign-in-reply = Ungültige POP3-Anmeldeantwort

sync-pop-pop3-connection-closed-unexpectedly = POP3-Verbindung unerwartet geschlossen

sync-pop-incomplete-pop3-response-line = Unvollständige POP3-Antwortzeile

sync-pop-pop3-response-exceeds-the-download-limit = Die POP3-Antwort überschreitet das Download-Limit

sync-pop-invalid-pop3-stat-reply = Ungültige POP3-STAT-Antwort

sync-pop-invalid-pop3-uidl-encoding = Ungültige POP3-UIDL-Kodierung

sync-pop-invalid-pop3-uidl = Ungültige POP3-UIDL

sync-pop-invalid-pop3-uidl-entry = Ungültiger POP3-UIDL-Eintrag

sync-pop-invalid-pop3-uidl-identity = Ungültige POP3-UIDL-Kennung

sync-pop-duplicate-pop3-uidl-identity-or-message = Doppelte POP3-UIDL-Kennung oder Nachrichtennummer

sync-pop-doesnt-offer-encryption-stls-on-port = { $host } bietet auf Port { $port } keine Verschlüsselung (STLS) an; Picacho meldet sich dort nicht an. Verwenden Sie Port 995 mit TLS von Anfang an.

sync-pop-the-pop3-server-refused-to-start = Der POP3-Server hat abgelehnt, die Verschlüsselung (STLS) zu starten; Ihr Passwort wurde nicht gesendet

sync-pop-unexpected-data-from-the-pop3-server = Unerwartete Daten vom POP3-Server vor Beginn der Verschlüsselung

sync-pop-pop3-tls-handshake-failed = POP3-TLS-Handshake fehlgeschlagen: { $error }

sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } akzeptiert keine Anmeldetokens (SASL OAUTHBEARER oder XOAUTH2). Fragen Sie Ihre Organisation, ob ihr POP3-Server Single Sign-On unterstützt.

sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } bietet keine Kerberos-Anmeldung an (SASL GSSAPI). Schalten Sie Kerberos für dieses Konto aus, um ein Passwort zu verwenden.

sync-pop-offers-no-sign-in-method-picacho = { $host } bietet keine Anmeldemethode an, die Picacho unterstützt.

sync-pop-cant-take-a-sign-in-name = { $host } kann keinen Anmeldenamen oder kein Passwort mit Nicht-ASCII-Zeichen annehmen (POP3 UTF8 USER).

sync-pop-the-pop3-mailbox-is-in-use = Das POP3-Postfach wird von einer anderen Sitzung verwendet

sync-pop-the-pop3-server-limits-how-often-this = Der POP3-Server begrenzt, wie oft sich dieses Konto anmeldet

sync-pop-the-pop3-server-has-a-temporary = Der POP3-Server hat ein vorübergehendes Problem

sync-pop-the-pop3-server-has-a-lasting = Der POP3-Server hat ein dauerhaftes Problem

sync-pop-the-pop3-server-cant-handle-utf-8 = Der POP3-Server kann hier kein UTF-8 verarbeiten

sync-pop-pop3-server-rejected-the-request = Der POP3-Server hat die Anfrage abgelehnt

sync-proton-proton-ended-this-session-sign-in = Proton hat diese Sitzung beendet. Melden Sie sich erneut an, um dieses Konto weiter zu verwenden.

sync-proton-this-build-has-no-pass-registration = Diese Kopie von Picacho wurde ohne Proton-Pass-Registrierung erstellt (PICACHO_PROTON_PASS_APP_TOKEN).

sync-proton-proton-wants-to-check-that-its = Proton möchte prüfen, dass Sie es sind, und die Prüfung wurde nicht bestanden. Versuchen Sie es erneut, um sie zu sehen.

sync-proton-proton-didnt-accept-this-app-proton = Proton hat diese App nicht akzeptiert ({ $message }). Proton Mail Bridge funktioniert mit diesem Konto weiterhin.

sync-proton-proton-refused-this-sign-in-start = Proton hat diese Anmeldung { $step } abgelehnt ({ $error }). Beginnen Sie erneut mit Ihrem Passwort.

sync-proton-protons-check-was-closed-before-it = Die Prüfung von Proton wurde geschlossen, bevor sie abgeschlossen war. Melden Sie sich erneut an, um es noch einmal zu versuchen.

sync-proton-proton-wants-to-check-that-its-2 = Proton möchte prüfen, dass Sie es sind, wofür Microsoft Edge WebView2 nötig ist. Installieren Sie es von go.microsoft.com/fwlink/p/?LinkId=2124703 und melden Sie sich erneut an.

sync-proton-couldnt-find-picacho-to-show-protons = Picacho wurde nicht gefunden, um die Prüfung von Proton anzuzeigen

sync-proton-couldnt-open-a-window-for-protons = Es konnte kein Fenster für die Prüfung von Proton geöffnet werden

sync-proton-sign-in-cancelled = Anmeldung abgebrochen.

sync-proton-proton-wants-to-check-that-its-3 = Proton möchte prüfen, dass Sie es sind, aber die Prüfung konnte hier nicht angezeigt werden. Verwenden Sie Proton Mail Bridge, oder melden Sie sich einmal auf account.proton.me an und versuchen Sie es erneut.

sync-proton-proton-still-asks-to-check-that = Proton möchte nach { $checks } Versuchen immer noch prüfen, dass Sie es sind. Warten Sie eine Weile und melden Sie sich dann erneut an.

sync-proton-proton-didnt-accept-this-email-address = Proton hat diese E-Mail-Adresse und dieses Passwort nicht akzeptiert.

sync-proton-protons-sign-in-couldnt-be-verified = Die Anmeldung von Proton konnte nicht verifiziert werden ({ $why }). Es wurde nichts gesendet; versuchen Sie es erneut.

sync-proton-couldnt-sign-in-to-proton = Anmeldung bei Proton fehlgeschlagen

sync-proton-enter-the-code-from-your-authenticator = Geben Sie den Code aus Ihrer Authenticator-App ein.

sync-proton-proton-didnt-accept-that-code-enter = Proton hat diesen Code nicht akzeptiert. Geben Sie den aktuellen aus Ihrer Authenticator-App ein.

sync-proton-proton-didnt-accept-that-security-key = Proton hat diesen Sicherheitsschlüssel oder Passkey nicht akzeptiert. Verwenden Sie einen, der für dieses Konto registriert ist.

sync-proton-enter-the-mailbox-password = Geben Sie das Postfachpasswort ein.

sync-proton-sign-in-to-proton-again = Melden Sie sich erneut bei Proton an.

sync-proton-this-accounts-keys-changed-at-proton = Die Schlüssel dieses Kontos haben sich bei Proton geändert (ein neues Passwort?). Melden Sie sich erneut an.

sync-proton-this-message-is-no-longer-at = Diese Nachricht ist nicht mehr bei Proton.

sync-proton-the-keys-of-the-address-this = Die Schlüssel der Adresse, an die diese Nachricht gesendet wurde, sind gesperrt oder nicht mehr vorhanden.

sync-proton-that-attachment-is-no-longer-at = Dieser Anhang ist nicht mehr bei Proton.

sync-proton-proton-sent-an-attachment-key-that = Proton hat einen Anhangschlüssel gesendet, der nicht gelesen werden konnte.

sync-proton-that-folder-no-longer-exists-at = Dieser Ordner existiert bei Proton nicht mehr.

sync-proton-this-proton-account-has-no-address = Dieses Proton-Konto hat keine Adresse, von der geschrieben werden kann.

sync-proton-the-message-couldnt-be-read-to = Die Nachricht konnte nicht gelesen werden, um sie bei Proton zu speichern.

sync-proton-proton-didnt-say-whether-it-kept = Proton hat nicht angegeben, ob es die Nachricht gespeichert hat.

sync-proton-isnt-one-of-this-proton-accounts = { $from } ist keine der Adressen dieses Proton-Kontos.

sync-proton-couldnt-reach-proton = Proton war nicht erreichbar: { $why }

sync-proton-proton-said-http-code = Proton hat diese Anmeldung { $step } abgelehnt. Proton meldete: „{ $message }“ (HTTP { $status }, Code { $code }). Beginnen Sie erneut mit Ihrem Passwort.

sync-proton-http-code = Proton hat diese Anmeldung { $step } abgelehnt (HTTP { $status }, Code { $code }). Beginnen Sie erneut mit Ihrem Passwort.

sync-proton-at-the-password = beim Passwort

sync-proton-at-the-authenticator-code = beim Authenticator-Code

sync-proton-at-the-security-key = beim Sicherheitsschlüssel

sync-proton-that-mailbox-password-didnt-unlock-this = Dieses Postfachpasswort hat die Schlüssel dieses Kontos nicht entsperrt.

sync-proton-the-password-signed-in-but-didnt = Das Passwort hat angemeldet, aber die Schlüssel dieses Kontos nicht entsperrt.

sync-proton-while-unlocking-the-account = beim Entsperren des Kontos

sync-proton-this-sign-in-has-ended = Diese Anmeldung ist abgelaufen. Beginnen Sie erneut mit Ihrem Passwort.

sync-proton-push-this-copy-of-picacho-has-no = Diese Kopie von Picacho hat kein Firebase-Projekt für Push.

sync-proton-push-couldnt-make-the-push-device-key = Der Push-Geräteschlüssel konnte nicht erstellt werden: { $error }

sync-proton-push-couldnt-start-receiving-pushes = Der Empfang von Pushes konnte nicht gestartet werden: { $error }

sync-public-net-the-address-leads-to-a-local = Die Adresse führt in ein lokales Netzwerk.

sync-public-net-the-servers-answer-is-too-large = Die Antwort des Servers ist zu groß.

sync-sasl-the-server-kept-asking-for-more = Der Server hat bei der Anmeldung immer weiter nach mehr gefragt.

sync-sasl-the-connections-channel-binding-isnt-known = Die Kanalbindung der Verbindung ist nicht bekannt.

sync-sasl-the-servers-kerberos-sign-in-didnt = Die Kerberos-Anmeldung des Servers hat ihre Sicherheitsschichten nicht angeboten.

sync-sasl-the-servers-kerberos-security-layer-offer = Das Angebot der Kerberos-Sicherheitsschicht des Servers ist fehlerhaft.

sync-sasl-the-server-requires-a-kerberos-security = Der Server verlangt eine Kerberos-Sicherheitsschicht, die Picacho nicht verwendet (er bietet keine Variante ohne an).

sync-sasl-the-servers-scram-reply-isnt-text = Die SCRAM-Antwort des Servers ist kein Text.

sync-sasl-the-server-refused-the-sign-in = Der Server hat die Anmeldung abgelehnt ({ $error }).

sync-sasl-the-servers-scram-reply-has-no = Die SCRAM-Antwort des Servers hat keine Signatur.

sync-sasl-the-servers-scram-signature-isnt-base64 = Die SCRAM-Signatur des Servers ist kein Base64.

sync-sasl-the-server-couldnt-prove-it-knows = Der Server konnte nicht nachweisen, dass er Ihr Passwort kennt (SCRAM-Signatur stimmt nicht); nicht angemeldet.

sync-sasl-the-server-sent-an-unexpected-challenge = Der Server hat eine unerwartete { $name }-Challenge gesendet.

sync-sasl-the-server-didnt-prove-it-knows = Der Server hat nicht nachgewiesen, dass er Ihr Passwort kennt (keine SCRAM-Signatur); nicht angemeldet.

sync-sasl-the-server-accepted-the-kerberos-sign = Der Server hat die Kerberos-Anmeldung akzeptiert, bevor er nachgewiesen hat, wer er ist; nicht angemeldet.

sync-sasl-the-server-accepted-before-the-sign-in-ended = Der Server hat die Anmeldung akzeptiert, bevor sie abgeschlossen war, ohne nachzuweisen, wer er ist; nicht angemeldet.

sync-sasl-kerberos-made-a-malformed-first-token = Kerberos hat ein fehlerhaftes erstes Token erstellt.

sync-sasl-the-servers-scram-challenge-isnt-text = Die SCRAM-Challenge des Servers ist kein Text.

sync-sasl-the-server-refused-the-sign-in-2 = Der Server hat die Anmeldung abgelehnt ({ $error }).

sync-sasl-the-server-asked-for-a-scram = Der Server hat nach einer SCRAM-Erweiterung gefragt, die Picacho nicht kennt.

sync-sasl-the-servers-scram-challenge-has-no = Die SCRAM-Challenge des Servers hat keine Nonce.

sync-sasl-the-servers-scram-nonce-doesnt-extend = Die SCRAM-Nonce des Servers erweitert die von Picacho nicht; nicht angemeldet.

sync-sasl-the-servers-scram-challenge-has-no-2 = Die SCRAM-Challenge des Servers hat keinen Salt.

sync-sasl-the-servers-scram-salt-isnt-base64 = Der SCRAM-Salt des Servers ist kein Base64.

sync-sasl-the-servers-scram-challenge-has-no-3 = Die SCRAM-Challenge des Servers hat keine Iterationsanzahl.

sync-sasl-the-servers-scram-iteration-count-isnt = Die SCRAM-Iterationsanzahl des Servers ist keine Zahl.

sync-sasl-the-server-asked-for-scram-iterations = Der Server hat { $iterations } SCRAM-Iterationen verlangt; Picacho erlaubt bis zu { $max_iterations }.

sync-sasl-the-password-has-a-character-scram = Das Passwort enthält ein Zeichen, das die SCRAM-Anmeldung nicht verwenden kann.

sync-sasl-the-servers-sign-in-challenge-isnt = Die Anmelde-Challenge des Servers ist kein Base64.

sync-sasl-it-needs = { $status }; benötigt wird: { $scope }

sync-sieve-the-server-named-a-filter-script = Der Server hat ein Filterskript mit einem Zeilenumbruch im Namen angegeben.

sync-sieve-this-server-cant-run-another-script = Dieser Server kann kein anderes Skript aus dem von Picacho heraus ausführen.

sync-sieve-this-server-cant-send-vacation-replies = Dieser Server kann keine Abwesenheitsnotizen senden.

sync-sieve-write-the-vacation-replys-message = Schreiben Sie den Text der Abwesenheitsnotiz.

sync-sieve-enter-dates-like-2026-12-24 = Geben Sie Daten wie 2026-12-24 ein.

sync-sieve-this-server-cant-limit-vacation-replies = Dieser Server kann Abwesenheitsnotizen nicht auf Daten beschränken.

sync-sieve-enter-the-time-zone-like-0100 = Geben Sie die Zeitzone wie +0100 ein.

sync-sieve-this-server-cant-send-vacation-replies-2 = Dieser Server kann Abwesenheitsnotizen nicht öfter als täglich senden.

sync-sieve-enter-the-address-the-vacation-reply = Geben Sie die Adresse ein, von der die Abwesenheitsnotiz kommt.

sync-sieve-this-server-cant-keep-copies-of = Dieser Server kann keine Kopien von Abwesenheitsnotizen behalten.

sync-sieve-each-filter-needs-something-to-look = Jeder Filter braucht etwas, wonach er sucht.

sync-sieve-this-server-cant-match-patterns-in = Dieser Server kann in Filtern keine Muster abgleichen.

sync-sieve-this-server-cant-filter-on = Dieser Server kann nicht nach { $label } filtern ({ $ext }).

sync-sieve-enter-a-size-in-kilobytes-such = Geben Sie eine Größe in Kilobyte ein, etwa 5000.

sync-sieve-name-the-header-the-filter-looks = Geben Sie den Header an, den der Filter prüft.

sync-sieve-this-server-cant-file-mail-into = Dieser Server kann E-Mails nicht in Ordner ablegen.

sync-sieve-isnt-a-folder-filters-can-use = „{ $folder }“ ist kein Ordner, den Filter verwenden können.

sync-sieve-this-server-cant-mark-mail-read = Dieser Server kann E-Mails nicht per Filter als gelesen markieren.

sync-sieve-this-server-cant-star-mail-from = Dieser Server kann E-Mails nicht per Filter markieren.

sync-sieve-enter-the-one-address-mail-is = Geben Sie die eine Adresse ein, an die E-Mails weitergesendet werden.

sync-sieve-this-server-cant-send-a-copy = Dieser Server kann keine Kopie senden und zugleich die Nachricht behalten.

sync-sieve-this-server-cant-refuse-mail-from = Dieser Server kann E-Mails nicht per Filter ablehnen.

sync-sieve-this-server-cant-label-mail-from = Dieser Server kann E-Mails nicht per Filter mit Labels versehen.

sync-sieve-the-filter-server-closed-the-connection = Der Filterserver hat die Verbindung geschlossen.

sync-sieve-the-filter-servers-reply-is-too = Die Antwort des Filterservers ist zu lang.

sync-sieve-the-filter-server-sent-too-much = Der Filterserver hat zu viel gesendet.

sync-sieve-the-filter-server-refused-to = { $what ->
        [start-encryption] Der Filterserver hat abgelehnt, die Verschlüsselung zu starten: { $explain }
        [list-scripts] Der Filterserver hat abgelehnt, Filterskripte aufzulisten: { $explain }
        [read-filters] Der Filterserver hat abgelehnt, die Filter von Picacho zu lesen: { $explain }
        [turn-off] Der Filterserver hat abgelehnt, die Filter auszuschalten: { $explain }
        [remove] Der Filterserver hat abgelehnt, die Filter zu entfernen: { $explain }
       *[turn-on] Der Filterserver hat abgelehnt, die Filter einzuschalten: { $explain }
    }

sync-sieve-offers-no-filter-server-managesieve-on = { $host } bietet auf Port { $port } keinen Filterserver (ManageSieve) an

sync-sieve-the-filter-server-refused-the-connection = Der Filterserver hat die Verbindung abgelehnt: { $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = Der Filterserver von { $host } bietet keine Verschlüsselung (STARTTLS) an; Picacho meldet sich dort nicht an.

sync-sieve-unexpected-data-from-the-filter-server = Unerwartete Daten vom Filterserver vor Beginn der Verschlüsselung.

sync-sieve-tls-with-s-filter-server-failed = TLS mit dem Filterserver von { $host } fehlgeschlagen: { $error }

sync-sieve-the-filter-server-failed-after-starttls = Der Filterserver ist nach STARTTLS fehlgeschlagen: { $text }

sync-sieve-the-filter-server-offers-no-sign = Der Filterserver bietet keine Anmeldemethode an, die Picacho unterstützt.

sync-sieve-the-filter-server-is-busy-try = Der Filterserver ist beschäftigt; versuchen Sie es später erneut.

sync-sieve-the-filter-server-refused-the-sign = Der Filterserver hat die Anmeldung abgelehnt: { $reply }

sync-sieve-the-filter-server-isnt-answering = Der Filterserver antwortet nicht: { $explain }

sync-sieve-the-filter-server-sends-this-account = Der Filterserver schickt dieses Konto zu { $host }, außerhalb seiner Domain; Picacho meldet sich dort nicht an.

sync-sieve-this-accounts-filters-are-kept-on = Die Filter dieses Kontos werden auf { $authority } gespeichert; legen Sie ihn als Filterserver fest.

sync-sieve-the-filter-server-didnt-say-what = Der Filterserver hat nicht angegeben, was seine Filter können.

sync-sieve-the-filter-server-cant-take-the = Der Filterserver kann die Filter nicht annehmen: { $explain }

sync-sieve-the-filter-server-rejected-the-filters = Der Filterserver hat die Filter abgelehnt: { $explain }

sync-sieve-the-filter-server-refused-to-save = Der Filterserver hat abgelehnt, die Filter zu speichern: { $explain }

sync-sieve-from = Von

sync-sieve-to = An

sync-sieve-to-or-cc = An oder Cc

sync-sieve-cc = Cc

sync-sieve-bcc = Bcc

sync-sieve-subject = Betreff

sync-sieve-mailing-list = Mailingliste

sync-sieve-text = Text

sync-sieve-larger-than-kb = Größer als (KB)

sync-sieve-header = Header

sync-sieve-delivered-to = Zugestellt an

sync-sieve-contains = enthält

sync-sieve-is = ist

sync-sieve-matches = passt auf

sync-sieve-matches-the-pattern = passt auf das Muster

sync-sieve-address-book = Adressbuch

sync-sieve-this-server-cant-look-in-lists = Dieser Server kann für diesen Filter nicht in Adressbüchern oder Listen nachsehen.

sync-sieve-isnt-a-list-filters-can-use = „{ $list }“ ist keine Liste, die Filter verwenden können.

sync-sieve-this-server-cant-notify = Dieser Server kann aus einem Filter niemanden benachrichtigen.

sync-sieve-this-server-cant-leave-out-failure-notices = Dieser Server kann Fehlermeldungen für von einem Filter weitergesendete Mails nicht abschalten.

sync-sieve-enter-the-address-notified = Geben Sie die eine Adresse ein, die benachrichtigt wird.

sync-sieve-the-account-has-no-room-for = das Konto hat keinen Platz für weitere Filter

sync-sieve-the-server-is-busy-try-again = der Server ist beschäftigt; versuchen Sie es später erneut

sync-sieve-the-script-doesnt-exist = das Skript existiert nicht

sync-sieve-a-script-by-that-name-already = ein Skript mit diesem Namen existiert bereits

sync-sieve-the-script-is-in-use = das Skript wird verwendet

sync-sieve-the-accounts-filters-are-kept-on = die Filter des Kontos werden auf einem anderen Server gespeichert ({ $server })

sync-sieve-the-accounts-filters-are-kept-on-unnamed = die Filter des Kontos werden auf einem anderen Server gespeichert (nicht genannt)

sync-sieve-parse-a-comment-in-the-script-isnt = Ein Kommentar im Skript ist nicht geschlossen.

sync-sieve-parse-a-string-in-the-script-isnt = Eine Zeichenkette im Skript ist nicht geschlossen.

sync-sieve-parse-a-text-string-in-the-script = Eine text:-Zeichenkette im Skript ist nicht geschlossen.

sync-sieve-parse-the-script-has-a-character-sieve = Das Skript enthält ein Zeichen, das Sieve nicht verwendet: { $character }

sync-sieve-parse-the-script-nests-too-deeply = Das Skript ist zu tief verschachtelt.

sync-sieve-parse-line = Zeile { $line }

sync-sieve-parse-require-comes-first = „require“ steht vor allen anderen Befehlen, außerhalb jedes Blocks.

sync-sieve-parse-require-names-extensions = „require“ nimmt die Namen der vom Skript verwendeten Erweiterungen, als Zeichenkette oder Liste von Zeichenketten.

sync-sieve-parse-this-server-doesnt-have = Dieser Server hat die Erweiterung „{ $extension }“ nicht.

sync-sieve-parse-comes-only-after-an-if = „{ $command }“ steht nur direkt nach einem „if“ oder „elsif“.

sync-sieve-parse-needs-a-test-and-a-block = „{ $command }“ ist nicht so geschrieben, wie Sieve es vorsieht: „if“ und „elsif“ nehmen eine Bedingung und einen Block, „else“ nur einen Block.

sync-sieve-parse-takes-no-test = „{ $command }“ nimmt keine Bedingung: Fehlt ein „;“ an seinem Ende?

sync-sieve-parse-needs-the-extension = „{ $command }“ braucht die Erweiterung „{ $extension }“ in „require“.

sync-sieve-parse-ihave-names-extensions = „ihave“ nimmt Namen von Erweiterungen, als Zeichenkette oder Liste von Zeichenketten.

sync-sieve-parse-error-takes-a-message = „error“ nimmt genau eine Meldung.

sync-sieve-parse-environment-takes = „environment“ nimmt den Namen eines Eintrags und die Werte, mit denen er verglichen wird.

sync-sieve-parse-convert-takes = „convert“ nimmt den Ausgangstyp, den Zieltyp und eine Liste von Parametern.

sync-sieve-parse-argument-doesnt-fit = „{ $command }“ kann „{ $argument }“ hier nicht haben.

sync-sieve-parse-write-it-like = Schreiben Sie „{ $argument }“ so: { $example }

sync-sieve-parse-needs-a-time-limit = „{ $argument }“ braucht dazu „:bytimerelative“ oder „:bytimeabsolute“.

sync-sieve-the-script-is-too-long = Das Skript ist zu lang: Picacho lädt Skripte bis zu { $kb } KB hoch.

sync-sieve-the-script-has-a-control-character = Das Skript enthält ein Steuerzeichen, das Sieve nicht erlaubt.

sync-sieve-parse-the-script-has-something-where-a = Das Skript enthält etwas, wo ein Befehl stehen sollte.

sync-sieve-parse-a-block-in-the-script-isnt = Ein Block im Skript ist nicht geschlossen.

sync-sieve-parse-a-command-in-the-script-doesnt = Ein Befehl im Skript endet nicht mit ; oder einem Block.

sync-sieve-parse-a-list-in-the-script-isnt = Eine Liste im Skript ist nicht richtig geschrieben.

sync-sieve-parse-a-test-list-in-the-script = Eine Bedingungsliste im Skript ist nicht richtig geschrieben.

sync-sieve-parse-the-script-has-something-where-a-2 = Das Skript enthält etwas, wo eine Bedingung stehen sollte.

sync-sieve-parse-the-script-has-an-unmatched-closing = Das Skript enthält eine schließende Klammer ohne Gegenstück.

sync-smtp-the-address-this-message-is-from = Die Absendeadresse dieser Nachricht wurde aus { $email } entfernt (Einstellungen → Senden). Wählen Sie unter „Von“ eine andere.

sync-smtp-the-address-in-from-isnt-valid = Die Adresse unter „Von“ ist ungültig.

sync-smtp-add-at-least-one-recipient = Fügen Sie mindestens einen Empfänger hinzu.

sync-smtp-isnt-a-valid-address = „{ $to }“ ist keine gültige Adresse.

sync-smtp-enter-a-valid-reply-to-address = Geben Sie eine gültige Antwortadresse ein.

sync-smtp-the-picture-cant-be-read = Das Bild { $path } kann nicht gelesen werden.

sync-smtp-attachments-are-too-large-to-send = Die Anhänge sind zu groß für den Versand per E-Mail. Teilen Sie sie stattdessen per Link.

sync-smtp-the-attachment-cant-be-read = Der Anhang { $path } kann nicht gelesen werden.

sync-smtp-the-outgoing-server-closed-the-connection = Der Postausgangsserver hat die Verbindung geschlossen.

sync-smtp-the-outgoing-server-sent-an-invalid = Der Postausgangsserver hat eine ungültige Antwort gesendet.

sync-smtp-invalid-smtp-command = Ungültiger SMTP-Befehl

sync-smtp-offers-no-sign-in-method-picacho = { $host } bietet keine Anmeldemethode an, die Picacho unterstützt.

sync-smtp-offers-no-sign-in-method-it-offers = { $host } bietet keine Anmeldemethode an, die Picacho unterstützt (angeboten wird { $methods }).

sync-smtp-no-reply-to-the-message = Keine Antwort auf die Nachricht

sync-smtp-tls-with-failed = TLS mit { $host } fehlgeschlagen: { $error }

sync-smtp-refused-the-connection = { $host } hat die Verbindung abgelehnt: { $explained }

sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } bietet auf Port { $port } kein STARTTLS an; Picacho sendet nur über verschlüsselte Verbindungen. Wenn dieser Server von Anfang an TLS verwendet, schalten Sie dafür „TLS von Anfang an“ ein.

sync-smtp-refused-starttls = { $host } hat STARTTLS abgelehnt: { $explained }

sync-smtp-unexpected-data-from-before-encryption-started = Unerwartete Daten von { $host } vor Beginn der Verschlüsselung; es wurde nichts gesendet.

sync-smtp-the-message-went-to-its-other = Die Nachricht ging an ihre anderen Empfänger, aber nicht an { $address }.

sync-smtp-this-message-is-with-its-attachments = Diese Nachricht ist mit ihren Anhängen { $size } groß; { $host } nimmt bis zu { $limit } an. Entfernen Sie einen Anhang oder teilen Sie ihn per Link.

sync-smtp-cant-promise-this-message-stays-encrypted = { $host } kann nicht zusichern, dass diese Nachricht durchgehend verschlüsselt bleibt (er bietet kein REQUIRETLS an), daher wurde sie nicht gesendet. Schalten Sie „Verschlüsselung bei der Übertragung verlangen“ aus (Einstellungen → { $email } → Senden), um sie trotzdem zu senden.

sync-smtp-cant-send-to-or-from-addresses = { $host } kann nicht an oder von Adressen mit Akzenten oder nicht-lateinischen Buchstaben senden (kein SMTPUTF8).

sync-smtp-the-message-went-to-some-recipients = Die Nachricht ging nur an einige Empfänger.

sync-smtp-refused-to-start-another-message = { $host } hat abgelehnt, eine weitere Nachricht zu beginnen: { $explained }

sync-smtp-the-server-refused-the-recipient = Der Server hat den Empfänger { $to } abgelehnt.

sync-smtp-the-message-went-to-some-recipients-2 = Die Nachricht ging an einige Empfänger, aber der Server hat { $to } abgelehnt.

sync-smtp-took-none-of-this-messages-recipients = { $host } hat keinen der Empfänger dieser Nachricht angenommen (zu viele).

sync-smtp-isnt-a-valid-address-2 = „{ $address }“ ist keine gültige Adresse.

sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } kann nicht zusichern, dass diese Nachricht durchgehend verschlüsselt bleibt (kein REQUIRETLS), daher wurde sie nicht gesendet.

sync-smtp-this-message-is-accepts-up-to = Diese Nachricht ist { $size } groß; { $host } nimmt bis zu { $limit } an.

sync-smtp-cant-send-to-this-address-no = { $host } kann nicht an diese Adresse senden (kein SMTPUTF8).

sync-smtp-cant-take-this-messages-8-bit = { $host } kann den 8-Bit-Inhalt dieser Nachricht nicht annehmen (kein 8BITMIME).

sync-smtp-isnt-a-valid-address-3 = „{ $address }“ ist keine gültige Adresse.

sync-smtp-the-server-refused-to-send-from = Der Server hat abgelehnt, von { $address } zu senden: { $explained }

sync-smtp-the-server-refused-the-recipient-2 = Der Server hat den Empfänger { $address } abgelehnt: { $explained }

sync-smtp-enter-valid-recipient-email-addresses-separated = Geben Sie gültige E-Mail-Adressen der Empfänger ein, durch Kommas getrennt

sync-smtp-the-outgoing-server-cant-hold-this = Der Postausgangsserver kann diese Nachricht nicht bis zu ihrem Termin zurückhalten.

sync-smtp-mb = { $megabytes } MB

sync-smtp-that-mailbox-doesnt-exist = Dieses Postfach existiert nicht

sync-smtp-that-domain-doesnt-exist-or-takes = Diese Domain existiert nicht oder nimmt keine E-Mails an

sync-smtp-that-address-isnt-valid = Diese Adresse ist ungültig

sync-smtp-that-person-has-moved-and-no = Diese Person ist umgezogen und erhält dort keine E-Mails mehr

sync-smtp-the-server-wont-send-from-this = Der Server sendet nicht von dieser Adresse

sync-smtp-that-domain-takes-no-mail-null = Diese Domain nimmt keine E-Mails an (Null-MX)

sync-smtp-that-mailbox-isnt-taking-mail-now = Dieses Postfach nimmt gerade keine E-Mails an

sync-smtp-that-mailbox-is-full = Dieses Postfach ist voll

sync-smtp-the-message-is-too-large = Die Nachricht ist zu groß

sync-smtp-the-servers-storage-is-full = Der Speicher des Servers ist voll

sync-smtp-the-recipients-server-couldnt-be-reached = Der Server des Empfängers war nicht erreichbar

sync-smtp-the-recipients-domain-couldnt-be-routed = Die Domain des Empfängers konnte nicht angesteuert werden

sync-smtp-too-many-recipients-for-one-message = Zu viele Empfänger für eine Nachricht

sync-smtp-the-server-cant-take-this-messages = Der Server kann das Format dieser Nachricht nicht annehmen

sync-smtp-the-server-refused-this-by-its = Der Server hat dies aufgrund seiner Richtlinie abgelehnt

sync-smtp-the-sign-in-wasnt-accepted = Die Anmeldung wurde nicht akzeptiert

sync-smtp-this-account-is-disabled = Dieses Konto ist deaktiviert

sync-smtp-spf-says-this-server-may-not = Laut SPF darf dieser Server nicht für diese Adresse senden

sync-smtp-the-message-failed-the-receiving-servers = Die Nachricht hat die Absenderprüfungen des empfangenden Servers nicht bestanden

sync-smtp-the-server-cant-keep-the-message = Der Server kann die Nachricht nicht durchgehend verschlüsselt halten

sync-smtp-the-server-cant-take-this-now = Der Server kann dies gerade nicht annehmen; vielleicht später

sync-smtp-the-outgoing-server-refused-ehlo = Der Postausgangsserver hat EHLO abgelehnt: { $explained }

sync-smtp-refused-the-sign-in-with = { $host } hat die Anmeldung mit { $name } abgelehnt: { $why }

sync-smtp-the-server-refused-the-message = Der Server hat die Nachricht abgelehnt: { $explained }

sync-smtp-the-server-couldnt-fetch-the-message = Der Server konnte die zu sendende Nachricht nicht abrufen: { $explained }

sync-smtp-smtp-delivery-failed-your-draft-has = SMTP-Versand fehlgeschlagen. Ihr Entwurf bleibt erhalten; prüfen Sie die Server- und Kontoeinstellungen.

sync-smtp-the-server-refused-to-send-from-2 = Der Server hat abgelehnt, von { $from } zu senden: { $explained }

sync-smtp-encrypted-mail-with-bcc-cant-be = Verschlüsselte E-Mails mit Bcc können nicht über { $service } gesendet werden, ohne zu zeigen, wer eine Bcc erhalten hat. Senden Sie sie separat an diese Empfänger, oder schalten Sie „Verschlüsseln“ aus.

sync-stream-mail-server-response-exceeds-the-32 = Die Antwort des Mailservers überschreitet die Grenze von 32 MB für Sitzungsbefehle


sync-stream-compressed-imap-stream = Komprimierter IMAP-Stream: { $error }

sync-stream-the-server-ended-compression = der Server hat die Komprimierung beendet

sync-websocket-the-jmap-server-agreed-to-more = Der JMAP-Server hat mehr als einer WebSocket-Erweiterung zugestimmt.

sync-websocket-the-jmap-server-turned-on-a = Der JMAP-Server hat eine WebSocket-Erweiterung eingeschaltet, die nicht angefordert wurde.

sync-websocket-the-jmap-server-asked-for-a = Der JMAP-Server hat ein kleineres Komprimierungsfenster verlangt, als Picacho verwendet.

sync-websocket-the-jmap-server-agreed-to-websocket = Der JMAP-Server hat der WebSocket-Komprimierung mit einer Einstellung zugestimmt, die Picacho nicht kennt.

sync-websocket-the-jmap-server-agreed-to-websocket-2 = Der JMAP-Server hat der WebSocket-Komprimierung ohne das Angeforderte zugestimmt.

sync-websocket-the-jmap-server-sent-a-websocket = Der JMAP-Server hat eine WebSocket-Nachricht gesendet, die sich nicht entpacken lässt.

sync-websocket-the-jmap-server-sent-too-large = Der JMAP-Server hat eine zu große WebSocket-Nachricht gesendet.

sync-websocket-the-websocket-address-isnt-valid = Die WebSocket-Adresse ist ungültig.

sync-websocket-the-websocket-address-doesnt-use-wss = Die WebSocket-Adresse verwendet kein wss://.

sync-websocket-the-websocket-address-has-no-host = Die WebSocket-Adresse hat keinen Host.

sync-websocket-tls-with-failed = TLS mit { $host } fehlgeschlagen: { $error }

sync-websocket-the-jmap-servers-websocket-address-isnt = Die WebSocket-Adresse des JMAP-Servers ist ungültig.

sync-websocket-the-jmap-server-no-longer-accepts = Der JMAP-Server akzeptiert die Anmeldung nicht mehr.

sync-websocket-the-jmap-server-didnt-open-the = Der JMAP-Server hat den WebSocket nicht geöffnet: { $reply }

sync-websocket-the-jmap-servers-websocket-answer-is = Die WebSocket-Antwort des JMAP-Servers ist zu lang.

sync-websocket-the-jmap-servers-answer-didnt-upgrade = Die Antwort des JMAP-Servers hat nicht auf WebSocket umgestellt.

sync-websocket-the-jmap-servers-websocket-answer-doesnt = Die WebSocket-Antwort des JMAP-Servers passt nicht zur Anfrage.

sync-websocket-the-jmap-server-didnt-agree-to = Der JMAP-Server hat nicht zugestimmt, JMAP über den WebSocket zu sprechen.

sync-websocket-the-jmap-server-sent-a-websocket-2 = Der JMAP-Server hat einen WebSocket-Frame mit gesetzten reservierten Bits gesendet.

sync-websocket-the-jmap-server-sent-a-masked = Der JMAP-Server hat einen maskierten WebSocket-Frame gesendet.

sync-websocket-the-jmap-server-sent-an-invalid = Der JMAP-Server hat einen ungültigen WebSocket-Steuerframe gesendet.

sync-websocket-the-jmap-server-sent-a-websocket-3 = Der JMAP-Server hat eine WebSocket-Fortsetzung ohne Nachricht gesendet.

sync-websocket-the-jmap-server-started-a-websocket = Der JMAP-Server hat eine WebSocket-Nachricht innerhalb einer anderen begonnen.

sync-websocket-the-jmap-server-sent-a-binary = Der JMAP-Server hat eine binäre WebSocket-Nachricht gesendet.

sync-websocket-the-jmap-server-sent-text-that = Der JMAP-Server hat Text gesendet, der kein UTF-8 ist.

sync-websocket-the-jmap-server-sent-an-unknown = Der JMAP-Server hat einen unbekannten WebSocket-Frame gesendet.

sync-wire-mail-server-response-exceeds-the-32 = Die Antwort des Mailservers überschreitet die Grenze von 32 MB für Sitzungsbefehle

sync-wire-mail-server-command-timed-out = Zeitüberschreitung beim Befehl an den Mailserver

sync-rest-it-no-longer-exists-at-the = Es existiert nicht mehr auf dem Server.

sync-rest-your-sign-in-expired-reconnect-the = Ihre Anmeldung ist abgelaufen. Verbinden Sie das Konto in den Einstellungen erneut.

sync-rest-the-server-pointed-elsewhere = { $service } hat woandershin verwiesen; die Anfrage wurde nicht gesendet.

sync-rest-couldnt-reach = { $service } war nicht erreichbar. Prüfen Sie Ihre Verbindung.

sync-rest-didnt-accept-the-sign-in = { $service } hat die Anmeldung nicht akzeptiert: { $message }

sync-rest-is-limiting-requests = { $service } begrenzt Anfragen ({ $status }); Picacho versucht es später erneut.

sync-rest-answered = { $service } antwortete { $status }: { $message }

sync-rest-the-answer-was-too-large = Die Antwort des Servers war zu groß.

sync-gmail-gmail-left-a-request-unanswered = Gmail hat einen Teil einer Anfrage nicht beantwortet. Versuchen Sie es erneut.

sync-gmail-gmail-sent-no-source = Gmail hat den Quelltext der Nachricht nicht gesendet.

sync-gmail-gmail-answered-a-batch-in-a = Gmail hat in einer Form geantwortet, die Picacho nicht liest.

sync-graph-signed-or-encrypted-mail-this-large = So große signierte oder verschlüsselte E-Mails können nicht am Stück über Microsoft 365 gesendet werden: Schalten Sie die Formatierung aus (dann geht sie als Inline-PGP), senden Sie die Dateien separat, oder schalten Sie „Signieren“ und „Verschlüsseln“ aus.

sync-graph-microsoft-gave-nowhere-to-upload = Microsoft 365 hat keinen Ort zum Hochladen des Anhangs genannt.

sync-graph-the-message-is-too-large-to = Die Nachricht ist zu groß, um sie bei Microsoft 365 am Stück zu speichern.

sync-ews-couldnt-reach-the-exchange-server = Der Exchange-Server unter { $url } war nicht erreichbar. Prüfen Sie Ihre Verbindung.

sync-ews-exchange-didnt-accept-the-sign-in = Exchange hat die Anmeldung nicht akzeptiert. Prüfen Sie den Benutzernamen (DOMÄNE\name oder name@domain) und das Passwort.

sync-ews-this-server-accepts-only-basic-sign-in = Dieser Exchange-Server akzeptiert nur die Basic-Anmeldung, die Ihr Passwort selbst statt eines Nachweises sendet. Wenn Sie dem Server vertrauen, schalten Sie „Basic-Anmeldung erlauben“ ein und versuchen Sie es erneut.

sync-ews-basic-sign-in-is-only-sent-over-https = Die Basic-Anmeldung sendet Ihr Passwort selbst, daher verwendet Picacho sie nur mit dem eigenen Exchange-Server des Kontos über HTTPS.

sync-ews-exchange-wont-hold-the-stream-open = Exchange (oder etwas auf dem Weg dorthin) beendet das Warten auf neue E-Mails sofort; der Posteingang wird stattdessen alle halbe Minute geprüft.

sync-ews-exchange-answered = Exchange antwortete { $status }: { $message }
sync-activesync-folders-changed = Die Ordner auf dem Server haben sich geändert. Versuchen Sie es erneut.
sync-activesync-device-not-allowed = Exchange lässt Picacho dieses Postfach nicht synchronisieren. Ihre Organisation muss dieses Gerät eventuell zulassen.
sync-activesync-wipe-requested = Ihre Organisation hat verlangt, dieses Gerät zu löschen. Picacho hat das nicht getan und synchronisiert dieses Konto nicht mehr.
sync-activesync-policy-refused = Ihre Organisation verlangt ein Gerätekennwort oder eine Verschlüsselung, die Picacho nicht durchsetzt.
# $status: a number the server answered with
sync-activesync-answered = Exchange ActiveSync antwortete mit Status { $status }.
sync-activesync-not-offered = Dieser Server bietet kein Exchange ActiveSync an.

sync-feed-isnt-a-calendar-address = { $url } ist keine Kalenderadresse: Sie beginnt mit webcal://, https:// oder http://.

sync-feed-couldnt-reach = { $host } war nicht erreichbar

sync-feed-answered = { $host } antwortete { $status }

sync-feed-is-too-large = Der Kalender unter { $host } ist zu groß zum Abonnieren.

sync-feed-isnt-a-calendar = Was { $host } gesendet hat, ist kein Kalender.

sync-feed-proton-booking-page = Das ist eine Buchungsseite von Proton Calendar, um im Browser eine Zeit zu buchen, kein Kalender zum Abonnieren. Der öffentliche Link eines Proton-Kalenders endet auf calendar.ics.

sync-google-youre-not-a-guest-of-this-event = Google führt Sie nicht als Gast dieses Termins.

sync-google-photo-too-large = Das Foto dieses Kontakts ist zu groß, um es an Google zu senden. Verwenden Sie ein kleineres.

sync-google-photo-unreadable = Das Foto dieses Kontakts ist kein Bild, das Picacho lesen kann, daher wird es nicht an Google gesendet.

sync-proton-pim-proton-answered = Proton antwortete { $status } (Code { $code }): { $message }

sync-proton-pim-this-contact-couldnt-be-read-whole = Ein Teil dieses Proton-Kontakts konnte hier nicht gelesen oder verifiziert werden, daher wird er hier nicht geändert: Beim Speichern ginge dieser Teil verloren. Bearbeiten Sie ihn in Proton Mail.

sync-proton-pim-proton-didnt-take-the-contact = Proton hat den Kontakt nicht angenommen: { $message }

sync-proton-pim-proton-didnt-take-the-event = Proton hat den Termin nicht angenommen: { $message }

sync-proton-pim-this-calendars-keys-couldnt-be = Die Schlüssel dieses Kalenders konnten nicht entsperrt werden.

sync-proton-pim-this-proton-calendar-is-read-only = Dieser Proton-Kalender ist schreibgeschützt.

sync-proton-pim-proton-didnt-delete-the-contact = Proton hat den Kontakt nicht gelöscht.

sync-proton-calendar-not-a-proton-id = Proton hat mit einer Kennung geantwortet, die Picacho nicht annimmt.

sync-proton-calendar-name-too-long = Der Name eines Proton-Kalenders hat höchstens { $most } Zeichen.

sync-proton-calendar-no-address-for-a-calendar = Dieses Proton-Konto hat keine Adresse, die einen Kalender haben kann.

sync-proton-calendar-not-an-address = Proton akzeptiert { $email } nicht als Adresse eines Gastes.

sync-proton-calendar-too-many-guests = Ein Termin in Proton Calendar hat höchstens { $most } Gäste.

sync-proton-calendar-uid-unusable = Die Kennung dieses Termins kann in Proton Calendar nicht beibehalten werden.

sync-proton-calendar-not-an-answer = Proton Calendar akzeptiert Zusagen, Vielleicht und Absagen als Antworten.

sync-proton-calendar-not-a-guest = Proton Calendar führt Sie nicht als Gast dieses Termins.

sync-proton-aliases-this-sign-in-has-no-pass-access = Proton hat der Anmeldung von Picacho keinen Zugriff auf Proton Pass gegeben, wo Proton seine Aliasse speichert (fehlend: { $missing }).

sync-proton-aliases-pass-has-an-extra-password = Proton hat Proton Pass für diese Sitzung abgelehnt (Code 9108): Es braucht das zusätzliche Pass-Passwort des Kontos (geben Sie es beim Proton-Konto unter Einstellungen → Weiterleitung ein), oder, ohne eines, eine Registrierung, der Proton Pass-Zugriff gibt.

sync-proton-aliases-the-pass-extra-password-is-wrong = Proton hat das zusätzliche Proton-Pass-Passwort nicht akzeptiert.

sync-proton-aliases-pass-is-locked = Proton Pass ist für diese Sitzung mit einer PIN gesperrt. Entsperren Sie es in Proton Pass und versuchen Sie es dann erneut.

sync-proton-aliases-this-registration-has-no-pass-access = Proton gibt der Sitzung, die Picacho für Proton Pass verwendet ({ $app }), keinen Pass-Zugriff, und das Konto hat kein zusätzliches Pass-Passwort, das ihn geben würde. Ihre Scopes: { $scopes }.

sync-proton-aliases-sign-in-to-proton-pass = Melden Sie sich bei Proton Pass an, um diese Aliasse zu verwalten.

sync-proton-aliases-proton-ended-the-pass-session = Proton hat die Proton-Pass-Sitzung beendet. Melden Sie sich erneut bei Proton Pass an, um diese Aliasse zu verwalten.

sync-proton-aliases-addresses-dont-have-that = { $email } ist eine der eigenen Proton-Adressen des Kontos, die das nicht haben; nur die Aliasse von Proton Pass haben es.

sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = Proton lässt dieses Konto keine Adressen löschen. Schalten Sie sie stattdessen aus.

sync-proton-aliases-not-a-proton-alias = { $email } ist keiner der Aliasse dieses Proton-Kontos.

sync-proton-aliases-not-a-proton-contact = Dieser Kontakt gehört zu keinem Proton-Alias.

sync-proton-aliases-not-a-proton-mailbox = Das ist keines der Alias-Postfächer von Proton.

sync-proton-aliases-a-pass-key-wouldnt-open = Ein Proton-Pass-Schlüssel konnte mit den Schlüsseln dieses Kontos nicht geöffnet werden.

sync-proton-aliases-proton-wont-make-more-aliases = Proton erstellt mit diesem Tarif keine weiteren Aliasse.

sync-proton-aliases-proton-no-longer-offers-that-domain = Proton bietet diese Domain nicht mehr an. Wählen Sie eine andere.

sync-proton-aliases-proton-has-no-mailbox-to-forward = Proton hat kein Postfach, an das der Alias weiterleiten könnte.

sync-proton-aliases-the-new-alias-was-made-but = Der neue Alias wurde erstellt, aber die Antwort von Proton konnte nicht gelesen werden. Aktualisieren Sie, um ihn zu sehen.

sync-proton-aliases-proton-didnt-give-a-reverse-alias = Proton hat keine Adresse geliefert, um an { $contact } zu schreiben.

sync-sieve-smaller-than-kb = Kleiner als (KB)

sync-sieve-has-attachments = Hat Anhänge

sync-dav-the-server-didnt-add-it = Der Server hat es nicht hinzugefügt.

sync-dav-the-server-didnt-say-where-it = Der Server hat nicht angegeben, wo er es abgelegt hat.

sync-dav-that-name-cant-be-used = Dieser Name kann nicht verwendet werden.

sync-dav-the-server-didnt-change-the-binding = Der Server hat es nicht verschoben oder verknüpft.

sync-dav-that-would-put-a-collection-inside = Damit läge eine Sammlung in sich selbst.

sync-dav-something-already-has-that-name = Dort hat bereits etwas diesen Namen.

sync-dav-acl-that-conflicts-with-access-the = Das widerspricht einem Zugriff, den der Server fest vorgibt.

sync-dav-acl-the-server-only-takes-simpler = Der Server akzeptiert nur einfachere Freigaben als diese.

sync-dav-acl-the-server-doesnt-offer-that = Der Server bietet diese Art von Zugriff nicht an.

sync-dav-acl-the-server-doesnt-know-that = Der Server kennt diese Person nicht.

sync-dav-acl-the-server-requires-an-entry = Der Server verlangt einen Zugriff, den er für sich selbst behält.

sync-dav-acl-the-server-didnt-change-who = Der Server hat nicht geändert, wer Zugriff hat.

sync-jcal-the-data-is-malformed = Die Kalender- oder Kontaktdaten sind fehlerhaft.

sync-tzdist-the-answer-is-too-large = Die Antwort des Zeitzonendienstes ist zu groß.

sync-tzdist-the-address-isnt-valid = Die Adresse des Zeitzonendienstes ist ungültig.

sync-tzdist-the-address-must-start-with-https = Die Adresse des Zeitzonendienstes muss mit https:// beginnen.

sync-tzdist-the-service-pointed-elsewhere = Der Zeitzonendienst hat auf eine andere Website verwiesen.

sync-tzdist-couldnt-reach-the-time-zone-service = Der Zeitzonendienst war nicht erreichbar.

sync-tzdist-the-service-doesnt-have-that-zone = Der Zeitzonendienst hat diese Zeitzone nicht.

sync-tzdist-the-service-answered = Der Zeitzonendienst antwortete { $status }.

sync-tzdist-the-services-answer-couldnt-be-read = Die Antwort des Zeitzonendienstes konnte nicht gelesen werden.

sync-tzdist-the-service-doesnt-offer-time-zones = Der Zeitzonendienst bietet keine Zeitzonen an.

sync-caldav-share-type-a-name-or-address = Geben Sie einen Namen oder eine Adresse ein.

sync-caldav-share-the-server-didnt-keep-your-hours = Der Kalenderserver hat Ihre Arbeitszeiten nicht gespeichert.

sync-ical-participants = Teilnehmende

sync-ical-places = Orte

sync-ical-resources = Ressourcen

sync-ical-links = Links

sync-ical-about = Über

sync-ical-in-the-calendar = { $calendar ->
    [hebrew] im hebräischen Kalender
    [chinese] im chinesischen Kalender
    [dangi] im koreanischen Kalender
    [ethiopic] im äthiopischen Kalender
    [ethioaa] im äthiopischen Kalender
    [coptic] im koptischen Kalender
    [persian] im persischen Kalender
    [indian] im indischen Nationalkalender
    [buddhist] im buddhistischen Kalender
    [japanese] im japanischen Kalender
    [roc] im Minguo-Kalender
    [julian] im julianischen Kalender
    [islamic] im islamischen Kalender
    [islamic-civil] im islamischen Kalender
    [islamic-tbla] im islamischen Kalender
    [islamic-rgsa] im islamischen Kalender
    [islamic-umalqura] im islamischen Kalender (Umm al-Qura)
   *[other] im Kalender { $calendar }
}

sync-caldav-this-calendar-cant-repeat-events-in = Dieser Kalender kann Termine nicht nach dem Kalender { $calendar } wiederholen.

sync-webpush-the-push-message-is-malformed = Eine Push-Nachricht vom Server ist fehlerhaft.

sync-webpush-the-push-message-couldnt-be-decrypted = Eine Push-Nachricht vom Server konnte nicht entschlüsselt werden.

sync-jmap-push-the-push-address-isnt-valid = Die Push-Adresse ist keine gültige https://-Adresse.

sync-jmap-push-the-server-refused-the-subscription = Der JMAP-Server hat das Push-Abonnement abgelehnt: { $reason }

sync-imap-extra-that-filter-name-cant-be-used = Dieser Name kann nicht verwendet werden.

sync-imap-extra-the-server-didnt-sign-out = Der IMAP-Server hat sich nicht abgemeldet.

sync-imap-extra-the-server-wont-run-scripts-for = Der Server führt für diesen Ordner keine Filter aus.

sync-imap-this-accounts-mail-is-on = Die E-Mails dieses Kontos liegen auf { $host }. Ändern Sie den Posteingangsserver darauf.

sync-imap-that-folder-is-kept-on-another = Dieser Ordner wird auf einem anderen Server gespeichert.

sync-smtp-thats-not-a-domain-name = Das ist kein Domainname.

sync-smtp-the-server-cant-start-delivering-queued = { $host } kann nicht gebeten werden, wartende E-Mails zuzustellen (kein ETRN).

sync-smtp-the-server-refused-to-deliver-queued = Der Server hat abgelehnt, die wartenden E-Mails zuzustellen: { $explained }

sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } reicht E-Mails nicht auf Anforderung weiter (kein ATRN).

sync-smtp-odmr-the-relay-refused = Das Relay hat abgelehnt, die E-Mails zu übergeben: { $explained }

sync-smtp-odmr-the-relay-closed-the-connection = Das Relay hat die Verbindung geschlossen.

sync-smtp-odmr-a-relayed-message-is-too-large = Eine weitergereichte Nachricht ist zu groß.

sync-smtp-odmr-the-relay-sent-too-many-messages = Das Relay hat zu viele Nachrichten auf einmal gesendet.

sync-ical-related-to = Bezogen auf

sync-ical-related = { $kind } { $target }

sync-ical-related-with-gap = { $kind } { $target } ({ $minutes } Min.)

sync-ical-groups = Gruppen

sync-ical-data = Daten

sync-smtp-mtqp-not-a-tracking-server = Der Server hat nicht wie ein Nachrichtenverfolgungsserver geantwortet.

sync-smtp-mtqp-the-server-closed-the-connection = Der Verfolgungsserver hat die Verbindung geschlossen.

sync-smtp-mtqp-the-answer-is-too-long = Die Antwort des Verfolgungsservers ist zu lang.

sync-smtp-mtqp-refused = { $host } hat abgelehnt, E-Mails zu verfolgen: { $explained }

sync-smtp-mtqp-wouldnt-say = { $host } wollte nicht sagen, was aus der Nachricht geworden ist: { $explained }

sync-smtp-mtqp-data-before-encryption = { $host } hat vor Beginn der Verschlüsselung Daten gesendet.

sync-smtp-mtqp-couldnt-find = Der Verfolgungsserver { $host } wurde nicht gefunden.

sync-smtp-mtqp-couldnt-connect = Verbindung mit dem Verfolgungsserver { $host } fehlgeschlagen: { $error }

sync-smtp-mtqp-not-tracked = Diese Nachricht wurde nicht mit Verfolgung gesendet.

sync-ldap-the-directory-sent-an-answer = Das Verzeichnis hat eine Antwort gesendet, die nicht gelesen werden konnte.

sync-ldap-an-answer-from-the-directory-was-too-large = Eine Antwort des Verzeichnisses war zu groß zum Lesen.

sync-ldap-isnt-a-search-filter = „{ $filter }“ ist kein Suchfilter wie (objectClass=person).

sync-ldap-isnt-an-ldap-address = „{ $url }“ ist keine Verzeichnisadresse wie ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-the-address-asks-for-an-extension = Die Verzeichnisadresse verlangt die Erweiterung { $name }, die Picacho nicht unterstützt.

sync-ldap-the-directory-didnt-accept-the-user = Das Verzeichnis hat Benutzername oder Passwort nicht akzeptiert.

sync-ldap-the-directory-wants-a-stronger-sign = Das Verzeichnis verlangt über diese Verbindung eine stärkere Anmeldung als ein Passwort.

sync-ldap-the-directory-has-no-entry = Das Verzeichnis hat keinen Eintrag { $base }. Prüfen Sie den Basis-DN in seiner Adresse.

sync-ldap-the-directory-doesnt-let-this-user = Das Verzeichnis lässt diesen Benutzer seine Personen nicht lesen.

sync-ldap-the-directory-sent-picacho-to-another = Das Verzeichnis hat Picacho an einen anderen Server verwiesen ({ $to }). Verwenden Sie stattdessen die Adresse dieses Servers.

sync-ldap-the-directory-is-busy-or-unavailable = Das Verzeichnis ist beschäftigt oder nicht verfügbar: { $message }

sync-ldap-the-directory-answered = Das Verzeichnis antwortete mit Fehler { $code }: { $message }

sync-ldap-the-directory-closed-the-connection = Das Verzeichnis hat die Verbindung geschlossen. { $message }

sync-ldap-couldnt-connect-securely-to-the-directory = Es konnte keine sichere Verbindung mit dem Verzeichnis hergestellt werden: { $error }

sync-ldap-a-client-certificate-needs-tls = Die Anmeldung mit einem Client-Zertifikat erfordert eine verschlüsselte Verbindung: eine ldaps://-Adresse oder ein Verzeichnis mit StartTLS.

sync-ldap-the-directory-doesnt-offer-starttls = Das Verzeichnis bietet kein StartTLS an, daher kann seine Verbindung nicht verschlüsselt werden. Verwenden Sie eine ldaps://-Adresse, falls es eine hat. { $message }

sync-ldap-sign-in-with-both-a-user-and = Geben Sie sowohl einen Benutzer (einen DN oder user@domain für Active Directory) als auch ein Passwort an, oder keines von beiden, um das Verzeichnis ohne Anmeldung zu lesen.

sync-ldap-the-directory-didnt-say-where-its = Das Verzeichnis hat nicht angegeben, wo seine Personen sind. Fügen Sie seiner Adresse einen Basis-DN hinzu, etwa ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-type-part-of-a-name-or-address = Geben Sie einen Teil eines Namens oder einer Adresse ein, um das Verzeichnis danach zu durchsuchen.

sync-ldap-no-directory-server-was-found = Es wurde kein Verzeichnisserver gefunden.

sync-ldap-name-the-directorys-server-or-its = Nennen Sie den Server des Verzeichnisses (ldaps://ldap.example.com), geben Sie einen Basis-DN mit seiner Domain an (ldap:///dc=example,dc=com) oder melden Sie sich als user@domain an, damit er gefunden werden kann.

sync-ldap-the-current-password-is-wrong = Das aktuelle Passwort ist falsch.

sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] Das Verzeichnis hat das neue Passwort abgelehnt.
       *[why] Das Verzeichnis hat das neue Passwort abgelehnt: { $message }
    }

sync-ldap-the-directory-doesnt-let-you-change = Das Verzeichnis lässt Sie dieses Passwort nicht ändern.

sync-ldap-changing-the-password-needs-encryption = Das Passwort kann nur über eine verschlüsselte Verbindung geändert werden.

sync-ldap-the-directory-doesnt-change-passwords = Das Verzeichnis bietet das Ändern von Passwörtern nicht an.

sync-ldap-the-directory-didnt-say-whether-the-password = Das Verzeichnis hat nicht mitgeteilt, ob das Passwort geändert wurde. Wenn das alte nicht mehr funktioniert, verwenden Sie das neue.

sync-ldap-write-a-new-password = Geben Sie ein neues Passwort ein.

sync-google-share-not-someone-to-share-with = Das ist niemand, mit dem geteilt werden kann: Geben Sie die Adresse der Person ein.

sync-google-share-its-yours-already = Es gehört bereits Ihnen; teilen Sie es mit jemand anderem.

sync-google-share-anyone = Jeder (öffentlich)

sync-google-share-everyone-at = Alle bei { $domain }

sync-google-share-contacts-arent-delegated = Google lässt dieses Konto seine Kontakte nicht delegieren: Google Workspace erlaubt das nur Konten, denen seine Administratoren es erlauben, und andere Google-Konten können es nicht.

sync-graph-share-exchange-doesnt-allow-that-access = Exchange erlaubt diesen Zugriff für diese Person nicht.

sync-graph-share-your-organization = Ihre Organisation

sync-graph-share-its-yours-already = Es gehört bereits Ihnen; teilen Sie es mit jemand anderem.

sync-graph-share-not-an-address = Geben Sie die Adresse der Person ein, mit der geteilt werden soll.

sync-ews-share-only-calendars-have-free-busy = Nur Kalender werden als Frei/Gebucht geteilt; teilen Sie dies zum Lesen oder zum Lesen und Schreiben.

sync-ews-share-no-such-folder = Exchange hat diesen Ordner nicht gefunden.

sync-ews-share-this-folder-isnt-shared = Von hier aus werden nur Kalender und Kontaktordner geteilt.

sync-ews-share-too-many-entries = Dieser Ordner ist mit mehr als { $most } Personen und Gruppen geteilt; ändern Sie seine Freigabe in Outlook.

sync-ews-share-an-entry-names-no-one = Exchange hat jemanden aufgeführt, mit dem dieser Ordner geteilt ist, ohne zu sagen, wen, daher wird seine Freigabe hier nicht geändert; ändern Sie sie in Outlook.

sync-ews-share-everyone-in-your-organization = Alle in Ihrer Organisation

sync-ews-share-people-outside-your-organization = Personen außerhalb Ihrer Organisation

sync-ews-share-its-yours-already = Es gehört bereits Ihnen; teilen Sie es mit jemand anderem.

sync-ews-share-not-an-address = Geben Sie die Adresse der Person ein, mit der geteilt werden soll.

sync-oauth-dropbox-port-busy = Eine andere App verwendet Port { $port }, an den Dropbox seine Anmeldung zurücksendet. Schließen Sie sie und versuchen Sie es erneut.

sync-oauth-dropbox-not-registered = Dieser Build von Picacho hat keinen Dropbox-App-Schlüssel (PICACHO_DROPBOX_APP_KEY unter Einstellungen → Entwickler → Konfiguration).

sync-proton-drive-no-access = Proton gibt der Sitzung, mit der sich Picacho angemeldet hat ({ $app }), keinen Zugriff auf Proton Drive. Ihre Scopes: { $scopes }.

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = Dieser Sicherheitsschlüssel ist dafür nicht eingerichtet. Verwenden Sie einen anderen oder richten Sie diesen unter Einstellungen → Datenschutz ein.

fido-secret-this-security-key-has-no-hmac-secret = Dieser Sicherheitsschlüssel kann kein Geheimnis für Picacho bewahren (ihm fehlt die FIDO2-Erweiterung hmac-secret). Die meisten FIDO2-Schlüssel haben sie, ältere reine U2F-Schlüssel nicht.

fido-secret-this-security-key-no-longer-verifies = Dieser Sicherheitsschlüssel wurde mit seiner PIN eingerichtet, hat aber jetzt keine (wurde er zurückgesetzt?). Legen Sie wieder eine PIN fest oder verwenden Sie einen anderen Schlüssel.

fido-secret-the-security-key-didnt-answer = Der Sicherheitsschlüssel hat nicht geantwortet. Versuchen Sie es noch einmal.

sync-smtp-the-plus-address-tag-isnt-valid = „{ $tag }“ kann kein Plus-Adressen-Tag sein: Buchstaben, Ziffern, „-“, „_“ oder „.“ verwenden, bis zu 40, an einer Adresse ohne eigenes „+“.

sync-dav-server-collections-made-elsewhere = Kalender, Aufgabenlisten, Notizbücher und Adressbücher werden in Picacho oder bei ihrem Konto angelegt.
sync-dav-server-collections-deleted-elsewhere = Kalender, Aufgabenlisten, Notizbücher und Adressbücher werden in Picacho oder bei ihrem Konto gelöscht.
sync-dav-server-read-only = Diese Sammlung ist für diese App schreibgeschützt.
sync-dav-server-utf8 = Einträge werden als UTF-8-Text gesendet.
sync-dav-server-wrong-kind = Das ist kein Eintrag von der Art dieser Sammlung.
sync-dav-server-report-of-collection = Berichte werden bei einem Kalender oder Adressbuch angefragt.
sync-dav-server-report-not-offered = Dieser Bericht wird nicht angeboten.
sync-dav-server-this-device-only = Nur Apps auf diesem Gerät dürfen sich verbinden.
sync-dav-server-no-web-pages = Webseiten dürfen sich nicht verbinden.
sync-dav-server-sign-in = Melden Sie sich mit dem Benutzernamen und App-Passwort an, die Picacho dieser App gegeben hat.
sync-dav-server-too-large = Das ist zu groß.
sync-dav-server-wrong-password = Das ist kein App-Passwort von Picacho, oder es wurde widerrufen.
sync-dav-server-not-answered = Die Anfrage konnte nicht beantwortet werden.

sync-tuta-tuta-ended-this-session-sign-in = Tuta hat diese Sitzung beendet. Melden Sie sich erneut an.
sync-tuta-couldnt-reach-tuta = Tuta war nicht erreichbar: { $why }
sync-tuta-tuta-doesnt-accept-this-version = Tuta akzeptiert diese Version von Picacho nicht. Aktualisieren Sie Picacho.
sync-tuta-tuta-says-this-account-cant = Laut Tuta kann dieses Konto gerade nicht verwendet werden.
sync-tuta-tuta-didnt-accept-that-email = Tuta hat diese E-Mail-Adresse und dieses Passwort nicht akzeptiert.
sync-tuta-this-sign-in-has-ended = Diese Anmeldung ist beendet. Beginnen Sie erneut.
sync-tuta-enter-the-code-from-your = Geben Sie den Code aus Ihrer Authenticator-App ein.
sync-tuta-tuta-didnt-accept-that-code = Tuta hat diesen Code nicht akzeptiert. Geben Sie den aktuellen ein.
sync-tuta-this-tuta-account-has-no = Dieses Tuta-Konto hat kein Postfach.
sync-tuta-that-folder-no-longer-exists = Dieser Ordner existiert bei Tuta nicht mehr.
sync-tuta-that-attachment-is-no-longer = Dieser Anhang ist bei Tuta nicht mehr vorhanden.
sync-tuta-the-message-couldnt-be-read = Die Nachricht konnte nicht gelesen werden.
sync-tuta-isnt-one-of-this-tuta = { $from } ist keine der Adressen dieses Tuta-Kontos.
sync-tuta-these-addresses-dont-exist = Diese Adressen existieren nicht: { $addresses }
sync-tuta-this-message-is-no-longer = Diese Nachricht ist bei Tuta nicht mehr vorhanden.

sync-proton-unavailable = Diese Picacho-Kopie hat keine Proton-App-Registrierung, daher verbindet sich Proton Mail nur über Proton Mail Bridge. Sie lässt sich unter Einstellungen → Entwickler hinzufügen.
sync-tuta-unavailable = Diese Picacho-Kopie hat keine Tuta-Client-Version, daher kann Tuta Mail nicht hinzugefügt werden. Sie lässt sich unter Einstellungen → Entwickler festlegen.

sync-tuta-the-contact-couldnt-be-read = Der Kontakt konnte nicht gelesen werden.
sync-tuta-that-calendar-no-longer-exists = Dieser Kalender existiert bei Tuta nicht mehr.
sync-tuta-the-event-couldnt-be-read = Der Termin konnte nicht gelesen werden.

sync-tuta-only-shares-with-tuta-users = { $address } ist keine Tuta-Adresse. Tuta teilt Kalender nur mit Tuta-Nutzern.

sync-fido-use-a-security-key-here = Verwenden Sie hier einen Sicherheitsschlüssel.

sync-ical-travel-time = Fahrzeit

sync-ical-travel-minutes = { $minutes } Min.

sync-ical-location-reminders = Erinnerungen an einem Ort

sync-ical-on-arriving = Bei Ankunft in { $places }

sync-ical-on-leaving = Beim Verlassen von { $places }

sync-ical-on-connecting = Beim Verbinden mit dem Auto

sync-ical-on-disconnecting = Beim Verlassen des Autos

sync-ical-reminder = Erinnerung

sync-ical-formatted-notes = Formatierte Notizen

sync-ical-not-a-description = Diese Adresse liefert keine Beschreibung zum Anzeigen.

sync-imap-preauth-before-starttls = Der IMAP-Server hat STARTTLS übersprungen (PREAUTH), daher hat Picacho die unverschlüsselte Verbindung geschlossen

sync-imap-context-no-result = Der IMAP-Server hat für eine von ihm aktuell gehaltene Suche kein Ergebnis gesendet

sync-imap-context-invalid-update = Ungültige IMAP-Suchaktualisierung

sync-jmap-this-server-cant-sort-mail-so = Dieser Server kann die Post nicht so sortieren.

sync-jmap-this-folder-is-no-longer-on = Dieser Ordner ist nicht mehr auf dem Server.

sync-jmap-this-jmap-server-doesnt-share-folders = Dieser JMAP-Server teilt keine Ordner: Er hat kein Personenverzeichnis.

sync-jmap-the-server-didnt-share-the-folder = Der Server hat den Ordner nicht geteilt: { $error }

sync-jmap-this-jmap-server-takes-no-uploads = Dieser JMAP-Server nimmt keine Uploads an.

sync-jmap-this-jmap-server-offers-no-downloads = Dieser JMAP-Server bietet keine Downloads an.

sync-jmap-this-jmap-server-keeps-no-files = Dieser JMAP-Server speichert keine Dateien.

sync-jmap-the-server-didnt-keep-the-file = Der Server hat die Datei nicht behalten: { $error }

sync-jmap-the-server-has-no-place-for-files = Der Server hat keinen Ordner, in dem Picacho Dateien ablegen darf.

sync-jmap-the-file-is-too-large-to-attach = Die Datei ist zu groß zum Anhängen.

sync-jmap-this-jmap-server-doesnt-snooze = Dieser JMAP-Server stellt Post nicht selbst zurück.

sync-jmap-the-server-didnt-snooze = Der Server hat die Nachricht nicht zurückgestellt: { $error }

sync-jmap-it-changed-on-the-server-meanwhile = Es hat sich inzwischen auf dem Server geändert. Sehen Sie es sich erneut an und versuchen Sie es noch einmal.

sync-jscal-task-lists-have-no-free-busy = Aufgabenlisten werden zum Lesen oder zum Lesen und Schreiben geteilt; Frei/Beschäftigt gibt es nur bei Kalendern.

sync-jscal-enter-an-email-address = Geben Sie eine E-Mail-Adresse ein.

sync-jscal-the-server-didnt-add-the-invitation-address = Der Server hat die Adresse nicht hinzugefügt: { $error }

sync-jscal-the-server-didnt-change-the-invitation-address = Der Server hat die Adresse nicht geändert: { $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = Der Server hat die Adresse nicht entfernt: { $error }

sync-jscal-a-shared-calendar-cant-be-the-default = Ein mit Ihnen geteilter Kalender kann auf dem Server nicht Ihr Standardkalender sein.

sync-jscal-the-server-didnt-keep-the-default = Der Server hat den Standard nicht übernommen: { $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = Die Anmeldeeinstellungen des Servers müssen über https gelesen werden.

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = Die Anmeldeeinstellungen des Servers gehören zu einem anderen Server.

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = Der Server akzeptiert Anmelde-Tokens nicht so, wie Picacho sie sendet.

sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } bietet keine Anmeldung per Browser an. Verwenden Sie stattdessen ein Passwort.

sync-oauth-dav-doesnt-let-apps-register = Die Anmeldung des Servers lässt keine Registrierung von Apps zu. Geben Sie die Client-ID ein, die der Administrator für Picacho vergeben hat, oder verwenden Sie ein Passwort.

sync-oauth-dav-sign-in-to-the-server-again = Ihre Anmeldung ist abgelaufen. Melden Sie sich erneut am Server an.

sync-proton-kt-data-old = Die Key-Transparency-Daten dieser Version stammen vom { $date } und sind zu alt für eine Prüfung. Aktualisieren Sie Picacho.

sync-proton-kt-recipient-failed = { $count ->
    [one] Nicht gesendet: Key Transparency konnte die Schlüssel, die Proton für { $address } geliefert hat, nicht prüfen ({ $why }).
   *[other] Nicht gesendet: Key Transparency konnte die Schlüssel, die Proton für { $address } und { $count } weitere geliefert hat, nicht prüfen ({ $why }).
}

sync-proton-pin-mismatch = { $host } hat mit einem Zertifikat geantwortet, das nicht von Proton stammt, daher hat Picacho keine Verbindung hergestellt. Möglicherweise liest etwas in diesem Netzwerk Ihre Verbindungen mit. ({ $why })

sync-sasl-no-sign-in-can-act-as = { $host } bietet keine Anmeldemethode, die als { $name } handeln kann.

sync-proton-calendar-not-a-repeat = Dieser Termin wiederholt sich zu dieser Zeit nicht.

sync-proton-share-not-an-address = { $address } ist keine E-Mail-Adresse.

sync-proton-share-purpose-too-long = Halten Sie die Bezeichnung auf höchstens { $most } Zeichen.

sync-proton-share-only-your-own = Nur Ihre eigenen Proton-Kalender lassen sich teilen oder verlinken.

sync-proton-share-not-with-yourself = Das ist eine Ihrer eigenen Adressen.

sync-proton-share-too-many = Ein Proton-Kalender kann mit höchstens { $most } Personen geteilt werden.

sync-proton-share-not-a-proton-user = { $address } ist kein Proton-Nutzer. Proton-Kalender lassen sich nur mit Proton-Nutzern teilen.

sync-proton-share-too-many-links = Ein Proton-Kalender kann höchstens { $most } Links haben.

sync-proton-share-invitation-gone = Diese Einladung gibt es nicht mehr.

sync-proton-share-not-your-address = Dieser Kalender wurde mit einer Adresse geteilt, die nicht zu diesem Konto gehört.

sync-proton-share-not-verified = Die Signatur der Einladung passt nicht zu dem für { $from } festgehaltenen Schlüssel, daher wurde sie nicht angenommen.

sync-proton-meet-not-made = Proton Meet hat die Besprechung nicht erstellt.

sync-proton-busy-bad-range = Der abgefragte Zeitraum endet, bevor er beginnt.

sync-proton-group-needs-a-name = Geben Sie der Gruppe einen Namen.

sync-proton-group-name-too-long = Halten Sie den Gruppennamen auf höchstens { $most } Zeichen.

sync-proton-group-not-a-contact = Proton führt Gruppen getrennt von Kontakten. Legen Sie für die Gruppe einen neuen Kontakt an.

sync-proton-group-gone = Proton hat diese Gruppe nicht mehr. Lesen Sie Ihre Kontakte erneut ein.

sync-proton-group-exists = Es gibt bereits eine Gruppe namens { $name }.

sync-proton-group-only-proton-contacts = Eine Proton-Gruppe kann nur Ihre Proton-Kontakte enthalten.

sync-proton-group-not-changed = Proton hat die Gruppe nicht geändert: { $message }

sync-ical-numbered-month = { $leap ->
    [yes] Schaltmonat { $month }
   *[no] Monat { $month }
}

sync-ical-skip = { $skip ->
    [backward] (früher, wenn das Datum nicht existiert)
   *[forward] (später, wenn das Datum nicht existiert)
}

sync-dav-server-not-kept = Eigenschaften werden hier nicht gespeichert.

sync-dav-server-gone = Dieses Element gibt es nicht mehr.

sync-dav-server-not-bound = Elemente können hier nicht in mehr als einer Sammlung liegen.

sync-dav-server-sharing-off = Apps dürfen keine Sammlungen teilen. Schalten Sie es in den Einstellungen von Picacho ein.

sync-dav-server-no-free-busy = Frei/Beschäftigt-Zeiten werden hier nicht beantwortet.

sync-dav-server-no-attachments = Dateien zu Elementen werden hier nicht gespeichert.

sync-dav-server-items-only = Nur Elemente werden kopiert, verschoben und verbunden. Kalender und Adressbücher bleiben, wo sie sind.

sync-tuta-no-security-key-picacho-can-use = Keiner der Sicherheitsschlüssel dieses Kontos lässt sich hier verwenden. Bestätigen Sie die Anmeldung stattdessen auf einem anderen Gerät.

sync-tuta-tuta-didnt-accept-that-security-key = Tuta hat diesen Sicherheitsschlüssel nicht akzeptiert.

sync-tuta-not-approved-in-time = Die Anmeldung wurde nicht rechtzeitig bestätigt. Versuchen Sie es erneut.

sync-tuta-the-sign-in-was-declined = Die Anmeldung wurde abgelehnt oder ist beendet. Beginnen Sie von vorn.

sync-tuta-shared-folder-fixed = Die eigenen Ordner eines geteilten Postfachs lassen sich nicht umbenennen oder löschen.

sync-tuta-too-many-rules = Tuta erlaubt höchstens { $most } Posteingangsregeln.

sync-tuta-cant-leave-own-calendar = Dieser Kalender gehört Ihnen. Löschen Sie ihn stattdessen.

sync-tuta-list-not-an-address = { $address } ist keine E-Mail-Adresse.

sync-tuta-list-too-long = Eine Kontaktliste kann höchstens { $most } Adressen enthalten.

sync-tuta-list-name-it = Geben Sie der Kontaktliste einen Namen.

sync-tuta-list-gone = Diese Kontaktliste gibt es nicht mehr.

sync-tuta-list-read-only = Diese Kontaktliste wurde nur lesend mit Ihnen geteilt.

sync-tuta-template-name-it = Geben Sie einen Titel ein.

sync-tuta-template-too-long = Das ist zu lang, um es bei Tuta zu speichern.

sync-tuta-template-tag = Das Kürzel darf keine Leerzeichen enthalten und höchstens 64 Zeichen lang sein.

sync-tuta-template-language = Verwenden Sie einen Sprachcode wie en oder de, jeden nur einmal.

sync-tuta-template-write-it = Schreiben Sie zuerst den Text.

sync-tuta-template-gone = Das gibt es bei Tuta nicht mehr.

sync-tuta-template-group-gone = Diese Vorlagengruppe gibt es nicht mehr.

sync-tuta-template-read-only = Diese Vorlagengruppe wurde nur lesend mit Ihnen geteilt.

sync-tuta-template-not-yours-to-share = Nur der Eigentümer oder jemand, dem er es erlaubt, kann diese Vorlagengruppe teilen.

sync-proton-address-invalid = Das ist keine gültige Adresse.

sync-proton-already-sent = Proton hat diese Nachricht bereits gesendet.

sync-proton-color-invalid = Wählen Sie eine Farbe wie #3366ff.

sync-proton-domain-invalid = Das ist kein gültiger Domainname.

sync-proton-eo-too-large = Diese passwortgeschützte Nachricht ist zu groß, um sie hier zu öffnen.

sync-proton-eo-unreadable = Diese passwortgeschützte Nachricht konnte nicht gelesen werden.

sync-proton-expiration-too-soon = Wählen Sie einen Ablauf, der mindestens 15 Minuten in der Zukunft liegt.

sync-proton-hint-too-long = Halten Sie den Passworthinweis unter { $most } Zeichen.

sync-proton-import-host-invalid = Das ist kein gültiger Servername.

sync-proton-import-refused = Proton hat den Import nicht gestartet.

sync-proton-no-such-recipient = { $address } existiert nicht.

sync-proton-password-too-short = Verwenden Sie ein Passwort mit mindestens { $least } Zeichen.

sync-proton-reply-too-long = Die automatische Antwort ist zu lang.

sync-proton-schedule-in-the-past = Wählen Sie einen Zeitpunkt in der Zukunft.

sync-proton-signature-too-long = Die Signatur ist zu lang.

sync-proton-undo-too-late = Zu spät zum Rückgängigmachen: Die Nachricht wurde gesendet.

sync-proton-wrong-password = Falsches Passwort.

sync-proton-eo-reply-empty = Schreiben Sie zuerst eine Antwort.

sync-proton-eo-reply-too-long = Diese Antwort ist zu lang.

sync-proton-eo-too-many-replies = Proton nimmt keine weiteren Antworten auf diese Nachricht an.

sync-proton-sieve-problem = Zeile { $line }, Spalte { $column }: { $message }

sync-proton-security-needs-password = Proton verlangt dafür Ihr Passwort. Geben Sie es im Passwortfeld ein und versuchen Sie es erneut.

sync-proton-security-wrong-password = Proton hat dieses Passwort nicht akzeptiert.

sync-proton-security-needs-code = Proton verlangt dafür den Code aus Ihrer Authenticator-App. Geben Sie ihn neben dem Passwort ein und versuchen Sie es erneut.

sync-proton-security-no-such-level = Das ist keine Einstellung des Anmeldeprotokolls.

sync-proton-security-not-this-session = Das ist die eigene Sitzung von Picacho. Entfernen Sie das Konto, um sie zu beenden.

sync-proton-security-no-such-session = Diese Sitzung gibt es nicht mehr.

sync-proton-security-no-such-address = Diese Adresse gehört nicht mehr zu diesem Konto.

sync-proton-security-key-not-usable = Diesen Schlüssel kann Picacho nicht verwenden. Entsperren Sie ihn zuerst in den Einstellungen von Proton.

sync-proton-security-compromised-not-primary = Ein als kompromittiert markierter Schlüssel kann nicht der primäre Schlüssel sein.

sync-proton-security-primary-stays = Der primäre Schlüssel kann nicht markiert oder gelöscht werden. Machen Sie zuerst einen anderen Schlüssel zum primären.

sync-proton-security-not-a-private-key = Fügen Sie einen privaten OpenPGP-Schlüssel im Armored-Format ein.

sync-proton-security-key-passphrase-wrong = Diese Passphrase entsperrt den Schlüssel nicht.

sync-proton-security-key-unreadable = Der Schlüssel konnte nicht gelesen werden: { $why }

sync-proton-security-encryption-fixed = Proton lässt die Verschlüsselung dieser Adresse nicht ändern.

sync-proton-aliases-pass-has-no-pgp = Proton-Pass-Aliasse haben keine PGP-Einstellung: Ihre Post wird verschlüsselt in Ihrem Proton-Postfach aufbewahrt.

sync-proton-drive-no-such-item = Dieses Element ist nicht mehr in Proton Drive.

sync-proton-drive-bad-name = Dieser Name kann in Proton Drive nicht verwendet werden.

sync-proton-drive-not-a-file = Es können nur Dateien hochgeladen werden.

sync-proton-drive-download-failed = Der Download ist fehlgeschlagen.

sync-proton-drive-damaged = Die Datei kam beschädigt an und wurde deshalb nicht gespeichert.

sync-proton-pass-vault = Tresor

sync-proton-pass-username = Benutzername

sync-proton-pass-email = E-Mail

sync-proton-pass-password = Passwort

sync-proton-pass-passkeys = Passkeys

sync-proton-pass-cardholder = Karteninhaber

sync-proton-pass-card-number = Kartennummer

sync-proton-pass-expires = Läuft ab

sync-proton-pass-security-code = Sicherheitscode

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = Vollständiger Name

sync-proton-pass-phone = Telefon

sync-proton-pass-birthdate = Geburtsdatum

sync-proton-pass-organization = Organisation

sync-proton-pass-address = Adresse

sync-proton-pass-postal-code = Postleitzahl

sync-proton-pass-city = Stadt

sync-proton-pass-region = Bundesland oder Region

sync-proton-pass-country = Land

sync-proton-pass-company = Firma

sync-proton-pass-job-title = Berufsbezeichnung

sync-proton-pass-website = Website

sync-proton-pass-social-security = Sozialversicherungsnummer

sync-proton-pass-passport = Passnummer

sync-proton-pass-license = Führerscheinnummer

sync-proton-pass-public-key = Öffentlicher Schlüssel

sync-proton-pass-private-key = Privater Schlüssel

sync-proton-pass-network = Netzwerk

sync-proton-pass-alias = Alias

sync-proton-pass-too-long = Zu lang zum Speichern.

sync-proton-pass-needs-title = Geben Sie einen Titel ein.

sync-proton-pass-no-such-item = Dieser Eintrag ist nicht mehr in Proton Pass.

sync-proton-pass-change-in-pass = Ändern Sie diese Art von Eintrag in Proton Pass.

sync-tuta-bad-calendar-address = Das ist keine Kalenderadresse, die Picacho lesen kann.

sync-tuta-calendar-name-too-long = Geben Sie dem Kalender einen kürzeren Namen.

sync-tuta-too-many-reminders = Ein Kalender kann höchstens 10 Standarderinnerungen haben.

sync-tuta-not-a-domain = { $domain } ist kein Domainname.

sync-tuta-not-an-alias = { $local } kann keine Adresse beginnen. Verwenden Sie Buchstaben, Ziffern, Punkte, Bindestriche und Unterstriche.

sync-tuta-alias-not-available = { $address } ist nicht verfügbar.

sync-tuta-no-more-aliases = Ihr Tuta-Tarif hat keine weiteren Aliasse mehr.

sync-tuta-primary-stays = Die primäre Adresse lässt sich nicht ausschalten.

sync-tuta-name-too-long = Verwenden Sie einen kürzeren Namen.

sync-tuta-name-the-signature = Geben Sie der Signatur einen Namen.

sync-tuta-signature-too-long = Diese Signatur ist zu lang.

sync-tuta-choose-a-signature = Wählen Sie eine Signatur für neue Post.

sync-tuta-bad-reminder = Tuta speichert Erinnerungen in ganzen Minuten vor dem Beginn.

sync-tuta-password-too-short = Verwenden Sie ein Passwort mit mindestens { $least } Zeichen.

sync-tuta-password-too-long = Dieses Passwort ist zu lang.

sync-tuta-recipient-keys-changed = Es wurde nichts gesendet. Die Schlüssel dieser Empfänger haben sich seit Ihrer Prüfung geändert: { $addresses }

sync-tuta-message-too-large = Diese Nachricht ist zu groß für Tuta.

sync-tuta-too-many-failed-sends = Zu viele Sendungen sind fehlgeschlagen. Versuchen Sie es später erneut.

sync-tuta-no-passwords-from-shared = Ein geteiltes Postfach kann keine passwortgeschützte Post senden. Entfernen Sie das Passwort oder senden Sie von Ihrer eigenen Adresse.

sync-tuta-too-late-to-take-back = Zu spät: Tuta hat es bereits gesendet.

sync-tuta-wrong-external-password = Tuta hat dieses Passwort nicht akzeptiert.

sync-tuta-link-outdated = Dieser Link ist veraltet. Öffnen Sie den neuesten, den Sie erhalten haben.

sync-tuta-not-a-protected-link = Das ist kein Link auf eine passwortgeschützte Tuta-Nachricht.

sync-tuta-reply-empty = Schreiben Sie zuerst eine Antwort.

sync-tuta-reply-too-long = Diese Antwort ist zu lang.

sync-reply-too-many-files = Eine Antwort enthält höchstens { $most } Dateien.

sync-reply-files-too-large = Die Dateien einer Antwort umfassen höchstens { $most } MB.

sync-tuta-cant-reply-from-here = Auf diese Nachricht kann nicht aus ihrem Tuta-Postfach geantwortet werden.

sync-tuta-drive-none = Dieses Tuta-Konto hat kein Tuta Drive.

sync-tuta-drive-unreadable = Die Ordner von Tuta Drive konnten nicht entschlüsselt werden.

sync-tuta-drive-link-gone = Diese Datei wird nicht mehr aus Tuta Drive geteilt.

sync-tuta-drive-link-password-empty = Geben Sie ein Passwort für die Links ein.

sync-tuta-drive-link-password-invalid = Verwenden Sie ein kürzeres Link-Passwort ohne Tabulatoren oder Zeilenumbrüche.

sync-proton-kt-key-failed = Key Transparency konnte die Schlüssel, die Proton für { $address } geliefert hat, nicht prüfen ({ $why }).

sync-proton-drive-cant-move-there = Elemente lassen sich nur in einen anderen Ordner desselben Laufwerks verschieben.

sync-proton-pass-totp = Geheimnis des Einmalcodes

sync-proton-pass-bad-date = Schreiben Sie das Datum als JJJJ-MM-TT.

sync-proton-pass-bad-totp = Das ist weder ein Einmalcode-Geheimnis noch eine otpauth://-Adresse.

sync-proton-pass-file-too-large = Diese Datei ist zu groß, um sie hier herunterzuladen.

sync-tuta-label-name = Geben Sie einen Label-Namen ohne „/“ ein.

sync-tuta-not-a-label = Das ist ein Ordner, kein Label.

sync-tuta-label-exists = Es gibt bereits ein Label namens { $name }.

sync-tuta-other-mailbox = Ein Ordner kann nur innerhalb seines eigenen Postfachs verschoben werden.

sync-tuta-folder-holds-no-folders = Dieser Ordner kann keine anderen Ordner enthalten.

sync-tuta-unsubscribe-link = Dieser Abmelde-Link ist kein sicherer Weblink.

sync-tuta-too-many-reported = Melden Sie weniger Nachrichten auf einmal.

sync-tuta-this-session = Das ist die eigene Sitzung von Picacho. Entfernen Sie das Konto, um sie zu beenden.

sync-tuta-wrong-password = Falsches Passwort.

sync-tuta-code-doesnt-match = Dieser Code stimmt nicht überein. Prüfen Sie den Schlüssel in Ihrer App und versuchen Sie es erneut.

sync-tuta-identity-key-not-made = Tuta hat den neuen Identitätsschlüssel nicht gespeichert. Versuchen Sie es erneut.

sync-tuta-not-an-address = Geben Sie eine einzelne E-Mail-Adresse ein.

sync-tuta-fingerprint-changed = Der Schlüssel hat sich beim Vergleichen geändert. Schlagen Sie ihn erneut nach.

sync-tuta-no-identity-key = Tuta hat keinen Identitätsschlüssel für { $address }.

sync-caldav-journal-not-repeating = Diese Notiz wiederholt sich nicht.

sync-dav-sharing-the-server-didnt-share-it = Der Server hat nicht geändert, mit wem es geteilt ist.

sync-dav-sharing-invitation-gone = Diese Einladung ist nicht mehr auf dem Server.

sync-dav-sharing-the-server-didnt-take-the-answer = Der Server hat Ihre Antwort nicht angenommen.

sync-dav-sharing-invited = { $name } (eingeladen)

sync-dav-sharing-declined = { $name } (abgelehnt)

sync-dav-sharing-unknown = { $name } (dem Server unbekannt)

sync-dav-sharing-free-busy-isnt-shared-here = Dieser Server teilt Kalender zum Lesen oder Ändern, nicht nur Frei/Beschäftigt.

sync-dav-push-the-push-couldnt-be-read = Der Push des Kalenderservers konnte nicht gelesen werden.

sync-dav-push-the-server-didnt-subscribe = Der Server hat Push-Benachrichtigungen nicht abonniert.

sync-caldav-proxy-the-server-has-no-delegates = Dieser Kalenderserver kennt keine Stellvertreter.

sync-caldav-proxy-not-your-own-delegate = Sie können nicht Ihr eigener Stellvertreter sein.

sync-caldav-proxy-the-server-didnt-change-it = Der Server hat Ihre Stellvertreter nicht geändert.

sync-dav-edit-that-collection-has-it-already = Es ist dort bereits vorhanden.

sync-fido-the-key-made-an-odd-credential = Die Antwort des Schlüssels konnte nicht gelesen werden. Versuchen Sie einen anderen Schlüssel.

sync-fido-the-key-made-a-credential-for-another-site = Der Schlüssel hat für eine andere Website geantwortet.

sync-fido-the-key-cant-make-the-kind-of = Tuta braucht einen P-256-Schlüssel, und dieser Schlüssel hat eine andere Art erstellt.

sync-tuta-new-key-not-asked-for = Tuta hat nicht nach dem neuen Schlüssel gefragt.

sync-tuta-new-key-removed = Der Schlüssel wurde nicht behalten, da er sich nicht anmelden konnte: { $why }

sync-tuta-new-key-not-removed = Der Schlüssel konnte sich nicht anmelden und auch nicht wieder entfernt werden. Entfernen Sie ihn unter Anmeldung in zwei Schritten. { $why }

sync-dav-out-of-time = Die Zeit reichte nicht, um den Server fertig zu lesen.

sync-dns-address-invalid = Das ist keine Adresse für DNS über HTTPS.

sync-dns-address-not-https = Die Adresse muss mit https:// beginnen.

sync-dns-not-found = Der Name wurde nicht gefunden.

sync-dns-address-not-tls = Geben Sie den Namen des Dienstes an, etwa dns.example, oder eine tls://-Adresse.

sync-dns-tls-address-invalid = Das ist keine Adresse für DNS über TLS.

sync-dns-address-not-quic = Geben Sie den Namen des Dienstes an, etwa dns.example, oder eine quic://-Adresse.

sync-dns-quic-address-invalid = Das ist keine Adresse für DNS über QUIC.

sync-dns-quic-port-refused = DNS über QUIC kann Port 53 nicht verwenden.

sync-dns-service-without-quic = Dieser Dienst bietet kein DNS über QUIC an.

sync-dns-encrypted-unavailable = Der verschlüsselte DNS-Dienst kann nicht verwendet werden.

sync-dns-encrypted-timed-out = Der verschlüsselte DNS-Dienst hat nicht rechtzeitig geantwortet.
sync-dns-service-records-unavailable = Der verschlüsselte DNS-Dienst konnte nicht ermitteln, wie { $host } zu erreichen ist.

sync-oauth-signed-request-needs-key = Diese Anmeldung nimmt nur signierte Anfragen an. Geben Sie statt des Client-Geheimnisses den privaten Schlüssel der App an.

sync-oauth-exchange-not-an-access-token = Der Anmeldeserver hat kein Zugriffstoken für diesen Server ausgegeben.

sync-oauth-key-kind-unsupported = Picacho nimmt RSA-Schlüssel ab 2048 Bit sowie P-256-, Ed25519- und Ed448-Schlüssel.

sync-oauth-key-alg-not-taken = Der Anmeldedienst nimmt keine { $alg }-Schlüssel an. Bitten Sie Ihren Administrator um einen RSA- oder P-256-Schlüssel.

sync-oauth-token-bound-to-another-certificate = Der Anmeldedienst hat sein Token an ein anderes Zertifikat gebunden.

sync-oauth-key-unreadable = Die Datei enthält keinen privaten Schlüssel, den Picacho lesen kann. Mit Passphrase geschützte Schlüssel werden nicht unterstützt.

sync-oauth-pushed-request-refused = Der Anmeldedienst hat die Anmeldeanfrage nicht angenommen.

sync-oauth-service-account-unreadable = Das ist keine Schlüsseldatei eines Dienstkontos.

sync-oauth-service-account-google-only = Dienstkontoschlüssel funktionieren nur mit Google-Konten.

sync-oauth-service-account-needs-address = Geben Sie die Adresse ein, für die das Dienstkonto handelt.

sync-oauth-device-unreadable = Der Anmeldedienst hat einen Code gesendet, den Picacho nicht verwenden kann.

sync-oauth-device-expired = Der Code ist abgelaufen. Versuchen Sie es erneut.

sync-oauth-device-not-offered = Dieses Konto kann sich nicht auf einem anderen Gerät anmelden.

sync-oauth-step-up-sign-in-again = Der Server verlangt eine neuere oder stärkere Anmeldung. Melden Sie sich erneut an.

sync-oauth-step-up-still-refused = Der Server akzeptiert diese Anmeldung weiterhin nicht. Fragen Sie seinen Administrator, was er verlangt.

sync-oauth-step-up-unmet = Der Anmeldedienst kann Sie nicht so anmelden, wie der Server es verlangt. Fragen Sie Ihren Administrator.

sync-sieve-this-server-cant-add-invitations = Dieser Server kann Einladungen nicht per Filter in den Kalender übernehmen.

sync-sieve-only-one-filter-can-add = Nur ein Filter kann Einladungen in den Kalender übernehmen.

sync-sieve-a-filter-that-refuses-mail = Filter können nicht gleichzeitig E-Mails ablehnen und Einladungen in den Kalender übernehmen.

sync-sieve-enter-the-time-mail-comes-back = Gib die Uhrzeit an, zu der E-Mails zurückkommen, etwa 08:00.

sync-sieve-this-server-cant-snooze = Dieser Server kann E-Mails nicht per Filter zurückstellen.

sync-sieve-a-filter-cant-refuse-and-snooze = Ein Filter kann E-Mails nicht zugleich ablehnen und zurückstellen.

sync-sieve-parse-snooze-takes-times = „snooze“ braucht genau eine Liste von Uhrzeiten.
