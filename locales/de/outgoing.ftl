# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

outgoing-wrote = Am { $date } schrieb { $name }:

outgoing-forwarded-message = ---------- Weitergeleitete Nachricht ----------

outgoing-forward-header =
    Von: { $name } <{ $address }>
    Datum: { $date }
    Betreff: { $subject }
    An: { $to }

outgoing-forward-cc = Cc: { $cc }

outgoing-rule-attached = Die ursprüngliche Nachricht ist angehängt.

outgoing-invitation = Einladung: { $event }

outgoing-cancelled = Abgesagt: { $event }

outgoing-was-cancelled = { $event } wurde abgesagt.

outgoing-invites-you = { $name } lädt Sie zu { $event } ein.

outgoing-the-event-as-it-is-now = Der Termin, wie er jetzt ist.

outgoing-proposes = { $name } schlägt eine andere Zeit für { $event } vor:

outgoing-read = Gelesen: { $subject }

outgoing-your-message-was-displayed = Ihre Nachricht „{ $subject }“ wurde angezeigt.

outgoing-your-message-to-was-displayed-on = Ihre Nachricht an { $address } wurde am { $date } angezeigt.

outgoing-receipt-subject = Betreff: { $subject }

outgoing-this-only-says-the-message-was = Dies besagt nur, dass die Nachricht angezeigt wurde; es garantiert nicht, dass sie gelesen oder verstanden wurde.

outgoing-cloud-shared-as-links = Als Links geteilte Dateien:

outgoing-redirect-attached = Die umgeleitete Nachricht ist angehängt.

outgoing-available-times = Diese Zeiten passen mir ({ $zone }):

outgoing-task-answer = { $status ->
        [accepted] { $who } hat die Aufgabe { $task } angenommen.
        [declined] { $who } hat die Aufgabe { $task } abgelehnt.
        [tentative] { $who } übernimmt die Aufgabe { $task } vielleicht.
        [failed] { $who } konnte die Aufgabe { $task } nicht erledigen.
       *[other] { $who } hat auf die Aufgabe { $task } geantwortet.
    }

outgoing-task-untitled = Aufgabe ohne Titel

outgoing-free-busy-subject = Frei/Beschäftigt-Zeiten von { $who }

outgoing-free-busy-answer = Wann { $who } beschäftigt ist, wie angefragt.

outgoing-poll-votes = Stimmen: { $poll }

outgoing-voted-in-poll = { $name } hat bei der Umfrage { $poll } abgestimmt.

outgoing-poll-decided = Die Umfrage { $poll } ist entschieden: { $when }.
