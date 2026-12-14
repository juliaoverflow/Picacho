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

contacts-connecting = Conectando…

contacts-connect = Conectar

contacts-files = Archivos

contacts-vcard-files = Archivos vCard, CSV y LDIF

contacts-files-hint = Importar lee archivos vCard, CSV (de Google, Outlook o Thunderbird) y LDIF.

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
