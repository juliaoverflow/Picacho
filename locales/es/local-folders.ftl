## Comprobación de nombres y lugares

local-folders-enter-a-name = Introduce un nombre de carpeta.

local-folders-name-too-long = Un nombre de carpeta puede tener como máximo { $max } bytes.

local-folders-name-characters = Un nombre de carpeta no puede contener / \ : * ? " < > | ni caracteres de control.

local-folders-name-dots = Un nombre de carpeta no puede empezar ni terminar con un punto.

local-folders-name-reserved = «{ $name }» es un nombre que este ordenador reserva para sí; elige otro.

local-folders-too-deep = Las carpetas se pueden anidar como máximo { $max } niveles.

local-folders-folder-exists = Ya hay una carpeta llamada «{ $name }» aquí.

local-folders-folder-missing = La carpeta local { $path } ya no está.

local-folders-cant-move-into-itself = Una carpeta no se puede mover dentro de sí misma ni de una de sus carpetas.

local-folders-already-there = Estos mensajes ya están en esta carpeta.

local-folders-cant-remove-from-mailbox = El correo de este buzón se puede archivar, pero no quitar del servidor: sus mensajes se guardan en otras carpetas.

local-folders-message-missing = Este mensaje ya no está en su carpeta local.

local-folders-message-too-large = Este mensaje es demasiado grande para abrirlo.

local-folders-couldnt-write = No se pudo escribir en { $path }.

local-folders-couldnt-delete = No se pudo eliminar { $path }.

## Dónde se guardan las carpetas

local-folders-location-unavailable = La ubicación de Carpetas locales, { $path }, no está disponible. Conecta su disco o elige otra ubicación.

local-folders-location-not-absolute = Elige una carpeta por su ruta completa.

local-folders-location-not-a-folder = Eso no es una carpeta.

local-folders-location-overlaps = Carpetas locales no se puede guardar ahí: elige una carpeta fuera de los datos de Picacho, y no un disco entero.

local-folders-location-not-empty = Elige una carpeta vacía o una que solo contenga carpetas Maildir: Carpetas locales trata como correo todas las carpetas que contiene.

## Mantenidas sincronizadas por otra app (mbsync, isync, offlineimap)

local-folders-synced = Mantener sincronizadas con otra app (mbsync, offlineimap)

local-folders-synced-on = Los archivos de Carpetas locales quedan en claro para la app que los sincroniza, y los cambios que ella hace se ven aquí al instante.

local-folders-synced-off = Los archivos de Carpetas locales vuelven a cifrarse mientras los datos de Picacho lo estén.

local-folders-synced-needs-location = Solo una ubicación que hayas elegido puede mantenerse sincronizada por otra app.

local-folders-layout-nested = Carpetas dentro de carpetas («Verbatim» de mbsync)

local-folders-layout-maildir-plus = Maildir++: Recibidos arriba, .Carpeta.Subcarpeta

local-folders-layout-flat = Plana: Carpeta.Subcarpeta (offlineimap)

local-folders-name-dots-flat = Aquí los nombres de carpeta no pueden contener un punto: esta ubicación separa las carpetas con puntos.

local-folders-inbox-is-the-root = En una ubicación Maildir++ la bandeja de entrada es la propia ubicación: no tiene carpetas dentro y ninguna otra carpeta puede llamarse INBOX.

local-folders-synced-zero-access = El cifrado propio de este mensaje no se puede guardar en una carpeta que sincroniza otra app: llegaría legible al servidor de esa app.

## La página

local-folders-title = Carpetas locales

local-folders-more = Más

local-folders-search = Buscar remitentes, destinatarios y asuntos

local-folders-folder-name = Nombre de la carpeta

local-folders-new-folder = Nueva carpeta local…

local-folders-new-folder-inside = Nueva carpeta dentro…

local-folders-move-folder = Mover carpeta a…

local-folders-to-the-top = Al nivel superior

local-folders-show-in-files = Mostrar en el gestor de archivos

local-folders-change-location = Cambiar ubicación…

local-folders-default-location = Guardar en la carpeta de datos de Picacho

local-folders-choose = Elegir

local-folders-location-set = Las Carpetas locales se guardan ahora en { $path }.

local-folders-none = Aún no hay carpetas locales. Crea una para guardar correo en este ordenador, aparte de cualquier cuenta.

local-folders-intro = Elige una carpeta. El correo guardado aquí no pertenece a ninguna cuenta: archiva aquí un buzón desde su menú o copia aquí mensajes desde el suyo.

local-folders-all-folders = Todas las carpetas

local-folders-folder-actions = Acciones de la carpeta

local-folders-message-actions = Acciones del mensaje

local-folders-close-preview = Cerrar vista previa

local-folders-count = { $count ->
        [one] { $shown } mensaje
       *[other] { $shown } mensajes
    }

local-folders-picked = { $count ->
        [one] { $shown } elegido
       *[other] { $shown } elegidos
    }

local-folders-none-match = Ningún mensaje coincide con la búsqueda.

local-folders-folder-empty = Esta carpeta está vacía.

local-folders-unknown-sender = Remitente desconocido

local-folders-from = De

local-folders-to = Para

local-folders-cc = Cc

local-folders-date = Fecha

local-folders-move = Mover a…

local-folders-restore = Mover a una cuenta…

local-folders-stop = Detener

local-folders-stopped = se detuvo antes del resto

local-folders-busy = Espera a que termine esto: { $job }

local-folders-save-file = Guardar como archivo…

local-folders-saved-file = Se guardó { $path }

## Menús

local-folders-copy-to-local = { $count ->
        [one] Copiar a una carpeta local…
       *[other] Copiar a una carpeta local…
    }

local-folders-move-to-local = { $count ->
        [one] Mover a una carpeta local…
       *[other] Mover a una carpeta local…
    }

local-folders-move-to-folder = { $count ->
        [one] Mover a una carpeta…
       *[other] Mover los elegidos a una carpeta…
    }

local-folders-copy-to-folder = { $count ->
        [one] Copiar a una carpeta…
       *[other] Copiar los elegidos a una carpeta…
    }

local-folders-copy-to-account = { $count ->
        [one] Copiar a una cuenta…
       *[other] Copiar los elegidos a una cuenta…
    }

local-folders-move-to-account = { $count ->
        [one] Mover a una cuenta…
       *[other] Mover los elegidos a una cuenta…
    }

local-folders-archive-mailbox = Archivar en Carpetas locales…

local-folders-new-named = Nueva carpeta { $folder }

## Diálogos

local-folders-new-folder-title = Nueva carpeta local

local-folders-rename-title = Cambiar nombre de la carpeta local

local-folders-create = Crear

local-folders-new-at-top = Una carpeta en el nivel superior de Carpetas locales.

local-folders-new-inside = Una carpeta dentro de { $folder }.

local-folders-new-for-messages = { $count ->
        [one] Una carpeta para este mensaje, en el nivel superior de Carpetas locales.
       *[other] Una carpeta para estos { $shown } mensajes, en el nivel superior de Carpetas locales.
    }

local-folders-rename-caption = Un nombre nuevo para { $folder }.

local-folders-delete-folder-body = { $count ->
        [one] { $folder }, su { $shown } mensaje y las carpetas que contiene se eliminan definitivamente de este ordenador.
       *[other] { $folder }, sus { $shown } mensajes y las carpetas que contiene se eliminan definitivamente de este ordenador.
    }

local-folders-delete-body = { $count ->
        [one] Este mensaje se elimina definitivamente de este ordenador. No se guarda en ningún otro sitio, salvo que lo hayas copiado.
       *[other] Estos { $shown } mensajes se eliminan definitivamente de este ordenador. No se guardan en ningún otro sitio, salvo que los hayas copiado.
    }

local-folders-move-title = Mover a una carpeta local

local-folders-move-body = { $count ->
        [one] Este mensaje se guarda en { $folder } en este ordenador y después se elimina de su servidor (en Gmail, se mueve a la papelera).
       *[other] Estos { $shown } mensajes se guardan en { $folder } en este ordenador y después se eliminan de sus servidores (en Gmail, se mueven a la papelera).
    }

local-folders-move-confirm = Mover

local-folders-archive-title = Archivar en Carpetas locales

local-folders-archive-intro = Guarda { $mailbox } de { $account } en este ordenador, cada mensaje exactamente como se entregó, en una carpeta local que no pertenece a ninguna cuenta.

local-folders-into = En

local-folders-which = Mensajes

local-folders-all-mail = Todos

local-folders-older-than = { $days ->
        [30] De más de un mes
        [90] De más de 3 meses
        [365] De más de un año
        [730] De más de 2 años
       *[other] De más de { $days } días
    }

local-folders-remove-from-server = Quitar del servidor

local-folders-remove-caption = Cada mensaje se elimina del servidor una vez guardado aquí (en Gmail, se mueve a la papelera). Los mensajes que ya están en la carpeta cuentan como guardados.

local-folders-archive-whole = Primero se lista todo el buzón en el servidor, así que también se archiva el correo que aún no se ha descargado en este ordenador.

local-folders-archive = Archivar

local-folders-archive-and-remove = Archivar y quitar

## Progreso y resultados

local-folders-copying = { $count ->
        [one] Copiando { $shown } mensaje a { $place }…
       *[other] Copiando { $shown } mensajes a { $place }…
    }

local-folders-moving = { $count ->
        [one] Moviendo { $shown } mensaje a { $place }…
       *[other] Moviendo { $shown } mensajes a { $place }…
    }

local-folders-archiving = Archivando en { $place }…

local-folders-archiving-removing = Archivando en { $place } y quitando del servidor…

local-folders-importing = Importando en { $place }…

local-folders-restoring = { $count ->
        [one] Moviendo { $shown } mensaje a { $place }…
       *[other] Moviendo { $shown } mensajes a { $place }…
    }

local-folders-copied-to = { $count ->
        [one] Se copió { $shown } mensaje a { $place }
       *[other] Se copiaron { $shown } mensajes a { $place }
    }

local-folders-moved-to = { $count ->
        [one] Se movió { $shown } mensaje a { $place }
       *[other] Se movieron { $shown } mensajes a { $place }
    }

local-folders-restored-to = { $count ->
        [one] Se añadió { $shown } mensaje a { $place }
       *[other] Se añadieron { $shown } mensajes a { $place }
    }

local-folders-imported-into = { $count ->
        [one] Se importó { $shown } mensaje en { $place }
       *[other] Se importaron { $shown } mensajes en { $place }
    }

local-folders-exported = { $count ->
        [one] Se exportó { $shown } mensaje
       *[other] Se exportaron { $shown } mensajes
    }

local-folders-already-kept = { $count ->
        [one] { $shown } ya estaba allí
       *[other] { $shown } ya estaban allí
    }

local-folders-deleted = { $count ->
        [one] Se eliminó { $shown } mensaje
       *[other] Se eliminaron { $shown } mensajes
    }

local-folders-deleted-folder = { $count ->
        [one] Se eliminaron { $folder } y { $shown } mensaje
       *[other] Se eliminaron { $folder } y { $shown } mensajes
    }

## Cifrado

local-folders-key-missing = La clave de Carpetas locales no está en el llavero de este ordenador, así que sus mensajes cifrados no se pueden abrir.

local-folders-key-not-saved = No se pudo guardar la clave de Carpetas locales en el llavero, así que no se cifró nada.

local-folders-other-key = Este mensaje se cifró en otro ordenador o perfil, con una clave que este no tiene.

local-folders-converting = Adaptando Carpetas locales al cifrado de la base de datos…

local-folders-converted = Carpetas locales sigue ahora el cifrado de la base de datos.

## Papelera

local-folders-trash-stays = La papelera de Carpetas locales no se puede renombrar, mover ni eliminar; vacíala en su lugar.

local-folders-empty-trash-body = Todo lo que hay en la papelera de Carpetas locales se elimina definitivamente de este ordenador.

local-folders-emptied = { $count ->
        [one] Se vació la papelera: se eliminó { $shown } mensaje
       *[other] Se vació la papelera: se eliminaron { $shown } mensajes
    }

local-folders-to-trash-menu = { $count ->
        [one] Mover a la papelera
       *[other] Mover los elegidos a la papelera
    }

local-folders-to-trash = { $count ->
        [one] Se movió { $shown } mensaje a la papelera
       *[other] Se movieron { $shown } mensajes a la papelera
    }

local-folders-folder-to-trash-menu = Mover la carpeta a la papelera

local-folders-delete-folder-for-good = Eliminar la carpeta definitivamente…

local-folders-folder-to-trash = { $count ->
        [one] Se movieron { $folder } y su { $shown } mensaje a la papelera
       *[other] Se movieron { $folder } y sus { $shown } mensajes a la papelera
    }

## Archivar desde el servidor

local-folders-unlisted = { $count ->
        [one] { $shown } mensaje del servidor no se pudo listar y se dejó allí
       *[other] { $shown } mensajes del servidor no se pudieron listar y se dejaron allí
    }

local-folders-offline = no se pudo conectar con el servidor, así que solo se archivó el correo de este ordenador

## La vista previa

local-folders-show-html = Mostrar formato

local-folders-plain-text = Texto sin formato

local-folders-load-remote = Cargar contenido remoto

local-folders-save-attachment = Guardar { $name }
