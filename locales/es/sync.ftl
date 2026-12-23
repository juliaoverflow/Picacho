# Textos de src/sync (los protocolos: IMAP, SMTP, JMAP, POP, DAV, OAuth…):
# sobre todo errores al iniciar sesión, sincronizar o enviar.

# src/sync/auth.rs

sync-auth-dns-isnt-available = El DNS no está disponible

sync-auth-dns-didnt-answer-in-time = El DNS no respondió a tiempo

sync-auth-s-mail-servers-dns-records-fail = Los registros DNS de los servidores de correo de { $domain } no superan la validación DNSSEC

sync-auth-s-dane-records-fail-dnssec-validation = Los registros DANE de { $host } no superan la validación DNSSEC, así que el correo para { $domain } no se puede entregar de forma segura

sync-auth-not-an-address = No es una dirección

# src/sync/caldav.rs

sync-caldav-the-calendar-server-didnt-list-your = El servidor de calendario no listó tus tareas.

sync-caldav-the-server-couldnt-say-when-free = El servidor no pudo indicar cuándo { $count ->
        [one] está libre
       *[other] están libres
    } { $people }.

sync-caldav-the-servers-answer-couldnt-be-read = No se pudo leer la respuesta del servidor.

sync-caldav-the-time-asked-about-ends-before = El intervalo consultado termina antes de empezar.

sync-caldav-this-calendar-takes-at-most-guests = Este calendario admite como máximo { $most } invitados por evento.

sync-caldav-this-calendar-doesnt-take-events-at = Este calendario no admite eventos en esa fecha.

sync-caldav-this-calendar-takes-at-most-repeats = Este calendario admite como máximo { $most } repeticiones de un evento. Ponles un final.

sync-caldav-the-event-has-no-identifier = El evento no tiene identificador.

sync-caldav-this-event-is-too-large-for = Este evento es demasiado grande para el calendario ({ $kilobytes } KB como máximo). Acorta sus notas o quita invitados.

sync-caldav-give-the-calendar-a-name = Ponle un nombre al calendario.

sync-caldav-save-the-event-before-attaching-files = Guarda el evento antes de adjuntar archivos.

sync-caldav-this-calendar-server-cant-keep-attachments = Este servidor de calendario no puede guardar adjuntos.

sync-caldav-this-event-has-as-many-attachments = Este evento tiene tantos adjuntos como permite el servidor ({ $most }).

sync-caldav-this-attachment-isnt-kept-by-the = El servidor de calendario no guarda este adjunto.

sync-caldav-this-event-has-no-resource-name = Este evento no tiene nombre de recurso.
sync-caldav-this-calendar-server-cant-show-one-event = Este servidor de calendario no puede mostrar un evento en varios calendarios.

sync-caldav-this-file-is-too-large-to-mb = Este archivo es demasiado grande para adjuntarlo a este evento ({ $megabytes } MB como máximo).

sync-caldav-this-file-is-too-large-to-kb = Este archivo es demasiado grande para adjuntarlo a este evento ({ $kilobytes } KB como máximo).

# src/sync/carddav.rs

sync-carddav-write-something-to-look-for = Escribe algo que buscar.

sync-carddav-no-resource-name = Este contacto no tiene en el servidor un nombre con el que moverlo.

sync-carddav-give-the-address-book-a-name = Ponle un nombre a la libreta de direcciones.

sync-carddav-no-address-book-on-the-server = Ninguna libreta de direcciones del servidor admite contactos nuevos.

sync-carddav-this-contact-is-too-large-for = Este contacto es demasiado grande para la libreta de direcciones ({ $kilobytes } KB como máximo). Usa una foto más pequeña.

# src/sync/dav.rs

sync-dav-the-servers-answer-couldnt-be-read = No se pudo leer la respuesta del servidor.

sync-dav-couldnt-reach = No se pudo conectar con { $host }

sync-dav-the-server-is-out-of-storage = El servidor no tiene espacio para tu cuenta. Libera espacio allí y vuelve a intentarlo.

sync-dav-the-server-didnt-accept-the-user = El servidor no aceptó el nombre de usuario y la contraseña.

sync-dav-this-was-changed-on-the-server = Mientras tanto esto se modificó en el servidor. Vuelve a leerlo y reinténtalo.

sync-dav-the-server-sent-picacho-to-an = El servidor envió a Picacho a una dirección sin cifrado.

sync-dav-the-server-sent-picacho-to-outside = El servidor envió a Picacho a { $host }, fuera de su dominio; introduce esa dirección si es la correcta.

sync-dav-the-server-redirected-too-many-times = El servidor redirigió demasiadas veces.

sync-dav-this-server-doesnt-say-where-your = Este servidor no indica dónde van tus colecciones.

sync-dav-this-server-cant-say-when-people = Este servidor no puede indicar cuándo está libre la gente (no tiene bandeja de salida de planificación).

sync-dav-the-server-refused = El servidor rechazó { $properties }.

sync-dav-the-server-didnt-say-the-saved = El servidor no indicó el ETag de la versión guardada.

sync-dav-the-server-didnt-accept-the-new = El servidor no aceptó el nuevo nombre o color.

sync-dav-this-server-has-no-scheduling-inbox = Este servidor no tiene bandeja de entrada de planificación.

sync-dav-the-server-has-no-room-for = El servidor no tiene espacio para este adjunto.

sync-dav-the-server-didnt-change-the-attachment = El servidor no cambió el adjunto ({ $status }).

sync-dav-a-copy-or-move-stays-on = Una copia o un movimiento se queda en un solo servidor.

sync-dav-the-server-didnt-all-of-it = { $action ->
        [copy] El servidor no lo copió todo.
       *[move] El servidor no lo movió todo.
    }

sync-dav-the-server-didnt-say-the-locks = El servidor no indicó el token del bloqueo.
sync-dav-someone-else-is-editing-this-on = Otra persona está editando esto en el servidor. Vuelve a intentarlo cuando termine.

sync-dav-the-servers-answer-is-too-large = La respuesta del servidor es demasiado grande.

sync-dav-the-servers-changes-came-without-a = Los cambios del servidor llegaron sin token de sincronización.

sync-dav-enter-the-servers-address = Introduce la dirección del servidor.

sync-dav-the-servers-address-isnt-valid = La dirección del servidor no es válida.

sync-dav-the-servers-address-must-start-with = La dirección del servidor debe empezar por https://.

sync-dav-this-server-doesnt-list-any-for = Este servidor no lista ninguno para tu cuenta.

sync-dav-nothing-was-found-on-the-server = No se encontró nada en el servidor para tu cuenta.

sync-dav-the-server-no-longer-knows-what = El servidor ya no sabe qué cambió desde la última sincronización.

sync-dav-the-server = el servidor

sync-dav-another-server = otro servidor

sync-dav-this-file-is-larger-than-the = Este archivo es más grande de lo que admite el servidor de calendario.

sync-dav-this-event-has-as-many-attachments = Este evento tiene tantos adjuntos como permite el servidor.

sync-dav-that-attachment-is-no-longer-on = Ese adjunto ya no está en el evento. Vuelve a leerlo.

sync-dav-that-occurrence-isnt-part-of-the = Esa repetición no forma parte del evento.

sync-dav-the-calendar-server-refused-the-attachment = El servidor de calendario rechazó el adjunto.

sync-dav-the-server-doesnt-allow-this-change = El servidor no permite este cambio.

sync-dav-another-address = otra dirección

sync-dav-the-server-has-no-such-item = El servidor no tiene ese elemento (404).

sync-dav-the-server-answered = El servidor respondió { $status }.

sync-dav-the-server-is-busy-seconds = El servidor está ocupado; vuelve a intentarlo dentro de { $seconds ->
        [one] { $seconds } segundo
       *[other] { $seconds } segundos
    }.

sync-dav-the-server-is-busy-minutes = El servidor está ocupado; vuelve a intentarlo dentro de { $minutes ->
        [one] { $minutes } minuto
       *[other] { $minutes } minutos
    }.

sync-dav-the-server-moved-this-to = El servidor movió esto a { $host }.

# src/sync/dsn.rs

sync-dsn-status = { $action ->
        [failed] No se pudo entregar a { $recipient }.
        [delayed] La entrega a { $recipient } se ha retrasado; el servidor lo sigue intentando.
        [delivered] Se entregó a { $recipient }.
        [relayed] El mensaje para { $recipient } pasó a un servidor que no informa de la entrega.
        [expanded] Se entregó a { $recipient } y se reenvió a otras direcciones.
        [transferred] El mensaje para { $recipient } pasó a otro servidor que hace seguimiento del correo.
        [opaque] Puede que el mensaje para { $recipient } haya llegado a este servidor o no; no lo indica.
       *[other] El estado de { $recipient } es desconocido.
    }

sync-dsn-status-why = { $action ->
        [failed] No se pudo entregar a { $recipient }: { $why }.
       *[delayed] La entrega a { $recipient } se ha retrasado; el servidor lo sigue intentando: { $why }.
    }

# src/sync/fido.rs

sync-fido-proton-didnt-say-which-security-keys = Proton no indicó qué llaves de seguridad usar.

sync-fido-proton-sent-no-challenge = Proton no envió ningún desafío.

sync-fido-proton-didnt-name-itself-for-the = Proton no se identificó ante la llave.

sync-fido-proton-asked-for-a-security-key = Proton pidió una llave de seguridad para { $rp_id }, que no es Proton.

sync-fido-this-security-key-is-locked-after = Esta llave de seguridad está bloqueada tras demasiados PIN incorrectos. Desconéctala y vuelve a conectarla, o restablécela.

sync-fido-the-security-key-wasnt-touched-in = No se tocó la llave de seguridad a tiempo. Vuelve a intentarlo.

sync-fido-using-the-security-key-was-cancelled = Se canceló el uso de la llave de seguridad.

sync-fido-picacho-isnt-allowed-to-use-bluetooth = Picacho no tiene permiso para usar llaves de seguridad Bluetooth o USB aquí. Permítelo en los ajustes del sistema y vuelve a intentarlo.

sync-fido-a-passkey-on-another-device-needs = Una llave de acceso en otro dispositivo necesita el Bluetooth activado, aquí y allí, para saber que está cerca. Activa el Bluetooth (y permite que Picacho lo use en Ajustes → Privacidad y seguridad → Bluetooth) o usa una llave de seguridad.

sync-fido-a-passkey-on-a-phone-needs = Una llave de acceso en un teléfono necesita el Bluetooth activado en este ordenador, para saber que el teléfono está cerca. Activa el Bluetooth o usa una llave de seguridad.

sync-fido-that-key-or-passkey-isnt-registered = Esa llave o llave de acceso no está registrada en esta cuenta de Proton. Usa otra o el código de tu aplicación de autenticación.

sync-fido-the-connection-to-the-security-key = Se perdió la conexión con la llave de seguridad. Mantenla en su sitio hasta que termine y vuelve a intentarlo.

sync-fido-the-security-key-or-passkey-didnt = La llave de seguridad o la llave de acceso no funcionó ({ $error }).

sync-fido-windows-hello-isnt-available-on-this = Windows Hello no está disponible en esta versión de Windows.

sync-fido-that-security-key-couldnt-be-used = No se pudo usar esa llave de seguridad. Mantenla en su sitio hasta que termine o prueba con otra.

sync-fido-no-security-key-was-found-plug = No se encontró ninguna llave de seguridad. Conecta una y vuelve a intentarlo.

sync-fido-flatpak-cant-see-security-keys = No se encontró ninguna llave de seguridad: este Flatpak no puede ver las llaves USB a menos que le permitas ver tus dispositivos. Ejecuta `flatpak override --user --device=all tech.pinal.picacho`, vuelve a abrir Picacho e inténtalo de nuevo.

sync-fido-sign-in-cancelled = Inicio de sesión cancelado.

sync-fido-your-phone-didnt-connect-in-time = Tu teléfono no se conectó a tiempo. Vuelve a intentarlo con el Bluetooth activado en ambos dispositivos.

sync-fido-proton-named-itself-oddly-for-the = Proton se identificó de forma extraña ante la llave.

sync-fido-windows-hello-stopped-unexpectedly = Windows Hello se detuvo inesperadamente ({ $error }).

sync-fido-that-security-key-couldnt-be-used-2 = No se pudo usar esa llave de seguridad. Sujétala en su sitio hasta que termine o prueba con otra.

sync-fido-use-a-security-key = Usar una llave de seguridad

sync-fido-use-a-passkey = Usar una llave de acceso

sync-fido-use-a-passkey-on-another-device = Usar una llave de acceso de otro dispositivo

sync-fido-use-a-passkey-on-your-phone = Usar una llave de acceso de tu teléfono

sync-fido-use-a-passkey-or-security-key = Usar una llave de acceso o una llave de seguridad

sync-fido-connecting-to-your-phone = Conectando con tu teléfono…

sync-fido-confirm-the-sign-in-on-your = Confirma el inicio de sesión en tu teléfono.

sync-fido-talking-to-your-phone = Comunicando con tu teléfono…

sync-fido-that-pin-isnt-right-enter-your = Ese PIN no es correcto. Introduce el PIN de tu llave de seguridad.

sync-fido-this-security-key-has-a-pin = Esta llave de seguridad tiene PIN. Introdúcelo para usar la llave.

sync-fido-that-pin-isnt-the-right-length = Ese PIN no tiene la longitud correcta. Introduce el PIN de tu llave de seguridad.

sync-fido-plug-in-your-security-key-or = Conecta tu llave de seguridad o activa el NFC para acercarla al teléfono…

sync-fido-plug-in-your-security-key = Conecta tu llave de seguridad…

sync-fido-keep-holding-your-security-key = Sigue sujetando tu llave de seguridad…

sync-fido-that-security-key-couldnt-be-used-3 = No se pudo usar esa llave de seguridad.

sync-fido-the-security-key-didnt-sign-in = La llave de seguridad no inició sesión.

# src/sync/forwarding.rs

sync-forwarding-enter-the-servers-address-like-https = Introduce la dirección del servidor, como https://…

sync-forwarding-the-server-must-use-https = El servidor debe usar https://.

sync-forwarding-enter-an-api-key = Introduce una clave de API.

sync-forwarding-the-api-key-has-a-line = La clave de API contiene un salto de línea.

sync-forwarding-could-not-reach = No se pudo conectar con { $label }

sync-forwarding-did-not-accept-the-api-key = { $label } no aceptó la clave de API. Compruébala y vuelve a intentarlo.

sync-forwarding-answered = { $label } respondió { $status }{ $detail }

sync-forwarding-sent-a-reply-picacho-cant-read = { $label } envió una respuesta que Picacho no puede leer

sync-forwarding-firefox-relay-sent-an-unexpected-reply = Firefox Relay envió una respuesta inesperada

sync-forwarding-simplelogin-wont-make-more-aliases-on = SimpleLogin no creará más alias con este plan.

sync-forwarding-simplelogin-no-longer-offers-that-domain = SimpleLogin ya no ofrece ese dominio. Elige otro.

sync-forwarding-simplelogin-has-no-mailbox-to-forward = SimpleLogin no tiene ningún buzón al que reenviar el alias

sync-forwarding-the-new-alias-was-made-but = Se creó el alias nuevo, pero su dirección no venía en la respuesta

sync-forwarding-answered-2 = { $label } respondió { $status }

sync-forwarding-simplelogin-did-not-change-the-alias = SimpleLogin no cambió el alias

sync-forwarding-only-simplelogin-has-reverse-aliases = Solo SimpleLogin tiene alias inversos

sync-forwarding-listing-the-reverse-aliases-failed = No se pudieron listar los alias inversos

sync-forwarding-only-simplelogin-lists-an-aliass-activity = Solo SimpleLogin muestra la actividad de un alias

sync-forwarding-reading-the-aliass-activity-failed = No se pudo leer la actividad del alias

sync-forwarding-only-simplelogin-contacts-can-be-blocked = Solo se pueden bloquear contactos de SimpleLogin

sync-forwarding-simplelogin-did-not-say-whether-the = SimpleLogin no indicó si el contacto está bloqueado

sync-forwarding-only-simplelogin-contacts-can-be-deleted = Solo se pueden eliminar contactos de SimpleLogin

sync-forwarding-simplelogin-did-not-give-an-address = SimpleLogin no dio ninguna dirección para el contacto

sync-forwarding-firefox-relay-aliases-have-no-display = Los alias de Firefox Relay no tienen nombre visible

sync-forwarding-firefox-relay-aliases-cant-be-pinned = Los alias de Firefox Relay no se pueden fijar

sync-forwarding-an-alias-needs-somewhere-to-forward = Un alias necesita un destino al que reenviar.

sync-forwarding-firefox-relay-forwards-to-your-accounts = Firefox Relay reenvía a la dirección de tu cuenta

sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = Solo SimpleLogin cifra el correo reenviado por alias

sync-forwarding-simplelogin-did-not-give-an-address-2 = SimpleLogin no dio ninguna dirección para escribir a { $contact }

# src/sync/gss.rs

sync-gss-kerberos-sign-in-failed-get-a = Falló el inicio de sesión con Kerberos: { $detail }. Obtén primero un ticket para tu dominio (kinit o inicia sesión en tu dominio) y vuelve a intentarlo.

sync-gss-this-computer-has-no-kerberos-gss = Este ordenador no tiene ninguna biblioteca de Kerberos (GSS-API){ $detail }. Instala el paquete de Kerberos de tu sistema (krb5 o heimdal).

sync-gss-the-kerberos-library-lacks = A la biblioteca de Kerberos le falta { $function }

sync-gss-the-kerberos-library-doesnt-name-host = La biblioteca de Kerberos no nombra servicios basados en host

sync-gss-the-kerberos-library-has-no-host = La biblioteca de Kerberos no tiene ningún tipo de nombre de servicio basado en host.

sync-gss-the-kerberos-sign-in-was-already = El inicio de sesión con Kerberos ya estaba completo.

sync-gss-the-servers-kerberos-answer-was-replayed = La respuesta Kerberos del servidor se repitió o llegó desordenada; no se inició sesión.

sync-gss-the-server-didnt-prove-it-is = El servidor no demostró ser el servicio que dice ser (sin autenticación mutua de Kerberos); no se inició sesión.

sync-gss-the-kerberos-sign-in-has-no = El inicio de sesión con Kerberos no tiene protección de integridad; no se inició sesión.

sync-gss-the-kerberos-sign-in-isnt-complete = El inicio de sesión con Kerberos no está completo.

sync-gss-the-servers-kerberos-message-couldnt-be = No se pudo leer el mensaje Kerberos del servidor: { $error }

sync-gss-picacho-couldnt-sign-its-kerberos-answer = Picacho no pudo firmar su respuesta Kerberos: { $error }

sync-gss-the-servers-kerberos-message-couldnt-be-2 = No se pudo leer el mensaje Kerberos del servidor (SSPI { $status }).

sync-gss-the-servers-kerberos-message-couldnt-be-3 = No se pudo leer el mensaje Kerberos del servidor.

sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = Picacho no pudo firmar su respuesta Kerberos (SSPI { $status }).

sync-gss-kerberos-sign-in-isnt-available-on = El inicio de sesión con Kerberos no está disponible en teléfonos y tabletas.

sync-gss-windows-has-no-kerberos-credentials-for = Windows no tiene credenciales de Kerberos para ti (SSPI { $status })

sync-gss-sspi-refused = SSPI se negó ({ $status })

# src/sync/ical.rs

sync-ical-this-invitation-has-no-identifier-to = Esta invitación no tiene identificador al que responder.

sync-ical-this-invitation-doesnt-say-who-to = Esta invitación no indica a quién responder.

sync-ical-the-time-proposed-ends-before-it = La hora propuesta termina antes de empezar.

sync-ical-accepted = Aceptado

sync-ical-tentatively-accepted = Aceptado provisionalmente

sync-ical-declined = Rechazado

sync-ical-invitation = Invitación

sync-ical-delegated = Delegado

sync-ical-completed = Completado

sync-ical-in-progress = En curso
sync-ical-failed = Fallida

sync-ical-join = Unirse
sync-ical-join-meeting = Unirse a la reunión
sync-ical-join-service = Unirse a { $service }

sync-ical-where = Dónde

sync-ical-categories = Categorías

sync-ical-privacy = Privacidad

sync-ical-confidential = Confidencial

sync-ical-private = Privado

sync-ical-min-before = { $how ->
        [email] correo { $minutes } min antes
        [sound] sonido { $minutes } min antes
       *[other] otro { $minutes } min antes
    }

sync-ical-min-after = { $how ->
        [email] correo { $minutes } min después
        [sound] sonido { $minutes } min después
       *[other] otro { $minutes } min después
    }

sync-ical-more-every-min = { $reminder }, { $repeat } más cada { $minutes } min

sync-ical-reminders = Recordatorios

sync-ical-all-day = { $date }, todo el día

sync-ical-every = { $unit ->
        [day] { $interval ->
            [1] Cada día
           *[other] Cada { $interval } días
        }
        [week] { $interval ->
            [1] Cada semana
           *[other] Cada { $interval } semanas
        }
        [month] { $interval ->
            [1] Cada mes
           *[other] Cada { $interval } meses
        }
       *[year] { $interval ->
            [1] Cada año
           *[other] Cada { $interval } años
        }
    }

sync-ical-month-name = { $month ->
        [1] enero
        [2] febrero
        [3] marzo
        [4] abril
        [5] mayo
        [6] junio
        [7] julio
        [8] agosto
        [9] septiembre
        [10] octubre
        [11] noviembre
       *[12] diciembre
    }

sync-ical-in-months = en { $months }

sync-ical-on-the-nth-kind-of-day = el { $pos ->
        [-1] último
        [1] primer
        [2] segundo
        [3] tercer
        [4] cuarto
       *[other] { $pos }.º
    } { $kind ->
        [weekday] día laborable
       *[weekend] día de fin de semana
    }

sync-ical-weekday-name = { $day ->
        [0] lunes
        [1] martes
        [2] miércoles
        [3] jueves
        [4] viernes
        [5] sábado
       *[6] domingo
    }

sync-ical-nth-weekday = { $pos ->
        [0] { $day }
        [-1] el último { $day }
        [1] el primer { $day }
        [2] el segundo { $day }
        [3] el tercer { $day }
        [4] el cuarto { $day }
       *[other] { $day } n.º { $pos }
    }

sync-ical-month-day = { $kind ->
        [last] el último día
        [before-end] { $before_end ->
            [one] { $before_end } día antes del final
           *[other] { $before_end } días antes del final
        }
       *[day] el día { $day }
    }

sync-ical-on-days = ({ $days })

sync-ical-times = { $count ->
        [one] { $count } vez
       *[other] { $count } veces
    }

sync-ical-until = hasta el { $date }

sync-ical-repeat-detail = { $repeat } { $detail }

sync-ical-repeat-end = { $repeat }, { $end }

# src/sync/imap.rs

sync-imap-imap-tls-handshake-failed = Falló el protocolo de enlace TLS de IMAP: { $error }

sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } no ofrece inicio de sesión con Kerberos (AUTH=GSSAPI). Desactiva Kerberos en esta cuenta para usar una contraseña.

sync-imap-offers-no-sign-in-method-picacho = { $host } no ofrece ningún método de inicio de sesión que admita Picacho.

sync-imap-imap-authentication-failed = Falló la autenticación IMAP
sync-imap-session-cant-send-command = No se puede enviar ese comando al servidor.
sync-imap-session-idle-refused = El servidor se negó a esperar correo nuevo (IDLE).
sync-imap-session-cant-send-sign-in = No se puede enviar el nombre de inicio de sesión o la contraseña a este servidor.
sync-imap-session-sign-in-too-many-steps = El inicio de sesión requirió demasiados pasos.

sync-imap-the-server-refused-the-token = El servidor rechazó el token ({ $reason })

sync-imap-imap-server-rejected-connection = El servidor IMAP rechazó la conexión

sync-imap-the-imap-server-refused-capability = El servidor IMAP rechazó CAPABILITY

sync-imap-the-imap-servers-reply-is-too = La respuesta del servidor IMAP es demasiado larga

sync-imap-the-imap-server-closed-the-connection = El servidor IMAP cerró la conexión

sync-imap-is-no-longer-on-the-server = «{ $name }» ya no está en el servidor.

sync-imap-is-one-of-the-mailboxs-standard = «{ $name }» es una de las carpetas estándar del buzón y no se puede eliminar.

sync-imap-has-folders-inside-it-delete-those = «{ $name }» contiene carpetas. Elimínalas primero.

sync-imap-enter-a-name-for-the-folder = Introduce un nombre para la carpeta.

sync-imap-folder-names-cant-contain-line-breaks = Los nombres de carpeta no pueden contener saltos de línea ni caracteres de control.

sync-imap-folder-names-cant-contain-or = Los nombres de carpeta no pueden contener * ni %.

sync-imap-folder-names-cant-contain = Los nombres de carpeta no pueden contener «{ $delimiter }».

sync-imap-that-folder-name-is-too-long = Ese nombre de carpeta es demasiado largo.

sync-imap-is-the-name-of-a-standard = «{ $label }» es el nombre de una carpeta estándar. Elige otro nombre.

sync-imap-theres-already-a-folder-named-there = Ya hay una carpeta llamada «{ $label }» ahí.

sync-imap-is-no-longer-on-the-server-2 = «{ $folder }» ya no está en el servidor.

sync-imap-folders-cant-be-made-inside = No se pueden crear carpetas dentro de «{ $folder }».

sync-imap-the-server-doesnt-allow-folders-inside = El servidor no permite carpetas dentro de «{ $folder }».

sync-imap-is-one-of-the-mailboxs-standard-2 = «{ $folder }» es una de las carpetas estándar del buzón y no se puede renombrar.

sync-imap-all-mail-is-not-a-folder = Todo el correo no es una carpeta del servidor.

sync-imap-the-server-has-no-folder = El servidor no tiene ninguna carpeta { $label }.

sync-imap-invalid-imap-starttls-response = Respuesta IMAP STARTTLS no válida

sync-imap-imap-starttls-was-rejected-credentials-were = Se rechazó IMAP STARTTLS; tu contraseña no se envió

sync-imap-unexpected-data-following-starttls = Datos inesperados tras STARTTLS

sync-imap-rights-are-written-as-letters-rfc = Los derechos se escriben como letras (RFC 4314 §2.1), como «lrs».

sync-imap-enter-a-name-for-the-label = Introduce un nombre para la etiqueta.

sync-imap-labels-on-this-server-cant-contain = Las etiquetas de este servidor no pueden contener espacios, tildes ni ( ) {"{"} {"}"} % * " \ ]. Prueba con «{ $suggestion }».

sync-imap-is-used-by-mail-apps-themselves = «{ $label }» lo usan las propias aplicaciones de correo. Elige otro nombre.

sync-imap-is-one-of-gmails-own-labels = «{ $label }» es una de las etiquetas propias de Gmail.

sync-imap-invalid-mailbox-name-from-the-server = Nombre de buzón no válido del servidor

sync-imap-the-server-did-not-supply-a = El servidor no envió un UIDVALIDITY válido; el correo de aquí se conserva.

sync-imap-invalid-imap-fetch = IMAP FETCH no válido

sync-imap-invalid-imap-response = Respuesta IMAP no válida

sync-imap-the-message-is-too-large-for = El mensaje es demasiado grande para este servidor.

sync-imap-a-folder-with-that-name-already = Ya existe una carpeta con ese nombre.

sync-imap-that-folder-doesnt-exist-on-the = Esa carpeta ya no existe en el servidor.

sync-imap-the-folder-doesnt-exist-on-the = La carpeta no existe en el servidor; créala primero.

sync-imap-this-account-isnt-allowed-to-do = Esta cuenta no tiene permiso para hacer eso aquí.

sync-imap-someone-or-something-else-is-using = Otra persona u otro programa está usando esa carpeta ahora; vuelve a intentarlo en breve.

sync-imap-the-server-cant-do-that-its = El servidor no puede hacer eso (sus reglas no lo permiten).

sync-imap-that-goes-past-one-of-the = Eso supera uno de los límites del servidor.

sync-imap-some-of-those-messages-were-deleted = Algunos de esos mensajes se eliminaron mientras tanto.

sync-imap-the-server-says-that-folder-is = El servidor indica que esa carpeta está dañada; consulta a su administrador.

sync-imap-the-server-failed-try-again-later = El servidor falló; vuelve a intentarlo más tarde.

sync-imap-the-server-wants-an-encrypted-connection = El servidor quiere una conexión cifrada para eso.

sync-imap-the-server-asks-you-to-contact = El servidor te pide que contactes con su administrador.

sync-imap-delete-the-folders-inside-it-first = Elimina primero las carpetas que contiene.

sync-imap-that-folder-can-only-be-read = Esa carpeta solo se puede leer, no modificar.

sync-imap-this-folder-cant-keep-message-numbers = Esta carpeta no puede conservar los números de los mensajes; puede que se vuelva a leer entera.

sync-imap-the-server-cant-search-for-text = El servidor no puede buscar texto en ese alfabeto.

# src/sync/imap_ext.rs

sync-imap-ext-the-server-only-accepts-utf-8 = El servidor solo acepta sesiones UTF-8 y se negó a activar una.

sync-imap-ext-the-server-only-accepts-utf-8-2 = El servidor solo acepta sesiones UTF-8 y no activó ninguna.

sync-imap-ext-invalid-imap-sequence-set = Conjunto de secuencia IMAP no válido

sync-imap-ext-invalid-imap-uid-0 = UID IMAP 0 no válido

sync-imap-ext-the-servers-search-result-is-too = El resultado de la búsqueda del servidor es demasiado grande

sync-imap-ext-invalid-imap-search = Búsqueda IMAP no válida

sync-imap-ext-invalid-imap-uid-in-search-response = UID IMAP no válido en la respuesta de búsqueda

sync-imap-ext-invalid-imap-sort-response = Respuesta IMAP SORT no válida

sync-imap-ext-invalid-imap-thread-response = Respuesta IMAP THREAD no válida

sync-imap-ext-invalid-metadata-entry = Entrada METADATA no válida

sync-imap-ext-the-server-didnt-describe-this-messages = El servidor no describió las partes de este mensaje.

sync-imap-ext-invalid-imap-section = Sección IMAP no válida

sync-imap-ext-this-part-is-larger-than-picacho = Esta parte es más grande de lo que descarga Picacho ({ $megabytes } MB).

sync-imap-ext-the-message-no-longer-exists-on = El mensaje ya no existe en el servidor

sync-imap-ext-the-server-named-an-invalid-transfer = El servidor indicó una codificación de transferencia no válida.

sync-imap-ext-this-connection-cant-send-text-with = Esta conexión no puede enviar texto con tildes a la búsqueda del servidor.
sync-imap-extra-this-connection-cant-send-this-note = Esta conexión no puede enviar al servidor una nota de varias líneas o con acentos.

# src/sync/jmap.rs

sync-jmap-the-jmap-server-sent-picacho-on = El servidor JMAP envió a Picacho a { $target } sin https://, así que no se siguió.

sync-jmap-the-jmap-server-sent-picacho-on-2 = El servidor JMAP envió a Picacho a { $target }; introdúcelo como servidor.

sync-jmap-jmap-failed = { $what ->
        [sign-in] Falló el inicio de sesión JMAP
        [download] Falló la descarga JMAP
        [upload] Falló la subida JMAP
        [event-stream] Falló el flujo de eventos JMAP
       *[request] Falló la solicitud JMAP
    }

sync-jmap-the-jmap-server-answered = El servidor JMAP respondió { $status }: { $detail }

sync-jmap-enter-your-password-or-api-token = Introduce tu contraseña o tu token de API.

sync-jmap-your-sign-in-expired-reconnect-the = Tu inicio de sesión caducó. Vuelve a conectar la cuenta.

sync-jmap-the-jmap-server-redirected-without-saying = El servidor JMAP redirigió sin indicar adónde.

sync-jmap-the-jmap-server-didnt-accept-the = El servidor JMAP no aceptó el inicio de sesión. Comprueba la contraseña o usa un token de API si el servidor lo pide.

sync-jmap-doesnt-offer-jmap-no-well-known = { $host } no ofrece JMAP (no tiene /.well-known/jmap).

sync-jmap-couldnt-read-the-jmap-servers-session = No se pudo leer la sesión del servidor JMAP.

sync-jmap-the-jmap-servers-session-isnt-json = La sesión del servidor JMAP no es JSON que Picacho pueda leer.

sync-jmap-the-jmap-server-redirected-too-many = El servidor JMAP redirigió demasiadas veces.

sync-jmap-this-jmap-server-doesnt-offer-mail = Este servidor JMAP no ofrece correo.

sync-jmap-this-jmap-account-has-no-mail = Esta cuenta JMAP no tiene correo.

sync-jmap-this-shared-mail-account-is-no = Esta cuenta de correo compartida ya no se comparte contigo.

sync-jmap-the-jmap-session-has-no = La sesión JMAP no tiene { $key }.

sync-jmap-the-jmap-sessions-isnt-an-address = El { $key } de la sesión JMAP no es una dirección.

sync-jmap-the-jmap-servers-doesnt-use-https = El { $key } del servidor JMAP no usa https://.

sync-jmap-this-jmap-server-takes-only-method = { $max_calls ->
    [one] Este servidor JMAP solo admite una llamada a métodos a la vez.
   *[other] Este servidor JMAP solo admite { $max_calls } llamadas a métodos a la vez.
    }

sync-jmap-this-request-is-larger-than-the = Esta solicitud es más grande de lo que admite el servidor JMAP ({ $max_request } bytes como máximo).

sync-jmap-the-jmap-server-no-longer-accepts = El servidor JMAP ya no acepta el inicio de sesión.

sync-jmap-couldnt-read-the-jmap-servers-reply = No se pudo leer la respuesta del servidor JMAP.

sync-jmap-the-jmap-servers-reply-isnt-json = La respuesta del servidor JMAP no es JSON.

sync-jmap-the-jmap-servers-reply-has-no = La respuesta del servidor JMAP no tiene respuestas de métodos.

sync-jmap-the-jmap-server-didnt-answer = El servidor JMAP no respondió a { $name }.

sync-jmap-the-jmap-servers-mailboxes-arent-in = Los buzones del servidor JMAP no tienen un formato que Picacho pueda leer.

sync-jmap-this-server-takes-folder-names-of = Este servidor admite nombres de carpeta de hasta { $max_size_mailbox_name } bytes.

sync-jmap-this-server-makes-new-folders-only = Este servidor solo crea carpetas nuevas dentro de otras.

sync-jmap-you-may-not-make-folders-inside = No puedes crear carpetas dentro de «{ $name }».

sync-jmap-this-server-takes-folders-only-deep = Este servidor solo admite carpetas de hasta { $most } niveles.

sync-jmap-the-server-didnt-make-the-folder = El servidor no creó la carpeta: { $error }

sync-jmap-the-server-didnt-say-which-folder = El servidor no indicó qué carpeta creó.

sync-jmap-you-may-not-the-folder = { $what ->
        [rename] No puedes renombrar la carpeta «{ $name }».
        [move] No puedes mover la carpeta «{ $name }».
       *[subscribe] No puedes suscribirte a la carpeta «{ $name }».
    }

sync-jmap-the-server-didnt-the-folder = { $what ->
        [rename] El servidor no renombró la carpeta: { $error }
        [move] El servidor no movió la carpeta: { $error }
       *[subscribe] El servidor no se suscribió a la carpeta: { $error }
    }

sync-jmap-you-may-not-delete-the-folder = No puedes eliminar la carpeta «{ $name }».

sync-jmap-the-folder-still-has-mail-in = La carpeta aún contiene correo. Mueve o elimina antes su correo.

sync-jmap-the-folder-has-folders-inside-it = La carpeta contiene carpetas. Elimínalas primero.

sync-jmap-the-server-didnt-delete-the-folder = El servidor no eliminó la carpeta: { $error }

sync-jmap-the-jmap-server-didnt-answer-the = El servidor JMAP no respondió a la consulta.

sync-jmap-the-jmap-servers-messages-arent-in = Los mensajes del servidor JMAP no tienen un formato que Picacho pueda leer.

sync-jmap-you-may-not-put-messages-in = No puedes poner mensajes en la carpeta «{ $name }».

sync-jmap-the-server-didnt-change = { $count ->
        [one] El servidor no cambió { $count } mensaje
       *[other] El servidor no cambió { $count } mensajes
    }: { $reasons }

sync-jmap-the-server-didnt-delete = { $count ->
        [one] El servidor no eliminó { $count } mensaje
       *[other] El servidor no eliminó { $count } mensajes
    }: { $reasons }

sync-jmap-message-no-longer-exists-on-the = El mensaje ya no existe en el servidor

sync-jmap-message-exceeds-the-download-limit = El mensaje supera el límite de descarga.

sync-jmap-jmap-download-failed = Falló la descarga JMAP

sync-jmap-the-jmap-download-address-isnt-an = La dirección de descarga JMAP no es una dirección.

sync-jmap-the-jmap-server-redirected-the-download = El servidor JMAP redirigió la descarga sin indicar adónde.

sync-jmap-the-jmap-server-redirected-the-download-2 = El servidor JMAP redirigió la descarga a una dirección que no es https://.

sync-jmap-the-jmap-server-redirected-the-download-3 = El servidor JMAP redirigió la descarga demasiadas veces.

sync-jmap-the-message-is-larger-than-the = El mensaje es más grande de lo que acepta el servidor.

sync-jmap-couldnt-read-the-jmap-servers-answer = No se pudo leer la respuesta del servidor JMAP a la subida.

sync-jmap-the-jmap-uploads-reply-isnt-json = La respuesta a la subida JMAP no es JSON.

sync-jmap-the-jmap-server-didnt-say-where = El servidor JMAP no indicó adónde fue la subida.

sync-jmap-this-server-keeps-a-message-in = { $most ->
        [one] Este servidor guarda un mensaje en { $most } carpeta como máximo.
       *[other] Este servidor guarda un mensaje en { $most } carpetas como máximo.
    }

sync-jmap-the-attachments-are-larger-than-this = Los adjuntos son más grandes de lo que envía este servidor ({ $megabytes } MB como máximo).

sync-jmap-this-jmap-server-doesnt-send-mail = Este servidor JMAP no envía correo.

sync-jmap-the-jmap-servers-identities-arent-in = Las identidades del servidor JMAP no tienen un formato que Picacho pueda leer.

sync-jmap-this-jmap-server-cant-promise-this = Este servidor JMAP no puede garantizar que este mensaje siga cifrado en todo el trayecto (no ofrece REQUIRETLS), así que no se envió. Desactiva Exigir cifrado en tránsito (Ajustes → Envío) para enviarlo de todos modos.

sync-jmap-this-jmap-server-cant-hold-a = Este servidor JMAP no puede retener un mensaje tanto tiempo antes de enviarlo.

sync-jmap-the-time-to-send-is-out = La hora de envío está fuera de rango.

sync-jmap-the-account-has-neither-a-drafts = La cuenta no tiene carpeta Borradores ni Enviados desde la que enviar.

sync-jmap-the-jmap-server-didnt-answer-the-2 = El servidor JMAP no respondió al envío.

sync-jmap-the-server-didnt-send-the-message = El servidor no envió el mensaje.

sync-jmap-the-server-didnt-send-the-message-2 = El servidor no envió el mensaje: { $error }

sync-jmap-the-server-didnt-say-whether-it = El servidor no indicó si envió el mensaje.

sync-jmap-the-server-kept-its-record-of = El servidor conservó su registro del envío: { $error }

sync-jmap-the-server-couldnt-take-the-message = El servidor no pudo retirar el mensaje: { $error }

sync-jmap-the-server-didnt-change-the-sending = El servidor no cambió la dirección de envío: { $error }

sync-jmap-the-server-doesnt-let-this-account = El servidor no permite que esta cuenta envíe como { $email }.

sync-jmap-the-server-didnt-add-the-sending = El servidor no añadió la dirección de envío: { $error }

sync-jmap-the-server-didnt-say-which-sending = El servidor no indicó qué dirección de envío añadió.

sync-jmap-the-server-didnt-remove-the-sending = El servidor no quitó la dirección de envío: { $error }

sync-jmap-the-jmap-servers-reading-of-the = La lectura del mensaje del servidor JMAP no tiene un formato que Picacho pueda leer.

sync-jmap-the-server-didnt-take-the-data = El servidor no aceptó los datos: { $error }

sync-jmap-the-server-didnt-say-where-it = El servidor no indicó dónde guardó los datos.

sync-jmap-the-servers-data-isnt-base64 = Los datos del servidor no están en base64.

sync-jmap-the-servers-data-doesnt-match-its = Los datos del servidor no coinciden con su resumen; se modificaron por el camino.

sync-jmap-this-jmap-server-cant-send-read = Este servidor JMAP no puede enviar confirmaciones de lectura.

sync-jmap-the-server-didnt-send-the-read = El servidor no envió la confirmación de lectura: { $error }

sync-jmap-the-jmap-servers-away-reply-isnt = La respuesta de ausencia del servidor JMAP no tiene un formato que Picacho pueda leer.

sync-jmap-this-jmap-server-doesnt-offer-an = Este servidor JMAP no ofrece respuesta automática de ausencia.

sync-jmap-the-server-didnt-save-the-away = El servidor no guardó la respuesta de ausencia: { $error }

sync-jmap-this-jmap-server-doesnt-push-changes = Este servidor JMAP no envía los cambios al instante.

sync-jmap-the-jmap-event-stream-answered = El flujo de eventos JMAP respondió { $status }.

sync-jmap-the-jmap-event-stream-sent-more = El flujo de eventos JMAP envió más de lo que puede ocupar un evento.

sync-jmap-this-jmap-server-doesnt-offer-server = Este servidor JMAP no ofrece filtros de servidor (JMAP for Sieve Scripts).

sync-jmap-the-jmap-servers-filter-scripts-arent = Los scripts de filtros del servidor JMAP no tienen un formato que Picacho pueda leer.

sync-jmap-these-filters-are-larger-than-the = Estos filtros ocupan más de lo que guarda el servidor ({ $most } bytes como máximo). Quita algunas reglas.

sync-jmap-this-server-takes-filter-names-of = Este servidor admite nombres de filtro de hasta { $most } bytes.

sync-jmap-the-filter-server-rejected-the-filters = El servidor de filtros rechazó los filtros: { $error }

sync-jmap-the-server-keeps-at-most-filter = El servidor guarda como máximo { $most } scripts de filtros, y ya tiene esa cantidad. Quita uno primero.

sync-jmap-the-server-didnt-save-the-filters = El servidor no guardó los filtros: { $error }

sync-jmap-the-server-didnt-take-the-message = El servidor no aceptó el mensaje: { $error }

sync-jmap-the-server-didnt-say-where-the = El servidor no indicó adónde fue el mensaje.

sync-jmap-the-jmap-server-didnt-answer-2 = El servidor JMAP no respondió a { $method }.

sync-jmap-another-server = otro servidor

sync-jmap-couldnt-reach-the-jmap-server = No se pudo conectar con el servidor JMAP: { $error }

sync-jmap-the-server-didnt-copy-message = El servidor no copió el mensaje { $id }: { $error }

sync-jmap-the-jmap-event-stream-went-silent = El flujo de eventos JMAP dejó de responder.

sync-jmap-the-jmap-server-is-limiting-requests = El servidor JMAP está limitando las solicitudes ({ $status }); la sincronización en segundo plano espera un rato.

sync-jmap-the-jmap-server-refused-the-request = El servidor JMAP rechazó la solicitud

sync-jmap-the-jmap-server-refused-method = El servidor JMAP rechazó { $method }

sync-jmap-this-account-is-shared-with-you = Esta cuenta se comparte contigo en solo lectura, así que no se puede modificar ({ $method }).

sync-jmap-the-jmap-server-cant-say-what = El servidor JMAP no puede indicar qué cambió ({ $method }), así que se vuelve a leer todo.

# src/sync/jscal.rs

sync-jscal-this-jmap-server-has-no-calendars = Este servidor JMAP no tiene calendarios.

sync-jscal-this-jmap-server-doesnt-keep-those = Este servidor JMAP no guarda eso.

sync-jscal-only-calendars-and-address-books-are = Solo los calendarios, las listas de tareas y las libretas de direcciones se comparten de esta forma.

sync-jscal-the-server-didnt-share-it = El servidor no lo compartió: { $error }

sync-jscal-this-jmap-server-has-no-directory = Este servidor JMAP no tiene directorio de personas.

sync-jscal-this-jmap-server-doesnt-share = Este servidor JMAP no comparte calendarios, listas de tareas ni libretas de direcciones: no tiene un directorio de personas.

sync-jscal-not-an-id-the-server-gave = Ese no es un ID que haya dado este servidor.

sync-jscal-address-books-have-no-free-busy = Las libretas de direcciones se comparten para lectura, o para lectura y escritura; la disponibilidad es de los calendarios.

sync-jscal-the-server-no-longer-has-it = El servidor ya no lo tiene. Vuelve a leer tus calendarios o libretas de direcciones.

sync-jscal-its-yours-already = Ya es tuyo: compártelo con otra persona.

sync-jscal-the-server-didnt-change-the-event = El servidor no cambió el evento: { $error }

sync-jscal-the-server-didnt-add-the-event = El servidor no añadió el evento: { $error }

sync-jscal-the-server-didnt-say-which-event = El servidor no indicó qué evento añadió.

sync-jscal-the-server-didnt-remove-the-event = El servidor no quitó el evento.

sync-jscal-the-server-didnt-make-the-calendar = El servidor no creó el calendario: { $error }

sync-jscal-no-calendar-id = No hay ID de calendario.

sync-jscal-this-jmap-server-has-no-contacts = Este servidor JMAP no tiene contactos.

sync-jscal-the-server-didnt-change-the-contact = El servidor no cambió el contacto: { $error }

sync-jscal-no-address-book-on-the-server = Ninguna libreta de direcciones del servidor admite contactos nuevos.

sync-jscal-the-server-didnt-add-the-contact = El servidor no añadió el contacto: { $error }

sync-jscal-no-contact-id = No hay ID de contacto.

sync-jscal-this-contact-isnt-on-the-jmap = Este contacto no está en el servidor JMAP.

sync-jscal-the-server-didnt-remove-the-contact = El servidor no quitó el contacto.

sync-jscal-the-server-didnt-make-the-address = El servidor no creó la libreta de direcciones: { $error }

sync-jscal-no-address-book-id = No hay ID de libreta de direcciones.

sync-jscal-your-calendar-server-cant-say-when = Tu servidor de calendario no puede indicar cuándo están libres los demás.

sync-jscal-the-server-didnt-rename-the-calendar = El servidor no renombró el calendario: { $error }

sync-jscal-the-server-didnt-delete-the-calendar = El servidor no eliminó el calendario: { $error }

sync-jscal-the-server-didnt-rename-the-address = El servidor no renombró la libreta de direcciones: { $error }

sync-jscal-the-server-didnt-delete-the-address = El servidor no eliminó la libreta de direcciones: { $error }

sync-jscal-this-jmap-server-doesnt-offer-calendars = Este servidor JMAP no ofrece calendarios.

sync-jscal-this-jmap-server-doesnt-offer-contacts = Este servidor JMAP no ofrece contactos.

sync-jscal-someone = Alguien

sync-jscal-a-calendar = un calendario

sync-jscal-stopped-sharing-with-you = { $who } dejó de compartir { $name } contigo.

sync-jscal-shared-with-you = { $who } compartió { $name } contigo.

sync-jscal-changed-what-you-may-do-with = { $who } cambió lo que puedes hacer con { $name }.

sync-jscal-an-event = un evento

sync-jscal-added = { $who } añadió { $title }.

sync-jscal-removed = { $who } quitó { $title }.

sync-jscal-changed = { $who } cambió { $title }.

sync-jscal-refused = rechazado

sync-jscal-this-jmap-server-has-no-tasks = Este servidor JMAP no tiene tareas.

sync-jscal-the-server-didnt-make-the-task-list = El servidor no creó la lista de tareas: { $error }
sync-jscal-the-server-didnt-rename-the-task-list = El servidor no cambió el nombre de la lista de tareas: { $error }
sync-jscal-the-server-didnt-delete-the-task-list = El servidor no eliminó la lista de tareas: { $error }

sync-jscal-no-task-list-id = No hay ID de lista de tareas.

sync-jscal-the-server-didnt-change-the-task = El servidor no cambió la tarea: { $error }

sync-jscal-the-server-didnt-add-the-task = El servidor no añadió la tarea: { $error }

sync-jscal-the-server-didnt-say-which-task = El servidor no indicó qué tarea añadió.

sync-jscal-the-server-didnt-remove-the-task = El servidor no quitó la tarea.

sync-jscal-you-may-not-make-task-lists = Esta cuenta no te permite crear listas de tareas.

sync-jscal-a-task = una tarea

# src/sync/keys.rs

sync-keys-the-key-found-is-too-large = La clave encontrada es demasiado grande.

sync-keys-keys-openpgp-org-couldnt-be-reached = No se pudo conectar con keys.openpgp.org.

sync-keys-keys-openpgp-org-answered = keys.openpgp.org respondió { $status }.

sync-keys-enter-a-keyserver-address = Introduce la dirección de un servidor de claves.

sync-keys-that-isnt-a-valid-keyserver-address = Esa no es una dirección de servidor de claves válida.

sync-keys-keyservers-must-use-https-or-hkps = Los servidores de claves deben usar HTTPS (o hkps://).

sync-keys-keyserver-address-has-no-host = La dirección del servidor de claves no tiene host.

sync-keys-couldnt-be-reached = No se pudo conectar con { $host }.

sync-keys-answered = { $host } respondió { $status }.

sync-keys-no-email-addresses-on-your-keys = No se pudo exportar para WKD ninguna dirección de correo de tus claves.

sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org respondió { $status }: { $why }

sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org no respondió como se esperaba.

sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org no pudo enviar el correo de confirmación ({ $status }).

sync-keys-a-whole-fingerprint-is-needed-to = Hace falta una huella completa para buscar una clave.

sync-keys-the-addresss-own-domain-wkd = el propio dominio de la dirección (WKD)

sync-keys-the-addresss-domains-dnssec-signed-dns = el DNS firmado con DNSSEC del dominio de la dirección (OPENPGPKEY)

sync-keys-the-addresss-domains-dns-openpgpkey-unverified = el DNS del dominio de la dirección (OPENPGPKEY, sin verificar)

sync-keys-it-refused-the-key = rechazó la clave

# src/sync/mime.rs

sync-mime-end-to-end-encryption = Cifrado de extremo a extremo

sync-mime-encrypted-but-not-decrypted-here = Cifrado, pero no descifrado aquí

sync-mime-standard-encryption-tls = Cifrado estándar (TLS)

sync-mime-not-encrypted-in-transit = Sin cifrar en tránsito

sync-mime-not-recorded = No registrado

# src/sync/mime/strip.rs

sync-mime-attachment-deleted-note = El adjunto "{ $name }" ({ $size }, { $kind }) se eliminó de este mensaje el { $date }.

sync-mime-attachment-detached-note = El adjunto "{ $name }" ({ $size }, { $kind }) se separó de este mensaje el { $date } y se guardó como: { $path }

sync-mime-choose-attachments-to-remove = Elige los adjuntos que quieres quitar.

sync-mime-the-attachment-is-no-longer-in = El adjunto ya no está en este mensaje. Vuelve a abrir el mensaje.

sync-mime-only-attachments-can-be-removed = De un mensaje solo se pueden quitar los adjuntos, no su texto.

sync-mime-the-message-couldnt-be-rewritten = No se pudo reescribir el mensaje sin sus adjuntos; se dejó como estaba.

sync-mime-still-holds-files = { $name } también contiene { $files }. Quítalos también o consérvalo.

sync-mime-formatted-version-differs = { $name } no es igual en la versión de texto y en la versión con formato, así que no se puede quitar.

sync-mime-line-endings-cant-be-kept = Al quitarlo cambiaría otro archivo de este mensaje, así que no se quitó nada.

sync-mime-saved-file-is-incomplete = Al archivo guardado le faltaría algo, así que este se queda en el mensaje. Aun así puedes guardarlo o eliminarlo.

# src/sync/models.rs

sync-models-couldnt-reach-the-model-download = No se pudo conectar con la descarga del modelo

sync-models-the-model-download-answered = La descarga del modelo respondió { $status }

sync-models-the-model-download-is-larger-than = La descarga del modelo es más grande de lo esperado

sync-models-the-model-download-was-interrupted = La descarga del modelo se interrumpió

# src/sync/msg.rs

sync-msg-this-msg-file-couldnt-be-read = No se pudo leer este archivo .msg.

sync-msg-this-msg-file-is-too-large = Este archivo .msg es demasiado grande para abrirlo.

sync-msg-embedded-msg-files-are-nested-too = Los archivos .msg incrustados están anidados demasiado profundamente.

sync-msg-unexpected-end-of-msg-file = Final inesperado del archivo .msg

sync-msg-not-a-valid-outlook-msg-file = No es un archivo .msg de Outlook válido (falta la cabecera OLE2).

sync-msg-unsupported-msg-sector-size = Tamaño de sector .msg no admitido.

sync-msg-unsupported-msg-mini-sector-size = Tamaño de minisector .msg no admitido.

sync-msg-empty-msg-directory = Directorio .msg vacío.

sync-msg-missing-msg-stream = Falta un flujo .msg

sync-msg-this-msg-file-is-larger-than = Este archivo .msg es más grande de lo que indica.

sync-msg-sector-overflow = Desbordamiento de sector

sync-msg-truncated-msg-sector = Sector .msg truncado

sync-msg-mini-sector-overflow = Desbordamiento de minisector

sync-msg-an-embedded-message-in-this-msg = Un mensaje incrustado en este archivo .msg se contiene a sí mismo.

sync-msg-truncated-compressed-rtf = RTF comprimido truncado

sync-msg-compressed-rtf-too-large = RTF comprimido demasiado grande

sync-msg-unsupported-compressed-rtf-magic = Firma de RTF comprimido no admitida

# src/sync/mta_sts.rs

sync-mta-sts-the-policy-gives-twice = la política indica { $key } dos veces

sync-mta-sts-unknown-policy-mode = modo de política desconocido: { $mode }

sync-mta-sts-max-age-isnt-a-number = max_age no es un número

sync-mta-sts-not-an-stsv1-policy = no es una política STSv1

sync-mta-sts-the-policy-has-no-mode = la política no tiene modo

sync-mta-sts-the-policy-names-no-mail-servers = la política no indica ningún servidor de correo

sync-mta-sts-the-policy-has-no-max-age = la política no tiene max_age

sync-mta-sts-the-policys-max-age-is-too = el max_age de la política es demasiado grande

sync-mta-sts-isnt-a-domain-name-that-can = { $domain } no es un nombre de dominio que pueda publicar una política

sync-mta-sts-couldnt-fetch = no se pudo obtener { $url }

sync-mta-sts-answered = { $url } respondió { $status }

sync-mta-sts-isnt-plain-text = { $url } no es texto sin formato

sync-mta-sts-couldnt-read = no se pudo leer { $url }

sync-mta-sts-is-too-large = { $url } es demasiado grande

sync-mta-sts-isnt-a-domain-name = { $domain } no es un nombre de dominio

# src/sync/oauth.rs

sync-oauth-the-servers-sign-in-keys-jwks = Las claves de inicio de sesión del servidor (jwks_uri) no se sirven por https.

sync-oauth-the-servers-sign-in-doesnt-support = El inicio de sesión del servidor no admite PKCE con S256, que Picacho exige.

sync-oauth-the-servers-sign-in-settings-have = Los ajustes de inicio de sesión del servidor no tienen un punto de autorización https.

sync-oauth-the-servers-sign-in-settings-have-2 = Los ajustes de inicio de sesión del servidor no tienen un punto de token https.

sync-oauth-doesnt-offer-browser-sign-in-for = { $host } no ofrece inicio de sesión en el navegador para aplicaciones de correo{ $detail }. Usa una contraseña o un token de API en su lugar.

sync-oauth-the-sign-in-services-address-isnt = La dirección del servicio de inicio de sesión no es válida.

sync-oauth-the-sign-in-services-address-must = La dirección del servicio de inicio de sesión debe empezar por https://.

sync-oauth-its-sign-in-settings-are-for = sus ajustes de inicio de sesión son para { $named }, no para { $issuer }

sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } no es un servicio de inicio de sesión que Picacho pueda usar{ $detail }. Comprueba la dirección con tu organización.

sync-oauth-its-sign-in-settings-name-no = sus ajustes de inicio de sesión no indican ningún emisor

sync-oauth-its-sign-in-settings-are-for-2 = sus ajustes de inicio de sesión son para { $issuer }, no para { $origin }

sync-oauth-the-server-registered-picacho-without-a = El servidor registró Picacho sin ID de cliente.

sync-oauth-couldnt-reach-the-server-to-register = No se pudo conectar con el servidor para registrar Picacho para el inicio de sesión.

sync-oauth-the-server-didnt-register-picacho-for = El servidor no registró Picacho para el inicio de sesión en el navegador.

sync-oauth-tokens-are-only-given-up-over = Los tokens solo se entregan por https.

sync-oauth-unexpected-profile-picture-address = Dirección de imagen de perfil inesperada

sync-oauth-could-not-open-the-system-browser = No se pudo abrir el navegador del sistema

sync-oauth-sign-in-cancelled = Inicio de sesión cancelado.

sync-oauth-sign-in-timed-out-please-try = Se agotó el tiempo del inicio de sesión. Vuelve a intentarlo.

sync-oauth-the-sign-in-answered-for-another = El inicio de sesión respondió por otro servidor ({ $given }); no se inició ninguna sesión.

sync-oauth-the-sign-ins-id-token-couldnt = No se pudo leer el token de ID del inicio de sesión.

sync-oauth-the-sign-ins-id-token-came = El token de ID del inicio de sesión vino de otro servidor ({ $issuer }).

sync-oauth-the-sign-ins-id-token-was = El token de ID del inicio de sesión se emitió para otra aplicación.

sync-oauth-the-sign-ins-id-token-doesnt = El token de ID del inicio de sesión no indica para cuál de sus aplicaciones se emitió.

sync-oauth-the-sign-ins-id-token-has = El token de ID del inicio de sesión no tiene caducidad.

sync-oauth-the-sign-ins-id-token-has-2 = El token de ID del inicio de sesión ha caducado. Comprueba el reloj de este dispositivo.

sync-oauth-the-sign-ins-id-token-doesnt-2 = El token de ID del inicio de sesión no pertenece a este inicio de sesión.

sync-oauth-the-sign-ins-id-token-names = El token de ID del inicio de sesión no indica ninguna cuenta.

sync-oauth-only-google-accounts-are-asked-for = Solo a las cuentas de Google, y a las de Outlook que usan Microsoft Graph, se les pide más acceso de esta forma.

sync-oauth-doesnt-let-mail-apps-sign-in = { $host } no permite que las aplicaciones de correo inicien sesión en el navegador sin registrarlas antes. Usa una contraseña o un token de API en su lugar.

sync-oauth-your-organizations-sign-in-doesnt-let = El inicio de sesión de tu organización no permite que las aplicaciones de correo se registren por sí mismas. Pide a tu administrador un ID de cliente para Picacho (un cliente público con redirección http://127.0.0.1) e introdúcelo en Ajustes del servidor.

sync-oauth-the-sign-in-didnt-allow-everything = El inicio de sesión no permitió todo lo que pidió Picacho (no se concedió { $scopes }). Vuelve a iniciar sesión y permítelo.

sync-oauth-could-not-reach-pinal-accounts-check = No se pudo conectar con Pinal Accounts. Comprueba tu conexión.

sync-oauth-pinal-accounts-is-not-answering-sign = Pinal Accounts no está respondiendo a las solicitudes de inicio de sesión.

sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts está mal configurado

sync-oauth-pinal-accounts-returned-an-unexpected-sign = Pinal Accounts devolvió una dirección de inicio de sesión inesperada.

sync-oauth-pinal-accounts-answered-for-another-account = Pinal Accounts respondió por otra cuenta.

sync-oauth-has-no-pinal-mail-address-pinal = { $account } no tiene dirección de Pinal Mail. Pinal Mail es para cuentas creadas con una dirección @{ $domain }.

sync-oauth-pinal-did-not-let-picacho-stay = Pinal no permitió que Picacho mantuviera la sesión iniciada. Vuelve a intentarlo.

sync-oauth-sign-in-failed-at-the-token = Falló el inicio de sesión en el paso del token ({ $status }: { $code }{ $aadsts }). Vuelve a intentarlo.

sync-oauth-provider-did-not-return-an-access = El proveedor no devolvió ningún token de acceso

sync-oauth-the-sign-in-issued-a-token = El inicio de sesión emitió { $kind ->
        [untyped] un token sin tipo
       *[other] un token de tipo { $kind }
    }, que Picacho no puede usar; necesita un token bearer.

sync-oauth-your-sign-in-expired-reconnect-the = Tu inicio de sesión caducó. Vuelve a conectar la cuenta.

sync-oauth-no-issuer = sin emisor

sync-oauth-sign-in-was-cancelled = Se canceló el inicio de sesión.

sync-oauth-sign-in-was-declined = Se rechazó el inicio de sesión: { $error }

sync-oauth-sign-in-complete-you-can-return = Sesión iniciada. Vuelve a Picacho.

sync-oauth-sign-in-could-not-be-completed = Falló el inicio de sesión. Vuelve a Picacho e inténtalo de nuevo.

sync-oauth-none-named = ninguno indicado

sync-oauth-this-pinal-account = Esta cuenta de Pinal

# src/sync/pop.rs

sync-pop-incomplete-or-oversized-pop3-status = Estado POP3 incompleto o demasiado grande

sync-pop-invalid-pop3-status = Estado POP3 no válido

sync-pop-invalid-pop3-message-number = Número de mensaje POP3 no válido

sync-pop-invalid-pop3-command = Comando POP3 no válido

sync-pop-the-server-refused-the-token = El servidor rechazó el token ({ $reason })

sync-pop-invalid-pop3-sign-in-reply = Respuesta de inicio de sesión POP3 no válida

sync-pop-pop3-connection-closed-unexpectedly = La conexión POP3 se cerró inesperadamente

sync-pop-incomplete-pop3-response-line = Línea de respuesta POP3 incompleta

sync-pop-pop3-response-exceeds-the-download-limit = La respuesta POP3 supera el límite de descarga

sync-pop-invalid-pop3-stat-reply = Respuesta POP3 STAT no válida

sync-pop-invalid-pop3-uidl-encoding = Codificación POP3 UIDL no válida

sync-pop-invalid-pop3-uidl = POP3 UIDL no válido

sync-pop-invalid-pop3-uidl-entry = Entrada POP3 UIDL no válida

sync-pop-invalid-pop3-uidl-identity = Identidad POP3 UIDL no válida

sync-pop-duplicate-pop3-uidl-identity-or-message = Identidad POP3 UIDL o número de mensaje duplicados

sync-pop-doesnt-offer-encryption-stls-on-port = { $host } no ofrece cifrado (STLS) en el puerto { $port }; Picacho no iniciará sesión en él. Usa el puerto 995 con TLS desde el principio.

sync-pop-the-pop3-server-refused-to-start = El servidor POP3 se negó a iniciar el cifrado (STLS); tu contraseña no se envió

sync-pop-unexpected-data-from-the-pop3-server = Datos inesperados del servidor POP3 antes de que empezara el cifrado

sync-pop-pop3-tls-handshake-failed = Falló el protocolo de enlace TLS de POP3: { $error }

sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } no acepta tokens de inicio de sesión (SASL OAUTHBEARER o XOAUTH2). Pregunta a tu organización si su servidor POP3 admite el inicio de sesión único.

sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } no ofrece inicio de sesión con Kerberos (SASL GSSAPI). Desactiva Kerberos en esta cuenta para usar una contraseña.

sync-pop-offers-no-sign-in-method-picacho = { $host } no ofrece ningún método de inicio de sesión que admita Picacho.

sync-pop-cant-take-a-sign-in-name = { $host } no admite un nombre de inicio de sesión ni una contraseña con caracteres no ASCII (POP3 UTF8 USER).

sync-pop-the-pop3-mailbox-is-in-use = Otra sesión está usando el buzón POP3

sync-pop-the-pop3-server-limits-how-often-this = El servidor POP3 limita la frecuencia con la que esta cuenta inicia sesión

sync-pop-the-pop3-server-has-a-temporary = El servidor POP3 tiene un problema temporal

sync-pop-the-pop3-server-has-a-lasting = El servidor POP3 tiene un problema persistente

sync-pop-the-pop3-server-cant-handle-utf-8 = El servidor POP3 no puede manejar UTF-8 aquí

sync-pop-pop3-server-rejected-the-request = El servidor POP3 rechazó la solicitud

# src/sync/proton.rs

sync-proton-proton-ended-this-session-sign-in = Proton cerró esta sesión. Vuelve a iniciar sesión para seguir usando esta cuenta.

sync-proton-this-build-has-no-pass-registration = Esta copia de Picacho se compiló sin registro de Proton Pass (PICACHO_PROTON_PASS_APP_TOKEN).

sync-proton-proton-wants-to-check-that-its = Proton quiere comprobar que eres tú y no se superó su comprobación. Vuelve a intentarlo para verla.

sync-proton-proton-didnt-accept-this-app-proton = Proton no aceptó esta aplicación ({ $message }). Proton Mail Bridge sigue funcionando con esta cuenta.

sync-proton-proton-refused-this-sign-in-start = Proton rechazó este inicio de sesión { $step } ({ $error }). Vuelve a empezar con tu contraseña.

sync-proton-protons-check-was-closed-before-it = La comprobación de Proton se cerró antes de terminar. Vuelve a iniciar sesión para intentarlo de nuevo.

sync-proton-proton-wants-to-check-that-its-2 = Proton quiere comprobar que eres tú, para lo que hace falta Microsoft Edge WebView2. Instálalo desde go.microsoft.com/fwlink/p/?LinkId=2124703 y vuelve a iniciar sesión.

sync-proton-couldnt-find-picacho-to-show-protons = No se encontró Picacho para mostrar la comprobación de Proton

sync-proton-couldnt-open-a-window-for-protons = No se pudo abrir una ventana para la comprobación de Proton

sync-proton-sign-in-cancelled = Inicio de sesión cancelado.

sync-proton-proton-wants-to-check-that-its-3 = Proton quiere comprobar que eres tú, pero su comprobación no se puede mostrar aquí. Usa Proton Mail Bridge o inicia sesión una vez en account.proton.me y vuelve a intentarlo.

sync-proton-proton-still-asks-to-check-that = Proton sigue pidiendo comprobar que eres tú tras { $checks } intentos. Espera un rato y vuelve a iniciar sesión.

sync-proton-proton-didnt-accept-this-email-address = Proton no aceptó esta dirección de correo y contraseña.

sync-proton-protons-sign-in-couldnt-be-verified = No se pudo verificar el inicio de sesión de Proton ({ $why }). No se envió nada; vuelve a intentarlo.

sync-proton-couldnt-sign-in-to-proton = No se pudo iniciar sesión en Proton

sync-proton-enter-the-code-from-your-authenticator = Introduce el código de tu aplicación de autenticación.

sync-proton-proton-didnt-accept-that-code-enter = Proton no aceptó ese código. Introduce el actual de tu aplicación de autenticación.

sync-proton-proton-didnt-accept-that-security-key = Proton no aceptó esa llave de seguridad o llave de acceso. Usa una registrada en esta cuenta.

sync-proton-enter-the-mailbox-password = Introduce la contraseña del buzón.

sync-proton-sign-in-to-proton-again = Vuelve a iniciar sesión en Proton.

sync-proton-this-accounts-keys-changed-at-proton = Las claves de esta cuenta cambiaron en Proton (¿una contraseña nueva?). Vuelve a iniciar sesión.

sync-proton-this-message-is-no-longer-at = Este mensaje ya no está en Proton.

sync-proton-the-keys-of-the-address-this = Las claves de la dirección a la que se envió este mensaje están bloqueadas o ya no existen.

sync-proton-that-attachment-is-no-longer-at = Ese adjunto ya no está en Proton.

sync-proton-proton-sent-an-attachment-key-that = Proton envió una clave de adjunto que no se pudo leer.

sync-proton-that-folder-no-longer-exists-at = Esa carpeta ya no existe en Proton.

sync-proton-this-proton-account-has-no-address = Esta cuenta de Proton no tiene ninguna dirección desde la que escribir.

sync-proton-the-message-couldnt-be-read-to = No se pudo leer el mensaje para guardarlo en Proton.

sync-proton-proton-didnt-say-whether-it-kept = Proton no indicó si conservó el mensaje.

sync-proton-isnt-one-of-this-proton-accounts = { $from } no es una de las direcciones de esta cuenta de Proton.

sync-proton-couldnt-reach-proton = No se pudo conectar con Proton: { $why }

sync-proton-proton-said-http-code = Proton rechazó este inicio de sesión { $step }. Proton dijo: «{ $message }» (HTTP { $status }, código { $code }). Vuelve a empezar con tu contraseña.

sync-proton-http-code = Proton rechazó este inicio de sesión { $step } (HTTP { $status }, código { $code }). Vuelve a empezar con tu contraseña.

sync-proton-at-the-password = en el paso de la contraseña

sync-proton-at-the-authenticator-code = en el paso del código de autenticación

sync-proton-at-the-security-key = en el paso de la llave de seguridad

sync-proton-that-mailbox-password-didnt-unlock-this = Esa contraseña del buzón no desbloqueó las claves de esta cuenta.

sync-proton-the-password-signed-in-but-didnt = La contraseña inició sesión, pero no desbloqueó las claves de esta cuenta.

sync-proton-while-unlocking-the-account = al desbloquear la cuenta

sync-proton-this-sign-in-has-ended = Este inicio de sesión ha terminado. Vuelve a empezar con tu contraseña.

# src/sync/proton_push.rs

sync-proton-push-this-copy-of-picacho-has-no = Esta copia de Picacho no tiene proyecto de Firebase para push.

sync-proton-push-couldnt-make-the-push-device-key = No se pudo crear la clave de dispositivo push: { $error }

sync-proton-push-couldnt-start-receiving-pushes = No se pudo empezar a recibir notificaciones push: { $error }

# src/sync/public_net.rs

sync-public-net-the-address-leads-to-a-local = La dirección lleva a una red local.

sync-public-net-the-servers-answer-is-too-large = La respuesta del servidor es demasiado grande.

# src/sync/sasl.rs

sync-sasl-the-server-kept-asking-for-more = El servidor siguió pidiendo más durante el inicio de sesión.

sync-sasl-the-connections-channel-binding-isnt-known = No se conoce el enlace de canal de la conexión.

sync-sasl-the-servers-kerberos-sign-in-didnt = El inicio de sesión Kerberos del servidor no ofreció sus capas de seguridad.

sync-sasl-the-servers-kerberos-security-layer-offer = La oferta de capas de seguridad Kerberos del servidor está mal formada.

sync-sasl-the-server-requires-a-kerberos-security = El servidor exige una capa de seguridad Kerberos que Picacho no usa (no ofrece ninguna opción sin ella).

sync-sasl-the-servers-scram-reply-isnt-text = La respuesta SCRAM del servidor no es texto.

sync-sasl-the-server-refused-the-sign-in = El servidor rechazó el inicio de sesión ({ $error }).

sync-sasl-the-servers-scram-reply-has-no = La respuesta SCRAM del servidor no tiene firma.

sync-sasl-the-servers-scram-signature-isnt-base64 = La firma SCRAM del servidor no está en base64.

sync-sasl-the-server-couldnt-prove-it-knows = El servidor no pudo demostrar que conoce tu contraseña (la firma SCRAM no coincide); no se inició sesión.

sync-sasl-the-server-sent-an-unexpected-challenge = El servidor envió un desafío { $name } inesperado.

sync-sasl-the-server-didnt-prove-it-knows = El servidor no demostró que conoce tu contraseña (sin firma SCRAM); no se inició sesión.

sync-sasl-the-server-accepted-the-kerberos-sign = El servidor aceptó el inicio de sesión Kerberos antes de demostrar quién es; no se inició sesión.

sync-sasl-the-server-accepted-before-the-sign-in-ended = El servidor aceptó el inicio de sesión antes de que terminara, sin demostrar quién es; no se inició sesión.

sync-sasl-kerberos-made-a-malformed-first-token = Kerberos creó un primer token mal formado.

sync-sasl-the-servers-scram-challenge-isnt-text = El desafío SCRAM del servidor no es texto.

sync-sasl-the-server-refused-the-sign-in-2 = El servidor rechazó el inicio de sesión ({ $error }).

sync-sasl-the-server-asked-for-a-scram = El servidor pidió una extensión SCRAM que Picacho no conoce.

sync-sasl-the-servers-scram-challenge-has-no = El desafío SCRAM del servidor no tiene nonce.

sync-sasl-the-servers-scram-nonce-doesnt-extend = El nonce SCRAM del servidor no amplía el de Picacho; no se inició sesión.

sync-sasl-the-servers-scram-challenge-has-no-2 = El desafío SCRAM del servidor no tiene sal.

sync-sasl-the-servers-scram-salt-isnt-base64 = La sal SCRAM del servidor no está en base64.

sync-sasl-the-servers-scram-challenge-has-no-3 = El desafío SCRAM del servidor no tiene número de iteraciones.

sync-sasl-the-servers-scram-iteration-count-isnt = El número de iteraciones SCRAM del servidor no es un número.

sync-sasl-the-server-asked-for-scram-iterations = El servidor pidió { $iterations } iteraciones SCRAM; Picacho permite hasta { $max_iterations }.

sync-sasl-the-password-has-a-character-scram = La contraseña tiene un carácter que el inicio de sesión SCRAM no puede usar.

sync-sasl-the-servers-sign-in-challenge-isnt = El desafío de inicio de sesión del servidor no está en base64.

sync-sasl-it-needs = { $status }; necesita: { $scope }

# src/sync/sieve.rs

sync-sieve-the-server-named-a-filter-script = El servidor nombró un script de filtros con un salto de línea.

sync-sieve-this-server-cant-run-another-script = Este servidor no puede ejecutar otro script desde el de Picacho.

sync-sieve-this-server-cant-send-vacation-replies = Este servidor no puede enviar respuestas de vacaciones.

sync-sieve-write-the-vacation-replys-message = Escribe el mensaje de la respuesta de vacaciones.

sync-sieve-enter-dates-like-2026-12-24 = Introduce fechas como 2026-12-24.

sync-sieve-this-server-cant-limit-vacation-replies = Este servidor no puede limitar las respuestas de vacaciones a unas fechas.

sync-sieve-enter-the-time-zone-like-0100 = Introduce la zona horaria como +0100.

sync-sieve-this-server-cant-send-vacation-replies-2 = Este servidor no puede enviar respuestas de vacaciones más de una vez al día.

sync-sieve-enter-the-address-the-vacation-reply = Introduce la dirección desde la que sale la respuesta de vacaciones.

sync-sieve-this-server-cant-keep-copies-of = Este servidor no puede guardar copias de las respuestas de vacaciones.

sync-sieve-each-filter-needs-something-to-look = Cada filtro necesita algo que buscar.

sync-sieve-this-server-cant-match-patterns-in = Este servidor no puede buscar patrones en los filtros.

sync-sieve-this-server-cant-filter-on = Este servidor no puede filtrar por { $label } ({ $ext }).

sync-sieve-enter-a-size-in-kilobytes-such = Introduce un tamaño en kilobytes, como 5000.

sync-sieve-name-the-header-the-filter-looks = Indica la cabecera que mira el filtro.

sync-sieve-this-server-cant-file-mail-into = Este servidor no puede archivar correo en carpetas.

sync-sieve-isnt-a-folder-filters-can-use = «{ $folder }» no es una carpeta que puedan usar los filtros.

sync-sieve-this-server-cant-mark-mail-read = Este servidor no puede marcar correo como leído desde un filtro.

sync-sieve-this-server-cant-star-mail-from = Este servidor no puede destacar correo desde un filtro.

sync-sieve-enter-the-one-address-mail-is = Introduce la única dirección a la que se reenvía el correo.

sync-sieve-this-server-cant-send-a-copy = Este servidor no puede enviar una copia y conservar también el mensaje.

sync-sieve-this-server-cant-refuse-mail-from = Este servidor no puede rechazar correo desde un filtro.

sync-sieve-this-server-cant-label-mail-from = Este servidor no puede etiquetar correo desde un filtro.

sync-sieve-the-filter-server-closed-the-connection = El servidor de filtros cerró la conexión.

sync-sieve-the-filter-servers-reply-is-too = La respuesta del servidor de filtros es demasiado larga.

sync-sieve-the-filter-server-sent-too-much = El servidor de filtros envió demasiado.

sync-sieve-the-filter-server-refused-to = { $what ->
        [start-encryption] El servidor de filtros se negó a iniciar el cifrado: { $explain }
        [list-scripts] El servidor de filtros se negó a listar los scripts de filtros: { $explain }
        [read-filters] El servidor de filtros se negó a leer los filtros de Picacho: { $explain }
        [turn-off] El servidor de filtros se negó a desactivar los filtros: { $explain }
        [remove] El servidor de filtros se negó a quitar los filtros: { $explain }
       *[turn-on] El servidor de filtros se negó a activar los filtros: { $explain }
    }

sync-sieve-offers-no-filter-server-managesieve-on = { $host } no ofrece servidor de filtros (ManageSieve) en el puerto { $port }

sync-sieve-the-filter-server-refused-the-connection = El servidor de filtros rechazó la conexión: { $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = El servidor de filtros de { $host } no ofrece cifrado (STARTTLS); Picacho no iniciará sesión en él.

sync-sieve-unexpected-data-from-the-filter-server = Datos inesperados del servidor de filtros antes de que empezara el cifrado.

sync-sieve-tls-with-s-filter-server-failed = Falló TLS con el servidor de filtros de { $host }: { $error }

sync-sieve-the-filter-server-failed-after-starttls = El servidor de filtros falló tras STARTTLS: { $text }

sync-sieve-the-filter-server-offers-no-sign = El servidor de filtros no ofrece ningún método de inicio de sesión que admita Picacho.

sync-sieve-the-filter-server-is-busy-try = El servidor de filtros está ocupado; vuelve a intentarlo más tarde.

sync-sieve-the-filter-server-refused-the-sign = El servidor de filtros rechazó el inicio de sesión: { $reply }

sync-sieve-the-filter-server-isnt-answering = El servidor de filtros no responde: { $explain }

sync-sieve-the-filter-server-sends-this-account = El servidor de filtros envía esta cuenta a { $host }, fuera de su dominio; Picacho no iniciará sesión allí.

sync-sieve-this-accounts-filters-are-kept-on = Los filtros de esta cuenta se guardan en { $authority }; defínelo como servidor de filtros.

sync-sieve-the-filter-server-didnt-say-what = El servidor de filtros no indicó qué pueden hacer sus filtros.

sync-sieve-the-filter-server-cant-take-the = El servidor de filtros no puede aceptar los filtros: { $explain }

sync-sieve-the-filter-server-rejected-the-filters = El servidor de filtros rechazó los filtros: { $explain }

sync-sieve-the-filter-server-refused-to-save = El servidor de filtros se negó a guardar los filtros: { $explain }

sync-sieve-from = De

sync-sieve-to = Para

sync-sieve-to-or-cc = Para o Cc

sync-sieve-cc = Cc

sync-sieve-bcc = Cco

sync-sieve-subject = Asunto

sync-sieve-mailing-list = Lista de correo

sync-sieve-text = Texto

sync-sieve-larger-than-kb = Mayor que (KB)

sync-sieve-header = Cabecera

sync-sieve-delivered-to = Entregado a

sync-sieve-contains = contiene

sync-sieve-is = es

sync-sieve-matches = coincide con

sync-sieve-matches-the-pattern = coincide con el patrón

sync-sieve-address-book = libreta de direcciones

sync-sieve-this-server-cant-look-in-lists = Este servidor no puede buscar en libretas de direcciones ni listas con este filtro.

sync-sieve-isnt-a-list-filters-can-use = «{ $list }» no es una lista que los filtros puedan usar.

sync-sieve-this-server-cant-notify = Este servidor no puede avisar a nadie desde un filtro.

sync-sieve-this-server-cant-leave-out-failure-notices = Este servidor no puede desactivar los avisos de error del correo que reenvía un filtro.

sync-sieve-enter-the-address-notified = Introduce la única dirección a la que avisar.

sync-sieve-the-account-has-no-room-for = la cuenta no tiene espacio para más filtros

sync-sieve-the-server-is-busy-try-again = el servidor está ocupado; vuelve a intentarlo más tarde

sync-sieve-the-script-doesnt-exist = el script no existe

sync-sieve-a-script-by-that-name-already = ya existe un script con ese nombre

sync-sieve-the-script-is-in-use = el script está en uso

sync-sieve-the-accounts-filters-are-kept-on = los filtros de la cuenta se guardan en otro servidor ({ $server })

sync-sieve-the-accounts-filters-are-kept-on-unnamed = los filtros de la cuenta se guardan en otro servidor (sin nombre)

# src/sync/sieve_parse.rs

sync-sieve-parse-a-comment-in-the-script-isnt = Un comentario del script no está cerrado.

sync-sieve-parse-a-string-in-the-script-isnt = Una cadena del script no está cerrada.

sync-sieve-parse-a-text-string-in-the-script = Una cadena text: del script no está cerrada.

sync-sieve-parse-the-script-has-a-character-sieve = El script tiene un carácter que Sieve no usa: { $character }

sync-sieve-parse-the-script-nests-too-deeply = El script anida demasiados niveles.

sync-sieve-parse-line = Línea { $line }

sync-sieve-parse-require-comes-first = «require» va antes que cualquier otro comando, fuera de todo bloque.

sync-sieve-parse-require-names-extensions = «require» recibe los nombres de las extensiones que usa el script, como una cadena o una lista de cadenas.

sync-sieve-parse-this-server-doesnt-have = Este servidor no tiene la extensión «{ $extension }».

sync-sieve-parse-comes-only-after-an-if = «{ $command }» solo va justo después de un «if» o un «elsif».

sync-sieve-parse-needs-a-test-and-a-block = «{ $command }» no está escrito como lo define Sieve: «if» y «elsif» reciben una condición y un bloque, y «else» solo un bloque.

sync-sieve-parse-takes-no-test = «{ $command }» no recibe ninguna condición: ¿falta un «;» al final?

sync-sieve-parse-needs-the-extension = «{ $command }» necesita la extensión «{ $extension }» en «require».

sync-sieve-parse-ihave-names-extensions = «ihave» recibe nombres de extensiones, como una cadena o una lista de cadenas.

sync-sieve-parse-error-takes-a-message = «error» recibe un solo mensaje.

sync-sieve-parse-environment-takes = «environment» recibe el nombre de un elemento y los valores con que compararlo.

sync-sieve-parse-convert-takes = «convert» recibe el tipo que se convierte, el tipo resultante y una lista de parámetros.

sync-sieve-parse-argument-doesnt-fit = «{ $command }» no puede llevar «{ $argument }» aquí.

sync-sieve-parse-write-it-like = Escribe «{ $argument }» así: { $example }

sync-sieve-parse-needs-a-time-limit = «{ $argument }» necesita también «:bytimerelative» o «:bytimeabsolute».

sync-sieve-the-script-is-too-long = El script es demasiado largo: Picacho sube scripts de hasta { $kb } KB.

sync-sieve-the-script-has-a-control-character = El script tiene un carácter de control, que Sieve no permite.

sync-sieve-parse-the-script-has-something-where-a = El script tiene algo donde debería haber un comando.

sync-sieve-parse-a-block-in-the-script-isnt = Un bloque del script no está cerrado.

sync-sieve-parse-a-command-in-the-script-doesnt = Un comando del script no termina en ; ni en un bloque.

sync-sieve-parse-a-list-in-the-script-isnt = Una lista del script no está bien escrita.

sync-sieve-parse-a-test-list-in-the-script = Una lista de condiciones del script no está bien escrita.

sync-sieve-parse-the-script-has-something-where-a-2 = El script tiene algo donde debería haber una condición.

sync-sieve-parse-the-script-has-an-unmatched-closing = El script tiene una llave de cierre sin pareja.

# src/sync/smtp.rs

sync-smtp-the-address-this-message-is-from = La dirección desde la que se envía este mensaje se quitó de { $email } (Ajustes → Envío). Elige otra en De.

sync-smtp-the-address-in-from-isnt-valid = La dirección de De no es válida.

sync-smtp-add-at-least-one-recipient = Añade al menos un destinatario.

sync-smtp-isnt-a-valid-address = «{ $to }» no es una dirección válida.

sync-smtp-enter-a-valid-reply-to-address = Introduce una dirección de respuesta válida.

sync-smtp-the-picture-cant-be-read = No se puede leer la imagen { $path }.

sync-smtp-attachments-are-too-large-to-send = Los adjuntos son demasiado grandes para enviarlos por correo. Compártelos mediante un enlace.

sync-smtp-the-attachment-cant-be-read = No se puede leer el adjunto { $path }.

sync-smtp-the-outgoing-server-closed-the-connection = El servidor de salida cerró la conexión.

sync-smtp-the-outgoing-server-sent-an-invalid = El servidor de salida envió una respuesta no válida.

sync-smtp-invalid-smtp-command = Comando SMTP no válido

sync-smtp-offers-no-sign-in-method-picacho = { $host } no ofrece ningún método de inicio de sesión que admita Picacho.

sync-smtp-offers-no-sign-in-method-it-offers = { $host } no ofrece ningún método de inicio de sesión que admita Picacho (ofrece { $methods }).

sync-smtp-no-reply-to-the-message = No hubo respuesta al mensaje

sync-smtp-tls-with-failed = Falló TLS con { $host }: { $error }

sync-smtp-refused-the-connection = { $host } rechazó la conexión: { $explained }

sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } no ofrece STARTTLS en el puerto { $port }; Picacho solo envía por conexiones cifradas. Si este servidor usa TLS desde el principio, activa «TLS desde el principio» para él.

sync-smtp-refused-starttls = { $host } rechazó STARTTLS: { $explained }

sync-smtp-unexpected-data-from-before-encryption-started = Datos inesperados de { $host } antes de que empezara el cifrado; no se envió nada.

sync-smtp-the-message-went-to-its-other = El mensaje llegó a sus demás destinatarios, pero no a { $address }.

sync-smtp-this-message-is-with-its-attachments = Este mensaje ocupa { $size } con sus adjuntos; { $host } acepta hasta { $limit }. Quita un adjunto o compártelo mediante un enlace.

sync-smtp-cant-promise-this-message-stays-encrypted = { $host } no puede garantizar que este mensaje siga cifrado en todo el trayecto (no ofrece REQUIRETLS), así que no se envió. Desactiva Exigir cifrado en tránsito (Ajustes → { $email } → Envío) para enviarlo de todos modos.

sync-smtp-cant-send-to-or-from-addresses = { $host } no puede enviar a direcciones ni desde direcciones con tildes o letras no latinas (no tiene SMTPUTF8).

sync-smtp-the-message-went-to-some-recipients = El mensaje solo llegó a algunos destinatarios.

sync-smtp-refused-to-start-another-message = { $host } se negó a empezar otro mensaje: { $explained }

sync-smtp-the-server-refused-the-recipient = El servidor rechazó al destinatario { $to }.

sync-smtp-the-message-went-to-some-recipients-2 = El mensaje llegó a algunos destinatarios, pero el servidor rechazó a { $to }.

sync-smtp-took-none-of-this-messages-recipients = { $host } no aceptó a ninguno de los destinatarios de este mensaje (demasiados).

sync-smtp-isnt-a-valid-address-2 = «{ $address }» no es una dirección válida.

sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } no puede garantizar que este mensaje siga cifrado en todo el trayecto (no tiene REQUIRETLS), así que no se envió.

sync-smtp-this-message-is-accepts-up-to = Este mensaje ocupa { $size }; { $host } acepta hasta { $limit }.

sync-smtp-cant-send-to-this-address-no = { $host } no puede enviar a esta dirección (no tiene SMTPUTF8).

sync-smtp-cant-take-this-messages-8-bit = { $host } no puede aceptar el contenido de 8 bits de este mensaje (no tiene 8BITMIME).

sync-smtp-isnt-a-valid-address-3 = «{ $address }» no es una dirección válida.

sync-smtp-the-server-refused-to-send-from = El servidor se negó a enviar desde { $address }: { $explained }

sync-smtp-the-server-refused-the-recipient-2 = El servidor rechazó al destinatario { $address }: { $explained }

sync-smtp-enter-valid-recipient-email-addresses-separated = Introduce direcciones de correo de destinatarios válidas, separadas por comas

sync-smtp-the-outgoing-server-cant-hold-this = El servidor de salida no puede retener este mensaje hasta la hora de envío.

sync-smtp-mb = { $megabytes } MB

sync-smtp-that-mailbox-doesnt-exist = Ese buzón no existe

sync-smtp-that-domain-doesnt-exist-or-takes = Ese dominio no existe o no acepta correo

sync-smtp-that-address-isnt-valid = Esa dirección no es válida

sync-smtp-that-person-has-moved-and-no = Esa persona se ha mudado y ya no recibe correo ahí

sync-smtp-the-server-wont-send-from-this = El servidor no envía desde esta dirección

sync-smtp-that-domain-takes-no-mail-null = Ese dominio no acepta correo (MX nulo)

sync-smtp-that-mailbox-isnt-taking-mail-now = Ese buzón no acepta correo ahora

sync-smtp-that-mailbox-is-full = Ese buzón está lleno

sync-smtp-the-message-is-too-large = El mensaje es demasiado grande

sync-smtp-the-servers-storage-is-full = El almacenamiento del servidor está lleno

sync-smtp-the-recipients-server-couldnt-be-reached = No se pudo conectar con el servidor del destinatario

sync-smtp-the-recipients-domain-couldnt-be-routed = No se pudo encaminar al dominio del destinatario

sync-smtp-too-many-recipients-for-one-message = Demasiados destinatarios para un solo mensaje

sync-smtp-the-server-cant-take-this-messages = El servidor no puede aceptar el formato de este mensaje

sync-smtp-the-server-refused-this-by-its = El servidor lo rechazó por su política

sync-smtp-the-sign-in-wasnt-accepted = No se aceptó el inicio de sesión

sync-smtp-this-account-is-disabled = Esta cuenta está desactivada

sync-smtp-spf-says-this-server-may-not = SPF indica que este servidor no puede enviar por esta dirección

sync-smtp-the-message-failed-the-receiving-servers = El mensaje no superó las comprobaciones de remitente del servidor receptor

sync-smtp-the-server-cant-keep-the-message = El servidor no puede mantener el mensaje cifrado en todo el trayecto

sync-smtp-the-server-cant-take-this-now = El servidor no puede aceptarlo ahora; quizá más tarde

sync-smtp-the-outgoing-server-refused-ehlo = El servidor de salida rechazó EHLO: { $explained }

sync-smtp-refused-the-sign-in-with = { $host } rechazó el inicio de sesión con { $name }: { $why }

sync-smtp-the-server-refused-the-message = El servidor rechazó el mensaje: { $explained }

sync-smtp-the-server-couldnt-fetch-the-message = El servidor no pudo obtener el mensaje que enviar: { $explained }

sync-smtp-smtp-delivery-failed-your-draft-has = Falló el envío SMTP. Tu borrador se conserva; comprueba los ajustes del servidor y de la cuenta.

sync-smtp-the-server-refused-to-send-from-2 = El servidor se negó a enviar desde { $from }: { $explained }

sync-smtp-encrypted-mail-with-bcc-cant-be = El correo cifrado con Cco no se puede enviar a través de { $service } sin mostrar quién recibió una Cco. Envíaselo por separado o desactiva Cifrar.

# src/sync/stream.rs

sync-stream-mail-server-response-exceeds-the-32 = La respuesta del servidor de correo supera el límite de 32 MB por comando de sesión


sync-stream-compressed-imap-stream = Flujo IMAP comprimido: { $error }

sync-stream-the-server-ended-compression = el servidor terminó la compresión

# src/sync/websocket.rs

sync-websocket-the-jmap-server-agreed-to-more = El servidor JMAP aceptó más de una extensión WebSocket.

sync-websocket-the-jmap-server-turned-on-a = El servidor JMAP activó una extensión WebSocket que no se pidió.

sync-websocket-the-jmap-server-asked-for-a = El servidor JMAP pidió una ventana de compresión menor que la que usa Picacho.

sync-websocket-the-jmap-server-agreed-to-websocket = El servidor JMAP aceptó la compresión WebSocket con un ajuste que Picacho no conoce.

sync-websocket-the-jmap-server-agreed-to-websocket-2 = El servidor JMAP aceptó la compresión WebSocket sin lo que se pidió.

sync-websocket-the-jmap-server-sent-a-websocket = El servidor JMAP envió un mensaje WebSocket que no se puede descomprimir.

sync-websocket-the-jmap-server-sent-too-large = El servidor JMAP envió un mensaje WebSocket demasiado grande.

sync-websocket-the-websocket-address-isnt-valid = La dirección WebSocket no es válida.

sync-websocket-the-websocket-address-doesnt-use-wss = La dirección WebSocket no usa wss://.

sync-websocket-the-websocket-address-has-no-host = La dirección WebSocket no tiene host.

sync-websocket-tls-with-failed = Falló TLS con { $host }: { $error }

sync-websocket-the-jmap-servers-websocket-address-isnt = La dirección WebSocket del servidor JMAP no es válida.

sync-websocket-the-jmap-server-no-longer-accepts = El servidor JMAP ya no acepta el inicio de sesión.

sync-websocket-the-jmap-server-didnt-open-the = El servidor JMAP no abrió el WebSocket: { $reply }

sync-websocket-the-jmap-servers-websocket-answer-is = La respuesta WebSocket del servidor JMAP es demasiado larga.

sync-websocket-the-jmap-servers-answer-didnt-upgrade = La respuesta del servidor JMAP no pasó a WebSocket.

sync-websocket-the-jmap-servers-websocket-answer-doesnt = La respuesta WebSocket del servidor JMAP no corresponde a la solicitud.

sync-websocket-the-jmap-server-didnt-agree-to = El servidor JMAP no aceptó hablar JMAP por el WebSocket.

sync-websocket-the-jmap-server-sent-a-websocket-2 = El servidor JMAP envió una trama WebSocket con bits reservados activados.

sync-websocket-the-jmap-server-sent-a-masked = El servidor JMAP envió una trama WebSocket enmascarada.

sync-websocket-the-jmap-server-sent-an-invalid = El servidor JMAP envió una trama de control WebSocket no válida.

sync-websocket-the-jmap-server-sent-a-websocket-3 = El servidor JMAP envió una continuación WebSocket sin mensaje.

sync-websocket-the-jmap-server-started-a-websocket = El servidor JMAP empezó un mensaje WebSocket dentro de otro.

sync-websocket-the-jmap-server-sent-a-binary = El servidor JMAP envió un mensaje WebSocket binario.

sync-websocket-the-jmap-server-sent-text-that = El servidor JMAP envió texto que no es UTF-8.

sync-websocket-the-jmap-server-sent-an-unknown = El servidor JMAP envió una trama WebSocket desconocida.

# src/sync/wire.rs

sync-wire-mail-server-response-exceeds-the-32 = La respuesta del servidor de correo supera el límite de 32 MB por comando de sesión

sync-wire-mail-server-command-timed-out = Se agotó el tiempo de espera del comando del servidor de correo

# src/sync/rest.rs, src/sync/gmail.rs y src/sync/graph.rs.

sync-rest-it-no-longer-exists-at-the = Ya no existe en el servidor.

sync-rest-your-sign-in-expired-reconnect-the = Tu inicio de sesión caducó. Vuelve a conectar la cuenta en Ajustes.

sync-rest-the-server-pointed-elsewhere = { $service } apuntó a otro sitio; no se envió la solicitud.

sync-rest-couldnt-reach = No se pudo conectar con { $service }. Comprueba tu conexión.

sync-rest-didnt-accept-the-sign-in = { $service } no aceptó el inicio de sesión: { $message }

sync-rest-is-limiting-requests = { $service } está limitando las solicitudes ({ $status }); Picacho volverá a intentarlo más tarde.

sync-rest-answered = { $service } respondió { $status }: { $message }

sync-rest-the-answer-was-too-large = La respuesta del servidor era demasiado grande.

sync-gmail-gmail-left-a-request-unanswered = Gmail dejó sin responder parte de una solicitud. Vuelve a intentarlo.

sync-gmail-gmail-sent-no-source = Gmail no envió el código fuente del mensaje.

sync-gmail-gmail-answered-a-batch-in-a = Gmail respondió en un formato que Picacho no lee.

sync-graph-signed-or-encrypted-mail-this-large = El correo firmado o cifrado tan grande no se puede enviar entero a través de Microsoft 365: desactiva el formato (entonces sale como PGP en línea), envía los archivos por separado o desactiva Firmar y Cifrar.

sync-graph-microsoft-gave-nowhere-to-upload = Microsoft 365 no dio ningún sitio al que subir el adjunto.

sync-graph-the-message-is-too-large-to = El mensaje es demasiado grande para guardarlo en una sola pieza en Microsoft 365.

# src/sync/ews.rs.

sync-ews-couldnt-reach-the-exchange-server = No se pudo conectar con el servidor Exchange en { $url }. Comprueba tu conexión.

sync-ews-exchange-didnt-accept-the-sign-in = Exchange no aceptó el inicio de sesión. Comprueba el nombre de usuario (DOMINIO\nombre o nombre@dominio) y la contraseña.

sync-ews-this-server-accepts-only-basic-sign-in = Este servidor Exchange solo acepta el inicio de sesión básico, que envía tu propia contraseña en lugar de una prueba de ella. Si confías en el servidor, activa «Permitir el inicio de sesión básico» y vuelve a intentarlo.

sync-ews-basic-sign-in-is-only-sent-over-https = El inicio de sesión básico envía tu propia contraseña, así que Picacho solo lo usa con el propio servidor Exchange de la cuenta por HTTPS.

sync-ews-exchange-wont-hold-the-stream-open = Exchange (o algo en el camino) corta enseguida la espera de correo nuevo; en su lugar, la bandeja de entrada se revisa cada medio minuto.

sync-ews-exchange-answered = Exchange respondió { $status }: { $message }
sync-activesync-folders-changed = Las carpetas del servidor cambiaron. Inténtalo de nuevo.
sync-activesync-device-not-allowed = Exchange no dejó que Picacho sincronice este buzón. Puede que tu organización tenga que permitir este dispositivo.
sync-activesync-wipe-requested = Tu organización pidió borrar este dispositivo. Picacho no lo hizo y dejó de sincronizar esta cuenta.
sync-activesync-policy-refused = Tu organización exige una contraseña de dispositivo o un cifrado que Picacho no aplica.
# $status: a number the server answered with
sync-activesync-answered = Exchange ActiveSync respondió con el estado { $status }.
sync-activesync-not-offered = Este servidor no ofrece Exchange ActiveSync.

sync-feed-isnt-a-calendar-address = { $url } no es la dirección de un calendario: empieza por webcal://, https:// o http://.

sync-feed-couldnt-reach = No se pudo conectar con { $host }

sync-feed-answered = { $host } respondió { $status }

sync-feed-is-too-large = El calendario de { $host } es demasiado grande para suscribirse.

sync-feed-isnt-a-calendar = Lo que envió { $host } no es un calendario.

sync-feed-proton-booking-page = Esa es una página de reservas de Proton Calendar, para reservar una hora en un navegador, no un calendario al que suscribirse. El enlace público de un calendario de Proton termina en calendar.ics.

sync-google-youre-not-a-guest-of-this-event = Google no te tiene como invitado de este evento.

sync-google-photo-too-large = La foto de este contacto es demasiado grande para enviarla a Google. Usa una más pequeña.

sync-google-photo-unreadable = La foto de este contacto no es una imagen que Picacho pueda leer, así que no se envía a Google.

sync-proton-pim-proton-answered = Proton respondió { $status } (código { $code }): { $message }

sync-proton-pim-this-contact-couldnt-be-read-whole = Parte de este contacto de Proton no se pudo leer ni verificar aquí, así que no se modifica aquí: al guardarlo se perdería esa parte. Edítalo en Proton Mail.

sync-proton-pim-proton-didnt-take-the-contact = Proton no aceptó el contacto: { $message }

sync-proton-pim-proton-didnt-take-the-event = Proton no aceptó el evento: { $message }

sync-proton-pim-this-calendars-keys-couldnt-be = No se pudieron desbloquear las claves de este calendario.

sync-proton-pim-this-proton-calendar-is-read-only = Este calendario de Proton es de solo lectura.

sync-proton-pim-proton-didnt-delete-the-contact = Proton no eliminó el contacto.

# src/sync/proton/calendar.rs

sync-proton-calendar-not-a-proton-id = Proton respondió con un identificador que Picacho no acepta.

sync-proton-calendar-name-too-long = El nombre de un calendario de Proton tiene como máximo { $most } caracteres.

sync-proton-calendar-no-address-for-a-calendar = Esta cuenta de Proton no tiene ninguna dirección que pueda tener un calendario.

sync-proton-calendar-not-an-address = Proton no acepta { $email } como dirección de un invitado.

sync-proton-calendar-too-many-guests = Un evento de Proton Calendar tiene como máximo { $most } invitados.

sync-proton-calendar-uid-unusable = El identificador de este evento no se puede guardar en Proton Calendar.

sync-proton-calendar-not-an-answer = Proton Calendar acepta como respuestas aceptar, quizás y rechazar.

sync-proton-calendar-not-a-guest = Proton Calendar no te incluye como invitado de este evento.

# src/sync/proton/aliases.rs

sync-proton-aliases-this-sign-in-has-no-pass-access = Proton no dio al inicio de sesión de Picacho acceso a Proton Pass, donde Proton guarda sus alias (falta: { $missing }).

sync-proton-aliases-pass-has-an-extra-password = Proton rechazó Proton Pass para esta sesión (código 9108): necesita la contraseña adicional de Pass de la cuenta (introdúcela con la cuenta de Proton en Ajustes → Reenvío) o, sin ella, un registro al que Proton dé acceso a Pass.

sync-proton-aliases-the-pass-extra-password-is-wrong = Proton no aceptó la contraseña adicional de Proton Pass.

sync-proton-aliases-pass-is-locked = Proton Pass está bloqueado con un PIN para esta sesión. Desbloquéalo en Proton Pass y vuelve a intentarlo.

sync-proton-aliases-this-registration-has-no-pass-access = Proton no da acceso a Pass a la sesión que usa Picacho para Proton Pass ({ $app }), y la cuenta no tiene una contraseña adicional de Pass que lo daría. Sus ámbitos: { $scopes }.

sync-proton-aliases-sign-in-to-proton-pass = Inicia sesión en Proton Pass para gestionar estos alias.

sync-proton-aliases-proton-ended-the-pass-session = Proton cerró la sesión de Proton Pass. Vuelve a iniciar sesión en Proton Pass para gestionar estos alias.

sync-proton-aliases-addresses-dont-have-that = { $email } es una de las direcciones de Proton propias de la cuenta, que no tienen eso; solo lo tienen los alias de Proton Pass.

sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = Proton no permite que esta cuenta elimine direcciones. Desactívala en su lugar.

sync-proton-aliases-not-a-proton-alias = { $email } no es uno de los alias de esta cuenta de Proton.

sync-proton-aliases-not-a-proton-contact = Ese contacto no es de ningún alias de Proton.

sync-proton-aliases-not-a-proton-mailbox = Ese no es uno de los buzones de alias de Proton.

sync-proton-aliases-a-pass-key-wouldnt-open = Una clave de Proton Pass no se pudo abrir con las claves de esta cuenta.

sync-proton-aliases-proton-wont-make-more-aliases = Proton no creará más alias con este plan.

sync-proton-aliases-proton-no-longer-offers-that-domain = Proton ya no ofrece ese dominio. Elige otro.

sync-proton-aliases-proton-has-no-mailbox-to-forward = Proton no tiene ningún buzón al que reenviar el alias.

sync-proton-aliases-the-new-alias-was-made-but = Se creó el alias nuevo, pero no se pudo leer la respuesta de Proton. Actualiza para verlo.

sync-proton-aliases-proton-didnt-give-a-reverse-alias = Proton no dio ninguna dirección para escribir a { $contact }.

sync-sieve-smaller-than-kb = Menor que (KB)

sync-sieve-has-attachments = Tiene adjuntos

## Enlaces WebDAV y miembros nuevos (RFC 5842, RFC 5995)

sync-dav-the-server-didnt-add-it = El servidor no lo añadió.
sync-dav-the-server-didnt-say-where-it = El servidor no indicó dónde lo puso.
sync-dav-that-name-cant-be-used = No se puede usar ese nombre.
sync-dav-the-server-didnt-change-the-binding = El servidor no lo movió ni lo enlazó.
sync-dav-that-would-put-a-collection-inside = Eso pondría una colección dentro de sí misma.
sync-dav-something-already-has-that-name = Ya hay algo ahí con ese nombre.

## Control de acceso WebDAV (RFC 3744)

sync-dav-acl-that-conflicts-with-access-the = Eso choca con un acceso que el servidor mantiene fijo.
sync-dav-acl-the-server-only-takes-simpler = El servidor solo admite un uso compartido más sencillo.
sync-dav-acl-the-server-doesnt-offer-that = El servidor no ofrece ese tipo de acceso.
sync-dav-acl-the-server-doesnt-know-that = El servidor no conoce a esa persona.
sync-dav-acl-the-server-requires-an-entry = El servidor exige un acceso que reserva para sí mismo.
sync-dav-acl-the-server-didnt-change-who = El servidor no cambió quién tiene acceso.

## jCal, jCard, xCal y xCard (RFC 7265, RFC 7095, RFC 6321, RFC 6351)

sync-jcal-the-data-is-malformed = Los datos del calendario o del contacto están mal formados.

## Servicio de distribución de zonas horarias (RFC 7808)

sync-tzdist-the-answer-is-too-large = La respuesta del servicio de zonas horarias es demasiado grande.
sync-tzdist-the-address-isnt-valid = La dirección del servicio de zonas horarias no es válida.
sync-tzdist-the-address-must-start-with-https = La dirección del servicio de zonas horarias debe empezar por https://.
sync-tzdist-the-service-pointed-elsewhere = El servicio de zonas horarias apuntó a otro sitio.
sync-tzdist-couldnt-reach-the-time-zone-service = No se pudo conectar con el servicio de zonas horarias.
sync-tzdist-the-service-doesnt-have-that-zone = El servicio de zonas horarias no tiene esa zona horaria.
sync-tzdist-the-service-answered = El servicio de zonas horarias respondió { $status }.
sync-tzdist-the-services-answer-couldnt-be-read = No se pudo leer la respuesta del servicio de zonas horarias.
sync-tzdist-the-service-doesnt-offer-time-zones = El servicio de zonas horarias no ofrece zonas horarias.

## Uso compartido de calendarios y disponibilidad (RFC 3744, RFC 7953)

sync-caldav-share-type-a-name-or-address = Escribe un nombre o una dirección.
sync-caldav-share-the-server-didnt-keep-your-hours = El servidor de calendario no conservó tu horario laboral.

## Publicación y relaciones de eventos iCalendar (RFC 9073, RFC 9253)

sync-ical-participants = Participantes
sync-ical-places = Lugares
sync-ical-resources = Recursos
sync-ical-links = Enlaces
sync-ical-about = Acerca de

## Repeticiones en otros calendarios (RFC 7529)

sync-ical-in-the-calendar = { $calendar ->
    [hebrew] en el calendario hebreo
    [chinese] en el calendario chino
    [dangi] en el calendario coreano
    [ethiopic] en el calendario etíope
    [ethioaa] en el calendario etíope
    [coptic] en el calendario copto
    [persian] en el calendario persa
    [indian] en el calendario nacional indio
    [buddhist] en el calendario budista
    [japanese] en el calendario japonés
    [roc] en el calendario Minguo
    [julian] en el calendario juliano
    [islamic] en el calendario islámico
    [islamic-civil] en el calendario islámico
    [islamic-tbla] en el calendario islámico
    [islamic-rgsa] en el calendario islámico
    [islamic-umalqura] en el calendario islámico (Umm al-Qura)
   *[other] en el calendario { $calendar }
}
sync-caldav-this-calendar-cant-repeat-events-in = Este calendario no puede repetir eventos según el calendario { $calendar }.

## Web Push (RFC 8291) y suscripciones push de JMAP (RFC 8620 §7.2, RFC 9749)

sync-webpush-the-push-message-is-malformed = Un mensaje push del servidor está mal formado.
sync-webpush-the-push-message-couldnt-be-decrypted = No se pudo descifrar un mensaje push del servidor.
sync-jmap-push-the-push-address-isnt-valid = La dirección push no es una dirección https:// válida.
sync-jmap-push-the-server-refused-the-subscription = El servidor JMAP rechazó la suscripción push: { $reason }

## Más extensiones IMAP (RFC 5466, RFC 6785, RFC 8437)

sync-imap-extra-that-filter-name-cant-be-used = No se puede usar ese nombre.
sync-imap-extra-the-server-didnt-sign-out = El servidor IMAP no cerró la sesión.
sync-imap-extra-the-server-wont-run-scripts-for = El servidor no ejecutará filtros para esta carpeta.
sync-imap-this-accounts-mail-is-on = El correo de esta cuenta está en { $host }. Cambia el servidor de entrada a ese.
sync-imap-that-folder-is-kept-on-another = Esa carpeta se guarda en otro servidor.

## SMTP: ETRN (RFC 1985), ODMR (RFC 2645)

sync-smtp-thats-not-a-domain-name = Eso no es un nombre de dominio.
sync-smtp-the-server-cant-start-delivering-queued = No se le puede pedir a { $host } que entregue el correo en espera (no tiene ETRN).
sync-smtp-the-server-refused-to-deliver-queued = El servidor se negó a entregar el correo en espera: { $explained }
sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } no retransmite correo bajo demanda (no tiene ATRN).
sync-smtp-odmr-the-relay-refused = El relé se negó a entregar el correo: { $explained }
sync-smtp-odmr-the-relay-closed-the-connection = El relé cerró la conexión.
sync-smtp-odmr-a-relayed-message-is-too-large = Un mensaje retransmitido es demasiado grande.
sync-smtp-odmr-the-relay-sent-too-many-messages = El relé envió demasiados mensajes a la vez.
sync-ical-related-to = Relacionado con
sync-ical-related = { $kind } { $target }
sync-ical-related-with-gap = { $kind } { $target } ({ $minutes } min)
sync-ical-groups = Grupos
sync-ical-data = Datos

# src/sync/smtp/mtqp.rs

sync-smtp-mtqp-not-a-tracking-server = El servidor no respondió como servidor de seguimiento de mensajes.

sync-smtp-mtqp-the-server-closed-the-connection = El servidor de seguimiento cerró la conexión.

sync-smtp-mtqp-the-answer-is-too-long = La respuesta del servidor de seguimiento es demasiado larga.

sync-smtp-mtqp-refused = { $host } se negó a hacer el seguimiento del correo: { $explained }

sync-smtp-mtqp-wouldnt-say = { $host } no quiso indicar qué fue del mensaje: { $explained }

sync-smtp-mtqp-data-before-encryption = { $host } envió datos antes de que empezara el cifrado.

sync-smtp-mtqp-couldnt-find = No se encontró el servidor de seguimiento { $host }.

sync-smtp-mtqp-couldnt-connect = No se pudo conectar con el servidor de seguimiento { $host }: { $error }

sync-smtp-mtqp-not-tracked = Este mensaje no se envió con seguimiento.

sync-ldap-the-directory-sent-an-answer = El directorio envió una respuesta que no se pudo leer.

sync-ldap-an-answer-from-the-directory-was-too-large = Una respuesta del directorio era demasiado grande para leerla.

sync-ldap-isnt-a-search-filter = «{ $filter }» no es un filtro de búsqueda, como (objectClass=person).

sync-ldap-isnt-an-ldap-address = «{ $url }» no es una dirección de directorio, como ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-the-address-asks-for-an-extension = La dirección del directorio exige la extensión { $name }, que Picacho no admite.

sync-ldap-the-directory-didnt-accept-the-user = El directorio no aceptó el nombre de usuario o la contraseña.

sync-ldap-the-directory-wants-a-stronger-sign = El directorio exige un inicio de sesión más seguro que una contraseña en esta conexión.

sync-ldap-the-directory-has-no-entry = El directorio no tiene ninguna entrada { $base }. Comprueba el DN base de su dirección.

sync-ldap-the-directory-doesnt-let-this-user = El directorio no permite que este usuario lea sus personas.

sync-ldap-the-directory-sent-picacho-to-another = El directorio remitió a Picacho a otro servidor ({ $to }). Usa la dirección de ese servidor.

sync-ldap-the-directory-is-busy-or-unavailable = El directorio está ocupado o no disponible: { $message }

sync-ldap-the-directory-answered = El directorio respondió con el error { $code }: { $message }

sync-ldap-the-directory-closed-the-connection = El directorio cerró la conexión. { $message }

sync-ldap-couldnt-connect-securely-to-the-directory = No se pudo conectar de forma segura con el directorio: { $error }

sync-ldap-a-client-certificate-needs-tls = Iniciar sesión con un certificado de cliente necesita una conexión cifrada: una dirección ldaps:// o un directorio que ofrezca StartTLS.

sync-ldap-the-directory-doesnt-offer-starttls = El directorio no ofrece StartTLS, así que su conexión no se puede cifrar. Usa una dirección ldaps:// si la tiene. { $message }

sync-ldap-sign-in-with-both-a-user-and = Indica un usuario (un DN, o usuario@dominio para Active Directory) y una contraseña, o ninguno de los dos para leer el directorio sin iniciar sesión.

sync-ldap-the-directory-didnt-say-where-its = El directorio no indicó dónde están sus personas. Añade un DN base a su dirección, como ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-type-part-of-a-name-or-address = Escribe parte de un nombre o una dirección para buscarla en el directorio.

sync-ldap-no-directory-server-was-found = No se encontró ningún servidor de directorio.

sync-ldap-name-the-directorys-server-or-its = Indica el servidor del directorio (ldaps://ldap.example.com), o da un DN base con su dominio (ldap:///dc=example,dc=com) o inicia sesión como usuario@dominio para que se pueda encontrar.

sync-ldap-the-current-password-is-wrong = La contraseña actual no es correcta.

sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] El directorio rechazó la contraseña nueva.
       *[why] El directorio rechazó la contraseña nueva: { $message }
    }

sync-ldap-the-directory-doesnt-let-you-change = El directorio no te permite cambiar esta contraseña.

sync-ldap-changing-the-password-needs-encryption = La contraseña solo se puede cambiar a través de una conexión cifrada.

sync-ldap-the-directory-doesnt-change-passwords = El directorio no permite cambiar contraseñas.

sync-ldap-the-directory-didnt-say-whether-the-password = El directorio no indicó si se cambió la contraseña. Si la antigua deja de funcionar, usa la nueva.

sync-ldap-write-a-new-password = Escribe una contraseña nueva.

# src/sync/google/share.rs, src/sync/graph/share.rs and src/sync/ews/share.rs:
# sharing calendars and contacts at Google, Microsoft 365 and Exchange.
# "Google Workspace" stays as it is.

sync-google-share-not-someone-to-share-with = Eso no es alguien con quien compartir: escribe su dirección.

sync-google-share-its-yours-already = Ya es tuyo; compártelo con otra persona.

# Who a calendar shared publicly is shared with.
sync-google-share-anyone = Cualquiera (público)

# $domain: an organization's domain, such as example.org
sync-google-share-everyone-at = Todos en { $domain }

sync-google-share-contacts-arent-delegated = Google no permite que esta cuenta delegue sus contactos: Google Workspace solo lo permite a las cuentas que autorizan sus administradores, y las demás cuentas de Google no pueden.

sync-graph-share-exchange-doesnt-allow-that-access = Exchange no permite ese acceso para esa persona.

sync-graph-share-your-organization = Tu organización

sync-graph-share-its-yours-already = Ya es tuyo; compártelo con otra persona.

sync-graph-share-not-an-address = Escribe la dirección de la persona con quien compartir.

sync-ews-share-only-calendars-have-free-busy = Solo los calendarios se comparten como libre/ocupado; comparte esto para lectura, o para lectura y escritura.

sync-ews-share-no-such-folder = Exchange no encontró esa carpeta.

sync-ews-share-this-folder-isnt-shared = Desde aquí solo se comparten calendarios y carpetas de contactos.

# $most: a number
sync-ews-share-too-many-entries = Esta carpeta está compartida con más de { $most } personas y grupos; cambia cómo se comparte en Outlook.

sync-ews-share-an-entry-names-no-one = Exchange indicó a alguien con quien se comparte esta carpeta sin decir quién, así que aquí no se cambia cómo se comparte; cámbialo en Outlook.

sync-ews-share-everyone-in-your-organization = Todos en tu organización

sync-ews-share-people-outside-your-organization = Personas fuera de tu organización

sync-ews-share-its-yours-already = Ya es tuyo; compártelo con otra persona.

sync-ews-share-not-an-address = Escribe la dirección de la persona con quien compartir.

sync-oauth-dropbox-port-busy = Otra app está usando el puerto { $port }, al que Dropbox devuelve el inicio de sesión. Ciérrala e inténtalo de nuevo.

sync-oauth-dropbox-not-registered = Esta compilación de Picacho no tiene clave de app de Dropbox (PICACHO_DROPBOX_APP_KEY en Ajustes → Desarrollador → Configuración).

sync-proton-drive-no-access = Proton no da acceso a Proton Drive a la sesión con la que inició sesión Picacho ({ $app }). Sus ámbitos: { $scopes }.

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = Esta llave de seguridad no está configurada para esto. Usa otra, o configura esta en Ajustes → Privacidad.

fido-secret-this-security-key-has-no-hmac-secret = Esta llave de seguridad no puede guardar un secreto para Picacho (le falta la extensión hmac-secret de FIDO2). La mayoría de las llaves FIDO2 la tienen; las antiguas solo U2F, no.

fido-secret-this-security-key-no-longer-verifies = Esta llave de seguridad se configuró con su PIN, pero ahora no tiene (¿se restableció?). Vuelve a ponerle un PIN, o usa otra llave.

fido-secret-the-security-key-didnt-answer = La llave de seguridad no respondió. Inténtalo de nuevo.

sync-smtp-the-plus-address-tag-isnt-valid = “{ $tag }” no puede ser una etiqueta de dirección con +: usa letras, números, “-”, “_” o “.”, hasta 40, en una dirección sin “+” propio.

sync-dav-server-collections-made-elsewhere = Los calendarios, listas de tareas, cuadernos y libretas de direcciones se crean en Picacho o en su cuenta.
sync-dav-server-collections-deleted-elsewhere = Los calendarios, listas de tareas, cuadernos y libretas de direcciones se eliminan en Picacho o en su cuenta.
sync-dav-server-read-only = Esta colección es de solo lectura para esta app.
sync-dav-server-utf8 = Los elementos se envían como texto UTF-8.
sync-dav-server-wrong-kind = Eso no es un elemento del tipo de esta colección.
sync-dav-server-report-of-collection = Los informes se piden a un calendario o libreta de direcciones.
sync-dav-server-report-not-offered = Ese informe no se ofrece.
sync-dav-server-this-device-only = Solo pueden conectarse las apps de este dispositivo.
sync-dav-server-no-web-pages = Las páginas web no pueden conectarse.
sync-dav-server-sign-in = Inicia sesión con el nombre de usuario y la contraseña de app que Picacho dio a esta app.
sync-dav-server-too-large = Es demasiado grande.
sync-dav-server-wrong-password = Esa no es una contraseña de app que haya dado Picacho, o se revocó.
sync-dav-server-not-answered = No se pudo responder a la solicitud.

sync-tuta-tuta-ended-this-session-sign-in = Tuta cerró esta sesión. Vuelve a iniciar sesión.
sync-tuta-couldnt-reach-tuta = No se pudo conectar con Tuta: { $why }
sync-tuta-tuta-doesnt-accept-this-version = Tuta no acepta esta versión de Picacho. Actualiza Picacho.
sync-tuta-tuta-says-this-account-cant = Tuta dice que esta cuenta no se puede usar ahora.
sync-tuta-tuta-didnt-accept-that-email = Tuta no aceptó esa dirección de correo y contraseña.
sync-tuta-this-sign-in-has-ended = Este inicio de sesión terminó. Empieza de nuevo.
sync-tuta-enter-the-code-from-your = Introduce el código de tu app de autenticación.
sync-tuta-tuta-didnt-accept-that-code = Tuta no aceptó ese código. Introduce el actual.
sync-tuta-this-tuta-account-has-no = Esta cuenta de Tuta no tiene buzón.
sync-tuta-that-folder-no-longer-exists = Esa carpeta ya no existe en Tuta.
sync-tuta-that-attachment-is-no-longer = Ese adjunto ya no está en Tuta.
sync-tuta-the-message-couldnt-be-read = No se pudo leer el mensaje.
sync-tuta-isnt-one-of-this-tuta = { $from } no es una de las direcciones de esta cuenta de Tuta.
sync-tuta-these-addresses-dont-exist = Estas direcciones no existen: { $addresses }
sync-tuta-this-message-is-no-longer = Este mensaje ya no está en Tuta.

sync-proton-unavailable = Esta copia de Picacho no tiene registro de app de Proton, así que Proton Mail solo se conecta a través de Proton Mail Bridge. Puedes añadir uno en Ajustes → Desarrollador.
sync-tuta-unavailable = Esta copia de Picacho no tiene versión de cliente de Tuta, así que no se puede añadir Tuta Mail. Puedes definirla en Ajustes → Desarrollador.

sync-tuta-the-contact-couldnt-be-read = No se pudo leer el contacto.
sync-tuta-that-calendar-no-longer-exists = Ese calendario ya no existe en Tuta.
sync-tuta-the-event-couldnt-be-read = No se pudo leer el evento.

sync-tuta-only-shares-with-tuta-users = { $address } no es una dirección de Tuta. Tuta solo comparte calendarios con usuarios de Tuta.

sync-fido-use-a-security-key-here = Usa aquí una llave de seguridad.

sync-ical-travel-time = Tiempo de viaje

sync-ical-travel-minutes = { $minutes } min

sync-ical-location-reminders = Recordatorios en un lugar

sync-ical-on-arriving = Al llegar a { $places }

sync-ical-on-leaving = Al salir de { $places }

sync-ical-on-connecting = Al conectarse al coche

sync-ical-on-disconnecting = Al salir del coche

sync-ical-reminder = Recordatorio

sync-ical-formatted-notes = Notas con formato

sync-ical-not-a-description = Esa dirección no da ninguna descripción que mostrar.

sync-imap-preauth-before-starttls = El servidor IMAP omitió STARTTLS (PREAUTH), así que Picacho cerró la conexión sin cifrar

sync-imap-context-no-result = El servidor IMAP no envió ningún resultado para una búsqueda que mantiene actualizada

sync-imap-context-invalid-update = Actualización de búsqueda IMAP no válida

sync-jmap-this-server-cant-sort-mail-so = Este servidor no puede ordenar el correo así.

sync-jmap-this-folder-is-no-longer-on = Esta carpeta ya no está en el servidor.

sync-jmap-this-jmap-server-doesnt-share-folders = Este servidor JMAP no comparte carpetas: no tiene directorio de personas.

sync-jmap-the-server-didnt-share-the-folder = El servidor no compartió la carpeta: { $error }

sync-jmap-this-jmap-server-takes-no-uploads = Este servidor JMAP no admite subidas.

sync-jmap-this-jmap-server-offers-no-downloads = Este servidor JMAP no ofrece descargas.

sync-jmap-this-jmap-server-keeps-no-files = Este servidor JMAP no guarda archivos.

sync-jmap-the-server-didnt-keep-the-file = El servidor no guardó el archivo: { $error }

sync-jmap-the-server-has-no-place-for-files = El servidor no tiene ninguna carpeta donde Picacho pueda poner archivos.

sync-jmap-the-file-is-too-large-to-attach = El archivo es demasiado grande para adjuntarlo.

sync-jmap-this-jmap-server-doesnt-snooze = Este servidor JMAP no pospone el correo por sí mismo.

sync-jmap-the-server-didnt-snooze = El servidor no pospuso el mensaje: { $error }

sync-jmap-it-changed-on-the-server-meanwhile = Mientras tanto cambió en el servidor. Míralo de nuevo e inténtalo otra vez.

sync-jscal-task-lists-have-no-free-busy = Las listas de tareas se comparten para leer, o para leer y escribir; libre/ocupado es cosa de los calendarios.

sync-jscal-enter-an-email-address = Introduce una dirección de correo.

sync-jscal-the-server-didnt-add-the-invitation-address = El servidor no añadió la dirección: { $error }

sync-jscal-the-server-didnt-change-the-invitation-address = El servidor no cambió la dirección: { $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = El servidor no eliminó la dirección: { $error }

sync-jscal-a-shared-calendar-cant-be-the-default = Un calendario compartido contigo no puede ser tu calendario predeterminado en el servidor.

sync-jscal-the-server-didnt-keep-the-default = El servidor no guardó el valor predeterminado: { $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = Los ajustes de inicio de sesión del servidor deben leerse por https.

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = Los ajustes de inicio de sesión del servidor son de otro servidor.

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = El servidor no acepta los tokens de inicio de sesión tal como los envía Picacho.

sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } no ofrece inicio de sesión con el navegador. Usa una contraseña.

sync-oauth-dav-doesnt-let-apps-register = El inicio de sesión del servidor no deja registrar apps. Introduce el ID de cliente que su administrador dio para Picacho, o usa una contraseña.

sync-oauth-dav-sign-in-to-the-server-again = Tu inicio de sesión caducó. Vuelve a iniciar sesión en el servidor.

sync-proton-kt-data-old = Los datos de Key Transparency de esta versión son del { $date }, demasiado antiguos para comprobar. Actualiza Picacho.

sync-proton-kt-recipient-failed = { $count ->
    [one] No enviado: Key Transparency no pudo verificar las claves que Proton dio para { $address } ({ $why }).
   *[other] No enviado: Key Transparency no pudo verificar las claves que Proton dio para { $address } y { $count } más ({ $why }).
}

sync-proton-pin-mismatch = { $host } respondió con un certificado que no es de Proton, así que Picacho no se conectó. Algo en esta red puede estar leyendo tus conexiones. ({ $why })

sync-sasl-no-sign-in-can-act-as = { $host } no ofrece ningún método de inicio de sesión que pueda actuar como { $name }.

sync-proton-calendar-not-a-repeat = Este evento no se repite en ese momento.

sync-proton-share-not-an-address = { $address } no es una dirección de correo.

sync-proton-share-purpose-too-long = Limita la etiqueta a { $most } caracteres.

sync-proton-share-only-your-own = Solo tus propios calendarios de Proton se pueden compartir o enlazar.

sync-proton-share-not-with-yourself = Esta es una de tus propias direcciones.

sync-proton-share-too-many = Un calendario de Proton se puede compartir con { $most } personas como máximo.

sync-proton-share-not-a-proton-user = { $address } no es usuario de Proton. Los calendarios de Proton solo se comparten con usuarios de Proton.

sync-proton-share-too-many-links = Un calendario de Proton puede tener { $most } enlaces como máximo.

sync-proton-share-invitation-gone = Esta invitación ya no está.

sync-proton-share-not-your-address = Este calendario se compartió con una dirección que no es de esta cuenta.

sync-proton-share-not-verified = La firma de la invitación no coincide con la clave fijada para { $from }, así que no se aceptó.

sync-proton-meet-not-made = Proton Meet no creó la reunión.

sync-proton-busy-bad-range = El periodo consultado termina antes de empezar.

sync-proton-group-needs-a-name = Ponle un nombre al grupo.

sync-proton-group-name-too-long = Limita el nombre del grupo a { $most } caracteres.

sync-proton-group-not-a-contact = Proton guarda los grupos aparte de los contactos. Crea un contacto nuevo para el grupo.

sync-proton-group-gone = Proton ya no tiene este grupo. Vuelve a leer tus contactos.

sync-proton-group-exists = Ya hay un grupo llamado { $name }.

sync-proton-group-only-proton-contacts = Un grupo de Proton solo puede contener tus contactos de Proton.

sync-proton-group-not-changed = Proton no cambió el grupo: { $message }

sync-ical-numbered-month = { $leap ->
    [yes] mes bisiesto { $month }
   *[no] mes { $month }
}

sync-ical-skip = { $skip ->
    [backward] (antes, si la fecha no existe)
   *[forward] (después, si la fecha no existe)
}

sync-dav-server-not-kept = Aquí no se guardan propiedades.

sync-dav-server-gone = Ese elemento ya no está.

sync-dav-server-not-bound = Aquí los elementos no pueden estar en más de una colección.

sync-dav-server-sharing-off = Las apps no pueden compartir colecciones. Actívalo en los ajustes de Picacho.

sync-dav-server-no-free-busy = Aquí no se responde a consultas de horas libres y ocupadas.

sync-dav-server-no-attachments = Aquí no se guardan archivos para los elementos.

sync-dav-server-items-only = Solo se copian, mueven y vinculan elementos. Los calendarios y las libretas de direcciones se quedan donde están.

sync-tuta-no-security-key-picacho-can-use = Aquí no se puede usar ninguna de las llaves de seguridad de esta cuenta. Aprueba el inicio de sesión en otro dispositivo.

sync-tuta-tuta-didnt-accept-that-security-key = Tuta no aceptó esa llave de seguridad.

sync-tuta-not-approved-in-time = El inicio de sesión no se aprobó a tiempo. Inténtalo de nuevo.

sync-tuta-the-sign-in-was-declined = El inicio de sesión se rechazó o terminó. Empieza de nuevo.

sync-tuta-shared-folder-fixed = Las carpetas propias de un buzón compartido no se pueden renombrar ni eliminar.

sync-tuta-too-many-rules = Tuta admite como máximo { $most } reglas de la bandeja de entrada.

sync-tuta-cant-leave-own-calendar = Este calendario es tuyo. Elimínalo en su lugar.

sync-tuta-list-not-an-address = { $address } no es una dirección de correo.

sync-tuta-list-too-long = Una lista de contactos admite como máximo { $most } direcciones.

sync-tuta-list-name-it = Ponle un nombre a la lista de contactos.

sync-tuta-list-gone = Esa lista de contactos ya no existe.

sync-tuta-list-read-only = Esta lista de contactos se compartió contigo solo para lectura.

sync-tuta-template-name-it = Ponle un título.

sync-tuta-template-too-long = Es demasiado largo para guardarlo en Tuta.

sync-tuta-template-tag = El atajo no puede tener espacios y admite como máximo 64 caracteres.

sync-tuta-template-language = Usa un código de idioma como en o de, una sola vez cada uno.

sync-tuta-template-write-it = Escribe primero su texto.

sync-tuta-template-gone = Ya no existe en Tuta.

sync-tuta-template-group-gone = Ese grupo de plantillas ya no existe.

sync-tuta-template-read-only = Este grupo de plantillas se compartió contigo solo para lectura.

sync-tuta-template-not-yours-to-share = Solo su propietario, o alguien a quien se lo permita, puede compartir este grupo de plantillas.

sync-proton-address-invalid = Esa no es una dirección válida.

sync-proton-already-sent = Proton ya envió este mensaje.

sync-proton-color-invalid = Elige un color como #3366ff.

sync-proton-domain-invalid = Ese no es un nombre de dominio válido.

sync-proton-eo-too-large = Este mensaje protegido con contraseña es demasiado grande para abrirlo aquí.

sync-proton-eo-unreadable = No se pudo leer este mensaje protegido con contraseña.

sync-proton-expiration-too-soon = Elige una caducidad de al menos 15 minutos a partir de ahora.

sync-proton-hint-too-long = Limita la pista de la contraseña a menos de { $most } caracteres.

sync-proton-import-host-invalid = Ese no es un nombre de servidor válido.

sync-proton-import-refused = Proton no inició la importación.

sync-proton-no-such-recipient = { $address } no existe.

sync-proton-password-too-short = Usa una contraseña de al menos { $least } caracteres.

sync-proton-reply-too-long = La respuesta automática es demasiado larga.

sync-proton-schedule-in-the-past = Elige una hora futura.

sync-proton-signature-too-long = La firma es demasiado larga.

sync-proton-undo-too-late = Demasiado tarde para deshacer: el mensaje se envió.

sync-proton-wrong-password = Contraseña incorrecta.

sync-proton-eo-reply-empty = Escribe primero una respuesta.

sync-proton-eo-reply-too-long = Esa respuesta es demasiado larga.

sync-proton-eo-too-many-replies = Proton ya no admite más respuestas a este mensaje.

sync-proton-sieve-problem = Línea { $line }, columna { $column }: { $message }

sync-proton-security-needs-password = Proton necesita tu contraseña para esto. Escríbela en el campo de contraseña e inténtalo de nuevo.

sync-proton-security-wrong-password = Proton no aceptó esa contraseña.

sync-proton-security-needs-code = Proton necesita el código de tu app de autenticación para esto. Escríbelo junto a la contraseña e inténtalo de nuevo.

sync-proton-security-no-such-level = Ese no es un ajuste del registro de inicios de sesión.

sync-proton-security-not-this-session = Esta es la propia sesión de Picacho. Elimina la cuenta para terminarla.

sync-proton-security-no-such-session = Esa sesión ya no existe.

sync-proton-security-no-such-address = Esa dirección ya no es de esta cuenta.

sync-proton-security-key-not-usable = Picacho no puede usar esa clave. Desbloquéala primero en los ajustes de Proton.

sync-proton-security-compromised-not-primary = Una clave marcada como comprometida no puede ser la clave principal.

sync-proton-security-primary-stays = La clave principal no se puede marcar ni eliminar. Haz principal otra clave primero.

sync-proton-security-not-a-private-key = Pega una clave privada OpenPGP en formato armored.

sync-proton-security-key-passphrase-wrong = Esa frase de contraseña no desbloquea la clave.

sync-proton-security-key-unreadable = No se pudo leer la clave: { $why }

sync-proton-security-encryption-fixed = Proton no permite cambiar el cifrado de esta dirección.

sync-proton-aliases-pass-has-no-pgp = Los alias de Proton Pass no tienen ajuste de PGP: su correo se guarda cifrado en tu buzón de Proton.

sync-proton-drive-no-such-item = Ese elemento ya no está en Proton Drive.

sync-proton-drive-bad-name = Ese nombre no se puede usar en Proton Drive.

sync-proton-drive-not-a-file = Solo se pueden subir archivos.

sync-proton-drive-download-failed = La descarga falló.

sync-proton-drive-damaged = El archivo llegó dañado, así que no se guardó.

sync-proton-pass-vault = Caja fuerte

sync-proton-pass-username = Nombre de usuario

sync-proton-pass-email = Correo electrónico

sync-proton-pass-password = Contraseña

sync-proton-pass-passkeys = Passkeys

sync-proton-pass-cardholder = Titular

sync-proton-pass-card-number = Número de tarjeta

sync-proton-pass-expires = Caduca

sync-proton-pass-security-code = Código de seguridad

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = Nombre completo

sync-proton-pass-phone = Teléfono

sync-proton-pass-birthdate = Fecha de nacimiento

sync-proton-pass-organization = Organización

sync-proton-pass-address = Dirección

sync-proton-pass-postal-code = Código postal

sync-proton-pass-city = Ciudad

sync-proton-pass-region = Estado o región

sync-proton-pass-country = País

sync-proton-pass-company = Empresa

sync-proton-pass-job-title = Cargo

sync-proton-pass-website = Sitio web

sync-proton-pass-social-security = Número de la seguridad social

sync-proton-pass-passport = Número de pasaporte

sync-proton-pass-license = Número de licencia

sync-proton-pass-public-key = Clave pública

sync-proton-pass-private-key = Clave privada

sync-proton-pass-network = Red

sync-proton-pass-alias = Alias

sync-proton-pass-too-long = Demasiado largo para guardarlo.

sync-proton-pass-needs-title = Ponle un título.

sync-proton-pass-no-such-item = Ese elemento ya no está en Proton Pass.

sync-proton-pass-change-in-pass = Cambia este tipo de elemento en Proton Pass.

sync-tuta-bad-calendar-address = Esa no es una dirección de calendario que Picacho pueda leer.

sync-tuta-calendar-name-too-long = Ponle al calendario un nombre más corto.

sync-tuta-too-many-reminders = Un calendario admite como máximo 10 recordatorios predeterminados.

sync-tuta-not-a-domain = { $domain } no es un nombre de dominio.

sync-tuta-not-an-alias = { $local } no puede iniciar una dirección. Usa letras, dígitos, puntos, guiones y guiones bajos.

sync-tuta-alias-not-available = { $address } no está disponible.

sync-tuta-no-more-aliases = Tu plan de Tuta no admite más alias.

sync-tuta-primary-stays = La dirección principal no se puede desactivar.

sync-tuta-name-too-long = Usa un nombre más corto.

sync-tuta-name-the-signature = Ponle un nombre a la firma.

sync-tuta-signature-too-long = Esa firma es demasiado larga.

sync-tuta-choose-a-signature = Elige una firma para el correo nuevo.

sync-tuta-bad-reminder = Tuta guarda los recordatorios en minutos enteros antes del inicio.

sync-tuta-password-too-short = Usa una contraseña de al menos { $least } caracteres.

sync-tuta-password-too-long = Esa contraseña es demasiado larga.

sync-tuta-recipient-keys-changed = No se envió nada. Las claves de estos destinatarios cambiaron desde que las comprobaste: { $addresses }

sync-tuta-message-too-large = Este mensaje es demasiado grande para Tuta.

sync-tuta-too-many-failed-sends = Fallaron demasiados envíos. Inténtalo más tarde.

sync-tuta-no-passwords-from-shared = Un buzón compartido no puede enviar correo protegido con contraseña. Quita la contraseña o envía desde tu propia dirección.

sync-tuta-too-late-to-take-back = Demasiado tarde: Tuta ya lo envió.

sync-tuta-wrong-external-password = Tuta no aceptó esa contraseña.

sync-tuta-link-outdated = Este enlace está desactualizado. Abre el más reciente que recibiste.

sync-tuta-not-a-protected-link = Eso no es un enlace a un mensaje de Tuta protegido con contraseña.

sync-tuta-reply-empty = Escribe primero una respuesta.

sync-tuta-reply-too-long = Esa respuesta es demasiado larga.

sync-reply-too-many-files = Una respuesta lleva como máximo { $most } archivos.

sync-reply-files-too-large = Los archivos de una respuesta suman como máximo { $most } MB.

sync-tuta-cant-reply-from-here = Este mensaje no se puede responder desde su buzón de Tuta.

sync-tuta-drive-none = Esta cuenta de Tuta no tiene Tuta Drive.

sync-tuta-drive-unreadable = No se pudieron descifrar las carpetas de Tuta Drive.

sync-tuta-drive-link-gone = Ese archivo ya no se comparte desde Tuta Drive.

sync-tuta-drive-link-password-empty = Escribe una contraseña para los enlaces.

sync-tuta-drive-link-password-invalid = Usa una contraseña de enlace más corta, sin tabuladores ni saltos de línea.

sync-proton-kt-key-failed = Key Transparency no pudo verificar las claves que Proton dio para { $address } ({ $why }).

sync-proton-drive-cant-move-there = Los elementos solo se pueden mover a otra carpeta de la misma unidad.

sync-proton-pass-totp = Secreto del código de un solo uso

sync-proton-pass-bad-date = Escribe la fecha como AAAA-MM-DD.

sync-proton-pass-bad-totp = Eso no es un secreto de código de un solo uso ni una dirección otpauth://.

sync-proton-pass-file-too-large = Ese archivo es demasiado grande para descargarlo aquí.

sync-tuta-label-name = Escribe un nombre de etiqueta sin «/».

sync-tuta-not-a-label = Eso es una carpeta, no una etiqueta.

sync-tuta-label-exists = Ya hay una etiqueta llamada { $name }.

sync-tuta-other-mailbox = Una carpeta solo se puede mover dentro de su propio buzón.

sync-tuta-folder-holds-no-folders = Esa carpeta no puede contener otras carpetas.

sync-tuta-unsubscribe-link = Ese enlace para darse de baja no es un enlace web seguro.

sync-tuta-too-many-reported = Denuncia menos mensajes a la vez.

sync-tuta-this-session = Esa es la propia sesión de Picacho. Elimina la cuenta para terminarla.

sync-tuta-wrong-password = Contraseña incorrecta.

sync-tuta-code-doesnt-match = Ese código no coincide. Comprueba la clave en tu app e inténtalo de nuevo.

sync-tuta-identity-key-not-made = Tuta no guardó la clave de identidad nueva. Inténtalo de nuevo.

sync-tuta-not-an-address = Introduce una sola dirección de correo.

sync-tuta-fingerprint-changed = La clave cambió mientras la comparabas. Vuelve a buscarla.

sync-tuta-no-identity-key = Tuta no tiene clave de identidad para { $address }.

sync-caldav-journal-not-repeating = Esta nota no se repite.

sync-dav-sharing-the-server-didnt-share-it = El servidor no cambió con quién se comparte.

sync-dav-sharing-invitation-gone = Esa invitación ya no está en el servidor.

sync-dav-sharing-the-server-didnt-take-the-answer = El servidor no aceptó tu respuesta.

sync-dav-sharing-invited = { $name } (invitado)

sync-dav-sharing-declined = { $name } (rechazó)

sync-dav-sharing-unknown = { $name } (desconocido para el servidor)

sync-dav-sharing-free-busy-isnt-shared-here = Este servidor comparte calendarios para leer o cambiar, no solo libre/ocupado.

sync-dav-push-the-push-couldnt-be-read = No se pudo leer la notificación push del servidor de calendario.

sync-dav-push-the-server-didnt-subscribe = El servidor no se suscribió a las notificaciones push.

sync-caldav-proxy-the-server-has-no-delegates = Este servidor de calendario no admite delegados.

sync-caldav-proxy-not-your-own-delegate = No puedes ser tu propio delegado.

sync-caldav-proxy-the-server-didnt-change-it = El servidor no cambió tus delegados.

sync-dav-edit-that-collection-has-it-already = Ya está en esa.

sync-fido-the-key-made-an-odd-credential = No se pudo leer la respuesta de la llave. Prueba con otra llave.

sync-fido-the-key-made-a-credential-for-another-site = La llave respondió para otro sitio.

sync-fido-the-key-cant-make-the-kind-of = Tuta necesita una llave P-256, y esta llave creó otro tipo.

sync-tuta-new-key-not-asked-for = Tuta no pidió la llave nueva.

sync-tuta-new-key-removed = La llave no se guardó porque no pudo iniciar sesión: { $why }

sync-tuta-new-key-not-removed = La llave no pudo iniciar sesión y no se pudo volver a quitar. Quítala en Inicio de sesión en dos pasos. { $why }

sync-dav-out-of-time = No hubo tiempo para terminar de leer el servidor.

sync-dns-address-invalid = Esa no es una dirección de DNS sobre HTTPS.

sync-dns-address-not-https = La dirección debe empezar por https://.

sync-dns-not-found = No se encontró el nombre.

sync-dns-address-not-tls = Indica el nombre del servicio, como dns.example, o una dirección tls://.

sync-dns-tls-address-invalid = Esa no es una dirección de DNS sobre TLS.

sync-dns-address-not-quic = Indica el nombre del servicio, como dns.example, o una dirección quic://.

sync-dns-quic-address-invalid = Esa no es una dirección de DNS sobre QUIC.

sync-dns-quic-port-refused = DNS sobre QUIC no puede usar el puerto 53.

sync-dns-service-without-quic = Este servicio no ofrece DNS sobre QUIC.

sync-dns-encrypted-unavailable = No se puede usar el servicio de DNS cifrado.

sync-dns-encrypted-timed-out = El servicio de DNS cifrado no respondió a tiempo.
sync-dns-service-records-unavailable = El servicio de DNS cifrado no pudo averiguar cómo llegar a { $host }.

sync-oauth-signed-request-needs-key = Este inicio de sesión solo acepta solicitudes firmadas. Indica la clave privada de la app en lugar de su secreto de cliente.

sync-oauth-exchange-not-an-access-token = El servidor de inicio de sesión no dio un token de acceso para este servidor.

sync-oauth-key-kind-unsupported = Picacho acepta claves RSA de 2048 bits o más y claves P-256, Ed25519 y Ed448.

sync-oauth-key-alg-not-taken = El servicio de inicio de sesión no acepta claves { $alg }. Pide a tu administrador una clave RSA o P-256.

sync-oauth-token-bound-to-another-certificate = El servicio de inicio de sesión vinculó su token a otro certificado.

sync-oauth-key-unreadable = El archivo no tiene una clave privada que Picacho pueda leer. No se admiten claves protegidas con frase de contraseña.

sync-oauth-pushed-request-refused = El servicio de inicio de sesión no aceptó la solicitud.

sync-oauth-service-account-unreadable = Ese no es un archivo de clave de cuenta de servicio.

sync-oauth-service-account-google-only = Las claves de cuenta de servicio solo funcionan con cuentas de Google.

sync-oauth-service-account-needs-address = Escribe la dirección en cuyo nombre actúa la cuenta de servicio.

sync-oauth-device-unreadable = El servicio de inicio de sesión envió un código que Picacho no puede usar.

sync-oauth-device-expired = El código caducó. Inténtalo de nuevo.

sync-oauth-device-not-offered = Esta cuenta no puede iniciar sesión en otro dispositivo.

sync-oauth-step-up-sign-in-again = El servidor pide un inicio de sesión más reciente o más seguro. Vuelve a iniciar sesión.

sync-oauth-step-up-still-refused = El servidor sigue sin aceptar este inicio de sesión. Pregunta a su administrador qué necesita.

sync-oauth-step-up-unmet = El servicio de inicio de sesión no puede cumplir lo que pide el servidor. Consulta a tu administrador.

sync-sieve-this-server-cant-add-invitations = Este servidor no puede añadir invitaciones al calendario desde un filtro.

sync-sieve-only-one-filter-can-add = Solo un filtro puede añadir invitaciones al calendario.

sync-sieve-a-filter-that-refuses-mail = Los filtros no pueden rechazar correo y añadir invitaciones al calendario a la vez.

sync-sieve-enter-the-time-mail-comes-back = Escribe la hora a la que vuelve el correo, como 08:00.

sync-sieve-this-server-cant-snooze = Este servidor no puede posponer correo desde un filtro.

sync-sieve-a-filter-cant-refuse-and-snooze = Un filtro no puede rechazar correo y posponerlo a la vez.

sync-sieve-parse-snooze-takes-times = «snooze» lleva una sola lista de horas.
