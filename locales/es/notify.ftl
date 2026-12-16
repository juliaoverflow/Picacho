notify-new-messages = { $count ->
        [1] Mensaje nuevo
       *[other] { $count } mensajes nuevos
    }

notify-a-snoozed-message-is-back-in = Un mensaje pospuesto ha vuelto a la bandeja de entrada

notify-snoozed-messages-are-back-in-the = { $count ->
        [one] { $count } mensaje pospuesto ha vuelto a la bandeja de entrada
       *[other] { $count } mensajes pospuestos han vuelto a la bandeja de entrada
    }

notify-back-from-snooze = De vuelta tras posponerse

notify-scheduled-message-sent = Mensaje programado enviado

notify-no-reply-yet = Aún sin respuesta

notify-a-message-without-a-reply = Un mensaje del que esperas respuesta no la ha recibido

notify-messages-without-a-reply = { $count ->
        [one] { $count } mensaje del que esperas respuesta no la ha recibido
       *[other] { $count } mensajes de los que esperas respuesta no la han recibido
    }

notify-to = { $subject } — para { $to }

notify-a-scheduled-message-wasnt-sent = No se envió un mensaje programado

notify-its-in-drafts = Está en Borradores.

notify-its-in-drafts-2 = { $subject }: { $error } Está en Borradores.

notify-no-subject = (Sin asunto)

notify-upcoming-event = Próximo evento

notify-calendar = Calendario

notify-open = Abrir

notify-actions = Acciones

notify-mark-as-read = Marcar como leído

notify-archive = Archivar

notify-delete = Eliminar

notify-reply = Responder
notify-join-meeting = Unirse a la reunión

notify-mark-all-as-read = Marcar todo como leído

notify-archive-all = Archivar todo

notify-delete-all = Eliminar todo

notify-the-account-is-gone = La cuenta ya no existe

notify-digest-title = Tu resumen · { $day }

notify-digest-ready = { $count ->
    [one] Tu resumen de 1 conversación o mensaje está listo.
   *[other] Tu resumen de { $count } conversaciones y mensajes está listo.
}

notify-digest-ready-needs = { $needs ->
    [one] Tu resumen de { $count } conversaciones y mensajes está listo; 1 te necesita.
   *[other] Tu resumen de { $count } conversaciones y mensajes está listo; { $needs } te necesitan.
}

notify-outbox-message-sent = Mensaje de la Bandeja de salida enviado

notify-an-outbox-message-wasnt-sent = No se pudo enviar un mensaje de la Bandeja de salida

notify-its-in-the-outbox = Espera en la Bandeja de salida.

notify-its-in-the-outbox-2 = { $subject }: { $error } Espera en la Bandeja de salida.

notify-picacho-is-locked-with-a-security-key = Picacho está bloqueado con una llave de seguridad

notify-open-picacho-and-unlock-it = No se revisa el correo hasta que abras Picacho y lo desbloquees con tu llave de seguridad.

notify-keep-in-touch = Mantener el contacto
notify-keep-in-touch-one = Es hora de escribir a { $name }
notify-keep-in-touch-many = { $count } personas con las que retomar el contacto
notify-keep-in-touch-someone = Es hora de escribir a alguien con quien mantienes el contacto
notify-contacts = Contactos

notify-dismiss = Descartar

notify-snooze-minutes = Posponer 10 minutos
