meetings-answer-yes = sí
meetings-answer-maybe = quizás
meetings-answer-no = no
meetings-poll-subject = Elige una hora: { $title }
meetings-poll-intro = { $name } busca una hora para { $title }.
meetings-poll-where = Dónde: { $place }
meetings-poll-times = ¿Cuáles de estas horas te vienen bien? ({ $zone })
meetings-poll-how = Responde con sí, quizás o no después de cada número, o usa los enlaces.
meetings-poll-only-this = Solo me va esta
meetings-poll-answer = Responder a cada hora
meetings-poll-form-intro = Cambia cada respuesta a sí, quizás o no y envía.
meetings-polls = Encuestas de reunión
meetings-polls-about = Encuentra una hora con gente fuera de tu calendario
meetings-polls-about-caption = Propón unas horas por correo. Responden contestando, y la invitación sale cuando llegan las respuestas.
meetings-poll-new = Nueva encuesta
meetings-poll-check = Ver respuestas
meetings-poll-checking = Mirando…
meetings-poll-title = Título
meetings-poll-title-hint = Llamada de planificación
meetings-poll-people = Preguntar a
meetings-poll-people-hint = ana@example.com, bo@example.com
meetings-poll-place = Dónde
meetings-poll-place-hint = Una sala o un enlace de videollamada
meetings-poll-from = Enviar desde
meetings-poll-length = Duración
meetings-minutes = { $minutes } min
meetings-days =
    { $days ->
        [one] { $days } día
       *[other] { $days } días
    }
meetings-poll-times-label = Horas a proponer
meetings-poll-times-caption = Horas libres en tu horario laboral. Elige de 2 a { $most }.
meetings-poll-looking = Buscando horas libres…
meetings-poll-no-free-times = No hay horas libres en las próximas dos semanas.
meetings-poll-look-again = Buscar de nuevo
meetings-poll-open-for = Abierta durante
meetings-poll-auto = Enviar la invitación sola
meetings-poll-auto-caption = Cuando todos respondan, o la encuesta se cierre, la mejor hora sale como invitación.
meetings-poll-send = Enviar encuesta
meetings-poll-sent =
    { $count ->
        [one] Encuesta enviada a { $count } persona.
       *[other] Encuesta enviada a { $count } personas.
    }
meetings-poll-state-open = { $answered } de { $asked } han respondido · se cierra { $closes }
meetings-poll-state-ready = Ya hay respuestas. Elige una hora.
meetings-poll-state-sending = Enviando la invitación…
meetings-poll-state-scheduled = Invitación enviada para { $time }
meetings-poll-state-no-time = Ninguna hora les va a todos. Elige una igualmente o detén la encuesta.
meetings-poll-state-cancelled = Detenida
meetings-poll-tally = { $yes } sí, { $maybe } quizás, { $no } no
meetings-poll-pick-hint = Elige una hora para enviar su invitación ahora.
meetings-poll-pick = Enviar invitación
meetings-poll-pick-title = ¿Enviar la invitación?
meetings-poll-pick-body =
    { $count ->
        [one] { $title } a las { $time } va a la persona preguntada.
       *[other] { $title } a las { $time } va a las { $count } personas preguntadas.
    }
meetings-poll-stop = Detener
meetings-poll-stop-title = ¿Detener esta encuesta?
meetings-poll-stop-body = Ya no se leerán las respuestas a { $title }. No se avisa a nadie.
meetings-poll-forget = Quitar
meetings-poll-sent-invitation = Invitación enviada.
meetings-poll-scheduled = Invitación enviada para { $title }.
meetings-poll-ready = Ya hay respuestas para { $title }. Elige una hora.
meetings-poll-no-time = Ninguna hora les va a todos en { $title }.
meetings-poll-not-sent = No se pudo enviar la invitación de { $title }: { $why }
meetings-poll-gone = Esta encuesta ya no existe.
meetings-poll-no-account = La cuenta desde la que se envía esta encuesta ya no existe.
meetings-poll-needs-title = Ponle un título a la encuesta.
meetings-poll-bad-address = { $address } no es una dirección de correo.
meetings-poll-needs-people = Añade a alguien a quien preguntar.
meetings-poll-too-many-people = Una encuesta puede preguntar a { $most } personas como máximo.
meetings-poll-needs-times = Elige al menos dos horas.
meetings-poll-too-many-times = Una encuesta puede proponer { $most } horas como máximo.
meetings-poll-already-sent = La invitación de esta encuesta ya se envió.
meetings-poll-being-sent = La invitación de esta encuesta se está enviando.
meetings-booking-links = Enlaces de reserva
meetings-booking-add = Añadir páginas de reserva de
meetings-booking-add-caption = Páginas donde la gente reserva una hora contigo. Compártelas desde Insertar horas disponibles en el editor.
meetings-booking-kept = Tu propio enlace
meetings-booking-calcom-about = Crea una clave de API en Cal.com en Settings → Developer → API keys.
meetings-booking-nextcloud-about = Citas de la app Calendario de Nextcloud. Crea una contraseña de aplicación en Configuración → Seguridad.
meetings-booking-proton-about = Páginas de reserva de Proton Calendar, con tu cuenta de Proton.
meetings-booking-kept-about = Los calendarios CalDAV y Pinal no tienen páginas de reserva. Guarda aquí una página que hiciste en otro sitio para compartirla.
meetings-booking-api-key = Clave de API
meetings-booking-calcom-server = Servidor de la API (solo autoalojado)
meetings-booking-app-password = Contraseña de aplicación
meetings-booking-proton-account = Cuenta de Proton
meetings-booking-connect = Añadir
meetings-booking-count =
    { $count ->
        [one] { $count } página
       *[other] { $count } páginas
    }
meetings-booking-new = Nueva página
meetings-booking-remove = Quitar
meetings-booking-remove-title = ¿Quitar este servicio?
meetings-booking-remove-body = { $service } y sus páginas se quedan como están. Picacho olvida su inicio de sesión.
meetings-booking-title = Título
meetings-booking-title-hint = Llamada de presentación
meetings-booking-address = Dirección
meetings-booking-make = Añadir página
meetings-booking-hidden = oculta
meetings-booking-no-link = Sin enlace aquí
meetings-booking-copy = Copiar enlace
meetings-booking-open = Abrir
meetings-booking-hide = Ocultar
meetings-booking-show = Mostrar
meetings-booking-delete-title = ¿Eliminar esta página?
meetings-booking-delete-body = { $title } se elimina en su servicio. Las horas ya reservadas se mantienen.
meetings-booking-insert = Insertar { $title }
meetings-booking-untitled = Página de reserva
meetings-booking-bad-link = Escribe la dirección de la página, empezando por https://.
meetings-booking-service-gone = Este servicio ya no está configurado.
meetings-booking-sign-in-again = Su clave o contraseña no está en el llavero. Quítalo y añádelo de nuevo.
meetings-booking-too-many-services = Puedes añadir { $most } servicios como máximo.
meetings-booking-too-many-links = Puedes guardar { $most } enlaces como máximo.
meetings-booking-needs-proton = Elige una cuenta de Proton con sesión iniciada aquí.
meetings-booking-needs-title = Ponle un título a la página.
meetings-booking-cant-hide = Este servicio no puede ocultar una página.
sync-booking-bad-server = Escribe la dirección del servidor, como https://cloud.example.com.
sync-booking-https-only = El servidor debe usar HTTPS.
sync-booking-unreachable = No se pudo conectar con { $service }.
sync-booking-refused-sign-in = { $service } no aceptó la clave o la contraseña.
sync-booking-answered = { $service } respondió { $status }{ $detail }.
sync-booking-unreadable = { $service } envió una respuesta que Picacho no puede leer.
sync-booking-needs-key = Escribe una clave de API.
sync-booking-needs-password = Escribe el nombre de usuario y la contraseña de aplicación.
sync-booking-bad-page = Esa no es una página de este servicio.
sync-proton-booking-no-calendar = Primero crea un calendario propio en Proton Calendar.
meetings-booking-no-hours = Tu horario laboral no deja tiempo para esta página.

meetings-booking-edit = Editar

meetings-booking-notes = Notas

meetings-booking-notes-hint = De qué trata la reunión

meetings-booking-place = Lugar

meetings-booking-place-hint = Dónde os veis

meetings-booking-calendar = Las reservas van a

meetings-booking-calendar-caption = El calendario al que se añaden las reservas nuevas.

meetings-booking-save = Guardar página

meetings-booking-changed = Página modificada.

meetings-booking-with-meet = Proton Meet

meetings-booking-notice = Reservar con al menos

meetings-booking-notice-caption = Con cuánta antelación se puede reservar un horario.

meetings-booking-notice-none = En cualquier momento

meetings-booking-notice-two-hours = 2 horas antes

meetings-booking-notice-next-day = Desde el día siguiente

meetings-booking-notice-two-days = 2 días antes

meetings-booking-busy-from = Hora ocupada según

meetings-booking-busy-from-caption = Los eventos de estos calendarios impiden que se reserve. El calendario de la propia página siempre cuenta.

meetings-booking-reading-calendars = Leyendo tus calendarios…

meetings-booking-meet = Añadir un enlace de Proton Meet

meetings-booking-meet-caption = Proton crea una videorreunión para cada reserva.

meetings-booking-cant-change = Las páginas de este servicio no se pueden cambiar aquí.

meetings-booking-page-gone = Esta página ya no existe. Vuelve a leer las páginas.

sync-proton-booking-bad-notice = Elige con cuánta antelación se puede reservar.

sync-proton-booking-not-your-calendar = Elige calendarios de esta cuenta de Proton.

sync-proton-booking-too-many-calendars = Elige { $most } calendarios como máximo.

sync-proton-booking-page-gone = Proton ya no tiene esta página. Vuelve a leer las páginas.

sync-proton-booking-cant-open = El enlace de esta página no se puede abrir aquí, así que no se puede cambiar aquí.

meetings-no-poll-in-message = Este mensaje no tiene ninguna encuesta.

meetings-poll-was-cancelled = Esta encuesta se canceló.

meetings-poll-is-closed = La votación de esta encuesta terminó.

meetings-vote-first = Primero elige sí, quizá o no para un horario.

meetings-poll-other-mode = Esta encuesta pide un tipo de voto que Picacho no puede enviar.
