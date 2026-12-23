# Textos de src/manage: errores y avisos de banners y diálogos, estados,
# etiquetas y textos de widgets.

# src/manage/applock.rs

manage-applock-a-passcode-needs-at-least-characters = Un código necesita al menos { $min_passcode } caracteres.

manage-applock-a-passcode-cant-begin-or-end = Un código no puede empezar ni terminar con un espacio.

# src/manage/archive.rs

manage-archive-the-export-was-stopped = Se detuvo la exportación.

manage-archive-mail-cant-be-imported-into-this = No se puede importar correo en este buzón. Elige la bandeja de entrada, Archivo o una de tus carpetas.

manage-archive-the-import-was-stopped = Se detuvo la importación.

manage-archive-these-messages-are-already-in-this = Estos mensajes ya están en esta cuenta.

manage-archive-message-belongs-to-another-account = El mensaje pertenece a otra cuenta

manage-archive-mail-cant-be-moved-into-this = No se puede mover correo a este buzón.

manage-archive-exported = { $count ->
        [one] Se exportó { $count } mensaje
       *[other] Se exportaron { $count } mensajes
    }

manage-archive-imported = { $count ->
        [one] Se importó { $count } mensaje
       *[other] Se importaron { $count } mensajes
    }

manage-archive-moved-to = { $count ->
        [one] Se movió { $count } mensaje
       *[other] Se movieron { $count } mensajes
    } a { $name }

manage-archive-and = { $notice }; { $more }

manage-archive-skipped = { $count ->
        [one] { $count } mensaje no se pudo procesar
       *[other] { $count } mensajes no se pudieron procesar
    }

manage-archive-marked-deleted = { $count ->
        [one] se conservó { $count } marcado como eliminado en el archivo
       *[other] se conservaron { $count } marcados como eliminados en el archivo
    }

manage-automation-too-many-settings = Hay demasiadas carpetas ocultas a los programas para guardarlas. Oculta en su lugar una carpeta que las contenga.

# src/manage/avatar.rs

manage-avatar-this-image-could-not-be-read = No se pudo leer esta imagen.

# src/manage/backend.rs

manage-backend-the-server-didnt-allow-this-account = El servidor no permitió a esta cuenta { $what }: { $why }

manage-backend-couldnt = No se pudo { $what }

manage-backend-sign-in-to-proton-with-its = Inicia sesión en Proton con sus propios pasos.

manage-backend-choose-the-same-email-address-to = Elige la misma dirección de correo para volver a conectar este buzón.

manage-backend-enter-your-password-or-app-password = Introduce tu contraseña o tu contraseña de aplicación.

manage-backend-this-sign-in-can-no-longer = Este inicio de sesión ya no se puede reintentar. Vuelve a iniciar sesión.

manage-backend-the-server-didnt-say-which-address = El servidor no indicó qué dirección inició sesión. Introduce tu dirección de correo y vuelve a intentarlo.

manage-backend-is-already-added = { $email } ya está añadida.

manage-backend-sign-in-cancelled = Inicio de sesión cancelado.

manage-backend-microsoft-signed-you-in-but-outlooks = Microsoft inició tu sesión, pero el servidor de correo de Outlook rechazó { $email }. Outlook.com desactiva IMAP en las cuentas nuevas: en outlook.live.com, abre Configuración → Correo → Reenvío e IMAP, activa IMAP, guarda y elige Reintentar. Si inicias sesión en Microsoft con una dirección distinta de tu dirección de Outlook, haz que la dirección de Outlook sea tu alias principal. Las cuentas profesionales y educativas con IMAP desactivado se pueden añadir con «Usar Microsoft Graph».

manage-backend-the-account-this-one-was-shared = La cuenta con la que se compartió esta ya no existe. Quita esta.

manage-backend-the-account-was-removed = Se quitó la cuenta.

manage-backend-already-sends-as = { $email } ya envía como { $address }.

manage-backend-enter-the-password-for-its-outgoing = Introduce la contraseña de su servidor de salida.

manage-backend-couldnt-sign-in-to = No se pudo iniciar sesión en { $host }

manage-backend-remove-first-with-this-accounts-sign = Quita primero { $accounts }: { $count ->
        [one] se compartió
       *[other] se compartieron
    } con el inicio de sesión de esta cuenta.

manage-backend-this-account-has-no-saved-password = Esta cuenta no tiene contraseña guardada. Vuelve a iniciar sesión con la contraseña para dejar de usar Kerberos.

manage-backend-client-certificates-are-for-imap-pop3 = Los certificados de cliente son para cuentas IMAP, POP3, JMAP y Exchange.

manage-backend-this-account-signs-in-as-sign = Esta cuenta inicia sesión como { $owner }: vuelve a iniciar sesión allí.

manage-backend-this-accounts-mail-is-not-encrypted = El correo de esta cuenta no está cifrado.

manage-backend-this-message-is-encrypted-remove-this = Este mensaje está cifrado. Quita esta cuenta de Pinal y vuelve a añadirla para que Picacho reciba tus claves de cifrado.

manage-backend-the-server-omitted-requested-headers-cached = El servidor no envió algunas cabeceras; el correo de aquí se conserva. Actualiza para volver a intentarlo.

manage-backend-the-server-reset-this-mailboxs-message = El servidor restableció las identidades de los mensajes de este buzón. Actualiza este buzón.


manage-backend-duplicate-imap-header-response = Respuesta IMAP de cabeceras duplicada

manage-backend-this-message-isnt-from-this-pop3 = Este mensaje no es de esta cuenta POP3.

manage-backend-this-message-is-no-longer-on = Este mensaje ya no está en el servidor POP3.

manage-backend-a-download-failed = Falló una descarga.

manage-backend-the-original-message-is-not-available = El mensaje original no está disponible sin conexión.

manage-backend-message-no-longer-exists-on-the = El mensaje ya no existe en el servidor

manage-backend-message-exceeds-the-download-limit = El mensaje supera el límite de descarga.

manage-backend-this-accounts-folders-arent-kept-on = Las carpetas de esta cuenta no se guardan en el servidor.

manage-backend-message-belongs-to-another-account = El mensaje pertenece a otra cuenta

manage-backend-gmail-deletes-mail-for-good-only = Gmail solo elimina definitivamente el correo de la papelera y del spam. Muévelo primero a la papelera.

manage-backend-only-trash-and-spam-can-be = Solo se pueden vaciar la papelera y el spam.

manage-backend-the-pop3-server-didnt-confirm-deleting = El servidor POP3 no confirmó la eliminación del correo descargado; se volverá a comprobar la próxima vez.

manage-backend-the-folder-is-no-longer-on = La carpeta «{ $folder }» ya no está en el servidor.

manage-backend-this-server-doesnt-allow-new-labels = Este servidor no permite etiquetas nuevas en «{ $folder }».

manage-backend-could-not-download-messages-from-their = No se pudieron descargar los mensajes de su buzón. Actualiza primero ese buzón.

manage-backend-this-sender-offers-no-way-to = Este remitente no ofrece ninguna forma de cancelar la suscripción.

manage-backend-sends-only-as-its-aliases-settings = { $email } solo envía como sus alias (Ajustes → Reenvío). Elige un alias en De.

manage-backend-autocrypt-reset-not-an-address = «{ $email }» no es una dirección de correo.

manage-backend-the-message-has-no-sender = El mensaje no tiene remitente.

manage-backend-the-server-didnt-say-where-it = El servidor no indicó dónde archivó el mensaje.

manage-backend-the-server-didnt-keep-the-uploaded = El servidor no conservó el borrador subido.

manage-backend-a-draft-on-the-server-is = Un borrador del servidor está cifrado para un certificado que este dispositivo no tiene.

manage-backend-a-draft-on-the-server-couldnt = No se pudo descifrar un borrador del servidor.

manage-backend-a-draft-on-the-server-is-2 = Un borrador del servidor está cifrado para una clave que este dispositivo no tiene.

manage-backend-open-this-message-first = Abre primero este mensaje

manage-backend-attachment-not-found = No se encontró el adjunto

manage-attachments-couldnt-read = No se pudo leer el texto de este adjunto

manage-backend-the-folder-no-longer-exists-on = La carpeta «{ $name }» ya no existe en el servidor.

manage-backend-the-account-it-was-shared-with = la cuenta con la que se compartió

manage-backend-make-folders = crear carpetas

manage-backend-create = crear «{ $label }»

manage-backend-rename-the-folder = cambiar el nombre de la carpeta

manage-backend-rename = cambiar el nombre de «{ $label }»

manage-backend-delete-the-folder = eliminar la carpeta

manage-backend-delete = eliminar «{ $label }»

manage-backend-delete-messages = eliminar mensajes

manage-backend-put-messages = guardar mensajes

manage-backend-move-messages-out = sacar mensajes

manage-backend-change-labels = cambiar etiquetas

manage-backend-change-messages = cambiar mensajes

manage-backend-remove-messages = quitar mensajes

manage-backend-mark-messages-read = marcar mensajes como leídos

manage-backend-star-messages = destacar mensajes

manage-backend-a-copy-wasnt-saved-in-sent = No se guardó una copia en Enviados: { $error }

manage-backend-a-copy-couldnt-be-saved-in = Aún no se pudo guardar una copia en Enviados ({ $error }); Picacho volverá a intentarlo en la próxima comprobación del correo.

manage-backend-its-larger-than-the-server-keeps = es más grande de lo que guarda el servidor ({ $kb } KB)

manage-backend-it-was-encrypted-to-keys-found = { $count ->
        [one] Se cifró con una clave encontrada automáticamente para { $addresses }. Compara su huella con su propietario en Ajustes → Cifrado.
       *[other] Se cifró con claves encontradas automáticamente para { $addresses }. Compara cada huella con su propietario en Ajustes → Cifrado.
    }

manage-backend-it-may-bounce-at = { $count ->
        [one] Puede que se devuelva en { $domains }: se exigió cifrado de extremo a extremo, y ese dominio no publica ninguna política MTA-STS ni registros DANE con los que los servidores puedan exigirlo.
       *[other] Puede que se devuelva en { $domains }: se exigió cifrado de extremo a extremo, y esos dominios no publican ninguna política MTA-STS ni registros DANE con los que los servidores puedan exigirlo.
    }

manage-backend-cant-request-delivery-receipts = { $host } no puede pedir confirmaciones de entrega, así que no se pidió ninguna.

# src/manage/background.rs

manage-background-its-account-was-removed = Se quitó su cuenta.

# src/manage/calendar_files.rs

manage-calendar-files-is-read-only = { $name } es de solo lectura.

manage-calendar-files-too-large = { $path } es demasiado grande para ser un calendario.

manage-calendar-files-no-events = No se encontraron eventos en ese archivo.

# src/manage/calendar.rs

manage-calendar-the-calendar-servers-password-is-missing = Falta la contraseña del servidor de calendario. Vuelve a configurarlo.

manage-calendar-no-calendar-server-is-set-up = No hay ningún servidor de calendario configurado.

manage-calendar-this-jmap-server-doesnt-say-which = Este servidor JMAP no indica con cuál de tus direcciones envía las invitaciones, así que Picacho sigue enviándolas por correo.

manage-calendar-this-calendar-server-doesnt-send-invitations = Este servidor de calendario no envía las invitaciones por sí mismo (no ofrece calendar-auto-schedule), así que Picacho sigue enviándolas por correo.

manage-calendar-only-jmap-accounts-keep-calendars-this = Solo las cuentas JMAP guardan calendarios de esta forma.

manage-calendar-the-account-your-calendars-come-from = Se quitó la cuenta de la que vienen tus calendarios. Vuelve a configurar un calendario.

manage-calendar-not-a-jmap-calendar = No es un calendario JMAP.

manage-calendar-give-the-calendar-a-name = Ponle un nombre al calendario.

manage-calendar-set-up-a-calendar-server-in = Configura primero un servidor de calendario en Ajustes → Calendario.

manage-calendar-this-task-is-no-longer-on = Esta tarea ya no está en tu lista. Vuelve a leerla.

manage-calendar-give-the-task-a-name = Ponle un nombre a la tarea.

manage-calendar-none-of-your-calendars-can-take = Ninguno de tus calendarios admite tareas nuevas.

manage-calendar-this-jmap-server-doesnt-keep-tasks = Este servidor JMAP no guarda tareas.

manage-calendar-tasks = Tareas

manage-calendar-add-someone-to-see-when-theyre = Añade a alguien para ver cuándo está libre.

manage-calendar-attach-files-to-events-on-a = Adjunta archivos a eventos de un calendario CalDAV.

manage-calendar-this-event-is-no-longer-in = Este evento ya no está en tu calendario. Vuelve a leerlo.

manage-calendar-reminders-unreadable = No se pudieron leer los recordatorios que comparten tus otros dispositivos.

manage-calendar-attachments-are-kept-on-caldav-calendars = Los adjuntos se guardan en los calendarios CalDAV.

manage-calendar-give-the-event-a-title = Ponle un título al evento.

manage-calendar-the-event-ends-before-it-starts = El evento termina antes de empezar.

manage-calendar-none-of-your-calendars-can-take-2 = Ninguno de tus calendarios admite eventos nuevos.

manage-calendar-this-message-has-no-invitation = Este mensaje no contiene ninguna invitación.

manage-calendar-this-event-was-cancelled = Este evento se canceló.

manage-calendar-this-invitation-doesnt-say-who-to = Esta invitación no indica a quién responder.

manage-calendar-this-message-has-no-answer-to = Este mensaje no contiene ninguna respuesta a una invitación.

manage-calendar-this-message-isnt-an-answer-to = Este mensaje no es una respuesta a una invitación.

manage-calendar-the-answer-doesnt-say-who-its = La respuesta no indica de quién es.

manage-calendar-this-answer-is-for-but-came = Esta respuesta es para { $email }, pero vino de { $from }; no se aplicó.

manage-calendar-the-event-this-answers-isnt-in = El evento al que responde no está en tu calendario.

manage-calendar-isnt-a-guest-of-this-event = { $email } no es invitado de este evento.

manage-calendar-this-message-proposes-no-time = Este mensaje no propone ninguna hora.

manage-calendar-this-proposal-is-for-but-came = Esta propuesta es para { $guest }, pero vino de { $from }.

manage-calendar-this-proposal-isnt-from-a-guest = Esta propuesta, de { $from }, no es de un invitado del evento; no se aplicó.

manage-calendar-the-event-this-proposal-is-for = El evento de esta propuesta no está en tu calendario.

manage-calendar-the-proposal-doesnt-say-who-its = La propuesta no indica de quién es.

manage-calendar-this-update-is-from-not-the = Esta actualización es de { $from }, no del organizador del evento, { $email }; no se aplicó.

manage-calendar-sender-isnt-vouched-for = El dominio de { $from } no avala este mensaje (DMARC: { $result }), así que podría ser de cualquiera. No se cambió tu calendario.

manage-calendar-this-event-is-already-in-your-calendar = Este evento ya está en tu calendario.

manage-calendar-this-update-would-replace-your-own = Esta actualización es de un evento tuyo, no de uno al que te invitaron; no se aplicó.

manage-calendar-this-update-is-older-than-the = Esta actualización es anterior al evento de tu calendario; no se aplicó.

manage-calendar-this-message-asks-for-no-event = Este mensaje no pide ningún evento.

manage-calendar-the-event-they-ask-about-isnt = El evento por el que preguntan no está en tu calendario.

manage-calendar-isnt-a-guest-of-this-event-2 = { $from } no es invitado de este evento.

manage-calendar-this-message-adds-nothing = Este mensaje no añade nada.

manage-calendar-the-event-this-adds-to-isnt = El evento al que añade algo no está en tu calendario; pídeselo al organizador.

manage-calendar-this-addition-isnt-from-the-events = Esta adición no es del organizador del evento; no se aplicó.

manage-calendar-this-cancellation-isnt-from-the-events = Esta cancelación no es del organizador del evento; no se aplicó.

manage-calendar-this-event-is-no-longer-in-2 = Este evento ya no está en tu calendario.
manage-calendar-edits-that-calendar-is-no-longer-here = Ese calendario ya no está aquí. Vuelve a leer tus calendarios.
manage-calendar-edits-that-calendar-cant-take-events = Ese calendario no admite eventos.
manage-calendar-edits-this-is-the-only-calendar = Este es el único calendario en el que está el evento. Elimina el evento en su lugar.

manage-calendar-only-the-organizer-sends-the-invitations = Solo el organizador envía las invitaciones.

manage-calendar-only-the-organizer-can-send-this = Solo el organizador puede enviar las invitaciones de este evento.

manage-calendar-this-event-has-no-guests-to = Este evento no tiene invitados a los que invitar.

manage-calendar-isnt-a-valid-address = «{ $to }» no es una dirección válida.

manage-calendar-the-answer-was-sent-but-the = Se envió la respuesta, pero no se cambió el calendario: { $error }

manage-calendar-guest-answered = { $answer ->
        [accepted] { $who } aceptó { $event }.
        [declined] { $who } rechazó { $event }.
        [tentative] Puede que { $who } vaya a { $event }.
       *[other] { $who } respondió a { $event }.
    }

manage-calendar-invited-you = { $who } te invitó a { $event }.

manage-calendar-someone-invited-you = Alguien te invitó a { $event }.

manage-calendar-was-cancelled = Se canceló { $event }.

manage-compose-assist-turn-on-first = Activa primero la Ayuda para escribir.

manage-compose-assist-unavailable = Nada en este dispositivo ayuda a escribir en este idioma.

manage-compose-assist-download-first = Descarga primero el modelo de escritura (Ajustes → IA local → Ayuda para escribir).

manage-compose-assist-nothing-written = Escribe algo primero, o selecciona el texto sobre el que trabajar.

manage-compose-assist-no-message = No hay ningún mensaje al que sugerir respuestas.

manage-compose-assist-too-long = Esto es demasiado largo para trabajar de una vez. Selecciona una parte e inténtalo de nuevo.

manage-compose-assist-empty = { $service } no escribió nada utilizable.

manage-compose-assist-system-failed = { $service } no pudo ayudar con este texto.

manage-compose-assist-system-refused = { $service } se negó a ayudar con este texto.

manage-compose-assist-system-too-long = Este texto es demasiado largo para { $service }. Selecciona una parte e inténtalo de nuevo.

# src/manage/composing.rs

manage-composing-later-today = Más tarde hoy

manage-composing-tomorrow-morning = Mañana por la mañana

manage-composing-tomorrow-afternoon = Mañana por la tarde

manage-composing-monday-morning = El lunes por la mañana

manage-composing-this-evening = Esta tarde

manage-composing-tomorrow = Mañana

manage-composing-this-weekend = Este fin de semana

manage-composing-next-week = La semana que viene

manage-composing-today-at = hoy a las { $time }

manage-composing-tomorrow-at = mañana a las { $time }

manage-composing-at = el { $day } a las { $time }

manage-composing-later = más tarde

# src/manage/custom_headers.rs

manage-custom-headers-name-missing = Una cabecera personalizada necesita un nombre antes de los dos puntos.

manage-custom-headers-name-invalid = «{ $name }» no es un nombre de cabecera: usa letras, dígitos y guiones, sin espacios.

manage-custom-headers-name-not-x = «{ $name }» no es una cabecera personalizada: las cabeceras personalizadas empiezan por «X-».

manage-custom-headers-name-reserved = «{ $name }» es una cabecera que define el propio Picacho.

manage-custom-headers-name-twice = «{ $name }» aparece más de una vez.

manage-custom-headers-value-control = El valor de «{ $name }» no puede tener saltos de línea ni tabulaciones.

manage-custom-headers-value-too-long = El valor de «{ $name }» tiene más de { $limit } caracteres.

manage-custom-headers-too-many = Un mensaje puede tener como máximo { $limit } cabeceras personalizadas.

manage-custom-headers-line-without-colon = «{ $line }» necesita dos puntos entre el nombre de la cabecera y su valor.

# src/manage/connection.rs

manage-connection-this-connection-cant-send-messages-that = Esta conexión no puede enviar mensajes de esa forma.

manage-connection-the-server-cant-authorize-urls-no = El servidor no puede autorizar URL (no tiene URLAUTH).

manage-connection-this-build-cant-read-the-servers = Esta versión no puede leer las autorizaciones de URL del servidor.

manage-connection-the-server-didnt-authorize-the-url = El servidor no autorizó la URL.

manage-connection-the-server-has-no-folder-and = El servidor no tiene ninguna carpeta { $label } y no creó ninguna.

manage-connection-this-account-doesnt-have-permission-to = Esta cuenta no tiene permiso para { $what } en «{ $label }» (el servidor le da «{ $rights }», sin «{ $missing }»). Pídeselo al propietario o al administrador del buzón.

manage-connection-can-only-be-read-on-the = «{ $folder }» solo se puede leer en el servidor, así que Picacho no puede { $what } ahí. Puede que otra aplicación de correo o los ajustes del servidor la estén bloqueando.

manage-connection-other-messages-in-this-folder-are = Otros mensajes de esta carpeta ya están marcados para eliminarse, y este servidor no puede quitar solo algunos (no tiene UIDPLUS). Quítalos o desmárcalos primero en otra aplicación de correo.

manage-connection-cached-message-identity-is-invalid-refresh = La identidad del mensaje en caché no es válida. Actualiza este buzón.

manage-connection-the-server-reset-this-mailboxs-message = El servidor restableció las identidades de los mensajes de este buzón. Actualiza antes de abrir o cambiar este mensaje.

manage-connection-the-mailbox-is-full-the-servers = El buzón está lleno: se agotó la cuota de almacenamiento del servidor. Elimina o archiva correo para hacer sitio.

manage-connection-remove-messages = quitar mensajes

manage-connection-message-from-your-mail-server = Mensaje de tu servidor de correo

# src/manage/contacts.rs

manage-contacts-the-contacts-servers-password-is-missing = Falta la contraseña del servidor de contactos. Vuelve a configurarlo.

manage-contacts-only-jmap-accounts-keep-contacts-this = Solo las cuentas JMAP guardan contactos de esta forma.

manage-contacts-the-account-your-contacts-come-from = Se quitó la cuenta de la que vienen tus contactos. Vuelve a configurar los contactos.

manage-contacts-give-the-address-book-a-name = Ponle un nombre a la libreta de direcciones.

manage-contacts-set-up-a-contacts-server-in = Configura primero un servidor de contactos en Ajustes → Contactos.

manage-contacts-no-contacts-server-is-set-up = No hay ningún servidor de contactos configurado.

manage-contacts-this-servers-contacts-are-all-read = Ya se leyeron todos los contactos de este servidor.

manage-contacts-google-directory-workspace-only = Solo una cuenta de Google Workspace tiene un directorio en el que buscar; los contactos de una cuenta personal de Google ya se leyeron todos.

manage-contacts-not-a-jmap-address-book = No es una libreta de direcciones JMAP.

manage-contacts-give-the-contact-a-name-or = Ponle al contacto un nombre o una dirección de correo.

manage-contacts-isnt-a-valid-email-address = «{ $email }» no es una dirección de correo válida.

manage-contacts-is-too-large-to-be-an = { $path } es demasiado grande para ser una libreta de direcciones.

manage-contacts-no-contacts-were-found-in-that = No se encontraron contactos en ese archivo.

manage-contacts-merge-choose-two-or-more = Elige dos o más contactos para combinarlos.

# src/manage/crl_files.rs

manage-crl-files-that-isnt-a-certificate-revocation-list = Eso no es una lista de revocación de certificados (.crl o .pem).

manage-crl-files-theres-no-such-revocation-list = No existe esa lista de revocación.

manage-crl-files-its-issuers-certificate-isnt-here = { $who }: el certificado de su emisor no está aquí

manage-crl-files-revoked-s-certificate-has-been-revoked = Revocado: el certificado de { $who } se ha revocado.

manage-crl-files-revocation-couldnt-be-checked = No se pudo comprobar la revocación ({ $reasons }).

manage-crl-files-not-revoked-checked-with-the-certificates = No revocado: comprobado con el emisor del certificado.

manage-crl-files-no-revocation-published = La revocación no se comprueba para { $who }: el certificado indica que su emisor no la publica.

# src/manage/crypto.rs

manage-crypto-these-key-settings-are-not-allowed = Estos ajustes de clave no están permitidos.

manage-crypto-the-password-slot-has-no-key = La ranura de contraseña no tiene ajustes de clave.

manage-crypto-bad-salt = Sal incorrecta.

manage-crypto-check-the-recovery-key-it-has = Comprueba la clave de recuperación. Tiene 56 letras y números.

manage-crypto-a-mail-key-could-not-be = No se pudo leer una clave de correo.

manage-crypto-a-mail-keys-public-half-could = No se pudo leer la mitad pública de una clave de correo.

manage-crypto-a-mail-key-does-not-match = Una clave de correo no coincide con su clave pública.

manage-crypto-this-message-is-too-large-to = Este mensaje es demasiado grande para abrirlo.

manage-crypto-this-mail-is-encrypted-enter-your = Este correo está cifrado. Introduce tu contraseña de Pinal para leerlo en este dispositivo.

manage-crypto-that-does-not-unlock-your-mail = Eso no desbloquea tu correo. Si cambiaste hace poco tu contraseña de Pinal, usa la anterior o tu clave de recuperación.

# src/manage/dav_accounts.rs

manage-dav-accounts-the-mail-account-your-calendars-or = Se quitó la cuenta de correo que usan tus calendarios o contactos. Elige otra en Ajustes.

manage-dav-accounts-this-accounts-provider-doesnt-offer-calendars = El proveedor de esta cuenta no ofrece calendarios a otras aplicaciones.

manage-dav-accounts-this-accounts-provider-doesnt-offer-contacts = El proveedor de esta cuenta no ofrece contactos a otras aplicaciones.

manage-dav-accounts-this-accounts-address-has-no-domain = La dirección de esta cuenta no tiene dominio con el que buscar un servidor.

# src/manage/detach.rs

manage-detach-this-message-has-no-attachments = Este mensaje no tiene adjuntos.
manage-detach-inside-a-language-version = Los archivos dentro de un idioma de un mensaje no se pueden quitar.

manage-detach-message-changed = El mensaje ha cambiado. Ábrelo de nuevo y vuelve a elegir los archivos.

manage-detach-saved-copy-differs = La copia guardada no coincide con el adjunto.

manage-saving-file-appeared = «{ $path }» no estaba cuando lo elegiste y ahora sí. Elige otro nombre.

manage-saving-file-changed = «{ $path }» ha cambiado desde que elegiste reemplazarlo. Elige otro nombre.

manage-detach-the-copy-wasnt-kept-whole = La copia sin adjuntos no se guardó entera, así que no se quitó nada.

manage-detach-the-copy-is-left-beside = Se añadió una copia sin adjuntos, pero no está completa. El original se queda; elimina tú la copia.

manage-detach-copy-differs = La copia del servidor no es lo que se envió.

manage-detach-copy-not-found = No se encontró en el servidor la copia sin adjuntos, así que el original se queda.

manage-detach-service-wouldnt-keep-it-whole = { $service } no guardaría este mensaje entero sin sus adjuntos, así que no se pueden quitar.

manage-detach-move-it-out-of-trash = Saca este mensaje de la papelera para quitar sus adjuntos.

manage-detach-drafts-attachments-are-changed-in-the = Los adjuntos de un borrador se cambian en el editor. Abre el borrador para quitarlos.

manage-detach-this-message-is-too-large-to = Este mensaje es demasiado grande (más de 200 MB) para que Picacho lo reescriba sin sus adjuntos.

manage-detach-attachments-cant-be-removed-from-encrypted = No se pueden quitar adjuntos de un mensaje cifrado: están sellados dentro de su cifrado, y sacarlos supondría guardar el mensaje descifrado.

manage-detach-choose-a-folder-for-several-attachments = Elige una carpeta en la que separar varios adjuntos.

manage-detach-the-folder-isnt-there = La carpeta elegida ya no está. Elige otra.

manage-detach-couldnt-save-nothing-was-removed = No se pudo guardar «{ $name }», así que no se quitó nada del mensaje.

manage-detach-remove-attachments = quitar adjuntos

manage-detach-the-server-kept-the-original-message = El servidor conservó el mensaje original en lugar de la copia sin adjuntos, así que no se quitó nada.

manage-detach-the-copy-without-attachments-was-added = Se añadió la copia sin adjuntos, pero no se pudo quitar el original: ahora están los dos en el servidor. Elimina tú el original.

manage-detach-this-message-isnt-from-this-account = Este mensaje no es de esta cuenta. Comprueba la cuenta e inténtalo de nuevo.

# src/manage/extras.rs

manage-extras-the-sender-didnt-ask-for-a = El remitente no pidió confirmación de lectura.

manage-extras-the-read-receipts-address-isnt-valid = La dirección de la confirmación de lectura, «{ $to }», no es válida.

manage-extras-message-belongs-to-another-account = El mensaje pertenece a otra cuenta

manage-extras-this-account-has-no-domain = La dirección de esta cuenta no tiene dominio.

manage-extras-this-message-is-too-large-to = Este mensaje es demasiado grande para reenviarlo completo. Reenvíalo en línea, con sus adjuntos.
manage-extras-this-message-couldnt-be-decrypted-to = Este mensaje no se pudo descifrar, así que no se puede editar como mensaje nuevo.

manage-extras-this-mail-service-doesnt-offer-server = Este servicio de correo no ofrece filtros de servidor (ManageSieve).

manage-extras-this-server-runs-no-sieve-scripts = Los filtros de esta cuenta no son scripts Sieve, así que no se pueden escribir a mano.

manage-extras-only-imap-mailboxes-have-access-lists = Aquí solo los buzones IMAP tienen listas de acceso.

manage-extras-this-server-doesnt-share-mailboxes-no = Este servidor no comparte buzones (no tiene ACL).

# src/manage/mailbox_acl.rs

manage-mailbox-acl-name-someone = Escribe el nombre de la persona o el grupo con quien compartir.

manage-mailbox-acl-name-too-long = Ese nombre es demasiado largo ({ $most } caracteres como máximo).

manage-mailbox-acl-name-has-control-characters = Ese nombre tiene caracteres que no se pueden enviar al servidor.

manage-mailbox-acl-not-a-server-folder = Este buzón no es una carpeta del servidor, así que no se puede compartir.

# src/manage/forwarding.rs

manage-forwarding-proton-aliases-use-the-accounts-sign-in = Los alias de Proton (alias hide-my-email, guardados en Proton Pass) usan el propio inicio de sesión de la cuenta de Proton: sin clave de API.

manage-forwarding-proton-address = Dirección de Proton

manage-forwarding-premium-address = Dirección prémium

manage-forwarding-external-address = Dirección externa

manage-forwarding-proton-aliases-need-a-proton-account = { $email } no tiene la sesión iniciada directamente en Proton, así que sus alias de Proton no se pueden listar aquí.

manage-forwarding-reading-the-aliass-activity-failed = No se pudo leer la actividad del alias

manage-forwarding-is-turned-off-at-turn-it = { $email } está desactivada en { $label }. Actívala en los ajustes de Reenvío o elige otra dirección en De.

manage-forwarding-is-not-an-email-address = { $alias } no es una dirección de correo

manage-forwarding-is-not-an-email-address-2 = { $recipient } no es una dirección de correo

manage-forwarding-mailboxes = Buzones

manage-forwarding-recipients = Destinatarios

manage-forwarding-make-an-api-key-in-simplelogin = Crea una clave de API en SimpleLogin, en API Keys.

manage-forwarding-make-an-api-access-token-in = Crea un token de acceso a la API en addy.io, en Settings, API.

manage-forwarding-copy-the-api-key-from-the = Copia la clave de API de la parte inferior de los ajustes de Firefox Relay.

manage-forwarding-your-domain = Tu dominio

manage-forwarding-your-subdomain = Tu subdominio

manage-forwarding-premium = Prémium

manage-forwarding-free = Gratis

manage-forwarding-random-words = Palabras aleatorias

manage-forwarding-random-characters = Caracteres aleatorios

manage-forwarding-no-longer-exists-at = { $email } ya no existe en { $service }.

manage-forwarding-is-no-longer-an-alias-picacho = { $email } ya no es un alias con el que Picacho pueda enviar.

# src/manage/jmap.rs

manage-jmap-this-account-has-no-folder = Esta cuenta no tiene ninguna carpeta { $label }.

manage-jmap-the-folder-no-longer-exists-on = La carpeta «{ $name }» ya no existe en el servidor.

manage-jmap-mail-cant-be-moved-to = No se puede mover correo a { $label }.

manage-jmap-only-jmap-accounts-are-shared-this = Solo las cuentas JMAP se comparten de esta forma.

manage-jmap-only-a-jmap-accounts-own-sign = Solo el propio inicio de sesión de una cuenta JMAP tiene cuentas compartidas con él.

manage-jmap-this-shared-account-is-already-added = Esta cuenta compartida ya está añadida.

manage-jmap-this-message-isnt-from-this-jmap = Este mensaje no es de esta cuenta JMAP.

manage-jmap-add-at-least-one-recipient = Añade al menos un destinatario.

manage-jmap-the-server-has-no-sending-identity = El servidor no tiene ninguna identidad de envío para { $from }. Añádela en los ajustes de tu servicio de correo.

manage-jmap-the-message-has-no-sender = El mensaje no tiene remitente.

manage-jmap-the-message-went-to-its-other = El mensaje llegó a sus demás destinatarios, pero no a { $address }.

manage-jmap-only-jmap-servers-hold-messages-this = Solo los servidores JMAP retienen mensajes de esta forma.

manage-jmap-only-jmap-servers-keep-threads = Solo los servidores JMAP guardan conversaciones.

manage-jmap-only-jmap-servers-report-this = Solo los servidores JMAP informan de esto.

manage-jmap-only-jmap-servers-keep-identities = Solo los servidores JMAP guardan identidades.

manage-jmap-this-message-has-no-conversation-on = Este mensaje no tiene conversación en el servidor.

manage-jmap-only-jmap-accounts-copy-between-themselves = Solo las cuentas JMAP copian entre sí en el servidor.

manage-jmap-these-accounts-dont-share-a-sign = Estas cuentas no comparten inicio de sesión, así que el servidor no puede copiar entre ellas.

manage-jmap-the-account-to-copy-from-isnt = No se conoce la cuenta desde la que copiar.

manage-jmap-attachment-not-found = No se encontró el adjunto

manage-jmap-enter-a-folder-name-without = Introduce un nombre de carpeta sin «/».

manage-jmap-only-jmap-folders-are-moved-this = Solo las carpetas JMAP y de Tuta se mueven de esta forma.

manage-jmap-a-folder-cant-go-inside-itself = Una carpeta no puede ir dentro de sí misma.

manage-jmap-you-may-not-make-folders-inside = No puedes crear carpetas dentro de «{ $folder }».

manage-jmap-only-jmap-folders-are-subscribed-to = Solo las carpetas IMAP y JMAP se suscriben de esta forma.

manage-jmap-only-jmap-folders-are-listed-this = Solo las carpetas IMAP y JMAP se listan de esta forma.

manage-jmap-this-jmap-server-has-no-server = Este servidor JMAP no tiene filtros de servidor, solo una respuesta de ausencia.

manage-jmap-this-jmap-server-doesnt-offer-server = Este servidor JMAP no ofrece filtros de servidor (JMAP for Sieve Scripts).

# src/manage/large.rs

manage-large-invalid-download-folder = Carpeta de descarga no válida

manage-large-this-message-is-larger-than-picacho = Este mensaje es más grande de lo que Picacho descarga completo.

manage-large-message-no-longer-exists-on-the = El mensaje ya no existe en el servidor

manage-large-this-attachment-is-larger-than-picacho = Este adjunto es más grande de lo que descarga Picacho (1 GB).

manage-large-invalid-imap-section = Sección IMAP no válida

manage-large-the-message-no-longer-exists-on = El mensaje ya no existe en el servidor

manage-large-this-attachment-is-too-large = Este adjunto es demasiado grande.

manage-large-the-attachments-encoding-is-damaged = La codificación del adjunto está dañada

# src/manage/local_ai/mod.rs

manage-local-ai-the-downloaded-model-isnt-the-published = El modelo descargado no es el publicado, así que no se instaló.

manage-local-ai-the-isnt-published-yet-and-isnt = { $model } aún no está publicado y { $path } no existe para instalarlo desde ahí (entrénalo con models/{ $id }/train.py)

manage-local-ai-isnt-installed = { $label } no está instalado.

manage-local-ai-the-model-has-no-threshold = El modelo no tiene umbral

manage-local-ai-couldnt-delete = No se pudo eliminar { $path }

manage-local-ai-couldnt-delete-2 = No se pudo eliminar { $dir }

manage-local-ai-the-model-wont-load = { $model } no se carga: el archivo no es un modelo que Picacho ejecute. Elimínalo y vuelve a descargarlo.

# src/manage/local_ai/replies.rs

manage-local-ai-replies-the-reply-model-has-outputs-but = El modelo de respuestas tiene { $classes } salidas, pero se esperan { $count } respuestas

manage-local-ai-categories-the-model-has-outputs-but = El modelo de categorías de la bandeja de entrada tiene { $classes } salidas, pero se esperan { $count } categorías

# src/manage/local_ai/runtime.rs

manage-local-ai-runtime-couldnt-read = No se pudo leer { $path }

manage-local-ai-runtime-not-a-picacho-model = No es un modelo de Picacho

manage-local-ai-runtime-the-models-dimensions-are-out-of = Las dimensiones del modelo están fuera de rango

manage-local-ai-runtime-the-model-file-is-incomplete = El archivo del modelo está incompleto

manage-local-ai-runtime-the-model-has-invalid-weights = El modelo tiene pesos no válidos

manage-local-ai-runtime-not-a-picacho-tagger-model = No es un modelo etiquetador de Picacho

# src/manage/model.rs

manage-model-enter-a-valid-email-address = Introduce una dirección de correo válida.

manage-model-enter-a-name-without-line-breaks = Introduce un nombre sin saltos de línea.

manage-model-enter-a-valid-reply-to-address = Introduce una dirección de respuesta válida.

manage-model-enter-valid-automatic-cc-addresses = Introduce hasta 20 direcciones de Cc automático válidas, separadas por comas.

manage-model-enter-valid-automatic-bcc-addresses = Introduce hasta 20 direcciones de Cco automático válidas, separadas por comas.

manage-model-enter-a-valid-outgoing-server-hostname = Introduce un nombre de host válido para el servidor de salida.

manage-model-ports-must-be-between-1-and = Los puertos deben estar entre 1 y 65535.

manage-model-enter-a-sign-in-name-without = Introduce un nombre de inicio de sesión sin saltos de línea.

manage-model-enter-valid-incoming-and-smtp-server = Introduce nombres de host válidos para los servidores de entrada y SMTP.

manage-model-browser-sign-in-isnt-set-up = El inicio de sesión en el navegador no está configurado para { $label } en esta versión.

manage-model-oauth-is-available-for-pinal-mail = OAuth está disponible para Pinal Mail, Gmail, Outlook, servidores JMAP y servidores IMAP, POP3 y Exchange con el inicio de sesión de una organización.

manage-model-single-sign-on-needs-browser-sign = El inicio de sesión único necesita el inicio de sesión en el navegador.

manage-model-the-gmail-api-and-microsoft-graph = La API de Gmail y Microsoft Graph son para cuentas de Gmail y Outlook con inicio de sesión en el navegador.

manage-model-single-sign-on-is-for-imap = El inicio de sesión único es para cuentas IMAP, POP3 y Exchange Server.

manage-model-enter-the-exchange-server-to-sign-in = Introduce el servidor Exchange para iniciar sesión con tu organización: el inicio de sesión es para ese servidor.

manage-model-choose-kerberos-or-single-sign-on = Elige Kerberos o el inicio de sesión único, no ambos.

manage-model-enter-the-sign-in-services-address = Introduce la dirección del servicio de inicio de sesión (su URL de emisor).

manage-model-the-sign-in-services-address-must = La dirección del servicio de inicio de sesión debe empezar por https://.

manage-model-the-sign-in-scopes-cant-contain = Los ámbitos de inicio de sesión no pueden contener saltos de línea.

manage-model-starttls-is-only-used-for-imap = STARTTLS solo se usa para IMAP y POP3.

manage-model-the-sign-in-name-cant-contain = El nombre de inicio de sesión no puede contener saltos de línea.

manage-model-kerberos-sign-in-is-for-imap = El inicio de sesión con Kerberos es para cuentas IMAP y POP3.

manage-model-kerberos-sign-in-isnt-available-on = El inicio de sesión con Kerberos no está disponible en teléfonos y tabletas.

manage-model-basic-sign-in-is-for-exchange = El inicio de sesión básico es para cuentas de Exchange que inician sesión con contraseña.

manage-model-other = Otro

manage-model-api-token = Token de API

manage-model-app-password = contraseña de aplicación

manage-model-app-password-2 = Contraseña de aplicación

manage-model-app-specific-password = Contraseña específica de app

manage-model-bridge-password = Contraseña de Bridge

manage-model-proton-password = Contraseña de Proton

manage-model-password = Contraseña

manage-model-this-copy-of-picacho-was-built = Esta copia de Picacho se compiló sin inicio de sesión de Google, así que una contraseña de aplicación es la única forma de conectar Gmail.

manage-model-this-copy-of-picacho-was-built-2 = Esta copia de Picacho se compiló sin inicio de sesión de Microsoft, así que una contraseña de aplicación es la única forma de conectar Outlook.

manage-model-turn-on-2-step-verification-in = Activa la verificación en dos pasos en tu cuenta de Google, crea una contraseña de aplicación y pégala aquí. Los espacios se ignoran.

manage-model-icloud-needs-an-app-specific-password = iCloud necesita una contraseña específica de app, creada en tu cuenta de Apple.

manage-model-picacho-talks-to-fastmail-over-jmap = Picacho se comunica con Fastmail por JMAP. Crea un token de API con acceso al correo (y al envío y los filtros, para usarlos aquí) y pégalo aquí.

manage-model-turn-on-imap-in-zoho-mail = Activa IMAP en los ajustes de Zoho Mail y crea una contraseña de aplicación.

manage-model-open-proton-mail-bridge-choose-your = Abre Proton Mail Bridge, elige tu cuenta y copia su contraseña del buzón. Bridge debe estar en marcha, con su certificado de confianza.

manage-model-picacho-signs-in-to-proton-directly = Picacho inicia sesión en Proton directamente; no hace falta Proton Mail Bridge. El correo se descifra en este dispositivo con tus claves, que nunca salen de él.

manage-model-turn-on-two-step-verification-in = Activa la verificación en dos pasos en tu cuenta de Microsoft, crea una contraseña de aplicación y pégala aquí. Las cuentas profesionales y educativas solo pueden usar una si su administrador lo permite.

manage-model-inbox = Bandeja de entrada

manage-model-starred = Destacados

manage-model-sent = Enviados

manage-model-drafts = Borradores

manage-model-archive = Archivo

manage-model-spam = Spam

manage-model-trash = Papelera

manage-model-folder = Carpeta

manage-model-all-mail = Todo el correo

# src/manage/openpgp.rs

manage-openpgp-the-openpgp-keyring-couldnt-be-read = No se pudo leer el llavero OpenPGP.

manage-openpgp-paste-or-choose-an-armored-openpgp = Pega o elige una clave OpenPGP con armadura ASCII.

manage-openpgp-that-secret-key-couldnt-be-read = No se pudo leer esa clave secreta.

manage-openpgp-that-keys-signatures-dont-check-out = Las firmas de esa clave no se verifican.

manage-openpgp-that-public-key-couldnt-be-read = No se pudo leer esa clave pública.

manage-openpgp-no-openpgp-keys-were-found-keys = No se encontraron claves OpenPGP. Las claves empiezan por -----BEGIN PGP PUBLIC KEY BLOCK----- o -----BEGIN PGP PRIVATE KEY BLOCK-----.

manage-openpgp-no-usable-key-for-was-found = No se encontró ninguna clave utilizable para { $email }.

manage-openpgp-paste-the-whole-fingerprint = Pega la huella completa ({ $count } caracteres); un ID de clave corto se puede falsificar.

manage-openpgp-that-fingerprint-doesnt-match-this-key = Esa huella no coincide con esta clave. No uses la clave hasta saber por qué: puede que no sea suya.

manage-openpgp-this-key-has-a-passphrase-enter = Esta clave tiene una frase de contraseña. Introdúcela para importar la clave.

manage-openpgp-the-passphrase-is-wrong = La frase de contraseña es incorrecta.

manage-openpgp-the-key-couldnt-be-unlocked = No se pudo desbloquear la clave.

manage-openpgp-a-subkey-couldnt-be-unlocked = No se pudo desbloquear una subclave.

manage-openpgp-theres-no-openpgp-key-of-yours = No tienes ninguna clave OpenPGP para { $from }. Importa una en Ajustes → Cifrado o desactiva Firmar.

manage-openpgp-v5-keys-dont-sign = Solo GnuPG podría comprobar una firma hecha con tu clave de versión 5. Desactiva Firmar o usa otra clave.

manage-openpgp-v5-keys-arent-changed = Picacho no puede cambiar claves de versión 5. Usa GnuPG.

manage-openpgp-v5-keys-arent-published = Las claves de versión 5 no se publican: pocas aplicaciones aparte de GnuPG las leen.

manage-openpgp-key-version-unsupported = Picacho no puede leer claves de versión { $version }.

manage-openpgp-key-algorithm-unsupported = Picacho no puede usar esta clave: no admite { $algorithm }.

manage-openpgp-your-key-doesnt-sign = Tu clave OpenPGP { $key } no sirve para firmar. Crea o importa otra en Ajustes → Cifrado o desactiva Firmar.

manage-openpgp-theres-no-openpgp-key-for-import = No hay ninguna clave OpenPGP para { $addresses }. Importa la suya en Ajustes → Cifrado o desactiva Cifrar.

manage-openpgp-cant-be-encrypted = Esto no se puede cifrar: { $reasons }.

manage-openpgp-your-key-cant-be-encrypted-to = No se puede cifrar para tu propia clave OpenPGP de { $email }, así que no podrías leer la copia de Enviados. Renuévala o crea otra en Ajustes → Cifrado, o desactiva Cifrar.

manage-openpgp-inline-pgp-sends-plain-text-only = PGP en línea solo envía texto sin formato. Desactiva el formato o cambia a PGP/MIME.

manage-openpgp-enter-the-address-the-key-is = Introduce la dirección para la que es la clave.

manage-openpgp-the-key-couldnt-be-made = No se pudo crear la clave.

manage-openpgp-this-isnt-an-autocrypt-setup-message = Esto no es un mensaje de configuración de Autocrypt.

manage-openpgp-enter-the-setup-codes-36-digits = Introduce los 36 dígitos del código de configuración.

manage-openpgp-the-setup-message-cant-be-read = No se puede leer el mensaje de configuración.

manage-openpgp-that-setup-code-doesnt-open-it = Ese código de configuración no lo abre.

manage-openpgp-warning-the-sender-inside-the-message = Advertencia: el remitente dentro del mensaje ({ $protected }) no es el remitente que se muestra ({ $outer }), y ninguna firma lo demuestra

manage-openpgp-not-signed = Sin firmar

manage-openpgp-files-not-signed = Advertencia: la firma no cubre estos archivos, que cualquiera podría haber añadido: { $files }

manage-openpgp-files-not-encrypted = Advertencia: estos archivos no se cifraron con el mensaje, y cualquiera podría haberlos añadido: { $files }

manage-openpgp-an-unnamed-file = un archivo sin nombre

manage-openpgp-signed-by = Firmado por { $who }

manage-openpgp-signed-by-who-isnt-the-sender = Firmado por { $who }, que no es el remitente que se muestra

manage-openpgp-signed-by-unconfirmed-key = Firmado por { $who }, con una clave que solo llegó en su correo y no se ha comprobado

manage-openpgp-signed-by-a-key-you-havent = Firmado con una clave que no has importado

manage-openpgp-the-signature-doesnt-match-the-message = La firma no coincide: puede que el mensaje se haya modificado

# src/manage/openpgp/keys.rs

manage-openpgp-keys-the-revocation-couldnt-be-made = No se pudo crear la revocación.

manage-openpgp-keys-a-self-signature-on-the-key = No se puede leer una autofirma de la clave.

manage-openpgp-keys-choose-a-time-between-a-second = Elige un momento entre un segundo y 136 años después de la creación de la clave.

manage-openpgp-keys-the-key-couldnt-be-re-signed = No se pudo volver a firmar la clave.

manage-openpgp-keys-this-key-has-no-self-signature = Esta clave no tiene autofirma en la que fijar su caducidad.

manage-openpgp-keys-that-isnt-one-of-your-keys = Esa no es una de tus claves.

# src/manage/organize.rs

manage-organize-from = De

manage-organize-to-or-cc = Para o Cc

manage-organize-subject = Asunto

manage-organize-anywhere = En cualquier parte

manage-organize-mark-as-read = Marcar como leído

manage-organize-star = Destacar

manage-organize-archive = Archivar

manage-organize-move-to-spam = Mover a spam

manage-organize-move-to-trash = Mover a la papelera

manage-organize-move-to = Mover a «{ $folder }»

manage-organize-label = Etiquetar «{ $label }»

# src/manage/parcels/mod.rs

manage-parcels-order = Pedido { $order }

manage-parcels-ordered = Pedido

manage-parcels-shipped = Enviado

manage-parcels-in-transit = En tránsito

manage-parcels-out-for-delivery = En reparto

manage-parcels-ready-for-pickup = Listo para recoger

manage-parcels-delivered = Entregado

manage-parcels-delayed-or-a-problem = Retrasado o con algún problema

manage-parcels-returned = Devuelto

manage-parcels-cancelled = Cancelado

# src/manage/parcels/summary.rs

manage-parcels-summary-probably-delivered = Probablemente entregado

# src/manage/proton.rs

manage-proton-the-proton-account-its-aliases-come = La cuenta de Proton de la que vienen estos alias ya no está en Picacho.

manage-proton-choose-one-of-the-accounts-folders = Elige una de las carpetas de la cuenta.

manage-proton-the-folder-no-longer-exists-at = La carpeta «{ $name }» ya no existe en Proton.

manage-proton-enter-your-proton-password = Introduce tu contraseña de Proton.

manage-proton-sign-in-cancelled = Inicio de sesión cancelado.

manage-proton-this-sign-in-has-ended-start = Este inicio de sesión ha terminado. Vuelve a empezar con tu contraseña.

manage-proton-that-proton-account-doesnt-have-sign = Esa cuenta de Proton no tiene { $email }. Inicia sesión en la cuenta a la que pertenece.

manage-proton-is-already-added = { $email } ya está añadida.

manage-proton-this-message-isnt-from-proton = Este mensaje no es de Proton.

manage-proton-message-exceeds-the-download-limit = El mensaje supera el límite de descarga.

manage-proton-proton-doesnt-move-mail-to = Proton no mueve correo a { $label }.

manage-proton-a-draft-at-proton-is-too = Un borrador de Proton es demasiado grande para abrirlo aquí.

manage-proton-add-at-least-one-recipient = Añade al menos un destinatario.

# src/manage/remote_search.rs

manage-remote-search-pop3-servers-cant-search-only-mail = Los servidores POP3 no pueden buscar; solo se busca en el correo de este dispositivo.

manage-remote-search-drafts-are-searched-on-this-computer = Los borradores se buscan en este dispositivo.

manage-remote-search-type-something-to-search-for = Escribe algo que buscar.

# src/manage/smime.rs

manage-smime-the-s-mime-certificates-couldnt-be = No se pudieron leer los certificados S/MIME.

manage-smime-that-isnt-a-pkcs-12-file = No es un archivo PKCS#12 (.p12 o .pfx).

manage-smime-the-password-is-wrong-or-the = La contraseña es incorrecta o el archivo está dañado.

manage-smime-the-file-has-no-certificate = El archivo no contiene ningún certificado.

manage-smime-the-file-has-no-private-key = El archivo no contiene ninguna clave privada.

manage-smime-the-files-key-doesnt-belong-to = La clave del archivo no corresponde a su certificado.

manage-smime-the-certificate-names-no-email-address = El certificado no indica ninguna dirección de correo.

manage-smime-that-isnt-a-certificate-pem-crt = No es un certificado (.pem, .crt o .cer).

manage-smime-theres-no-s-mime-certificate-of = No tienes ningún certificado S/MIME para { $from }. Importa uno en Ajustes → Cifrado o desactiva Firmar.

manage-smime-theres-no-s-mime-certificate-for = No hay ningún certificado S/MIME para { $addresses }. Primero tienen que enviarte correo firmado, o puedes importar el suyo en Ajustes → Cifrado.

manage-smime-the-message-couldnt-be-encrypted-with = No se pudo cifrar el mensaje con S/MIME.

manage-smime-a-revocation-lists-path-cant-be = No se puede leer la ruta de una lista de revocación: { $file }

manage-smime-isnt-a-revocation-list-pem = { $file } no es una lista de revocación (PEM).

manage-smime-the-signers-certificate-names-no-address = El certificado del firmante no indica ninguna dirección.

manage-smime-not-signed = Sin firmar

manage-smime-signed-by-s-mime = Firmado por { $who } (S/MIME)

manage-smime-signed-by-s-mime-with-a = Firmado por { $who } (S/MIME), con un certificado que no avala ninguna autoridad de confianza

manage-smime-signed-by-s-mime-weak-key = Firmado por { $who } (S/MIME), con una clave demasiado corta para fiarse de ella

manage-smime-signed-by-s-mime-on-behalf = Firmado por { $who } (S/MIME), que lo envió en nombre del remitente mostrado

manage-smime-signed-by-s-mime-on-behalf-untrusted = Firmado por { $who } (S/MIME), que lo envió en nombre del remitente mostrado, con un certificado que no avala ninguna autoridad de confianza

manage-smime-signed-by-s-mime-who-isnt = Firmado por { $who } (S/MIME), que no es el remitente que se muestra

manage-smime-signed-by-s-mime-whose-certificate = Firmado por { $who } (S/MIME), cuyo certificado se ha revocado

manage-smime-signed-with-s-mime-by-a = Firmado con S/MIME, con un certificado que el mensaje no incluye: no se pudo comprobar

manage-smime-the-s-mime-signature-doesnt-match = La firma S/MIME no coincide: puede que el mensaje se haya modificado

manage-smime-an-unknown-signer = un firmante desconocido

# src/manage/smime/revocation.rs

manage-smime-revocation-isnt-a-valid-address = { $url } no es una dirección válida.

manage-smime-revocation-revocation-is-fetched-over-http-only = La revocación solo se obtiene por HTTP, no por { $scheme }.

manage-smime-revocation-names-no-server = { $url } no indica ningún servidor.

manage-smime-revocation-is-on-a-local-network = { $url } está en una red local.

manage-smime-revocation-the-revocation-servers-answer-is-too = La respuesta del servidor de revocación es demasiado grande.

manage-smime-revocation-answered = { $url } respondió { $status }.

manage-smime-revocation-couldnt-fetch = No se pudo obtener { $url }.

manage-smime-revocation-couldnt-ask = No se pudo consultar { $url }.

manage-smime-revocation-the-revocation-servers-answer-isnt-a = La respuesta del servidor de revocación no es una lista de revocación.

manage-smime-revocation-its-certificate-names-no-revocation-list = Su certificado no indica ninguna lista de revocación.

manage-smime-revocation-its-revocation-list-hasnt-been-fetched = Aún no se ha obtenido su lista de revocación.

manage-smime-revocation-no-revocation-list-could-be-fetched = No se pudo obtener ninguna lista de revocación.

manage-smime-revocation-gave-a-list-its-issuer-didnt = { $url } devolvió una lista que su emisor no firmó, o una desactualizada.

manage-smime-revocation-list-doesnt-apply = { $url } devolvió una lista que no cubre este certificado: { $why }

manage-smime-revocation-list-unreadable = no se pudo leer

manage-smime-revocation-list-indirect = se emite en nombre de otra autoridad

manage-smime-revocation-list-delta = solo enumera los cambios desde otra lista

manage-smime-revocation-list-unsupported = tiene un límite que Picacho no entiende

manage-smime-revocation-list-for-other-certificates = es para otros certificados

manage-smime-revocation-list-only-some-reasons = { $url } devolvió una lista de certificados revocados solo por algunos motivos, que no incluye este.

manage-smime-revocation-list-after-it-ended = { $url } devolvió una lista posterior al fin del certificado, que puede no incluirlo.

manage-smime-revocation-the-request-couldnt-be-made = no se pudo hacer la solicitud

manage-smime-revocation-the-answer-isnt-an-ocsp-response = la respuesta no es una respuesta OCSP

manage-smime-revocation-the-responder-couldnt-answer = el respondedor no pudo responder

manage-smime-revocation-the-answer-is-incomplete = la respuesta está incompleta

manage-smime-revocation-the-answer-isnt-signed-by-the = la respuesta no está firmada por el emisor del certificado

manage-smime-revocation-the-answer-isnt-about-this-certificate = la respuesta no trata de este certificado

manage-smime-revocation-the-answer-is-out-of-date = la respuesta está desactualizada

manage-smime-revocation-answer-after-it-ended = el certificado ha terminado y la respuesta no llega tan atrás

manage-smime-revocation-the-responder-doesnt-know-this-certificate = el respondedor no conoce este certificado

# src/manage/follow_up.rs

manage-follow-up-in-a-day = Dentro de un día

manage-follow-up-in-days = { $count ->
        [one] Dentro de { $count } día
       *[other] Dentro de { $count } días
    }

manage-follow-up-in-a-week = Dentro de una semana

manage-follow-up-in-two-weeks = Dentro de dos semanas

manage-follow-up-tomorrow = Mañana

manage-follow-up-no-message-id = Este mensaje no tiene Message-ID, así que no se pueden reconocer las respuestas.

manage-follow-up-another-account = El mensaje pertenece a otra cuenta

manage-follow-up-choose-a-time-in-the-future = Elige una hora futura.

manage-follow-up-already-replied = { $sender } ya respondió.

manage-follow-up-not-noted = No se definió ningún recordatorio: { $error }

# src/manage/snooze.rs

manage-snooze-snoozing-needs-mail-kept-on-the = Para posponer, el correo debe guardarse en el servidor.

manage-snooze-choose-a-time-in-the-future = Elige una hora futura.

manage-snooze-choose-messages-to-snooze = Elige los mensajes que quieres posponer.

manage-snooze-message-belongs-to-another-account = El mensaje pertenece a otra cuenta

manage-snooze-this-message-has-no-message-id = Este mensaje no tiene Message-ID, así que no se podría volver a encontrar para recuperarlo.

manage-snooze-proton-didnt-keep-the-new-folder = Proton no conservó la carpeta nueva.

manage-snooze-the-server-didnt-keep-the-new = El servidor no conservó la carpeta nueva.

manage-snooze-create-the-folder = crear la carpeta «{ $label }»

manage-snooze-move-snoozed-mail-back = devolver el correo pospuesto

# src/manage/status.rs

manage-status-waiting-for-your-browser = Esperando a tu navegador…

manage-status-signed-in-finishing-up = Sesión iniciada. Terminando…

manage-status-connecting-to-your-mailbox = Conectando con tu buzón…

manage-status-finish-protons-check-in-the-window = Termina la comprobación de Proton en la ventana que se abrió…

manage-status-cannot-access-saved-credentials = No se puede leer el inicio de sesión guardado

manage-status-sign-in-needs-attention = El inicio de sesión necesita atención

manage-status-proton-didnt-register-this-device-for = Proton no registró este dispositivo para las notificaciones push

manage-status-checking-mail = Buscando correo

manage-status-downloading-messages = Descargando mensajes

manage-status-opening-a-message = Abriendo un mensaje

manage-status-updating-messages = Actualizando mensajes

manage-status-sending-mail = Enviando correo

manage-status-push-notifications = Notificaciones push

manage-status-this-mailbox-gets-no-new-mail = Este buzón no recibe notificaciones de correo nuevo hasta que Proton acepte este dispositivo: con las notificaciones push activadas, las búsquedas de correo nuevo no lo anuncian. Elige Reintentar o desactiva las notificaciones push para que las búsquedas vuelvan a anunciar el correo nuevo.

manage-status-your-draft-has-been-kept-check = Tu borrador se conserva. Comprueba tu inicio de sesión, los destinatarios y el servidor de salida, y vuelve a enviarlo.

manage-status-the-server-is-limiting-how-much = El servidor está limitando cuánto puede descargar esta cuenta, como hace Gmail tras un uso intenso. Las comprobaciones y descargas se pausan y se reanudan solas; el correo de aquí y abrir mensajes siguen funcionando.

manage-status-allow-picacho-to-access-your-system = Permite que Picacho use el llavero del sistema y elige Reintentar. Si falta el inicio de sesión guardado, vuelve a iniciar sesión. Las comprobaciones están en pausa para este buzón.

manage-status-the-server-could-not-accept-your = El servidor rechazó tu inicio de sesión. Vuelve a iniciar sesión o actualiza tu contraseña de aplicación. Las comprobaciones están en pausa para este buzón.

manage-status-check-your-connection-and-server-settings = Comprueba tu conexión y los ajustes del servidor y vuelve a intentarlo. El correo de aquí se puede seguir leyendo, y las comprobaciones siguen el calendario de este buzón.

manage-status-todays-background-download-allowance = Se agotó la cuota de descarga en segundo plano de hoy para esta cuenta; se reanuda a las { $local }

manage-status-the-server-is-limiting-this-account = El servidor está limitando esta cuenta; la sincronización en segundo plano se reanuda a las { $local }

# src/manage/store.rs

manage-store-couldnt-copy-the-local-database = No se pudo copiar la base de datos local

manage-store-couldnt-replace-the-local-database = No se pudo sustituir la base de datos local

manage-store-couldnt-open-the-local-database-again = No se pudo volver a abrir la base de datos local

manage-sealed-files-couldnt-encrypt-a-file = No se pudo cifrar un archivo de un borrador.

manage-sealed-files-an-encrypted-file-is-damaged = Un archivo cifrado de un borrador está dañado y no se puede leer.

manage-sealed-files-this-file-is-encrypted-with-a-key = El archivo de este borrador está cifrado con la clave de la base de datos local, que ya no está aquí.

manage-sealed-files-some-files-couldnt-follow = { $count ->
        [one] Un archivo de borrador no se pudo convertir
       *[other] { $count } archivos de borrador no se pudieron convertir
    } para seguir el cifrado de la base de datos local. Picacho conserva la clave que necesitan y lo volverá a intentar.

manage-sealed-files-couldnt-keep-track = No se pudo llevar el control de la conversión de los archivos de los borradores

manage-store-the-server-did-not-supply-a = El servidor no proporcionó un UIDVALIDITY válido

manage-store-invalid-mailbox-snapshot = Instantánea del buzón no válida

manage-store-couldnt-compact-the-mail-cache = No se pudo compactar la caché de correo

manage-store-invalid-mailbox-update = Actualización del buzón no válida

manage-store-couldnt-save-this-setting = No se pudo guardar este ajuste: { $why }

manage-store-couldnt-save-this-setting-the-cache = No se pudo guardar este ajuste: la caché siguió ocupada

manage-store-a-saved-message-source-is-damaged = Un código fuente de mensaje guardado está dañado

manage-store-a-saved-message-source-is-damaged-2 = Un código fuente de mensaje guardado está dañado: al descomprimirse supera los { $limit } bytes

manage-store-cannot-access-the-system-keychain = No se puede acceder al llavero del sistema

manage-store-cannot-access-the-system-keychain-2 = No se puede acceder al llavero del sistema: { $error }

manage-store-the-keychain-entry-is-missing-locked = Falta la entrada del llavero, está bloqueada o se denegó el acceso

manage-store-saved-credentials-could-not-be-read = No se pudo leer el inicio de sesión guardado

manage-store-a-part-of-a-keychain-entry = Falta una parte de una entrada del llavero

manage-store-the-keychain-entry-is-locked-or = La entrada del llavero está bloqueada o se denegó el acceso

manage-store-could-not-securely-save-to-the = No se pudo guardar en el llavero del sistema

manage-store-could-not-remove-a-keychain-entry = No se pudo quitar una entrada del llavero

manage-store-could-not-securely-save-credentials-to = No se pudo guardar el inicio de sesión en el llavero del sistema

# src/manage/subscriptions.rs

manage-subscriptions-the-senders-request-to-unsubscribe-couldnt = No se pudo verificar la solicitud del remitente para cancelar la suscripción.

manage-subscriptions-the-senders-unsubscribe-address-isnt-valid = La dirección para cancelar la suscripción del remitente no es válida.

manage-subscriptions-the-senders-unsubscribe-address-is-on = La dirección para cancelar la suscripción del remitente está en una red local.

manage-subscriptions-the-senders-redirect-had-no-address = La redirección del remitente no tenía dirección.

manage-subscriptions-the-sender-redirected-the-request-to = El remitente redirigió la solicitud a una dirección que no es HTTPS.

manage-subscriptions-the-sender-redirected-the-request-to-2 = El remitente redirigió la solicitud a una dirección de una red local.

manage-subscriptions-the-sender-refused-the-request = El remitente rechazó la solicitud ({ $status }).

manage-subscriptions-the-sender-redirected-the-request-too = El remitente redirigió la solicitud demasiadas veces.

# src/manage/summarize/mod.rs

manage-summarize-turn-on-first = Activa primero los resúmenes.

manage-summarize-stopped = Se detuvo el resumen.

manage-summarize-unavailable = Nada en este dispositivo resume correo en tu idioma.

manage-summarize-download-first = Descarga primero el modelo de resúmenes (Ajustes → IA local → Resúmenes).

manage-summarize-empty = { $service } no escribió nada para este correo.

# src/manage/summarize/system.rs

manage-summarize-system-failed = { $service } no pudo resumir este correo.

manage-summarize-system-refused = { $service } se negó a resumir este correo.

manage-summarize-too-long = Este correo es demasiado largo para { $service }.

manage-summarize-system-language = { $service } no escribe en tu idioma.

manage-summarize-system-unavailable = { $service } aún no está listo. Vuelve a intentarlo más tarde.

manage-summarize-system-busy = { $service } está ocupado. Vuelve a intentarlo en un momento.

# src/manage/undo.rs

manage-undo-only-moves-of-this-accounts-mail = Solo se pueden deshacer los movimientos del correo de esta cuenta.

manage-undo-move-messages-back = devolver los mensajes

# src/manage/vault.rs

manage-vault-couldnt-move-the-unreadable-database-aside = No se pudo apartar la base de datos ilegible

manage-vault-couldnt-read-the-local-database = No se pudo leer la base de datos local

manage-vault-couldnt-read-which-keychain-entry-has = No se pudo leer qué entrada del llavero tiene la clave de la base de datos

manage-vault-picachos-local-database-is-encrypted-and = La base de datos local de Picacho está cifrada y el llavero del sistema no dio su clave. Desbloquea el llavero o permite que Picacho lo use, y vuelve a intentarlo.

manage-vault-couldnt-save-the-database-key-in = No se pudo guardar la clave de la base de datos en el llavero del sistema

manage-vault-the-system-keychain-didnt-keep-the = El llavero del sistema no conservó la clave de la base de datos, así que la base de datos no se cifró.

manage-vault-picachos-local-database-is-encrypted-but = La base de datos local de Picacho está cifrada, pero su clave no está en el llavero del sistema. Si se restableció el llavero, o esta carpeta vino de otro ordenador o cuenta, la base de datos no se puede leer.

manage-vault-picachos-local-database-couldnt-be-decrypted = No se pudo descifrar la base de datos local de Picacho con la clave del llavero del sistema.

# src/manage/watch.rs

manage-watch-protons-events-failed = Fallaron los eventos de Proton

manage-watch-jmaps-events-failed = Fallaron los eventos de JMAP

manage-watch-idle-failed = Falló IDLE

# src/manage/widgets.rs

manage-widgets-details-hidden = Detalles ocultos

manage-widgets-account-number = Cuenta { $number }

manage-widgets-workspace-number = Espacio de trabajo { $number }

manage-widgets-event = Evento

manage-widgets-package = Paquete

manage-widgets-refund = Reembolso

manage-widgets-purchase = Compra

manage-widgets-trip = Viaje

manage-widgets-no-title = (Sin título)

manage-widgets-picacho-open-to-sign-in = Picacho: ábrelo para iniciar sesión

manage-widgets-picacho-all-caught-up = Picacho: todo al día

manage-widgets-picacho-unread-messages = Picacho: { $count ->
        [one] { $count } mensaje sin leer
       *[other] { $count } mensajes sin leer
    }

manage-widgets-unknown = (Desconocido)

manage-widgets-no-subject = (Sin asunto)

manage-widgets-upcoming = Próximamente:

manage-widgets-workspace = Espacio de trabajo: { $name }

# src/manage/gmail.rs y src/manage/graph.rs.

manage-gmail-this-message-isnt-from-this-gmail = Este mensaje no es de esta cuenta.

manage-gmail-gmail-doesnt-move-mail-to = Aquí no se puede mover correo a { $label }.

manage-gmail-a-draft-at-gmail-is-too-large = Un borrador del servidor es demasiado grande para abrirlo aquí.

manage-connection-this-isnt-available-for-accounts = Esto no está disponible para las cuentas de { $service } que usan la API propia de { $service } en lugar de IMAP.

manage-api-filters-cant-do-this = Los filtros de { $service } no pueden hacer esto: { $what }.

manage-calendar-exchange-always-sends-invitations = Exchange siempre envía por sí mismo las invitaciones de los eventos con invitados.

manage-calendar-not-an-exchange-calendar = No es un calendario de Exchange.

manage-calendar-only-accounts-that-use-microsoft = Aquí solo las cuentas de Outlook que usan Microsoft Graph guardan calendarios de Exchange.

manage-contacts-only-accounts-that-use-microsoft = Aquí solo las cuentas de Outlook que usan Microsoft Graph guardan contactos de Exchange.

manage-contacts-exchange-contacts-have-one-address-book = Aquí los contactos de Exchange se guardan en una sola libreta de direcciones.

manage-contacts-contacts = Contactos

manage-contacts-on-this-computer = En este ordenador

manage-backend-it-went-as-inline-pgp = Salió como PGP en línea, con cada archivo protegido por separado: Microsoft 365 no acepta correo firmado o cifrado tan grande en una sola pieza.

manage-model-the-exchange-address-must-start-with = La dirección de Exchange (EWS) debe empezar por https://.

manage-calendar-only-exchange-accounts = Aquí solo las cuentas de Exchange guardan calendarios y contactos de esta forma.

manage-calendar-not-a-google-calendar = Ese no es uno de tus calendarios de Google.

manage-calendar-not-a-proton-calendar = Ese no es uno de tus calendarios de Proton.

manage-calendar-only-google-accounts = Aquí solo las cuentas de Google con sesión iniciada con Google guardan calendarios y contactos de esta forma.

manage-calendar-only-proton-accounts = Aquí solo las cuentas de Proton con sesión iniciada sin Bridge guardan calendarios y contactos de esta forma.

manage-calendar-proton-calendar-doesnt-send-invitations = Los servidores de Proton no envían invitaciones: Picacho las envía por correo desde la dirección del calendario, como hacen las propias aplicaciones de Proton.

manage-calendar-proton-keeps-the-series-answer = Tu calendario de Proton no tiene esta repetición; el organizador tiene la respuesta que enviaste.

manage-calendar-subscribed-calendars-are-read-only = Un calendario suscrito es de solo lectura: sus eventos son de quien lo publica.

manage-calendar-this-calendar-cant-say-when-people = Este calendario no puede indicar cuándo está ocupada la gente.

manage-calendar-this-calendar-is-no-longer-on = Este calendario ya no está; vuelve a leer tus calendarios.

manage-pim-sources-couldnt-read = No se pudo leer { $source }

manage-organize-text = Texto

manage-organize-header = Cabecera

manage-organize-mailing-list = Lista de correo

manage-organize-size-kb = Tamaño (KB)

manage-organize-attachments = Adjuntos

manage-organize-category = Categoría

manage-organize-op-contains = contiene

manage-organize-op-is = es

manage-organize-op-starts-with = empieza por

manage-organize-op-ends-with = termina en

manage-organize-op-matches-pattern = coincide con el patrón

manage-organize-op-over = es mayor que

manage-organize-op-under = es menor que

manage-organize-condition = { $field } { $op } «{ $value }»

manage-organize-condition-not = { $field } no { $op } «{ $value }»

manage-organize-has-attachments = Tiene adjuntos

manage-organize-has-no-attachments = No tiene adjuntos

manage-organize-and = y

manage-organize-or = o

manage-organize-rule = Cuando { $conditions } → { $actions }

manage-organize-dont-notify = No notificar

manage-organize-each-condition-needs-a-value = Escribe lo que busca la condición

manage-organize-name-the-header = Indica la cabecera que mira la condición, como X-Mailer

manage-organize-enter-a-size-in-kilobytes = Introduce un tamaño en kilobytes, como 500

manage-organize-choose-a-category = Elige una categoría

manage-organize-the-pattern-isnt-valid = El patrón no es una expresión regular válida

manage-organize-name-the-folder-or-label = Escribe el nombre de la carpeta o la etiqueta

manage-organize-add-a-condition = Añade una condición a la regla

manage-organize-add-an-action = Añade una acción a la regla

manage-organize-a-rule-moves-mail-once = Una regla solo puede mover el correo a un sitio

manage-organize-forward-to = Reenviar a { $to }

manage-organize-redirect-to = Redirigir a { $to }

manage-organize-auto-reply = Responder con «{ $template }»

manage-organize-copy-to = Copiar a «{ $folder }»

manage-organize-delete-forever = Eliminar definitivamente

manage-organize-play-sound = Reproducir «{ $sound }»

manage-organize-run-command = Ejecutar «{ $command }»

manage-organize-choose-a-template = Elige la plantilla con la que responder

manage-organize-commands-arent-run-here = Las reglas no pueden ejecutar comandos en este dispositivo

manage-organize-the-command-isnt-valid = El comando no está completo: revisa las comillas

manage-organize-run-extension = Enviar a la extensión «{ $extension }»

manage-organize-choose-an-extension = Elige la extensión a la que enviarlo

manage-organize-type-valid-addresses = Escribe las direcciones a las que enviar, separadas por comas

manage-organize-too-many-addresses = Una regla envía a 10 direcciones como máximo

manage-organize-not-after-sending = Tras enviar, una regla no puede responder, usar Spam o No notificar, ni mirar las categorías

manage-organize-rule-sent = Tras enviar, cuando { $conditions } → { $actions }

manage-composing-image-size-actual = Tamaño real

manage-composing-image-size-large = Grande (2048 px)

manage-composing-image-size-medium = Mediano (1280 px)

manage-composing-image-size-small = Pequeño (640 px)

manage-merge-too-many-rows = La hoja de cálculo tiene más de { $max } filas.

manage-merge-the-file-is-empty = El archivo está vacío.

manage-merge-no-rows-below-the-headings = El archivo no tiene filas bajo sus encabezados.

manage-merge-too-large = El archivo es demasiado grande para una combinación de correspondencia.

manage-outgoing-cloud-couldnt-share = No se pudo compartir { $name } como enlace

manage-outgoing-cloud-full = El almacenamiento en la nube está lleno.

manage-outgoing-cloud-no-link = El almacenamiento en la nube no dio ningún enlace al archivo.

manage-outgoing-cloud-not-set-up = El almacenamiento en la nube no está configurado.

manage-outgoing-cloud-server-answered = El almacenamiento en la nube respondió con el error { $status }.

manage-outgoing-cloud-sign-in-failed = El almacenamiento en la nube no aceptó el nombre de usuario y la contraseña.

manage-outgoing-cloud-the-address-isnt-valid = La dirección del almacenamiento en la nube no es válida.

manage-backend-shared-as-links = { $count ->
        [one] { $names } se compartió como enlace.
       *[other] { $names } se compartieron como enlaces.
    }

manage-outgoing-cloud-server-said = El almacenamiento en la nube dijo: { $message }

manage-outgoing-cloud-sign-in-again = El almacenamiento no aceptó el inicio de sesión de la cuenta: vuelve a conectarlo en Ajustes → Redacción → Adjuntos grandes.

manage-outgoing-cloud-account-gone = Se quitó la cuenta a cuyo almacenamiento van los adjuntos grandes. Elige otra en Ajustes → Redacción.

manage-outgoing-cloud-not-this-account = Esta cuenta no puede compartir archivos de esa forma.

manage-merge-interrupted = Picacho se detuvo mientras se enviaba; puede que no haya salido

manage-system-search-isnt-allowed = El correo no puede ir a la búsqueda del sistema mientras está oculto fuera de Picacho o la base de datos local está cifrada.

manage-system-search-stopped = La incorporación de correo a la búsqueda del sistema se detuvo inesperadamente. Se volverá a intentar en breve.

manage-system-search-no-subject = (Sin asunto)

manage-system-search-no-folder = No hay ninguna carpeta para los archivos de Windows Search.

manage-system-search-windows-search-off = Windows Search no se está ejecutando en este ordenador, así que aún no se pueden encontrar estos mensajes desde él. Activa el servicio Windows Search o añade «{ $path }» en Opciones de indización.

manage-system-search-windows-search-denied = Windows Search no dejó que Picacho añadiera su carpeta. Añade «{ $path }» en Opciones de indización.

manage-system-search-windows-search-failed = Windows Search no pudo añadir la carpeta de Picacho ({ $e }). Añade «{ $path }» en Opciones de indización.

manage-system-search-couldnt-make-folder = No se pudo crear la carpeta «{ $path }»

manage-system-search-couldnt-remove-folder = No se pudo quitar la carpeta «{ $path }»

manage-system-search-spotlight-unavailable = Spotlight no está disponible para Picacho aquí. Abre Picacho desde su paquete de aplicación.

manage-system-search-spotlight-said = Spotlight dijo: { $e }

manage-system-search-spotlight-didnt-answer = Spotlight no respondió.

manage-system-search-android-said = La búsqueda de Android dijo: { $e }

manage-system-search-android-didnt-answer = La búsqueda de Android no respondió.

manage-system-search-android-full = { $count ->
        [one] La búsqueda de Android no tenía espacio para 1 mensaje. Se conserva el correo más reciente.
       *[other] La búsqueda de Android no tenía espacio para { $count } mensajes. Se conserva el correo más reciente.
    }

manage-system-search-from-on = { $from } · { $date }

manage-system-search-no-session-bus = La búsqueda del escritorio no puede llegar a Picacho: { $e }

manage-connection-this-folder-is-kept-on = Esta carpeta se guarda en otro servidor ({ $host }).
manage-jmap-push-no-such-account = No existe esa cuenta JMAP para push.

manage-unified-push-description = Correo nuevo en Picacho
manage-extras-this-server-keeps-no-folder-notes = Este servidor no guarda notas de carpetas.
manage-extras-this-server-doesnt-run-filters-for = Este servidor no ejecuta filtros para carpetas.
manage-extras-this-server-cant-keep-searches = Este servidor no puede guardar búsquedas.
manage-extras-this-server-cant-send-decoded-parts = Este servidor no puede enviar partes decodificadas por dirección.
manage-extras-relayed-mail-goes-to-an-imap = El correo retransmitido va a la bandeja de entrada de una cuenta IMAP.
manage-calendar-only-caldav-servers-keep-working-hours = Aquí solo los servidores de calendario CalDAV guardan horarios laborales.
manage-calendar-this-calendar-isnt-shared-from-here = Este calendario no se comparte desde aquí: solo se comparten tus propios calendarios CalDAV, JMAP, de Google, de Microsoft 365 y de Exchange.
manage-calendar-not-someone-to-share-with = Eso no es alguien con quien compartir.
manage-contacts-these-address-books-arent-shared-from-here = Estas libretas de direcciones no se comparten desde aquí: solo se comparten las de CardDAV, JMAP, Exchange y Google Workspace.
manage-contacts-microsoft-365-doesnt-share-address-books = Microsoft 365 no permite que las aplicaciones compartan libretas de direcciones; compártelas en Outlook.
manage-pim-sharing-thats-too-long-to-search-for = Eso es demasiado largo para buscarlo.
# Google Workspace's delegates read and change all of the contacts.
manage-pim-sharing-google-delegates-contacts-whole = Google comparte los contactos solo para lectura y escritura: un delegado los lee y cambia todos.
manage-pim-sharing-not-an-exchange-address-book = Esa no es una de las libretas de direcciones del buzón.

manage-contacts-a-directory-is-read-only = Un directorio es de solo lectura: sus libretas de direcciones no se pueden crear, renombrar ni eliminar aquí.

manage-contacts-directory = Directorio

manage-contacts-no-directory-is-set-up = No hay ningún directorio configurado para estos contactos.

manage-redirect-type-valid-addresses = Escribe las direcciones a las que redirigir, separadas por comas

manage-redirect-isnt-a-valid-address = «{ $address }» no es una dirección válida

manage-redirect-too-many-addresses = Un mensaje se puede redirigir a { $count } direcciones como máximo

manage-redirect-not-a-message = No se pudo leer el código fuente de este mensaje, así que no se puede redirigir

manage-redirect-cant-redirect-a-draft = Un borrador no se puede redirigir: ábrelo y envíalo

manage-offline-the-folder-got-new-mail = Llegó correo a { $folder } después de eliminarla sin conexión, así que no se eliminó

manage-offline-too-many-changes-are-waiting = Hay demasiados cambios hechos sin conexión esperando una conexión: conéctate para enviarlos primero

manage-offline-making-the-folder = Crear la carpeta { $folder }

manage-offline-renaming-the-folder = Cambiar el nombre de la carpeta { $folder } a { $name }

manage-offline-moving-the-folder = Mover la carpeta { $folder }

manage-offline-subscribing-to-the-folder = { $subscribed ->
        [yes] Suscribirse a la carpeta { $folder }
       *[other] Cancelar la suscripción a la carpeta { $folder }
    }

manage-offline-deleting-the-folder = Eliminar la carpeta { $folder }

manage-offline-deleting-messages = { $count ->
        [one] Eliminar un mensaje para siempre
       *[other] Eliminar { $count } mensajes para siempre
    }

manage-offline-saving-the-filters = Guardar los filtros

manage-offline-saving = { $kind ->
        [task] Guardar la tarea { $title }
        [event] Guardar el evento { $title }
       *[other] Guardar el contacto { $title }
    }

manage-offline-deleting = { $kind ->
        [task] Eliminar la tarea { $title }
        [event] Eliminar el evento { $title }
       *[other] Eliminar el contacto { $title }
    }

manage-offline-couldnt = { $what } (hecho sin conexión) no funcionó: { $error }

manage-offline-a-change-made-offline-wasnt-made = Un cambio hecho sin conexión no se hizo

manage-offline-this-change-isnt-for-this-account = Este cambio no se puede hacer aquí

manage-offline-the-server-is-another-now = se hizo para otro servidor distinto del configurado ahora

manage-cloud-file-changed = El archivo cambió mientras se subía.

manage-cloud-clock-wrong = El almacenamiento rechazó la solicitud porque el reloj de este dispositivo no está en hora.

manage-cloud-too-many-requests = El almacenamiento está recibiendo demasiadas solicitudes; inténtalo de nuevo en unos minutos.

manage-cloud-s3-needs-bucket = Escribe el nombre del bucket.

manage-cloud-s3-bucket-isnt-valid = El nombre del bucket no es válido.

manage-cloud-s3-region-isnt-valid = La región no es válida: son letras, dígitos y guiones, como eu-west-1.

manage-cloud-s3-key-refused = El almacenamiento no aceptó el ID de clave de acceso y la clave secreta.

manage-cloud-s3-access-denied = La clave de acceso no tiene permiso para guardar archivos en este bucket.

manage-cloud-s3-no-bucket = Ahí no hay ningún bucket llamado { $bucket }.

manage-cloud-s3-wrong-region = El bucket está en otra región: indica su región en Ajustes → Redacción.

manage-cloud-s3-wrong-region-named = El bucket está en la región { $region }: indícala en Ajustes → Redacción.

manage-cloud-s3-no-upload = El almacenamiento no aceptó la subida de un archivo grande.

manage-cloud-dropbox-no-token = Dropbox no dio acceso a Picacho.

manage-cloud-dropbox-connect-again = Dropbox ya no da acceso a Picacho: conéctalo de nuevo en Ajustes → Redacción → Adjuntos grandes.

manage-cloud-icloud-only-on-apple = iCloud Drive solo se puede usar en un Mac, iPhone o iPad.

manage-cloud-icloud-not-available-ios = iCloud Drive no está disponible: inicia sesión en iCloud y activa iCloud Drive en Ajustes.

manage-cloud-icloud-not-entitled = Esta compilación de Picacho no está firmada con su contenedor de iCloud, así que no puede usar iCloud Drive.

manage-cloud-icloud-not-available = iCloud Drive no está disponible: inicia sesión en iCloud y activa iCloud Drive en Ajustes del Sistema.

manage-cloud-icloud-upload-failed = iCloud no pudo subir el archivo: { $reason }

manage-cloud-icloud-upload-slow = iCloud está tardando demasiado en subir el archivo.

manage-cloud-icloud-no-link = iCloud no creó un enlace al archivo: { $reason }

manage-cloud-proton-drive-upload-failed = Proton Drive no aceptó el archivo

# src/manage/vault_keys.rs: the database key wrapped by security keys.

manage-vault-keys-the-local-database-is-locked-with = La base de datos local de Picacho está bloqueada con una llave de seguridad. Conecta una configurada para ella y tócala.

manage-vault-keys-the-keychain-kept-its-copy = El llavero del sistema conservó su copia de la clave de la base de datos, así que aún no la protege solo la llave de seguridad. Inténtalo de nuevo.

manage-vault-keys-the-file-is-damaged = El archivo con la clave de la base de datos protegida por tus llaves de seguridad (mail.sqlite3.securitykeys) está dañado.

manage-vault-keys-at-most = Se pueden configurar como máximo { $most } llaves de seguridad.

manage-vault-keys-already-set-up = Esta llave de seguridad ya está configurada.

manage-vault-keys-couldnt-wrap = No se pudo cifrar la clave de la base de datos con la llave de seguridad.

manage-vault-keys-didnt-unwrap = Esta llave de seguridad no dio el secreto que dio al configurarla (¿se restableció, o se le añadió o quitó el PIN?). Usa otra llave configurada para Picacho.

manage-vault-keys-couldnt-read = No se pudo leer qué llaves de seguridad guardan la clave de la base de datos.

manage-vault-keys-couldnt-save = No se pudo guardar la clave de la base de datos protegida por la llave de seguridad.

manage-vault-keys-couldnt-remove = No se pudo quitar la clave de la base de datos protegida por tus llaves de seguridad.

manage-vault-keys-encrypt-first = Cifra primero la base de datos local.

manage-vault-keys-changed-meanwhile = Las llaves de seguridad cambiaron mientras se configuraba esta. Inténtalo de nuevo.

manage-outgoing-cloud-not-allowed = Tu organización no permite este almacenamiento en la nube.

manage-delegation-send-as-denied = { $account } no puede enviar como { $mailbox }. Pide a su administrador el permiso Enviar como en ese buzón, o elige Enviar en nombre de para él en Ajustes si es lo que se concedió.

manage-delegation-on-behalf-denied = { $account } no puede enviar en nombre de { $mailbox }. Pide a su administrador el permiso Enviar en nombre de en ese buzón, o elige Enviar como para él en Ajustes si es lo que se concedió.

manage-delegation-send-as-caption = Buzón compartido · enviado como él a través de { $email }

manage-delegation-on-behalf-caption = Delegado · { $name } en nombre de él

manage-delegation-on-behalf-line = { $name } en nombre de { $mailbox }

manage-headless-drafts-couldnt-attach = No se pudo adjuntar «{ $name }» al borrador.

manage-compose-assist-strayed = { $service } escribió algo distinto de lo que se pidió. Inténtalo de nuevo.

manage-delegation-copy-not-allowed = La copia de este mensaje está en tus propios Enviados: Microsoft aún no ha permitido que Picacho guarde copias en los de { $mailbox }. Guarda esa dirección de nuevo en Ajustes para permitirlo.

manage-delegation-copy-unreachable = La copia de este mensaje está en tus propios Enviados: tu cuenta no puede abrir los Enviados de { $mailbox }. Su administrador puede darte acceso a ese buzón.
manage-activesync-not-offered = Exchange ActiveSync no puede hacer esto.
manage-activesync-cant-hold = Exchange ActiveSync no puede retener un mensaje para enviarlo más tarde.

manage-delegation-copy-access-declined = Microsoft no dio a Picacho acceso para enviar desde buzones compartidos, así que las copias no pueden guardarse en sus propios Enviados.

manage-delegation-no-shared-list = Solo las cuentas de Exchange pueden listar los buzones compartidos que puedes abrir.

manage-subaddress-refused = El servidor de salida no quiso enviar desde la dirección con + { $address }.

manage-calendar-proton-first-list = Tareas
manage-calendar-proton-tasks-waiting = Los cambios de tareas hechos aquí aún no han llegado a Proton Drive. Vuelve a intentarlo cuando se pueda conectar.
manage-calendar-proton-tasks-turned-off = Primero activa Tareas para esta cuenta de Proton en Ajustes → Calendario.
manage-calendar-proton-task-too-large = La tarea es demasiado grande para guardarla en Proton Drive.

manage-dav-server-policy = Tu organización no permite que las apps se conecten a Picacho.
manage-dav-server-security-keys = No disponible mientras la base de datos solo se abra con una llave de seguridad.
manage-dav-server-port = Elige un puerto entre 1024 y 65535.
manage-dav-server-no-such-collection = Ese calendario o libreta de direcciones no se sirve.
manage-dav-server-app-name = Pon un nombre a la app (una línea, 64 caracteres como máximo).
manage-dav-server-off = Primero activa la conexión de apps.
manage-dav-server-too-many-apps = Picacho da contraseñas a 32 apps como máximo. Revoca una primero.
manage-dav-server-wrong-kind = Esa no es un elemento que acepte esta colección.
manage-dav-server-read-only = Esta app solo puede leer.
manage-dav-server-uid-elsewhere = Ya hay un elemento con este UID con otro nombre.
manage-dav-server-locked = Picacho está bloqueado. Desbloquéalo para que las apps se conecten.
manage-dav-server-port-taken = Las apps no pueden conectarse: no se pudo usar el puerto ({ $error }). Elige otro abajo.
manage-dav-server-no-such-app = Esa app se revocó.
manage-dav-server-not-made = No se encontró el nuevo calendario o libreta de direcciones después de crearlo.
manage-android-bridge-off = Primero activa mostrar en las apps de este teléfono.
manage-android-bridge-wrong-app = Esa app no puede mostrar esta colección.
manage-android-bridge-on-this-phone = En este teléfono
manage-android-bridge-policy = Tu organización no lo permite.
manage-ios-bridge-off = Primero activa mostrar en las apps de este iPhone.
manage-ios-bridge-unavailable = iOS no lo permite ahora.
manage-pim-move-wrong-kind = Elige una colección del mismo tipo.
manage-pim-move-read-only = Esa colección es de solo lectura.

manage-model-tuta-password = Contraseña de Tuta
manage-model-picacho-signs-in-to-tuta = Picacho inicia sesión en Tuta directamente. El correo se descifra en este dispositivo.
manage-backend-sign-in-to-tuta-with-its = Inicia sesión en Tuta con sus propios pasos.
manage-tuta-the-folder-no-longer-exists-at = La carpeta «{ $name }» ya no existe en Tuta.
manage-tuta-enter-your-tuta-password = Introduce tu contraseña de Tuta.
manage-tuta-that-tuta-account-doesnt-have = Esa cuenta de Tuta no tiene { $email }. Inicia sesión en la cuenta a la que pertenece.
manage-tuta-this-message-isnt-from-tuta = Este mensaje no es de Tuta.

manage-reply-file-unreadable = No se pudo leer { $name }.
manage-tuta-tuta-doesnt-move-mail-to = Tuta no mueve correo a { $label }.
manage-tuta-a-draft-at-tuta-is-too = Un borrador de Tuta es demasiado grande para abrirlo aquí.

manage-calendar-tuta-doesnt-send-invitations = Los servidores de Tuta no envían invitaciones: Picacho las envía desde tu dirección de Tuta.
manage-calendar-not-a-tuta-calendar = Ese no es un calendario de Tuta.
manage-contacts-only-tuta-accounts = Solo las cuentas de Tuta guardan aquí calendarios y contactos de esta forma.

manage-calendar-tuta-shares-to-read-or-change = Tuta comparte calendarios para leerlos o cambiarlos, no solo la disponibilidad.
manage-mail-move-stopped = Detenido.
manage-mail-move-already-running = Este traslado ya está en marcha.
manage-mail-move-account-gone = Se eliminó una de las cuentas de este traslado.
manage-mail-move-source-unsupported = No se puede mover correo desde este tipo de cuenta.
manage-mail-move-destination-keeps-nothing = Esta cuenta guarda el correo en este dispositivo, no en un servidor.
manage-mail-move-originals-stay = { $service } puede omitir partes de un mensaje, así que los originales no se pueden quitar. Copia el correo en su lugar.
manage-mail-move-no-folders = Elige al menos una carpeta.
manage-mail-move-under-way = Hay un traslado sin terminar desde esta cuenta. Reanúdalo u olvídalo primero.
manage-mail-move-nothing-kept = No hay ningún traslado que reanudar.
manage-mail-move-filters-unsupported = Una de estas cuentas no tiene filtros en el servidor.
manage-mail-move-filters-by-hand = Los filtros de la nueva cuenta están escritos a mano. Añade allí estas reglas tú mismo.
manage-mail-move-filters-other-app = La nueva cuenta usa los filtros de otra app. Primero hazte cargo de ellos en sus ajustes de Filtros.
manage-mail-move-filters-failed = Filtros: { $error }

manage-backend-subscribe = cambiar la suscripción a «{ $label }»

manage-calendar-only-a-jmap-calendar-server = Solo un servidor de calendario JMAP guarda direcciones para invitaciones.

manage-calendar-edits-this-is-the-only-place-its-in = Es el único lugar donde está. Elimínalo en su lugar.

manage-calendar-edits-that-address-book-is-no-longer-here = Esa libreta de direcciones ya no está aquí. Vuelve a leer tus contactos.

manage-calendar-edits-that-calendar-cant-take-tasks = Ese calendario no admite tareas.

manage-calendar-edits-this-contact-is-no-longer-here = Este contacto ya no está aquí.

manage-calendar-edits-this-note-is-no-longer-here = Esta nota ya no está aquí.

manage-calendar-edits-this-server-cant-show-one-contact = Este servidor no puede mostrar un contacto en varias libretas de direcciones.

manage-calendar-edits-this-cant-be-copied-here = Esto no se puede copiar hasta que se guarde en su servidor.

manage-imip-no-task = Este mensaje no tiene ninguna tarea.

manage-imip-task-cancelled = Esta tarea se canceló.

manage-imip-task-not-in-list = Esta tarea no está en tu lista de tareas.
manage-imip-task-not-yours = No organizas esta tarea.

manage-imip-answer-sent-task-not-changed = Se envió la respuesta, pero no se cambió la lista de tareas: { $error }

manage-imip-no-note = Este mensaje no tiene ninguna nota.

manage-imip-note-cancelled = Esta nota se retiró.

manage-imip-note-not-kept = Esta nota no está en tus notas.

manage-imip-no-free-busy = Este mensaje no pide horas libres y ocupadas.

manage-imip-free-busy-not-from-asker = Esta solicitud es de { $from }, no de { $email }, así que no se envió ningún horario.

manage-calendar-tuta-was-updated = { $event } fue actualizado por su organizador.

manage-detach-tuta-copy-not-filed-yet = Tuta aún está añadiendo la copia sin adjuntos, así que se conservó el original. Elimínalo cuando aparezca la copia.

manage-mailbox-acl-jmap-shares-with-people = Este servidor comparte carpetas con personas de su directorio, no con todo el mundo ni quitando permisos.

manage-mailbox-acl-no-one-by-that-name = Nadie en el directorio del servidor se llama «{ $name }».

manage-mailbox-acl-more-than-one-by-that-name = Más de una persona se llama «{ $name }». Escribe su dirección.

manage-model-the-act-as-name-cant-contain = El nombre con el que actuar es demasiado largo o tiene caracteres de control.

manage-contacts-tuta-list-unnamed = Lista sin nombre

manage-contacts-tuta-shares-lists = Tuta comparte listas de contactos, no tus contactos. Comparte una lista de contactos en su lugar.

manage-backend-links-need-password = Los enlaces necesitan la contraseña de enlaces de tu Tuta Drive. Envíala a los destinatarios por otro medio.

manage-extras-this-server-cant-convert = Este servidor no puede convertir adjuntos.

manage-extras-not-an-imap-link = Esto no es un enlace a una parte en un servidor IMAP.

manage-extras-this-server-cant-revoke-links = Este servidor no puede revocar enlaces a tu correo.

manage-extras-this-server-doesnt-let-limits-be-set = Este servidor no permite fijar límites de almacenamiento.

manage-extras-relayed-mail-waits = { $count ->
        [one] { $count } mensaje retransmitido se guarda aquí hasta que tu bandeja de entrada lo reciba
       *[other] { $count } mensajes retransmitidos se guardan aquí hasta que tu bandeja de entrada los reciba
    }

manage-cloud-tuta-link-password-missing = Los enlaces de Tuta Drive necesitan contraseña, pero no hay ninguna guardada. Vuelve a definirla en Ajustes → Redacción → Adjuntos grandes.

manage-cloud-tuta-links-not-tuta-drive = Los adjuntos grandes no se comparten desde Tuta Drive.

manage-calendar-drive-tasks-only = Las tareas en Drive son para los calendarios de una cuenta de Proton o Tuta.

manage-calendar-tuta-tasks-waiting = Los cambios de tareas hechos aquí aún no han llegado a Tuta Drive. Inténtalo de nuevo cuando se pueda acceder.

manage-calendar-tuta-tasks-turned-off = Primero activa Tareas para esta cuenta de Tuta en Ajustes → Calendario.

manage-calendar-tuta-task-too-large = La tarea es demasiado grande para guardarla en Tuta Drive.

manage-dav-server-full = Picacho no guarda más de estos para apps. Quita algunos primero.

manage-dav-server-no-color = Las libretas de direcciones no tienen color.

manage-dav-server-no-calendars = Esta app no ve ningún calendario.

manage-dav-server-no-such-item = Ese elemento ya no está.

manage-dav-server-cant-bind = Ese elemento tampoco puede estar en esta colección.

manage-dav-server-sharing-off = Esta app no puede compartir colecciones. Activa compartir entre apps en Ajustes → Apps conectadas.

manage-tuta-filters-not = una prueba que no coincide

manage-tuta-filters-long-value = un valor de más de 1000 caracteres

manage-tuta-filters-header = un encabezado sin nombre

manage-calendar-tuta-birthdays = Cumpleaños

manage-calendar-birthdays-read-only = Los cumpleaños vienen de tus contactos. Cámbialos allí.

manage-calendar-proton-shares-to-read-or-change = Proton comparte calendarios para ver o para cambiar, no solo libre/ocupado.

manage-calendar-proton-invited = { $email } (invitado)

manage-calendar-tuta-invited = { $email } (invitado)

manage-calendar-tuta-invitation-gone = Esa invitación ya no está en Tuta.

manage-calendar-proton-declined = { $email } (rechazó)

manage-calendar-no-public-links = Solo tus propios calendarios de Proton tienen enlaces públicos.

manage-jmap-only-imap-accounts-move-to-jmap = Solo las cuentas IMAP pasan a JMAP.

manage-jmap-kerberos-accounts-stay-on-imap = Una cuenta con inicio de sesión mediante Kerberos se queda en IMAP.

manage-jmap-changes-made-offline-wait-for-the-imap-server = Los cambios hechos sin conexión aún esperan al servidor IMAP. Inténtalo de nuevo cuando se hayan enviado.

manage-jmap-the-imap-server-names-no-jmap-server = El servidor IMAP no indica ningún servidor JMAP para este buzón.

manage-jmap-the-jmap-server-is-elsewhere = El servidor JMAP que indica, { $host }, no está en el dominio del servidor IMAP, así que no se le enviará tu contraseña. Añádelo como cuenta JMAP si confías en él.

manage-proton-extras-proton-only = Esto solo funciona con cuentas de Proton con sesión iniciada sin Bridge.

manage-proton-extras-no-premium = Tu plan de Proton no incluye un dominio corto para direcciones.

manage-proton-extras-not-eo = Eso no es un enlace a un mensaje de Proton protegido con contraseña.

manage-proton-extras-label-name = Escribe un nombre de etiqueta sin «/».

manage-proton-extras-proton-place = Esta es una de las carpetas propias de Proton. No se puede renombrar ni eliminar.

manage-tuta-not-tuta = Esto solo funciona con cuentas de Tuta.

manage-tuta-domain-lookup-failed = Tuta no pudo consultar { $domain }. Inténtalo más tarde.

manage-tuta-domain-not-found = Tuta no encontró el dominio { $domain }.

manage-tuta-domain-taken = { $domain } ya se usa con otra cuenta de Tuta.

manage-tuta-domain-verify = Añade este registro TXT a { $domain } y luego vuelve a añadirlo: { $record }

manage-proton-kt-audit-failed-title = Key Transparency encontró un problema con tus claves

manage-calendar-delegates-are-a-caldav-servers = Los delegados se definen en un servidor CalDAV.

manage-calendar-too-many-delegators = Muestra primero los calendarios de menos personas.

manage-calendar-delegated-calendar-isnt-yours = Este calendario pertenece a alguien que te nombró su delegado. Solo esa persona puede cambiarlo.

manage-calendar-only-caldav-calendars-are-ordered = Solo se pueden mover los calendarios CalDAV.

manage-calendar-this-calendar-isnt-there-anymore = Este calendario ya no está.

manage-calendar-dav-shared-with-you = { $who } compartió «{ $name }» contigo. Acéptalo en Ajustes → Calendario.

manage-calendar-this-calendar-keeps-no-default-reminders = El servidor de este calendario no guarda recordatorios predeterminados.

manage-memos-the-server-didnt-keep-the-note = El servidor no guardó la nota.

manage-expiry-end-of-today = Al final del día

manage-expiry-end-of-tomorrow = Al final de mañana

manage-expiry-end-of-the-week = Al final de la semana

manage-expiry-in-a-week = En una semana

manage-expiry-in-a-month = En un mes
manage-reactions-not-an-emoji = Una reacción debe ser un solo emoji
