## El resumen general del Resumen (src/display/overview.rs)

overview-good-morning = Buenos días
overview-good-afternoon = Buenas tardes
overview-good-evening = Buenas noches

overview-brief-unread = { $count ->
    [one] Un mensaje sin leer
   *[other] { $count } mensajes sin leer
}
overview-brief-needs = { $count ->
    [one] una cosa que te necesita
   *[other] { $count } cosas que te necesitan
}
overview-brief-inbox = { $count ->
    [one] { $unread } te espera en la bandeja de entrada.
   *[other] { $unread } te esperan en la bandeja de entrada.
}
overview-brief-inbox-and-needs = { $count ->
    [one] { $unread } te espera en la bandeja de entrada, y el último resumen diario encontró { $needs }.
   *[other] { $unread } te esperan en la bandeja de entrada, y el último resumen diario encontró { $needs }.
}
overview-brief-read-but-needs = Estás al día, aunque el último resumen diario encontró { $needs }.
overview-brief-all-read = Todo lo de tu { $inbox } está leído.
overview-brief-inbox-word = bandeja de entrada
overview-brief-all-quiet = Estás al día. Hoy no hay nada esperándote.

overview-brief-replies = { $count ->
    [one] una respuesta
   *[other] { $count } respuestas
}
overview-brief-overdue = { $count ->
    [one] { $all ->
        [one] ya se ha pasado de plazo
       *[other] una se ha pasado de plazo
    }
   *[other] { $count } se han pasado de plazo
}
overview-brief-waiting = Esperas { $replies }.
overview-brief-waiting-overdue = Esperas { $replies }, y { $overdue }.

overview-brief-next-event = A continuación: { $event }.
overview-brief-event = { $title } { $when }

overview-brief-packages = { $count ->
    [one] Un paquete
   *[other] { $count } paquetes
}
overview-brief-on-the-way = { $count ->
    [one] { $packages } está en camino.
   *[other] { $packages } están en camino.
}
overview-brief-on-the-way-due = { $count ->
    [one] { $packages } está en camino y llega { $when }.
   *[other] { $packages } están en camino; el primero llega { $when }.
}

overview-brief-snoozed-link = { $count ->
    [one] Un mensaje pospuesto
   *[other] { $count } mensajes pospuestos
}
overview-brief-snoozed = { $count ->
    [one] { $snoozed } vuelve { $when }.
   *[other] { $snoozed } vuelven esta semana, el primero { $when }.
}

overview-brief-spent = { $count ->
    [one] Este mes has gastado { $amount }, en un recibo.
   *[other] Este mes has gastado { $amount }, en { $count } recibos.
}

overview-brief-trip-starts = { $trip } empieza { $when }.

overview-brief-trip-under-way = { $trip } ya ha empezado.

overview-brief-trip-to = Tu viaje a { $place }

overview-brief-next-trip = Tu próximo viaje

overview-brief-when-at = a las { $time }
overview-brief-when-today = hoy
overview-brief-when-tomorrow = mañana
overview-brief-when-tomorrow-at = mañana a las { $time }
overview-brief-when-on = el { $date }
overview-brief-when-on-at = el { $date } a las { $time }

overview-coming-up = Próximamente
overview-nothing-scheduled = No hay nada en tu calendario en las próximas dos semanas.
overview-all-day = Todo el día
overview-tomorrow = Mañana
overview-back-soon = De vuelta tras posponerse
overview-open-calendar = Abrir Calendario

overview-waiting-for-replies = Esperando respuesta
overview-waiting-meta = { $count ->
    [one] 1 mensaje
   *[other] { $count } mensajes
}
overview-waiting-meta-overdue = { $count ->
    [one] 1 mensaje
   *[other] { $count } mensajes
} · { $overdue } fuera de plazo
overview-to-sent = Para { $to } · enviado { $sent }
overview-overdue-tag = Fuera de plazo
overview-remind = Recordar { $when }
overview-more = { $count ->
    [one] 1 más
   *[other] { $count } más
}
overview-open-waiting = Abrir Esperando respuesta

overview-inbox-activity = Actividad de la bandeja de entrada
overview-last-two-weeks = Últimos 14 días
overview-this-week = { $count ->
    [one] mensaje en los últimos 7 días
   *[other] mensajes en los últimos 7 días
}
overview-vs-last-week = { $percent } % frente a la semana pasada
overview-day-count = { $day }: { $count ->
    [one] 1 mensaje
   *[other] { $count } mensajes
}
overview-top-senders = Quién escribió más
overview-no-mail-lately = No hay correo nuevo en las últimas dos semanas.
