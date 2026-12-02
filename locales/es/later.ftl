later-snoozing-needs-mail-kept-on-the = Para posponer, el correo debe guardarse en el servidor (IMAP).

later-snooze-until = Posponer hasta

later-snoozed-messages-until = { $count ->
        [1] Pospuesto hasta { $when }
       *[other] { $count } mensajes pospuestos hasta { $when }
    }

later-couldnt-snooze = No se pudo posponer: { $e }

later-back-from-snooze = De vuelta tras posponerse: { $subject }

later-snoozed-messages-are-back-in-the = { $count ->
        [one] { $count } mensaje pospuesto ha vuelto a la bandeja de entrada
       *[other] { $count } mensajes pospuestos han vuelto a la bandeja de entrada
    }

later-couldnt-bring-back-snoozed-mail = No se pudo recuperar el correo pospuesto: { $e }

later-unsnooze = Dejar de posponer

later-snooze-until-another-time = @Posponer hasta otro momento

later-snoozed-until-it-comes-back-to = Pospuesto hasta { $when }. Volverá a la bandeja de entrada como no leído.

later-searching-on-the-server = Buscando en { $mailbox_label } en el servidor…

later-try-again = Reintentar

later-the-newest-of-matches-on-the = { $count ->
        [one] Los { $newest } más recientes de { $total } resultado en el servidor
       *[other] Los { $newest } más recientes de { $total } resultados en el servidor
    }

later-no-matches-on-the-server = No hay resultados en el servidor

later-matches-on-the-server = { $count ->
        [one] { $shown } resultado en el servidor
       *[other] { $shown } resultados en el servidor
    }

later-show-local-matches = Mostrar resultados locales

later-only-mail-on-this-computer-is = Solo se busca en el correo de este dispositivo.

later-search-gmail = Buscar en Gmail · ↩

later-search-the-server = Buscar en el servidor · ↩

later-show-all-mail = Mostrar todo el correo

later-searches-on-the-server-look-in-an-accounts-folders = Las búsquedas guardadas en el servidor buscan en las carpetas de una cuenta: abre primero una de ellas o Todo el correo de la cuenta.

later-running-a-search-kept-on-the-server = Ejecutando «{ $name }» en { $mailbox_label } en el servidor…

later-a-search-kept-on-the-server-found-nothing = «{ $name }» en el servidor no encuentra nada aquí

later-the-newest-a-search-kept-on-the-server-found = { $count ->
        [one] Los { $newest } más recientes de { $total } mensaje que encuentra «{ $name }» en el servidor
       *[other] Los { $newest } más recientes de { $total } mensajes que encuentra «{ $name }» en el servidor
    }

later-what-a-search-kept-on-the-server-found = { $count ->
        [one] { $shown } mensaje que encuentra «{ $name }» en el servidor
       *[other] { $shown } mensajes que encuentra «{ $name }» en el servidor
    }

later-dont-send = No enviar

later-send-receipt = Enviar confirmación

later-asks-to-be-told-when-youve = { $sender } pide que se le avise cuando hayas leído este mensaje.

later-asks-that-be-told-when-youve = { $sender } pide que se avise a { $receipt_to } cuando hayas leído este mensaje.

later-read-receipt-sent = Confirmación de lectura enviada

later-the-read-receipt-wasnt-sent = No se envió la confirmación de lectura: { $e }

later-the-originals-attachments-couldnt-be-added = No se pudieron añadir los adjuntos del original: { $e }
