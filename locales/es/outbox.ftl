# src/manage/outbox.rs: mensajes enviados sin conexión, que esperan en la Bandeja de salida (src/display/outbox.rs).

outbox-title = Bandeja de salida

outbox-caption = Los mensajes enviados sin conexión esperan aquí y se envían en cuanto haya conexión. Abre uno para cambiarlo antes de que se envíe.

outbox-empty = No hay nada esperando para enviarse.

outbox-status = { $count ->
    [one] 1 mensaje esperando para enviarse
   *[other] { $count } mensajes esperando para enviarse
}

outbox-status-failed = { $failed ->
    [one] { $count } en la Bandeja de salida, 1 sin enviar
   *[other] { $count } en la Bandeja de salida, { $failed } sin enviar
}

outbox-to = Para { $to }

outbox-waiting = Esperando conexión desde { $since }

outbox-waiting-tried = { $count ->
    [one] Esperando desde { $since }, se intentó una vez: { $reason }
   *[other] Esperando desde { $since }, se intentó { $count } veces: { $reason }
}

outbox-sending = Enviando…

outbox-failed = No se envió: { $error }

outbox-send-now = Enviar ahora

outbox-try-again = Reintentar

outbox-send-all = Enviar todo ahora

outbox-edit = Editar

outbox-move-to-drafts = Mover a Borradores

outbox-delete = Eliminar

outbox-being-sent = Este mensaje se está enviando.

outbox-moved-to-drafts = Movido a Borradores. Solo se enviará cuando lo vuelvas a enviar.

outbox-saved-offline = Sin conexión: el mensaje espera en la Bandeja de salida y se enviará cuando vuelvas a estar en línea.

outbox-message-sent = Mensaje de la Bandeja de salida enviado. { $notes }

outbox-couldnt-send = No se pudo enviar un mensaje de la Bandeja de salida: { $error } Espera ahí a que lo corrijas.

outbox-draft-waiting = En la Bandeja de salida, esperando conexión · { $body }

outbox-draft-failed = En la Bandeja de salida, sin enviar: { $send_error } · { $body }

outbox-banner-waiting = En la Bandeja de salida: se enviará en cuanto haya conexión, salvo mientras esté abierto aquí.

outbox-banner-failed = En la Bandeja de salida, sin enviar: { $send_error } Cámbialo y vuelve a enviarlo.
