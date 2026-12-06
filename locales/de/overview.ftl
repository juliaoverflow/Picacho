# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

overview-good-morning = Guten Morgen

overview-good-afternoon = Guten Tag

overview-good-evening = Guten Abend

overview-brief-unread = { $count ->
    [one] Eine ungelesene Nachricht
   *[other] { $count } ungelesene Nachrichten
}

overview-brief-needs = { $count ->
    [one] eine Sache, die Sie braucht
   *[other] { $count } Dinge, die Sie brauchen
}

overview-brief-inbox = { $count ->
    [one] { $unread } wartet in Ihrem Posteingang.
   *[other] { $unread } warten in Ihrem Posteingang.
}

overview-brief-inbox-and-needs = { $count ->
    [one] { $unread } wartet in Ihrem Posteingang, und die letzte Zusammenfassung hat { $needs } gefunden.
   *[other] { $unread } warten in Ihrem Posteingang, und die letzte Zusammenfassung hat { $needs } gefunden.
}

overview-brief-read-but-needs = Sie sind auf dem neuesten Stand, aber die letzte Zusammenfassung hat { $needs } gefunden.

overview-brief-all-read = Alles in Ihrem { $inbox } ist gelesen.

overview-brief-inbox-word = Posteingang

overview-brief-all-quiet = Sie sind auf dem neuesten Stand. Heute wartet nichts auf Sie.

overview-brief-replies = { $count ->
    [one] eine Antwort
   *[other] { $count } Antworten
}

overview-brief-overdue = { $count ->
    [one] { $all ->
        [one] sie ist überfällig
       *[other] eine ist überfällig
    }
   *[other] { $count } sind überfällig
}

overview-brief-waiting = Sie warten auf { $replies }.

overview-brief-waiting-overdue = Sie warten auf { $replies }, und { $overdue }.

overview-brief-next-event = Als Nächstes: { $event }.

overview-brief-event = { $title } { $when }

overview-brief-packages = { $count ->
    [one] Eine Sendung
   *[other] { $count } Sendungen
}

overview-brief-on-the-way = { $count ->
    [one] { $packages } ist unterwegs.
   *[other] { $packages } sind unterwegs.
}

overview-brief-on-the-way-due = { $count ->
    [one] { $packages } ist unterwegs, erwartet { $when }.
   *[other] { $packages } sind unterwegs, die erste erwartet { $when }.
}

overview-brief-snoozed-link = { $count ->
    [one] Eine zurückgestellte Nachricht
   *[other] { $count } zurückgestellte Nachrichten
}

overview-brief-snoozed = { $count ->
    [one] { $snoozed } kommt { $when } zurück.
   *[other] { $snoozed } kommen diese Woche zurück, die erste { $when }.
}

overview-brief-spent = { $count ->
    [one] Sie haben diesen Monat { $amount } ausgegeben, laut einem Beleg.
   *[other] Sie haben diesen Monat { $amount } ausgegeben, laut { $count } Belegen.
}

overview-brief-trip-starts = { $trip } beginnt { $when }.

overview-brief-trip-under-way = { $trip } hat begonnen.

overview-brief-trip-to = Ihre Reise nach { $place }

overview-brief-next-trip = Ihre nächste Reise

overview-brief-when-at = um { $time }

overview-brief-when-today = heute

overview-brief-when-tomorrow = morgen

overview-brief-when-tomorrow-at = morgen um { $time }

overview-brief-when-on = am { $date }

overview-brief-when-on-at = am { $date } um { $time }

overview-coming-up = Demnächst

overview-nothing-scheduled = In den nächsten zwei Wochen steht nichts in Ihrem Kalender.

overview-all-day = Ganztägig

overview-tomorrow = Morgen

overview-back-soon = Zurück aus der Zurückstellung

overview-open-calendar = Kalender öffnen

overview-waiting-for-replies = Warten auf Antworten

overview-waiting-meta = { $count ->
    [one] 1 Nachricht
   *[other] { $count } Nachrichten
}

overview-waiting-meta-overdue = { $count ->
    [one] 1 Nachricht
   *[other] { $count } Nachrichten
} · { $overdue } überfällig

overview-to-sent = An { $to } · gesendet { $sent }

overview-overdue-tag = Überfällig

overview-remind = Erinnerung { $when }

overview-more = { $count ->
    [one] 1 weitere
   *[other] { $count } weitere
}

overview-open-waiting = „Warten auf Antwort“ öffnen

overview-inbox-activity = Posteingangsaktivität

overview-last-two-weeks = Letzte 14 Tage

overview-this-week = { $count ->
    [one] Nachricht in den letzten 7 Tagen
   *[other] Nachrichten in den letzten 7 Tagen
}

overview-vs-last-week = { $percent } % ggü. letzter Woche

overview-day-count = { $day }: { $count ->
    [one] 1 Nachricht
   *[other] { $count } Nachrichten
}

overview-top-senders = Wer am meisten geschrieben hat

overview-no-mail-lately = Keine neuen E-Mails in den letzten zwei Wochen.
