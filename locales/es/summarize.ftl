## El lector

summarize-summarize = Resumir

summarize-catch-me-up = Ponme al día

summarize-offer = Obtén un resumen breve, escrito en este dispositivo.

summarize-working-message = Resumiendo este mensaje…

summarize-working-thread = Resumiendo esta conversación…

summarize-stop = Detener

summarize-label-message = Resumen

summarize-label-thread = Resumen de la conversación

summarize-written-by = Escrito en este dispositivo por { $service }. Los resúmenes pueden pasar por alto o malinterpretar cosas, y repetir lo que afirma un remitente: comprueba en el propio correo lo que importe.

summarize-hide = Ocultar

summarize-short-message = Este mensaje es lo bastante corto para leerlo tal cual.

summarize-short-thread = Esta conversación es lo bastante corta para leerla tal cual.

summarize-needs-download = Los resúmenes en este idioma ({ $language }) necesitan { $model } ({ $size }), que se descarga una vez y se ejecuta en este dispositivo.

summarize-download = Descargar

summarize-downloading = Descargando { $model }… { $percent } %

summarize-couldnt = No se pudo resumir: { $error }

summarize-try-again = Reintentar

summarize-unavailable = Nada en este dispositivo escribe resúmenes en este idioma ({ $language }).

## Ajustes → IA local → Resúmenes

summarize-summaries = Resúmenes

summarize-summarize-mail = Resumir el correo

summarize-summarize-mail-caption = Resúmenes breves de un mensaje, una conversación o el correo del día, en tu idioma, escritos en este dispositivo. El correo nunca sale de él.

summarize-who = Quién resume

summarize-checking = Comprobando…

summarize-ready = { $service } escribe tus resúmenes. Idioma: { $language }.

summarize-plan-download = Descarga { $model } para resumir el correo. Idioma: { $language }.

summarize-order = Se prueban en este orden: { $services }.

summarize-local-downloaded = Descargado · { $size }

summarize-local-not-downloaded = No descargado · descarga de { $size }

summarize-local-downloading = Descargando… { $percent } % de { $size }

summarize-delete = Eliminar

summarize-local-first = Usar { $model } primero

summarize-local-first-caption = Consultarlo antes que el modelo del sistema, si lo hay, una vez descargado.

summarize-arrivals = Resumir el correo nuevo a medida que llega

summarize-arrivals-caption = Las conversaciones nuevas, y las que tienen un mensaje nuevo, se resumen en segundo plano, para que sus resúmenes aparezcan en cuanto las abras. Solo con un modelo que ya esté en este dispositivo.

summarize-digest = Resumen diario

summarize-digest-where = El Resumen de cada bandeja de entrada tiene un resumen diario: un resumen del correo del día, escrito a las horas que definas allí y guardado una semana. El Resumen de Todas las cuentas tiene uno para todas las bandejas de entrada.

summarize-digest-yesterday = Correo de ayer

summarize-digest-today = Correo de hoy hasta ahora

summarize-digest-add = Añadir una hora

summarize-digest-remove = Quitar

summarize-digest-no-schedule = No hay horas definidas: no se escribe ningún resumen diario para esta bandeja de entrada.

summarize-digest-schedule = Cuándo se escribe

summarize-digest-every-inbox = (todas las bandejas de entrada)

summarize-digest-not-set-up = Un resumen del correo del día: lo que te necesita, una línea por conversación en Principal (primero los VIP), compras, facturas y viajes, y cuántos boletines y promociones llegaron. El correo que espera en el filtro de remitentes queda fuera.

summarize-digest-set-up = Configurar

summarize-digest-first = El primer resumen diario se escribe a la próxima hora definida.

summarize-digest-next = Siguiente: { $when }

summarize-digest-next-today = Hoy, { $time }

summarize-digest-next-tomorrow = Mañana, { $time }

summarize-digest-next-on = { $day }, { $time }

summarize-digest-named-today = Hoy

summarize-digest-named-yesterday = Ayer

summarize-digest-up-to = Hasta las { $time }

summarize-digest-so-far = Hasta ahora

summarize-digest-whole-day = Todo el día

summarize-digest-older = Resumen anterior

summarize-digest-newer = Resumen posterior

summarize-digest-customize = Personalizar

summarize-digest-includes = Qué incluye

summarize-digest-include-counts = Cuánto otro correo llegó

summarize-digest-length = Conversaciones en Principal

summarize-digest-notify-title = Notificaciones

summarize-digest-notify = Avisarme cuando se escriba

summarize-digest-stat-needs-you = { $count ->
    [one] 1 te necesita
   *[other] { $count } te necesitan
}

summarize-digest-stat-primary = { $count ->
    [one] 1 conversación
   *[other] { $count } conversaciones
}

summarize-digest-stat-other = { $count ->
    [one] 1 mensaje más
   *[other] { $count } mensajes más
}

summarize-digest-open-inbox = Abrir la bandeja de entrada

summarize-digest-view-more = Ver más…

summarize-digest-length-brief = Breve

summarize-digest-length-standard = Estándar

summarize-digest-length-full = Completo

summarize-digest-all-inboxes = Todas las bandejas de entrada

summarize-digest-removed-inbox = Una bandeja de entrada quitada

## El resumen diario (src/manage/summarize/digest.rs, src/display/digest.rs)

summarize-digest-day-whole = { $date }

summarize-digest-day-so-far = { $date }, hasta ahora

summarize-digest-needs-you = Te necesita

summarize-digest-primary = Principal

summarize-digest-transactions = Compras y entregas

summarize-digest-finance = Banco y facturas

summarize-digest-travel = Viajes

summarize-digest-other = Además

summarize-digest-more = { $count ->
    [one] Y 1 conversación más.
   *[other] Y { $count } conversaciones más.
}

summarize-digest-vip = VIP

summarize-digest-needs-line = { $sender } pide: { $what }

summarize-digest-line-mail = { $sender }: { $subject }

summarize-digest-line-parcel = { $sender }: { $status } · { $parcel }

summarize-digest-line-receipt = { $merchant }: recibo de { $amount }

summarize-digest-line-refund = { $merchant }: reembolso de { $amount }

summarize-digest-overview-empty = No ha llegado nada nuevo a tu bandeja de entrada.

summarize-digest-overview-template = { $conversations ->
    [one] 1 conversación
   *[other] { $conversations } conversaciones
} en Principal, { $needs ->
    [0] ninguna esperándote
    [one] 1 esperándote
   *[other] { $needs } esperándote
}, y { $others ->
    [one] 1 mensaje más.
   *[other] { $others } mensajes más.
}

summarize-digest-no-inbox = Esa bandeja de entrada ya no está aquí.

summarize-digest-busy = Este resumen diario ya se está escribiendo.

summarize-digest-none = Aún no hay resumen diario. Se escribe uno a las horas de arriba, o ahora con Escribir uno ahora.

summarize-digest-none-unscheduled = Aún no hay resumen diario. Añade una hora arriba para que se escriba uno cada día, o escribe uno ahora con Escribir uno ahora.

summarize-digest-off = Activa Resúmenes en Ajustes → IA local para que se escriba un resumen diario cada día.

summarize-digest-build-now = Escribir uno ahora

summarize-digest-rebuild = Volver a escribirlo

summarize-digest-writing = Escribiendo el resumen diario…

summarize-digest-partial = Algunas líneas son plantillas: no hubo tiempo de escribirlas todas. Vuelve a escribirlo para terminarlas.

summarize-digest-memory-only = Este resumen diario contenía correo cifrado, así que solo se guardó mientras Picacho estaba en marcha. Vuelve a escribirlo para verlo.

summarize-digest-encrypted = Contiene correo cifrado: solo se guarda en memoria, nunca en disco.

summarize-digest-written-by = Líneas y resumen escritos en este dispositivo por { $service }. Cada línea abre su conversación. Los resúmenes pueden pasar por alto o malinterpretar cosas, y repetir lo que afirma un remitente.

summarize-digest-templates = Escrito a partir de lo que Picacho ya encontró en tu correo. Cada línea abre su conversación.

summarize-digest-couldnt = No se pudo escribir el resumen diario: { $error }

summarize-deleted-model = Se eliminó { $model }

summarize-delete-sheet-note = Los resúmenes siguen con el modelo del sistema si lo hay; si no, piden volver a descargar este.
