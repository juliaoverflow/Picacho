# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

reader-names-and-more = { $count ->
        [one] { $names } und { $shown } weitere Person
       *[other] { $names } und { $shown } weitere
    }

reader-message = Nachricht

reader-messages-selected = { $count ->
        [one] { $shown } Nachricht ausgewählt
       *[other] { $shown } Nachrichten ausgewählt
    }

reader-unread-from = { $count ->
       *[other] { $shown } ungelesen · von { $who }
    }

reader-from = Von { $who }

reader-mark-as-read = Als gelesen markieren

reader-mark-as-unread = Als ungelesen markieren

reader-unstar = Markierung entfernen

reader-star = Markieren

reader-archive = Archivieren

reader-move-to-inbox = In den Posteingang verschieben

reader-move-to-spam = In Spam verschieben

reader-move-to-trash = In den Papierkorb verschieben

reader-move-to-folder = In Ordner verschieben …

reader-copy-to-folder = In Ordner kopieren …

reader-clear-selection = Auswahl aufheben

reader-no-message-selected = Keine Nachricht ausgewählt

reader-message-actions = Nachrichtenaktionen

reader-back-to-messages = @Zurück zu den Nachrichten

reader-reply = Antworten

reader-reply-all = @Allen antworten

reader-reply-all-2 = Allen antworten

reader-reply-list = @An Liste antworten

reader-reply-list-2 = An Liste antworten

reader-mailing-list = Mailingliste

reader-list-help = Hilfe

reader-list-subscribe = Abonnieren

reader-list-unsubscribe = Abmelden

reader-list-post = Beitrag senden

reader-list-owner = Inhaber

reader-list-archive = Archiv

reader-list-on-the-web = { $kind } (Web)

reader-list-by-email = { $kind } (E-Mail)
reader-view-in-archive = Im Archiv ansehen

reader-forward = Weiterleiten

reader-open-in-new-window = @In neuem Fenster öffnen

reader-archive-message = @Nachricht archivieren

reader-snooze-until = @Zurückstellen bis …

reader-remind-me-if-no-reply = @Erinnern, wenn keine Antwort kommt …

reader-mark-read-unread = @Als gelesen / ungelesen markieren

reader-move-to-trash-2 = @In den Papierkorb verschieben

reader-delete-permanently = @Endgültig löschen …

reader-preview = Vorschau

reader-save = Sichern

reader-failed = Fehlgeschlagen

reader-delayed = Verzögert

reader-delivered = Zugestellt

reader-relayed = Weitergereicht

reader-expanded = Erweitert

reader-transferred = Weitergegeben

reader-opaque = Unbekannt

reader-unknown = Unbekannt

reader-delivery-report = Zustellbericht

reader-this-message-is-encrypted = Diese Nachricht ist verschlüsselt

reader-enter-your-pinal-password-to-read = Geben Sie Ihr Pinal-Passwort ein, um verschlüsselte E-Mails auf diesem Gerät zu lesen. Nach dem Zurücksetzen des Passworts verwenden Sie Ihr vorheriges Passwort oder Ihren Wiederherstellungsschlüssel.

reader-password-or-recovery-key = Passwort oder Wiederherstellungsschlüssel

reader-unlocking = Wird entsperrt …

reader-unlock = Entsperren

reader-loading-message = Nachricht wird geladen …

reader-hide-details = Details ausblenden

reader-show-details = Details anzeigen

reader-message-details = Nachrichtendetails

reader-checking-the-sender = Absender wird geprüft …

reader-check-sender = Absender prüfen

reader-looks-up-spf-dkim-and-dmarc = Fragt SPF, DKIM, DMARC und das Markenlogo ab; das DNS des Absenders kann sehen, wann.

reader-couldnt-check-the-sender-no-dns = Absender konnte nicht geprüft werden (keine DNS-Antwort)

reader-show-raw = Quelltext anzeigen

reader-light-email = Helle E-Mail

reader-dark-email = Dunkle E-Mail

reader-formatted = Formatiert

reader-show-the-senders-formatting = Die Formatierung des Absenders anzeigen

reader-plain-text = Nur Text

reader-show-the-plain-text-version = Die Nur-Text-Version anzeigen

reader-remote-images-and-styles-load-from = Externe Bilder und Stile werden von den Servern des Absenders geladen

reader-remote-images-are-blocked-so-senders = Externe Bilder sind blockiert, damit Absender nicht erfahren, dass Sie dies geöffnet haben

reader-remote-images = Externe Bilder

reader-trackers-blocked = { $count ->
        [one] { $shown } verstecktes Tracking-Bild blockiert, das dem Absender meldet, wann Sie dies öffnen
       *[other] { $shown } versteckte Tracking-Bilder blockiert, die dem Absender melden, wann Sie dies öffnen
    }

reader-trackers-blocked-from = { $count ->
        [one] { $shown } Tracker blockiert, der dem Absender meldet, wann Sie dies öffnen: { $providers }
       *[other] { $shown } Tracker blockiert, die dem Absender melden, wann Sie dies öffnen: { $providers }
    }

reader-trackers-separator = { ", " }

reader-trackers-sites-you-blocked = von Ihnen blockierte Websites

reader-trackers-your-address = Bilder mit Ihrer E-Mail-Adresse

reader-view-headers = Header anzeigen

reader-view-html = HTML anzeigen

reader-view-raw = Quelltext anzeigen

reader-couldnt-verify-the-signing-key-may = Konnte nicht verifiziert werden (der Signaturschlüssel hat sich seitdem vielleicht geändert)

reader-with-domain = { $to_uppercase } mit Domain { $d }

reader-not-checked-use-check-sender-in = Nicht geprüft (verwenden Sie „Absender prüfen“ in den Details der Nachricht)

reader-not-recorded = Nicht aufgezeichnet

reader-message-id = Nachrichten-ID

reader-created-at = Erstellt um

reader-from-2 = Von

reader-sent-by = Gesendet von

reader-to = An

reader-subject = Betreff

reader-domain-asks-to-failures = { $verdict } (Domain verlangt, Fehlschläge zu behandeln mit: { $p })

reader-note = Hinweis

reader-only-the-start-of-the-message = Nur der Anfang der Nachricht ist signiert; Text danach könnte hinzugefügt worden sein.

reader-security = Sicherheit

reader-copy-to-clipboard = In die Zwischenablage kopieren

reader-download-raw = Quelltext herunterladen

reader-this-message-has-no-html-part = Diese Nachricht hat keinen HTML-Teil; sie ist reiner Text.

reader-suggested-replies = Vorgeschlagene Antworten

reader-suggested-by-local-ai-right-click = Von der lokalen KI vorgeschlagen. Rechtsklick, um diesen Vorschlag nicht mehr zu machen.

reader-couldnt-verify-key-may-have-changed = { $name } konnte nicht verifiziert werden (Schlüssel hat sich vielleicht geändert)

reader-conversation-messages = UNTERHALTUNG · { $count } NACHRICHTEN

reader-to-2 = an { $to }

reader-more-messages = { $hidden } weitere Nachrichten

reader-to-undisclosed-recipients = an nicht genannte Empfänger

reader-to-cc = an { $to } · Cc { $cc }

reader-cc-only = an nicht genannte Empfänger · Cc { $cc }

reader-this-message-has-no-text-body = Diese Nachricht hat keinen Textinhalt.

reader-hide-quoted-text = Zitierten Text ausblenden

reader-show-quoted-text = Zitierten Text anzeigen

reader-show-mail-labeled = E-Mails mit dem Label „{ $shown }“ anzeigen

reader-me = mich

reader-server-check = Server:

reader-the-server-verified-the-signature = Der Mailserver hat die S/MIME-Signatur verifiziert.

reader-the-server-found-the-signature-isnt-valid = Der Mailserver hat festgestellt, dass die S/MIME-Signatur ungültig ist.

reader-signed-the-server-hasnt-checked-it = Mit S/MIME signiert; der Mailserver hat sie noch nicht geprüft.

reader-the-server-couldnt-check-the-signature = Der Mailserver konnte die Signatur nicht prüfen.

reader-tls-report = TLS-Bericht

reader-tls-report-from = TLS-Bericht von { $organization }, { $start } bis { $end }

reader-tls-report-no-policy = keine Richtlinie

reader-tls-report-sessions = { $successes } über TLS zugestellt, { $failures } fehlgeschlagen

reader-converted-by = { $known ->
        [both] { $by } hat am { $date } einen Teil von { $was } in { $now } umgewandelt.
        [date] { $by } hat am { $date } einen Teil von { $was } umgewandelt.
        [now] { $by } hat einen Teil von { $was } in { $now } umgewandelt.
       *[neither] { $by } hat einen Teil von { $was } umgewandelt.
    }

reader-converted-a-server = Ein Server

reader-converted-another-form = einer anderen Form

reader-remote-content-for-this-sender = Externe Inhalte für diesen Absender

reader-thread-show-as-tree = Baum

reader-thread-show-by-date = Nach Datum

# The open message, where a conversation's tree lists it
reader-thread-reading = Wird gerade gelesen

# A hunk of a patch in a message, quoted alone in a reply to comment under it
reader-quote-hunk = In Antwort zitieren

reader-copy-hunk = Abschnitt kopieren

reader-hunk-copied = Abschnitt kopiert

reader-hunk-too-large-to-copy = Der Abschnitt ist zu groß für die Zwischenablage von Android

reader-patch-more-lines = { $count ->
        [one] { $count } weitere Zeile des Patches
       *[other] { $count } weitere Zeilen des Patches
    }

# Bidirectional control characters ("Trojan Source") in a patch
reader-patch-reordering = Dieser Patch enthält { $count ->
        [one] ein Zeichen
       *[other] { $count } Zeichen
    }, die Text umordnen und so verbergen können, was eine Änderung bewirkt. Sie werden als ihre Codes angezeigt.

reader-dmarc-report = DMARC-Bericht
reader-dmarc-report-from = DMARC-Bericht von { $organization } für { $domain }, { $start } bis { $end }
reader-dmarc-report-totals = { $messages } Nachrichten: { $passed } haben DMARC bestanden, { $failed } nicht ({ $quarantined } in Quarantäne, { $rejected } abgelehnt)
reader-dmarc-report-policy = Richtlinie der Domain für E-Mails, die durchfallen: { $policy }, für { $percent } % davon
reader-dmarc-report-policy-all = Richtlinie der Domain für E-Mails, die durchfallen: { $policy }
reader-dmarc-report-policy-testing = Richtlinie der Domain für E-Mails, die durchfallen: { $policy }, im Testmodus
reader-dmarc-report-nonexistent = Nicht existierende Subdomains: { $policy }
reader-report-domain = Domain
reader-report-policy = Richtlinie
reader-report-successful = Erfolgreich
reader-report-failed = Fehlgeschlagen
reader-report-failures = Fehler
reader-report-failure = Fehler
reader-report-receiving-server = Empfangender Server
reader-report-sending-server = Sendender Server
reader-report-sessions = Sitzungen
reader-report-messages = Nachrichten
reader-report-applied = Angewandt
reader-report-from-domain = Absenderdomain
reader-report-pass = bestanden
reader-report-fail = durchgefallen
reader-report-neutral = neutral
reader-report-delivered = zugestellt
reader-report-quarantined = in Quarantäne
reader-report-rejected = abgelehnt
reader-report-more = { $n } weitere nicht angezeigt

reader-feedback-report = Feedback-Bericht

reader-feedback-report-kind = { $kind ->
        [abuse] Spam-Meldung
        [fraud] Betrugsmeldung
        [virus] Virenmeldung
        [not-spam] Kein-Spam-Meldung
        [auth-failure] Bericht über fehlgeschlagene Authentifizierung
        *[other] Feedback-Bericht
    }

reader-feedback-report-says = { $kind ->
        [abuse] Ein Empfänger hat eine Nachricht als Spam markiert.
        [fraud] Ein Empfänger hat eine Nachricht als Betrug oder Phishing gemeldet.
        [virus] Eine Nachricht wurde als virenbehaftet gemeldet.
        [not-spam] Ein Empfänger hat eine Nachricht als kein Spam markiert.
        [auth-failure] Eine Nachricht hat eine Absenderprüfung nicht bestanden (DKIM, SPF oder DMARC).
        *[other] Ein E-Mail-Anbieter hat eine Rückmeldung zu einer Nachricht geschickt.
    }

reader-feedback-detail = Angabe

reader-feedback-value = Wert

reader-feedback-from = Von

reader-feedback-to = An

reader-feedback-subject = Betreff

reader-feedback-sent = Gesendet

reader-feedback-message-id = Nachrichten-ID

reader-feedback-envelope-from = Umschlag-Absender

reader-feedback-envelope-to = Umschlag-Empfänger

reader-feedback-arrived = Eingegangen

reader-feedback-failed-check = Fehlgeschlagene Prüfung
reader-feedback-check = { $check ->
        [adsp] die Domain signiert laut eigener Angabe alle E-Mails (ADSP)
        [bodyhash] DKIM: Der Text wurde nach dem Signieren geändert
        [revoked] DKIM: Der Schlüssel wurde widerrufen
        [signature] DKIM: Die Signatur ist ungültig
        [spf] SPF
        [dmarc] DMARC
        *[other] andere
    }
reader-feedback-unaligned = Nicht ausgerichtet
reader-feedback-dkim-signature = DKIM-Signatur
reader-feedback-requested = Bericht angefordert
reader-feedback-requested-by-signature = von der DKIM-Signatur (r=y)
reader-feedback-spf-record = SPF-Eintrag
reader-feedback-delivery = Zustellung

reader-feedback-link = Link

reader-feedback-auth-results = Authentifizierungsergebnisse

reader-feedback-incidents = Anzahl Meldungen

reader-feedback-reported-by = Gemeldet von

reader-feedback-reported-with = Gemeldet mit

reader-keep-on-server = Auf dem Server behalten

reader-tuta-sender-verified = Tuta hat den Schlüssel des Absenders geprüft.

reader-tuta-sender-verified-by-you = Tuta hat den Schlüssel des Absenders überprüft, den Sie überprüft haben.

reader-tuta-sender-failed = Tuta konnte den Schlüssel des Absenders nicht prüfen.

reader-tuta-sender-downgraded = Ältere Verschlüsselung: Der Absender ist nicht geprüft.

reader-smime-when-it-arrived = Beim Eintreffen: { $status }.

reader-smime-state-verified = gültig

reader-smime-state-not-valid = ungültig

reader-smime-state-not-checked = nicht geprüft

reader-smime-checked-at = Geprüft { $date }.

proton-extras-deletes-itself = Diese Nachricht löscht sich am { $when } für alle selbst.

proton-extras-keep = Behalten

proton-extras-kept = Sie löscht sich nicht mehr selbst.

proton-extras-scheduled = Proton sendet diese Nachricht zur geplanten Zeit.

proton-extras-tuta-scheduled = Tuta sendet diese Nachricht zur geplanten Zeit.

proton-extras-take-back = Zurückholen

proton-extras-taken-back = In die Entwürfe zurückgeholt.

proton-extras-eo-banner = Diese Nachricht verweist auf eine passwortgeschützte Nachricht.

proton-extras-eo-password = Passwort

proton-extras-eo-open = Öffnen

proton-extras-eo-reply = Antworten

proton-extras-eo-send-reply = Antwort senden

proton-extras-eo-attach = Dateien anhängen …

proton-extras-eo-remove-file = { $name } entfernen

proton-extras-eo-replied = Antwort über Proton gesendet.

proton-extras-eo-replied-tuta = Antwort über Tuta gesendet.

proton-extras-eo-password-first = Geben Sie zuerst das Passwort der Nachricht ein.

tuta-report-spam = Als Spam melden

tuta-report-phishing = Phishing melden

tuta-reported-spam = Bei Tuta als Spam gemeldet.

tuta-reported-phishing = Bei Tuta als Phishing gemeldet.

tuta-report-asked-title = { $count ->
        [one] Diese Nachricht bei Tuta als Spam melden?
       *[other] { $count } Nachrichten bei Tuta als Spam melden?
    }

tuta-report-asked-body = Tuta kann dann diese Nachrichten, und keine anderen, lesen, um seinen Spamfilter zu verbessern.

tuta-report-asked-report = Melden

reader-expired-on = Abgelaufen am { $date }

reader-expired = Abgelaufen

reader-reactions = Reaktionen
reader-reacted = Reagiert mit { $emoji }
reader-reaction-chip = { $count ->
        [one] { $emoji }, 1 Reaktion
       *[other] { $emoji }, { $count } Reaktionen
    }
reader-reaction-you = Du
reader-reaction-add = Reaktion hinzufügen
reader-reaction-more = Mehr Emojis
reader-reaction-fewer = Weniger Emojis
reader-reaction-failed = Reaktion nicht gesendet: { $error }
