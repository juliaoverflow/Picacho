compose-that-email-link-isnt-valid = Ese enlace de correo no es válido.

compose-no-list-to-reply-to = Este mensaje no es de una lista de correo que acepte respuestas por correo.

compose-this-scheduled-message-is-being-sent = Este mensaje programado se está enviando ahora.

compose-new-message = Mensaje nuevo

compose-connect-an-account-before-sending-your = Conecta una cuenta antes de enviar. Tu borrador está guardado.

compose-message-sent = Mensaje enviado

compose-message-sent-waiting = Mensaje enviado. Estará en Esperando respuesta hasta que alguien responda.

compose-message-sent-2 = Mensaje enviado. { $notes }

compose-scheduled-to-send = Programado para enviarse { $when }.

compose-handed-to-the-server-which-sends = Entregado al servidor, que lo enviará { $when }, aunque Picacho esté cerrado.

compose-the-server-couldnt-take-it-picacho = El servidor no pudo aceptarlo ({ $e }); Picacho lo enviará { $when }.

compose-its-account-was-removed = Se quitó su cuenta.

compose-scheduled-message-sent = Mensaje programado enviado. { $notes }

compose-a-scheduled-message-wasnt-sent-its = No se envió un mensaje programado: { $error } Está en Borradores.

compose-from-was-reset-to = { $gone } El remitente se restableció a { $from }.

compose-sending-messages = { $count ->
        [one] Enviando { $count } mensaje…
       *[other] Enviando { $count } mensajes…
    }

compose-sending = Enviando…

compose-undo = Deshacer

compose-merge-sent = { $count ->
        [one] Se envió 1 mensaje
       *[other] Se enviaron { $count } mensajes
    }

compose-merge-some-failed = Se enviaron { $sent } de { $count }. Sin enviar: { $failed }

compose-merge-already-sending = Ya se está enviando una combinación de correspondencia; esta podrá salir cuando termine.

compose-merge-resuming = { $count ->
        [one] Enviando el último mensaje de la combinación de correspondencia, pendiente cuando Picacho se detuvo
       *[other] Enviando los { $count } mensajes de la combinación de correspondencia pendientes cuando Picacho se detuvo
    }

compose-saved-to-drafts = Guardado en Borradores
compose-this-message-cant-be-edited-as-new = La cuenta de este mensaje no está configurada aquí, así que no se puede editar como mensaje nuevo.
compose-the-message-couldnt-be-opened-as-new = No se pudo abrir el mensaje como mensaje nuevo: { $e }

compose-plus-tag-refused = { $error } El remitente vuelve a ser { $from }: envía de nuevo para enviar desde ahí. Las respuestas desde { $from } saldrán desde esa dirección y no desde sus direcciones con +, hasta que una de ellas se envíe.
