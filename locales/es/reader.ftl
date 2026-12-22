reader-names-and-more = { $count ->
        [one] { $names } y { $shown } más
       *[other] { $names } y { $shown } más
    }

reader-message = Mensaje

reader-messages-selected = { $count ->
        [one] { $shown } mensaje seleccionado
       *[other] { $shown } mensajes seleccionados
    }

reader-unread-from = { $count ->
       *[other] { $shown } sin leer · de { $who }
    }

reader-from = De { $who }

reader-mark-as-read = Marcar como leído

reader-mark-as-unread = Marcar como no leído

reader-unstar = Quitar destacado

reader-star = Destacar

reader-archive = Archivar

reader-move-to-inbox = Mover a la bandeja de entrada

reader-move-to-spam = Mover a spam

reader-move-to-trash = Mover a la papelera

reader-move-to-folder = Mover a una carpeta…

reader-copy-to-folder = Copiar a una carpeta…

reader-clear-selection = Borrar selección

reader-no-message-selected = No hay ningún mensaje seleccionado

reader-message-actions = Acciones del mensaje

reader-back-to-messages = @Volver a los mensajes

reader-reply = Responder

reader-reply-all = @Responder a todos

reader-reply-all-2 = Responder a todos

reader-reply-list = @Responder a la lista

reader-reply-list-2 = Responder a la lista

reader-mailing-list = Lista de correo

reader-list-help = Ayuda

reader-list-subscribe = Suscribirse

reader-list-unsubscribe = Cancelar suscripción

reader-list-post = Publicar

reader-list-owner = Propietario

reader-list-archive = Archivo

reader-list-on-the-web = { $kind } (web)

reader-list-by-email = { $kind } (correo)
reader-view-in-archive = Ver en el archivo

reader-forward = Reenviar

reader-open-in-new-window = @Abrir en una ventana nueva

reader-archive-message = @Archivar mensaje

reader-snooze-until = @Posponer hasta…

reader-remind-me-if-no-reply = @Recordármelo si no hay respuesta…

reader-mark-read-unread = @Marcar como leído / no leído

reader-move-to-trash-2 = @Mover a la papelera

reader-delete-permanently = @Eliminar definitivamente…

reader-preview = Vista previa

reader-save = Guardar

reader-failed = Fallido

reader-delayed = Retrasado

reader-delivered = Entregado

reader-relayed = Retransmitido

reader-expanded = Expandido

reader-transferred = Transferido

reader-opaque = Desconocido

reader-unknown = Desconocido

reader-delivery-report = Informe de entrega

reader-this-message-is-encrypted = Este mensaje está cifrado

reader-enter-your-pinal-password-to-read = Introduce tu contraseña de Pinal para leer el correo cifrado en este dispositivo. Tras restablecer la contraseña, usa la anterior o tu clave de recuperación.

reader-password-or-recovery-key = Contraseña o clave de recuperación

reader-unlocking = Desbloqueando…

reader-unlock = Desbloquear

reader-loading-message = Cargando mensaje…

reader-hide-details = Ocultar detalles

reader-show-details = Mostrar detalles

reader-message-details = Detalles del mensaje

reader-checking-the-sender = Comprobando el remitente…

reader-check-sender = Comprobar remitente

reader-looks-up-spf-dkim-and-dmarc = Consulta SPF, DKIM, DMARC y el logotipo de marca; el DNS del remitente puede ver cuándo.

reader-couldnt-check-the-sender-no-dns = No se pudo comprobar el remitente (sin respuesta DNS)

reader-show-raw = Mostrar sin procesar

reader-light-email = Correo claro

reader-dark-email = Correo oscuro

reader-formatted = Con formato

reader-show-the-senders-formatting = Mostrar el formato del remitente

reader-plain-text = Texto sin formato

reader-show-the-plain-text-version = Mostrar la versión de texto sin formato

reader-remote-images-and-styles-load-from = Las imágenes y estilos remotos se cargan desde los servidores del remitente

reader-remote-images-are-blocked-so-senders = Las imágenes remotas están bloqueadas para que los remitentes no sepan que abriste esto

reader-remote-images = Imágenes remotas

reader-trackers-blocked = { $count ->
        [one] Se bloqueó { $shown } imagen de rastreo oculta que avisa al remitente cuando abres esto
       *[other] Se bloquearon { $shown } imágenes de rastreo ocultas que avisan al remitente cuando abres esto
    }

reader-trackers-blocked-from = { $count ->
        [one] Se bloqueó { $shown } rastreador que avisa al remitente cuando abres esto: { $providers }
       *[other] Se bloquearon { $shown } rastreadores que avisan al remitente cuando abres esto: { $providers }
    }

reader-trackers-separator = { ", " }

reader-trackers-sites-you-blocked = sitios que bloqueaste

reader-trackers-your-address = imágenes que llevan tu dirección de correo

reader-view-headers = Ver cabeceras

reader-view-html = Ver HTML

reader-view-raw = Ver sin procesar

reader-couldnt-verify-the-signing-key-may = No se pudo verificar (puede que la clave de firma haya cambiado desde entonces)

reader-with-domain = { $to_uppercase } con el dominio { $d }

reader-not-checked-use-check-sender-in = Sin comprobar (usa Comprobar remitente en los detalles del mensaje)

reader-not-recorded = No registrado

reader-message-id = ID del mensaje

reader-created-at = Creado en

reader-from-2 = De

reader-sent-by = Enviado por

reader-to = Para

reader-subject = Asunto

reader-domain-asks-to-failures = { $verdict } (el dominio pide aplicar «{ $p }» a los fallos)

reader-note = Nota

reader-only-the-start-of-the-message = Solo el principio del mensaje está firmado; el texto que sigue podría haberse añadido.

reader-security = Seguridad

reader-copy-to-clipboard = Copiar al portapapeles

reader-download-raw = Descargar sin procesar

reader-this-message-has-no-html-part = Este mensaje no tiene parte HTML; es texto sin formato.

reader-suggested-replies = Respuestas sugeridas

reader-suggested-by-local-ai-right-click = Sugerida por la IA local. Haz clic derecho para que deje de sugerirla.

reader-couldnt-verify-key-may-have-changed = { $name } no se pudo verificar (puede que la clave haya cambiado)

reader-conversation-messages = CONVERSACIÓN · { $count ->
        [one] { $count } MENSAJE
       *[other] { $count } MENSAJES
    }

reader-to-2 = para { $to }

reader-more-messages = { $hidden ->
        [one] { $hidden } mensaje más
       *[other] { $hidden } mensajes más
    }

reader-to-undisclosed-recipients = para destinatarios ocultos

reader-to-cc = para { $to } · cc { $cc }

reader-cc-only = para destinatarios ocultos · cc { $cc }

reader-this-message-has-no-text-body = Este mensaje no tiene cuerpo de texto.

reader-hide-quoted-text = Ocultar texto citado

reader-show-quoted-text = Mostrar texto citado

reader-show-mail-labeled = Mostrar el correo con la etiqueta «{ $shown }»

reader-me = yo

reader-server-check = servidor:
reader-the-server-verified-the-signature = El servidor de correo verificó la firma S/MIME.
reader-the-server-found-the-signature-isnt-valid = El servidor de correo determinó que la firma S/MIME no es válida.
reader-signed-the-server-hasnt-checked-it = Firmado con S/MIME; el servidor de correo aún no lo ha comprobado.
reader-the-server-couldnt-check-the-signature = El servidor de correo no pudo comprobar la firma.

reader-tls-report = Informe TLS
reader-tls-report-from = Informe TLS de { $organization }, del { $start } al { $end }
reader-tls-report-no-policy = sin política
reader-tls-report-sessions = { $successes } entregados por TLS, { $failures } fallidos

reader-converted-by = { $known ->
        [both] { $by } convirtió una parte el { $date }, de { $was } a { $now }.
        [date] { $by } convirtió una parte el { $date }, de { $was }.
        [now] { $by } convirtió una parte de { $was } a { $now }.
       *[neither] { $by } convirtió una parte de { $was }.
    }

reader-converted-a-server = Un servidor

reader-converted-another-form = otra forma

reader-remote-content-for-this-sender = Contenido remoto de este remitente

reader-thread-show-as-tree = Árbol

reader-thread-show-by-date = Por fecha

# The open message, where a conversation's tree lists it
reader-thread-reading = Leyendo ahora

# A hunk of a patch in a message, quoted alone in a reply to comment under it
reader-quote-hunk = Citar en la respuesta

reader-copy-hunk = Copiar fragmento

reader-hunk-copied = Fragmento copiado

reader-hunk-too-large-to-copy = El fragmento es demasiado grande para el portapapeles de Android

reader-patch-more-lines = { $count ->
        [one] { $count } línea más del parche
       *[other] { $count } líneas más del parche
    }

# Bidirectional control characters ("Trojan Source") in a patch
reader-patch-reordering = Este parche tiene { $count ->
        [one] un carácter
       *[other] { $count } caracteres
    } que reordenan el texto y pueden ocultar lo que hace un cambio. Se muestran como sus códigos.

reader-dmarc-report = Informe DMARC
reader-dmarc-report-from = Informe DMARC de { $organization } sobre { $domain }, del { $start } al { $end }
reader-dmarc-report-totals = { $messages } mensajes: { $passed } superaron DMARC, { $failed } no ({ $quarantined } en cuarentena, { $rejected } rechazados)
reader-dmarc-report-policy = Política del dominio para el correo que no la supera: { $policy }, para el { $percent }% de él
reader-dmarc-report-policy-all = Política del dominio para el correo que no la supera: { $policy }
reader-dmarc-report-policy-testing = Política del dominio para el correo que no la supera: { $policy }, en modo de prueba
reader-dmarc-report-nonexistent = Subdominios que no existen: { $policy }
reader-report-domain = Dominio
reader-report-policy = Política
reader-report-successful = Correctas
reader-report-failed = Fallidas
reader-report-failures = Fallos
reader-report-failure = Fallo
reader-report-receiving-server = Servidor receptor
reader-report-sending-server = Servidor emisor
reader-report-sessions = Sesiones
reader-report-messages = Mensajes
reader-report-applied = Aplicado
reader-report-from-domain = Dominio del remitente
reader-report-pass = supera
reader-report-fail = falla
reader-report-neutral = neutro
reader-report-delivered = entregado
reader-report-quarantined = en cuarentena
reader-report-rejected = rechazado
reader-report-more = { $n } más sin mostrar

reader-feedback-report = Informe de comentarios

reader-feedback-report-kind = { $kind ->
        [abuse] Denuncia de spam
        [fraud] Denuncia de fraude
        [virus] Aviso de virus
        [not-spam] Aviso de no spam
        [auth-failure] Informe de fallo de autenticación
        *[other] Informe de comentarios
    }

reader-feedback-report-says = { $kind ->
        [abuse] Un destinatario marcó un mensaje como spam.
        [fraud] Un destinatario denunció un mensaje como fraude o phishing.
        [virus] Se avisó de que un mensaje llevaba un virus.
        [not-spam] Un destinatario marcó un mensaje como no spam.
        [auth-failure] Un mensaje no pasó una comprobación del remitente (DKIM, SPF o DMARC).
        *[other] Un proveedor de correo envió comentarios sobre un mensaje.
    }

reader-feedback-detail = Dato

reader-feedback-value = Valor

reader-feedback-from = De

reader-feedback-to = Para

reader-feedback-subject = Asunto

reader-feedback-sent = Enviado

reader-feedback-message-id = ID del mensaje

reader-feedback-envelope-from = Remitente del sobre

reader-feedback-envelope-to = Destinatario del sobre

reader-feedback-arrived = Recibido

reader-feedback-failed-check = Comprobación fallida
reader-feedback-check = { $check ->
        [adsp] el dominio dice que firma todo su correo (ADSP)
        [bodyhash] DKIM: el texto cambió después de firmarse
        [revoked] DKIM: la clave fue revocada
        [signature] DKIM: la firma no es válida
        [spf] SPF
        [dmarc] DMARC
        *[other] otra
    }
reader-feedback-unaligned = Sin alinear
reader-feedback-dkim-signature = Firma DKIM
reader-feedback-requested = Informe solicitado
reader-feedback-requested-by-signature = por la firma DKIM (r=y)
reader-feedback-spf-record = Registro SPF
reader-feedback-delivery = Entrega

reader-feedback-link = Enlace

reader-feedback-auth-results = Resultados de autenticación

reader-feedback-incidents = Veces denunciado

reader-feedback-reported-by = Denunciado por

reader-feedback-reported-with = Denunciado con

reader-keep-on-server = Guardar en el servidor

reader-tuta-sender-verified = Tuta verificó la clave del remitente.

reader-tuta-sender-verified-by-you = Tuta verificó la clave del remitente, que tú verificaste.

reader-tuta-sender-failed = Tuta no pudo verificar la clave del remitente.

reader-tuta-sender-downgraded = Cifrado más antiguo: el remitente no está verificado.

reader-smime-when-it-arrived = Al llegar: { $status }.

reader-smime-state-verified = verificada

reader-smime-state-not-valid = no válida

reader-smime-state-not-checked = no comprobada

reader-smime-checked-at = Comprobada { $date }.

proton-extras-deletes-itself = Este mensaje se elimina para todos el { $when }.

proton-extras-keep = Conservar

proton-extras-kept = No se eliminará sola.

proton-extras-scheduled = Proton envía este mensaje a la hora programada.

proton-extras-tuta-scheduled = Tuta envía este mensaje a la hora programada.

proton-extras-take-back = Recuperar

proton-extras-taken-back = Devuelto a Borradores.

proton-extras-eo-banner = Este mensaje enlaza a un mensaje protegido con contraseña.

proton-extras-eo-password = Contraseña

proton-extras-eo-open = Abrir

proton-extras-eo-reply = Responder

proton-extras-eo-send-reply = Enviar respuesta

proton-extras-eo-attach = Adjuntar archivos…

proton-extras-eo-remove-file = Quitar { $name }

proton-extras-eo-replied = Respuesta enviada a través de Proton.

proton-extras-eo-replied-tuta = Respuesta enviada a través de Tuta.

proton-extras-eo-password-first = Escribe primero la contraseña del mensaje.

tuta-report-spam = Marcar como spam

tuta-report-phishing = Denunciar phishing

tuta-reported-spam = Se avisó a Tuta de que es spam.

tuta-reported-phishing = Se avisó a Tuta de que es phishing.

tuta-report-asked-title = { $count ->
        [one] ¿Denunciar este mensaje a Tuta como spam?
       *[other] ¿Denunciar { $count } mensajes a Tuta como spam?
    }

tuta-report-asked-body = Así Tuta puede leer estos mensajes, y ningún otro, para mejorar su filtro de spam.

tuta-report-asked-report = Denunciar

reader-expired-on = Caducó el { $date }

reader-expired = Caducado

reader-reactions = Reacciones
reader-reacted = Reaccionó con { $emoji }
reader-reaction-chip = { $count ->
        [one] { $emoji }, 1 reacción
       *[other] { $emoji }, { $count } reacciones
    }
reader-reaction-you = Tú
reader-reaction-add = Añadir reacción
reader-reaction-more = Más emojis
reader-reaction-fewer = Menos emojis
reader-reaction-failed = Reacción no enviada: { $error }
