filters-text-to-look-for = Texto que buscar

filters-header-name = Nombre de la cabecera

filters-address-reason-or-label = Dirección, motivo o etiqueta

filters-out-of-office = Fuera de la oficina

filters-im-away-until-monday-and-will = Estoy fuera hasta el lunes y responderé cuando vuelva.

filters-2026-12-20-optional = 2026-12-20 (opcional)

filters-2026-12-31-optional = 2026-12-31 (opcional)

filters-type-what-the-filter-looks-for = Escribe lo que busca el filtro.

filters-choose-what-the-filter-does = Elige lo que hace el filtro.

filters-name-the-header-the-filter-looks = Indica la cabecera que mira el filtro.

filters-enter-the-address-mail-is-sent = Introduce la dirección a la que se reenvía el correo.

filters-write-why-mail-is-refused = Escribe por qué se rechaza el correo.

filters-name-the-label = Ponle nombre a la etiqueta.

filters-filters-saved-on-the-server = Filtros guardados en el servidor

filters-from-the-server = Del servidor: { $t }

filters-server-administrator = Administrador del servidor: { $t }

filters-this-server-also-offers-this-mailbox = Este servidor también ofrece este buzón por JMAP ({ $host }), que sincroniza más rápido y recibe los cambios al instante.

filters-made-while-offline-will-reach-the = { $count ->
        [one] Un cambio hecho sin conexión llegará
       *[other] { $shown } cambios hechos sin conexión llegarán
    } al servidor con la próxima conexión.

filters-asking-the-server = Preguntando al servidor…

filters-asking-the-server-for-its-filters = Pidiendo sus filtros al servidor…

filters-this-server-doesnt-offer-filters-managesieve = Este servidor no ofrece filtros (ManageSieve).

filters-try-again = Reintentar

filters-archive = Archivo

filters-spam = Spam

filters-trash = Papelera

filters-keep-in-the-inbox = mantener en la bandeja de entrada

filters-move-to = mover a { $folder }

filters-mark-as-read = marcar como leído

filters-send-a-copy-to = enviar una copia a { $to }

filters-send-on-to = reenviar a { $to }

filters-label = etiquetar «{ $l }»

filters-header = Cabecera { $header }

filters-has-picacho-can-show = «{ $other }» tiene { $n ->
        [one] { $n } filtro
       *[other] { $n } filtros
    } que Picacho puede mostrar{ $left_out ->
        [0] {""}
       *[other] , y { $left_out } más que no puede
    }.

filters-edit-them-here = Editarlos aquí

filters-keep-running = Seguir ejecutando «{ $other }»

filters-another-apps-filters-are-on-picachos = Los filtros de otra aplicación están activados. Los filtros de Picacho pueden ejecutarlos primero, para que se apliquen ambos.

filters-another-apps-filters-are-on-this = Los filtros de otra aplicación («{ $other }») están activados. Este servidor solo puede ejecutar un conjunto, así que al guardar los de Picacho se desactivan esos.

filters-no-filters-yet-mail-arriving-on = Aún no hay filtros. Clasifican el correo que llega al servidor, incluso con Picacho cerrado.

filters-then-stop = Y detenerse

filters-then-continue = Y continuar

filters-remove-filter = @Quitar filtro

filters-filters = Filtros

filters-delete = Eliminar

filters-star = Destacar

filters-mark-read = Marcar como leído

filters-label-2 = Etiquetar

filters-send-on = Reenviar

filters-refuse = Rechazar

filters-move-to-folder = Mover a una carpeta

filters-new-filter-when = Nuevo filtro: cuando

filters-make-a-folder-in-the-sidebar = Crea primero una carpeta en la barra lateral; los filtros mueven el correo a las carpetas propias de la cuenta.

filters-add-filter = Añadir filtro

filters-vacation-reply = Respuesta de vacaciones

filters-the-server-answers-mail-to-this = El servidor responde al correo de esta cuenta mientras estás fuera, una vez por remitente.

filters-the-server-answers-mail-to-this-2 = El servidor responde al correo de las direcciones de esta cuenta mientras estás fuera, una vez por remitente en los días elegidos abajo.

filters-subject = Asunto

filters-message = Mensaje

filters-answer-each-sender-once-every = Responder a cada remitente una vez cada

filters-day = Día

filters-3-days = 3 días

filters-week = Semana

filters-2-weeks = 2 semanas

filters-only-between = Solo entre

filters-leave-empty-to-answer-from-now = Déjalo vacío para responder desde ahora hasta que lo desactives.

filters-picachos-filters-are-on-for-this = Los filtros de Picacho están activados para esta cuenta.

filters-save-to-turn-these-filters-on = Guarda para activar estos filtros.

filters-saving = Guardando…

filters-save-filters = Guardar filtros

filters-act-star = destacar

filters-act-delete = eliminar

filters-act-refuse = rechazar

filters-kept-as-they-are = { $n ->
        [one] { $n } filtro creado en otro sitio tiene más de lo que pueden expresar los filtros de Picacho; se conserva tal cual.
       *[other] { $n } filtros creados en otro sitio tienen más de lo que pueden expresar los filtros de Picacho; se conservan tal cual.
    }

filters-test = { $field } { $negate ->
        [yes] { $matching ->
            [contains] no contiene
            [is] no es igual a
            [matches] no coincide con
           *[pattern] no coincide con el patrón
        }
       *[no] { $matching ->
            [contains] contiene
            [is] es
            [matches] coincide con
           *[pattern] coincide con el patrón
        }
    } «{ $text }»

filters-test-larger = { $negate ->
        [yes] no mayor de { $kb } KB
       *[no] mayor de { $kb } KB
    }

filters-test-smaller = { $negate ->
        [yes] no menor de { $kb } KB
       *[no] menor de { $kb } KB
    }

filters-test-attachment = { $negate ->
        [yes] no tiene adjuntos
       *[no] tiene adjuntos
    }

filters-rule = { $tests }: { $what }

filters-and = y

filters-or = o

filters-then = después

filters-add-test = Añadir condición

filters-add-action = Añadir acción

filters-all-tests = Se cumplen todas las condiciones

filters-any-test = Se cumple alguna condición

filters-remove-part = Quitar «{ $part }»

filters-one-folder-per-filter = Un filtro solo puede mover el correo a una carpeta

filters-two-folders = mover el correo a dos carpetas

filters-two-redirects = reenviar el correo a dos direcciones

filters-these-tests-together = estas condiciones juntas

filters-any-of-these-tests = cualquiera de estas condiciones

filters-write-filters-as = Escribir los filtros como

filters-write-filters-as-caption = Las reglas se crean aquí. Un script es Sieve escrito a mano, para lo que las reglas no pueden expresar: variables, notificaciones, puntuaciones de spam y las demás extensiones del servidor.

filters-mode-rules = Reglas

filters-mode-script = Script

filters-script = Script

filters-script-caption = Sieve (RFC 5228). Picacho comprueba su gramática y las extensiones que requiere; el servidor comprueba el resto al comprobarlo o guardarlo.

filters-script-placeholder = require "fileinto";

filters-server-extensions = Extensiones Sieve de este servidor: { $list }

filters-server-didnt-list-extensions = Este servidor no indicó qué extensiones Sieve tiene.

filters-script-replaces-other = «{ $other }» está activado. Al guardar este script se desactiva, salvo que el script lo incluya.

filters-start-from = Empezar desde «{ $other }»

filters-check-script = Comprobar script

filters-checking-script = Comprobando…

filters-script-checked = El servidor no encontró errores en el script.

filters-script-checked-with-warnings = El servidor no encontró errores en el script, con advertencias: { $warnings }

filters-script-checked-here = Picacho no encontró errores en el script. Este servidor no puede comprobar scripts por sí mismo; al guardar se verá qué opina de él.

filters-script-saved-with-warnings = El servidor guardó el script, con advertencias: { $warnings }

filters-script-cant-be-read-as-rules = El script no se puede leer como reglas. Al cambiar a reglas se empieza sin ninguna.

filters-script-parts-would-be-lost = { $n ->
        [one] Una parte del script no se puede mostrar como regla y se perderá.
       *[other] { $n } partes del script no se pueden mostrar como reglas y se perderán.
    }

filters-keep-the-script = Conservar el script

filters-switch-anyway = Cambiar de todos modos

filters-not-made-from-what-was-done-offline = No se hizo de lo hecho sin conexión:

filters-dismiss = Descartar

filters-filters-will-be-saved-on-the-server = Los filtros se guardarán en el servidor con la próxima conexión

filters-switch-to-jmap = Cambiar a JMAP

filters-server-reply = Respuesta de ausencia definida en el servidor

filters-server-reply-on = Activada.

filters-server-reply-between = Activada del { $from } al { $until }.

filters-server-reply-until = Activada hasta el { $until }.

filters-server-reply-subject = Asunto: { $subject }

filters-server-reply-edit-here = Editar aquí

filters-server-reply-turn-off = Desactivar

filters-vacation-formatted = Versión con formato

filters-vacation-formatted-caption = Se envía en lugar del texto en las apps de correo que muestran formato. Si cambias solo el texto, esta versión se vuelve a crear a partir de él; vacíala para enviar solo el texto.

filters-vacation-html-placeholder = <p>Estoy fuera hasta el lunes.</p>

filters-add-to-calendar = Añadir al calendario

filters-act-calendar = añadir las invitaciones al calendario

filters-act-calendar-with = añadir las invitaciones al calendario ({ $options })

filters-act-calendar-updates-only = solo eventos ya presentes

filters-act-calendar-public-events = también eventos sin invitación

filters-act-calendar-delete-cancelled = eventos cancelados eliminados

filters-calendar-updates-only = Actualizar solo eventos ya presentes

filters-calendar-public-events = También eventos sin invitación

filters-calendar-delete-cancelled = Eliminar eventos cancelados

filters-calendar-caption = Solo para remitentes de confianza: el servidor cambia tu calendario sin preguntar.

filters-test-address-book = { $negate ->
        [yes] { $field } no está en la libreta de direcciones
       *[no] { $field } está en la libreta de direcciones
    }

filters-test-list = { $negate ->
        [yes] { $field } no está en la lista «{ $list }»
       *[no] { $field } está en la lista «{ $list }»
    }

filters-address-book-caption = La libreta de direcciones que tu servidor de correo guarda para esta cuenta. Puede ser distinta de los contactos de Picacho.

filters-notify = Avisar

filters-act-notify = avisar a { $to }

filters-act-notify-with = avisar a { $to } con «{ $text }»

filters-notify-subject = Asunto (opcional)

filters-notify-caption = El servidor envía a esta dirección un correo breve por cada mensaje. Sin asunto propio, lleva el del mensaje.

filters-no-failure-notices = Sin avisos de error

filters-no-failure-notices-caption = Si el correo no se puede entregar en esta dirección, no se avisa a nadie.

filters-act-without-failure-notices = { $action }, sin avisos de error

# A filter's action, on a button
filters-snooze = Posponer

filters-snooze-time = Hora, como 08:00

filters-snooze-caption = El correo espera en Pospuestos hasta esta hora de uno de los días que elijas, o de cualquier día si no eliges ninguno. Si también eliges una carpeta, vuelve a ella.

# Lowercase: part of a sentence describing a filter. $time: a time of day, "08:00"
filters-act-snooze = posponer hasta las { $time }

# $days: short weekday names, "Mon, Tue"
filters-act-snooze-days = posponer hasta las { $time } ({ $days })
