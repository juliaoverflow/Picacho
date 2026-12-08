redirect-title = Redirigir mensaje

redirect-menu = Redirigir…

redirect-send = Redirigir

redirect-to-placeholder = Para: direcciones separadas por comas

redirect-explained = El mensaje sigue tal cual: de { $sender }, con su asunto, texto y adjuntos sin cambios. Sus nuevos destinatarios pueden ver que lo redirigiste, y las respuestas van a { $sender }.

redirect-service-cant = { $service } no puede redirigir mensajes tal cual, así que este se envía como adjunto de un mensaje nuevo tuyo.

redirect-stays-encrypted = Este mensaje está cifrado para ti: si se redirige tal cual, sus nuevos destinatarios no podrán leerlo.

redirect-account-gone = La cuenta de este mensaje ya no está en Picacho.

redirect-redirecting = { $count ->
        [1] Redirigiendo a { $to }
       *[other] Redirigiendo a { $count } direcciones: { $to }
    }

redirect-sent = { $count ->
        [1] Redirigido a { $to }
       *[other] Redirigido a { $count } direcciones: { $to }
    }

redirect-sent-as-attachment = { $count ->
        [1] Enviado a { $to } como adjunto
       *[other] Enviado a { $count } direcciones como adjunto: { $to }
    }

redirect-canceled = Redirección cancelada

redirect-failed = No se pudo redirigir: { $error }

redirect-sent-encrypted = { $count ->
        [1] Enviado a { $to } adjunto a un mensaje cifrado, como exige una regla por destinatario
       *[other] Enviado a { $count } direcciones adjunto a un mensaje cifrado, como exige una regla por destinatario: { $to }
    }
