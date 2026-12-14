subscriptions-mark-all-as-read = Marcar todo como leído

subscriptions-mark-all-as-unread = Marcar todo como no leído

subscriptions-move-all-to-inbox = Mover todo a la bandeja de entrada

subscriptions-archive-all = Archivar todo

subscriptions-move-all-to-spam = Mover todo a spam

subscriptions-move-all-to-trash = Mover todo a la papelera

subscriptions-move-all-to-folder = Mover todo a una carpeta…

subscriptions-message = { $count ->
        [one] { $shown } mensaje
       *[other] { $shown } mensajes
    }

subscriptions-marked-from-as-read = Se marcaron como leídos { $messages } de { $who }

subscriptions-marked-from-as-unread = Se marcaron como no leídos { $messages } de { $who }

subscriptions-moved-from-to = Se movieron { $messages } de { $who } a { $to }

subscriptions-couldnt-change-s-mail = No se pudo cambiar el correo de { $who }: { $e }

subscriptions-add-this-mailboxs-account-to-unsubscribe = Añade la cuenta de este buzón para cancelar la suscripción.

subscriptions-checking-how-to-unsubscribe-from = Comprobando cómo cancelar la suscripción a { $who }…

subscriptions-couldnt-unsubscribe = No se pudo cancelar la suscripción: { $e }

subscriptions-email-to-unsubscribe = ¿Escribir a { $to } para cancelar la suscripción?

subscriptions-a-message-saying-unsubscribe-with-the = Se enviará un mensaje que dice "unsubscribe", con el asunto "{ $subject }", desde { $email } a { $to }.

subscriptions-send = Enviar

subscriptions-open-s-unsubscribe-page = ¿Abrir la página para cancelar la suscripción a { $who }?

subscriptions-will-open-in-your-browser = { $url } se abrirá en tu navegador.

subscriptions-open = Abrir

subscriptions-the-senders-signature-doesnt-cover-this =
    {""}

    La firma del remitente no cubre esta solicitud, así que puede que no venga de { $address }.

subscriptions-cancel = Cancelar

subscriptions-unsubscribed-from = Se canceló la suscripción a { $who }

subscriptions-picacho-only-opens-web-and-email = Picacho solo abre enlaces web y de correo.

subscriptions-finish-unsubscribing-from-on-the-page = Termina de cancelar la suscripción a { $who } en la página que se abrió

subscriptions-unsubscribed = Suscripción cancelada

subscriptions-unsubscribing = Cancelando la suscripción…

subscriptions-unsubscribe = Cancelar suscripción

subscriptions-this-message-is-from-a-mailing = Este mensaje es de una lista de correo o suscripción.

subscriptions-subscriptions = Suscripciones

subscriptions-choose-a-subscription-to-see-its = Elige una suscripción para ver su correo

subscriptions-subscribed = Suscritas · { $shown }

subscriptions-unsubscribed-2 = Canceladas · { $shown }

subscriptions-senders-whose-mail-offers-to-unsubscribe = Remitentes cuyo correo ofrece cancelar la suscripción

subscriptions-sender-message-unread = { $senders ->
        [one] { $senders_shown } remitente
       *[other] { $senders_shown } remitentes
    } · { $messages ->
        [one] { $messages_shown } mensaje
       *[other] { $messages_shown } mensajes
    } · { $unread } sin leer

subscriptions-loading = Cargando…

subscriptions-you-havent-unsubscribed-from-anything-yet = Aún no has cancelado ninguna suscripción

subscriptions-no-subscriptions-found = No se encontraron suscripciones

subscriptions-more-actions = @Más acciones

subscriptions-unread = { $count ->
        [one] { $shown } sin leer
       *[other] { $shown } sin leer
    }

subscriptions-message-2 = { $count ->
        [one] { $shown } mensaje
       *[other] { $shown } mensajes
    }

subscriptions-selected = { $count ->
        [one] { $shown } seleccionado
       *[other] { $shown } seleccionados
    }

subscriptions-mark-as-read = @Marcar como leído

subscriptions-move-to-trash = @Mover a la papelera

subscriptions-done = Listo

subscriptions-back-to-subscriptions = @Volver a suscripciones

subscriptions-message-unread = { $address } · { $count ->
        [one] { $shown } mensaje
       *[other] { $shown } mensajes
    } · { $unread } sin leer

subscriptions-no-messages = No hay mensajes

subscriptions-back-to-the-list = @Volver a la lista

subscriptions-subscriptions-2 = Suscripciones › { $name }

subscriptions-last-email = Último correo { $date }

# The stream of newsletters from the Inbox, read one article at a time
subscriptions-reading = Lectura

# Button over the subscriptions that opens Reading
subscriptions-read = Leer

subscriptions-read-newsletters = Leer boletines

subscriptions-back-to-reading = @Volver a Lectura

subscriptions-reading-archive = @Archivar

subscriptions-reading-nothing = No hay boletines esperando en la bandeja de entrada

subscriptions-reading-no-subject = (Sin asunto)

subscriptions-reading-articles = { $count ->
        [one] { $shown } artículo
       *[other] { $shown } artículos
    } · { $unread } sin leer

# Switch in Reading and in Settings → Rules & Layout; off at first
subscriptions-reading-hide-inbox = Ocultar boletines de la bandeja de entrada

subscriptions-reading-hide-inbox-caption = Los boletines de remitentes a los que estás suscrito solo aparecen en Lectura.
