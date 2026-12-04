# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

datetime-type-a-time-tmrw-at-6 = Zeit eingeben: morgen um 6, nächsten Fr 9 Uhr, in 2 Std. …

datetime-the-first-time-of-a-repeating = { $when } · das erste Mal einer wiederkehrenden Zeit ({ $repeat })

datetime-not-a-time-picacho-can-read = Keine Zeit, die Picacho lesen kann. Versuchen Sie „morgen um 6“.

datetime-choose-a-time-in-the-future = Wählen Sie eine Zeit in der Zukunft.

datetime-that-time-doesnt-exist-here-the = Diese Uhrzeit gibt es hier nicht (Zeitumstellung). Wählen Sie eine andere.

datetime-mo = Mo

datetime-tu = Di

datetime-we = Mi

datetime-th = Do

datetime-fr = Fr

datetime-sa = Sa

datetime-su = So

datetime-cancel = Abbrechen

datetime-repeat = { $unit ->
        [minute] { $interval ->
            [1] jede Minute
           *[other] alle { $interval } Minuten
        }
        [hour] { $interval ->
            [1] jede Stunde
           *[other] alle { $interval } Stunden
        }
        [day] { $interval ->
            [1] jeden Tag
           *[other] alle { $interval } Tage
        }
        [week] { $interval ->
            [1] jede Woche
           *[other] alle { $interval } Wochen
        }
        [month] { $interval ->
            [1] jeden Monat
           *[other] alle { $interval } Monate
        }
       *[year] { $interval ->
            [1] jedes Jahr
           *[other] alle { $interval } Jahre
        }
    }

datetime-repeat-on-days = { $repeat } am { $days }
