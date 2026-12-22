contacts-contacts = Contactos

contacts-in-your-address-book-the-composer = { $count ->
        [0] No hay direcciones guardadas.
        [one] { $count } dirección guardada.
       *[other] { $count } direcciones guardadas.
    }

contacts-contacts-server-carddav = Servidor de contactos (CardDAV o LDAP)

contacts-signed-in-as-read-read-again = { $how ->
        [account] { $user }, a través de tu cuenta { $email } · Leído { $synced }
        [anonymous] Sin iniciar sesión · Leído { $synced }
        [kerberos] Con Kerberos · Leído { $synced }
        [browser] Sesión iniciada con el navegador · Leído { $synced }
       *[password] { $user } · Leído { $synced }
    }

contacts-reading = Leyendo…

contacts-read-now = Leer ahora

contacts-disconnect = Desconectar

contacts-new-address-book = Nueva libreta de direcciones

contacts-make-address-book = Crear libreta de direcciones

contacts-read-and-edit-your-address-books = Fastmail, iCloud, Nextcloud, Radicale u otro servidor CardDAV, o un directorio LDAP como Active Directory u OpenLDAP.

contacts-server = Servidor

contacts-user-name = Nombre de usuario

contacts-password = Contraseña

contacts-client-id = ID de cliente

contacts-connecting = Conectando…

contacts-connect = Conectar

contacts-files = Archivos

contacts-vcard-files = Archivos vCard, CSV y LDIF

contacts-files-hint = Importar lee archivos vCard (2.1, 3.0 y 4.0), CSV (de Google, Outlook o Thunderbird) y LDIF.

contacts-import = Importar…

contacts-export = Exportar…

contacts-export-csv = Exportar CSV…

contacts-export-ldif = Exportar LDIF…

contacts-remove-those-on-this-computer = Quitar los de este dispositivo

contacts-read-contacts = { $n ->
        [one] Se leyó { $n } contacto
       *[other] Se leyeron { $n } contactos
    }

contacts-import-2 = Importar

contacts-imported-contacts = { $n ->
        [one] Se importó { $n } contacto
       *[other] Se importaron { $n } contactos
    }

contacts-contacts-vcf = Contactos.vcf

contacts-contacts-csv = Contactos.csv

contacts-contacts-ldif = Contactos.ldif

contacts-exported-contacts = { $n ->
        [one] Se exportó { $n } contacto
       *[other] Se exportaron { $n } contactos
    }

contacts-read-contacts-from = { $n ->
        [one] Se leyó { $n } contacto de { $email }
       *[other] Se leyeron { $n } contactos de { $email }
    }

contacts-the-server-has-no-one-else = El servidor no tiene a nadie más con eso.

contacts-found-1-more-on-the-server = Se encontró 1 más en el servidor

contacts-found-more-on-the-server = Se encontraron { $n } más en el servidor

contacts-write-the-new-name-in-the = Escribe primero el nuevo nombre en el campo.

contacts-renamed-the-address-book = Se cambió el nombre de la libreta de direcciones a { $name }

contacts-deleted-the-address-book = Se eliminó la libreta de direcciones

contacts-made-the-address-book = Se creó la libreta de direcciones { $name }

contacts-saved = Se guardó { $name }

contacts-address-books = Libretas de direcciones

contacts-rename-or-delete-the-servers-address = Cambia el nombre de las libretas de direcciones del servidor o elimínalas.

contacts-show = Mostrar

contacts-new-contacts-go-here = { $name } (los contactos nuevos van aquí)

contacts-rename = Cambiar nombre

contacts-delete = Eliminar

contacts-the-server-keeps-mb-of-yours = { $used } MB usados, { $left } MB libres.

contacts-rename-uses-the-name-written-in = Cambiar nombre usa el nombre del campo de arriba.

contacts-new-contact = Contacto nuevo

contacts-edit-contact = Editar contacto

contacts-new-contact-2 = Contacto nuevo

contacts-edit-contact-2 = Editar contacto

contacts-name = Nombre

contacts-email-addresses = Direcciones de correo

contacts-phone-numbers = Números de teléfono

contacts-organization = Organización

contacts-note = Nota

contacts-postal-addresses = Direcciones postales

contacts-birthday = Cumpleaños

contacts-job-title = Cargo

contacts-nicknames = Apodos

contacts-web-and-chat = Web y chat

contacts-anniversary = Aniversario

contacts-members-makes-it-a-group = Miembros (lo convierte en un grupo)

contacts-saved-to-your-contacts-server = Guardado en tu servidor de contactos.

contacts-saved-on-this-computer = Guardado en este dispositivo.

contacts-save = Guardar

contacts-cancel = Cancelar

contacts-no-contacts-yet = Aún no hay contactos.

contacts-no-one-matches = Nadie coincide.

contacts-search-the-server = Buscar en el servidor

contacts-people = Personas

contacts-showing-200-of-type-to-narrow = Se muestran 200 de { $total }. Escribe para acotarlos.

contacts-never = nunca

contacts-more-address-books = Más libretas de direcciones

contacts-add-another-account = Añade los contactos de otra cuenta junto a estos: el proveedor de una cuenta de correo, con la sesión que ya tiene, u otro servidor de contactos.

contacts-add-address-books = Añadir libretas de direcciones

contacts-address-book-removed = Libreta de direcciones quitada

contacts-remove = Quitar

contacts-source-caption = { $kind ->
        [google] Google Contacts · Leído { $synced }
        [proton] Proton Contacts · Leído { $synced }
        [exchange] Exchange · Leído { $synced }
        [jmap] JMAP · Leído { $synced }
        [ldap] Directorio (LDAP) · Leído { $synced }
       *[carddav] CardDAV · Leído { $synced }
    }

contacts-delete-address-book-title = ¿Eliminar la libreta de direcciones?

contacts-delete-address-book-body = «{ $name }» y todos sus contactos se eliminan del servidor. No se puede deshacer.

contacts-delete-contact-title = ¿Eliminar el contacto?

contacts-delete-contact-body = «{ $name }» se elimina de tus contactos. No se puede deshacer.

contacts-server-disconnected = Servidor de contactos desconectado

contacts-imported-removed = Contactos importados quitados

contacts-contact-deleted = Contacto eliminado

## La vista Contactos.

contacts-contacts-settings = Ajustes de contactos

contacts-optional = Opcional

contacts-pronouns = Pronombres

contacts-grammatical-gender = Género gramatical

contacts-gender-placeholder = feminine, masculine, neuter, common… (opcional)

contacts-grammatical-gender-is-one-of = El género gramatical es uno de animate, common, feminine, inanimate, masculine o neuter.

contacts-language = Idioma

contacts-language-placeholder = es, de-CH… (opcional)

contacts-contact-uris = Formularios de contacto

contacts-social-profiles = Perfiles sociales

contacts-birthplace = Lugar de nacimiento

contacts-place-of-death = Lugar de defunción

contacts-date-of-death = Fecha de defunción

contacts-address-book = Libreta de direcciones

contacts-all-address-books = Todas

## Ajustes → Contactos: personas guardadas dos veces.

contacts-duplicates = Duplicados
contacts-duplicates-title = Contactos duplicados
contacts-duplicates-hint = Encuentra personas guardadas más de una vez, por una dirección de correo, un número de teléfono o un nombre completo compartidos, en todas las libretas de direcciones.
contacts-find-duplicates = Buscar duplicados
contacts-no-duplicates = No hay nadie guardado dos veces.
contacts-duplicates-found = { $n ->
        [one] 1 persona está guardada más de una vez. Cada una se combina en la tarjeta que aparece primero.
       *[other] { $n } personas están guardadas más de una vez. Cada una se combina en la tarjeta que aparece primero.
    }
contacts-duplicates-close = Listo
contacts-merge = Combinar
contacts-merge-all = Combinar todos
contacts-merge-all-title = ¿Combinar todos los duplicados?
contacts-merge-all-body = { $n ->
        [one] Las tarjetas de 1 persona pasarán a ser una sola, y las demás se eliminarán.
       *[other] Las tarjetas de cada una de las { $n } personas pasarán a ser una sola, y las demás se eliminarán.
    }
contacts-merged = { $n ->
        [one] Combinado en { $name }
       *[other] Se combinaron { $n } tarjetas en { $name }
    }
contacts-merged-all = { $n ->
        [one] Se combinaron las tarjetas de 1 persona
       *[other] Se combinaron las tarjetas de { $n } personas
    }

contacts-ldap-hint = Para un directorio: ldaps://ldap.example.com/dc=example,dc=com (o ldap://, que usa StartTLS), o ldap:///dc=example,dc=com para encontrar sus servidores en el DNS. Inicia sesión como un DN o usuario@dominio, con Kerberos, o sin ninguno para leerlo sin iniciar sesión.

contacts-ldap-kept-offline = Personas guardadas en este dispositivo

contacts-ldap-kept-offline-hint = Las personas del directorio con dirección, para las sugerencias al escribir. Busca en él a cualquier otra persona.

contacts-ldap-search-only = Solo búsqueda

contacts-ldap-people = { $n }

contacts-ldap-kerberos = Iniciar sesión con Kerberos

contacts-ldap-kerberos-hint = Para un directorio: usa el ticket de Kerberos de este ordenador (kinit o un inicio de sesión en un dominio de Windows) en lugar de una contraseña.

contacts-ldap-live = Consultar al escribir

contacts-ldap-live-hint = Pedir personas al directorio mientras se escriben los destinatarios, además de las guardadas en este dispositivo.

contacts-ldap-live-on = Se consulta el directorio al escribir.

contacts-ldap-live-off = Ya no se consulta el directorio al escribir.

contacts-ldap-signed-in-as = Sesión iniciada como { $who }

contacts-ldap-signed-in-as-no-one = El directorio te trata como usuario anónimo.

contacts-ldap-password = Contraseña del directorio

contacts-ldap-password-hint = La cambia en el directorio, para todo lo que la usa.

contacts-ldap-change-password = Cambiar contraseña

contacts-ldap-current-password = Contraseña actual

contacts-ldap-new-password = Contraseña nueva

contacts-ldap-new-password-again = Contraseña nueva otra vez

contacts-ldap-passwords-differ = Las contraseñas nuevas no coinciden.

contacts-ldap-password-changed = Contraseña cambiada

contacts-ldap-password-not-saved = La contraseña se cambió, pero este dispositivo no pudo guardarla. Anótala: Picacho la olvida al salir. { $error }

contacts-ldap-password-not-saved-for = No se pudo guardar la contraseña nueva para { $directory }, que usa el mismo inicio de sesión. Anótala: Picacho la olvida al salir. { $error }

contacts-ldap-password-chosen = El directorio eligió otra contraseña

contacts-ldap-password-chosen-hint = Esta es ahora tu contraseña. Solo se muestra aquí.

contacts-ldap-password-copy = Copiar

contacts-ldap-password-done = Listo

crm-people = Personas
crm-companies = Empresas
crm-keep-in-touch = Mantener el contacto
crm-keep-in-touch-due = Mantener el contacto · { $count } pendientes
crm-cadence-7 = Cada semana
crm-cadence-14 = Cada 2 semanas
crm-cadence-30 = Cada mes
crm-cadence-90 = Cada 3 meses
crm-cadence-180 = Cada 6 meses
crm-cadence-365 = Cada año
crm-cadence-other = { $days ->
        [one] Cada día
       *[other] Cada { $days } días
    }
crm-off = No
crm-never-written = Aún sin correos
crm-last-written = { $days ->
        [0] Último correo hoy
        [1] Último correo ayer
       *[other] Último correo hace { $days } días
    }
crm-due-today = Toca hoy
crm-overdue = { $days ->
        [one] { $days } día de retraso
       *[other] { $days } días de retraso
    }
crm-due-in = { $days ->
        [one] Dentro de { $days } día
       *[other] Dentro de { $days } días
    }
crm-snooze = Posponer una semana
crm-done = Marcar como en contacto
crm-stop = Dejar de mantener el contacto
crm-keep-in-touch-empty = Nadie todavía. Elige cada cuánto mantener el contacto desde un contacto.
crm-no-companies = Aún no hay empresas. Escribe un dominio para abrir una.
crm-open-domain = Abrir { $domain }
crm-people-count = { $count ->
        [one] { $count } persona
       *[other] { $count } personas
    }
crm-everyone-at = Todos en { $domain }
crm-all-companies = Todas las empresas
crm-conversations = Conversaciones
crm-meetings = Reuniones
crm-company-no-people = Nadie todavía
crm-company-no-mail = Sin correos con ellos
crm-company-no-attachments = Sin adjuntos compartidos
crm-company-no-meetings = Sin reuniones con ellos

contacts-export-vcard21 = Exportar vCard 2.1…

contacts-labels-hint = Empieza una línea con etiquetas para clasificarla: work: …, home: …, cell: …, pref: … para la que se usa primero.

contacts-alt-names = Nombre en otros idiomas

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = Escribe un código de idioma antes del nombre, como en sv: { $text }

contacts-role = Función

contacts-sex = Género

contacts-sex-placeholder = M, F, O, N o U; luego sus palabras (opcional)

contacts-categories = Etiquetas

contacts-category-placeholder = Etiqueta

contacts-langs = Idiomas que habla

contacts-language-invalid = { $text } no es un código de idioma, como en o de-CH.

contacts-tz = Zona horaria

contacts-tz-placeholder = Europe/Stockholm o +01:00 (opcional)

contacts-geo = Posición

contacts-geo-placeholder = 59.33, 18.07 (opcional)

contacts-geo-invalid = Escribe la posición como latitud, longitud.

contacts-keys = Claves y certificados

contacts-key-placeholder = Dónde está su clave: https://…

contacts-key-openpgp = Clave OpenPGP { $id }

contacts-key-smime = Certificado S/MIME { $id }

contacts-key-other = Clave

contacts-key-invalid = { $text } no es una clave guardada aquí ni una dirección.

contacts-cal-uris = Calendarios

contacts-fb-urls = Horas libres y ocupadas

contacts-cal-adr-uris = Adónde van las invitaciones

contacts-address-placeholder = https://…

contacts-invitations-placeholder = nombre@example.com

contacts-address-invalid = { $text } no es una dirección.

contacts-expertise = Especialidades

contacts-expertise-placeholder = expert: química (beginner, average o expert)

contacts-hobbies = Aficiones

contacts-hobby-placeholder = high: vela (high, medium o low)

contacts-interests = Intereses

contacts-interest-placeholder = medium: jazz (high, medium o low)

contacts-directories = Directorios

contacts-logo = Logotipo

contacts-sound = Sonido

contacts-media-placeholder = Su dirección: https://…

contacts-embedded-image = Imagen guardada en la ficha, { $size } KB

contacts-embedded-sound = Sonido guardado en la ficha, { $size } KB

contacts-media-invalid = { $text } no está guardado aquí ni es una dirección.

contacts-pgp = Cifrado mediante Proton

contacts-pgp-encrypt = Cifrar el correo para esta persona

contacts-pgp-sign = Firmar el correo para esta persona

contacts-pgp-scheme = Formato

contacts-pgp-default = Valor predeterminado de Proton

contacts-pgp-always = Siempre

contacts-pgp-never = Nunca

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = En línea

contacts-pgp-pinned = Hay una clave pública fijada para esta persona.

contacts-pgp-pins = Al cifrar se fija la clave pública que Picacho tiene de esta persona.

contacts-pgp-for = Ajustes para

contacts-pgp-all = Todas las direcciones

contacts-pgp-mime-type = Enviar como

contacts-pgp-mime-type-caption = Se usa cuando el correo que le envías no va firmado ni cifrado.

contacts-pgp-plain = Texto sin formato

contacts-pgp-html = HTML

contacts-tuta-shares-lists = Tuta comparte listas de contactos con otros usuarios de Tuta, no tus contactos.

contacts-tuta-list-invitations = Listas de contactos compartidas contigo

contacts-tuta-list-accepted = Lista de contactos añadida.

contacts-write-the-servers-address = Escribe primero la dirección del servidor.

contacts-sign-in-with-browser = Iniciar sesión con el navegador
