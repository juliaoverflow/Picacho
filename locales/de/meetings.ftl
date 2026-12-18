meetings-answer-yes = ja
meetings-answer-maybe = vielleicht
meetings-answer-no = nein
meetings-poll-subject = Wähle einen Termin: { $title }
meetings-poll-intro = { $name } sucht einen Termin für { $title }.
meetings-poll-where = Wo: { $place }
meetings-poll-times = Welche dieser Zeiten passen dir? ({ $zone })
meetings-poll-how = Antworte mit ja, vielleicht oder nein nach jeder Nummer, oder nutze die Links.
meetings-poll-only-this = Nur dieser passt
meetings-poll-answer = Für jede Zeit antworten
meetings-poll-form-intro = Ändere jede Antwort in ja, vielleicht oder nein und sende sie ab.
meetings-polls = Terminumfragen
meetings-polls-about = Einen Termin mit Leuten außerhalb deines Kalenders finden
meetings-polls-about-caption = Schlage per Mail ein paar Zeiten vor. Man antwortet per Antwortmail, und die Einladung geht raus, sobald die Antworten da sind.
meetings-poll-new = Neue Umfrage
meetings-poll-check = Antworten prüfen
meetings-poll-checking = Wird geprüft…
meetings-poll-title = Titel
meetings-poll-title-hint = Planungsgespräch
meetings-poll-people = Fragen
meetings-poll-people-hint = ana@example.com, bo@example.com
meetings-poll-place = Wo
meetings-poll-place-hint = Ein Raum oder ein Videocall-Link
meetings-poll-from = Senden von
meetings-poll-length = Dauer
meetings-minutes = { $minutes } Min.
meetings-days =
    { $days ->
        [one] { $days } Tag
       *[other] { $days } Tage
    }
meetings-poll-times-label = Vorgeschlagene Zeiten
meetings-poll-times-caption = Freie Zeiten in deiner Arbeitszeit. Wähle 2 bis { $most }.
meetings-poll-looking = Freie Zeiten werden gesucht…
meetings-poll-no-free-times = Keine freien Zeiten in den nächsten zwei Wochen.
meetings-poll-look-again = Erneut suchen
meetings-poll-open-for = Offen für
meetings-poll-auto = Einladung selbst senden
meetings-poll-auto-caption = Sobald alle geantwortet haben oder die Umfrage endet, geht die beste Zeit als Einladung raus.
meetings-poll-send = Umfrage senden
meetings-poll-sent =
    { $count ->
        [one] Umfrage an { $count } Person gesendet.
       *[other] Umfrage an { $count } Personen gesendet.
    }
meetings-poll-state-open = { $answered } von { $asked } geantwortet · endet { $closes }
meetings-poll-state-ready = Die Antworten sind da. Wähle eine Zeit.
meetings-poll-state-sending = Einladung wird gesendet…
meetings-poll-state-scheduled = Einladung gesendet für { $time }
meetings-poll-state-no-time = Keine Zeit passt allen. Wähle trotzdem eine, oder beende die Umfrage.
meetings-poll-state-cancelled = Beendet
meetings-poll-tally = { $yes } ja, { $maybe } vielleicht, { $no } nein
meetings-poll-pick-hint = Wähle eine Zeit, um ihre Einladung jetzt zu senden.
meetings-poll-pick = Einladung senden
meetings-poll-pick-title = Einladung senden?
meetings-poll-pick-body =
    { $count ->
        [one] { $title } am { $time } geht an die gefragte Person.
       *[other] { $title } am { $time } geht an die { $count } gefragten Personen.
    }
meetings-poll-stop = Beenden
meetings-poll-stop-title = Diese Umfrage beenden?
meetings-poll-stop-body = Antworten auf { $title } werden nicht mehr gelesen. Niemand wird benachrichtigt.
meetings-poll-forget = Entfernen
meetings-poll-sent-invitation = Einladung gesendet.
meetings-poll-scheduled = Einladung für { $title } gesendet.
meetings-poll-ready = Die Antworten für { $title } sind da. Wähle eine Zeit.
meetings-poll-no-time = Bei { $title } passt keine Zeit allen.
meetings-poll-not-sent = Die Einladung für { $title } konnte nicht gesendet werden: { $why }
meetings-poll-gone = Diese Umfrage gibt es nicht mehr.
meetings-poll-no-account = Das Konto, von dem diese Umfrage gesendet wird, gibt es nicht mehr.
meetings-poll-needs-title = Gib der Umfrage einen Titel.
meetings-poll-bad-address = { $address } ist keine E-Mail-Adresse.
meetings-poll-needs-people = Füge jemanden hinzu, den du fragen willst.
meetings-poll-too-many-people = Eine Umfrage kann höchstens { $most } Personen fragen.
meetings-poll-needs-times = Wähle mindestens zwei Zeiten.
meetings-poll-too-many-times = Eine Umfrage kann höchstens { $most } Zeiten vorschlagen.
meetings-poll-already-sent = Die Einladung dieser Umfrage wurde schon gesendet.
meetings-poll-being-sent = Die Einladung dieser Umfrage wird gerade gesendet.
meetings-booking-links = Buchungslinks
meetings-booking-add = Buchungsseiten hinzufügen von
meetings-booking-add-caption = Seiten, auf denen andere selbst einen Termin mit dir buchen. Teile sie im Editor über „Verfügbare Zeiten einfügen“.
meetings-booking-kept = Eigener Link
meetings-booking-calcom-about = Erstelle einen API-Schlüssel in Cal.com unter Settings → Developer → API keys.
meetings-booking-nextcloud-about = Termine aus der Kalender-App von Nextcloud. Erstelle ein App-Passwort unter Einstellungen → Sicherheit.
meetings-booking-proton-about = Buchungsseiten aus Proton Calendar, über dein Proton-Konto.
meetings-booking-kept-about = CalDAV- und Pinal-Kalender haben keine Buchungsseiten. Behalte hier eine anderswo erstellte Seite, um sie zu teilen.
meetings-booking-api-key = API-Schlüssel
meetings-booking-calcom-server = API-Server (nur selbst gehostet)
meetings-booking-app-password = App-Passwort
meetings-booking-proton-account = Proton-Konto
meetings-booking-connect = Hinzufügen
meetings-booking-count =
    { $count ->
        [one] { $count } Seite
       *[other] { $count } Seiten
    }
meetings-booking-new = Neue Seite
meetings-booking-remove = Entfernen
meetings-booking-remove-title = Diesen Dienst entfernen?
meetings-booking-remove-body = { $service } und seine Seiten bleiben, wie sie sind. Picacho vergisst die Anmeldung.
meetings-booking-title = Titel
meetings-booking-title-hint = Kennenlerngespräch
meetings-booking-address = Adresse
meetings-booking-make = Seite hinzufügen
meetings-booking-hidden = verborgen
meetings-booking-no-link = Hier kein Link
meetings-booking-copy = Link kopieren
meetings-booking-open = Öffnen
meetings-booking-hide = Verbergen
meetings-booking-show = Zeigen
meetings-booking-delete-title = Diese Seite löschen?
meetings-booking-delete-body = { $title } wird beim Dienst gelöscht. Bereits gebuchte Termine bleiben.
meetings-booking-insert = { $title } einfügen
meetings-booking-untitled = Buchungsseite
meetings-booking-bad-link = Gib die Adresse der Seite ein, beginnend mit https://.
meetings-booking-service-gone = Dieser Dienst ist nicht mehr eingerichtet.
meetings-booking-sign-in-again = Sein Schlüssel oder Passwort ist nicht im Schlüsselbund. Entferne ihn und füge ihn neu hinzu.
meetings-booking-too-many-services = Du kannst höchstens { $most } Dienste hinzufügen.
meetings-booking-too-many-links = Du kannst höchstens { $most } Links behalten.
meetings-booking-needs-proton = Wähle ein hier angemeldetes Proton-Konto.
meetings-booking-needs-title = Gib der Seite einen Titel.
meetings-booking-cant-hide = Dieser Dienst kann keine Seite verbergen.
sync-booking-bad-server = Gib die Adresse des Servers ein, etwa https://cloud.example.com.
sync-booking-https-only = Der Server muss HTTPS verwenden.
sync-booking-unreachable = { $service } ist nicht erreichbar.
sync-booking-refused-sign-in = { $service } hat den Schlüssel oder das Passwort nicht angenommen.
sync-booking-answered = { $service } antwortete { $status }{ $detail }.
sync-booking-unreadable = { $service } hat eine Antwort gesendet, die Picacho nicht lesen kann.
sync-booking-needs-key = Gib einen API-Schlüssel ein.
sync-booking-needs-password = Gib den Benutzernamen und das App-Passwort ein.
sync-booking-bad-page = Das ist keine Seite dieses Dienstes.
sync-proton-booking-no-calendar = Erstelle zuerst einen eigenen Kalender in Proton Calendar.
meetings-booking-no-hours = Deine Arbeitszeit lässt für diese Seite keine Zeit.

meetings-booking-edit = Bearbeiten

meetings-booking-notes = Notizen

meetings-booking-notes-hint = Worum es im Termin geht

meetings-booking-place = Ort

meetings-booking-place-hint = Wo Sie sich treffen

meetings-booking-calendar = Buchungen kommen in

meetings-booking-calendar-caption = Der Kalender, in den neue Buchungen eingetragen werden.

meetings-booking-save = Seite speichern

meetings-booking-changed = Seite geändert.

meetings-booking-with-meet = Proton Meet

meetings-booking-notice = Buchen mindestens

meetings-booking-notice-caption = Wie früh vor einem Termin gebucht werden darf.

meetings-booking-notice-none = Jederzeit

meetings-booking-notice-two-hours = 2 Stunden vorher

meetings-booking-notice-next-day = Ab dem nächsten Tag

meetings-booking-notice-two-days = 2 Tage vorher

meetings-booking-busy-from = Beschäftigt laut

meetings-booking-busy-from-caption = Termine in diesen Kalendern verhindern Buchungen. Der Kalender der Seite selbst zählt immer.

meetings-booking-reading-calendars = Ihre Kalender werden gelesen …

meetings-booking-meet = Proton-Meet-Link hinzufügen

meetings-booking-meet-caption = Proton erstellt für jede Buchung eine Videobesprechung.

meetings-booking-cant-change = Die Seiten dieses Dienstes lassen sich hier nicht ändern.

meetings-booking-page-gone = Diese Seite gibt es nicht mehr. Lesen Sie die Seiten erneut ein.

sync-proton-booking-bad-notice = Wählen Sie, wie früh gebucht werden darf.

sync-proton-booking-not-your-calendar = Wählen Sie Kalender dieses Proton-Kontos.

sync-proton-booking-too-many-calendars = Wählen Sie höchstens { $most } Kalender.

sync-proton-booking-page-gone = Proton hat diese Seite nicht mehr. Lesen Sie die Seiten erneut ein.

sync-proton-booking-cant-open = Der Link dieser Seite lässt sich hier nicht öffnen und deshalb auch nicht ändern.

meetings-no-poll-in-message = Diese Nachricht enthält keine Umfrage.

meetings-poll-was-cancelled = Diese Umfrage wurde abgesagt.

meetings-poll-is-closed = Die Abstimmung in dieser Umfrage ist beendet.

meetings-vote-first = Wählen Sie zuerst Ja, Vielleicht oder Nein für einen Termin.

meetings-poll-other-mode = Diese Umfrage verlangt eine Art von Stimme, die Picacho nicht senden kann.
