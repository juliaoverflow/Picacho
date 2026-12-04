# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

organize-mark-read = Als gelesen markieren

organize-star = Markieren

organize-archive = Archivieren

organize-spam = Spam

organize-trash = Papierkorb

organize-move-to-folder = In Ordner verschieben

organize-label = Label

organize-text-to-look-for-as-newsletter = Gesuchter Text, z. B. newsletter@shop.example

organize-folder-or-label-name = Ordner- oder Labelname

organize-copy-to-folder = In Ordner kopieren

organize-forward = Weiterleiten

organize-redirect = Umleiten

organize-reply-with-template = Mit Vorlage antworten

organize-delete-permanently = Endgültig löschen

organize-play-sound = Ton abspielen

organize-run-command = Befehl ausführen

organize-addresses-to-send-to = Adressen, z. B. ana@example.com, team@example.com

organize-command-to-run = Befehl, z. B. notify-send "Neue Rechnung"

organize-command-not-allowed-here = Sein Befehl wird auf diesem Computer erst ausgeführt, wenn Sie ihn erlauben

organize-allow-command = Befehl erlauben

organize-when-mail-arrives = Wenn E-Mails ankommen

organize-after-sending = Nach dem Senden

organize-no-templates-yet = Schreiben Sie zuerst unter Einstellungen → Verfassen eine Vorlage und wählen Sie sie dann hier.

organize-forward-caption = Vom Konto als Weiterleitung gesendet, mit Text und Anhängen. Verschlüsselte E-Mails bleiben verschlüsselt oder werden nicht weitergeleitet.

organize-redirect-caption = Unverändert weitergesendet, als wäre sie ihnen zugestellt worden. Wo das Konto über die API seines Anbieters sendet (Gmail, Outlook, Exchange, Proton, JMAP), wird sie stattdessen als Anhang weitergeleitet.

organize-reply-caption = Jeder Absender erhält sie höchstens einmal pro Woche. Mailinglisten, automatische E-Mails und No-Reply-Adressen erhalten nie eine.

organize-delete-caption = Endgültig gelöscht, nicht in den Papierkorb verschoben. Gmail löscht nur aus dem Papierkorb, daher kommt sie dort in den Papierkorb.

organize-command-caption = Läuft ohne Shell. Der Quelltext der Nachricht liegt an seiner Eingabe, und PICACHO_FROM, PICACHO_TO, PICACHO_SUBJECT, PICACHO_MESSAGE_ID, PICACHO_DATE, PICACHO_ACCOUNT und PICACHO_DIRECTION stehen in seiner Umgebung. Er wird nach einer Minute beendet.

organize-copy-caption = Eine Kopie kommt in den Ordner; die Nachricht bleibt, wo sie ist.

organize-address-or-domain-to-block = Zu blockierende Adresse oder @domain

organize-already-in-all-mail = Bereits in „Alle E-Mails“

organize-started-in-drafts = { $n ->
        [one] { $n } Entwurf in Entwürfen begonnen
       *[other] { $n } Entwürfe in Entwürfen begonnen
    }

organize-moving-to = { $n ->
        [one] { $n } Nachricht wird nach { $name } verschoben …
       *[other] { $n } Nachrichten werden nach { $name } verschoben …
    }

organize-unpin = Lösen

organize-pin-to-top = Oben anheften

organize-unmute-conversation = Unterhaltung nicht mehr stummschalten

organize-mute-conversation = Unterhaltung stummschalten

organize-watch-conversation = Unterhaltung beobachten

organize-stop-watching-conversation = Unterhaltung nicht mehr beobachten

organize-watched-conversation = Beobachtete Unterhaltung

organize-print = Drucken …

organize-unblock = { $from } entsperren

organize-block = { $from } blockieren

organize-group-by-conversation = Nach Unterhaltung gruppieren

organize-comfortable-rows = Großzügige Zeilen

organize-compact-rows = Kompakte Zeilen

organize-reader-beside-list = Lesebereich neben der Liste

organize-reader-below-list = Lesebereich unter der Liste

organize-conversation-unmuted = Unterhaltung nicht mehr stummgeschaltet

organize-conversation-muted-new-messages-in-it = Unterhaltung stummgeschaltet: Neue Nachrichten darin werden als gelesen markiert und nicht gemeldet

organize-conversation-watched-new-messages-in-it = Unterhaltung wird beobachtet: Neue Nachrichten darin werden hervorgehoben und immer gemeldet

organize-stopped-watching-conversation = Unterhaltung wird nicht mehr beobachtet

organize-blocked-their-mail-goes-to-trash = { $from } blockiert: E-Mails dieser Person kommen in den Papierkorb

organize-unblocked = { $from } entsperrt

organize-type-an-address-or-and-a = Geben Sie eine Adresse ein, oder @ und eine Domain

organize-saved-its-in-the-sidebar-under = Gespeichert: Sie finden sie in der Seitenleiste unter „Gespeicherte Suchen“

organize-type-the-folder-or-labels-name = Geben Sie den Namen des Ordners oder Labels ein

organize-a-rule-couldnt-be-applied = Eine Regel konnte nicht angewendet werden: { $e }

organize-add-a-rule-or-block-a = Fügen Sie zuerst eine Regel hinzu oder blockieren Sie einen Absender

organize-no-mail-in-your-inboxes-matches = Keine E-Mails in Ihren Posteingängen entsprechen den Regeln

organize-rules-applied-to-1-message = Regeln auf 1 Nachricht angewendet

organize-rules-applied-to-messages = { $count ->
        [one] Regeln auf { $shown } Nachricht angewendet
       *[other] Regeln auf { $shown } Nachrichten angewendet
    }

organize-rules-couldnt-be-applied-everywhere = Regeln konnten nicht überall angewendet werden: { $e }

organize-searching-message-text = Nachrichtentext wird durchsucht …

organize-asking-the-server-about-mail-not = Der Server wird nach noch nicht heruntergeladenen E-Mails gefragt …

organize-save-search = Suche speichern

organize-search-all-mail-on-this-computer = Alle E-Mails auf diesem Gerät durchsuchen

organize-search-in-folder = In { $folder } suchen

organize-back-to-where-you-were = @Zurück zur vorherigen Ansicht

organize-results-on-this-computer = Ergebnisse auf diesem Gerät

organize-no-messages-found-in-every-accounts = In den E-Mails aller Konten wurden keine Nachrichten gefunden

organize-1-message-from-every-accounts-mail = 1 Nachricht, aus den E-Mails aller Konten

organize-messages-from-every-accounts-mail = { $count ->
        [one] { $shown } Nachricht, aus den E-Mails aller Konten
       *[other] { $shown } Nachrichten, aus den E-Mails aller Konten
    }

organize-saved-searches = GESPEICHERTE SUCHEN

organize-open = Öffnen

organize-remove-saved-search = Gespeicherte Suche entfernen

organize-comfortable = Großzügig

organize-compact = Kompakt

organize-beside-the-list = Neben der Liste

organize-below-the-list = Unter der Liste

organize-layout = Layout

organize-rows = Zeilen

organize-reader = Lesebereich

organize-group-by-conversation-2 = Nach Unterhaltung gruppieren

organize-saved-searches-2 = Gespeicherte Suchen

organize-search-then-choose-save-search-beside = Suchen Sie und wählen Sie dann „Suche speichern“ neben dem Suchfeld.

organize-blocked-senders = Blockierte Absender

organize-unblock-2 = Entsperren

organize-block-2 = Blockieren

organize-rules = Regeln

organize-remove-rule = @Regel entfernen

organize-when = Wenn

organize-applying = Wird angewendet …

organize-apply-rules-now = Regeln jetzt anwenden

organize-add-rule = Regel hinzufügen

organize-dont-notify = Nicht benachrichtigen

organize-header-name = Header, z. B. X-Mailer

organize-then-stop = Spätere Regeln gelten nicht für das, worauf sie zutrifft

organize-being-changed-below = Wird unten bearbeitet

organize-move-up = @Nach oben

organize-edit-rule = Bearbeiten

organize-remove-part = „{ $part }“ entfernen

organize-attachment-condition = E-Mails mit Anhängen (schalten Sie „Trifft nicht zu“ für E-Mails ohne ein)

organize-new-rule = Neue Regel

organize-change-rule = Regel ändern

organize-all-conditions = Alle Bedingungen

organize-any-condition = Eine Bedingung

organize-doesnt-match = Trifft nicht zu

organize-add-condition = Bedingung hinzufügen

organize-then = dann

organize-add-action = Aktion hinzufügen

organize-stop-other-rules = Nach dieser Regel anhalten

organize-stop-other-rules-caption = Spätere Regeln gelten nicht für E-Mails, auf die diese zutrifft

organize-cancel = Abbrechen

organize-save-rule = Regel speichern

organize-favorites = FAVORITEN

organize-favorites-label = Favoritenordner

organize-add-to-favorites = Zu Favoriten hinzufügen

organize-remove-from-favorites = Aus Favoriten entfernen

organize-too-many-favorites = Sie können bis zu { $n } Favoritenordner haben.

organize-sidebar-move-up = Nach oben

organize-sidebar-move-down = Nach unten

organize-new-virtual-folder = Neuer virtueller Ordner …

organize-new-virtual-folder-with-this = Neuer virtueller Ordner mit diesem Ordner …

organize-new-virtual-folder-title = Neuer virtueller Ordner

organize-edit-virtual-folder = Virtuellen Ordner bearbeiten

organize-edit-saved-search = Bearbeiten …

organize-virtual-folder-name = Name (optional)

organize-virtual-folder-name-label = Name

organize-virtual-folder-query = Leer lassen für alles in den Ordnern

organize-virtual-folder-query-label = Suche

organize-virtual-folder-query-caption = Was aus den gewählten Ordnern aufgelistet wird, wie im Suchfeld eingegeben: is:unread, from:ana, has:attachment …

organize-virtual-folder-folders = Ordner

organize-virtual-folder-folders-caption = Wählen Sie die zu durchsuchenden Ordner. Sie können zu verschiedenen Konten gehören.

organize-virtual-folder-folders-chosen = { $n ->
        [one] 1 Ordner gewählt
       *[other] { $n } Ordner gewählt
    }

organize-virtual-folder-save = Virtuellen Ordner speichern

organize-virtual-folder-choose-folders = Wählen Sie mindestens einen Ordner, den der virtuelle Ordner durchsuchen soll.

organize-virtual-folder-too-many-folders = Ein virtueller Ordner kann bis zu { $n } Ordner durchsuchen.

organize-virtual-folder-folders-gone = Die Ordner, die dieser virtuelle Ordner durchsucht hat, sind nicht mehr vorhanden.

organize-too-many-saved-searches = Es gibt zu viele gespeicherte Suchen. Entfernen Sie eine, um eine andere zu speichern.

organize-virtual-folder-and-more = { $names } und { $n } weitere

organize-virtual-folder-tip = { $query }, in { $folders }

organize-virtual-folder-tip-all = Alles in { $folders }

organize-virtual-folder-in = In { $folders }

organize-virtual-folder-everything = Alles

organize-saved-search-everywhere = In den E-Mails aller Konten

organize-saved-search-found-nothing = Keine Nachrichten gefunden

organize-saved-search-found = { $count ->
        [one] { $shown } Nachricht
       *[other] { $shown } Nachrichten
    }

organize-favorites-2 = Favoritenordner

organize-favorites-empty = Wählen Sie im Menü eines Ordners „Zu Favoriten hinzufügen“, um ihn oben in der Seitenleiste zu behalten.

organize-favorite-not-here = Nicht angezeigt: Sein Konto oder Ordner ist nicht vorhanden oder nicht in diesem Arbeitsbereich

organize-favorite-move-down = @Nach unten
