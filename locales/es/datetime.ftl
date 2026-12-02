datetime-type-a-time-tmrw-at-6 = Escribe una hora: mañana a las 6, el próximo viernes a las 9, en 2 horas…

datetime-the-first-time-of-a-repeating = { $when } · la primera vez de una hora que se repite ({ $repeat })

datetime-not-a-time-picacho-can-read = Picacho no entiende esa hora. Prueba con «mañana a las 6».

datetime-choose-a-time-in-the-future = Elige una hora futura.

datetime-that-time-doesnt-exist-here-the = Esa hora no existe aquí (por el cambio de hora). Elige otra.

datetime-mo = Lu

datetime-tu = Ma

datetime-we = Mi

datetime-th = Ju

datetime-fr = Vi

datetime-sa = Sá

datetime-su = Do

datetime-cancel = Cancelar

datetime-repeat = { $unit ->
        [minute] { $interval ->
            [1] cada minuto
           *[other] cada { $interval } minutos
        }
        [hour] { $interval ->
            [1] cada hora
           *[other] cada { $interval } horas
        }
        [day] { $interval ->
            [1] cada día
           *[other] cada { $interval } días
        }
        [week] { $interval ->
            [1] cada semana
           *[other] cada { $interval } semanas
        }
        [month] { $interval ->
            [1] cada mes
           *[other] cada { $interval } meses
        }
       *[year] { $interval ->
            [1] cada año
           *[other] cada { $interval } años
        }
    }

datetime-repeat-on-days = { $repeat } los { $days }
