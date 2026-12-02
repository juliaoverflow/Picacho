forwarding-description = Descripción

forwarding-display-name = Nombre visible

forwarding-the-name-recipients-see-like-jane = El nombre que ven los destinatarios, como Juana Pérez

forwarding-unknown-contact = Contacto desconocido

forwarding-last-written = Último mensaje { $date }

forwarding-received = Recibidos

forwarding-sent = Enviados

forwarding-d-total = { $what } { $recent } ({ $contact_recent_days } d) · { $total }{ $partial ->
        [yes] +
       *[no] {""}
    } en total

forwarding-cancel = Cancelar

forwarding-forwarding = Reenvío

forwarding-add-service = Añadir servicio

forwarding-add-a-service = Añadir un servicio

forwarding-api-key = Clave de API

forwarding-proton-account = Cuenta de Proton

forwarding-proton-pass-extra-password = Contraseña adicional de Proton Pass

forwarding-proton-password = Contraseña de Proton

forwarding-sign-in-to-proton-pass-to-manage = Proton cerró la sesión de Proton Pass. Vuelve a iniciar sesión en Proton Pass para gestionar estos alias.

forwarding-proton-ended-the-pass-session-sign-in = Proton guarda estos alias en Proton Pass, que inicia sesión por su cuenta. Inicia sesión con la contraseña de Proton de la cuenta.

forwarding-sign-in = Iniciar sesión…

forwarding-sign-in-to-proton-pass-again = Iniciar sesión en Proton Pass…

forwarding-signed-in-to-proton-pass = Sesión iniciada en Proton Pass

forwarding-proton-pass-signs-in-on-its-own = Proton Pass, donde Proton guarda estos alias, inicia sesión por su cuenta: Proton no da acceso a él al inicio de sesión del correo. Solo se guarda la sesión de Pass, en el llavero del sistema; la contraseña no.

forwarding-only-if-you-protect-proton-pass = Solo si proteges Proton Pass con una contraseña adicional. Se guarda en el llavero del sistema, como las claves de API.

forwarding-no-proton-account = Ninguna cuenta de Proton de aquí tiene la sesión iniciada directamente, o los alias de cada una ya aparecen. Añade primero una cuenta de Proton (no a través de Proton Mail Bridge).

forwarding-open = Abrir

forwarding-server = Servidor

forwarding-only-for-a-self-hosted-server = Solo para un servidor propio. En blanco usa { $default_server }.

forwarding-connecting = Conectando…
forwarding-loading-proton-addresses = Cargando tus direcciones y alias de Proton…

forwarding-connect = Conectar

forwarding-alias = { $count ->
        [one] { $count } alias
       *[other] { $count } alias
    }

forwarding-to = a { $email }

forwarding-to-any-mailbox = a cualquier buzón

forwarding-more = Más

forwarding-remove-its-aliases-keep-working-picacho = ¿Quitar { $label }? Sus alias siguen funcionando; Picacho deja de gestionarlos.

forwarding-remove = Quitar

forwarding-a-removed-mailbox = un buzón quitado

forwarding-any-mailbox = Cualquier buzón

forwarding-where-the-aliases-mail-arrives-any = Dónde llega el correo de los alias. Cualquier buzón busca en todas las cuentas.

forwarding-send-as-an-alias-by-choosing = Envía como un alias eligiéndolo en De. Sale desde { $mailbox }, que debe ser un buzón verificado en { $label }.

forwarding-only-relays-replies-to-mail-it = { $label } solo transmite respuestas al correo que reenvió; los mensajes nuevos no se pueden enviar como alias.

forwarding-forwards-to = Reenvía a

forwarding-new-alias = Nuevo alias

forwarding-no-mailbox-here-receives-its-aliases = Ningún buzón de aquí recibe aún sus alias; elige uno en Reenvía a.

forwarding-cant-write-as-new-mail-and = { $count ->
        [one] { $aliases } no puede escribir como sí misma
       *[other] { $aliases } no pueden escribir como sí mismas
    }: el correo nuevo y las respuestas salen como un alias, y el alias usado se muestra donde aparecía su dirección, en el correo recibido y enviado.

forwarding-send-only-as-aliases = Enviar solo como alias

forwarding-no-aliases-yet = Aún no hay alias.

forwarding-no-alias-matches = Ningún alias coincide.

forwarding-of-aliases = { $count ->
        [one] { $first }–{ $end } de { $count } alias
       *[other] { $first }–{ $end } de { $count } alias
    }

forwarding-first = « Primera

forwarding-previous = ‹ Anterior

forwarding-page-of = Página { $page } de { $pages } · { $label }

forwarding-next = Siguiente ›

forwarding-last = Última »

forwarding-a-prefix = un prefijo ({ $to_lowercase })

forwarding-a-random-prefix = un prefijo aleatorio

forwarding-creates = Crea { $prefix }{ $suffix }

forwarding-creates-with = Crea { $random } con { $suffix }

forwarding-creates-with-this-domain-only-takes = Crea { $random } con { $suffix }. Este dominio solo admite alias aleatorios.

forwarding-loading-domains = Cargando dominios…

forwarding-default-domain = Dominio predeterminado

forwarding-wont-make-more-aliases-on-this = { $label } no creará más alias con este plan.

forwarding-couldnt-list-domains-new-aliases-use = No se pudieron listar los dominios: { $e }. Los alias nuevos usan el dominio predeterminado.

forwarding-try-again = Reintentar

forwarding-new-alias-2 = Nuevo alias

forwarding-forwards-to-2 = Reenvía a { $email }

forwarding-random-prefix = Prefijo aleatorio

forwarding-creating = Creando…

forwarding-create = Crear

forwarding-forward-mail-sent-to-this-alias = Reenviar el correo enviado a este alias

forwarding-off = Desactivado

forwarding-own-account = Cuenta propia

forwarding-save = Guardar

forwarding-delete-mail-sent-to-it-will = ¿Eliminar { $email }? El correo que se le envíe se rechazará.

forwarding-delete = Eliminar

forwarding-reverse-aliases = Alias inversos

forwarding-refresh = Actualizar

forwarding-writing-to-one-of-these-from = Al escribir a uno de estos desde tu buzón se envía como el alias. Aquí aparecen parcialmente ocultos; copia uno para usarlo.

forwarding-loading = Cargando…

forwarding-adding = Añadiendo…

forwarding-add = Añadir

forwarding-delete-the-contact-its-reverse-alias = ¿Eliminar el contacto { $title }? Su alias inverso deja de funcionar.

forwarding-none-yet-simplelogin-makes-one-for = Aún no hay ninguno. { $label } crea uno para cada persona que escribe a este alias o a la que escribes desde él; añade uno arriba para escribir a alguien nuevo.

forwarding-no-contact-matches = Ningún contacto coincide.

forwarding-of-contacts = { $total_shown ->
        [one] { $first }–{ $end } de { $total_shown } contacto
       *[other] { $first }–{ $end } de { $total_shown } contactos
    }

forwarding-blocked = Bloqueado

forwarding-copy-reverse-alias = Copiar alias inverso

forwarding-copy-reverse-alias-2 = Copiar alias inverso

forwarding-unblock-contact = Desbloquear contacto

forwarding-block-contact = Bloquear contacto

forwarding-delete-contact = Eliminar contacto…

forwarding-contact-deleted = Contacto eliminado

forwarding-enter-the-address-you-want-to = Introduce la dirección a la que quieres escribir.

forwarding-reverse-alias-for-ready-copied = Alias inverso para { $contact } listo · copiado

forwarding-default-recipient = Destinatario predeterminado

forwarding-an-alias-needs-at-least-one = Un alias necesita al menos un buzón.

forwarding-refresh-aliases = Actualizar alias

forwarding-remove-service = Quitar servicio…

forwarding-copy-address = Copiar dirección

forwarding-add-description = Añadir descripción…

forwarding-edit-description = Editar descripción…

forwarding-set-display-name = Establecer nombre visible…

forwarding-edit-display-name = Editar nombre visible…

forwarding-unpin = Desfijar

forwarding-pin = Fijar

forwarding-encrypt-with-pgp = Cifrar con PGP

forwarding-hide-reverse-aliases = Ocultar alias inversos

forwarding-show-reverse-aliases = Mostrar alias inversos

forwarding-show-in-its-mailbox = Mostrar en su buzón

forwarding-show-as-its-own-account = Mostrar como cuenta propia

forwarding-delete-alias = Eliminar alias…

forwarding-delete-address = Eliminar dirección…

forwarding-the-mailbox-you-write-from = el buzón desde el que escribes
