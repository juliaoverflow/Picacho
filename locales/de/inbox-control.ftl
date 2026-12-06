# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

inbox-control-inbox-control = POSTEINGANGSKONTROLLE

inbox-control-vip = VIP

inbox-control-vips = VIPs

inbox-control-screener = Filter für neue Absender

inbox-control-notifications = Benachrichtigungen

inbox-control-quiet-hours = Ruhezeiten

inbox-control-vip-placeholder = Adresse oder @domain, z. B. chef@arbeit.example

inbox-control-starts-placeholder = Von, z. B. 22:00

inbox-control-ends-placeholder = Bis, z. B. 07:00

inbox-control-day-mon = Mo

inbox-control-day-tue = Di

inbox-control-day-wed = Mi

inbox-control-day-thu = Do

inbox-control-day-fri = Fr

inbox-control-day-sat = Sa

inbox-control-day-sun = So

inbox-control-every-day = Jeden Tag

inbox-control-weekdays = Werktags

inbox-control-weekends = Wochenende

inbox-control-no-days = Keine Tage

inbox-control-notify-everything = Alles

inbox-control-notify-primary-and-vips = Allgemein & VIPs

inbox-control-notify-vips-only = Nur VIPs

inbox-control-add-to-vips = Absender zu VIPs hinzufügen

inbox-control-remove-from-vips = Absender aus VIPs entfernen

inbox-control-approve-sender = Absender zulassen

inbox-control-route-to-category = In eine Kategorie zulassen …

inbox-control-block-sender = Absender blockieren

inbox-control-now-a-vip = { $from } ist ein VIP: E-Mails dieser Person werden gekennzeichnet und immer gemeldet

inbox-control-no-longer-a-vip = { $from } ist kein VIP mehr

inbox-control-approved = { $from } zugelassen: E-Mails dieser Person kommen in Ihren Posteingang

inbox-control-approved-several = { $count ->
        [one] { $count } Absender
       *[other] { $count } Absender
    } zugelassen: Ihre E-Mails kommen in Ihren Posteingang

inbox-control-blocked-several = { $count ->
        [one] { $count } Absender
       *[other] { $count } Absender
    } blockiert: Ihre E-Mails kommen in den Papierkorb

inbox-control-enter-times-like = Geben Sie Zeiten wie 22:00 und 07:00 ein

inbox-control-choose-a-day = Wählen Sie die Tage, an denen es gilt

inbox-control-paused-until = Benachrichtigungen pausiert bis { $time }

inbox-control-back-to-inbox = Zurück zum Posteingang

inbox-control-waiting-in-screener = { $count ->
        [one] { $count } Nachricht von jemand Neuem wartet im Filter für neue Absender
       *[other] { $count } Nachrichten von Ihnen unbekannten Personen warten im Filter für neue Absender
    }

inbox-control-review = Prüfen

inbox-control-vips-about = E-Mails Ihrer VIPs

inbox-control-screener-empty = Niemand Neues wartet: E-Mails von Erstabsendern erscheinen hier, bis Sie entscheiden

inbox-control-first-time-sender = { $count ->
        [one] Erste E-Mail von diesem Absender
       *[other] { $count } E-Mails von diesem neuen Absender
    }

inbox-control-approve = Zulassen

inbox-control-category = Kategorie

inbox-control-block = Blockieren

inbox-control-remove = Entfernen

inbox-control-vips-caption = E-Mails von VIPs werden mit einer Krone gekennzeichnet, in der Seitenleiste unter VIPs gesammelt und unabhängig von den Benachrichtigungseinstellungen unten gemeldet.

inbox-control-add-vip = VIP hinzufügen

inbox-control-screen-new-senders = Erstabsender filtern

inbox-control-screen-new-senders-caption = E-Mails von jemandem, der nicht in Ihren Kontakten ist und dem Sie nie geschrieben haben, warten ungemeldet im Filter für neue Absender, bis Sie die Person zulassen, blockieren oder einsortieren. Auf dem Server wird nichts verschoben.

inbox-control-none-approved = Noch keine Absender zugelassen

inbox-control-approved-sender = { $from } wird zugelassen

inbox-control-forget = Vergessen

inbox-control-alert-for = Melden bei

inbox-control-alert-for-caption = Welche neuen E-Mails Picacho meldet. VIPs werden immer gemeldet.

inbox-control-alert-category = Melden bei { $category }

inbox-control-quiet-hours-caption = In diesen Zeiten wird nichts gemeldet; E-Mails kommen trotzdem an.

inbox-control-window = { $start } – { $end }

inbox-control-add-quiet-time = Ruhezeit hinzufügen

inbox-control-add = Hinzufügen

inbox-control-vips-break-through = VIPs durchlassen

inbox-control-vips-break-through-caption = E-Mails von VIPs während der Ruhezeiten melden

inbox-control-resume = Fortsetzen

inbox-control-pause-notifications = Benachrichtigungen pausieren

inbox-control-for-an-hour = Für eine Stunde

inbox-control-until-tomorrow = Bis morgen früh

inbox-control-delivery = Zustellung

inbox-control-scheduled-delivery = E-Mails nach Zeitplan zustellen

inbox-control-scheduled-delivery-caption = Neue E-Mails warten, ohne Meldung und ohne gezählt zu werden, und kommen zu den Zeiten unten gesammelt in deinem Posteingang an. Auf dem Server ändert sich nichts, und die Suche findet sie weiterhin.

inbox-control-delivery-times = Zustellen um

inbox-control-no-delivery-times = Keine Zustellzeiten: E-Mails kommen an, sobald sie eintreffen

inbox-control-delivery-placeholder = Uhrzeit, z. B. 09:00

inbox-control-add-delivery-time = Uhrzeit hinzufügen

inbox-control-remove-delivery-time = { $time } entfernen

inbox-control-delivery-days = Zustelltage

inbox-control-deliver-vips-at-once = E-Mails von VIPs sofort zustellen

inbox-control-deliver-vips-at-once-caption = E-Mails von VIPs kommen sofort an und werden wie gewohnt gemeldet

inbox-control-next-delivery = Nächste Zustellung um { $time }

inbox-control-no-delivery-scheduled = Keine Zustellung geplant: Wähle eine Uhrzeit und einen Tag

inbox-control-waiting-count = { $count ->
        [one] { $count } Nachricht wartet
       *[other] { $count } Nachrichten warten
    }

inbox-control-waiting-for-delivery = { $count ->
        [one] { $count } Nachricht wartet auf die Zustellung um { $time }
       *[other] { $count } Nachrichten warten auf die Zustellung um { $time }
    }

inbox-control-waiting-for-delivery-now = { $count ->
        [one] { $count } Nachricht wartet auf die Zustellung
       *[other] { $count } Nachrichten warten auf die Zustellung
    }

inbox-control-deliver-now = Jetzt zustellen

inbox-control-deliver-mail-now = E-Mails jetzt zustellen

inbox-control-delivered = { $count ->
        [one] { $count } Nachricht zugestellt
       *[other] { $count } Nachrichten zugestellt
    }

inbox-control-enter-a-time-like = Gib eine Uhrzeit wie 09:00 ein

inbox-control-too-many-delivery-times = Höchstens { $count } Zustellzeiten
