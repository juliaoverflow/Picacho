# Fechas y horas (src/i18n/dates.rs): patrones de chrono; consulta
# locales/en/dates.ftl.

dates-time = %-H:%M

dates-calendar-time = %H:%M

dates-later-time = %-H:%M

dates-month-day = %-d %b

dates-month-day-year = %-d %b %Y

dates-weekday-month-day = %a, %-d %b

dates-weekday-month-day-year = %a, %-d %b %Y

dates-month-day-time = %-d %b, %H:%M

dates-weekday-month-day-time = %a, %-d %b, %H:%M

dates-weekday-month-day-year-time = %a, %-d %b %Y, %H:%M

dates-month-year = %B de %Y

dates-long-date = %A, %-d de %B de %Y

dates-month-name-day-year = %-d de %B de %Y

dates-full = %-d %b %Y · %-H:%M

dates-receipt = %a, %-d %b %Y a las %-H:%M

dates-repeat-until = %-d %b %Y

dates-event-start = %A, %-d de %B de %Y, %H:%M

dates-event-end = %H:%M

dates-month = { $month ->
        [1] enero
        [2] febrero
        [3] marzo
        [4] abril
        [5] mayo
        [6] junio
        [7] julio
        [8] agosto
        [9] septiembre
        [10] octubre
        [11] noviembre
       *[12] diciembre
    }

dates-month-short = { $month ->
        [1] ene
        [2] feb
        [3] mar
        [4] abr
        [5] may
        [6] jun
        [7] jul
        [8] ago
        [9] sept
        [10] oct
        [11] nov
       *[12] dic
    }

dates-weekday = { $day ->
        [1] lunes
        [2] martes
        [3] miércoles
        [4] jueves
        [5] viernes
        [6] sábado
       *[7] domingo
    }

dates-weekday-short = { $day ->
        [1] lun
        [2] mar
        [3] mié
        [4] jue
        [5] vie
        [6] sáb
       *[7] dom
    }

dates-am-pm = { $half ->
        [am] a. m.
       *[pm] p. m.
    }

dates-long-weekday-month-day = %A, %-d de %B
