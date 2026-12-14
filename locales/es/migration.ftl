manage-backup-exported = Se hizo una copia de seguridad de { $accounts ->
        [one] 1 cuenta
       *[other] { $accounts } cuentas
    } y { $settings ->
        [one] 1 ajuste
       *[other] { $settings } ajustes
    }.
manage-backup-imported = Se restauraron { $accounts ->
        [one] 1 cuenta
       *[other] { $accounts } cuentas
    } y { $settings ->
        [one] 1 ajuste
       *[other] { $settings } ajustes
    }.
manage-backup-with-credentials = { $count ->
        [one] Se incluyó 1 contraseña o clave.
       *[other] Se incluyeron { $count } contraseñas y claves.
    }
manage-backup-accounts-kept = { $count ->
        [one] 1 cuenta ya estaba aquí y se dejó como estaba.
       *[other] { $count } cuentas ya estaban aquí y se dejaron como estaban.
    }
manage-backup-damaged = Esta copia de seguridad está dañada o incompleta.
manage-backup-unsealed-credentials = Esta copia de seguridad guarda contraseñas y claves sin una frase de contraseña que las proteja, algo que Picacho nunca escribe; no se leyó.
manage-backup-credentials-need-passphrase = Una copia de seguridad con contraseñas necesita una frase de contraseña.
manage-backup-passphrase-too-short = La frase de contraseña necesita al menos { $min } caracteres.
manage-backup-couldnt-seal = No se pudo cifrar la copia de seguridad.
manage-backup-too-large = Este archivo es demasiado grande para ser una copia de seguridad de Picacho.
manage-backup-not-one = Esto no es una copia de seguridad de Picacho.
manage-backup-newer-version = Esta copia de seguridad la hizo un Picacho más reciente ({ $version }). Actualiza Picacho para restaurarla.
manage-backup-needs-passphrase = Esta copia de seguridad está cifrada. Escribe su frase de contraseña.
manage-backup-wrong-passphrase = Esa frase de contraseña no abre esta copia de seguridad.

manage-importers-files = Archivos de correo
manage-importers-ost-unsupported = Los archivos sin conexión de Outlook (.ost) no se pueden leer. Exporta el correo a un archivo PST desde Outlook (Archivo › Abrir y exportar › Importar o exportar) e importa ese.
manage-importers-nothing-found = No se encontró correo, cuentas, libretas de direcciones ni calendarios en { $path }.
manage-importers-no-folder = No se pudo crear en el servidor la carpeta para el correo importado.
manage-importers-imported-mail = Se importaron { $count ->
        [one] 1 mensaje
       *[other] { $count } mensajes
    } de { $mailboxes ->
        [one] 1 buzón
       *[other] { $mailboxes } buzones
    }.
manage-importers-skipped = { $count ->
        [one] Se omitió 1 mensaje.
       *[other] Se omitieron { $count } mensajes.
    }
manage-importers-failed = Algunos no se pudieron importar: { $error }
manage-importers-in-local-folders = Están en Carpetas locales, en «{ $folder }».
manage-importers-already = { $count ->
        [one] 1 mensaje ya estaba allí y no se volvió a importar.
       *[other] { $count } mensajes ya estaban allí y no se volvieron a importar.
    }
manage-importers-marked-deleted = { $count ->
        [one] Se conservó 1 mensaje marcado como eliminado en la otra aplicación.
       *[other] Se conservaron { $count } mensajes marcados como eliminados en la otra aplicación.
    }
manage-importers-personal-address-book = Libreta de direcciones personal
manage-importers-collected-addresses = Direcciones recopiladas
manage-importers-apple-full-disk-access = No se pudo leer la carpeta de Apple Mail. Para importar desde ella, concede a Picacho Acceso total al disco en Ajustes del Sistema › Privacidad y seguridad y vuelve a buscar.
manage-importers-on-my-mac = En mi Mac
manage-importers-apple-account = Cuenta { $n }
manage-importers-apple-contacts = Contactos
manage-importers-pst-unreadable = Este archivo no se pudo leer como archivo de datos de Outlook (PST): { $error }
manage-importers-pst-folder-gone = Esa carpeta ya no está en el archivo de datos de Outlook.
manage-importers-archive-unreadable = Este archivo comprimido no se pudo leer: { $error }
manage-importers-archive-encrypted = Este archivo comprimido está cifrado con una contraseña, que Picacho no puede abrir. Descomprímelo primero con la contraseña y elige la carpeta que se cree.
manage-importers-archive-entry-gone = Ese archivo ya no está en el archivo comprimido.
manage-importers-archive-entry-too-large = Un archivo del archivo comprimido es demasiado grande para importarlo.
manage-importers-olm-unreadable = Este archivo no se pudo leer como archivo de Outlook para Mac (.olm): { $error }
manage-importers-olm-on-my-computer = En mi equipo
manage-importers-evolution-on-this-computer = En este equipo
manage-importers-evolution-personal = Personal
manage-importers-evolution-old-address-book = Las libretas de direcciones de Evolution son de una versión anterior a la 3.8, cuyos archivos no se pueden leer. Expórtalas como archivos vCard desde Evolution (Archivo › Guardar libreta de direcciones como vCard) e impórtalas en Contactos.
manage-importers-kmail-local-folders = Carpetas locales
manage-importers-kmail-akonadi = KMail guarda el correo de las cuentas IMAP en la base de datos de Akonadi, que no se lee: vuelve del servidor en cuanto se configura aquí la cuenta.
manage-importers-takeout-gmail = Gmail
manage-importers-takeout-tasks = Tareas
manage-importers-takeout-unreadable = Este buzón de Google Takeout no se pudo leer: { $error }
manage-importers-thunderbird-calendar = Calendario
manage-importers-thunderbird-calendar-old = Este calendario de Thunderbird es de una versión anterior a Thunderbird 3, cuyos calendarios no se pueden leer. Ábrelo antes en un Thunderbird más nuevo, o expórtalo como archivo .ics e impórtalo en el calendario.
manage-importers-thunderbird-keys-unreadable = No se pudieron leer las claves OpenPGP de Thunderbird.
manage-importers-thunderbird-primary-password = Las claves de Thunderbird están protegidas con su contraseña maestra. Escríbela y vuelve a importar las claves.
manage-importers-imported-calendars = Se importaron { $events ->
        [one] 1 evento
       *[other] { $events } eventos
    } y { $tasks ->
        [one] 1 tarea
       *[other] { $tasks } tareas
    }.
manage-importers-calendar-already = { $count ->
        [one] 1 ya estaba en el calendario y se dejó como estaba.
       *[other] { $count } ya estaban en el calendario y se dejaron como estaban.
    }
manage-importers-calendar-left-out = { $count ->
        [one] 1 elemento no se pudo leer y se omitió.
       *[other] { $count } elementos no se pudieron leer y se omitieron.
    }
manage-importers-calendar-failed = { $count ->
        [one] El calendario no aceptó 1 elemento.
       *[other] El calendario no aceptó { $count } elementos.
    }
manage-importers-imported-rules = { $count ->
        [one] Se añadió 1 regla.
       *[other] Se añadieron { $count } reglas.
    }
manage-importers-rules-already = { $count ->
        [one] 1 ya estaba.
       *[other] { $count } ya estaban.
    }
manage-importers-rules-waiting = { $count ->
        [one] 1 es de una cuenta que aún no está configurada: configúrala y vuelve a importar los filtros.
       *[other] { $count } son de cuentas que aún no están configuradas: configúralas y vuelve a importar los filtros.
    }
manage-importers-rules-left-out = { $count ->
        [one] 1 filtro comprueba o hace lo que las reglas no pueden, y se omitió.
       *[other] { $count } filtros comprueban o hacen lo que las reglas no pueden, y se omitieron.
    }

manage-settings-sync-no-account = Esa cuenta ya no está en Picacho.
manage-settings-sync-account-cant = Los ajustes no se pueden guardar en el servidor de { $email }: elige una cuenta que no sea POP3.
manage-settings-sync-choose-account-first = Elige primero la cuenta a través de la que se sincronizan los ajustes.
manage-settings-sync-needs-passphrase = Los ajustes sincronizados están cifrados. Escribe la frase de contraseña de sincronización que pusiste en tu otro ordenador para sincronizarlos aquí.
manage-settings-sync-wrong-passphrase = Los ajustes sincronizados están cifrados con otra frase de contraseña: puede que se haya cambiado en otro ordenador. Escríbela aquí para seguir sincronizando.
manage-settings-sync-damaged = Los ajustes sincronizados del servidor no se pudieron descifrar: se cambiaron allí. No se tomó ni se sobrescribió nada.
manage-settings-sync-passphrase-too-short = La frase de contraseña de sincronización necesita al menos { $min } caracteres.
manage-settings-sync-passphrase-too-long = Esa frase de contraseña de sincronización es demasiado larga.
manage-settings-sync-couldnt-seal = No se pudieron cifrar los ajustes sincronizados.
manage-shared-list-too-long = Lo que Picacho guarda en el servidor es demasiado largo para leerlo.
manage-shared-list-unreadable = No se pudo leer lo que Picacho guarda en el servidor; puede ser de una versión más reciente de Picacho.
manage-shared-remove-old-notes = quitar las notas que ya no necesita

manage-maildir-bad-reference = Un mensaje guardado apunta a un archivo fuera de la carpeta Maildir de Picacho.
manage-maildir-file-missing = Falta el archivo del mensaje { $path }.
manage-maildir-couldnt-write = No se pudo escribir un archivo de mensaje en { $path }.
manage-maildir-not-while-encrypted = El almacenamiento Maildir guarda los mensajes como archivos legibles, así que no está disponible mientras la base de datos está cifrada.

migration-profiles = Perfiles
migration-profiles-caption = Cada perfil tiene sus propias cuentas, ajustes y correo en este ordenador, y se abre como un Picacho independiente. Picacho también se puede iniciar con el nombre de un perfil: picacho --profile Trabajo.
migration-profile-name = Nombre del perfil
migration-profile-made = Se creó el perfil «{ $name }».
migration-profile-opening = Abriendo «{ $name }»…
migration-profile-is-this-one = Este es el perfil abierto ahora. Abre otro perfil para quitar este.
migration-this-profile = { $name } (este)
migration-open = Abrir
migration-save-name = Guardar nombre
migration-add-existing = Añadir una carpeta…
migration-cancel = Cancelar
migration-ask-caption = Muestra el gestor de perfiles antes de abrir Picacho. Iniciar Picacho con -P lo muestra una vez.

migration-backup = Copia de seguridad
migration-backup-caption = Una copia de seguridad contiene tus ajustes, reglas, firmas, contactos y calendarios guardados aquí, y tus cuentas, para que otro ordenador o perfil pueda empezar donde está este. El correo no se incluye: vuelve desde tus servidores.
migration-passphrase = Frase de contraseña
migration-passphrase-caption = Cifra la copia de seguridad. Hace falta para restaurarla, así que guárdala bien.
migration-include-credentials = Incluir contraseñas y claves
migration-include-credentials-caption = Las contraseñas e inicios de sesión de tus cuentas, las claves OpenPGP y S/MIME, y las contraseñas de calendarios y libretas de direcciones, para no tener que volver a iniciar sesión. Necesita una frase de contraseña.
migration-export = Hacer copia…
migration-restore = Restaurar…
migration-restore-from = Restaurar { $name }
migration-restore-caption = Las cuentas que ya están aquí se conservan como están; los ajustes de la copia sustituyen a estos.
migration-restore-settings = Ajustes, reglas y listas
migration-restore-accounts = Cuentas
migration-restore-credentials = Contraseñas y claves
migration-restore-now = Restaurar
migration-working = Trabajando…

migration-other-apps = Importar desde otra aplicación
migration-other-apps-caption = Trae cuentas, correo guardado en este ordenador, libretas de direcciones, calendarios y tareas de Thunderbird, Apple Mail, Outlook (archivos PST), Outlook para Mac (archivos .olm), Evolution y KMail, el correo, los contactos, los calendarios y las tareas de una descarga de Google Takeout, y los filtros de Thunderbird, Evolution y KMail y las claves OpenPGP de Thunderbird. No se cambia nada en la otra aplicación.
migration-scan = Buscar aplicaciones de correo
migration-looking = Buscando…
migration-choose = Elegir una carpeta o un archivo…
migration-nothing-found = No se encontraron perfiles de Thunderbird, Apple Mail, Outlook, Evolution ni KMail. Elige en su lugar una carpeta de perfil, un archivo PST u .olm, una descarga de Google Takeout o archivos de correo desde los que importar.
migration-set-up = Configurar…
migration-account-added = Añadida
migration-mailboxes = Buzones guardados en este ordenador
migration-mailboxes-caption = Cada uno va a la carpeta del mismo nombre en el servidor (Bandeja de entrada, Enviados, Papelera y similares a las suyas), y el resto dentro de «Imported».
migration-mailboxes-local-caption = Cada uno va a una carpeta del mismo nombre dentro de «Imported» en Carpetas locales, con el mismo árbol que en la otra aplicación.
migration-messages = { $count ->
        [one] 1 mensaje
       *[other] { $count } mensajes
    }
migration-size = { $size } MB
migration-toggle-all = Seleccionar todo o nada
migration-into = A
migration-into-caption = Dónde se guarda el correo importado: en el servidor de una cuenta, o en Carpetas locales de este ordenador, que no pertenecen a ninguna cuenta.
migration-into-local-folders = Carpetas locales
migration-import-mail = Importar correo
migration-importing = Importando el buzón { $at } de { $total }…
migration-stop = Detener
migration-choose-account = Elige una cuenta o Carpetas locales para importar el correo.
migration-choose-mailboxes = Elige al menos un buzón para importar.
migration-contacts = { $count ->
        [one] 1 contacto
       *[other] { $count } contactos
    }
migration-import-contacts = Importar contactos
migration-contacts-imported = { $count ->
        [one] Se importó 1 contacto.
       *[other] Se importaron { $count } contactos.
    }
migration-calendars = { $events ->
        [one] 1 evento
       *[other] { $events } eventos
    } y { $tasks ->
        [one] 1 tarea
       *[other] { $tasks } tareas
    }
migration-where-new-ones-go = Donde van los nuevos
migration-events-into = Eventos a
migration-events-into-caption = El calendario al que van los eventos. Un evento que ya está se reemplaza, así que importar de nuevo no añade nada dos veces; no se envían invitaciones a nadie.
migration-tasks-into = Tareas a
migration-tasks-into-caption = La lista a la que van las tareas; las hechas van a Completadas.
migration-import-calendars = Importar calendarios
migration-importing-calendar = Importando el calendario { $at } de { $total }…
migration-rules = { $count ->
        [one] 1 filtro como regla
       *[other] { $count } filtros como reglas
    }
migration-import-rules = Importar filtros
migration-keys = Claves OpenPGP: { $own ->
        [one] 1 tuya
       *[other] { $own } tuyas
    } y { $others ->
        [one] 1 de otras personas
       *[other] { $others } de otras personas
    }
migration-keys-caption = Tus claves y las de las personas a las que escribes. Las claves que Thunderbird aceptó son de confianza; las demás se guardan como no verificadas.
migration-keys-caption-protected = Tus claves se abren con la frase de contraseña que Thunderbird guarda para ellas. Si Thunderbird pide una contraseña maestra, o una clave tiene frase de contraseña propia, escríbela aquí.
migration-key-password = Contraseña maestra o frase de contraseña
migration-import-keys = Importar claves
migration-keys-imported = Se importaron { $own ->
        [one] 1 clave tuya
       *[other] { $own } claves tuyas
    } y { $others ->
        [one] 1 clave de otras personas
       *[other] { $others } claves de otras personas
    }.
migration-keys-undecided = { $count ->
        [one] 1 aún no se había aceptado en Thunderbird y se guarda como no verificada.
       *[other] { $count } aún no se habían aceptado en Thunderbird y se guardan como no verificadas.
    }
migration-keys-rejected = { $count ->
        [one] Se omitió 1 clave rechazada en Thunderbird.
       *[other] Se omitieron { $count } claves rechazadas en Thunderbird.
    }
migration-keys-need-primary-password = { $count ->
        [one] 1 de tus claves necesita la contraseña maestra de Thunderbird: escríbela y vuelve a importar.
       *[other] { $count } de tus claves necesitan la contraseña maestra de Thunderbird: escríbela y vuelve a importar.
    }
migration-keys-locked = { $count ->
        [one] 1 de tus claves tiene frase de contraseña propia: escríbela y vuelve a importar.
       *[other] { $count } de tus claves tienen frases de contraseña propias: escríbelas de una en una, importando de nuevo después de cada una.
    }
migration-keys-unreadable = { $count ->
        [one] No se pudo leer 1 clave.
       *[other] No se pudieron leer { $count } claves.
    }

migration-settings-sync = Sincronización de ajustes
migration-sync-caption = Mantiene iguales los ajustes de Picacho en todos tus ordenadores, a través de una de tus cuentas: se guardan de forma privada en su servidor, donde solo tu Picacho los lee.
migration-sync-through = Sincronizar los ajustes a través de
migration-sync-through-caption = Elige la misma cuenta en cada ordenador.
migration-sync-off-choice = Desactivada
migration-sync-appearance = Apariencia
migration-sync-appearance-caption = Claro u oscuro, el tema y el acento, el movimiento y el contraste, las barras de herramientas y el tamaño del texto.
migration-sync-reading = Lectura y privacidad
migration-sync-reading-caption = Idioma, ordenación, limpieza de enlaces y avisos, logotipos de remitentes, sitios de confianza, valores predeterminados de lectura y opciones de impresión.
migration-sync-organizing = Reglas y control de la bandeja
migration-sync-organizing-caption = Reglas, remitentes bloqueados, búsquedas guardadas, VIP, el filtro de remitentes, las categorías de la bandeja de entrada y Mantener el contacto.
migration-sync-last = Última sincronización { $when }
migration-sync-not-yet = Aún sin sincronizar
migration-sync-now = Sincronizar ahora
migration-sync-on = La sincronización de ajustes está activada.
migration-sync-off = La sincronización de ajustes está desactivada.
migration-synced = Ajustes sincronizados.
migration-sync-encryption = Cifrado
migration-sync-encryption-off-caption = Pon una frase de contraseña para cifrar los ajustes sincronizados en este ordenador antes de que lleguen al servidor. Así también se pueden sincronizar los espacios de trabajo, las reglas de limpieza de carpetas, lo que aprendió la IA local y el filtro de correo no deseado. Usa la misma frase en cada ordenador: no se puede recuperar.
migration-sync-encryption-on-caption = Los ajustes sincronizados se cifran con tu frase de contraseña en este ordenador: el servidor solo guarda lo que no puede leer. Usa la misma frase en cada ordenador.
migration-sync-passphrase = Frase de contraseña de sincronización
migration-sync-encrypt = Cifrar
migration-sync-change-passphrase = Cambiar la frase
migration-sync-turn-off-encryption = Desactivar el cifrado
migration-sync-encrypted = La sincronización de ajustes está cifrada.
migration-sync-passphrase-changed = Se cambió la frase de contraseña de sincronización. Escribe la nueva en tus otros ordenadores.
migration-sync-unencrypted = La sincronización de ajustes ya no está cifrada en este ordenador.
migration-sync-workspaces = Espacios de trabajo
migration-sync-workspaces-caption = Los espacios de trabajo, sus cuentas (por dirección), calendarios, notificaciones y horarios.
migration-sync-cleanup = Reglas de limpieza
migration-sync-cleanup-caption = Las reglas de limpieza de carpetas, vaciar la papelera y el correo no deseado al cerrar, y archivar por fecha.
migration-sync-local-ai = Aprendizaje de la IA local
migration-sync-local-ai-caption = Cómo ordenaste el correo en las categorías de la bandeja de entrada, y las respuestas sugeridas que elegiste o rechazaste.
migration-sync-junk = Filtro de correo no deseado
migration-sync-junk-caption = Los ajustes del filtro de correo no deseado y el correo que marcaste como no deseado o no: cada ordenador aprende de su propia copia.
migration-sync-notebooks = Cuadernos
migration-sync-notebooks-caption = Los cuadernos de este ordenador y sus notas, las más recientes primero, tantas como quepan (2 MB comprimidos). Los cuadernos de servidores CalDAV ya tienen su servidor.
migration-sync-notebooks-left-out = { $count ->
        [one] Los cuadernos de este ordenador y sus notas. 1 nota antigua no cabe (2 MB comprimidos) y se queda en este ordenador.
       *[other] Los cuadernos de este ordenador y sus notas. { $count } notas antiguas no caben (2 MB comprimidos) y se quedan en este ordenador.
    }

migration-storage = Almacenamiento
migration-maildir = Guardar el correo descargado como archivos Maildir
migration-maildir-caption = Cada mensaje se guarda como un archivo en una carpeta Maildir, que leen mutt, notmuch y las herramientas de copia de seguridad, en lugar de dentro de la base de datos de Picacho. La búsqueda y las listas de Picacho funcionan igual.
migration-maildir-on = El correo descargado se guarda ahora como archivos Maildir.
migration-maildir-off = El correo descargado se guarda ahora en la base de datos.
migration-maildir-moving-out = Moviendo { $count ->
        [one] 1 mensaje
       *[other] { $count } mensajes
    } a archivos Maildir…
migration-maildir-moving-in = Devolviendo { $count ->
        [one] 1 mensaje
       *[other] { $count } mensajes
    } a la base de datos…
migration-maildir-kept = { $count ->
        [one] 1 mensaje se guarda como archivo Maildir.
       *[other] { $count } mensajes se guardan como archivos Maildir.
    }
migration-maildir-in-database = El correo descargado se guarda en la base de datos de Picacho.
migration-show-folder = Mostrar carpeta
migration-restore-or-import = Restaurar una copia de seguridad o importar desde otra aplicación

# Full archives (manage/profile_archive.rs) and scheduled backups
# (manage/backup_schedule.rs), and their rows in Settings → Backup & Sync.
manage-archive-folder-name = Archivo de Picacho
manage-archive-calendar = Calendario
manage-archive-untitled-note = Nota sin título
manage-archive-readme = Este archivo lo hizo Picacho. El correo está en «Mail», una carpeta por cuenta, cada carpeta de correo un archivo mbox (sus subcarpetas en una carpeta del mismo nombre a su lado), que Thunderbird, Apple Mail, mutt y Picacho pueden importar. «Local Folders» contiene el correo guardado en ese ordenador, del mismo modo. Los calendarios y tareas son archivos iCalendar (.ics), los contactos son archivos vCard (.vcf) y las notas son archivos de diario iCalendar y archivos Markdown. «settings.picacho-backup» restaura los ajustes y las cuentas en Ajustes → Copia de seguridad y sincronización. «manifest.json» indica qué hay en cada sitio.
manage-archive-made = Se archivaron { $messages ->
        [one] 1 mensaje
       *[other] { $messages } mensajes
    } en { $mailboxes ->
        [one] 1 buzón
       *[other] { $mailboxes } buzones
    }, { $events ->
        [one] 1 evento o tarea
       *[other] { $events } eventos y tareas
    }, { $contacts ->
        [one] 1 contacto
       *[other] { $contacts } contactos
    } y { $notes ->
        [one] 1 nota
       *[other] { $notes } notas
    }.
manage-archive-left-out = { $count ->
        [one] 1 mensaje no se pudo leer y se dejó fuera.
       *[other] { $count } mensajes no se pudieron leer y se dejaron fuera.
    }
manage-archive-not-listed = { $count ->
        [one] El servidor no pudo listar 1 mensaje, que no está en el archivo.
       *[other] Los servidores no pudieron listar { $count } mensajes, que no están en el archivo.
    }
manage-archive-offline = { $count ->
        [one] No se pudo contactar con el servidor de 1 cuenta: se archivó el correo de este ordenador.
       *[other] No se pudo contactar con los servidores de { $count } cuentas: se archivó el correo de este ordenador.
    }
manage-archive-not-sealed-archive = Esto no es un archivo cifrado de Picacho.
manage-archive-damaged = Este archivo está dañado o no está completo.
manage-archive-newer-version = Este archivo lo hizo un Picacho más reciente ({ $version }). Actualiza Picacho para abrirlo.
manage-archive-needs-passphrase = Escribe primero la frase de contraseña del archivo en Frase de contraseña.
manage-archive-wrong-passphrase = Esa frase de contraseña no abre este archivo.

manage-backup-schedule-off = Desactivadas
manage-backup-schedule-daily = A diario
manage-backup-schedule-weekly = Cada semana
manage-backup-schedule-settings = Ajustes y cuentas
manage-backup-schedule-everything = Todo
manage-backup-schedule-needs-passphrase = Las copias programadas se cifran: guarda primero una frase de contraseña para ellas.
manage-backup-schedule-choose-folder = Elige una carpeta para las copias de seguridad.
manage-backup-schedule-folder-unwritable = No se puede escribir en la carpeta de las copias de seguridad.
manage-backup-schedule-no-cloud = No hay ningún almacenamiento en la nube configurado. Configúralo en Ajustes → Redacción → Adjuntos grandes.
manage-backup-schedule-cloud-unsupported = Este almacenamiento en la nube no se puede usar en este dispositivo.

migration-archive = Archivo completo
migration-archive-caption = Todo en un archivo ZIP: el correo de todas tus cuentas en cada carpeta, en su mismo árbol, con los adjuntos, las carpetas locales, los calendarios y tareas, los contactos, las notas y los ajustes. El correo aún no descargado se descarga para el archivo y se vuelve a liberar una vez escrito. Con una frase de contraseña el archivo se cifra, y se vuelve a abrir aquí en su archivo ZIP.
migration-archive-export = Exportar archivo…
migration-archive-open = Abrir archivo cifrado…
migration-archive-opened = El archivo se abrió en un archivo ZIP.
migration-archiving = Archivando el buzón { $at } de { $total }…

migration-schedule = Copias de seguridad programadas
migration-schedule-caption = Picacho hace copias de seguridad por su cuenta, cifradas con la frase de contraseña guardada aquí, mientras está abierto o en segundo plano, y conserva las más recientes.
migration-schedule-how-often = Frecuencia
migration-schedule-what = Qué
migration-schedule-settings-caption = Ajustes, reglas, firmas, contactos y calendarios guardados aquí, y las cuentas: pequeña y rápida.
migration-schedule-everything-caption = Un archivo completo: todo el correo, calendarios, contactos, notas y ajustes. Puede ser grande y tardar un rato.
migration-schedule-where = Dónde
migration-schedule-folder = Carpeta
migration-schedule-cloud = Almacenamiento en la nube
migration-schedule-no-folder = Aún no se ha elegido ninguna carpeta.
migration-schedule-device-folder = En Archivos › En mi iPhone › Picacho › Backups.
migration-schedule-choose-folder = Elegir carpeta…
migration-schedule-cloud-caption = En la carpeta «Backups» de { $place }.
migration-schedule-cloud-none = Configura primero un almacenamiento en la nube en Ajustes → Redacción → Adjuntos grandes.
migration-schedule-keep = Conservar
migration-schedule-keep-caption = Cuántas copias se conservan; las más antiguas se eliminan.
migration-schedule-keep-all = Todas
migration-schedule-credentials-caption = Las contraseñas e inicios de sesión de tus cuentas, y tus claves, en cada copia.
migration-schedule-passphrase = Frase de contraseña de las copias
migration-schedule-passphrase-kept = Hay una frase de contraseña guardada en el llavero de este ordenador. Restaurar una copia la necesita, así que guárdala también en un lugar seguro.
migration-schedule-passphrase-needed = Las copias programadas siempre se cifran. Guarda la frase de contraseña con la que se cifran; restaurar una la necesita.
migration-schedule-save-passphrase = Guardar frase de contraseña
migration-schedule-change-passphrase = Cambiar frase de contraseña
migration-schedule-forget-passphrase = Olvidar frase de contraseña
migration-schedule-passphrase-saved = La frase de contraseña se guardó para las copias programadas.
migration-schedule-now = Hacer copia ahora
migration-schedule-making = Haciendo la copia…
migration-schedule-never = Aún no se ha hecho ninguna copia.
migration-schedule-last = Última copia { $when }, en { $place }.
migration-schedule-failed = La copia de { $when } no se pudo hacer: { $error }
migration-schedule-made = Copia guardada como { $name }, en { $place }.
migration-schedule-already-running = Ya se está haciendo una copia.
migration-schedule-stopped = La copia se detuvo.
