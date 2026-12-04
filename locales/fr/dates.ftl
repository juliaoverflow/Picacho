# Picacho in French: a community translation of locales/en/dates.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

dates-time = %H:%M

dates-calendar-time = %H:%M

dates-later-time = %-H:%M

dates-month-day = %-d %b

dates-month-day-year = %-d %b %Y

dates-weekday-month-day = %a %-d %b

dates-weekday-month-day-year = %a %-d %b %Y

dates-month-day-time = %-d %b, %H:%M

dates-weekday-month-day-time = %a %-d %b, %H:%M

dates-weekday-month-day-year-time = %a %-d %b %Y, %H:%M

dates-month-year = %B %Y

dates-long-date = %A %-d %B %Y

dates-month-name-day-year = %-d %B %Y

dates-full = %-d %b %Y · %H:%M

dates-receipt = %a %-d %b %Y à %-H:%M

dates-repeat-until = %-d %b %Y

dates-event-start = %A %-d %B %Y, %H:%M

dates-event-end = %H:%M

dates-month =
    { $month ->
        [1] janvier
        [2] février
        [3] mars
        [4] avril
        [5] mai
        [6] juin
        [7] juillet
        [8] août
        [9] septembre
        [10] octobre
        [11] novembre
       *[12] décembre
    }

dates-month-short =
    { $month ->
        [1] janv.
        [2] févr.
        [3] mars
        [4] avr.
        [5] mai
        [6] juin
        [7] juil.
        [8] août
        [9] sept.
        [10] oct.
        [11] nov.
       *[12] déc.
    }

dates-weekday =
    { $day ->
        [1] lundi
        [2] mardi
        [3] mercredi
        [4] jeudi
        [5] vendredi
        [6] samedi
       *[7] dimanche
    }

dates-weekday-short =
    { $day ->
        [1] lun.
        [2] mar.
        [3] mer.
        [4] jeu.
        [5] ven.
        [6] sam.
       *[7] dim.
    }

dates-am-pm =
    { $half ->
        [am] AM
       *[pm] PM
    }

dates-long-weekday-month-day = %A %-d %B
